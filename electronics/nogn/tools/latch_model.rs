//! Shutdown latch: behaviour model and tests. This is the rule set a logic chip has to match, not the chip's own design.
//! Run: rustc -O -o /tmp/latch_model tools/latch_model.rs && /tmp/latch_model
//! Prints the truth table, the restart rules and what each stuck input does. Exits 1 if a rule fails.

const DT: f64 = 0.05; // s
const ABSENT: f64 = 1.0; // a supply must be gone this long before its return counts
const FAN_T: f64 = 45.0; // no fan edge for this long = stopped (never under 40 s with tolerance)
const HOLD: f64 = 18.0; // latch memory without power (100 uF, about 70 uF at 3 V, 5 uA, 3.1 V to 1.8 V)

#[derive(Clone, Copy, Default, Debug)]
struct In { v48: bool, pack: bool, hot: bool, low: bool, sdreq_n: bool, good: bool, fan_dead: bool, ack: bool }
const NAMES: [&str; 8] = ["V48_OK", "PACK_OK", "HOT", "LOW", "SDREQ_N", "MOD_GOOD", "FAN_DEAD", "ACK"];
impl In { fn stick(&mut self, i: usize, v: bool) {
    *[&mut self.v48, &mut self.pack, &mut self.hot, &mut self.low, &mut self.sdreq_n, &mut self.good, &mut self.fan_dead, &mut self.ack][i] = v } }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Why { None, Request, Heat, Fan, Empty, Cut }

const SETTLE: f64 = 0.3; // ignore a lost module supply this soon after the input supply came back
const COUNT_CUTS: bool = true; // false = the older rule, only heat counts and an unexplained cut is not latched

/// Chip state. `cuts` counts hardware cuts in a row: heat, fan, or the module's supply lost while RUN is on and a supply is there.
struct Chip { off: bool, why: Why, ran: bool, was_good: bool, steady: f64, ackt: f64, acklow: bool, cuts: u8, gone48: f64, gonep: f64, armed: bool }
impl Chip {
    fn new() -> Self { Chip { off: false, why: Why::None, ran: false, was_good: false, steady: 0.0, ackt: 0.0, acklow: false, cuts: 0, gone48: 0.0, gonep: 0.0, armed: false } }
    /// Priority of causes: heat, empty, fan, request.
    fn cause(i: &In) -> Why {
        if i.hot { Why::Heat } else if i.low { Why::Empty } else if i.fan_dead { Why::Fan } else if i.good && !i.sdreq_n { Why::Request } else { Why::None } }
    /// Returns (RUN, REPORT).
    fn step(&mut self, i: In) -> (bool, bool) {
        let back48 = i.v48 && self.gone48 >= ABSENT; let backp = i.pack && self.gonep >= ABSENT;
        self.gone48 = if i.v48 { 0.0 } else { self.gone48 + DT }; self.gonep = if i.pack { 0.0 } else { self.gonep + DT };
        let lost = self.was_good && !i.good; self.was_good = i.good;
        self.steady = if i.v48 || i.pack { self.steady + DT } else { 0.0 };
        // ACK: a person confirmed on the module's screen or app. Only in report mode, only after ACK was seen low, held 5 s, cool, fan turning.
        if self.cuts < 2 || !i.good { self.acklow = false; self.ackt = 0.0 } else {
            if !i.ack { self.acklow = true; self.ackt = 0.0 } else if self.acklow && !i.hot && !i.fan_dead { self.ackt += DT }
            if self.ackt >= 5.0 { self.cuts = 0 }
        }
        if backp { self.cuts = 0 } // a person pressed the pack's button
        if self.off {
            if back48 || backp { self.armed = true } // remembered until it is cool and charged enough
            if self.armed && !i.hot && !i.low { self.off = false; self.armed = false; self.ran = false; self.why = Why::None }
        } else if self.ran {
            let mut c = if self.steady < SETTLE && (i.hot || i.fan_dead) { Why::None } else { Self::cause(&i) }; // no supply also reads as hot
            if c == Why::None && lost && self.steady >= SETTLE && COUNT_CUTS { c = Why::Cut } // a separate cut or a supply fault acted
            if c != Why::None {
                if matches!(c, Why::Heat | Why::Fan | Why::Cut) { self.cuts = (self.cuts + 1).min(2) }
                if c == Why::Request && self.cuts < 2 { self.cuts = 0 }
                self.off = true; self.why = c; self.armed = false;
            }
        }
        let run = !self.off && !i.hot && !i.low; // before the first start hot or low only waits
        self.ran |= run; (run, self.cuts >= 2)
    }
}

