//! What the pack tells the head, and "battery swap" from the head (agreed with nogn, 2026-12-22).

mod common;
use common::*;
use hart_bms_fw::controller::CHARGE_TEMP_PAUSE_MS;
use hart_bms_fw::controller::{OFF_GIVE_UP_MS, REASON_SHOWN_MS, STOP_OFF_MS, SWAP_MAX_MS, SWAP_QUIET_MS};
use hart_bms_fw::hdq::{head_frame, HeadCommand, TelemetryFrame, CAN_TAKE_OVER, LOW_CELL_CHARGING, NO_TEMP, STOP_ACTIVE, SWAP_ACCEPTED, WANTS_CHARGE};
use hart_bms_fw::heat_latch::MAX_SHORTS;

const SCDL: u8 = 1 << 6;
/// From the start of the pack's frame: 31.3 ms on the wire, then 5 ms.
const REPLY_MS: u32 = 37;

fn booted() -> Rig {
    let mut r = Rig::new([3700, 3705, 3702]);
    r.io.chg_ok = false;
    r.sim.pack_ma = -2_000;
    let mut r = r.boot();
    r.run(200);
    r
}

fn frame(r: &Rig) -> TelemetryFrame {
    TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap()
}

/// Wait for the pack's next frame, then `after_ms` more, then put these bytes on the line.
fn send(r: &mut Rig, after_ms: u32, bytes: &[u8]) {
    let n = r.io.sent_frames;
    while r.io.sent_frames == n {
        r.run(1);
    }
    r.run(after_ms - 1);
    r.io.rx.extend(bytes);
    r.run(1);
}

fn swap(r: &mut Rig) {
    for n in [7, 8] {
        send(r, REPLY_MS, &head_frame(HeadCommand::BatterySwap, n));
    }
}

fn accepted(r: &mut Rig) -> bool {
    r.run(100);
    frame(r).state & SWAP_ACCEPTED != 0
}

fn short(r: &mut Rig) {
    r.sim.safety_c = SCDL;
    r.sim.trip_held = true;
    r.run(200);
}

fn press(r: &mut Rig) {
    r.run(REASON_SHOWN_MS + 1);
    r.io.btn = true;
    r.run(200);
    r.io.btn = false;
    r.run(200);
}

#[test]
fn swap_waits_until_the_head_is_done() {
    let mut r = booted();
    swap(&mut r);
    assert!(accepted(&mut r));
    r.run(10_000);
    assert!(!r.sim.shut_down, "the head still draws 2 A");
    r.sim.pack_ma = -90;
    r.run(SWAP_QUIET_MS - 100);
    r.sim.pack_ma = -500; // one last write
    r.run(100);
    r.sim.pack_ma = -90;
    r.run(SWAP_QUIET_MS - 10);
    assert!(!r.sim.shut_down);
    r.run(20);
    assert!(r.sim.shut_down);
}

#[test]
fn swap_happens_after_30_s_whatever_the_head_draws() {
    let mut r = booted();
    swap(&mut r);
    r.run(SWAP_MAX_MS - 10);
    assert!(!r.sim.shut_down);
    r.run(20);
    assert!(r.sim.shut_down);
}

/// Something outside keeps the chip awake: the pack must not wait for the swap for ever.
#[test]
fn swap_lapses_if_the_pack_stays_on() {
    let mut r = booted();
    r.sim.pack_ma = 0;
    r.io.chg_ok = true;
    r.run(10_000);
    assert!(r.sim.charge_ma() > 0);
    swap(&mut r);
    r.run(SWAP_QUIET_MS + OFF_GIVE_UP_MS - 500);
    assert!(r.sim.shut_down && r.io.rst_shut, "it tried");
    assert_eq!(frame(&r).state, SWAP_ACCEPTED);
    assert_eq!(r.sim.charge_ma(), 0);
    r.sim.fet_en = false; // it opened its FETs on the way
    r.run(1_000);
    r.sim.shut_down = false; // but never went
    r.run(4_000);
    assert!(!r.io.rst_shut, "the pin would hold the chip in reset");
    assert_eq!(frame(&r).state, CAN_TAKE_OVER | WANTS_CHARGE);
    assert!(r.sim.fets_on());
    r.run(40_000);
    assert!(r.sim.charge_ma() > 0, "it charges again");
    assert!(!r.sim.shut_down, "no second try by itself");
    // The head may ask again.
    swap(&mut r);
    r.run(2_000);
    assert!(r.sim.shut_down);
}

