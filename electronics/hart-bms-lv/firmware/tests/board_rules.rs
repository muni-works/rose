//! Rules from the board review of 2026-12-22: charger heat, waiting after power-up, three cell sensors, an empty pack
//! that recovers, and a "latched" reading that is wrong. Four of them guard what already held: the two on latches,
//! `empty_cut_with_a_charger_...` and `full_range_...`.

mod common;
use common::*;
use hart_bms_fw::controller::REASON_SHOWN_MS;
use hart_bms_fw::bq25713::Bq25713;
use hart_bms_fw::controller::{BmsController, EMPTY_CUT_MS, FET_WAIT_MS};
use hart_bms_fw::board::PackVariant;
use hart_bms_fw::hdq::{TelemetryFrame, NO_TEMP, STOP_ACTIVE};
use hart_bms_fw::heat_latch::StopReason;
use hart_bms_fw::FaultFlags;

const HEALTHY: [u16; 3] = [3700, 3705, 3702];
const SCDL: u8 = 0x80;
const CUV: u8 = 0x04;

fn frame(r: &Rig) -> TelemetryFrame {
    TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap()
}

fn press(r: &mut Rig) {
    r.run(REASON_SHOWN_MS + 1);
    r.io.btn = true;
    r.run(100);
    r.io.btn = false;
    r.run(100);
}

/// Minimum system voltage as the charger holds it.
fn min_system(r: &Rig) -> u16 {
    r.sim.chg[&0x0C]
}

#[test]
fn low_pack_is_charged_from_just_above_its_own_voltage() {
    for cell in [2000u16, 2300, 2600, 2900] {
        let mut r = Rig::new([cell; 3]).boot();
        assert!(r.run(5_000) > 0);
        let over = min_system(&r) as i32 - 3 * cell as i32;
        assert!((200..=456).contains(&over), "{cell} mV a cell: Q7 drops {over} mV");
    }
}

#[test]
fn full_range_never_goes_above_the_chips_own_default() {
    for mv in (0..=20_000).step_by(50) {
        assert!(Bq25713::min_system_mv(mv) <= 9216);
    }
    let mut r = Rig::new(HEALTHY).boot();
    r.run(5_000);
    assert_eq!(min_system(&r), 9216);
}

#[test]
fn nothing_charges_if_a_heat_setting_does_not_hold() {
    for (reg, wrong) in [(0x0C, 0x3F00), (0x00, 0xE70A)] {
        let mut r = Rig::new([2500; 3]);
        r.sim.chg.insert(reg, wrong);
        r.sim.stuck_chg = Some(reg);
        let mut r = r.boot();
        assert_eq!(r.run(20_000), 0, "register {reg:#x}");
    }
}

#[test]
fn wrong_heat_setting_during_a_charge_is_put_right() {
    let mut r = Rig::new([2500; 3]).boot();
    r.run(5_000);
    r.sim.chg.insert(0x0C, 0x3F00); // 16.1 V: 4.6 W in Q7
    r.run(10_100);
    assert!(min_system(&r) <= 8000, "{} mV", min_system(&r));
}

#[test]
fn fets_wait_after_the_chip_starts() {
    let mut r = Rig::new(HEALTHY).boot();
    assert!(!r.sim.fets_on());
    for _ in 0..FET_WAIT_MS {
        r.run(1);
        assert!(!r.sim.fets_on(), "on after {} ms", r.now);
    }
    r.run(400); // two rounds of measurements, to see that the output is dead
    assert!(r.sim.fets_on());
}

#[test]
fn fets_wait_again_when_only_the_chip_restarts() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(2_000);
    r.sim.afe_reset();
    let mut off = 0;
    for _ in 0..15_000 {
        r.run(1);
        off += u32::from(r.sim.fet_en && !r.sim.fets_on());
    }
    assert!(r.sim.fets_on());
    assert!(off >= FET_WAIT_MS, "{off} ms");
}

#[test]
fn hottest_cell_decides_wherever_it_is() {
    for leg in 0..2 {
        let mut r = Rig::new(HEALTHY);
        r.sim.leg_dk[leg] = 2732 + 460;
        let mut r = r.boot();
        assert_eq!(r.run(5_000), 0, "46 C beside the motor, still charging");
        assert_eq!(frame(&r).cell_temp_c, 46);
    }
}

#[test]
fn coldest_cell_blocks_charging_too() {
    let mut r = Rig::new(HEALTHY);
    r.sim.leg_dk[1] = 2732 - 20;
    let mut r = r.boot();
    assert_eq!(r.run(5_000), 0);
}

