//! A cell confirmed dead is remembered for good, and a good pack is never marked (Coordinator, 2026-12-22).

mod common;
use common::*;
use hart_bms_fw::controller::REASON_SHOWN_MS;
use hart_bms_fw::controller::DEAD_CELL_OFF_MS;
use hart_bms_fw::hdq::{TelemetryFrame, STOP_ACTIVE};
use hart_bms_fw::heat_latch::StopReason;
use hart_bms_fw::FaultFlags;

const HEALTHY: [u16; 3] = [3700, 3705, 3702];
const DEAD: [u16; 3] = [3600, 1900, 3600];
const DEAD_CODE: u8 = StopReason::DeadCell as u8 | STOP_ACTIVE;

fn stop(r: &Rig) -> u8 {
    TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap().stop
}

fn press(r: &mut Rig) {
    r.run(REASON_SHOWN_MS + 1);
    r.io.btn = true;
    r.run(200);
    r.io.btn = false;
    r.run(200);
}

/// The pack restarts with cells that now read healthy: only a record can keep it off.
fn off_after_restart(r: &mut Rig) -> bool {
    r.sim = Sim::new(HEALTHY);
    r.sim.pack_ma = 0;
    r.restart_firmware();
    let mut ever_on = r.sim.fets_on();
    for _ in 0..600 {
        r.run(1);
        ever_on |= r.sim.fets_on();
    }
    assert_eq!(ever_on, r.sim.fets_on(), "on for a moment, then off");
    !ever_on
}

fn marked() -> Rig {
    let mut r = Rig::new(DEAD).boot();
    r.run(14_000);
    assert_eq!(stop(&r), DEAD_CODE);
    r
}

#[test]
fn dead_cell_is_remembered_and_no_user_can_clear_it() {
    let mut r = marked();
    for _ in 0..3 {
        assert!(off_after_restart(&mut r));
        assert_eq!(stop(&r), DEAD_CODE);
        r.io.chg_ok = !r.io.chg_ok;
        for ms in 0..400 {
            r.io.btn = ms < 200;
            r.run(1);
            assert!(!r.sim.fets_on(), "on for a moment");
        }
        assert_eq!(r.run(5_000), 0, "no charge either");
        assert!(!r.sim.fets_on());
        assert_eq!(stop(&r), DEAD_CODE);
    }
}

#[test]
fn it_takes_ten_seconds_but_the_fets_do_not_wait() {
    let mut r = Rig::new(DEAD).boot();
    assert!(!r.sim.fets_on());
    r.run(12_900);
    assert_eq!(stop(&r), 0, "marked too soon");
    assert!(!off_after_restart(&mut r));
    // While running: off after 1 s, as before.
    r.run(20_000);
    r.sim.cells = DEAD;
    r.run(1_100);
    assert!(!r.sim.fets_on());
    r.run(8_500);
    assert_eq!(stop(&r), 0);
    r.run(1_000);
    assert_eq!(stop(&r), DEAD_CODE);
}

#[test]
fn only_erasing_the_record_at_a_bench_clears_it() {
    let mut r = marked();
    r.flash.bench_erase();
    assert!(!off_after_restart(&mut r));
    // Erased without replacing the cell: held off at once, and marked again.
    r.sim.cells = DEAD;
    r.restart_firmware();
    assert!(!r.sim.fets_on());
    r.run(14_000);
    assert_eq!(stop(&r), DEAD_CODE);
}

/// A load can explain a low cell. With the FETs off it can only be a leak, and that is what gets reported.
#[test]
fn a_cell_under_load_is_not_marked_dead() {
    let mut r = Rig::new(DEAD);
    r.sim.pack_ma = -300;
    r.sim.leaks = true;
    let mut r = r.boot();
    r.run(40_000);
    assert!(!r.sim.fets_on());
    assert_eq!(stop(&r), StopReason::OutputLive as u8 | STOP_ACTIVE);
}

/// Everything here reads as a cell below 2.0 V for a long time, and none of it proves one.
#[test]
fn doubtful_readings_never_mark_a_pack() {
    let cases: [(&str, fn(&mut Sim)); 8] = [
        ("loose wire: the reading fell to 0", |s| s.cells = [3700, 3700, 0]),
        ("loose wire: negative", |s| s.cells = [3700, 3700, -300i16 as u16]),
        ("loose wire between two cells: the sum stays right", |s| s.cells = [1900, 5500, 3700]),
        ("sum and stack disagree", |s| s.stack_error_mv = -1_700),
        ("charging", |s| s.pack_ma = 300),
        ("cell sensor missing", |s| s.set_cell_temp(-60)),
        ("chip's settings can't be confirmed", |s| s.stuck_dm = Some(COV_THRESHOLD)),
        ("nothing measured yet", |s| s.cells = [0; 3]),
    ];
    for (name, change) in cases {
        let mut r = Rig::new(DEAD);
        change(&mut r.sim);
        let mut r = r.boot();
        r.run(40_000);
        assert!(!r.sim.fets_on(), "{name}: FETs on");
        assert_ne!(stop(&r), DEAD_CODE, "{name}: marked");
        assert!(!off_after_restart(&mut r), "{name}: marked");
    }
}

