//! After a heat or sensor cut-off the pack stays off until a person presses the button (Coordinator, 2026-12-22).
//! The simulated chip lets go of its FETs as soon as it has cooled, as the real one does.

mod common;
use common::*;
use hart_bms_fw::controller::REASON_SHOWN_MS;
use hart_bms_fw::hdq::{TelemetryFrame, NO_TEMP, STOP_ACTIVE};
use hart_bms_fw::heat_latch::StopReason;
use hart_bms_fw::FaultFlags;

const HEALTHY: [u16; 3] = [3700, 3705, 3702];
const OTD: u8 = 0x20;
const OTF: u8 = 0x80;
const OTINT: u8 = 0x40;
const UTD: u8 = 0x02;

fn booted() -> Rig {
    let mut r = Rig::new(HEALTHY);
    r.io.chg_ok = false;
    let mut r = r.boot();
    r.run(200);
    assert!(r.sim.fets_on());
    r
}

fn frame(r: &Rig) -> TelemetryFrame {
    TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap()
}

fn hot(r: &mut Rig) {
    r.sim.set_cell_temp(58);
    r.sim.safety_b = OTD;
    r.run(200);
}

fn cooled(r: &mut Rig, deg_c: i16) {
    r.sim.set_cell_temp(deg_c);
    r.sim.safety_b = 0;
    r.run(10_000);
}

/// A press a person makes after reading the LEDs.
fn press(r: &mut Rig, ms: u32) {
    r.run(REASON_SHOWN_MS + 1);
    r.io.btn = true;
    r.run(ms);
    r.io.btn = false;
    r.run(200);
}

/// Stopped by heat, and cool again.
fn stopped_and_cool() -> Rig {
    let mut r = booted();
    hot(&mut r);
    cooled(&mut r, 25);
    r
}

#[test]
fn stays_off_after_cooling_down() {
    let mut r = booted();
    hot(&mut r);
    assert!(!r.sim.fets_on());
    cooled(&mut r, 25);
    assert!(!r.sim.fets_on());
    assert_eq!(frame(&r).stop, StopReason::CellsHot as u8 | STOP_ACTIVE);
    assert!(frame(&r).faults.contains(FaultFlags::OTD));
}

#[test]
fn button_does_nothing_while_hot_except_show_why() {
    let mut r = booted();
    hot(&mut r);
    press(&mut r, 200);
    assert!(!r.sim.fets_on());
    // The chip lets go below 50 C, and so does the button.
    cooled(&mut r, 50);
    press(&mut r, 200);
    assert!(!r.sim.fets_on());
    // Blink code: four flashes in 2.4 s.
    let mut flashes = 0;
    let mut was = r.io.leds.leds[0];
    for _ in 0..2_400 {
        r.run(1);
        flashes += (r.io.leds.leds[0] && !was) as u32;
        was = r.io.leds.leds[0];
    }
    assert_eq!(flashes, 4);
    // That press isn't remembered.
    cooled(&mut r, 25);
    assert!(!r.sim.fets_on());
}

#[test]
fn button_restarts_a_cool_pack_and_the_head_is_told_why() {
    let mut r = stopped_and_cool();
    press(&mut r, 200);
    assert!(r.sim.fets_on());
    assert_eq!(frame(&r).stop, StopReason::CellsHot as u8);
    assert!(frame(&r).faults.is_empty());
    r.run(300_000);
    assert_eq!(frame(&r).stop, StopReason::CellsHot as u8, "the head has to boot first");
    r.run(301_000);
    assert_eq!(frame(&r).stop, 0);
    r.restart_firmware();
    r.run(200);
    assert!(r.sim.fets_on(), "the stop is over for good");
}

#[test]
fn just_below_50_c_is_cool_enough() {
    let mut r = booted();
    hot(&mut r);
    cooled(&mut r, 49);
    press(&mut r, 200);
    assert!(r.sim.fets_on());
}

#[test]
fn hot_fets_or_chip_block_the_button_too() {
    for fets in [true, false] {
        let mut r = stopped_and_cool();
        let t = if fets { &mut r.sim.ts3_dk } else { &mut r.sim.die_dk };
        *t = 2732 + if fets { 650 } else { 800 };
        r.run(200);
        press(&mut r, 200);
        assert!(!r.sim.fets_on(), "fets: {fets}");
        let t = if fets { &mut r.sim.ts3_dk } else { &mut r.sim.die_dk };
        *t -= 1;
        press(&mut r, 200);
        assert!(r.sim.fets_on(), "fets: {fets}");
    }
}