#[test]
fn missing_or_shorted_leg_sensor_counts_as_too_hot() {
    for leg in 0..2 {
        for dk in [2200, 4200] {
            let mut r = Rig::new(HEALTHY);
            r.sim.leg_dk[leg] = dk;
            let mut r = r.boot();
            assert_eq!(r.run(5_000), 0, "charging blind");
            assert_eq!(frame(&r).cell_temp_c, NO_TEMP);
            assert!(frame(&r).faults.intersects(FaultFlags::TEMP_SENSOR));
        }
    }
}

#[test]
fn wake_up_pin_never_measures() {
    let r = Rig::new(HEALTHY).boot();
    assert!(r.sim.dm_writes.iter().any(|(a, v)| *a == 0x92FE && v == &[0]), "never set");
    // Some other program left it on: seen and put right.
    let mut r = r;
    r.sim.ram.insert(0x92FE, 0x07);
    r.run(12_000);
    assert_eq!(r.sim.dm8(0x92FE), 0);
}

#[test]
fn mini_has_one_cell_sensor() {
    let mut r = Rig::new([3700, 0, 3700]);
    r.fw = BmsController::new(PackVariant::Mini2S);
    r.sim.leg_dk = [0, 0];
    let mut r = r.boot();
    r.run(2_000);
    assert_eq!((r.sim.dm8(0x9301), r.sim.dm8(0x9302)), (0, 0));
    assert_eq!(frame(&r).cell_temp_c, 25);
}

#[test]
fn empty_cut_switches_off_before_the_pack_can_come_back() {
    let mut r = Rig::new([3100; 3]);
    r.io.chg_ok = false;
    let mut r = r.boot();
    r.run(1_000);
    let recovers_ms = r.sim.dm8(0x92AF) as u32 * 1_000;
    assert!(EMPTY_CUT_MS + 500 <= recovers_ms);
    r.sim.safety_a = CUV;
    r.sim.cells = [3650; 3]; // a cold pack without its load
    r.run(EMPTY_CUT_MS + 10);
    assert!(r.sim.shut_down);
}

#[test]
fn empty_cut_with_a_charger_stays_on_and_charges() {
    let mut r = Rig::new([3100; 3]).boot();
    r.run(1_000);
    r.sim.safety_a = CUV;
    r.run(5_000);
    assert!(!r.sim.shut_down);
    assert!(r.sim.charge_ma() > 0);
}

/// Latched, but it reads as clear: nothing may switch the FETs on, and nothing claims to have cleared it.
#[test]
fn latch_that_reads_clear_stays_off() {
    let mut r = Rig::new(HEALTHY);
    r.io.chg_ok = false;
    let mut r = r.boot();
    r.run(2_000);
    r.sim.trip_held = true;
    r.run(15_000);
    press(&mut r);
    assert!(!r.sim.fets_on());
    assert_eq!(r.sim.recover_cmds, 0);
}

/// Not latched, but it reads as latched: the head is told, the FETs stay on, and nothing charges into it.
#[test]
fn false_latch_reading_does_not_switch_the_head_off() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(2_000);
    r.sim.safety_a = SCDL;
    r.run(2_000);
    assert!(r.sim.fets_on());
    assert_eq!(r.sim.charge_ma(), 0);
    assert!(frame(&r).faults.intersects(FaultFlags::SCD));
    press(&mut r);
    r.run(5_000);
    assert!(r.sim.fets_on() && r.sim.charge_ma() > 0, "the button clears the reading, so the pack can charge again");
}

/// Host watchdog settings, each with a value that leaves the FETs on after the firmware dies.
const WATCHDOG: [(u16, &[u8]); 4] = [
    (0x92B2, &[60, 0]), // delay: a minute
    (0x9263, &[0x00]),  // not switched on
    (0x9267, &[0x54]),  // charge FETs stay on
    (0x926B, &[0xE0]),  // discharge FETs stay on
];

/// Body diode protection, each with a value that leaves the charge FET open under the head's load.
const BODY_DIODE: [(u16, &[u8]); 2] = [
    (0x9308, &[0x0C]),       // off: FETs set as parallel
    (0x9273, &[0xFF, 0x7F]), // not below 16 A
];

fn hold_wrong(r: &mut Rig, addr: u16, wrong: &[u8]) {
    for (i, b) in wrong.iter().enumerate() {
        r.sim.ram.insert(addr + i as u16, *b);
    }
    r.sim.stuck_dm = Some(addr);
}