#[test]
fn a_moving_reading_or_a_lost_answer_starts_the_ten_seconds_again() {
    let mut r = Rig::new(DEAD).boot();
    for _ in 0..12 {
        r.run(5_000);
        r.sim.cells[1] = if r.sim.cells[1] == 1_900 { 1_800 } else { 1_900 };
    }
    for _ in 0..6 {
        r.run(5_000);
        r.sim.afe_fail_reads = 1;
    }
    assert_eq!(stop(&r), 0);
    r.run(12_000);
    assert_eq!(stop(&r), DEAD_CODE);
}

/// TI specifies the stack reading to 0.5 V only: that must not hide a dead cell.
#[test]
fn inaccurate_stack_reading_still_marks_it() {
    for e in [-500, 500] {
        let mut r = Rig::new(DEAD);
        r.sim.stack_error_mv = e;
        let mut r = r.boot();
        r.run(14_000);
        assert_eq!(stop(&r), DEAD_CODE, "{e} mV");
    }
}

/// The pack and the chip both switch off by themselves when empty. Neither may do it before the record is written.
#[test]
fn pack_stays_awake_just_long_enough() {
    let mut r = Rig::new(DEAD);
    r.io.chg_ok = false;
    let mut r = r.boot();
    let mut marked_at = None;
    while !r.sim.shut_down && r.now < 60_000 {
        r.run(1);
        if marked_at.is_none() && r.io.last_telem.is_some() && stop(&r) == DEAD_CODE {
            marked_at = Some(r.now);
        }
    }
    let at = marked_at.expect("switched off before it was marked");
    assert!(r.now > at + 1_000, "no time for the head to hear why");
    assert!(r.now <= DEAD_CELL_OFF_MS + 100);
    assert!(r.sim.dm8(0x9243) as u32 * 1_000 > DEAD_CELL_OFF_MS);
    assert!(off_after_restart(&mut r));
}

#[test]
fn unreadable_flash_is_not_a_dead_cell() {
    let mut r = Rig::new(HEALTHY).boot();
    r.flash.fail_reads = true;
    r.restart_firmware();
    r.run(300);
    assert!(!r.sim.fets_on());
    assert_eq!(stop(&r), StopReason::Unknown as u8 | STOP_ACTIVE);
    press(&mut r);
    assert!(r.sim.fets_on());
}

#[test]
fn garbage_in_the_record_is_not_a_dead_cell() {
    let mut r = Rig::new(HEALTHY).boot();
    r.flash.corrupt(0);
    r.restart_firmware();
    r.run(300);
    assert_eq!(stop(&r), StopReason::Unknown as u8 | STOP_ACTIVE);
    press(&mut r);
    assert!(r.sim.fets_on());
    assert!(!off_after_restart(&mut r), "one press is enough");
}

/// The other side: a flash that fails for a while must not lose the record or let the button past it.
#[test]
fn a_real_record_survives_flash_trouble() {
    let mut r = marked();
    // Unreadable at start-up, readable again when the button is pressed.
    r.sim = Sim::new(HEALTHY);
    r.flash.fail_reads = true;
    r.restart_firmware();
    r.run(300);
    r.flash.fail_reads = false;
    press(&mut r);
    assert!(!r.sim.fets_on());
    assert_eq!(stop(&r), DEAD_CODE);
    // Unreadable throughout: a person may restart it, but that must not erase the record.
    r.flash.fail_reads = true;
    r.restart_firmware();
    r.run(300);
    press(&mut r);
    assert!(r.sim.fets_on());
    r.flash.fail_reads = false;
    assert!(off_after_restart(&mut r));
    // One of its two entries goes bad.
    r.flash.corrupt(0);
    assert!(off_after_restart(&mut r));
    assert_eq!(stop(&r), DEAD_CODE);
}

#[test]
fn failed_write_is_tried_again() {
    let mut r = Rig::new(DEAD).boot();
    r.flash.fail_writes = 3;
    r.run(18_000);
    assert!(off_after_restart(&mut r));
}

#[test]
fn dead_cell_takes_the_place_of_a_heat_stop() {
    let mut r = Rig::new(HEALTHY).boot();
    r.run(500);
    r.sim.safety_b = 0x20;
    r.run(200);
    r.sim.safety_b = 0;
    r.sim.cells = DEAD;
    r.run(14_000);
    assert_eq!(stop(&r), DEAD_CODE);
    press(&mut r);
    assert!(off_after_restart(&mut r));
}

#[test]
fn it_blinks_five_times_and_does_not_call_it_heat() {
    let mut r = marked();
    let f = TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap().faults;
    assert!(f.contains(FaultFlags::DEAD_CELL) && !f.contains(FaultFlags::OTD));
    r.sim.safety_a = 0x04; // undervoltage has its own code, two flashes
    let (mut flashes, mut was) = (0, r.io.leds.leds[0]);
    for _ in 0..2_800 {
        r.run(1);
        flashes += (r.io.leds.leds[0] && !was) as u32;
        was = r.io.leds.leds[0];
    }
    assert_eq!(flashes, 5);
}

/// A cell driven backwards reads negative. Taken as 65 V it would pass for a healthy one.
#[test]
fn reversed_cell_keeps_the_fets_off() {
    let mut r = Rig::new([3600, -200i16 as u16, 3600]).boot();
    for _ in 0..3_000 {
        r.run(1);
        assert!(!r.sim.fets_on());
    }
}
