//! A stopped pack switches itself off after an hour, and nothing about that may end the stop (Coordinator, 2026-12-22).

mod common;
use common::*;
use hart_bms_fw::controller::{PROVEN_MS, REASON_SHOWN_MS, STOP_LOW_OFF_MS, STOP_OFF_MS};
use hart_bms_fw::hdq::{TelemetryFrame, STOP_ACTIVE};
use hart_bms_fw::heat_latch::{StopReason, MAX_SHORTS};
use hart_bms_fw::FaultFlags;

const HEALTHY: [u16; 3] = [3700, 3705, 3702];
const SCDL: u8 = 1 << 6;
const OCDL: u8 = 1 << 5;
const CUV: u8 = 1 << 2;

fn booted(adapter: bool) -> Rig {
    let mut r = Rig::new(HEALTHY);
    r.io.chg_ok = adapter;
    let mut r = r.boot();
    r.run(500);
    assert!(r.sim.fets_on());
    r
}

fn stop(r: &Rig) -> u8 {
    TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap().stop
}

fn active(why: StopReason) -> u8 {
    why as u8 | STOP_ACTIVE
}

fn trip(r: &mut Rig, latch: u8) {
    r.sim.safety_c = latch;
    r.sim.trip_held = true;
    r.run(200);
    assert!(!r.sim.fets_on());
}

fn press(r: &mut Rig) {
    r.run(REASON_SHOWN_MS + 1);
    r.io.btn = true;
    r.run(200);
    r.io.btn = false;
    r.run(200);
}

/// Time passes without running every millisecond of it.
fn skip(r: &mut Rig, ms: u32) {
    r.now += ms;
    r.run(1);
}

/// The chip and the processor lost power and come back: the chip has forgotten its trip and its settings.
fn wake(r: &mut Rig, button_down: bool) {
    r.sim.shut_down = false;
    r.sim.afe_reset();
    r.sim.trip_held = false;
    r.sim.safety_a = 0;
    r.sim.safety_c = 0;
    r.io.btn = button_down;
    r.io.rst_shut = false;
    r.restart_firmware();
    r.run(200);
}

fn flashes(r: &mut Rig, ms: u32) -> u32 {
    let (mut n, mut was) = (0, r.io.leds.leds[0]);
    for _ in 0..ms {
        r.run(1);
        n += (r.io.leds.leds[0] && !was) as u32;
        was = r.io.leds.leds[0];
    }
    n
}

/// Two tests, so the two simulated hours run side by side.
fn switches_off_after_an_hour(adapter: bool) {
    let mut r = booted(adapter);
    trip(&mut r, SCDL);
    assert_eq!(r.run(STOP_OFF_MS - 1_000), 0, "no charging");
    assert!(!r.sim.shut_down);
    assert_eq!(stop(&r), active(StopReason::ShortCircuit));
    r.run(1_000);
    assert!(r.sim.shut_down, "adapter: {adapter}");
    wake(&mut r, false); // plugging in or out woke it
    r.run(10_000);
    assert!(!r.sim.fets_on());
    assert_eq!(r.sim.charge_ma(), 0);
    assert_eq!(stop(&r), active(StopReason::ShortCircuit));
}

#[test]
fn switches_off_after_an_hour_without_a_charger() {
    switches_off_after_an_hour(false);
}

#[test]
fn switches_off_after_an_hour_with_a_charger() {
    switches_off_after_an_hour(true);
}

#[test]
fn heat_stop_and_overcurrent_switch_off_too() {
    for latch in [0, OCDL] {
        let mut r = booted(false);
        if latch == 0 {
            r.sim.safety_b = 0x20;
            r.run(200);
            r.sim.safety_b = 0;
        } else {
            trip(&mut r, latch);
        }
        skip(&mut r, STOP_OFF_MS);
        assert!(r.sim.shut_down);
        wake(&mut r, false);
        assert!(!r.sim.fets_on());
    }
}

/// The press that wakes the pack only wakes it, however long it lasts. The next one counts, once the reason was shown.
#[test]
fn first_press_only_wakes_and_shows_why() {
    for held_ms in [0, 200, 2_900, 8_000] {
        let mut r = booted(false);
        trip(&mut r, SCDL);
        skip(&mut r, STOP_OFF_MS);
        wake(&mut r, true);
        r.run(held_ms);
        assert!(!r.sim.shut_down, "held {held_ms} ms: the waking press switched it off again");
        r.io.btn = false;
        r.run(500);
        assert!(!r.sim.fets_on(), "held {held_ms} ms");
        // Too early: the reason hasn't been shown yet.
        r.io.btn = true;
        r.run(200);
        r.io.btn = false;
        r.run(200);
        assert!(!r.sim.fets_on(), "held {held_ms} ms");
        assert_eq!(flashes(&mut r, 2_000), 3);
        press(&mut r);
        assert!(r.sim.fets_on(), "held {held_ms} ms");
        assert_eq!(stop(&r), StopReason::ShortCircuit as u8);
    }
}

