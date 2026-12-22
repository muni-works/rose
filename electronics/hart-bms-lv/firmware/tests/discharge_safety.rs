//! One test per discharge rule for the head pack. Each failed on the firmware before these rules (commit e8967ad),
//! except the two that guard against going too far: `trip_is_not_cleared_by_itself` and `empty_pack_stays_on_with_an_adapter`.

mod common;
use common::*;
use hart_bms_fw::controller::REASON_SHOWN_MS;
use hart_bms_fw::hdq::{TelemetryFrame, STOP_ACTIVE};

const HEALTHY: [u16; 3] = [3700, 3705, 3702];
const SHUNT_MOHM: f32 = 2.0;
/// The firmware leaves the chip calibrated for a 1 mOhm shunt, so its amps read double.
const CHIP_MA_PER_MA: f32 = 2.0;

const SCD: u8 = 0x80;
const OCD2: u8 = 0x40;
const OCC: u8 = 0x10;
const CUV: u8 = 0x04;
const OCD3_C: u8 = 0x80;
const SCDL_C: u8 = 0x40;
const OCDL_C: u8 = 0x20;

fn booted() -> Rig {
    Rig::new(HEALTHY).boot()
}

#[test]
fn sustained_overcurrent_opens_at_10_a_in_1_s() {
    let r = booted();
    let ma = -(r.sim.dm16(0x928A) as i16 as f32) / CHIP_MA_PER_MA;
    assert_eq!(ma, 10_000.0);
    assert_eq!(r.sim.dm8(0x928C), 1);
    assert!(r.sim.dm8(ENABLED_C) & OCD3_C != 0 && r.sim.dm8(0x926B) & OCD3_C != 0);
}

#[test]
fn fast_overcurrent_opens_at_20_a_in_0_1_s() {
    let r = booted();
    assert_eq!(r.sim.dm8(0x9284) as f32 * 2.0 / SHUNT_MOHM, 20.0);
    let ms = (r.sim.dm8(0x9285) as f32 + 2.0) * 3.3;
    assert!((90.0..=110.0).contains(&ms), "{ms} ms");
    assert!(r.sim.dm8(ENABLED_A) & OCD2 != 0 && r.sim.dm8(0x9269) & OCD2 != 0);
}

#[test]
fn short_circuit_opens_at_40_a_within_30_us() {
    let r = booted();
    let mv = [10.0, 20.0, 40.0, 60.0, 80.0, 100.0][r.sim.dm8(0x9286) as usize];
    assert_eq!(mv / SHUNT_MOHM, 40.0);
    assert!((r.sim.dm8(0x9287) - 1) as u32 * 15 <= 30);
    assert!(r.sim.dm8(ENABLED_A) & SCD != 0);
}

#[test]
fn charge_overcurrent_opens_at_5_a() {
    let r = booted();
    assert!((4.0..=6.0).contains(&(r.sim.dm8(0x9280) as f32 * 2.0 / SHUNT_MOHM)));
    assert!(r.sim.dm8(ENABLED_A) & OCC != 0);
}

#[test]
fn undervoltage_opens_at_3_v_and_does_not_chatter() {
    let r = booted();
    let trip = r.sim.dm8(0x9275) as f32 * 50.6;
    let back = trip + r.sim.dm8(0x927B) as f32 * 50.6;
    assert!((2950.0..=3000.0).contains(&trip), "{trip} mV");
    // An empty cell rests at 3.2-3.3 V once the load is gone. That must not switch the head on again.
    assert!(back >= 3400.0, "{back} mV");
    assert!(r.sim.dm8(ENABLED_A) & CUV != 0 && r.sim.dm8(0x9269) & CUV != 0);
}

#[test]
fn trips_latch_in_the_chip() {
    let r = booted();
    assert!(r.sim.dm8(ENABLED_C) & (SCDL_C | OCDL_C) == SCDL_C | OCDL_C);
    assert_eq!(r.sim.dm8(0x9295), 1, "short circuit: no retry after 5 s");
    assert_eq!(r.sim.dm8(0x928F), 1);
}

/// The chip keeps the overcurrent status itself, besides the latch, until the current passes this level.
/// At the factory +200 mA only a charger clears it, and the button would do nothing.
#[test]
fn button_can_clear_an_overcurrent_without_a_charger() {
    let r = booted();
    assert!((r.sim.dm16(0x928D) as i16) < 0);
}

#[test]
fn charge_overcurrent_trip_stops_the_charger() {
    let mut r = booted();
    r.run(5_000);
    assert!(r.sim.charge_ma() > 0);
    r.sim.safety_a = OCC;
    r.run(20);
    assert_eq!(r.sim.charge_ma(), 0);
}

#[test]
fn trip_is_not_cleared_by_itself() {
    let mut r = booted();
    r.sim.safety_a = SCD;
    r.sim.safety_c = SCDL_C;
    r.run(60_000);
    assert_eq!(r.sim.recover_cmds, 0);
}

