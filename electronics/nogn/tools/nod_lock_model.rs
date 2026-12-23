//! Tests for U37's nod lock, with the pumps, both memories, port 6, nerv and the computer around it.
//! Run: rustc -O -o /tmp/nod_lock_model tools/nod_lock_model.rs && /tmp/nod_lock_model
#[path = "nod_lock_rules.rs"] mod nod_lock_rules;
use nod_lock_rules::*;

#[derive(Clone, Copy, PartialEq)] enum Mem { Ok, StuckA, StuckB, Both }
/// Everything outside the rules. Fields with "dead" or "stop" are the faults.
struct W { l: Lock, t: u32, slow: u32, t_stop: bool, slow_stop: bool, t_rate: u32, adc_stop: bool, hang: bool, in_a: bool, in_b: bool,
    nerv: bool, bit3: bool, start: u16, seq: u8, same: bool, bad: u8, bus: bool, comp: bool, cnt: u16, seat: u32, p6: bool, p6_ms: u32, p6_dead: bool, p6_stale: bool, p6_high: bool, volts: u32, thr: Option<u32>, thr_stop: bool, thr_rd: Read, short_a: bool, short_b: bool, mem: Mem, test: bool, trip: u8,
    a: bool, b: bool, pin: (bool, bool), still: (u32, u32), rd: [Read; 4], ms: u32, last: [u8; 8], frames: u32, gap: u32, gap_max: u32, off: u32 }