/// The button asks only once, so the pack has to remember by itself to let go of the pin.
#[test]
fn switch_off_by_button_lapses_too() {
    let mut r = booted();
    r.io.btn = true;
    r.run(3_100);
    r.io.btn = false;
    r.run(1_000);
    assert!(r.sim.shut_down && r.io.rst_shut);
    r.run(OFF_GIVE_UP_MS);
    r.sim.shut_down = false;
    r.run(2_000);
    assert!(!r.io.rst_shut && !r.sim.shut_down);
    assert!(r.sim.fets_on());
}

/// The same for a stop: it goes on trying, and the output stays off all the time.
#[test]
fn stopped_pack_that_stays_awake_keeps_trying_with_its_output_off() {
    let mut r = booted();
    short(&mut r);
    r.now += STOP_OFF_MS;
    r.run(1_000);
    assert!(r.sim.shut_down);
    for _ in 0..3 {
        r.sim.shut_down = false;
        for _ in 0..OFF_GIVE_UP_MS + 1_000 {
            r.run(1);
            assert!(!r.sim.fets_on());
        }
        assert!(r.sim.shut_down);
    }
}

#[test]
fn swap_can_be_cancelled() {
    let mut r = booted();
    swap(&mut r);
    for n in [9, 10] {
        send(&mut r, REPLY_MS, &head_frame(HeadCommand::CancelSwap, n));
    }
    assert!(!accepted(&mut r));
    r.sim.pack_ma = 0;
    r.run(SWAP_MAX_MS + 1_000);
    assert!(!r.sim.shut_down);
}

#[test]
fn swap_needs_two_good_messages_that_agree() {
    let good = |n| head_frame(HeadCommand::BatterySwap, n);
    let mut flipped = good(8);
    flipped[1] ^= 0x02;
    let mut bad_crc = good(8);
    bad_crc[3] ^= 1;
    for (what, second) in [
        ("only one", None),
        ("the same counter: an echo or a repeat", Some(good(7))),
        ("another command", Some(head_frame(HeadCommand::CancelSwap, 8))),
        ("an unknown command", Some(flipped)),
        ("a wrong checksum", Some(bad_crc)),
    ] {
        let mut r = booted();
        send(&mut r, REPLY_MS, &good(7));
        if let Some(b) = second {
            send(&mut r, REPLY_MS, &b);
        }
        assert!(!accepted(&mut r), "{what}");
    }
    let mut r = booted();
    send(&mut r, REPLY_MS, &head_frame(HeadCommand::CancelSwap, 6));
    send(&mut r, REPLY_MS, &good(7));
    assert!(!accepted(&mut r), "the first one said something else");
    let mut r = booted();
    send(&mut r, REPLY_MS, &good(7));
    r.run(1_100);
    send(&mut r, REPLY_MS, &good(8));
    assert!(!accepted(&mut r), "too far apart");
}

/// Outside the head's window it can only be the pack's own frame or noise.
#[test]
fn swap_counts_only_in_the_heads_window() {
    for (after, ok) in [(10, false), (30, false), (36, true), (70, true), (85, false)] {
        let mut r = booted();
        for n in [7, 8] {
            send(&mut r, after, &head_frame(HeadCommand::BatterySwap, n));
        }
        assert_eq!(accepted(&mut r), ok, "{after} ms after the start of the frame");
    }
}

#[test]
fn swap_message_may_arrive_byte_by_byte_after_noise() {
    let mut r = booted();
    for n in [7, 8] {
        send(&mut r, REPLY_MS, &[0x5C, 0x00]);
        for b in head_frame(HeadCommand::BatterySwap, n) {
            r.io.rx.push_back(b);
            r.run(1);
        }
    }
    assert!(accepted(&mut r));
}

#[test]
fn asks_for_charge_only_when_it_may_be_charged() {
    let mut r = Rig::new([3700, 3705, 3702]).boot();
    r.run(5_000);
    assert_eq!(frame(&r).state, CAN_TAKE_OVER | WANTS_CHARGE);
    r.sim.set_cell_temp(50);
    r.run(200);
    assert_eq!(frame(&r).state, CAN_TAKE_OVER, "too hot");
    r.sim.set_cell_temp(25);
    r.run(CHARGE_TEMP_PAUSE_MS - 1_000);
    assert_eq!(frame(&r).state, CAN_TAKE_OVER, "the pause after it");
    r.run(2_500);
    assert_eq!(frame(&r).state, CAN_TAKE_OVER | WANTS_CHARGE);
    r.sim.cells = [4180; 3];
    r.run(200);
    assert_eq!(frame(&r).state, CAN_TAKE_OVER, "full");
    r.sim.cells = [3700; 3];
    r.run(5_000);
    assert!(r.sim.charge_ma() > 0);
    swap(&mut r);
    r.run(100);
    assert_eq!(frame(&r).state, SWAP_ACCEPTED);
    assert_eq!(r.sim.charge_ma(), 0);
    let mut r = Rig::new([3700, 3705, 3702]).boot();
    r.run(5_000);
    short(&mut r);
    assert_eq!((frame(&r).state, frame(&r).stop & STOP_ACTIVE), (0, STOP_ACTIVE));
}