#[test]
fn short_press_clears_a_trip() {
    let mut r = booted();
    r.sim.safety_c = SCDL_C;
    r.run(100);
    r.run(REASON_SHOWN_MS + 1);
    r.io.btn = true;
    r.run(200);
    assert_eq!(r.sim.recover_cmds, 0, "acts on release, so a long press can still mean ship mode");
    r.io.btn = false;
    r.run(50);
    assert!(r.sim.recover_cmds > 0);
    assert_eq!(r.sim.safety_c, 0);
}

#[test]
fn latched_trip_is_reported() {
    let mut r = booted();
    r.sim.safety_c = SCDL_C;
    r.run(200);
    assert_eq!(r.fw.flash_log().written_total(), 1);
}

#[test]
fn undervoltage_trip_can_still_charge() {
    let mut r = Rig::new([2900, 2950, 2940]);
    r.sim.safety_a = CUV;
    let mut r = r.boot();
    r.run(5_000);
    assert!(r.sim.charge_ma() > 0, "an empty pack could never recover");
}

/// After a short or an overcurrent someone has to look first: no charging until the button, and no charger clears it.
#[test]
fn overcurrent_or_short_blocks_charging_until_the_button() {
    for (a, c) in [(OCD2, OCDL_C), (0, OCD3_C | OCDL_C), (SCD, SCDL_C)] {
        let mut r = booted();
        r.run(5_000);
        assert!(r.sim.charge_ma() > 0);
        r.sim.safety_a = a;
        r.sim.safety_c = c;
        r.sim.trip_held = true;
        r.run(20);
        assert_eq!(r.sim.charge_ma(), 0, "status A {a:#x}, C {c:#x}");
        r.run(60_000);
        assert_eq!(r.sim.charge_ma(), 0);
        r.run(REASON_SHOWN_MS + 1);
        r.io.btn = true;
        r.run(200);
        r.io.btn = false;
        r.run(5_000);
        assert!(r.sim.fets_on() && r.sim.charge_ma() > 0);
    }
}

#[test]
fn a_charger_does_not_clear_a_trip() {
    let r = booted();
    assert_eq!(r.sim.dm16(0x925F) & 0x0600, 0, "recovery by charge current, for overcurrent and short");
}

/// The chip forgets a trip when it restarts. The pack must not.
#[test]
fn a_trip_survives_a_restart_of_the_chip_and_the_firmware() {
    for (a, c, why) in [(OCD2, OCDL_C, 9), (SCD, SCDL_C, 8)] {
        let mut r = booted();
        r.sim.safety_a = a;
        r.sim.safety_c = c;
        r.sim.trip_held = true;
        r.run(200);
        r.sim.safety_a = 0;
        r.sim.safety_c = 0;
        r.sim.trip_held = false;
        r.run(1_000);
        assert!(!r.sim.fets_on());
        r.restart_firmware();
        r.run(5_000);
        assert!(!r.sim.fets_on(), "status A {a:#x}, C {c:#x}");
        assert_eq!(r.sim.charge_ma(), 0);
        assert_eq!(TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap().stop, why | STOP_ACTIVE, "the head is still told why");
        r.run(REASON_SHOWN_MS + 1);
        r.io.btn = true;
        r.run(200);
        r.io.btn = false;
        r.run(200);
        assert!(r.sim.fets_on());
        r.restart_firmware();
        r.run(200);
        assert!(r.sim.fets_on(), "cleared by the button, so it doesn't come back");
    }
}

/// If the chip doesn't let go, the pack stays stopped and the button can be pressed again.
#[test]
fn button_does_not_end_the_stop_before_the_chip_lets_go() {
    let mut r = booted();
    r.sim.safety_c = SCDL_C;
    r.sim.trip_held = true;
    r.sim.keeps_trip = true;
    r.run(200);
    r.run(REASON_SHOWN_MS + 1);
    r.io.btn = true;
    r.run(200);
    r.io.btn = false;
    for _ in 0..20_000 {
        r.run(1);
        assert!(!r.sim.fets_on() && r.sim.fets_blocked, "at {} ms", r.now);
    }
    r.sim.safety_c = 0;
    r.sim.trip_held = false;
    r.run(1_000);
    assert!(!r.sim.fets_on(), "too late: a person has to press again");
    r.run(REASON_SHOWN_MS + 1);
    r.io.btn = true;
    r.run(200);
    r.io.btn = false;
    r.run(200);
    assert!(r.sim.fets_on());
}

#[test]
fn empty_pack_switches_itself_off() {
    let mut r = Rig::new([2790, 3100, 3100]);
    r.io.chg_ok = false;
    let mut r = r.boot();
    r.run(5_000);
    assert!(!r.sim.shut_down, "a short dip isn't empty");
    r.run(10_000);
    assert!(r.sim.shut_down, "the pack's own electronics would drain the cell past saving");
}

#[test]
fn empty_pack_stays_on_with_an_adapter() {
    let mut r = Rig::new([2790, 3100, 3100]).boot();
    r.run(30_000);
    assert!(!r.sim.shut_down);
    assert!(r.sim.charge_ma() > 0);
}