/// The board around the chip. The temperature cut and the fan timer are separate parts. The timer runs from the module's own
/// supply, so it can only say "dead" while the module is powered. It tells the chip, which latches, and after 0.2 s also cuts power itself.
/// `timer: false` is the older design: the timer sat in the chip and only ran while MOD_GOOD was high.
struct World { v48: bool, pack: bool, temp: f64, vsys_low: bool, fan_ok: bool, want_off: bool, ack: bool,
    chip: Option<Chip>, unpowered: f64, hot: bool, up: f64, on: bool, report: bool, stick: Option<(usize, bool)>, timer: bool, nofan: f64, streak: f64, longest: f64, t: f64, starts: u32, bad: u32 }
impl World {
    fn new() -> Self { World { v48: false, pack: false, temp: 35.0, vsys_low: false, fan_ok: true, want_off: false, ack: false, chip: None, unpowered: 1e9, hot: false,
        up: 0.0, on: false, report: false, stick: None, timer: true, nofan: 0.0, streak: 0.0, longest: 0.0, t: 0.0, starts: 0, bad: 0 } }
    fn run(&mut self, secs: f64) -> &mut Self { for _ in 0..(secs / DT).round() as usize { self.tick() } self }
    fn tick(&mut self) {
        self.t += DT; let p = self.v48 || self.pack;
        if self.temp >= 60.0 { self.hot = true } else if self.temp <= 50.0 { self.hot = false } // 60 C cut, 50 C restart (skul to confirm)
        self.unpowered = if p { 0.0 } else { self.unpowered + DT };
        if self.unpowered > HOLD { self.chip = None } else if p && self.chip.is_none() { self.chip = Some(Chip::new()) }
        let good = self.up > 0.05;
        let good_pin = match self.stick { Some((5, v)) => v, _ => good };
        self.nofan = if self.fan_ok || !self.on || (!self.timer && !good_pin) { 0.0 } else { self.nofan + DT };
        let dead = self.nofan >= FAN_T;
        let mut i = In { v48: self.v48, pack: self.pack, hot: self.hot || !p, /* the sensor circuit has no memory: no supply reads as hot */ low: self.vsys_low && !self.v48, good,
            sdreq_n: !(self.want_off && self.up > 5.0), fan_dead: dead, ack: self.ack };
        if let Some((k, v)) = self.stick { i.stick(k, v) }
        let (run, rep) = self.chip.as_mut().map_or((false, false), |c| c.step(i)); self.report = rep;
        let on = run && !self.hot && p && !(self.timer && self.nofan >= FAN_T + 0.2); // the separate cuts
        if on && !self.on { self.starts += 1 }
        self.up = if on { self.up + DT } else { 0.0 }; self.on = on;
        self.streak = if on && !self.fan_ok { self.streak + DT } else { 0.0 }; self.longest = self.longest.max(self.streak);
        if on && self.temp >= 60.0 { self.bad += 1 }
    }
}

