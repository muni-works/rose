//! One test per charging rule for the head pack. Each failed on the firmware before 2026-12-22,
//! except the two that guard the rules themselves: `healthy_pack_charges` and `one_bus_error_...`.

mod common;
use common::*;
use hart_bms_fw::controller::CHARGE_TEMP_PAUSE_MS as PAUSE;
use hart_bms_fw::hdq::{TelemetryFrame, WANTS_CHARGE};

/// BQ771800 backup, lowest trip at 0-60 degC. It blows the pack fuse for good.
const BACKUP_LOWEST_MV: f32 = 4276.0;
/// BQ76952 overvoltage tolerance at 0-60 degC.
const COV_TOLERANCE_MV: f32 = 15.0;
const HEALTHY: [u16; 3] = [3700, 3705, 3702];

#[test]
fn healthy_pack_charges() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(20_000);
    assert!(r.sim.fets_on());
    assert!((1900..=2000).contains(&r.sim.charge_ma()), "{} mA", r.sim.charge_ma());
}

#[test]
fn stop_charge_acts_before_the_backup_fuse() {
    let r = Rig::new(HEALTHY).boot();
    let highest = r.sim.dm8(COV_THRESHOLD) as f32 * 50.6 + COV_TOLERANCE_MV;
    assert!(highest + 25.0 <= BACKUP_LOWEST_MV, "stop-charge can act as late as {highest} mV");
    assert!(r.sim.dm8(ENABLED_A) & 0x08 != 0 && r.sim.dm8(CHG_FET_A) & 0x08 != 0);
    assert!(r.sim.dm16(COV_DELAY) as f32 * 3.3 < 1000.0, "the backup waits 4 s");
}

#[test]
fn unconfirmed_stop_charge_keeps_the_pack_off() {
    let mut r = Rig::new(HEALTHY);
    r.sim.stuck_dm = Some(COV_THRESHOLD);
    let mut r = r.boot();
    assert_eq!(r.run(20_000), 0);
    assert!(!r.sim.fets_on());
}

#[test]
fn nothing_charges_before_the_first_check() {
    let mut r = Rig::new(HEALTHY).boot();
    assert_eq!(r.sim.charge_ma(), 0);
    assert_eq!(r.run(500), 0);
}

#[test]
fn no_charge_outside_0_to_45_degrees() {
    for t in [-15, -2, 47, 54] {
        let mut r = Rig::new(HEALTHY);
        r.sim.set_cell_temp(t);
        let mut r = r.boot();
        assert_eq!(r.run(20_000), 0, "charged at {t} degC");
    }
}

#[test]
fn charge_stops_at_once_when_a_cell_gets_hot() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(12_000);
    assert!(r.sim.charge_ma() > 0);
    r.sim.set_cell_temp(50);
    r.run(20);
    assert_eq!(r.sim.charge_ma(), 0);
}

/// Charging starts again at 43 degC, not before a pause of 5 minutes, and not at all in between 43 and 45.
#[test]
fn charge_starts_again_at_43_degrees_after_a_pause() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(5_000);
    r.sim.ts1_dk = 2732 + 451;
    r.run(20);
    r.sim.ts1_dk = 2732 + 430;
    assert_eq!(r.run(PAUSE - 100), 0, "the pause");
    assert!(r.run(2_000) > 0, "43.0 degC");

    r.sim.ts1_dk = 2732 + 451;
    r.run(20);
    r.sim.ts1_dk = 2732 + 432;
    assert_eq!(r.run(PAUSE + 20_000), 0, "43.2 degC");
    r.sim.ts1_dk = 2732 + 430;
    assert!(r.run(2_000) > 0, "no second pause");
    // Same at the cold end.
    r.sim.ts1_dk = 2732 - 1;
    r.run(20);
    r.sim.ts1_dk = 2732 + 100;
    assert_eq!(r.run(PAUSE - 100), 0, "cold");
    assert!(r.run(2_000) > 0);
    // The chip lets go above the firmware's own limit, so it never holds the charge back.
    assert!(r.sim.dm8(0x929C) > 45 && r.sim.dm8(0x929C) < r.sim.dm8(0x929A));
}