#[test]
fn switching_48_v_off_and_on_does_not_restart_it() {
    let mut r = stopped_and_cool();
    for _ in 0..3 {
        r.io.chg_ok = true;
        assert_eq!(r.run(5_000), 0, "nor does it charge");
        r.io.chg_ok = false;
        r.run(2_000);
    }
    assert!(!r.sim.fets_on());
}

#[test]
fn survives_a_firmware_restart() {
    let mut r = stopped_and_cool();
    for _ in 0..3 {
        r.restart_firmware();
        assert!(!r.sim.fets_on(), "not even during start-up");
        r.run(20_000);
        assert!(!r.sim.fets_on());
        assert_eq!(frame(&r).stop, StopReason::CellsHot as u8 | STOP_ACTIVE);
    }
    press(&mut r, 200);
    assert!(r.sim.fets_on());
}

#[test]
fn survives_a_restart_of_the_chip() {
    let mut r = stopped_and_cool();
    r.sim.afe_reset();
    r.run(30_000);
    assert_eq!(r.sim.config_updates, 2);
    assert!(!r.sim.fets_on());
    // Both at once, as after ship mode or an empty pack.
    r.sim.afe_reset();
    r.restart_firmware();
    r.run(2_000);
    assert!(!r.sim.fets_on());
    press(&mut r, 200);
    assert!(r.sim.fets_on());
}

/// The chip cuts off while the firmware is down, and is still in its cut-off when the firmware comes back.
#[test]
fn cut_off_during_a_firmware_restart_is_caught() {
    let mut r = booted();
    r.sim.safety_b = OTD;
    r.restart_firmware();
    assert!(!r.sim.fets_on());
    cooled(&mut r, 25);
    assert!(!r.sim.fets_on());
}

/// A cut-off chip whose first answers get lost. Setting it up then would wipe the cut-off without a record.
#[test]
fn cut_off_is_not_lost_when_the_chip_does_not_answer_at_first() {
    for lost in [1, 2, 3, 10] {
        let mut r = booted();
        r.sim.set_cell_temp(58);
        r.sim.safety_b = OTD;
        let setups = r.sim.config_updates;
        r.sim.afe_fail_reads = lost;
        r.restart_firmware();
        if lost >= 3 {
            assert_eq!(r.sim.config_updates, setups, "{lost} lost: chip set up without asking it first");
        }
        r.run(3_000);
        assert_eq!(r.sim.afe_fail_reads, 0);
        assert!(r.sim.config_updates > setups, "{lost} lost: never set up");
        cooled(&mut r, 25);
        assert!(!r.sim.fets_on(), "{lost} lost: pack came back by itself");
        assert_eq!(frame(&r).stop, StopReason::CellsHot as u8 | STOP_ACTIVE);
    }
}

/// The other side: a healthy head keeps its power through lost answers, and is set up once the chip replies.
#[test]
fn lost_answers_do_not_switch_a_running_head_off() {
    for lost in [1, 2, 3, 10] {
        let mut r = booted();
        let setups = r.sim.config_updates;
        r.sim.afe_fail_reads = lost;
        r.restart_firmware();
        assert!(r.sim.fets_on(), "{lost} lost: head switched off");
        for _ in 0..3_000 {
            r.run(1);
            assert!(r.sim.fets_on(), "{lost} lost: head switched off");
        }
        assert!(r.sim.config_updates > setups, "{lost} lost: never set up");
        assert_eq!(frame(&r).stop, 0);
    }
}

/// Same while running: one bus error during the regular settings check changes nothing.
#[test]
fn bus_error_while_running_does_not_switch_the_head_off() {
    let mut r = booted();
    let setups = r.sim.config_updates;
    for _ in 0..12_000 {
        if r.now % 1_000 == 0 {
            r.sim.afe_fail_reads = 1;
        }
        r.run(1);
        assert!(r.sim.fets_on());
    }
    assert_eq!(r.sim.config_updates, setups);
}

#[test]
fn button_held_through_a_restart_is_not_a_press() {
    let mut r = stopped_and_cool();
    r.io.btn = true;
    r.restart_firmware();
    r.run(500);
    r.io.btn = false;
    r.run(500);
    assert!(!r.sim.fets_on());
}

#[test]
fn broken_sensor_blocks_the_button_until_it_is_fixed() {
    // Missing cell sensor (reads cold), shorted one (reads hot), shorted FET sensor.
    for (deg_c, fet_dc, sb, why) in [
        (-60, 300, UTD, StopReason::CellSensor),
        (230, 300, OTD, StopReason::CellSensor),
        (25, 2300, OTF, StopReason::FetSensor),
    ] {
        let mut r = booted();
        r.sim.set_cell_temp(deg_c);
        r.sim.ts3_dk = 2732 + fet_dc;
        r.sim.safety_b = sb;
        r.run(200);
        assert_eq!(frame(&r).stop, why as u8 | STOP_ACTIVE);
        assert_eq!(frame(&r).cell_temp_c == NO_TEMP, deg_c != 25);
        r.sim.safety_b = 0;
        press(&mut r, 200);
        assert!(!r.sim.fets_on(), "{why:?}");
        r.sim.set_cell_temp(25);
        r.sim.ts3_dk = 2732 + 300;
        press(&mut r, 200);
        assert!(r.sim.fets_on(), "{why:?}");
    }
}