#[test]
fn says_when_it_charges_a_low_cell() {
    let mut r = Rig::new([2900, 2950, 2940]);
    r.io.chg_ok = false;
    let mut r = r.boot();
    r.run(3_000);
    assert_eq!(frame(&r).state, CAN_TAKE_OVER | WANTS_CHARGE, "nothing to charge from yet");
    r.io.chg_ok = true;
    r.run(3_000);
    assert_eq!(frame(&r).state, CAN_TAKE_OVER | WANTS_CHARGE | LOW_CELL_CHARGING);
    r.sim.cells = [3100; 3];
    r.run(3_000);
    assert_eq!(frame(&r).state, CAN_TAKE_OVER | WANTS_CHARGE);
}

/// A stop that isn't in flash yet comes first: the pack must not switch off and forget it.
#[test]
fn swap_does_not_lose_a_stop() {
    let mut r = booted();
    r.flash.fail_writes = usize::MAX;
    short(&mut r);
    swap(&mut r);
    r.run(SWAP_MAX_MS + 1_000);
    assert!(!r.sim.shut_down);
    r.flash.fail_writes = 0;
    r.run(2_000);
    assert!(r.sim.shut_down);
}

/// Every short in the pack's life counts, also across restarts, hours of good running and an erased record.
#[test]
fn total_of_shorts_never_starts_again() {
    let mut r = booted();
    for n in 1..=5 {
        short(&mut r);
        press(&mut r);
        assert!(r.sim.fets_on(), "short {n}");
        assert_eq!(frame(&r).shorts_total, n);
        r.now += 3_700_000; // an hour of normal running
        r.run(200);
        r.restart_firmware();
        r.run(200);
        assert_eq!(frame(&r).shorts_total, n, "after a restart");
    }
    short(&mut r);
    press(&mut r);
    while r.flash.stop_erases < 2 {
        r.sim.safety_b = 0x20;
        r.run(20);
        r.sim.safety_b = 0;
        press(&mut r);
    }
    assert_eq!(frame(&r).shorts_total, 6);
    r.restart_firmware();
    r.run(200);
    assert_eq!(frame(&r).shorts_total, 6, "after erasing");
    assert_eq!(frame(&r).stop & STOP_ACTIVE, 0);
    // The one that ends the pack counts once, although it is written twice.
    for _ in 2..=MAX_SHORTS {
        short(&mut r);
        press(&mut r);
    }
    assert_eq!(frame(&r).shorts_total, 6 + MAX_SHORTS as u8 - 1);
    r.restart_firmware();
    r.run(200);
    assert_eq!(frame(&r).shorts_total, 6 + MAX_SHORTS as u8 - 1);
}

/// With heat on top, the chip goes on reporting the same short. The total counts it once too.
#[test]
fn total_counts_a_short_once_under_a_heat_stop() {
    let mut r = booted();
    for n in 1..=2 {
        short(&mut r);
        r.sim.safety_b = 0x20; // cells hot
        r.run(5_000);
        assert_eq!(frame(&r).shorts_total, n);
        r.restart_firmware();
        r.run(1_000);
        r.sim.safety_b = 0;
        press(&mut r);
        assert!(r.sim.fets_on());
        assert_eq!(frame(&r).shorts_total, n);
    }
}

/// Both FETs closed, no stop, not switching off. On the neck the current can't show it: the pack carries nothing there.
#[test]
fn says_when_it_can_take_over_the_head() {
    let ready = |r: &Rig| frame(r).state & CAN_TAKE_OVER != 0;
    let mut r = booted();
    assert!(ready(&r));

    // The charge FET alone is open: the head would run through its body diode.
    r.sim.chg_open = true;
    r.run(100);
    assert!(!ready(&r));
    r.sim.chg_open = false;
    r.run(100);
    assert!(ready(&r));

    // A stop, until the button.
    short(&mut r);
    assert!(!ready(&r));
    r.sim.safety_c = 0;
    r.sim.trip_held = false; // the FETs closing by themselves doesn't end a stop
    r.run(200);
    assert!(!ready(&r));
    press(&mut r);
    r.run(8_000);
    assert!(ready(&r));

    // About to switch off, told by the head...
    swap(&mut r);
    assert!(accepted(&mut r) && !ready(&r));
    // ... or by the button.
    let mut r = booted();
    r.io.btn = true;
    while !r.sim.shut_down {
        r.run(1);
        assert!(r.now < 20_000);
    }
    r.run(200);
    assert!(r.sim.fets_on() && !ready(&r));

    // Stopped, but the chip closes its FETs again and again.
    let mut r = booted();
    short(&mut r);
    r.sim.trip_held = false;
    for _ in 0..300 {
        (r.sim.fets_blocked, r.sim.fet_en) = (false, true);
        assert!(r.sim.fets_on());
        r.run(1);
    }
    assert!(frame(&r).stop & STOP_ACTIVE != 0 && !ready(&r));

    // Nothing is closed while the pack starts.
    let mut r = Rig::new([3700, 3705, 3702]);
    r.sim.stuck_dm = Some(HWD_DELAY);
    let mut r = r.boot();
    r.run(1_000);
    assert!(!r.sim.fets_on() && !ready(&r));
}

