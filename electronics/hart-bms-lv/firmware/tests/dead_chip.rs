//! The pack chip stops answering, measuring or obeying: the processor opens the FETs by its own pin.

mod common;

use common::*;
use hart_bms_fw::controller::{AFE_DISOBEYS_MS, AFE_FROZEN_MS, AFE_RETRY_MS, AFE_SILENT_MS, REASON_SHOWN_MS};
use hart_bms_fw::hdq::{TelemetryFrame, STOP_ACTIVE};
use hart_bms_fw::heat_latch::StopReason;

const DEAD: u8 = StopReason::AfeDead as u8 | STOP_ACTIVE;

fn running() -> Rig {
    let mut r = Rig::new([3700, 3705, 3702]).boot();
    r.run(12_000);
    assert!(r.sim.fets_on() && !r.io.afe_dead);
    r
}

fn stop(r: &Rig) -> u8 {
    TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap().stop
}

fn press(r: &mut Rig) {
    r.run(REASON_SHOWN_MS + 100);
    r.io.btn = true;
    r.run(200);
    r.io.btn = false;
    r.run(1);
}

/// How long the head stays connected from now on.
fn off_after(r: &mut Rig) -> u32 {
    let start = r.now;
    while r.sim.fets_on() {
        r.run(1);
        assert!(r.now - start < 60_000, "never off");
    }
    r.now - start
}

#[test]
fn a_silent_chip_stuck_on_is_switched_off() {
    let mut r = running();
    r.sim.ignores_off = true;
    r.sim.afe_dead = true;
    let t = off_after(&mut r);
    assert!((AFE_SILENT_MS - 10..=AFE_SILENT_MS + 10).contains(&t), "{t} ms");
    r.run(60_000);
    assert!(!r.sim.fets_on());
}

#[test]
fn a_chip_that_measures_nothing_new_is_switched_off() {
    let mut r = running();
    r.sim.ignores_off = true;
    r.sim.scan_stuck = true;
    let t = off_after(&mut r);
    assert!((AFE_FROZEN_MS - 300..=AFE_FROZEN_MS + 300).contains(&t), "{t} ms");
    r.run(200);
    assert_eq!(stop(&r), DEAD);
}

#[test]
fn a_chip_that_ignores_off_is_switched_off() {
    let mut r = running();
    r.sim.ignores_off = true;
    r.run(5_000);
    assert!(r.sim.fets_on(), "nobody has told it to switch off yet");
    r.sim.safety_b = 0x20; // cells hot
    let t = off_after(&mut r);
    assert!((AFE_DISOBEYS_MS - 10..=AFE_DISOBEYS_MS + 50).contains(&t), "{t} ms");
    r.run(200);
    assert_eq!(stop(&r), DEAD);
}

/// Shorter gaps are none of these.
#[test]
fn short_gaps_do_not_switch_the_head_off() {
    let mut r = running();
    for _ in 0..10 {
        r.sim.afe_dead = true;
        r.run(AFE_SILENT_MS - 100);
        r.sim.afe_dead = false;
        r.run(500);
        r.sim.scan_stuck = true;
        r.run(AFE_FROZEN_MS - 400);
        r.sim.scan_stuck = false;
        r.run(500);
        assert!(r.sim.fets_on() && !r.io.afe_dead);
    }
}

/// The chip restarts with factory settings, and then reports no rounds until it has been set up again.
#[test]
fn a_restarted_chip_is_not_a_dead_one() {
    let mut r = running();
    r.sim.afe_reset();
    r.run(5_000);
    assert!(r.sim.fets_on() && !r.io.afe_dead);
    assert_eq!(stop(&r), 0);
}

/// A restart of the processor alone doesn't touch a running head. After a dead chip it holds the FETs off at once.
#[test]
fn the_pin_after_a_restart() {
    let mut r = running();
    r.restart_firmware();
    for _ in 0..5_000 {
        r.run(1);
        assert!(!r.io.afe_dead && r.sim.fets_on());
    }
    r.sim.ignores_off = true;
    r.sim.afe_dead = true;
    r.run(3_000);
    r.restart_firmware();
    r.run(1);
    assert!(r.io.afe_dead && !r.sim.fets_on());
}

/// On top of another stop too, also after a restart.
#[test]
fn a_dead_chip_comes_before_another_stop() {
    let mut r = running();
    r.sim.safety_b = 0x20;
    r.run(500);
    assert!(!r.sim.fets_on() && !r.io.afe_dead);
    r.sim.ignores_off = true;
    r.sim.afe_dead = true;
    r.run(AFE_SILENT_MS + 100);
    assert!(r.io.afe_dead);
    r.restart_firmware();
    r.run(1);
    assert!(r.io.afe_dead);
}

#[test]
fn the_button_brings_back_a_chip_that_works_again() {
    let mut r = running();
    r.sim.afe_dead = true;
    r.run(5_000);
    r.sim.afe_dead = false;
    r.run(60_000);
    assert!(!r.sim.fets_on() && r.io.afe_dead, "not by itself");
    press(&mut r);
    r.run(1);
    // The pin has to be down well before the FETs close, or they would close past the slow start.
    let mut low = 0;
    while !r.sim.fets_on() {
        assert!(!r.io.afe_dead);
        low += 1;
        assert!(low < 2_000);
        r.run(1);
    }
    assert!(low > 100, "{low} ms");
    r.run(10_000);
    assert!(r.sim.fets_on());
    assert_eq!(stop(&r), StopReason::AfeDead as u8);
}

#[test]
fn the_button_does_not_bring_back_a_broken_one() {
    let broken: [(&str, fn(&mut Sim)); 2] = [("stuck on", |s| s.ignores_off = true), ("not measuring", |s| s.scan_stuck = true)];
    for (what, set) in broken {
        let mut r = running();
        set(&mut r.sim);
        r.sim.afe_dead = true;
        r.run(3_000);
        r.sim.afe_dead = false;
        for _ in 0..3 {
            press(&mut r);
            r.run(AFE_RETRY_MS + 1_000);
            assert!(r.io.afe_dead && !r.sim.fets_on(), "{what}");
            assert_eq!(stop(&r), DEAD, "{what}");
        }
    }
}

/// It goes quiet when told to switch off. That's no fault to write down.
#[test]
fn switching_off_is_not_a_dead_chip() {
    let mut r = running();
    r.io.btn = true;
    while !r.sim.shut_down {
        r.run(1);
    }
    r.io.btn = false;
    r.sim.afe_dead = true;
    r.run(5_000);
    assert!(!r.io.afe_dead);
}
