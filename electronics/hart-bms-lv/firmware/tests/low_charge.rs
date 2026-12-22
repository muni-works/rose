//! A cell under 3.0 V gets one hour of charging for one attempt, counted in flash (Coordinator, 2026-12-22).

mod common;
use common::*;
use hart_bms_fw::controller::{LOW_CELL_CHARGE_MA, LOW_CELL_RECOVERED_MS, REASON_SHOWN_MS};
use hart_bms_fw::hdq::{TelemetryFrame, STOP_ACTIVE, WANTS_CHARGE};
use hart_bms_fw::heat_latch::StopReason;
use hart_bms_fw::low_charge::LIMIT_MIN;
use hart_bms_fw::FaultFlags;

const LOW: [u16; 3] = [3400, 2500, 3400];
const HEALTHY: [u16; 3] = [3700, 3705, 3702];
const WONT: u8 = StopReason::WontCharge as u8 | STOP_ACTIVE;
const MIN: u32 = 60_000;

fn frame(r: &Rig) -> TelemetryFrame {
    TelemetryFrame::decode(&r.io.last_telem.unwrap()).unwrap()
}

/// Lets the current follow what the charger is asked for, and time pass in steps of `step` ms. Returns the charging time.
fn charge(r: &mut Rig, ms: u32, step: u32) -> u32 {
    let mut on = 0;
    for _ in 0..ms / step {
        r.sim.pack_ma = if r.io.chg_ok && r.sim.fets_on() { r.sim.charge_ma() as i32 } else { 0 };
        on += if r.sim.pack_ma > 0 { step } else { 0 };
        r.now += step - 1;
        r.run(1);
    }
    r.sim.pack_ma = 0;
    on
}

fn low() -> Rig {
    let mut r = Rig::new(LOW).boot();
    r.run(5_000);
    assert_eq!(r.sim.charge_ma(), LOW_CELL_CHARGE_MA);
    r
}

fn rest(r: &mut Rig, cells: [u16; 3], ms: u32) {
    r.sim.cells = cells;
    r.io.chg_ok = false;
    charge(r, ms, 20);
    r.io.chg_ok = true;
}

fn is_done_for(r: &mut Rig) {
    assert_eq!(frame(r).stop, WONT);
    assert_eq!(frame(r).state & WANTS_CHARGE, 0);
    assert!(frame(r).faults.contains(FaultFlags::DEAD_CELL));
    assert!(!r.sim.fets_on());
    assert_eq!(r.sim.charge_ma(), 0);
}

/// Every millisecond of it, once. The other tests take bigger steps.
#[test]
fn an_hour_then_never_again() {
    let mut r = low();
    let on = charge(&mut r, 62 * MIN, 1);
    assert!((60 * MIN - 100..=60 * MIN + 100).contains(&on), "{on} ms");
    is_done_for(&mut r);
    // Not after a button press, nor after a restart with cells that now read healthy.
    r.run(REASON_SHOWN_MS + 1);
    r.io.btn = true;
    r.run(200);
    r.io.btn = false;
    r.run(200);
    is_done_for(&mut r);
    r.sim = Sim::new(HEALTHY);
    r.restart_firmware();
    r.run(5_000);
    is_done_for(&mut r);
}

#[test]
fn restarts_and_new_heads_do_not_start_it_again() {
    let mut r = low();
    let mut on = 0;
    for _ in 0..9 {
        on += charge(&mut r, 7 * MIN + 30_000, 10);
        r.restart_firmware();
        r.run(5_000);
    }
    // Each restart loses the minute that was running.
    assert!((60 * MIN - 1_000..=69 * MIN).contains(&on), "{on} ms");
    is_done_for(&mut r);
}

#[test]
fn unplugged_or_not_charging_does_not_count() {
    let mut r = low();
    charge(&mut r, 59 * MIN, 10);
    r.sim.pack_ma = 0;
    r.run(3 * MIN); // asked for, but no current arrives
    assert_eq!(frame(&r).stop, 0);
    charge(&mut r, 2 * MIN, 10);
    is_done_for(&mut r);
}

/// It crosses 3.0 V in the last minute and may take the full current from then on.
#[test]
fn a_slow_but_good_cell_goes_on_charging() {
    let mut r = low();
    charge(&mut r, 59 * MIN, 10);
    r.sim.cells[1] = 3_020;
    charge(&mut r, 30 * MIN, 10);
    assert_eq!(frame(&r).stop, 0);
    assert!(r.sim.charge_ma() > LOW_CELL_CHARGE_MA);
}

#[test]
fn deep_discharges_over_the_years_do_not_add_up() {
    let mut r = low();
    for n in 0..120 {
        r.sim.cells = LOW;
        r.run(3_000);
        charge(&mut r, 40 * MIN, 50);
        assert_eq!(frame(&r).stop, 0, "attempt {n}");
        rest(&mut r, HEALTHY, LOW_CELL_RECOVERED_MS + 5_000);
    }
    assert!(r.flash.erases > 0, "never had to make room");
    assert_eq!(r.flash.stop_erases, 0);
}

/// The charger lifts a bad cell's voltage, and it sinks back at rest: that isn't recovered.
#[test]
fn only_a_long_rest_well_above_empty_clears_it() {
    let cases: [(&str, fn(&mut Rig)); 3] = [
        ("while charging", |r| {
            r.sim.cells = HEALTHY;
            charge(r, 30 * MIN, 20);
        }),
        ("rest too short", |r| rest(r, HEALTHY, LOW_CELL_RECOVERED_MS - 20_000)),
        ("too low at rest", |r| rest(r, [3400, 3050, 3400], 30 * MIN)),
    ];
    for (name, between) in cases {
        let mut r = low();
        charge(&mut r, 45 * MIN, 20);
        between(&mut r);
        r.sim.cells = LOW;
        r.run(3_000);
        charge(&mut r, 17 * MIN, 20);
        assert_eq!(frame(&r).stop, WONT, "{name}");
    }
}

#[test]
fn a_count_that_cannot_be_read_or_kept_allows_no_low_charge() {
    let mut r = Rig::new(LOW);
    r.flash.fail_reads = true;
    let mut r = r.boot();
    assert_eq!(r.run(20_000), 0);

    // Writing fails for good after a while: at most the minute that was running.
    let mut r = low();
    charge(&mut r, 3 * MIN + 1_000, 10);
    r.flash.fail_writes = usize::MAX;
    let on = charge(&mut r, 20 * MIN, 10);
    assert!(on <= MIN + 100, "{on} ms");
    assert_eq!(frame(&r).stop, 0);
    // It goes on once writing works again.
    r.flash.fail_writes = 0;
    r.run(10_000);
    assert_eq!(r.sim.charge_ma(), LOW_CELL_CHARGE_MA);
}

/// Losing power while a minute is being written must not make the count smaller.
#[test]
fn a_broken_entry_counts_as_a_minute() {
    let mut r = low();
    charge(&mut r, 30 * MIN + 1_000, 10);
    let n = r.flash.low_charge_entries();
    r.flash.corrupt_low_charge(n - 1);
    r.restart_firmware();
    r.run(5_000);
    let on = charge(&mut r, 40 * MIN, 10);
    assert!(on <= (LIMIT_MIN as u32 - 30) * MIN + 1_000, "{on} ms");
    is_done_for(&mut r);
}