#[test]
fn tells_the_hottest_and_the_coldest_cell() {
    let mut r = booted();
    r.sim.ts1_dk = 2732 + 312;
    r.sim.leg_dk = [2732 + 405, 2732 - 3];
    r.run(100);
    assert_eq!((frame(&r).cell_temp_c, frame(&r).coldest_cell_c), (40, -1), "rounded down");
    // Any broken sensor: nobody knows how cold its cell is.
    for bad in [0, u16::MAX / 2] {
        r.sim.leg_dk = [bad, 2982];
        r.run(100);
        assert_eq!((frame(&r).cell_temp_c, frame(&r).coldest_cell_c), (NO_TEMP, NO_TEMP));
    }
}

/// The coldest cell decides whether a measured resistance still counts, not the hottest.
#[test]
fn resistance_is_dropped_when_one_cell_gets_colder() {
    let mut r = booted();
    let load = |r: &mut Rig, ma: i32| {
        r.sim.pack_ma = -ma;
        r.sim.cells = [3700 - (ma / 20) as u16; 3]; // 50 mOhm
        r.run(2_500);
    };
    load(&mut r, 1_000);
    for _ in 0..4 {
        load(&mut r, 3_000);
        load(&mut r, 1_000);
    }
    let n = frame(&r).rint_updates;
    assert!(n >= 8, "{n}");
    r.sim.leg_dk[1] = 2982 + 150; // 15 degC warmer
    r.run(300);
    assert_eq!(frame(&r).rint_updates, n);
    r.sim.leg_dk[1] = 2982 - 101;
    r.run(300);
    assert_eq!(frame(&r).rint_updates, 0);
}

/// The counts of the frames sent in the next `ms`.
fn counts(r: &mut Rig, ms: u32) -> Vec<u8> {
    let mut seen = Vec::new();
    for _ in 0..ms {
        let n = r.io.sent_frames;
        r.run(1);
        if r.io.sent_frames != n {
            seen.push(frame(r).count);
        }
    }
    seen
}

fn longest_run(c: &[u8]) -> usize {
    c.chunk_by(|a, b| a == b).map(|same| same.len()).max().unwrap()
}

/// nogn stops charging after ten frames with the same count.
#[test]
fn count_goes_up_while_the_chip_measures() {
    let mut r = booted();
    let c = counts(&mut r, 20_000);
    assert!(c.len() >= 199);
    assert!(longest_run(&c) <= 2, "{c:?}");
    assert!(c.windows(2).all(|w| w[1] == w[0] || w[1] == (w[0] + 1) % 16), "one step at a time");
    assert!((0..16).all(|n| c.contains(&n)));
}

/// The readings stay the same and look healthy, but nothing measures them any more.
#[test]
fn count_stands_still_when_the_chip_stops_measuring() {
    let mut r = booted();
    r.sim.scan_stuck = true;
    let c = counts(&mut r, 3_000);
    assert!(c.len() >= 29, "frames keep coming");
    assert_eq!(longest_run(&c[2..]), c.len() - 2);
    r.sim.scan_stuck = false;
    r.run(500);
    assert!(longest_run(&counts(&mut r, 3_000)) <= 2);
}

#[test]
fn no_frames_while_the_chip_cannot_be_read() {
    let mut r = booted();
    r.sim.afe_dead = true;
    assert!(counts(&mut r, 3_000).is_empty());
}

/// The steady current that used to give the head equal frames: only the count tells them apart.
#[test]
fn a_steady_charge_is_not_taken_for_a_hung_pack() {
    let mut r = Rig::new([3700, 3705, 3702]).boot();
    r.sim.pack_ma = 1_984;
    r.run(10_000);
    assert!(r.sim.charge_ma() > 0);
    let c = counts(&mut r, 10_000);
    assert!(longest_run(&c) <= 2);
}