/// The chip's own temperature stop counts too, when it acts before the firmware has seen more than 45.0 degC.
#[test]
fn pause_also_after_the_chips_own_temperature_stop() {
    for bit in [0x10, 0x01] {
        let mut r = Rig::new(HEALTHY).boot();
        r.run(5_000);
        assert!(r.sim.charge_ma() > 0);
        r.sim.safety_b = bit; // OTC, UTC
        r.run(20);
        r.sim.safety_b = 0;
        assert_eq!(r.sim.charge_ma(), 0);
        assert_eq!(r.run(PAUSE - 100), 0);
        assert!(r.run(2_000) > 0);
    }
}

/// Cells right at the limit, with readings that jump by 1.5 degC either way.
#[test]
fn noise_at_the_limit_does_not_make_the_charge_flap() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(5_000);
    let (mut starts, mut x) = (0, 1u32);
    for _ in 0..900 {
        x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        r.sim.ts1_dk = (2732 + 440 - 15 + (x >> 16) % 31) as u16;
        let before = r.sim.charge_ma();
        starts += (r.run(1_000) > 0 && before == 0) as u32;
    }
    assert!(starts <= 3, "{starts} starts in 15 minutes");
}

/// The head offers 0.425 A at least until it has seen current, and gives up after 1 s without any.
#[test]
fn charge_starts_soon_and_gently_when_the_voltage_arrives() {
    let mut r = Rig::new(HEALTHY);
    r.io.chg_ok = false;
    let mut r = r.boot();
    assert_eq!(r.run(20_000), 0);
    for _ in 0..3 {
        r.io.chg_ok = true;
        assert_eq!(r.run(200), 0, "the charger is still measuring its input");
        // It then sets its own limits.
        r.sim.chg.insert(0x0A, 0x2100);
        r.sim.chg.insert(0x0E, 0x4100);
        r.run(300);
        assert_eq!(r.sim.charge_ma(), 384);
        assert_eq!(r.sim.chg[&0x0A], 0x1C80, "10.496 V");
        assert!(r.sim.chg[&0x0E] < 0x4100);
        assert_eq!(r.run(2_700), 384);
        assert!(r.run(200) >= 1_900);
        r.io.chg_ok = false;
        r.run(2);
        assert_eq!(r.sim.charge_ma(), 0, "or the next one starts at full current");
        r.run(3_000);
    }
}

#[test]
fn unconfirmed_input_limit_means_no_charge() {
    let mut r = Rig::new(HEALTHY);
    r.sim.stuck_chg = Some(0x0A);
    let mut r = r.boot();
    assert_eq!(r.run(20_000), 0);
}

#[test]
fn deeply_discharged_cell_is_refused() {
    let mut r = Rig::new([3600, 1900, 3600]).boot();
    assert_eq!(r.run(20_000), 0);
    // The cell drifting back up doesn't make it healthy.
    r.sim.cells[1] = 2300;
    assert_eq!(r.run(20_000), 0);
}

/// Asking for 0 A leaves the charger free to feed a low pack by itself. Only open FETs keep that out of a dead cell.
#[test]
fn dead_cell_keeps_the_fets_off_whatever_the_charger_does() {
    let mut r = Rig::new([3600, 1900, 3600]).boot();
    for _ in 0..20_000 {
        r.run(1);
        assert!(!r.sim.fets_on());
        assert!(!r.sim.shut_down, "an adapter is present");
        if r.now % 700 == 0 {
            r.sim.chg.insert(0x30, 0x0211); // the charger lost its supply: auto-wake is back on
        }
    }
    // Drifting back up doesn't make it healthy.
    r.sim.cells[1] = 2300;
    r.run(5_000);
    assert!(!r.sim.fets_on());
    // Without the firmware the chip does it by itself.
    assert_eq!(r.sim.dm16(0x923F), 2_000);
}

#[test]
fn cell_that_falls_that_low_while_running_opens_the_fets() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(2_000);
    assert!(r.sim.fets_on());
    r.sim.cells[2] = 1_900;
    r.run(1_100);
    assert!(!r.sim.fets_on());
}

