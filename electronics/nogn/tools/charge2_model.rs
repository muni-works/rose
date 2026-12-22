//! OUT OF DATE since 2026-12-22: written for the old two switches U19 and U48 with a current sensor. The new charger and its start test are in HEAD_LFP.md. Has to be rewritten before R1062 is fitted.
//! Tests for the second charging stop, tools/charge_rules.rs, with the pack, its data line, both switches, the computer and the current sensor around it.
//! Run: rustc -O -o /tmp/charge2_model tools/charge2_model.rs && /tmp/charge2_model
//! The pack's frame and timing come from hart's firmware on main (0xAA, agreed). Nothing here is measured.
#[path = "charge_rules.rs"] mod charge_rules;
use charge_rules::*;

#[derive(Clone, Copy)]
struct Cell { mv: [u16; 3], ma_base: i32, faults: u16, hot: i8, cold: i8, stop: u8, state: u8 }
const GOOD: Cell = Cell { mv: [3600, 3610, 3590], ma_base: 0, faults: 0, hot: 25, cold: 23, stop: 0, state: WANTS };

/// line: 0 good, 1 dead, 2 one bit wrong in each frame, 3 old magic, 4 the count stands still while the rest changes, also bit 1 beside it, 8 only the count changes, 9 three of four frames broken at random, 5 noise, 6 framing errors, 7 first half of each frame only
/// pc: 0 does its part, 1 leaves U19 on for good, 2 hangs after `hang`: U19 opens
struct W { c: Charge2, t: u32, p: Cell, line: u8, wire: [u8; LEN], s48: bool, s19: bool, pc: u8, hang: u32, source: bool, run: bool, person: bool, stuck: u8, contact: bool, dead_pack: bool,
    pin: bool, on19: bool, supplied: u32, flow: bool, since: u32, last: At, closings: u32, on_ms: u32, rnd: u32, frozen: bool, lag: u32, hold: u32, late: u32 }
