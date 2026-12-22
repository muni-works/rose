//! The slow overcurrent step (8 A for 10 s), and the look at the output before the FETs may close.

mod common;
use common::*;
use hart_bms_fw::controller::{OUTPUT_LIVE_MS, REASON_SHOWN_MS, SLOW_TRIP_MS};
use hart_bms_fw::hdq::{TelemetryFrame, STOP_ACTIVE};
use hart_bms_fw::heat_latch::StopReason;
use hart_bms_fw::FaultFlags;

const HEALTHY: [u16; 3] = [3700, 3705, 3702];
const OVERCURRENT: u8 = StopReason::Overcurrent as u8 | STOP_ACTIVE;
const LIVE: u8 = StopReason::OutputLive as u8 | STOP_ACTIVE;
/// The FETs wait for two full rounds of measurements.
const START_MS: u32 = 500;

fn booted() -> Rig {
    let mut r = Rig::new(HEALTHY);
    r.io.chg_ok = false;
    let mut r = r.boot();
    r.run(START_MS);
    assert!(r.sim.fets_on());
    r
}

fn draw(r: &mut Rig, ma: i32, ms: u32) {
    r.sim.pack_ma = -ma;
    r.run(ms);
}

fn frame(r: &Rig) -> TelemetryFrame {
    TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap()
}

fn press(r: &mut Rig) {
    r.run(REASON_SHOWN_MS + 1);
    r.io.btn = true;
    r.run(200);
    r.io.btn = false;
    r.run(200);
}

#[test]
fn just_below_8_a_never_trips() {
    let mut r = booted();
    draw(&mut r, 7_990, 120_000);
    assert!(r.sim.fets_on());
}

/// nogn's highest load right after the 48 V goes.
#[test]
fn head_shutting_down_at_7_8_a_is_left_alone() {
    let mut r = booted();
    draw(&mut r, 4_700, 5_000);
    draw(&mut r, 7_800, 60_000);
    assert!(r.sim.fets_on());
}

#[test]
fn just_above_8_a_trips_after_10_s_and_stays_off() {
    let mut r = booted();
    draw(&mut r, 8_010, SLOW_TRIP_MS - 10);
    assert!(r.sim.fets_on());
    r.run(20);
    assert!(!r.sim.fets_on());
    draw(&mut r, 0, 60_000);
    assert!(!r.sim.fets_on(), "no retry by itself");
    assert_eq!(frame(&r).stop, OVERCURRENT);
    press(&mut r);
    assert!(r.sim.fets_on());
    draw(&mut r, 8_010, SLOW_TRIP_MS - 100);
    assert!(r.sim.fets_on(), "counts from 0 again");
}

/// Peaks with less rest than load add up. With as much rest as load the fuse cools down and they don't.
#[test]
fn several_short_peaks_in_a_row() {
    let peaks = |load, rest, n| {
        let mut r = booted();
        for _ in 0..n {
            draw(&mut r, 9_500, load);
            draw(&mut r, 5_000, rest);
        }
        r.sim.fets_on()
    };
    assert!(!peaks(3_000, 1_000, 5));
    assert!(peaks(3_000, 1_000, 3));
    assert!(peaks(900, 1_000, 60));
}

/// The count lives in memory: a restart in between starts it again, and it still trips. What tripped stays off.
#[test]
fn restart_in_between() {
    let mut r = booted();
    draw(&mut r, 9_000, 9_000);
    r.restart_firmware();
    assert!(r.sim.fets_on(), "the head keeps running");
    r.run(SLOW_TRIP_MS - 100);
    assert!(r.sim.fets_on());
    r.run(200);
    assert!(!r.sim.fets_on());
    r.sim.pack_ma = 0;
    r.run(1_000);
    r.restart_firmware();
    r.run(5_000);
    assert!(!r.sim.fets_on());
    assert_eq!(frame(&r).stop, OVERCURRENT);
}

/// Readings that fail for a moment must not hide the load around them.
#[test]
fn failed_readings_do_not_stop_the_count() {
    let mut r = booted();
    r.sim.pack_ma = -9_000;
    for _ in 0..100 {
        r.run(50);
        r.sim.afe_fail_reads = 50;
        r.run(50);
    }
    r.run(200);
    assert!(!r.sim.fets_on());
}

#[test]
fn charging_is_not_an_overcurrent() {
    let mut r = booted();
    draw(&mut r, -9_000, 20_000);
    assert_eq!(frame(&r).stop, 0);
}