/// A press that starts too early doesn't start to count while it's held.
#[test]
fn early_press_held_longer_does_not_count() {
    let mut r = booted(false);
    trip(&mut r, SCDL);
    r.run(REASON_SHOWN_MS - 1_000);
    r.io.btn = true;
    r.run(2_000);
    r.io.btn = false;
    r.run(500);
    assert!(!r.sim.fets_on());
}

#[test]
fn low_cell_switches_off_sooner_but_leaves_time_for_the_button() {
    for (cells, status, adapter) in [([2790, 3100, 3100], 0, false), ([2790, 3100, 3100], 0, true), ([2990, 3100, 3100], CUV, true)] {
        let mut r = booted(adapter);
        trip(&mut r, SCDL);
        r.sim.cells = cells;
        r.sim.safety_a = status;
        r.run(STOP_LOW_OFF_MS - 1_000);
        assert!(!r.sim.shut_down, "{cells:?}");
        r.run(1_100);
        assert!(r.sim.shut_down, "{cells:?}, adapter: {adapter}");
        // It isn't stuck for good: woken, a person can end the stop, and then it charges.
        wake(&mut r, true);
        r.io.btn = false;
        r.sim.safety_a = status;
        r.io.chg_ok = true;
        press(&mut r);
        r.run(5_000);
        assert!(r.sim.charge_ma() > 0, "{cells:?}");
    }
}

/// The hour starts only once the reason is in flash and reads back right.
#[test]
fn never_switches_off_before_the_reason_is_in_flash() {
    let mut r = booted(false);
    r.flash.fail_writes = usize::MAX;
    trip(&mut r, SCDL);
    r.sim.cells = [2790, 3100, 3100];
    skip(&mut r, 2 * STOP_OFF_MS);
    r.run(5_000);
    r.io.btn = true;
    r.run(4_000);
    r.io.btn = false;
    r.run(200);
    assert!(!r.sim.shut_down, "off without a record: the pack would come back as if nothing had happened");
    r.sim.cells = HEALTHY;
    r.flash.fail_writes = 0;
    r.run(1_100);
    skip(&mut r, STOP_OFF_MS - 5_000);
    assert!(!r.sim.shut_down, "the hour starts with the record");
    r.run(5_100);
    assert!(r.sim.shut_down);
    wake(&mut r, false);
    assert_eq!(stop(&r), active(StopReason::ShortCircuit));
}

/// Flash that takes the write but holds something else.
#[test]
fn wrongly_written_record_is_written_again() {
    let mut r = booted(false);
    r.flash.entry(0)[2] = 0x00; // these bits are stuck, so what is written there reads back wrong
    trip(&mut r, SCDL);
    r.run(2_000);
    skip(&mut r, STOP_OFF_MS);
    wake(&mut r, false);
    assert_eq!(stop(&r), active(StopReason::ShortCircuit));
}

/// Power lost after any number of bits of the entry were written.
#[test]
fn power_loss_while_writing_never_reads_as_fine() {
    let mut r = booted(false);
    trip(&mut r, SCDL);
    let whole: [u8; 4] = r.flash.entry(0).try_into().unwrap();
    for bits in 1..32 {
        let mut part = [0xFF_u8; 4];
        for b in 0..bits {
            part[b / 8] &= whole[b / 8] | !(0x80 >> (b % 8));
        }
        if part == [0xFF; 4] {
            continue; // nothing written yet: the chip still holds its trip, see below
        }
        let mut r = booted(false);
        r.flash.entry(0).copy_from_slice(&part);
        wake(&mut r, false);
        assert!(!r.sim.fets_on(), "{bits} bits");
        let why = if part == whole { StopReason::ShortCircuit } else { StopReason::Unknown };
        assert_eq!(stop(&r), active(why), "{bits} bits");
        press(&mut r);
        assert!(r.sim.fets_on(), "{bits} bits: a person can end it");
    }
}

/// The processor restarts before anything was written, while the chip still holds its trip.
#[test]
fn restart_before_writing_takes_the_reason_from_the_chip() {
    let mut r = booted(false);
    r.sim.safety_c = SCDL;
    r.sim.trip_held = true;
    r.restart_firmware();
    r.run(200);
    assert_eq!(stop(&r), active(StopReason::ShortCircuit));
}