/// The other side: a healthy pack must not lock itself off because of a short wrong reading.
#[test]
fn short_low_reading_does_not_lock_the_pack() {
    // Just woken: the chip hasn't measured yet and reads 0 V.
    let mut r = Rig::new([0, 0, 0]).boot();
    r.run(400);
    assert!(!r.sim.fets_on());
    r.sim.cells = HEALTHY;
    r.run(10);
    assert!(r.sim.fets_on(), "pack stayed off");
    assert!(r.run(5_000) > 0, "pack doesn't charge");
    // While running: the head keeps its power throughout.
    r.sim.cells[0] = 1_900;
    for _ in 0..500 {
        r.run(1);
        assert!(r.sim.fets_on());
    }
    r.sim.cells = HEALTHY;
    r.run(2_000);
    assert!(r.sim.fets_on());
}

/// Neither reason to stay off may undo the other.
#[test]
fn button_after_a_heat_stop_does_not_switch_on_a_dead_cell() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(1_000);
    r.sim.set_cell_temp(58);
    r.sim.safety_b = 0x20;
    r.run(200);
    r.sim.set_cell_temp(25);
    r.sim.safety_b = 0;
    r.sim.cells[1] = 1_900;
    r.run(2_000);
    r.io.btn = true;
    r.run(100);
    r.io.btn = false;
    for _ in 0..3_000 {
        r.run(1);
        assert!(!r.sim.fets_on());
    }
}

#[test]
fn low_cell_charges_slowly() {
    let mut r = Rig::new([3400, 2600, 3400]).boot();
    let peak = r.run(20_000);
    assert!(peak > 0 && peak <= 256, "{peak} mA");
}

#[test]
fn unconfirmed_charger_voltage_means_no_charge() {
    let r = Rig::new(HEALTHY).boot();
    assert!((12_440..=12_450).contains(&r.sim.chg[&0x04]));

    let mut r = Rig::new(HEALTHY);
    r.sim.stuck_chg = Some(0x04); // stays at the chip's default 12.592 V
    let mut r = r.boot();
    assert_eq!(r.run(20_000), 0);
}

#[test]
fn charge_stops_near_full_on_the_highest_cell() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(12_000);
    r.sim.cells = [4100, 4172, 4100];
    r.run(20);
    assert_eq!(r.sim.charge_ma(), 0);
}

#[test]
fn dead_firmware_opens_the_fets() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(2_000);
    assert!(r.sim.fets_on());
    r.sim.silence(10);
    assert!(!r.sim.fets_on(), "the charger's own 128 mA can still reach the cells");
}

/// The chip's own stop is only the backup. Counted on the hottest cell, with the reading 2 degC too low (1 calculated for
/// the thermistor and its pull-up) and 5 degC between the sensor and the hottest spot (not measured yet).
#[test]
fn chip_stops_the_charge_below_the_cells_limit() {
    const CELL_LIMIT: i16 = 60; // public sheets of the P50B and the P28A: "Ambient Temperature, Charge ... to 60 degC"
    let r = Rig::new(HEALTHY).boot();
    assert!(r.sim.chip_stops_charge_at(CELL_LIMIT - 1 - 5 - 2));
    // It stays clear of the firmware's stop, or the charge FET would open under a walking robot.
    assert!(!r.sim.chip_stops_charge_at(45 + 5));
}

/// The firmware dies at 46 degC with the charge still running: the moment before it would have stopped it.
#[test]
fn charge_ends_when_the_firmware_dies_at_46_degrees() {
    let charging = || {
        let mut r = Rig::new(HEALTHY).boot();
        r.run(12_000);
        assert!(r.sim.charge_ma() > 0);
        r.sim.set_cell_temp(46);
        assert!(!r.sim.chip_stops_charge_at(46), "the chip's temperature stop doesn't help here");
        r
    };
    // The pack chip opens the FETs, so nothing reaches the cells.
    let mut r = charging();
    r.sim.silence(5);
    assert!(!r.sim.fets_on());
    // The charger ends it too, without the pack chip's help.
    let mut r = charging();
    r.sim.charger_silence(209);
    assert!(r.sim.charge_ma() > 0, "not by some other way");
    r.sim.charger_silence(210);
    assert_eq!(r.sim.charge_ma(), 0);
    assert!(r.sim.fets_on());
}

