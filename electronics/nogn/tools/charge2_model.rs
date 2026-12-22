//! Tests for the charging stop, tools/charge_rules.rs, with the charger's circuit, the pack, its data line and its "may charge" line around it.
//! Run: rustc -O -o /tmp/charge2_model tools/charge2_model.rs && /tmp/charge2_model
//! The circuit is a few states by hand, from the values in nogn.loon. The pack's frame is agreed with hart on paper, how its line comes on is my proposal. Nothing here is measured.
#[path = "charge_rules.rs"] mod charge_rules;
use charge_rules::*;

#[derive(Clone, Copy)]
struct Cell { mv: [u16; 3], ma: i32, faults: u16, hot: i8, cold: i8, stop: u8, state: u8 }
const GOOD: Cell = Cell { mv: [3300, 3310, 3290], ma: 0, faults: 0, hot: 25, cold: 23, stop: 0, state: WANTS | OUTPUT };

/// Faults in the circuit
#[derive(Clone, Copy, PartialEq, Debug)]
enum F { None, S48, U54Dead, D68Open, U48Open, Q72Short, Q72Open, LatchOpen }
/// data: 0 good, 1 dead, 2 one bit wrong in each frame, 3 old 30 byte frame, 4 the count stands still, 5 noise, 6 framing errors, 7 first half only, 9 three of four frames broken at random
/// line: what the pack does with "may charge": 0 as proposed (on 5 s after it asks, off for 5 s after 10 s without current), 1 always on, 2 never
struct W { c: Charge, t: u32, p: Cell, data: u8, line: u8, f: F, v12: bool, run: bool, quiet: bool, press: bool, pack: bool, over: bool,
    wire: [u8; 64], rnd: u32, on: Out, chg: f64, trip: bool, clear: u32, vbat: f64, lit: bool, lt: u32, dry: u32, amp: bool, closings: u32, on_ms: u32, was: bool, bad: u32, blocked: bool, away: u32, early: u32, most: u32, /** talks, but its switches are open */ open: bool, /** ms, an open contact empties */ down: f64, part: f64 }