#[test]
fn a_live_output_keeps_the_pack_off_and_says_why() {
    for adapter in [false, true] {
        let mut r = Rig::new(HEALTHY);
        r.io.chg_ok = adapter;
        r.sim.dsg_shorted = true;
        let mut r = r.boot();
        for _ in 0..OUTPUT_LIVE_MS + 1_000 {
            r.run(1);
            assert!(!r.sim.fets_on(), "at {} ms", r.now);
            assert_eq!(r.sim.charge_ma(), 0);
        }
        assert_eq!(frame(&r).stop, LIVE);
        assert!(frame(&r).faults.contains(FaultFlags::DEAD_CELL), "the head's sign for: replace the pack");
        r.restart_firmware();
        r.run(1_000);
        assert!(!r.sim.fets_on());
        assert_eq!(frame(&r).stop, LIVE);
        // The button can't talk it round.
        press(&mut r);
        r.run(OUTPUT_LIVE_MS + 1_000);
        assert!(!r.sim.fets_on());
        assert_eq!(frame(&r).stop, LIVE);
    }
}

/// An empty pack too, where the difference to a dead output is smallest.
#[test]
fn a_live_output_shows_on_an_empty_pack() {
    let mut r = Rig::new([3_000; 3]);
    r.sim.dsg_shorted = true;
    let mut r = r.boot();
    r.run(OUTPUT_LIVE_MS + 1_000);
    assert_eq!(frame(&r).stop, LIVE);
}

/// It leaks, and the head pulls the output down: only the current shows it.
#[test]
fn a_leaking_fet_shows_by_its_current() {
    let leaking = |ma: i32| {
        let mut r = Rig::new(HEALTHY);
        r.io.chg_ok = false;
        r.sim.head_mv = 4_000;
        r.sim.pack_ma = -ma;
        r.sim.leaks = true;
        let mut r = r.boot();
        r.run(OUTPUT_LIVE_MS + 1_000);
        (r.sim.fets_on(), frame(&r).stop)
    };
    assert_eq!(leaking(100), (false, LIVE));
    assert_eq!(leaking(22), (true, 0), "the board's own current");
}

/// The head's capacitors still hold a voltage when the pack comes back quickly.
#[test]
fn waits_for_the_heads_capacitors() {
    let mut r = Rig::new(HEALTHY);
    r.sim.head_mv = 11_000;
    let mut r = r.boot();
    r.run(3_000);
    assert!(!r.sim.fets_on());
    r.sim.head_mv = 9_000; // the head has stopped drawing, and the rest stays for long
    r.run(100);
    assert!(r.sim.fets_on());
    assert_eq!(frame(&r).stop, 0);
}

/// The likeliest moment for the FET to fail is the short itself, so the button looks at the output again.
#[test]
fn a_fet_that_died_in_the_short_is_found_before_the_restart() {
    let mut r = booted();
    r.sim.safety_c = 0x40;
    r.sim.trip_held = true;
    r.sim.dsg_shorted = true;
    r.run(OUTPUT_LIVE_MS + 1_000);
    assert_eq!(frame(&r).stop, LIVE);
    press(&mut r);
    r.run(20_000);
    assert!(!r.sim.fets_on());
    assert_eq!(frame(&r).stop, LIVE);
}

/// A chip that has stopped measuring still answers. Its 0 V proves nothing.
#[test]
fn an_old_reading_does_not_count() {
    let mut r = Rig::new(HEALTHY);
    r.sim.scan_stuck = true;
    let mut r = r.boot();
    r.run(10_000);
    assert!(!r.sim.fets_on());
    assert_eq!(frame(&r).stop, StopReason::AfeDead as u8 | STOP_ACTIVE);
    r.sim.scan_stuck = false;
    press(&mut r);
    r.run(1_000);
    assert!(r.sim.fets_on());
}

/// A restart in the middle of the check doesn't skip it.
#[test]
fn a_restart_does_not_skip_the_check() {
    let mut r = Rig::new(HEALTHY);
    r.sim.dsg_shorted = true;
    let mut r = r.boot();
    for _ in 0..5 {
        r.run(1_000);
        r.restart_firmware();
        assert!(!r.sim.fets_on());
    }
    r.run(OUTPUT_LIVE_MS + 1_000);
    assert_eq!(frame(&r).stop, LIVE);
}