/// A flash that can't be read for a while: the stop it causes is kept too.
#[test]
fn unreadable_record_is_a_stop_that_gets_written_down() {
    let mut r = booted(false);
    r.flash.fail_reads = true;
    r.sim.safety_c = SCDL;
    r.sim.trip_held = true;
    r.restart_firmware();
    skip(&mut r, 2 * STOP_OFF_MS);
    r.run(1_000);
    assert!(!r.sim.shut_down);
    r.flash.fail_reads = false;
    r.run(1_100);
    skip(&mut r, STOP_OFF_MS);
    assert!(r.sim.shut_down);
    wake(&mut r, false);
    assert!(!r.sim.fets_on());
    assert_eq!(stop(&r), active(StopReason::Unknown));
}

/// A stop is never erased to make room for itself: losing power then would lose it.
#[test]
fn nothing_is_erased_while_stopped() {
    let mut r = booted(false);
    r.flash.fail_writes = 3_000;
    trip(&mut r, SCDL);
    for _ in 0..3_100 {
        skip(&mut r, 1_000);
    }
    assert_eq!(r.flash.stop_erases, 0);
    assert!(!r.sim.shut_down);
}

/// The short is still there: each restart trips again, and after `MAX_SHORTS` the pack is done.
#[test]
fn repeated_shorts_end_the_pack() {
    let mut r = booted(false);
    for n in 1..=MAX_SHORTS {
        trip(&mut r, SCDL);
        if n < MAX_SHORTS {
            assert_eq!(stop(&r), active(StopReason::ShortCircuit), "short {n}");
            if n == 1 {
                skip(&mut r, STOP_OFF_MS); // being off in between doesn't start the count again
                wake(&mut r, false);
            }
            press(&mut r);
            assert!(r.sim.fets_on(), "short {n}");
        }
    }
    let check = |r: &mut Rig| {
        press(r);
        assert!(!r.sim.fets_on());
        assert_eq!(stop(r), active(StopReason::ShortedOften));
        assert_eq!(r.sim.charge_ma(), 0);
        assert!(TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap().faults.contains(FaultFlags::DEAD_CELL));
    };
    check(&mut r);
    assert_eq!(flashes(&mut r, 2_800), 5);
    skip(&mut r, STOP_OFF_MS);
    wake(&mut r, true);
    r.io.btn = false;
    r.io.chg_ok = true;
    check(&mut r);
}

/// Cut-offs that can sit on top of a short: status B, cell, FET and chip temperature in degC.
const ON_TOP: [(&str, u8, i16, i16, i16); 5] = [
    ("cells hot", 1 << 5, 58, 30, 30),
    ("FETs hot", 1 << 7, 25, 85, 30),
    ("chip hot", 1 << 6, 25, 30, 90),
    ("cell sensor missing", 1 << 1, -60, 30, 30),
    ("FET sensor shorted", 1 << 7, 25, 230, 30),
];

fn heat(r: &mut Rig, (_, status, cell, fet, chip): (&str, u8, i16, i16, i16)) {
    r.sim.safety_b = status;
    r.sim.set_cell_temp(cell);
    r.sim.ts3_dk = (2732 + fet * 10) as u16;
    r.sim.die_dk = (2732 + chip * 10) as u16;
    r.run(200);
}

fn cool(r: &mut Rig) {
    heat(r, ("", 0, 25, 30, 30));
}

/// Goes through three shorts, each with heat and a restart in between, and returns whether the pack was usable after each.
fn three_shorts(mut one: impl FnMut(&mut Rig)) -> [bool; MAX_SHORTS] {
    let mut r = booted(false);
    core::array::from_fn(|_| {
        one(&mut r);
        cool(&mut r);
        press(&mut r);
        r.run(1_000);
        r.sim.fets_on()
    })
}

/// The chip goes on reporting the same short while something hotter is the reason for the stop.
#[test]
fn heat_on_top_of_a_short_does_not_count_it_again() {
    for top in ON_TOP {
        let ok = three_shorts(|r| {
            trip(r, SCDL);
            heat(r, top);
            assert_ne!(stop(r), active(StopReason::ShortCircuit), "{}", top.0);
            r.run(5_000);
        });
        assert_eq!(ok, [true, true, false], "{}", top.0);
    }
}

#[test]
fn short_under_a_heat_stop_counts_once() {
    for top in ON_TOP {
        let ok = three_shorts(|r| {
            heat(r, top);
            trip(r, SCDL);
            r.run(5_000);
        });
        assert_eq!(ok, [true, true, false], "{}", top.0);
    }
}