impl W {
    fn new() -> Self { W { c: Charge::new(), t: 0, p: GOOD, data: 0, line: 0, f: F::None, v12: true, run: true, quiet: false, press: false, pack: true, over: false,
        wire: [0; 64], rnd: 7, on: Out::default(), chg: 0.0, trip: false, clear: 0, vbat: 9.9, lit: false, lt: 0, dry: 0, amp: false, closings: 0, on_ms: 0, was: false, bad: 0, blocked: false, away: 0, early: 0, most: 0, open: false, down: 800.0, part: 1.0 } }
    fn frame(&mut self) { let p = self.p; let mut b = [0u8; 64]; let len = if self.data == 3 { 30 } else { LEN }; b[0] = MAGIC; b[1] = 50; b[2] = 96;
        for (k, v) in p.mv.iter().enumerate() { b[3 + 2 * k..5 + 2 * k].copy_from_slice(&v.to_le_bytes()) }
        let ma = p.ma + if self.amp { 700 } else { 0 }; b[9..13].copy_from_slice(&ma.to_le_bytes()); b[21..23].copy_from_slice(&p.faults.to_le_bytes()); b[23] = p.hot as u8; b[24] = p.stop;
        b[26] = p.state | if self.data == 4 { 0x30 } else { (self.t / 100 % 16) as u8 * 16 }; b[28] = p.cold as u8; if len == LEN { b[30] = if self.lit { LINE } else { 0 } }
        b[len - 1] = b[..len - 1].iter().fold(0, |c, &x| crc8(c, x)); if self.data == 9 && self.rnd >> 30 != 0 { b[5] ^= 1 } if self.data == 2 { b[(self.t / 100 % 32) as usize] ^= 1 << (self.t / 100 % 8) } self.wire = b }
    fn ms(&mut self) { self.t += 1; let k = (self.t % 100) as usize; self.rnd = self.rnd.wrapping_mul(1664525).wrapping_add(1013904223);
        // the pack: its line, and 0.7 A if it is on
        self.away = if self.pack { 0 } else { self.away + 1 }; let asks = self.away < 50 && self.p.state & WANTS != 0 && self.p.stop & STOPPED == 0; // C995 holds the line a little after a drop-out
        self.lt += 1; self.dry = if self.amp { 0 } else { self.dry + 1 };
        let lit = match self.line { 1 => true, 2 => false, _ => if !asks { false } else if self.lit { self.dry < 10_000 } else { self.lt >= 5_000 } }; if lit != self.lit || !asks { self.lt = 0; self.dry = 0 } self.lit = lit;
        if k == 1 { self.frame() }
        let n = if self.data == 7 { 15 } else if self.data == 3 { 30 } else { LEN }; let mut byte = if (1..=n).contains(&k) && self.data != 1 && self.pack { Some(self.wire[k - 1]) } else { None };
        if (45..49).contains(&k) { byte = Some(MAGIC) } // the head's own answers on the same wire
        if self.data == 5 { byte = if self.rnd >> 28 > 3 { Some((self.rnd >> 16) as u8) } else { None } }
        // circuit. 26 ms up, 22 ms down, Q72 at 3.5 V of CHG_IN
        let q72 = match self.f { F::Q72Short => true, F::Q72Open => false, _ => self.chg > 3.5 }; let pin = self.v12 && !self.on.low && !q72;
        let ov = pin || self.vbat > 10.93; if ov { self.clear = 0 } else { self.clear += 1 }
        if self.f != F::U54Dead { if ov { self.trip = true } else if self.clear >= 3 && (!self.on.on || self.f == F::LatchOpen) { self.trip = false } }
        let en = self.on.on && !(self.trip && self.f != F::D68Open) && !self.over; let sup = self.v12 && (en || self.f == F::S48) && self.f != F::U48Open;
        self.chg = if sup { (self.chg + 12.0 / 26.0).min(12.0) } else { self.chg * (-1.0f64 / 22.0).exp() };
        self.amp = self.chg > 11.0 && self.lit && self.pack && !self.open && asks; self.over &= self.chg > 3.5;
        let rest = self.p.mv.iter().map(|&v| v as f64 / 1000.0).sum::<f64>(); self.vbat = if self.pack && self.open { if self.chg > self.vbat + 0.4 { self.vbat + ((self.chg - 0.4) * self.part - self.vbat) / 12.0 } else { self.vbat * (-1.0 / self.down).exp() } } else if self.pack { rest + if self.amp { 0.15 } else { 0.0 } } else if self.lit && self.chg > 11.0 { (self.vbat + 0.4).min(11.6) } else if self.chg > self.vbat + 0.4 { self.vbat + ((self.chg - 0.4) * self.part - self.vbat) / 11.0 } else { self.vbat * (-1.0 / self.down).exp() }; // open contact: R914 into hart's 10 uF and ours
        // what must never be: the charger has more supply than the emptiest pack and the pack's line is on, and this start hasn't passed step 1. In step 2 only until the next frame says so
        if self.chg > 5.9 && self.f != F::S48 && self.lit && self.on.on && !self.blocked { self.bad += 1 }
        self.early = if self.amp && self.on.on && self.c.at != At::On { self.early + 1 } else { 0 }; self.most = self.most.max(self.early);
        let on = self.c.ms(In { byte, err: self.data == 6 && k == 10, off_pin: pin, v12: self.v12, run: self.run, quiet: self.quiet, press: self.press, vbat_mv: (self.vbat * 1000.0) as u32 }); self.press = false;
        match self.c.at { At::Clear => self.blocked = true, At::On => if !self.blocked { self.bad += 1 }, At::Off | At::Pause => self.blocked = false, _ => {} }
        self.on = on; if on.on && !self.was { self.closings += 1 } if on.on { self.on_ms += 1 } self.was = on.on }
    fn run(&mut self, ms: u32) -> &mut Self { for _ in 0..ms { self.ms() } self }
    /// ms until U48 is told to open, up to `max`
    fn opens(&mut self, max: u32) -> u32 { for n in 1..=max { self.ms(); if !self.on.on { return n } } max + 1 }
}

