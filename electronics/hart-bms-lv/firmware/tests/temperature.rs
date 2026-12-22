//! Too hot while discharging, and a missing or shorted cell sensor: first a warning, then the chip's own cut-off.
//! Each failed on the firmware before these rules (21de51b), except the two guards marked as such.

mod common;
use common::*;
use hart_bms_fw::hdq::TelemetryFrame;
use hart_bms_fw::FaultFlags;

const HEALTHY: [u16; 3] = [3700, 3705, 3702];
const ENABLED_B: u16 = 0x9262;
const DSG_FET_B: u16 = 0x926A;
const OTD: u8 = 0x20;
const UTD: u8 = 0x02;

fn booted(deg_c: i16) -> Rig {
    let mut r = Rig::new(HEALTHY);
    r.sim.set_cell_temp(deg_c);
    r.io.chg_ok = false;
    r.boot()
}

/// What the head's brain has been told.
fn told(r: &Rig) -> FaultFlags {
    TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap().faults
}

fn i8_at(r: &Rig, a: u16) -> i8 {
    r.sim.dm8(a) as i8
}

#[test]
fn chip_cuts_off_below_the_published_60_c() {
    let r = booted(25);
    assert!(r.sim.dm8(ENABLED_B) & OTD != 0 && r.sim.dm8(DSG_FET_B) & OTD != 0);
    assert_eq!(i8_at(&r, 0x929D), 57);
    assert!(i8_at(&r, 0x929F) <= 50, "must cool down before the head comes back");
}

#[test]
fn chip_cuts_off_without_a_sensor() {
    let r = booted(25);
    assert!(r.sim.dm8(ENABLED_B) & UTD != 0 && r.sim.dm8(DSG_FET_B) & UTD != 0);
    assert_eq!(i8_at(&r, 0x92A9), -30);
}

/// The head's brain needs time to save and shut down. The chip can't tell a shorted sensor from a hot cell.
#[test]
fn cut_offs_leave_time_after_the_warning() {
    let r = booted(25);
    assert!(r.sim.dm8(0x929E) >= 20, "hot, or shorted sensor");
    assert!(r.sim.dm8(0x92AA) >= 60, "missing sensor");
}

#[test]
fn brain_is_warned_at_52_c_before_the_cut_off() {
    let mut r = booted(51);
    r.run(3_000);
    assert!(!told(&r).contains(FaultFlags::HOT));
    r.sim.set_cell_temp(52);
    r.run(1_200);
    assert!(told(&r).contains(FaultFlags::HOT));
    assert!(!told(&r).contains(FaultFlags::OTD));
}

#[test]
fn hot_or_broken_fet_sensor_is_handled_too() {
    let r = booted(25);
    assert_eq!(r.sim.dm8(0x92FF), 0x0F, "TS3 counts as FET temperature");
    assert!(r.sim.dm8(ENABLED_B) & 0x80 != 0 && r.sim.dm8(DSG_FET_B) & 0x80 != 0);
    assert!(r.sim.dm8(0x92A0) <= 80 && r.sim.dm8(0x92A1) >= 20);
    for (dk, flag) in [(2732 + 700, FaultFlags::HOT), (2732 + 2300, FaultFlags::TEMP_SENSOR), (2732 - 600, FaultFlags::TEMP_SENSOR)] {
        let mut r = booted(25);
        r.sim.ts3_dk = dk;
        r.run(1_200);
        assert_eq!(told(&r), flag);
    }
}

/// A FET sensor that comes off reads cold, so OTF can't trip. The chip's own temperature is the backup.
#[test]
fn chip_temperature_backs_up_a_missing_fet_sensor() {
    const OTINT: u8 = 0x40;
    let mut r = booted(25);
    assert!(r.sim.dm8(ENABLED_B) & OTINT != 0 && r.sim.dm8(DSG_FET_B) & OTINT != 0);
    assert_eq!((i8_at(&r, 0x92A3), r.sim.dm8(0x92A4), i8_at(&r, 0x92A5)), (85, 20, 80));
    r.sim.safety_b = OTINT;
    r.run(1_200);
    assert!(told(&r).contains(FaultFlags::OTD));
}

/// A loose FET sensor can read a believable cold. Without this the chip would cut off with no warning.
#[test]
fn hot_chip_with_a_cold_fet_sensor_warns_before_the_cut_off() {
    let mut r = booted(25);
    r.sim.ts3_dk = 2732 - 100;
    r.sim.die_dk = 2732 + 740;
    r.run(3_000);
    assert!(told(&r).is_empty());
    r.sim.die_dk = 2732 + 750;
    r.run(1_200);
    assert_eq!(told(&r), FaultFlags::HOT);
    r.sim.die_dk = 2732 + 710;
    r.run(3_000);
    assert_eq!(told(&r), FaultFlags::HOT, "stays until it has cooled");
    r.sim.die_dk = 2732 + 690;
    r.run(1_200);
    assert!(told(&r).is_empty());
}

#[test]
fn warning_stays_until_the_cells_have_cooled() {
    let mut r = booted(53);
    r.run(2_000);
    r.sim.set_cell_temp(50);
    r.run(2_000);
    assert!(told(&r).contains(FaultFlags::HOT));
    r.sim.set_cell_temp(48);
    r.run(200);
    assert!(!told(&r).contains(FaultFlags::HOT));
}

#[test]
fn missing_or_shorted_sensor_is_reported_as_such() {
    for deg_c in [-60, 230] {
        let mut r = booted(25);
        r.run(500);
        r.sim.set_cell_temp(deg_c);
        r.run(1_200);
        assert!(told(&r).contains(FaultFlags::TEMP_SENSOR), "{deg_c}");
        assert!(!told(&r).contains(FaultFlags::HOT), "{deg_c}: a broken sensor is not a hot pack");
    }
}

/// Guard: one odd reading must not make the brain shut the head down.
#[test]
fn one_odd_reading_is_ignored() {
    let mut r = booted(25);
    r.run(500);
    r.sim.set_cell_temp(230);
    r.run(100);
    r.sim.set_cell_temp(25);
    r.run(2_000);
    assert!(told(&r).is_empty());
}

#[test]
fn hot_cut_off_is_reported_apart_from_too_hot_to_charge() {
    let mut r = booted(46);
    r.sim.safety_b = 0x10; // OTC
    r.run(200);
    assert!(told(&r).contains(FaultFlags::OTP) && !told(&r).contains(FaultFlags::OTD));
    r.sim.safety_b = OTD;
    r.run(200);
    assert!(told(&r).contains(FaultFlags::OTD));
}

/// Guard: neither fault may start a charge.
#[test]
fn no_charging_with_a_broken_sensor() {
    for deg_c in [-60, 230] {
        let mut r = booted(deg_c);
        r.io.chg_ok = true;
        assert_eq!(r.run(20_000), 0);
    }
}