#[test]
fn restart_during_a_stop_does_not_count_the_short_again() {
    for top in ON_TOP {
        for heat_first in [false, true] {
            for wait in [0, 1, 1_500] {
                let ok = three_shorts(|r| {
                    if heat_first {
                        heat(r, top);
                    }
                    r.sim.safety_c = SCDL;
                    r.sim.trip_held = true;
                    r.run(wait);
                    for _ in 0..3 {
                        r.restart_firmware(); // the chip goes on holding its trip
                        r.run(1_200);
                        heat(r, top);
                    }
                });
                assert_eq!(ok, [true, true, false], "{}, heat first: {heat_first}, restart after {wait} ms", top.0);
            }
        }
    }
}

#[test]
fn short_during_an_overcurrent_stop_counts_once() {
    let ok = three_shorts(|r| {
        trip(r, OCDL);
        assert_eq!(stop(r), active(StopReason::Overcurrent));
        r.sim.safety_c = OCDL | SCDL;
        r.run(3_000);
        assert_ne!(stop(r), active(StopReason::Overcurrent));
        r.sim.safety_c = OCDL; // reported on and off: still the same stop
        r.run(100);
        r.sim.safety_c = OCDL | SCDL;
        r.run(100);
    });
    assert_eq!(ok, [true, true, false]);
}

/// Flash that fails while the short is written, or can't be read when it comes.
#[test]
fn flash_trouble_does_not_change_the_count() {
    let ok = three_shorts(|r| {
        r.flash.fail_writes = 2;
        trip(r, SCDL);
        heat(r, ON_TOP[1]);
        r.run(5_000);
    });
    assert_eq!(ok, [true, true, false], "writes");
    let ok = three_shorts(|r| {
        r.flash.fail_reports = 2; // the same short is in the record three times
        trip(r, SCDL);
        r.run(1_000);
        r.restart_firmware();
        r.run(1_000);
    });
    assert_eq!(ok, [true, true, false], "written more than once");
    let ok = three_shorts(|r| {
        r.flash.fail_reads = true; // written, but it can't be read back, so it gets written again
        trip(r, SCDL);
        r.run(3_000);
        r.flash.fail_reads = false;
        r.run(3_000);
    });
    assert_eq!(ok, [true, true, false], "reading back");
    let ok = three_shorts(|r| {
        r.flash.fail_reads = true;
        r.sim.safety_c = SCDL;
        r.sim.trip_held = true;
        r.restart_firmware();
        r.run(3_000);
        r.flash.fail_reads = false;
        r.run(3_000);
    });
    assert_eq!(ok, [true, true, false], "at the start");
}

#[test]
fn overcurrent_does_not_count_as_a_short() {
    let mut r = booted(false);
    for _ in 0..5 {
        trip(&mut r, OCDL);
        press(&mut r);
        assert!(r.sim.fets_on());
    }
}

#[test]
fn an_hour_of_normal_running_starts_the_count_again() {
    for (ran, off) in [(PROVEN_MS, false), (PROVEN_MS - 60_000, true)] {
        let mut r = booted(false);
        for _ in 1..MAX_SHORTS {
            trip(&mut r, SCDL);
            press(&mut r);
        }
        skip(&mut r, ran);
        r.restart_firmware();
        r.run(200);
        trip(&mut r, SCDL);
        press(&mut r);
        assert_eq!(!r.sim.fets_on(), off, "after {ran} ms");
    }
}

/// Making room in the record keeps the count.
#[test]
fn erasing_keeps_the_count_of_shorts() {
    let mut r = booted(false);
    for _ in 1..MAX_SHORTS {
        trip(&mut r, SCDL);
        press(&mut r);
    }
    while r.flash.stop_erases == 0 {
        trip(&mut r, OCDL);
        press(&mut r);
        assert!(r.sim.fets_on());
    }
    r.restart_firmware();
    r.run(200);
    trip(&mut r, SCDL);
    assert_eq!(stop(&r), active(StopReason::ShortedOften));
}

/// One wrong status reading while the FETs are on: charging is back after a second, without anybody touching the pack.
#[test]
fn one_bad_status_reading_only_pauses_charging() {
    let mut r = booted(true);
    r.run(5_000);
    assert!(r.sim.charge_ma() > 0);
    r.sim.safety_c = SCDL;
    r.run(1);
    assert_eq!(r.sim.charge_ma(), 0);
    r.sim.safety_c = 0;
    r.run(1_100);
    assert!(r.sim.fets_on() && r.sim.charge_ma() > 0);
    assert_eq!(stop(&r), 0);
}