#[test]
fn fets_are_never_enabled_without_the_watchdog() {
    for (addr, wrong) in WATCHDOG {
        let mut r = Rig::new(HEALTHY);
        hold_wrong(&mut r, addr, wrong);
        let mut r = r.boot();
        for _ in 0..30_000 {
            r.run(1);
            assert!(!r.sim.fet_en && !r.sim.fets_on(), "{addr:#x} not held, FETs enabled at {} ms", r.now);
        }
    }
}

/// Checked at every start and every 10 s, like the other settings.
#[test]
fn no_fets_without_the_body_diode_protection() {
    let r = Rig::new(HEALTHY).boot();
    assert_eq!((r.sim.dm8(0x9308) & 1, r.sim.dm16(0x9273)), (1, 50));
    for (addr, wrong) in BODY_DIODE {
        let mut r = Rig::new(HEALTHY);
        hold_wrong(&mut r, addr, wrong);
        let mut r = r.boot();
        for _ in 0..30_000 {
            r.run(1);
            assert!(!r.sim.fets_on(), "{addr:#x} not held, FETs on at {} ms", r.now);
        }

        let mut r = Rig::new(HEALTHY).boot();
        r.run(2_000);
        assert!(r.sim.fets_on());
        hold_wrong(&mut r, addr, wrong);
        r.run(10_500);
        assert!(!r.sim.fets_on(), "{addr:#x} lost while running");
    }
}

/// The firmware restarts while the chip still has its FETs on, and a watchdog setting no longer holds.
#[test]
fn restart_without_the_watchdog_takes_the_fets_off() {
    for (addr, wrong) in WATCHDOG {
        let mut r = Rig::new(HEALTHY).boot();
        r.run(2_000);
        assert!(r.sim.fets_on());
        hold_wrong(&mut r, addr, wrong);
        r.restart_firmware();
        for _ in 0..30_000 {
            assert!(!r.sim.fets_on(), "{addr:#x} not held, FETs on at {} ms", r.now);
            r.run(1);
        }
    }
}

#[test]
fn watchdog_setting_lost_while_running_opens_the_fets() {
    for (addr, wrong) in WATCHDOG {
        let mut r = Rig::new(HEALTHY).boot();
        r.run(2_000);
        assert!(r.sim.fets_on());
        hold_wrong(&mut r, addr, wrong);
        r.run(10_500);
        assert!(!r.sim.fets_on(), "{addr:#x}");
    }
}

/// Asleep, the pack chip measures only every 5 s. Only its SLEEP bit may differ from the factory value.
#[test]
fn chip_never_sleeps_while_the_firmware_runs() {
    let r = Rig::new(HEALTHY).boot();
    assert_eq!(r.sim.dm16(0x9234), 0x2982 & !0x0100);

    let mut r = Rig::new(HEALTHY);
    r.sim.stuck_dm = Some(0x9234);
    let mut r = r.boot();
    r.run(30_000);
    assert!(!r.sim.fets_on(), "FETs on although the chip may sleep");
}

/// On the neck the head reads the reason while the pack is stopped. Alone it is dark, and reads it after the button.
#[test]
fn head_is_told_why_after_a_trip() {
    for (safety_a, safety_c, why) in [(SCDL, 0, StopReason::ShortCircuit), (0x20, 0, StopReason::Overcurrent), (0xA0, 0, StopReason::ShortCircuit)] {
        let mut r = Rig::new(HEALTHY).boot();
        r.run(2_000);
        assert_eq!(frame(&r).stop, 0);
        r.sim.safety_a = safety_a;
        r.sim.safety_c = safety_c;
        r.sim.trip_held = true;
        r.run(5_000);
        assert!(!r.sim.fets_on());
        assert_eq!(frame(&r).stop, why as u8 | STOP_ACTIVE);
        press(&mut r);
        r.run(200);
        assert!(r.sim.fets_on());
        assert_eq!(frame(&r).stop, why as u8);
        r.run(300_000);
        assert_eq!(frame(&r).stop, why as u8, "the head has to boot first");
        r.run(301_000);
        assert_eq!(frame(&r).stop, 0);
    }
}

#[test]
fn trip_reason_survives_a_firmware_restart_but_never_hides_a_heat_stop() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(2_000);
    r.sim.safety_a = SCDL;
    r.sim.trip_held = true;
    r.run(200);
    r.restart_firmware();
    r.run(200);
    assert_eq!(frame(&r).stop, StopReason::ShortCircuit as u8 | STOP_ACTIVE);
    r.sim.safety_b = 0x80; // FETs too hot
    r.run(200);
    assert_eq!(frame(&r).stop, StopReason::FetsHot as u8 | STOP_ACTIVE);
}