fn main() {
    let mut fails = 0;
    let mut ok = |name: &str, pass: bool| { println!("{} {}", if pass { "ok  " } else { "FAIL" }, name); if !pass { fails += 1 } };
    println!("## Truth table: chip running, supplies present\n\nHOT LOW FAN_DEAD GOOD SDREQ_N -> action");
    for n in 0..32u8 { let b = |k: u8| n >> k & 1 == 1; let i = In { hot: b(4), low: b(3), fan_dead: b(2), good: b(1), sdreq_n: b(0), ..In::default() };
        let c = Chip::cause(&i); println!(" {}   {}     {}      {}      {}    -> {}", b(4) as u8, b(3) as u8, b(2) as u8, b(1) as u8, b(0) as u8, if c == Why::None { "run".into() } else { format!("off, {:?}", c) }); }

    println!("\n## Rules");
    let mut w = World::new(); w.pack = true; w.run(10.0); ok("first power-up on the pack starts", w.on);
    let mut w = World::new(); w.v48 = true; w.run(10.0); ok("first power-up on 48 V starts", w.on);
    w.want_off = true; w.run(10.0); ok("clean shutdown turns off", !w.on); w.want_off = false; w.run(600.0); ok("and stays off for 10 min", !w.on);
    w.v48 = false; w.run(0.5); w.v48 = true; w.run(5.0); ok("48 V gone 0.5 s: stays off", !w.on);
    w.v48 = false; w.run(1.2); w.v48 = true; w.run(5.0); ok("48 V gone 1.2 s: starts", w.on);
    let mut w = World::new(); w.v48 = true; w.pack = true; w.run(10.0); w.want_off = true; w.run(10.0); w.want_off = false; w.pack = false; w.run(2.0); w.pack = true; w.run(5.0);
    ok("pack switched on again: starts", w.on);
    w.want_off = true; w.run(10.0); w.want_off = false; w.v48 = false; w.run(60.0); ok("off, then 48 V removed with pack in: stays off", !w.on);

    let mut w = World::new(); w.temp = 65.0; w.v48 = true; w.run(60.0); ok("power-up while hot: waits", !w.on); w.temp = 55.0; w.run(60.0); ok("still waits at 55 C", !w.on);
    w.temp = 45.0; w.run(5.0); ok("starts below the restart level", w.on);
    w.temp = 61.0; w.run(1.0); ok("heat stop", !w.on); w.temp = 40.0; w.run(600.0); ok("cooling alone doesn't restart it", !w.on);
    w.temp = 55.0; w.hot = true; w.v48 = false; w.run(2.0); w.v48 = true; w.run(5.0); ok("48 V back while hot: waits", !w.on);
    w.temp = 40.0; w.run(5.0); ok("then starts once cool", w.on); ok("no report mode after one heat stop", !w.report);
    w.temp = 61.0; w.run(1.0); w.temp = 40.0; w.v48 = false; w.run(5.0); w.v48 = true; w.run(5.0); ok("second heat stop in a row: starts in report mode", w.on && w.report);
    w.want_off = true; w.run(10.0); w.want_off = false; w.v48 = false; w.run(5.0); w.v48 = true; w.run(5.0); ok("report mode survives a 48 V cycle of 5 s", w.report);
    w.v48 = false; w.run(40.0); w.v48 = true; w.run(5.0); ok("KNOWN LIMIT: report mode is lost after 40 s with no supply at all", !w.report);
    let mut w = World::new(); w.v48 = true; w.pack = true; w.run(10.0); for _ in 0..2 { w.temp = 61.0; w.run(1.0); w.temp = 40.0; w.v48 = false; w.run(2.0); w.v48 = true; w.run(5.0); }
    let r = w.report; w.pack = false; w.run(2.0); w.pack = true; w.run(1.0); ok("the pack's button clears report mode", r && !w.report);
    let mut w = World::new(); w.temp = 61.0; w.v48 = true; w.run(5.0); w.v48 = false; w.run(120.0); w.v48 = true; w.run(5.0); ok("hot after a total power loss: waits", !w.on);

    let mut w = World::new(); w.v48 = true; w.run(10.0); w.fan_ok = false; w.run(40.0); ok("fan stopped 40 s: still on", w.on); w.run(6.0); ok("fan stopped 46 s: off", !w.on);
    let mut w = World::new(); w.pack = true; w.run(10.0); w.vsys_low = true; w.run(1.0); ok("empty pack: off", !w.on); w.vsys_low = false; w.run(60.0); ok("rebound alone doesn't restart it", !w.on);
    w.v48 = true; w.run(3.0); ok("48 V arriving starts it", w.on);
    let mut w = World::new(); w.pack = true; w.run(10.0); w.want_off = true; w.run(10.0); w.want_off = false;
    for _ in 0..200 { w.pack = false; w.run(0.2); w.pack = true; w.run(0.1); } ok("bouncing contact, 200 times 0.2 s: stays off", !w.on);
    let mut w = World::new(); w.v48 = true; w.run(3600.0); ok("one hour of normal running: one start, no stop", w.on && w.starts == 1);

    println!("\n## One input stuck: what the head does\n\ninput = value | starts on 48 V | clean shutdown holds | heat stop | after cooling, 10 min | dead fan");
    let mut unsafe_ = 0;
    for k in 0..8 { for v in [false, true] {
        let mk = || { let mut w = World::new(); w.stick = Some((k, v)); w.v48 = true; w.run(200.0); w };
        let w = mk(); let a = w.on; unsafe_ += w.bad;
        let mut w = mk(); w.want_off = true; w.run(10.0); w.run(60.0); let b = !w.on;
        let mut w = mk(); w.temp = 65.0; w.run(5.0); let c = !w.on; unsafe_ += w.bad; w.temp = 40.0; w.run(600.0); let d = w.on;
        let mut w = World::new(); w.stick = Some((k, v)); w.v48 = true; w.run(10.0); w.fan_ok = false; w.run(60.0); let e = !w.on;
        println!("{} = {} | {} | {} | {} | {} | {}", NAMES[k], v as u8, if a { "yes" } else { "no" }, if b { "yes" } else { "NO" }, if c { "off" } else { "ON" }, if d { "RESTARTS" } else { "stays off" }, if e { "off" } else { "STAYS ON" });
    } }
    ok("no stuck input keeps the head on at 60 C (the separate cut does this)", unsafe_ == 0);

    println!("\n## Stopped fan with one input stuck: longest time powered without a fan, over 10 min");
    let fan = |k: usize, v: bool, timer: bool| { let mut w = World::new(); w.timer = timer; w.stick = Some((k, v)); w.v48 = true; w.run(10.0); w.fan_ok = false; w.run(600.0); (w.longest, w.starts) };
    let mut worst: f64 = 0.0;
    for k in 0..8 { for v in [false, true] { let (l, s) = fan(k, v, true); worst = worst.max(l); println!("{} = {} | {:.0} s | {} starts", NAMES[k], v as u8, l, s) } }
    ok("OLD DESIGN: \"supply good\" stuck low hides a stopped fan (must be caught without the separate timer)", fan(5, false, false).0 > 500.0);
    ok("separate timer: \"supply good\" stuck low, fan stopped: off within 50 s and stays off", { let (l, s) = fan(5, false, true); l < 50.0 && s == 1 });
    ok("separate timer: no stuck input leaves it powered more than 50 s at a time without a fan", worst < 50.0);
    println!("\n## Double fault: fan stopped and the timer's signal to the chip stuck low");
    let mut w = World::new(); w.stick = Some((6, false)); w.v48 = true; w.run(10.0); w.fan_ok = false; w.run(600.0);
    ok("one run of 45 s, then off: no loop", !w.on && w.starts == 1 && w.longest < 50.0);
    w.v48 = false; w.run(2.0); w.v48 = true; w.run(5.0); ok("a 48 V cycle starts it again, one cut so far", w.on && !w.report);
    w.run(100.0); let off = !w.on; w.v48 = false; w.run(2.0); w.v48 = true; w.run(5.0); ok("after the second cut in a row: report mode", off && w.on && w.report);
    let mut w = World::new(); w.stick = Some((2, false)); w.v48 = true; w.run(10.0); w.temp = 61.0; w.run(1.0); w.temp = 40.0; w.run(600.0);
    ok("HOT stuck low: the separate cut is latched, cooling doesn't restart it", !w.on && w.starts == 1);
    let mut w = World::new(); w.v48 = true; w.run(10.0); for _ in 0..50 { w.v48 = false; w.run(0.2); w.v48 = true; w.run(3.0); }
    ok("50 short 48 V dropouts without a pack: not taken for a cut", w.on && !w.report);
    let mut w = World::new(); w.v48 = true; w.run(10.0); for _ in 0..2 { w.fan_ok = false; w.run(60.0); w.fan_ok = true; w.v48 = false; w.run(2.0); w.v48 = true; w.run(5.0); }
    ok("two fan stops in a row: report mode", w.on && w.report);
    println!("\n## Report mode: running and leaving it");
    let rep = |stick: Option<(usize, bool)>| { let mut w = World::new(); w.stick = stick; w.v48 = true; w.run(10.0); for _ in 0..2 { w.temp = 61.0; w.run(1.0); w.temp = 40.0; w.v48 = false; w.run(2.0); w.v48 = true; w.run(5.0); } w };
    let mut w = rep(None); w.run(600.0); ok("the module runs in report mode for as long as it needs", w.on && w.report);
    w.ack = true; w.run(3.0); w.ack = false; w.run(1.0); ok("confirmation held 3 s: not enough", w.report);
    w.ack = true; w.run(6.0); w.ack = false; w.run(1.0); ok("confirmation held 5 s: leaves report mode, keeps running", w.on && !w.report);
    let mut w = rep(Some((7, true))); w.run(600.0); ok("confirmation line stuck high: stays in report mode", w.on && w.report);
    let mut w = rep(None); w.temp = 61.0; w.run(1.0); ok("too hot in report mode: still cut", !w.on);
    let mut w = rep(None); w.want_off = true; w.run(10.0); w.want_off = false; w.run(600.0); ok("shut down from report mode: stays off", !w.on);
    let mut w = rep(None); w.fan_ok = false; w.run(40.0); let a = w.on; w.run(6.0); ok("LIMIT: with a dead fan it has 45 s to report", a && !w.on);
    println!("\n{} failed", fails); if fails > 0 { std::process::exit(1) }
}