#[test]
fn fet_and_chip_heat_stop_it_too() {
    for (sb, why) in [(OTF, StopReason::FetsHot), (OTINT, StopReason::ChipHot)] {
        let mut r = booted();
        r.sim.safety_b = sb;
        r.run(200);
        cooled(&mut r, 25);
        assert!(!r.sim.fets_on());
        assert_eq!(frame(&r).stop, why as u8 | STOP_ACTIVE);
    }
}

/// Too hot or too cold to charge still clears by itself: the head keeps running.
#[test]
fn charging_limits_do_not_stop_the_pack() {
    let mut r = booted();
    r.sim.safety_b = 0x10 | 0x01; // OTC, UTC
    r.run(1_000);
    r.sim.safety_b = 0;
    r.run(1_000);
    assert!(r.sim.fets_on());
    assert_eq!(frame(&r).stop, 0);
}

#[test]
fn holding_the_button_switches_off_without_clearing_the_stop() {
    let mut r = stopped_and_cool();
    r.run(200);
    r.io.btn = true;
    r.run(3_200);
    assert!(r.sim.shut_down);
    r.io.btn = false;
    r.run(200);
    assert!(!r.sim.fets_on());
    r.restart_firmware();
    r.run(200);
    assert!(!r.sim.fets_on());
}

#[test]
fn one_press_clears_a_heat_stop_and_a_trip_but_only_when_cool() {
    let mut r = booted();
    r.sim.safety_c = 1 << 5; // OCDL
    hot(&mut r);
    press(&mut r, 200);
    assert_eq!(r.sim.recover_cmds, 0);
    cooled(&mut r, 25);
    press(&mut r, 200);
    assert_eq!(r.sim.recover_cmds, 2);
    assert!(r.sim.fets_on());
}

#[test]
fn failed_flash_write_is_tried_again() {
    let mut r = booted();
    r.flash.fail_writes = 2;
    hot(&mut r);
    r.run(3_000);
    cooled(&mut r, 25);
    r.restart_firmware();
    r.run(200);
    assert_eq!(frame(&r).stop, StopReason::CellsHot as u8 | STOP_ACTIVE);
}

#[test]
fn unreadable_flash_counts_as_a_stop_that_a_person_can_clear() {
    let mut r = booted();
    r.flash.fail_reads = true;
    r.restart_firmware();
    r.run(200);
    assert!(!r.sim.fets_on());
    assert_eq!(frame(&r).stop, StopReason::Unknown as u8 | STOP_ACTIVE);
    press(&mut r, 200);
    assert!(r.sim.fets_on());
}

#[test]
fn record_never_runs_out_of_room() {
    let mut r = booted();
    for i in 0..600 {
        r.sim.safety_b = OTD;
        r.run(3);
        r.sim.safety_b = 0;
        if i % 7 == 0 {
            r.restart_firmware();
            r.run(3);
        }
        assert!(!r.sim.fets_on(), "{i}");
        r.run(REASON_SHOWN_MS + 1);
        r.io.btn = true;
        r.run(40);
        r.io.btn = false;
        r.run(3);
        assert!(r.sim.fets_on(), "{i}");
    }
}

#[test]
fn head_gets_the_cell_temperature_and_knows_if_the_resistance_was_measured() {
    let mut r = booted();
    r.sim.ts1_dk = 2732 + 95;
    r.sim.leg_dk = [2732 + 95; 2];
    r.run(200);
    assert_eq!((frame(&r).cell_temp_c, frame(&r).rint_updates), (9, 0));
    r.run(1_500);
    r.sim.pack_ma = -4000;
    r.sim.cells = HEALTHY.map(|c| c - 80);
    r.run(1_500);
    assert_eq!(frame(&r).rint_updates, 1);
    assert!(frame(&r).rint_tenths_mohm.iter().all(|r| (195..=205).contains(r)), "80 mV at 4 A is 20 mOhm");
    // It warms up: the old value is too high now, so it stays.
    r.sim.set_cell_temp(30);
    r.run(200);
    assert_eq!(frame(&r).rint_updates, 1);
    // Colder than it was measured: that value no longer holds.
    r.sim.set_cell_temp(-1);
    r.run(200);
    assert_eq!(frame(&r).rint_updates, 0);
}