fn main() {
    let mut fails = 0; let mut ok = |name: &str, pass: bool| { println!("{} {}", if pass { "ok  " } else { "FAIL" }, name); if !pass { fails += 1 } };
    let go = |f: &dyn Fn(&mut W)| { let mut w = W::new(); f(&mut w); w.run(20_000); w };
    println!("## Start");
    let mut w = W::new(); let mut t = 0; while w.c.at != At::On && t < 20_000 { w.ms(); t += 1 } let ready = t; while !w.amp && t < 20_000 { w.ms(); t += 1 } ok(&format!("good pack: ready after {ready} ms, 0.7 A after {t} ms"), ready < 3_000 && t < 8_000 && w.bad == 0);
    w.run(3_600_000); ok("an hour later still charging, no other closing", w.amp && w.closings == 2);
    w.p.state = OUTPUT; let t = w.opens(300); ok(&format!("pack stops asking: open after {t} ms"), t <= 135 && w.c.at == At::Off); w.run(100); ok("and proven off", w.c.proven_off());
    let w = go(&|w| w.line = 1); ok("the pack's line is on all the time: no test, no charge", w.closings == 0 && w.c.proven_off());
    let (mut worst, mut most) = (0, 0); for f in [F::None, F::U54Dead, F::D68Open] { for d in 0..400 { let mut w = W::new(); w.f = f; w.lt = 3_000 + 5 * d; w.run(12_000); worst = worst.max(w.bad); most = most.max(w.most) } } ok(&format!("line comes on at any moment of the test, cut-off good or dead: never charges before step 1, for {most} ms at most in step 2"), worst == 0 && most <= 140);

    println!("\n## Parts broken");
    for f in [F::S48, F::U54Dead, F::D68Open, F::U48Open, F::Q72Short, F::Q72Open] { let mut w = go(&|w| w.f = f); let (at, amp) = (w.c.at, w.amp && f != F::S48); w.run(600_000); let on = w.on_ms; let want = match f { F::S48 | F::Q72Short => At::NotOff, F::U54Dead | F::D68Open => At::Broken, _ => At::Pause };
        ok(&format!("{f:?}: {at:?}, told to be on {on} ms in 10 min"), at == want && !amp && !w.on.on && on < 2_500 && w.c.at != At::On); }
    let mut w = go(&|w| w.f = F::Q72Short); w.f = F::None; w.run(20_000); ok("pin 10 low only for a while (D66 and D32 leak when hot): charges afterwards by itself", w.amp);
    let mut w = go(&|w| w.f = F::U54Dead); w.v12 = false; w.run(20_000); w.v12 = true; w.f = F::None; w.run(20_000); let still = w.c.at == At::Broken; w.press = true; w.run(20_000); ok("failed cut-off: 48 V away and back doesn't clear it, the button does", still && w.amp);
    let w = go(&|w| w.f = F::LatchOpen); ok("Q71 or half of D67 open: not found, as HEAD_LFP.md says", w.amp);

    println!("\n## U54 opens while charging");
    { let mut w = go(&|_| {}); let mut n = 0; let mut say = vec![]; for _ in 0..8 { if !w.amp { break } n += 1; w.pack = false; let t = w.opens(2_000); say.push(t); w.run(3_000); w.pack = true; w.lit = false; w.lt = 0; w.run(90_000); } ok(&format!("pack drops out again and again: open after {say:?} ms, {n} times, then {:?}", w.c.at), n == 4 && w.c.at == At::Gave && w.bad == 0);
      w.v12 = false; w.run(30_000); w.v12 = true; w.run(90_000); let still = !w.amp; w.press = true; w.run(20_000); ok("48 V away and back doesn't give more, the button does", still && w.amp);
      let mut w = go(&|_| {}); w.over = true; let t = w.opens(200); let one = w.c.trips; w.run(90_000); ok(&format!("overload: open after {t} ms, one release used, charges again"), one == 1 && w.amp);
      let mut w = go(&|_| {}); w.over = true; w.run(90_000); w.over = true; w.run(90_000); let a = w.c.trips; w.run(PROVEN); w.p.state = OUTPUT; w.run(1_000); ok("ten good minutes and an end by the pack give them back", a == 2 && w.c.trips == 0);
      let mut w = go(&|w| w.p.mv = [3650, 3650, 3650]); let (a, tr) = (w.c.at, w.c.trips); w.run(3_600_000); let n = w.closings; w.p.mv = [3400; 3]; w.run(70_000); ok(&format!("pack just full, over U54's release: waits, {n} closings in an hour, not counted; charges once it has settled"), a == At::Pause && tr == 0 && w.c.trips == 0 && w.amp); }

    println!("\n## Limits and data");
    let cases: [(&str, fn(&mut Cell)); 15] = [("cell 1.99 V", |p| p.mv[1] = 1999), ("cell 3.651 V", |p| p.mv[2] = 3651), ("-1 C", |p| p.cold = -1), ("46 C", |p| p.hot = 46), ("sensor broken", |p| p.hot = -128), ("coldest sensor broken", |p| p.cold = -128), ("hot under cold", |p| { p.hot = 10; p.cold = 20 }), ("doesn't ask", |p| p.state = OUTPUT), ("stopped", |p| p.stop = 0x8B), ("battery swap", |p| p.state |= SWAP), ("fault", |p| p.faults = 4), ("unknown fault", |p| p.faults = 0x2000), ("1.6 A already", |p| p.ma = 1600), ("low cell, 0.7 A", |p| { p.mv[0] = 2400; p.ma = 700 }), ("fault and undervoltage", |p| p.faults = 6)];
    for (n, f) in cases { let w = go(&|w| f(&mut w.p)); let mut v = go(&|_| {}); let a = v.amp; f(&mut v.p); let t = v.opens(400); ok(&format!("{n}: never closes; while charging open after {t} ms"), w.closings == 0 && a && t <= 135); }
    for (n, f) in [("2.0 V, asks gently", (|p| { p.mv = [2000; 3]; p.faults = UVP }) as fn(&mut Cell)), ("3.65 V", |p| p.mv = [3650, 3300, 3300]), ("0 C", |p| { p.cold = 0; p.hot = 0 }), ("45 C", |p| p.hot = 45)] { let w = go(&|w| { f(&mut w.p); if w.p.mv[0] < CELL_LOW { w.p.ma = -500 } }); ok(&format!("{n}: charges"), w.amp); }
    for (d, n, max) in [(1u8, "dead", 1_100), (2, "one wrong bit in each", 1_100), (3, "old 30 byte frame", 1_100), (4, "count stands still", 1_100), (5, "noise", 1_100), (6, "framing errors", 1_100), (7, "half frames", 1_100)] { let mut w = W::new(); w.data = d; w.c.ms(In::default()); w.run(9_000); let mut v = go(&|_| {}); let a = v.amp; v.data = d; let t = v.opens(3_000); v.run(3_600_000); ok(&format!("data {n}: never closes; while charging open after {t} ms, {} closings in the next hour", v.closings - 2), w.closings == 0 && a && t <= max && v.closings - 2 <= 2); }
    let mut w = go(&|w| w.data = 9); w.run(1_800_000); ok(&format!("three of four frames broken: {} closings in half an hour, never untested", w.closings), w.bad == 0 && w.closings < 60);

    println!("\n## The head around it");
    let mut w = go(&|_| {}); w.quiet = true; let t = w.opens(10); w.run(60); ok(&format!("test of Q15, Q3 or the trip: open after {t} ms, proven off within 60 ms, no release used"), t == 1 && w.c.proven_off() && w.c.trips == 0); w.quiet = false; w.lit = false; w.lt = 0; w.run(12_000); ok("then it charges again", w.amp);
    let mut w = go(&|_| {}); w.run = false; let t = w.opens(10); ok("latch rules say off: open in the same pass", t == 1);
    let mut w = go(&|_| {}); w.v12 = false; let t = w.opens(10); let f = w.c.may_feed(); w.run(3_000); ok("neck gone: open at once, no release used, the pack counts by its voltage", t == 1 && !f && w.c.trips == 0 && !w.c.may_feed());
    let mut w = go(&|_| {}); let a = w.c.may_feed() && w.c.output_on(); w.data = 1; w.run(1_050); ok("charging: 'pack there' only by its message, by voltage again once the charger is off", a && !w.c.output_on() && { w.run(60); !w.c.may_feed() });
    { let mut bad = 0; let mut healed = 0; let mut n = 0; for at in (0..9_000).step_by(37) { for len in [2, 30, 400, 3_000] { n += 1; let mut w = W::new(); for t in 0..at + len + 90_000 { w.v12 = !(at..at + len).contains(&t); if t == at { w.trip = false } w.ms() } bad += w.bad; if w.amp { healed += 1 } } } ok(&format!("12 V gone at any moment of the start, {n} cases: never untested, {healed} charge again within 90 s"), bad == 0 && healed == n); }
    let mut w = go(&|_| {}); w.c = Charge::new(); w.on = Out::default(); w.run(500); let shut = !w.on.on; w.lit = false; w.lt = 0; w.run(15_000); ok("chip resets while charging: open, then the whole start again", shut && w.amp && w.bad == 0);

    println!("\n## Very empty pack");
    { let mut w = go(&|w| { w.p.mv = [2300; 3]; w.p.ma = -640; }); let a = w.amp; let mut n = 0; while w.on.on && n < 100 { w.run(60_000); n += 1 } ok(&format!("a cell that stays low: over after {n} min"), a && (64..=66).contains(&n)); w.press = true; w.v12 = false; w.run(20_000); w.v12 = true; w.run(60_000); let mut c = Charge::new(); c.stored_low(Some(w.c.low_steps())); let kept = c.low_steps(); w.c = c; w.run(60_000); ok("neither the button nor a restart gives more", !w.amp && kept == 65);
      w.p.mv = [3100; 3]; w.p.ma = 0; w.p.state = OUTPUT; w.run(REST - 2_000); let early = w.c.low_steps(); w.run(4_000); ok("3.1 V at rest for ten minutes clears it", early == 65 && w.c.low_steps() == 0);
      let mut w = W::new(); w.p.mv = [2300; 3]; w.p.ma = -640; let mut min = 0; for _ in 0..40 { let s = w.c.low_steps(); w.c = Charge::new(); w.c.stored_low(Some(s)); w.on = Out::default(); w.lit = false; w.lt = 0; w.run(420_000); min += 7; if w.c.low_steps() >= 65 { break } } ok(&format!("chip restarts every 7 min: over within {min} min"), min <= 70);
      let mut w = W::new(); w.c.stored_low(None); w.p.mv = [2300; 3]; w.p.ma = -640; w.run(30_000); let n = w.closings; w.p = GOOD; w.run(30_000); ok("flash unreadable: no charge on a low cell, a good pack still charges", n == 0 && w.amp); }
    { let mut w = W::new(); w.pack = false; w.vbat = 0.0; w.run(3_600_000); ok(&format!("nothing answers: U48 on {} ms in an hour, once", w.on_ms), w.closings == 2 && w.on_ms < WAKE + 700 && w.c.trips == 0);
      let mut w = W::new(); w.pack = false; w.vbat = 0.0; w.run(12_500); w.pack = true; w.run(500); let shut = !w.on.on; w.run(20_000); ok("it wakes: off as soon as it talks, then the normal start", shut && w.amp && w.bad == 0);
      let mut w = W::new(); w.p.mv = [1990 + 60; 3]; w.p.ma = -640; w.open = true; w.vbat = 0.0; w.run(5_000); let n = w.closings; w.open = false; w.lt = 0; w.lit = false; w.run(10_000); ok("low pack talks for 5 s with its switches open: the charger waits for its voltage, no release used", n == 0 && w.amp && w.c.trips == 0); }
    { let mut all = true; for mv in (2_000..=2_460).step_by(20) { let mut w = W::new(); w.p.mv = [mv; 3]; w.p.ma = -640; w.p.faults = UVP; w.open = true; w.vbat = 0.0; w.run(5_000); w.open = false; w.lt = 0; w.lit = false; w.run(10_000); all &= w.amp && w.c.trips == 0 } ok("low pack, 6.0 to 7.4 V at the contact, never over 7 V before: charges (hart)", all);
      // contact after the wake pulse: 11 ms up through R914, down in 0.8 s to 6 s, pack answers after 0.15 to 3 s with open switches, closes 5 s later
      let (mut good, mut long, mut top) = (true, 0, 0.0f64); for part in [1.0f64, 0.96, 0.93] { for down in [250.0f64, 800.0, 2_000.0, 6_000.0] { for boot in [150u32, 400, 1_000, 3_000] { for mv in [2_050u16, 2_300, 2_900] { let mut w = W::new(); w.p.mv = [mv; 3]; w.p.ma = -640; w.p.faults = UVP; w.pack = false; w.vbat = 0.0; w.down = down; w.part = part; let mut woke = None;
        for t in 0..60_000u32 { w.ms(); if w.vbat > 2.25 && woke.is_none() { woke = Some(t) } if !w.pack { top = top.max(w.vbat); if w.chg > w.vbat + 0.4 { long += 1 } } if let Some(x) = woke { if t == x + boot { w.pack = true; w.open = true; w.lt = 0; w.lit = false } if t == x + boot + 5_000 { w.open = false; w.lt = 0; w.lit = false } } }
        good &= w.amp && w.c.trips == 0 && w.closings <= 4 } } } } println!("wake pulse on an open contact: {} ms on average, up to {top:.2} V", long / 144); ok("the pack wakes, talks with open switches, closes them: charges at the first try, no release used", good);
      let mut w = W::new(); w.pack = false; w.vbat = 2.0; w.down = 1e12; w.run(100_000); ok("contact over 0.8 V: no wake pulse", w.closings == 0); let mut w = go(&|_| {}); w.over = true; w.run(90_000); w.run(PROVEN); w.p.faults = 1; w.p.state = OUTPUT; w.run(1_000); ok("charge ended by a fault: no releases given back (audit)", w.c.trips == 1); }
    // random bytes straight into the receiver
    let mut rx = Rx::new(); let mut r = 1u64; let mut hits = 0; for _ in 0..20_000_000u32 { r ^= r << 13; r ^= r >> 7; r ^= r << 17; let b = if r >> 40 & 63 == 0 { None } else { Some((r >> 20) as u8) }; if rx.ms(b, false).map_or(false, |p| p.ok()) { hits += 1 } } ok("20 million random bytes: no frame that allows charging", hits == 0);
    println!("\n{fails} failed"); if fails > 0 { std::process::exit(1) }
}
