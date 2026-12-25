//! When may the head charge its pack? The board's charging order against full, empty, sleeping, dead and unplugged packs.
//! Run: rustc -O -o /tmp/charge_model tools/charge_model.rs && /tmp/charge_model
//! Pack facts from hart, 2026-12-22, from schematic and firmware source, not measured:
//!   wakes only on a rising edge, after the line was under 0.5 V for 0.5 s; goes dark after 10 s under 2.8 V per cell with no adapter (3.5 V)
//!   seen; refuses to charge under 2.0 V per cell; switches itself off about 1 s after waking under about 6 V in total; 20 uF on the line.

const DT: f64 = 0.01;
const SRC: f64 = 12.0; // V
const R_WAKE: f64 = 1000.0;
const BLEED: f64 = 10_000.0;
const C_LINE: f64 = 20e-6;
const TRY: f64 = 2.0; // s of wake current without a reply
const TRIES: u32 = 3;
const REST: f64 = 0.6; // s under 0.5 V before the next try

#[derive(Clone, Copy, PartialEq, Debug)]
enum Rule { Vbat, ReplyFirst, HoldWake, WakeRetry }
#[derive(Clone, Copy, PartialEq, Debug)]
enum St { Off, Wake, Full, Drain, Report }

struct Sim { rule: Rule, cell: f64, awake: bool, low_t: f64, up_t: f64, rest_t: f64, boot: f64, line: f64,
    ten: bool, four: bool, source: bool, logic: bool, hdq: bool, st: St, t: f64, tries: u32, drain_t: f64, bad: f64, full_t: f64, lag: f64, worst_lag: f64, charge: f64 }
impl Sim {
    fn new(rule: Rule, cell: f64, awake: bool) -> Self { Sim { rule, cell, awake, low_t: 0.0, up_t: 0.0, rest_t: 9.0, boot: 9.0, line: 0.0,
        ten: true, four: true, source: true, logic: true, hdq: true, st: St::Off, t: 0.0, tries: 0, drain_t: 0.0, bad: 0.0, full_t: 0.0, lag: 0.0, worst_lag: 0.0, charge: 0.0 } }
    fn run(&mut self, s: f64) -> &mut Self { for _ in 0..(s / DT).round() as usize { self.tick() } self }
    fn replies(&self) -> bool { self.ten && self.awake && self.hdq && self.boot > 0.3 }
    fn tick(&mut self) {
        // charge line with the pack's 20 uF
        let c = if self.four { C_LINE } else { 1e-7 };
        match self.st { St::Full => self.line = SRC, _ => { let wake = self.st == St::Wake; let g = 1.0 / BLEED + if wake { 1.0 / R_WAKE } else { 0.0 };
            let target = if wake { SRC / R_WAKE / g } else { 0.0 }; self.line = target + (self.line - target) * (-DT * g / c).exp() } }
        let seen = if self.four { self.line } else { 0.0 };
        // pack
        if seen < 0.5 { self.rest_t += DT } else { if seen > 1.5 && self.rest_t >= 0.5 && !self.awake { self.awake = true; self.boot = 0.0; self.up_t = 0.0 } if seen > 1.5 { self.rest_t = 0.0 } }
        if self.awake { self.boot += DT; self.up_t += DT; self.low_t = if self.cell < 2.8 && seen < 3.5 { self.low_t + DT } else { 0.0 };
            if self.low_t > 10.0 || (self.cell < 2.0 && self.up_t > 1.0) { self.awake = false; self.low_t = 0.0 } }
        if self.awake && self.st == St::Full && self.cell >= 2.0 { self.charge += DT; self.cell = (self.cell + DT * 2e-4).min(4.15) }
        // board
        let plugged = self.ten && self.logic; let r = self.replies(); let vbat = self.ten && self.awake && self.cell > 2.985;
        self.t += DT; let old = self.st;
        self.st = if !self.source || !plugged { self.tries = 0; St::Off } else { match self.rule {
            Rule::Vbat => if vbat && r { St::Full } else { St::Off },
            Rule::ReplyFirst => if r { St::Full } else { St::Off },
            Rule::HoldWake => if r { St::Full } else { St::Wake },
            Rule::WakeRetry => match old {
                St::Off => { self.tries = 1; if r { St::Full } else { St::Wake } }
                St::Wake => if r { St::Full } else if self.t >= TRY { if self.tries >= TRIES { St::Report } else { St::Drain } } else { St::Wake },
                St::Full => if r { self.tries = 0; St::Full } else { St::Drain },
                St::Drain => { self.drain_t = if self.line < 0.5 { self.drain_t + DT } else { 0.0 }; if r { St::Full } else if self.drain_t >= REST { self.tries += 1; St::Wake } else { St::Drain } }
                St::Report => if r { self.tries = 0; St::Full } else { St::Report },
            } } };
        if self.st != old { self.t = 0.0; self.drain_t = 0.0 }
        if r && self.st != St::Full { self.lag += DT; self.worst_lag = self.worst_lag.max(self.lag) } else { self.lag = 0.0 }
        if self.st == St::Full { self.full_t += DT; if !plugged || !r { self.bad += DT } }
    }
}