impl W {
    fn new(base: bool) -> W { W { l: Lock::new(), t: 7, slow: 3, t_stop: false, slow_stop: false, t_rate: 100, adc_stop: false, hang: false, in_a: true, in_b: true,
        nerv: !base, bit3: false, start: 2, seq: 0, same: false, bad: 0, bus: true, comp: true, cnt: 0, seat: if base { 2250 } else { 1050 }, p6: true, p6_ms: 0, p6_dead: false, p6_stale: false, p6_high: false, volts: if base { 16_200 } else { 50_000 }, thr: None, thr_stop: false, thr_rd: Read::default(), short_a: false, short_b: false, mem: Mem::Ok, test: true, trip: 0,
        a: false, b: false, pin: (false, false), still: (99, 99), rd: [Read::default(); 4], ms: 0, last: [0; 8], frames: 0, gap: 0, gap_max: 0, off: 0 } }
    fn msg(&mut self) -> [u8; 8] { if !self.same { self.seq = self.seq.wrapping_add(1) } let s = self.start.to_le_bytes(); let mut m = [s[0], s[1], 3, 0, (self.bit3 as u8) << 3 | (!self.p6 as u8) << 6, 1, self.seq, 0]; m[7] = crc8(0x13, &m[..7]);
        if self.bad == 1 { m[7] ^= 1 } if self.bad == 2 { m[5] = 2; m[7] = crc8(0x13, &m[..7]) } m }
    fn run(&mut self, n: u32) -> &mut W { for _ in 0..n { self.ms += 1;
        if !self.t_stop { self.off += self.t_rate; self.t = self.t.wrapping_add(self.off / 100); self.off %= 100 } if !self.slow_stop { self.slow = self.slow.wrapping_add(1) }
        // start test 200 to 290 ms after port 6 came on: both on, B alone off, A alone off. In series, so nothing is behind B with A off
        self.p6_ms = if self.p6 { self.p6_ms + 1 } else { 0 };
        let step = if self.test { match self.p6_ms { 200..=229 => 1, 230..=259 => 2, 260..=289 => 3, _ => 0 } } else { 0 };
        let a = self.p6 && (self.short_a || match step { 0 => self.a, 3 => false, _ => true }); let b = a && (self.short_b || match step { 0 => self.b, 2 => false, _ => true });
        if !self.adc_stop { let volts = self.volts; let v = |on: bool| if on { volts } else { 0 }; let p = if self.p6_stale { self.rd[3] } else { Read { mv: v(self.p6_high || self.p6 && !self.p6_dead), at: self.t } };
            // hardware picks the threshold by SEAT1, unless `thr` says it's stuck. Measured only while both memories are locked
            if !self.thr_stop && !self.a && !self.b { self.thr_rd = Read { mv: self.threshold(), at: self.t } }
            self.rd = [Read { mv: self.seat, at: self.t }, Read { mv: v(a && self.in_a), at: self.t }, Read { mv: v(b && self.in_b), at: self.t }, p] }
        let nerv = if self.nerv && self.bus && self.ms % 50 == 0 { Some(self.msg()) } else { None };
        if self.comp && self.ms % 5 == 0 { self.cnt = self.cnt.wrapping_add(1) }
        if !self.hang { let o = self.l.pass(In { t: self.t, slow: self.slow, nerv, count: if self.ms % 5 == 0 { Some(self.cnt) } else { None }, bus_off: false, seat1: self.rd[0], port6: self.rd[3], behind_a: self.rd[1], behind_b: self.rd[2], thr: self.thr_rd,
            free_a: self.a, free_b: self.b, step, neck_open: false, trip: self.trip });
            self.gap += 1; if let Some(f) = o.frame { self.last = f; self.frames += 1; self.gap_max = self.gap_max.max(self.gap); self.gap = 0 }
            self.still.0 = if o.pin_a != self.pin.0 { 0 } else { self.still.0 + 1 }; self.still.1 = if o.pin_b != self.pin.1 { 0 } else { self.still.1 + 1 }; self.pin = (o.pin_a, o.pin_b) }
        else { self.still.0 += 1; self.still.1 += 1 }
        let under = !self.p6 || self.volts < self.threshold(); if (self.still.0 > 20 || under) && self.mem != Mem::StuckA && self.mem != Mem::Both { self.a = false } if (self.still.1 > 20 || under) && self.mem != Mem::StuckB && self.mem != Mem::Both { self.b = false } } self }
    fn threshold(&self) -> u32 { self.thr.unwrap_or(if (1950..=2550).contains(&self.seat) { 15_300 } else { 30_000 }) }
    /// both buttons, a set edge: only counts where "clear" isn't held. The model presses with port 6 on, the hardware's own rule for that isn't in here
    fn press(&mut self) -> bool { if self.still.0 <= 20 { self.a = true } if self.still.1 <= 20 { self.b = true } self.a && self.b }
    fn nod(&self) -> bool { self.a && self.b }
    fn ready(base: bool) -> W { let mut w = W::new(base); w.run(4000); w.press(); w.run(100); w }
    /// ms until the nod is locked, up to 1000
    fn until(&mut self) -> u32 { for n in 0..1000 { if !self.nod() { return n } self.run(1); } 9999 }
}
fn main() {
    let mut fails = 0; let mut ok = |n: &str, p: bool| { println!("{} {}", if p { "ok  " } else { "FAIL" }, n); if !p { fails += 1 } };
    ok("nerv's two checksum examples", crc8(0x13, &[2, 1, 3, 0, 8, 1, 5]) == 0x67 && crc8(0x16, &[1, 2, 2, 0, 0, 1, 9]) == 0xF7);
    let mut w = W::ready(false); ok("robot: the buttons enable, and it stays enabled", w.nod() && w.run(60_000).nod() && w.last[0] == 0b110010); ok("a report at least every 50 ms", w.gap_max <= 50);
    let mut w = W::ready(true); ok("desk base: the same without nerv", w.l.place == Place::Base && w.nod() && w.run(60_000).nod());
    let mut w = W::new(false); let mut any = false; for _ in 0..990 { w.run(1); any |= w.press() } ok("not in the first second", !any);
    let mut w = W::ready(false); w.run(29 * 60_000); let a = w.nod(); w.run(60_000); ok("30 minutes, then locked, reason 6", a && !w.nod() && w.last[1] == 6); w.run(2000); ok("and a person can enable it again", w.press() && w.run(500).nod());

    // every fault at every ms of nerv's 50 ms round: locked within the time, the right reason, and it stays locked by itself
    let cases: [(&str, bool, u32, u8, fn(&mut W)); 21] = [
        ("nerv: sit has begun", false, 72, 3, |w| w.bit3 = true),
        ("nerv silent", false, 322, 4, |w| w.nerv = false), ("CAN pair cut", false, 322, 4, |w| w.bus = false),
        ("nerv repeats one sequence number", false, 322, 4, |w| w.same = true), ("wrong checksum", false, 322, 4, |w| w.bad = 1), ("wrong version", false, 322, 4, |w| w.bad = 2),
        ("nerv restarted, new start number", false, 72, 4, |w| w.start += 1),
        ("computer hangs", false, 327, 10, |w| w.comp = false), ("computer hangs, base", true, 327, 10, |w| w.comp = false),
        ("U37 hangs", false, 21, 255, |w| w.hang = true), ("U37 hangs, base", true, 21, 255, |w| w.hang = true),
        ("only the timer stops, loop runs on", false, 90, 11, |w| w.t_stop = true), ("only the timer stops, base", true, 90, 11, |w| w.t_stop = true),
        ("second oscillator stops", false, 90, 11, |w| w.slow_stop = true), ("both stop, loop runs on", false, 1022, 11, |w| { w.t_stop = true; w.slow_stop = true }),
        ("timer 30 % slow", false, 120, 11, |w| w.t_rate = 70),
        ("converter stops, last value stays", false, 45, 11, |w| w.adc_stop = true), ("converter stops, base", true, 45, 11, |w| w.adc_stop = true),
        ("base: seat contact gone", true, 45, 11, |w| w.seat = 0), ("base: seat contact at the robot's level", true, 45, 11, |w| w.seat = 1050),
        ("base: one message from nerv", true, 45, 11, |w| { w.nerv = true; w.run(50); w.nerv = false }) ];
    for (n, base, most, why, f) in cases { let (mut worst, mut good) = (0, true);
        for off in 0..50 { let mut w = W::ready(base); w.run(off); let before = w.nod(); f(&mut w); let mut k = 0; while w.nod() && k < 1500 { w.run(1); k += 1 } worst = worst.max(k); w.run(60);
            good &= before && k <= most && (why == 255 || w.last[1] == why); w.run(3000); good &= !w.nod() }
        ok(&format!("{n}: locked after {worst} ms at most, limit {most}"), good) }

    let mut w = W::ready(false); w.bit3 = true; w.run(3000); let no = w.press(); w.a = false; w.b = false; w.bit3 = false; w.run(100); ok("while nerv says lock the buttons do nothing, afterwards they do", !no && w.press());
    let mut w = W::ready(false); w.bit3 = true; w.run(51); w.bit3 = false; w.run(900); let no = w.press(); w.a = false; w.b = false; w.run(200); ok("a single message with the bit locks for a second", !no && w.press());
    for (m, n) in [(Mem::StuckA, "memory A"), (Mem::StuckB, "memory B")] { let mut w = W::ready(false); w.mem = m; w.bit3 = true; let k = w.until(); w.bit3 = false; w.run(60); let f = w.last; w.run(5000); w.mem = Mem::Ok; w.a = false; w.b = false; w.run(3000);
        ok(&format!("{n} stuck at free: the other one locks after {k} ms, fault 12, for good"), k <= 72 && f[1] == 12 && f[0] & 0b1001 == 0b1000 && !w.press()) }
    let mut w = W::ready(false); w.mem = Mem::Both; w.bit3 = true; w.run(51); w.bit3 = false; w.run(1100); ok("both memories stuck at free: fault 12 after a second, never \"locked\"", w.last[1] == 12 && w.last[0] & 0b1001 == 0b1000 && !w.l.go);
    let mut w = W::new(true); let mut any = false; for _ in 0..1990 { w.run(1); any |= w.press() || w.l.place == Place::Base } ok("base: nothing before 2 s", !any && { w.run(50); w.press() });
    let mut w = W::ready(false); w.p6 = false; w.run(110); ok("port 6 gone: reason 2", !w.nod() && w.last[1] == 2 && w.last[0] & 1 == 1);
    let mut w = W::ready(false); w.a = false; w.b = false; w.run(60); ok("button: reason 5", w.last[1] == 5 && w.last[0] & 1 == 1);
    let mut w = W::ready(false); w.trip = 8; w.until(); w.run(60); ok("limit tripped: reason 8 and a person has to look", w.last[1] == 8 && w.last[0] & 8 != 0);
    let mut w = W::ready(false); w.nerv = false; w.run(1000); ok("bit 5 says that nerv isn't heard", w.last[0] & 32 == 0 && w.last[2] == 2);
    for (n, a, b) in [("A", false, true), ("B", true, false)] { let mut w = W::new(false); w.in_a = a; w.in_b = b; w.run(4000); ok(&format!("measuring input behind {n} dead: never reported as locked"), w.last[0] & 0b10001 == 0) }
    let mut w = W::new(false); w.test = false; w.run(4000); ok("start test never ran: never reported as locked", w.last[0] & 1 == 0);
    let mut w = W::new(false); w.nerv = false; w.run(20_000); ok("robot whose CAN is dead: robot, locked", w.l.place == Place::Robot && !w.press());
    let mut w = W::new(true); w.nerv = true; w.run(20_000); let p = w.l.place; w.nerv = false; w.run(20_000); ok("base's level, but nerv is heard: robot for good", p == Place::Robot && w.l.place == Place::Robot && !w.press());
    let mut bad = 0; for mv in (0..=3300).step_by(10) { let mut w = W::new(true); w.seat = mv; w.run(4000); let base = (1950..=2550).contains(&mv); if (w.l.place == Place::Base) != base || w.press() != base { bad += 1 } } ok("SEAT1 from 0 to 3.3 V without nerv: only the base's window can be enabled", bad == 0);
    let mut w = W::new(true); let mut any = false; for _ in 0..40 { w.seat = 2250; for _ in 0..1900 { w.run(1); any |= w.l.place == Place::Base } any |= w.l.place == Place::Base; w.seat = 3300; w.run(30); any |= w.l.place == Place::Base } ok("base's level that keeps breaking off: never a base", !any);
    let mut w = W::ready(false); w.t = u32::MAX - 5000; w.slow = u32::MAX - 3000; w.l = Lock::new(); w.ms = 0; w.a = false; w.b = false; w.run(4000); w.press(); ok("both clocks wrap while it runs: stays enabled", w.run(10_000).nod());
    let mut w = W::ready(false); w.nerv = false; w.run(500); let mut any = false; for _ in 0..50 { w.t = w.t.wrapping_add(1 << 27); w.slow = w.slow.wrapping_add(1 << 27); w.run(2000); any |= w.press(); w.a = false; w.b = false } ok("silent for the clock's whole range: never fresh again", !any);
    for r in [94, 106] { let mut w = W::new(false); w.t_rate = r; w.run(5000); ok(&format!("clocks {} % apart, as the sheet allows: no false lock", r as i32 - 100), w.press() && w.run(60_000).nod()) }
    let mut w = W::ready(false); let mut all = true; for k in 0..2000u32 { w.bus = k % 5 != 0; w.run(50); all &= w.nod() } ok("every fifth message lost: no false lock", all);

    // audit, 2026-12-22: the first start, and a second one with an input that died in between
    for base in [false, true] { let n = if base { "base" } else { "robot" };
        let mut w = W::new(base); w.p6 = false; w.run(4000); let first = w.last[0] & 0b10011 == 1; w.p6 = true; w.run(110); let wait = w.last[0] & 0b10011 == 0; w.run(300); let done = w.last[0] & 0b10011 == 0b10001;
        ok(&format!("{n}: port 6 off: locked, start test not done. On: not locked until the test is through"), first && wait && done);
        for k in 0..2 { w.p6 = false; w.run(500); let off = w.last[0] & 0b10011 == 1; if k == 0 { w.in_a = false } else { w.in_a = true; w.in_b = false } w.p6 = true; w.run(110); let mut never = true; for _ in 0..3000 { w.run(1); never &= w.last[0] & 0b10001 == 0 }
            ok(&format!("{n}: next start, input behind {} has died since: not locked, not tested", ["A", "B"][k]), off && never) } }
    for base in [false, true] { for k in 0..2 { let mut w = W::new(base); w.run(4000); let done = w.last[0] & 16 != 0; w.p6_stale = true; w.run(100); w.p6 = false; w.run(500); if k == 0 { w.in_a = false } else { w.in_b = false } w.p6 = true; w.test = false; let mut never = true; for n in 0..3000 { if n == 1500 { w.p6_stale = false } w.run(1); never &= w.last[0] & 0b10001 == 0 }
        ok(&format!("{}: test done, reading of port 6 goes stale, port off and on, input {} dead: never locked", if base { "base" } else { "robot" }, ["A", "B"][k]), done && never) } }
    let mut w = W::new(false); w.run(4000); let done = w.last[0] & 16 != 0; w.p6_high = true; w.p6 = false; w.run(500); w.in_a = false; w.test = false; w.p6 = true; let mut never = true; for _ in 0..3000 { w.run(1); never &= w.last[0] & 0b10001 == 0 } ok("robot: input for port 6 stuck at \"on\", nerv says off in between: proof void", done && never);
    for k in 0..2 { let mut w = W::new(false); if k == 0 { w.short_a = true } else { w.short_b = true } w.run(5000); ok(&format!("switch {} shorted: the start test never passes", ["A", "B"][k]), w.last[0] & 0b10001 == 0) }
    let mut w = W::new(false); w.p6_dead = true; w.run(110); let mut never = true; for _ in 0..4000 { w.run(1); never &= w.last[0] & 0b10001 == 0 } ok("input for port 6 dead, port on: nerv says on, so never locked without the test", never);
    let mut w = W::ready(false); w.run(100); let f = w.frames; for k in 0..1000 { w.trip = if k % 2 == 0 { 8 } else { 0 }; w.run(1); } ok(&format!("flickering input: {} messages in a second, 200 at most", w.frames - f), w.frames - f <= 201);
    let mut w = W::ready(false); w.hang = true; w.run(500); w.comp = false; w.hang = false; let mut any = false; for _ in 0..900 { w.run(1); any |= w.press() } w.run(3000); ok("loop stood still for 0.5 s and goes on: locked for a second, and nothing old counts", !any && !w.press());
    let mut w = W::ready(false); w.bit3 = true; w.run(1500); w.bit3 = false; w.hang = true; w.run(500); w.comp = false; w.hang = false; let mut any = false; for _ in 0..3000 { w.run(1); any |= w.press(); w.a = false; w.b = false } ok("the same when it was locked before: one old count doesn't enable", !any);
    // audit, 2026-12-23: the threshold has to fit the place
    for base in [false, true] { let n = if base { "desk" } else { "robot" };
        let mut w = W::new(base); w.thr = Some(if base { 30_000 } else { 15_300 }); if base { w.volts = 50_000 } let mut any = false; for _ in 0..6000 { w.run(1); any |= w.press(); w.a = false; w.b = false } ok(&format!("{n} with the other place's threshold: never enabled, fault 13"), !any && w.last[1] == 13 && w.last[0] & 8 != 0);
        let mut bad = 0; let good = if base { 14_600..=16_050 } else { 28_000..=32_000 }; for mv in (0..=60_000).step_by(50) { let mut w = W::new(base); w.thr = Some(mv); w.run(3400); let on = w.l.go; if on != good.contains(&mv) { bad += 1 } } ok(&format!("{n}: threshold from 0 to 60 V: only its own window can be enabled"), bad == 0);
        let mut w = W::new(base); w.thr_stop = true; w.run(6000); ok(&format!("{n}: threshold never measured: not enabled"), !w.press());
        let mut w = W::ready(base); let on = w.nod(); w.thr_stop = true; w.p6 = false; w.run(300); w.p6 = true; w.run(3000); ok(&format!("{n}: next start without a new measurement: not enabled"), on && !w.press());
        let mut w = W::ready(base); w.volts = if base { 15_100 } else { 29_000 }; w.run(1); let off = !w.nod(); w.volts = if base { 16_200 } else { 50_000 }; let mut any = false; for _ in 0..5000 { w.run(1); any |= w.nod() } ok(&format!("{n}: supply dips under the threshold: locked at once, stays locked when it comes back"), off && !any && w.press()) }
    for base in [false, true] { let mut w = W::new(base); w.run(4000); w.thr = Some(if base { 30_000 } else { 15_300 }); w.run(30); let no = !w.l.go; w.run(200); w.thr = None; w.run(3000); ok(&format!("{}: threshold right at first, then wrong: not enabled within 30 ms, fault for good", if base { "desk" } else { "robot" }), no && !w.press()) }
    let mut w = W::ready(true); w.volts = 48_000; let k = w.until(); w.run(60); ok(&format!("desk with 48 V on the motors: locked after {k} ms, reason 13"), k <= 22 && w.last[1] == 13);
    let mut w = W::ready(true); w.nerv = true; w.run(51); w.run(3000); ok("a desk that turns out to be a robot: the desk's threshold doesn't count there", w.l.place == Place::Robot && !w.press());
    // random: any fault at any time, for any length, with somebody pressing all the time. The judge below only knows what really happened
    let mut s = 0x9E37_79B9_7F4A_7C15u64; let mut r = |n: u64| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s % n };
    let (mut wrong, mut free_ms, mut events, mut why) = (0u32, 0u64, 0u32, [0u32; 7]);
    for run in 0..600u32 { let base = run % 3 == 0; let mut w = W::new(base); w.run(3500 + r(500) as u32); let (mut hist, mut lost) = (std::collections::VecDeque::new(), 0u32); let (mut quiet, mut comp, mut sit, mut seat, mut adc, mut clk, mut hang) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
        for _ in 0..60 { events += 1; match r(10) { 9 => w.p6 = !w.p6, 0 => w.nerv = !w.nerv && !base, 1 => w.comp = !w.comp, 2 => w.bit3 = !w.bit3, 3 => w.seat = [0, 1050, 2250, 3300][r(4) as usize], 4 => w.adc_stop = !w.adc_stop, 5 => w.hang = r(4) == 0, 6 => w.t_stop = r(6) == 0, 7 => w.bus = !w.bus,
                _ => { w.nerv = !base; w.comp = true; w.bit3 = false; w.seat = if base { 2250 } else { 1050 }; w.adc_stop = false; w.hang = false; w.t_stop = false; w.bus = true; w.p6 = true } }
            for _ in 0..r(1500) { w.press(); w.run(1); let inc = |c: &mut u32, b: bool| *c = if b { *c + 1 } else { 0 };
                inc(&mut quiet, !(w.nerv && w.bus)); inc(&mut comp, !w.comp); inc(&mut sit, w.bit3 && w.nerv && w.bus); inc(&mut seat, w.seat != if base { 2250 } else { 1050 }); inc(&mut adc, w.adc_stop); inc(&mut clk, w.t_stop); inc(&mut hang, w.hang); hist.push_back(w.t_stop as u32); lost += w.t_stop as u32; if hist.len() > 400 { lost -= hist.pop_front().unwrap() }
                if w.nod() { free_ms += 1; // a timer that stops too briefly to be noticed makes every age look that much younger
                    let c = [(!base && quiet > 372 + lost), comp > 327 + lost, sit > 72, seat > 45 + lost, adc > 45 + lost, clk > 110, hang > 22]; for k in 0..7 { if c[k] { why[k] += 1 } } if c.contains(&true) { wrong += 1 } } } } }
    ok(&format!("random: {events} events, {free_ms} ms enabled, never enabled longer than allowed {why:?}"), wrong == 0 && free_ms > 100_000);
    println!("\n{fails} failed"); if fails > 0 { std::process::exit(1) }
}