/// While the firmware runs, it stops the charge itself, long before the chip would.
#[test]
fn firmware_stops_the_charge_before_the_chip() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(12_000);
    assert!(r.sim.charge_ma() > 0);
    r.sim.ts1_dk = 2732 + 451;
    r.run(20);
    assert_eq!(r.sim.charge_ma(), 0);
    assert!(r.sim.fets_on(), "the head keeps running");
}

#[test]
fn charger_wake_up_charge_is_switched_off() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(11_000);
    assert_eq!(r.sim.chg[&0x30] & 1, 0);
    // A charger that lost power comes back with it on.
    r.sim.chg.insert(0x30, 0x0211);
    r.run(11_000);
    assert_eq!(r.sim.chg[&0x30] & 1, 0);
}

#[test]
fn firmware_restart_keeps_the_fets_on() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(500);
    assert!(r.sim.fets_on());
    let r = r.boot(); // restarts without a pack chip reset: no second wait
    assert!(r.sim.fets_on());
}

#[test]
fn pack_chip_reset_is_noticed_and_set_up_again() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(12_000);
    r.sim.afe_reset();
    r.run(15_000);
    assert!(r.sim.dm8(COV_THRESHOLD) < 86, "charging on factory settings");
    assert!(r.sim.fets_on());
}

#[test]
fn lost_pack_chip_stops_the_charge() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(12_000);
    assert!(r.sim.charge_ma() > 0);
    r.sim.afe_dead = true;
    r.run(20);
    assert_eq!(r.sim.charge_ma(), 0);
}

#[test]
fn lasting_fault_is_logged_once() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(200);
    r.sim.safety_b = 0x01; // too cold to charge, for a long time
    r.run(5_000);
    assert_eq!(r.fw.flash_log().written_total(), 1);
}

/// Not a rule from before: guards the re-check itself.
#[test]
fn one_bus_error_does_not_switch_the_head_off() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(12_000);
    r.sim.afe_dead = true;
    r.run(1);
    r.sim.afe_dead = false;
    for _ in 0..3_000 {
        r.run(1);
        assert!(r.sim.fets_on());
        assert_eq!(r.sim.config_updates, 1);
    }
    assert!(r.sim.charge_ma() > 0, "charging resumes");
}

/// The neck wakes an empty pack with short pulses, and charges it only after 2 s of messages without a gap.
/// So the pack has to stay awake that long without an input, and keep asking.
#[test]
fn empty_pack_woken_by_a_pulse_waits_for_the_charge() {
    for cells in [[2_050; 3], [2_400, 2_600, 2_600], [2_790; 3]] {
        let mut r = Rig::new(cells);
        r.io.chg_ok = false; // the pulse is over
        let mut r = r.boot();
        for ms in 0..5_000 {
            r.run(1);
            r.sim.safety_a = if ms > 1_000 && cells[0] < 2_500 { 0x04 } else { 0 }; // the chip's undervoltage
            assert!(!r.sim.shut_down, "{cells:?}: gone after {ms} ms");
            if ms > 1_500 {
                assert!(TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap().state & WANTS_CHARGE != 0);
            }
        }
        r.io.chg_ok = true;
        r.run(500);
        assert_eq!(r.sim.charge_ma(), 256, "{cells:?}");
        // Without a charge it switches off again, before the cells are drained.
        r.io.chg_ok = false;
        r.run(10_100);
        assert!(r.sim.shut_down);
    }
}

/// One message that asks for a charge is enough: the current follows well inside the head's 1 s.
#[test]
fn asks_for_a_charge_only_when_it_can_take_it() {
    let mut r = Rig::new([2_600; 3]);
    r.io.chg_ok = false;
    let mut r = r.boot();
    let asked = |r: &Rig| r.io.last_telem.is_some_and(|f| TelemetryFrame::decode(&f).unwrap().state & WANTS_CHARGE != 0);
    while !asked(&r) {
        r.run(1);
        assert!(r.now < 1_500);
    }
    r.io.chg_ok = true;
    r.run(400);
    assert_eq!(r.sim.charge_ma(), 256);
}