impl W {
    fn new() -> Self { W { c: Charge2::new(), t: 0, p: GOOD, line: 0, wire: [0; LEN], s48: false, s19: false, pc: 0, hang: u32::MAX, source: true, run: true, person: false, stuck: 0, contact: true, dead_pack: false,
        pin: false, on19: false, supplied: 0, flow: false, since: 0, last: At::Off, closings: 0, on_ms: 0, rnd: 7, frozen: false, lag: 0, hold: 0, late: 0 } }
    fn frame(&mut self) { let p = self.p; let mut b = [0u8; LEN]; b[0] = if self.line == 3 { 0xA9 } else { MAGIC }; b[1] = 50; b[2] = 96;
        for (k, v) in p.mv.iter().enumerate() { b[3 + 2 * k..5 + 2 * k].copy_from_slice(&v.to_le_bytes()) }
        let ma = p.ma_base + if self.flow { 380 } else { 0 } + if self.line == 8 { 0 } else { (self.t / 100 % 7) as i32 };
        b[9..13].copy_from_slice(&ma.to_le_bytes()); b[21..23].copy_from_slice(&p.faults.to_le_bytes()); b[23] = p.hot as u8; b[24] = p.stop; b[26] = p.state | if self.line == 4 { 0x30 | (self.t / 100 % 2) as u8 * 2 } else { (self.t / 100 % 16) as u8 * 16 }; b[28] = p.cold as u8;
        b[LEN - 1] = b[..LEN - 1].iter().fold(0, |c, &x| crc8(c, x)); if self.line == 9 && self.rnd >> 30 != 0 { b[5] ^= 1 } if self.line == 2 { b[(self.t / 100 % 30) as usize] ^= 1 << (self.t / 100 % 8) } self.wire = b }
    fn ms(&mut self) { self.t += 1; let k = (self.t % 100) as usize; if k == 1 { self.frame() }
        self.rnd = self.rnd.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = if self.line == 7 { 15 } else { LEN }; let mut byte = if (1..=n).contains(&k) && self.line != 1 && self.contact { Some(self.wire[k - 1]) } else { None };
        if (45..49).contains(&k) { byte = Some(MAGIC) } // the head's own answers on the same wire
        if self.line == 5 { byte = if self.rnd >> 28 > 3 { Some((self.rnd >> 16) as u8) } else { None } }
        // the computer: U19 on as soon as the pack may be charged, opens it for 100 ms, 500 ms after the chip said so. It hears with up to 100 ms delay
        if self.c.at != self.last { self.last = self.c.at; self.since = 0 } else { self.since += 1 }
        self.on19 = match self.pc { 1 => true, _ if self.t > self.hang => false, _ => !(self.last == At::Test19 && (550 + self.late..660 + self.late).contains(&self.since) || self.last == At::Gap19 && self.since < 60) };
        let sup = self.source && self.contact && (self.pin || self.s48) && (self.on19 || self.s19); self.supplied = if sup { self.supplied + 1 } else { 0 };
        let real = self.supplied > 350 && !self.dead_pack; self.flow = real;
        self.hold = if real { self.lag } else { self.hold.saturating_sub(1) }; let real = real || self.hold > 0; let flow = match self.stuck { 1 => true, 2 => false, _ => real };
        let was = self.pin; let on = self.c.ms(In { byte, err: self.line == 6 && k == 10, flow, run: self.run, person: self.person }); self.person = false;
        if !self.frozen { self.pin = on } if self.pin && !was { self.closings += 1 } if self.pin { self.on_ms += 1 } }
    fn run(&mut self, ms: u32) -> &mut Self { for _ in 0..ms { self.ms() } self }
    /// ms until the pin opens, up to `max`
    fn opens(&mut self, max: u32) -> u32 { for n in 1..=max { self.ms(); if !self.pin { return n } } max + 1 }
}
fn main() {
    let mut fails = 0; let mut ok = |n: &str, p: bool| { println!("{} {}", if p { "ok  " } else { "FAIL" }, n); if !p { fails += 1 } };
    let go = |f: &dyn Fn(&mut W)| { let mut w = W::new(); f(&mut w); w.run(20_000); w };
    let w = go(&|_| {}); ok("healthy: tests pass and it charges", w.c.at == At::On && w.flow && w.closings == 2);
    let mut w = W::new(); w.run(900); ok("nothing closes in the first second", w.closings == 0);

    for (n, l) in [("dead line", 1), ("one wrong bit in every frame", 2), ("frame of an older pack, 0xA9", 3), ("noise", 5), ("framing error in every frame", 6), ("frames that end halfway", 7)] {
        let w = go(&|w| w.line = l); ok(&format!("{}: never closes", n), w.closings == 0);
        let mut w = go(&|_| {}); w.line = l; let t = w.opens(3000); ok(&format!("{} while charging: open after {} ms, 1.1 s at most", n, t), t <= 1101 && { w.run(20_000); !w.pin }) }
    let mut w = go(&|_| {}); w.line = 4; let t = w.opens(9000); ok(&format!("pack's count stands still: open after {} ms", t), t <= 1131); w.run(100_000); ok("and stays open", !w.pin);
    let w = go(&|w| w.line = 4); ok("count stands still from the start: never closes", w.closings == 0);
    let mut w = go(&|_| {}); w.line = 1; w.run(5_000); w.line = 4; w.run(60_000); ok("data gone, then a pack whose count stands still: never closes", w.closings == 2);
    let mut w = W::new(); w.line = 9; w.run(3_600_000); ok(&format!("three of four frames broken for an hour: {} closings", w.closings), (1..=120).contains(&w.closings));
    let mut w = go(&|w| w.line = 8); w.run(600_000); ok("steady charge, only the count changes: runs on for 10 min (hart)", w.c.at == At::On && w.closings == 2);
    let mut w = W::new(); while w.c.at != At::Test48 { w.ms() } w.p.state = 0; w.run(20_000); let shut = !w.pin && w.c.at == At::Off; w.p.state = WANTS; w.run(20_000); ok("pack stops asking during the start, over 4.10 V: no fault, starts again when it asks (hart)", shut && w.c.at == At::On);

    let bad: [(&str, fn(&mut Cell)); 18] = [("pack doesn't ask", |p| p.state = 0), ("battery swap accepted", |p| p.state |= SWAP), ("pack stopped", |p| p.stop = 0x81), ("over-voltage fault", |p| p.faults = 1), ("unknown fault bit", |p| p.faults = 1 << 15), ("over- and undervoltage", |p| p.faults = 3),
        ("cell over 4.2 V", |p| p.mv[1] = 4201), ("cell under 2.0 V", |p| p.mv[2] = 1999), ("46 degC", |p| p.hot = 46), ("under 0 degC", |p| p.cold = -1), ("broken sensor", |p| { p.hot = -128; p.cold = -128 }), ("only the cold value broken", |p| p.cold = -128), ("coldest over hottest", |p| p.cold = 40),
        ("hart's stop 11, low cell charged for 60 minutes", |p| { p.stop = 0x8B; p.faults = 1 << 13 }), ("hart's stop 11 without its fault bit", |p| p.stop = 0x8B), ("hart's fault bit 13 alone", |p| p.faults = 1 << 13), ("3 A into the pack", |p| p.ma_base = 3000), ("700 mA into a low cell", |p| { p.ma_base = 700; p.mv[0] = 2900 })];
    for (n, f) in bad { let w = go(&|w| f(&mut w.p)); ok(&format!("{}: never closes", n), w.closings == 0); let mut w = go(&|_| {}); f(&mut w.p); let t = w.opens(3000); ok(&format!("  while charging: open after {} ms", t), t <= 131 && { w.run(20_000); !w.pin }) }
    for (n, f) in [("undervoltage alone", (|p| p.faults = UVP) as fn(&mut Cell)), ("limits just met", |p| { p.mv = [4200, 2000 + 1000, 4100]; p.hot = 45; p.cold = 0 }), ("reason of an older stop, pack restarted", |p| p.stop = 0x01), ("low cell", |p| p.mv[0] = 2500), ("head draws 2 A from the pack", |p| p.ma_base = -2000)] { let w = go(&|w| f(&mut w.p)); ok(&format!("{}: charges", n), w.c.at == At::On) }

    let w = go(&|w| w.s48 = true); ok("U48 shorted: found before it closes", w.c.at == At::Fault48 && w.closings == 0);
    let mut w = W::new(); w.run(1400); w.s48 = true; w.run(20_000); ok("U48 shorts during the start, before its test: found", w.c.at == At::Fault48 && !w.pin);
    let mut w = go(&|_| {}); w.s48 = true; w.p.state = 0; w.run(1000); ok("U48 shorted while charging: found when it should open", w.c.at == At::Fault48);
    let mut w = go(&|w| w.s19 = true); w.run(130_000); ok("U19 shorted: found at the third try, U48 open", w.c.at == At::Fault19 && !w.pin && w.closings == 6 && w.on_ms < 9_000);
    let mut w = go(&|w| w.pc = 1); w.run(130_000); ok("computer never opens U19: no charge", w.c.at == At::Fault19 && !w.pin);
    let mut w = go(&|w| w.s19 = true); w.run(4_000_000); ok("then not again by itself", w.closings == 6);
    let mut w = go(&|w| w.late = 400); let first = w.c.at == At::Pause; w.late = 0; w.run(60_000); ok("computer opens U19 0.4 s late once: no fault, charges a minute later", first && w.c.at == At::On);
    let mut w = W::new(); w.late = 400; let mut good = true; for _ in 0..2 { w.run(70_000); w.late = 0; w.run(80_000); good &= w.c.at == At::On; w.p.state = 0; w.run(1000); w.p.state = WANTS; w.late = 400 } ok("late twice, charges, late twice again: no fault", good);
    let mut good = true; for lag in 1..=9 { let mut w = go(&|w| w.lag = lag); w.p.state = 0; w.run(1000); good &= w.c.at == At::Off; w.p.state = WANTS; w.run(20_000); good &= w.c.at == At::On } ok("sensor lags 1 to 9 ms: a normal end of charge isn't a shorted U48 (audit)", good);
    let mut w = go(&|w| w.s19 = true); w.run(4_000_000); w.person = true; w.s19 = false; w.run(20_000); ok("after a person did something it is", w.c.at == At::On);
    let w = go(&|w| w.stuck = 1); ok("sensor always says current: no charge", w.c.at == At::Fault48 && w.closings == 0);
    let w = go(&|w| w.stuck = 2); ok("sensor never says current: no charge", w.c.at == At::Pause && !w.pin && w.on_ms <= 1001);
    let mut w = go(&|_| {}); w.stuck = 2; let t = w.opens(100); ok(&format!("sensor dies while charging: open after {} ms", t), t <= 11);
    let mut w = go(&|_| {}); w.contact = false; let t = w.opens(100); ok(&format!("plug pulled: open after {} ms", t), t <= 11);
    let mut w = go(&|_| {}); w.hang = 0; let t = w.opens(100); ok(&format!("computer hangs, U19 opens: open after {} ms", t), t <= 11);
    let mut w = go(&|_| {}); w.run = false; ok("latch rules say off: open in the same pass", w.opens(100) == 1); w.run(20_000); ok("and stays open", !w.pin);
    let mut w = W::new(); w.dead_pack = true; w.run(3_600_000 * 3); ok(&format!("no current ever: {} closings in 3 h, {} s in all", w.closings, w.on_ms / 1000), w.closings <= 20 && w.on_ms <= 21_000);

    // any time without supply during the start: never charging without both tests
    let mut bad = 0; let mut healed = 0; for at in (0..6000).step_by(7) { for len in [5, 30, 400, 3000] { let mut w = W::new(); let (mut t48, mut t19) = (false, false); for t in 0..at + len + 75_000 { w.source = !(at..at + len).contains(&t); w.ms();
        match w.c.at { At::Test48 => t48 = true, At::Gap19 => t19 = true, At::Off | At::Pause => { t48 = false; t19 = false } At::On if !(t48 && t19) => bad += 1, _ => {} } } if w.c.at == At::On { healed += 1 } } }
    ok(&format!("supply gone at any moment, 3432 cases: never On without both tests, {} charge again within 75 s", healed), bad == 0 && healed == 3432);
    // U19 shorted and the pack stops by itself for 0.1 s at a random moment
    let mut wrong = 0; let mut n = 0; for at in 1000..4500 { n += 1; let mut w = W::new(); w.s19 = true; w.run(at); w.source = false; w.run(100); w.source = true; w.run(15_000); if w.c.at == At::On { wrong += 1 } }
    println!("     U19 shorted, pack pauses once by itself at {} different moments of the start: missed in {}", n, wrong); ok("missed only inside the 0.6 s window", wrong <= 601);

    let mut w = go(&|w| { w.p.mv[0] = 2500; }); for _ in 0..70 { w.run(60_000); } let min = w.on_ms as f64 / 6e4; ok(&format!("low cell that never recovers: open after {:.1} min", min), !w.pin && min < 65.2);
    for _ in 0..10 { w.contact = false; w.run(61_000); w.contact = true; w.run(30_000); } ok("data gone for a minute doesn't clear that (audit)", !w.pin);
    let mut tot = vec![]; for _ in 0..5 { w.person = true; w.run(4_200_000); tot.push((w.on_ms as f64 / 6e4).round() as u32) } ok(&format!("the pack comes back again and again: {:?} min in all", tot), tot == [130, 195, 195, 195, 195]);
    w.p.mv[0] = 3200; w.p.state = 0; w.run(REST + 2_000); w.p.state = GOOD.state; w.p.mv[0] = 2500; w.run(20_000); ok("a cell that recovers, or another pack that isn't empty, clears it", w.pin);
    let mut w = W::new(); w.p.mv[0] = 2500; let mut flash = Some(0u8); for _ in 0..60 { for _ in 0..7 * 60_000 { w.ms(); flash = Some(w.c.low_steps()) } w.c = Charge2::new(); w.c.stored_low(flash); w.pin = false } ok(&format!("chip restarts every 7 min: {} min in all", w.on_ms / 60_000), (55 * 60_000..=65 * 60_000 + 1).contains(&w.on_ms));
    let mut w = W::new(); w.p.mv[0] = 2500; w.c.stored_low(Some(100)); w.run(20_000); let on = w.pin; w.run(9_000_000); ok("restart after a person gave more time: goes on, 30 min left of 130", on && !w.pin && (29..=30).contains(&(w.on_ms / 60_000)));
    // a leaking cell: 30 min low, then 3.15 V while it charges for 5 min, then the plug is out for 10 min and it reads 2.9 V
    let mut w = W::new(); let mut low = 0; for _ in 0..8 { w.contact = true; w.p.mv[0] = 2700; let a = w.on_ms; w.run(1_800_000); low += w.on_ms - a; w.p.mv[0] = 3150; w.run(300_000); w.p.mv[0] = 2900; w.contact = false; w.run(600_000); } ok(&format!("cell that only reads 3.15 V while charging clears nothing: {} min low in all", low / 60_000), low <= LOW_MAX + 1);
    let mut w = W::new(); w.c.stored_low(Some(65)); w.p.mv[0] = 3150; w.p.state = 0; w.run(REST - 5_000); let kept = w.c.low_steps() == 65; w.run(10_000); ok("3.15 V at rest: cleared after ten minutes, not before", kept && w.c.low_steps() == 0);
    let mut w = W::new(); w.c.stored_low(Some(65)); w.p.mv[0] = 3150; w.p.state = 0; w.p.ma_base = 300; w.run(2 * REST); ok("3.15 V with 0.3 A flowing in although U48 is off: not cleared", w.c.low_steps() == 65);
    let mut w = W::new(); w.c.stored_low(Some(65)); w.p.mv[0] = 3150; w.p.state = 0; w.line = 4; w.run(2 * REST); ok("3.15 V from a hung pack: not cleared", w.c.low_steps() == 65);
    let mut w = go(&|w| { w.p.mv[0] = 3150; w.p.ma_base = -2000; }); w.c.stored_low(Some(65)); w.run(2 * REST); ok("3.15 V while charging, the head draws more than comes in: not cleared", w.pin && w.c.low_steps() == 65);
    let mut w = W::new(); w.c.stored_low(Some(65)); w.p.mv[0] = 3150; w.p.state = 0; w.line = 1; w.run(5_000); w.line = 0; w.run(REST - 60_000); w.line = 1; w.run(5_000); w.line = 0; w.run(REST - 60_000); ok("rest with a gap in the data starts again", w.c.low_steps() == 65);
    let mut w = W::new(); w.p.mv[0] = 2500; w.c.stored_low(None); w.run(60_000); let shut = w.closings == 0; w.p.mv[0] = 3600; w.run(20_000); ok("flash unreadable: no charge on a low cell, a good pack still charges", shut && w.pin);
    let mut w = go(&|w| { w.p.mv[0] = 2500; }); w.run(3_000_000); w.p.mv[0] = 3200; w.p.state = 0; w.run(REST + 2_000); w.p.state = GOOD.state; w.p.mv[0] = 2500; w.run(3_000_000); ok("a cell that recovers starts the time again", w.pin);

    let mut w = go(&|_| {}); w.c = Charge2::new(); w.pin = false; w.run(900); ok("chip resets while charging: open, no shortcut", !w.pin); w.run(20_000); ok("then the whole start again", w.c.at == At::On && w.closings == 4);
    // U19's gap has to be a real one: current away for 12 ms inside the window doesn't count
    let mut c = W::new(); while c.c.at != At::Test19 { c.ms() } c.s19 = true; c.run(400); let mut n = 0; while n < 12 { c.source = false; c.ms(); n += 1 } c.source = true; c.supplied = 351; c.ms(); let early = c.c.at; c.run(200); ok("U19's test: a gap of 12 ms isn't one", early == At::Pause && c.c.at == At::Pause);
    let mut c = W::new(); c.frame(); let good = c.wire; let feed = |lead: Option<u8>| { let mut rx = Rx::new(); rx.ms(lead, false); let mut got = false; for b in good { got |= rx.ms(Some(b), false).is_some() } got }; ok("a frame counts only after silence", feed(None) && !feed(Some(0x55)));
    // random bytes straight into the receiver
    let mut rx = Rx::new(); let mut r = 1u64; let mut hits = 0; for _ in 0..20_000_000u32 { r ^= r << 13; r ^= r >> 7; r ^= r << 17; let b = if r >> 40 & 63 == 0 { None } else { Some((r >> 20) as u8) }; if rx.ms(b, false).map_or(false, |p| p.ok()) { hits += 1 } } ok("20 million random bytes: no frame that allows charging", hits == 0);
    println!("\n{} failed", fails); if fails > 0 { std::process::exit(1) }
}