fn main() {
    let mut fails = 0; let mut ok = |n: &str, p: bool| { println!("{} {}", if p { "ok  " } else { "FAIL" }, n); if !p { fails += 1 } };
    use Rule::*;
    println!("rule | half full | empty, still awake | empty, dark | dark, line was already up once");
    for r in [Vbat, ReplyFirst, HoldWake, WakeRetry] { let f = |c, a, rest| { let mut s = Sim::new(r, c, a); s.rest_t = rest; if rest == 0.0 { s.line = 11.0 } s.run(20.0).charge > 5.0 };
        let w = |b| if b { "charges" } else { "NEVER" }; println!("{:?} | {} | {} | {} | {}", r, w(f(3.6, true, 9.0)), w(f(2.9, true, 9.0)), w(f(2.7, false, 9.0)), w(f(2.7, false, 0.0))); }
    ok("known faults are caught: battery-voltage and reply-first rules never charge a dark pack", Sim::new(Vbat, 2.7, false).run(60.0).charge + Sim::new(ReplyFirst, 2.7, false).run(60.0).charge == 0.0);
    let mk = |r| { let mut s = Sim::new(r, 2.7, false); s.rest_t = 0.0; s.line = 11.0; s.run(300.0); s.charge };
    ok("known fault is caught: holding the wake current misses the edge if the line was still up", mk(HoldWake) == 0.0);
    ok("retry with the line drained: that pack charges", mk(WakeRetry) > 0.0);
    let mut s = Sim::new(WakeRetry, 2.7, false); s.run(20.0); ok("dark, empty pack charges", s.charge > 5.0); ok("full charge within 0.5 s of the first reply (hart)", s.worst_lag <= 0.5);
    let mut s = Sim::new(WakeRetry, 1.8, false); s.run(60.0); ok("cells under 2.0 V: reported, no charge into the cells", s.charge == 0.0);
    let mut s = Sim::new(WakeRetry, 3.6, false); s.hdq = false; s.run(60.0); ok("no reply: 3 tries, then stop and report", s.st == St::Report && s.full_t == 0.0 && s.tries == TRIES);
    s.source = false; s.run(1.0); s.source = true; s.hdq = true; s.run(10.0); ok("cycling the source tries again", s.st == St::Full);
    let mut s = Sim::new(WakeRetry, 3.6, true); s.ten = false; s.run(30.0); ok("10-way missing: nothing on the charge line", s.line == 0.0);
    let mut s = Sim::new(WakeRetry, 3.6, true); s.run(5.0); s.ten = false; s.run(0.05); ok("10-way pulled while charging: off", s.st == St::Off && s.bad <= DT);
    let mut s = Sim::new(WakeRetry, 3.6, true); s.run(5.0); s.logic = false; s.run(0.05); ok("board logic without supply: off", s.st == St::Off);
    let mut s = Sim::new(WakeRetry, 3.6, true); s.run(5.0); s.hdq = false; s.run(0.05); ok("replies stop while charging: off, then retries", s.st == St::Drain && s.bad <= DT);
    let mut s = Sim::new(WakeRetry, 2.7, false); s.four = false; s.run(60.0); ok("4-way missing: ends in a report", s.st == St::Report && s.charge == 0.0);
    println!("\n{} failed", fails); if fails > 0 { std::process::exit(1) }
}
