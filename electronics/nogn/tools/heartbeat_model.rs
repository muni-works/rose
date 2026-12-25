//! Tests for the heartbeat chip's rules, with the ESTOP line, the module and the torso around it.
//! Run: rustc -O -o /tmp/heartbeat_model tools/heartbeat_model.rs && /tmp/heartbeat_model
#[path = "heartbeat_rules.rs"] mod heartbeat_rules;
use heartbeat_rules::*;

/// q800, q59: that switch is stuck on. The module toggles only after it has seen "chip is waiting" or "test passed" (`polite`).
struct W { hb: Hb, t: u32, loop_ok: bool, frozen: bool, period: u32, toggling: bool, polite: bool, torso: bool, q800: bool, q59: bool, bus_off: bool, hot: bool, hot_ms: u32, since: u32, own: bool, cnt: u16,
    low: bool, low_ms: u32, longest: u32, frames: u32, last: [u8; 8] }
impl W {
    fn new() -> Self { W { hb: Hb::new(), t: 0, loop_ok: true, frozen: false, period: 10, toggling: true, polite: true, torso: true, q800: false, q59: false, bus_off: false, hot: false, hot_ms: 0, since: 999, own: false, cnt: 0,
        low: false, low_ms: 0, longest: 0, frames: 0, last: [0; 8] } }
    fn run(&mut self, ms: u32) -> &mut Self { for _ in 0..ms { self.t += 1;
        let due = self.t % self.period == 0; if due && self.loop_ok && !self.frozen { self.cnt = self.cnt.wrapping_add(1) }
        let tog = due && self.loop_ok && self.toggling && (!self.polite || matches!(self.hb.at, At::WaitToggle | At::Ready));
        self.since = if tog { 0 } else { self.since + 1 };
        self.low = (self.since < 61 || self.q800) && (self.own || self.q59) && self.torso; if self.low { self.low_ms += 1; self.longest = self.longest.max(self.low_ms) } else { self.low_ms = 0 }
        // 48 V on the wire: both switches carry current, but the line reads high
        if self.hot { if self.low { self.hot_ms += 1 } self.low = false }
        let o = self.hb.ms(In { counter: if due && (self.loop_ok || self.frozen) { Some(self.cnt) } else { None }, toggle: tog, line_high: !self.low && self.torso, bus_off: self.bus_off });
        self.own = o.own; if o.rejoin { self.bus_off = false } if let Some(f) = o.frame { self.frames += 1; self.last = f } } self }
}
fn main() {
    let mut fails = 0; let mut ok = |n: &str, p: bool| { println!("{} {}", if p { "ok  " } else { "FAIL" }, n); if !p { fails += 1 } };
    let mut w = W::new(); w.run(3000); ok("healthy: run after the test and a second of fresh counters", w.low && w.hb.run && w.last[4] & 7 == 3);
    let mut w = W::new(); w.run(1100); ok("not before", !w.low && w.longest == 0);
    let mut w = W::new(); w.run(3000); w.loop_ok = false; w.run(39); let a = w.low; let mut told = 0; for n in 40..60 { w.run(1); if told == 0 && w.last[4] & 1 == 0 { told = n } } ok("control loop stops: stop and a message 40 to 41 ms after its last counter", a && !w.low && (40..=41).contains(&told)); ok("and the heartbeat goes on, with the quiet time", { let f = w.frames; w.run(100); w.frames > f && u16::from_le_bytes([w.last[2], w.last[3]]) > 100 });
    w.run(70_000); ok("quiet time stops at its maximum, doesn't wrap", u16::from_le_bytes([w.last[2], w.last[3]]) == u16::MAX);
    let mut w = W::new(); w.run(3000); w.frozen = true; w.run(65); ok("same counter value sent again and again: stop", !w.low);
    let mut w = W::new(); w.run(3000); w.period = 30; w.run(3000); ok("loop at 30 ms: still runs", w.low); w.period = 45; w.run(200); let mut any = false; for _ in 0..3000 { w.run(1); any |= w.hb.run } ok("loop at 45 ms: stop, no flicker", !any);
    let mut w = W::new(); w.period = 5; w.run(3000); let mut all = true; for _ in 0..50 { w.loop_ok = false; w.run(20); w.loop_ok = true; for _ in 0..200 { w.run(1); all &= w.hb.run && w.low } } ok("rose's plan, 5 ms loop with pauses of 20 ms: runs through", all);
    let mut w = W::new(); w.run(3000); w.toggling = false; w.run(70); ok("module's own toggle stops: stop, whatever this chip says", w.hb.run && !w.low);
    let mut w = W::new(); w.q800 = true; w.run(5000); ok("module's switch stuck on: found, line low for 2 ms at most", w.hb.at == At::Fault && w.longest <= 2 && w.last[4] & 4 != 0);
    let mut w = W::new(); w.q59 = true; w.run(5000); ok("this chip's switch stuck on: found before it runs", w.hb.at == At::Fault); println!("     line low for {} ms", w.longest);
    let mut w = W::new(); w.q800 = true; w.q59 = true; w.run(5000); ok("both stuck: never gets past the first step", !w.hb.run && w.hb.at == At::WaitQuiet);
    let mut w = W::new(); w.run(3000); w.q59 = true; w.loop_ok = false; w.toggling = false; w.run(500); ok("its switch sticks while running, module stops: line still goes to stop", !w.low);
    let mut w = W::new(); w.run(3000); w.q59 = true; w.q800 = true; w.loop_ok = false; w.run(500); ok("both stick while running: reported as fault", w.hb.at == At::Fault);
    let mut w = W::new(); w.torso = false; w.run(5000); ok("no torso: waits", w.hb.at == At::WaitQuiet && !w.hb.run); w.torso = true; w.run(3000); ok("then starts", w.low);
    let mut w = W::new(); w.run(3000); w.hb = Hb::new(); w.own = false; w.run(1); ok("chip resets while running: line to stop at once", !w.low); w.run(3000); ok("test again, then run. nerv still needs a person to enable", w.low);
    let mut w = W::new(); w.polite = false; w.run(5000); ok("module toggles without waiting for the test: no run", !w.hb.run && w.longest == 0);
    // toggling begins too early, at any moment, for good or as one burst, with a healthy counter
    let (mut worst, mut early, mut refused) = (0, false, 0); for at in 0..400 { for burst in [1, 15, 100, 9999] { for period in [1, 5, 10] {
        let mut w = W::new(); w.period = period; w.polite = false; w.toggling = false; w.run(at); w.toggling = true;
        for n in 0..2500 { if n == burst { w.toggling = false } w.run(1); if w.low && !w.hb.run { worst = worst.max(w.low_ms) } early |= w.hb.run && (w.hb.at != At::Ready || w.t < 1000) } if !w.hb.run { refused += 1 } } } }
    ok("toggling begins too early, 4800 cases: never \"run\" before the test, line low for 2 ms at most", !early && worst <= 2 && refused > 0); println!("     line low for {} ms at most, {} starts refused", worst, refused);
    let mut w = W::new(); w.run(3000); w.bus_off = true; let f = w.frames; w.run(900); ok("bus off: no heartbeat, ESTOP at stop", w.frames == f && !w.low); w.run(200); ok("one try after a second, counted, no run yet", !w.bus_off && w.last[5] == 1 && !w.hb.run); w.run(1500); ok("runs again after a steady second, count stays visible", w.low && w.last[5] == 1);
    ok("checksum finds every single flipped bit", { let f = w.last; (0..64).all(|b| { let mut g = f; g[b / 8] ^= 1 << (b % 8); crc8(&g[..7]) != g[7] }) });
    let mut worst = 0; let mut all = true; for period in [1, 5, 10, 14] { for at in 0..60 { let mut w = W::new(); w.period = period; w.run(3000 + at); w.hot = true; w.run(3000); worst = worst.max(w.hot_ms); all &= w.hb.at == At::Fault && w.last[4] & 5 == 4 } }
    ok("48 V on the ESTOP wire at \"run\": opened for good within 7 ms and reported", all && worst <= 7); println!("     current through R837 for {} ms at most, plus about 1 ms for Q59's pump", worst);
    let mut w = W::new(); w.hot = true; w.run(5000); ok("48 V there before the start: opened as soon as it runs, once", w.hot_ms <= 7);
    let mut w = W::new(); w.period = 20; w.run(3000); ok("slowest toggle allowed, 20 ms: no false alarm", w.low && w.hb.at == At::Ready);
    println!("\n{} failed", fails); if fails > 0 { std::process::exit(1) }
}
