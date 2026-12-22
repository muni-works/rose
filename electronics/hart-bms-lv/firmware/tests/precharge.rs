//! The main FETs must never close into a bus that hasn't risen. Simulated chip and bus, 1.5 kOhm precharge, 50.4 V pack.

use hart_bms_fw::precharge::{Precharge, BODY, HEAD, OFF_MS};

const PACK: f64 = 50.4;
const R40: f64 = 1_500.0;

/// The chip's precharge as TI describes it: closes on voltage (checked every 250 ms), or on its own timeout if one is set.
struct Bench {
    /// PDSG_EN. Off, the chip closes the main FETs straight away.
    enabled: bool,
    timeout_ms: u32,
    delta: f64,
    uf: f64,
    /// Load that takes over once the bus reaches this voltage, as nerv's 5 V converter does at about 6 V.
    stall: Option<f64>,
    bus: f64,
    on_ms: u32,
    closed_at: Option<f64>,
}

impl Bench {
    fn new(uf: f64, stall: Option<f64>) -> Self {
        let set = BODY.settings();
        let at = |a| set.iter().find(|s| s.0 == a).unwrap().1;
        Self { enabled: at(0x9308) & 0x10 != 0, timeout_ms: at(0x930E) as u32 * 10, delta: at(0x930F) as f64 / 100.0, uf, stall, bus: 0.0, on_ms: 0, closed_at: None }
    }

    /// One millisecond.
    fn step(&mut self, allowed: bool) -> bool {
        if !allowed {
            (self.on_ms, self.closed_at, self.bus) = (0, None, 0.0);
            return false;
        }
        self.on_ms += 1;
        self.bus += (PACK - self.bus) / R40 / (self.uf * 1e-6) * 1e-3;
        self.bus = self.stall.map_or(self.bus, |v| self.bus.min(v));
        let by_voltage = self.on_ms % 250 == 0 && self.bus >= PACK - self.delta;
        let by_timer = self.timeout_ms > 0 && self.on_ms >= self.timeout_ms;
        if self.closed_at.is_none() && (!self.enabled || by_voltage || by_timer) {
            self.closed_at = Some(self.bus);
        }
        self.closed_at.is_some()
    }
}

fn run(b: &mut Bench, mut p: Precharge, from: u32, ms: u32) -> Precharge {
    for t in from..from + ms {
        let closed = b.step(p.fets_allowed());
        p = p.poll(&BODY, t, closed);
    }
    p
}

fn started() -> Precharge {
    let p = Precharge::Off { since: 0 }.start(OFF_MS);
    assert!(p.fets_allowed());
    p
}

#[test]
fn bus_that_never_rises_stays_off_and_is_reported() {
    for stall in [0.0, 6.0, 40.0] {
        let mut b = Bench::new(55.0, Some(stall));
        let p = run(&mut b, started(), OFF_MS, 60_000);
        assert!(p.failed() && !p.fets_allowed(), "stalled at {stall} V");
        assert_eq!(b.closed_at, None, "stalled at {stall} V");
    }
}

#[test]
fn bus_that_rises_slowly_closes_only_once_it_is_up() {
    for uf in [5.0, 55.0, 107.0, 300.0] {
        let mut b = Bench::new(uf, None);
        let p = run(&mut b, started(), OFF_MS, BODY.limit_ms);
        assert_eq!(p, Precharge::Closed, "{uf} uF");
        assert!(b.closed_at.unwrap() >= PACK - 2.5, "{uf} uF");
    }
}

#[test]
fn bus_too_slow_for_the_limit_is_given_up_not_forced() {
    let mut b = Bench::new(1_000.0, None);
    let p = run(&mut b, started(), OFF_MS, 60_000);
    assert!(p.failed() && b.closed_at.is_none());
}

#[test]
fn giving_up_ends_only_by_a_deliberate_start_after_the_off_time() {
    let p = Precharge::GaveUp { since: 5_000 };
    assert!(p.poll(&BODY, 100_000, false).failed());
    assert!(p.start(5_000 + OFF_MS - 1).failed());
    assert!(p.start(5_000 + OFF_MS).fets_allowed());
}

#[test]
fn neither_board_uses_the_chips_timer() {
    for r in [HEAD, BODY] {
        let [fet_options, timeout, delta] = r.settings();
        assert_eq!(fet_options, (0x9308, 0x1D, 1), "precharge on, the rest as TI ships it");
        assert_eq!(timeout, (0x930E, 0, 1));
        assert!(delta.1 > 0 && delta.1 <= 255, "one byte, and 0 would turn the voltage check off");
    }
}

/// The planted fault: with TI's own timer on, the bench must catch the FETs closing into a low bus.
#[test]
fn bench_catches_a_chip_timer_left_on() {
    let mut b = Bench::new(55.0, Some(6.0));
    b.timeout_ms = 500;
    run(&mut b, started(), OFF_MS, 1_000);
    assert!(b.closed_at.is_some_and(|v| v < PACK - 2.5));
}

/// Same, with precharge never switched on (PDSG_EN, off as shipped).
#[test]
fn bench_catches_precharge_left_off() {
    let mut b = Bench::new(55.0, None);
    b.enabled = false;
    run(&mut b, started(), OFF_MS, 10);
    assert!(b.closed_at.is_some_and(|v| v < PACK - 2.5));
}
