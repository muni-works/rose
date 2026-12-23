//! Shutdown latch: behaviour model and tests. The rules are in latch_rules.rs, the same file the chip's program uses.
//! Run: rustc -O -o /tmp/latch_model tools/latch_model.rs && /tmp/latch_model
//! Prints the truth table, the restart rules and what each stuck input does. Exits 1 if a rule fails.

#[path = "latch_rules.rs"] mod latch_rules;
use latch_rules::*;

const DT: f64 = STEP as f64 / 1000.0; // s
const FAN_T: f64 = 45.0; // no fan edge for this long = stopped (never under 40 s with tolerance)
const HOLD: f64 = 13.0; // latch memory without power at 85 C (C890 about 70 uF, 2.8 V to 1.61 V, 6.2 uA)

/// Tests about a pack or its button. Without the battery part they could no longer fail, so they come out (audit, 2026-12-23), they don't pass. Found by a copy that marks every test which feeds the rules a pack, then sorted by hand.
const NEEDS_PACK: &[&str] = &[
    "first power-up on the pack starts",
    "pack switched on again: starts",
    "off, then 48 V removed with pack in: stays off",
    "the pack's button clears report mode",
    "empty pack: off",
    "rebound alone doesn't restart it",
    "48 V arriving starts it",
    "bouncing contact, 200 times 0.2 s: stays off",
    "the pack coming back starts it",
    "with a pack nothing stops",
    "the test's gap in V12 isn't a fault",
    "failed trip test: 48 V held off, head runs from the pack",
    "pack in, dead converter, flickering contact: at most 3 closings, the h",
    "pack in, converter that starts and fails again: at most 4 closings",
    "good converter, V12 still draining when the contact returns: never hel",
    "the trip test's own gaps don't count",
    "dip to 28.3 V for 0.3 s every 5 s: head runs, 48 V not held off",
    "dip to 28.3 V, then 29 to 31.9 V for 60 s: not held off",
    "48 V swinging between 29 and 36.9 V onto a dead converter: at most 4 closings, head runs on",
    "V12 gone in the band: held open only until 48 V is surely there",
    "pack pulled meanwhile: the short hold ends",
    "60 s of low 48 V isn't a person: held off stays",
    "aged pack swinging 29 to 33 V, or 34 to 38 V, at any step rate: not he",
    "converter that keeps restarting by itself ends in held off",
    "one gap in V12 a minute doesn't add up",
    "good converter, flickering contact: 48 V is never held off",
    "the 2 s check of Q44 doesn't trip it",
    "48 V without 12 V for 4 s, pack in: 48 V held off, head runs",
    "held off survives a reset of the chip",
    "48 V away for 9.95 s doesn't release it",
    "10 s neither, because 12 V had been up: may be Q1",
    "the pack coming back doesn't, its button does",
    "a pack that's there or comes back doesn't get past it, its button does",
    "weak pack drops out while starting: empty, not a hardware cut",
    "good Q15: passes at every pack voltage and capacitance",
    "Q15 shorted: runs on the pack alone, never with 48 V there",
    "Q15 dead (gate missing), 0.35 to 0.7 V: told apart from shorted and go",
    "Q15 dead: runs on the neck, not from the pack alone",
    "Q15 on its diode, pack alone: told after 1 s, cut after 75 s",
    "good FETs, 0.15 V in the path and 50 mV of error: nothing",
    "Q15 dead, running from the neck with a full pack: not cut (audit)",
    "Q3 on its diode with a lower pack in: still found",
    "single bad readings add up to nothing",
    "three bad readings of four: found",
    "stuck FET: sit of up to 60 s and 13 s of shutdown always end before th",
    "the pack's button lets it try again, the start test then says no",
    "good Q15: passes and Q44 closes",
    "shorted Q15: Q44 never closes, held off and said so",
    "shorted Q3, Q15 good or shorted: the same, also after 1 ms without 48 ",
    "a failed test alone keeps Q44 open too",
    "dip into the band: Q15 tested before Q44 closes, whatever U32 did",
    "the same with Q3 shorted: held off",
    "48 V gone for 20 ms, then back through 35 V: still tested first",
    "eight an hour: allowed, as with gaps",
    "with a pack 48 V may be low at the start",
    "the pack's button clears neither",
    "with a pack the head runs on it, 48 V stays off, also after its button",
    "gaps over 10 s: ten closings an hour at most, then held off and said s",
    "the tenth closing still counts as a person, the next gap ends it",
    "an hour without 48 V doesn't end it",
    "nor does a reset of the chip",
    "chip resets after six: head off as after any reset",
    "and the count goes on: four more, not ten",
    "nine swaps an hour for a while: never held off",
    "noticed, held for good, head runs on from the pack",
    "reset before the flash is written: still marked, and 10 s without 48 V",
    "memory gone, pack there all along: still blocked, not erased",
    "the pack's button gets past it; erased only after 60 s of good 12 V",
    "button pressed with Q1 still shorted: held again",
    "CHUK_EN open from the start, 12 V never came: held, but free again aft",
    "healthy head, off and on the neck: never held",
    "remembered in every pattern, also with V12 itself shorted, head stays ",
    "shorts when Q44 closes again in the trip test: marked",
    "one closing per press, then held again",
    "pack too low for output, Q1 good: one press starts the head on the nec",
    "healthy pack: counts once, only after its output is back",
    "watchdog restart or woken by voltage: never",
    "new number without the voltage going away: no",
    "too low for output: the message alone, once, only with no voltage at t",
    "no number stored: the first is only noted, the next press counts",
    "the press that wakes this chip counts, an old one doesn't",
    "255 to 0",
    "single frames that never agree: no",
    "hold set while the pack runs since a press: that press and a watchdog ",
    "nor after a reset of this chip, with or without its supply",
    "no frame before the hold: the first number is only the start",
    "another pack: with the same number one more press, with a smaller one ",
    "one broken frame: nothing",
    "no frames: nothing, and it says so",
    "pack voltage: 6 and 7 V, and with the charger on only with its message",
];
/// The first board has no pack. With --cfg pack both cases run.
const PACKS: &[bool] = if PACK { &[false, true] } else { &[false] };
const NAMES: [&str; 10] = ["V48_OK", "PACK_OK", "HOT", "LOW", "SDREQ_N", "MOD_GOOD", "FAN_DEAD", "VSYS_OK", "SENSOR", "V48_SAG"];
fn stick(i: &mut In, k: usize, v: bool) { *[&mut i.v48, &mut i.pack, &mut i.hot, &mut i.low, &mut i.sdreq_n, &mut i.good, &mut i.fan_dead, &mut i.vsys, &mut i.sensor, &mut i.sag][k] = v }

/// The board around the chip. The temperature cut and the fan timer are separate parts. The timer runs from the module's own
/// supply, so it can only say "dead" while the module is powered. It tells the chip, which latches, and after 0.2 s also cuts power itself.
/// `timer: false` is the older design: the timer sat in the chip and only ran while MOD_GOOD was high.
struct World { v48: bool, pack: bool, temp: f64, off2: f64, open2: bool, cut_stuck: bool, heat: Heat, absent: [f64; 2], rearm: bool, wrong: u32, hottest: f64, stick_at: f64, vsys_low: bool, fan_ok: bool, want_off: bool,
    chip: Option<Chip>, unpowered: f64, hot: bool, up: f64, on: bool, report: bool, stick: Option<(usize, bool)>, timer: bool, nofan: f64, streak: f64, longest: f64, t: f64, starts: u32, bad: u32, u32_off: bool, run_low: f64, shorted: bool, tries: u32, sag: f64, lag: f64, down: f64, ov: bool }
impl World {
    fn new() -> Self { World { v48: false, pack: false, temp: 35.0, off2: 0.0, open2: false, cut_stuck: false, heat: Heat::new(), absent: [0.0; 2], rearm: true, wrong: 0, hottest: 0.0, stick_at: 0.0, vsys_low: false, fan_ok: true, want_off: false, chip: None, unpowered: 1e9, hot: false,
        up: 0.0, on: false, report: false, stick: None, timer: true, nofan: 0.0, streak: 0.0, longest: 0.0, t: 0.0, starts: 0, bad: 0, u32_off: false, run_low: 0.0, shorted: false, tries: 0, sag: 0.0, lag: 0.0, down: 0.0, ov: false } }
    fn run(&mut self, secs: f64) -> &mut Self { for _ in 0..(secs / DT).round() as usize { self.tick() } self }
    fn tick(&mut self) {
        self.t += DT; let p = self.v48 || self.pack;
        if self.temp >= 60.0 { self.hot = true } else if self.temp <= 50.0 { self.hot = false }
        if self.cut_stuck { self.hot = false } // 60 C cut, 50 C restart (skul to confirm)
        self.unpowered = if p { 0.0 } else { self.unpowered + DT };
        if self.unpowered > HOLD { self.chip = None } else if p && self.chip.is_none() { self.chip = Some(Chip::new()) }
        let good = self.up > 0.05; // rearm: 48 V or the pack really came back after a second or more without it
        let press = self.pack && self.absent[1] >= 0.99; // in this model the pack only goes and comes by its button
        for (now, was) in [(self.v48, 0), (self.pack, 1)] { if now { if self.absent[was] >= 0.99 { self.rearm = true } self.absent[was] = 0.0 } else { self.absent[was] += DT } }
        let good_pin = match self.stick { Some((5, v)) => v, _ => good };
        self.nofan = if self.fan_ok || !self.on || (!self.timer && !good_pin) { 0.0 } else { self.nofan + DT };
        let dead = self.nofan >= FAN_T;
        let th = |t: f64| if p { Some((t * 10.0) as i16) } else { None };
        let (chip_hot, sensor) = self.heat.step(th(self.temp), if self.open2 { None } else { th(self.temp + self.off2) }, good);
        let fed = self.pack || (self.v48 && !self.u32_off && !self.shorted && self.run_low < 0.3); self.down = if fed { 0.0 } else { self.down + DT }; self.sag = (self.sag - DT).max(0.0);
        let mut i = In { press, rose: false, testing: false, low48: false, diode: false, untested: false, weak48: false, drop48: !self.v48, v12: self.v48 && !self.u32_off && !self.shorted && self.run_low < 0.3, over: self.ov && self.v48, sag: self.sag > 0.0, sensor, vsys: fed || (self.down <= self.lag && self.t > 1.0), v48: self.v48, pack: self.pack, hot: chip_hot, /* no supply reads as hot */ low: self.vsys_low && !self.v48, good,
            sdreq_n: !(self.want_off && self.up > 5.0), fan_dead: dead };
        if let (Some((k, v)), true) = (self.stick, self.t > self.stick_at) { stick(&mut i, k, v) }
        let (run, rep) = self.chip.as_mut().map_or((false, false), |c| c.step(i)); self.report = rep;
        // U32 stays latched off until RUN has been low for 0.3 s; a short latches it again at once
        self.run_low = if run { 0.0 } else { self.run_low + DT }; if self.run_low >= 0.3 || !self.v48 { self.u32_off = false }
        if self.shorted && run && self.v48 && !self.u32_off { self.u32_off = true; self.tries += 1 }
        let on = run && (self.pack || !self.u32_off) && !self.hot && p && !(self.timer && self.nofan >= FAN_T + 0.2); // the separate cuts
        if on && !self.on { self.starts += 1; if !self.rearm { self.wrong += 1 } self.rearm = false }
        if on { self.hottest = self.hottest.max(self.temp) }
        self.up = if on { self.up + DT } else { 0.0 }; self.on = on;
        self.streak = if on && !self.fan_ok { self.streak + DT } else { 0.0 }; self.longest = self.longest.max(self.streak);
        if on && self.temp >= 60.0 { self.bad += 1 }
    }
}

/// Flash as the programmer leaves it
fn fresh() -> [[u64; WORDS]; 2] { let mut f = [[BLANK; WORDS]; 2]; f[0][0] = Log::first(); f }
fn main() {
    let mut fails = 0;
    let mut out = std::collections::BTreeSet::new(); let mut ran = 0;
    let mut ok = |name: &str, pass: bool| { if !PACK { if let Some(n) = NEEDS_PACK.iter().find(|n| name.starts_with(**n)) { out.insert(*n); return } } ran += 1; println!("{} {}", if pass { "ok  " } else { "FAIL" }, name); if !pass { fails += 1 } };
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
    for k in 0..10 { for v in [false, true] {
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
    for k in 0..10 { for v in [false, true] { let (l, s) = fan(k, v, true); worst = worst.max(l); println!("{} = {} | {:.0} s | {} starts", NAMES[k], v as u8, l, s) } }
    ok("OLD DESIGN: \"supply good\" stuck low hides a stopped fan (must be caught without the separate timer)", fan(5, false, false).0 > 500.0);
    ok("separate timer: \"supply good\" stuck low, fan stopped: off within 50 s and stays off", { let (l, s) = fan(5, false, true); l < 50.0 && s == 1 });
    ok("no stuck input makes a stopped fan's run repeat", (0..10).all(|k| [false, true].iter().all(|&v| fan(k, v, true).1 <= 1)));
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
    println!("\n## Neck contact breaks for an instant, no pack: U32 latched off, 48 V still there");
    let brk = |w: &mut World| { w.u32_off = true; w.sag = 0.5 };
    let dip = |w: &mut World| { brk(w); w.run(0.1); let off = !w.on; w.run(4.0); off && w.on };
    let why = |w: &World| w.chip.as_ref().unwrap().why;
    let mut w = World::new(); w.v48 = true; w.run(10.0); ok("comes back by itself, no report mode", dip(&mut w) && !w.report);
    ok("second and third time too", dip(&mut w) && dip(&mut w)); brk(&mut w); w.run(600.0); ok("fourth time: off, and says why", !w.on && why(&w) == Why::Dip);
    w.v48 = false; w.run(2.0); w.v48 = true; w.run(60.0); ok("then 48 V away for 2 s doesn't start it: could be a loose contact", !w.on);
    w.v48 = false; w.run(11.0); w.v48 = true; w.run(5.0); ok("away for 11 s does, and gives the tries back", w.on && dip(&mut w) && dip(&mut w) && dip(&mut w));
    let mut w = World::new(); w.v48 = true; w.run(10.0); w.want_off = true; w.run(10.0); w.want_off = false; let n = (0..50).filter(|_| { w.v48 = false; w.run(2.0); w.v48 = true; w.run(5.0); let r = w.on; w.want_off = true; w.run(10.0); w.want_off = false; r }).count(); ok("loose contact, 50 times 2 s away after a shutdown: starts three times, not 50", n == 3);
    w.pack = true; w.run(5.0); ok("the pack coming back starts it", w.on);
    let mut w = World::new(); w.v48 = true; w.run(10.0); let n = (0..200).filter(|_| { let r = dip(&mut w); w.run(660.0); r }).count(); ok("one break every 11 min: three retries in all, running doesn't give them back", n == 3 && !w.on && w.starts == 4);
    ok("VSYS_OR falls up to 0.05 s later than the module's supply: still taken for a contact break", (0..=1).all(|k| { let mut w = World::new(); w.lag = k as f64 * DT; w.v48 = true; w.run(10.0); dip(&mut w) && !w.report }));
    let mut w = World::new(); w.v48 = true; w.run(10.0); w.u32_off = true; w.run(600.0); let a = !w.on && w.starts == 1 && why(&w) == Why::Cut; w.v48 = false; w.run(1.2); w.v48 = true; w.run(60.0); let b = !w.on; w.v48 = false; w.run(11.0); w.v48 = true; w.run(5.0); ok("no drop seen on 48 V: off, no retry, not after 1.2 s without the contact either. After 11 s it starts", a && b && w.on);
    for sag in [false, true] { let mut w = World::new(); w.v48 = true; w.run(10.0); for _ in 0..200 { w.shorted = true; if sag { w.sag = 0.5 } w.run(5.0); w.shorted = false; w.run(660.0); }
        println!("     short of 5 s every 11 min, drop on 48 V seen: {}. {} starts in 37 h", sag, w.starts); ok("audit: a fault that comes back after more than 10 min doesn't restart without end", !w.on && w.starts <= 4); }
    for sag in [false, true] { let mut w = World::new(); w.v48 = true; w.run(10.0); w.shorted = true; if sag { w.sag = 0.5 } w.run(3600.0); println!("     short behind the switch, drop on 48 V seen: {}. {} tries in an hour, {:?}", sag, w.tries, why(&w)); ok("a real short: 2 tries at most, then off", !w.on && w.tries <= 2); }
    let mut w = World::new(); w.shorted = true; w.v48 = true; w.run(3600.0); println!("     short from the start: {} tries in an hour", w.tries); ok("short already there at power-up: one try", !w.on && w.tries == 1 && why(&w) == Why::NoRail);
    w.v48 = false; w.run(5.0); w.v48 = true; w.run(60.0); ok("and a neck contact gone for 5 s doesn't start it again", !w.on && w.tries == 1);
    let mut w = World::new(); w.v48 = true; w.run(10.0); w.ov = true; w.u32_off = true; w.run(5.0); w.v48 = false; w.run(1.2); w.v48 = true; w.run(600.0); ok("over-voltage latch seen: 1.2 s without the contact doesn't start it", !w.on && w.starts == 1 && why(&w) == Why::Over);
    { let mut worst = 0; for on in [0.5, 1.0, 2.0, 3.0, 3.9, 5.0] { for away in [0.05, 0.3, 0.9, 1.2] { for sag in [false, true] { let mut w = World::new(); w.v48 = true; w.run(10.0); w.shorted = true;
        while w.t < 3600.0 { if sag { w.sag = 0.5 } w.run(on); w.v48 = false; w.run(away); w.v48 = true; } worst = worst.max(w.tries); if w.on { worst = 999 } } } }
        println!("     flickering contact onto a short, 48 cases of an hour each: {} tries at most", worst); ok("audit: a flickering contact can't switch onto a fault without end", worst <= 8); }
    let mut w = World::new(); w.u32_off = true; w.v48 = true; { let c = &mut w; for _ in 0..200 { c.run_low = 0.0; c.u32_off = true; c.tick(); } } ok("48 V there, 12 V never comes: its own reason, not over-voltage", !w.on && why(&w) == Why::NoRail);
    let mut w = World::new(); w.v48 = true; w.run(10.0); w.v48 = false; w.run(0.2); w.u32_off = true; w.v48 = true; w.u32_off = true; w.run(10.0); ok("contact away for 0.2 s: runs again", w.on);
    let mut w = World::new(); w.v48 = true; w.pack = true; w.run(10.0); brk(&mut w); w.run(60.0); ok("with a pack nothing stops", w.on && w.starts == 1);
    ok("VSYS_OK stuck low, heat cut, cooled to 56.9, 52 or 40 C: not taken for a contact break", [56.9, 52.0, 40.0].iter().all(|&t| { let mut w = World::new(); w.stick = Some((7, false)); w.v48 = true; w.run(20.0); w.temp = 61.0; w.run(0.05); w.temp = t; w.run(5.0); w.temp = 40.0; w.run(600.0); !w.on && w.starts == 1 }));
    let mut w = World::new(); w.v48 = true; w.run(20.0); w.temp = 61.0; w.sag = 0.5; w.run(0.05); w.temp = 40.0; w.hot = false; w.run(600.0); ok("heat cut and a drop on 48 V at the same moment: no retry, the rail was still there", !w.on && w.starts == 1);
    { let mut s = Sag::default(); for _ in 0..5000 { s.ms(48_000); } let calm = (0..5000).all(|k| !s.ms(48_000 - (k % 40) * 50)); let hit = s.ms(43_000); let held = (0..499).all(|_| s.ms(48_000)); ok("Sag: 2 V of ripple doesn't count, a drop of 5 V does, for 0.5 s", calm && hit && held && !s.ms(48_000));
        let mut s = Sag::default(); for _ in 0..5000 { s.ms(52_000); } ok("Sag: a pack falling 1 V per s doesn't count", (0..15_000u32).all(|k| !s.ms(52_000 - k))); }
    { let mut c = Chip::new(); let r = In { v48: true, vsys: true, sdreq_n: true, good: true, ..In::default() }; let x = In { vsys: false, good: false, sag: true, ..r }; for _ in 0..40 { c.step(r); } for _ in 0..3 { c.step(x); while !c.step(x).0 {} for _ in 0..40 { c.step(r); } }
        let mut d = Chip::boot(c.save(), true); d.step(x); for _ in 0..20 { d.step(r); } d.step(x); ok("the count survives a dip of the chip's own supply", (0..2000).all(|_| !d.step(x).0)); }
    { // trip test on a simple board: V12 with 0.26 s, latch Q60/Q61, Q44 back 60 ms after the latch lets go
        let sim = |dead_trip: bool, q44_stuck: bool, no_clear: bool, gone_at: u32| { let mut x = TripTest::new(); let (mut v, mut l, mut back, mut n) = (12_300f64, false, 0u32, 0u32);
            for k in 0..4000u32 { let v48 = k < gone_at || k > gone_at + 300; if !v48 { l = false }
                let o = x.ms(v48, v as u32, l); if o.push && !dead_trip && v > 9e3 { l = true } if o.clear && !no_clear { l = false }
                back = if l || !v48 { 60 } else { back.saturating_sub(1) }; let on = q44_stuck || back == 0; if on { v = 12_300.0 } else { v -= v / 260.0 } if l { n += 1 } }
            (x.at, l, n) };
        let g = sim(false, false, false, 9999); println!("trip test: good board, latch on for {} ms", g.2); ok("trip test: good board passes, latch released", g.0 == Trip::Good && !g.1);
        ok("trip test: dead comparator or driver found", sim(true, false, false, 9999).0 == Trip::Bad); ok("trip test: Q44 stuck on found", sim(false, true, false, 9999).0 == Trip::Bad);
        ok("trip test: latch that doesn't let go found, stays off", { let r = sim(false, false, true, 9999); r.0 == Trip::Bad && r.1 });
        ok("trip test: 48 V lost at any moment of it: no wrong fault", (0..1000).step_by(7).all(|g| sim(false, false, false, g).0 == Trip::Good));
        ok("trip test: supplied module only with a pack and its go-ahead", (0..32u8).all(|n| { let b = |k: u8| n >> k & 1 == 1; trip_go(b(0), b(1), b(2), b(3), b(4)) == (b(0) && b(1) && (!b(2) || (PACK && b(3) && b(4)))) }));
        { let mut any = |f: &dyn Fn(u32) -> bool| { let mut g = GoAhead::default(); (0..5000).any(|k| g.ms(f(k))) };
            ok("go-ahead: steady high, steady low or a single change is a no", !any(&|_| true) && !any(&|_| false) && !any(&|k| k > 900) && !any(&|k| k < 900));
            ok("go-ahead: chip-select traffic of 1 to 25 ms or 100 ms and slower is a no", [1, 2, 5, 10, 25, 100, 250].iter().all(|&h| !any(&|k| k / h % 2 == 1)));
            ok("go-ahead: 10 Hz is a yes, also 25 % off", [40, 50, 62].iter().all(|&h| any(&|k| k / h % 2 == 1)));
            let mut g = GoAhead::default(); let mut last = 0; for k in 0..3000u32 { if g.ms(k < 1000 && k / 50 % 2 == 1) { last = k } } ok("go-ahead: ends within 0.1 s of the last change", last >= 950 && last < 1100); }
        { let mut x = TripTest::new(); let mut l = false; for _ in 0..300 { if x.ms(true, 12_300, l).push { l = true } if x.at == Trip::Fall { break } } let o = x.ms(false, 11_000, l); ok("trip test: go-ahead lost in the middle releases the latch at once", l && o.clear && !o.push && x.at == Trip::Wait); }
        let r = In { v48: true, pack: true, vsys: true, sdreq_n: true, good: true, v12: true, ..In::default() }; let mut c = Chip::new(); for _ in 0..40 { c.step(r); } for _ in 0..30 { c.step(In { v12: false, ..r }); } ok("the test's gap in V12 isn't a fault", !c.hold48()); c.trip_fault(false); ok("failed trip test: 48 V held off, head runs from the pack", c.step(r).0 && c.hold48()); }
    { // audit, cases3.rs: pack in, converter dead, the neck contact flickers. Every closing of Q44 counts
        let g = In { v48: true, pack: true, vsys: true, sdreq_n: true, good: true, v12: true, ..In::default() };
        let mut most = 0; let mut off = false;
        for on in [1, 2, 10, 40, 60, 100, 160] { for away in [1, 2, 6, 24, 100, 198] { let mut c = Chip::new(); for _ in 0..200 { c.step(g); } let mut n = 0; let mut was = true;
            for k in 0..72_000u32 { let v = k % (on + away) >= away; let q = v && !c.hold48(); if q && !was { n += 1 } was = q; off |= !c.step(In { v48: v, v12: false, ..g }).0; } most = most.max(n) } }
        println!("pack in, dead converter, flickering contact: at most {most} closings an hour"); ok("pack in, dead converter, flickering contact: at most 3 closings, the head runs on", most <= 3 && !off);
        let mut worst = 0; for up in [1u32, 4, 5, 6, 7, 20, 40, 100, 400] { for on in [2, 10, 40, 60, 78, 100, 160, 600] { for away in [1, 2, 6, 24, 100, 190] { if on <= up + 1 { continue } /* one step for the hold to end */ /* V12 never fails while the contact is made: a good converter, as far as anyone can see */ let mut c = Chip::new(); for _ in 0..200 { c.step(g); } let (mut n, mut since, mut was) = (0, 0u32, true);
            for k in 0..72_000u32 { let v = k % (on + away) >= away; let cl = v && !c.hold48(); if cl && !was { n += 1; since = 0 } was = cl; since += 1; c.step(In { v48: v, v12: cl && since <= up, ..g }); } worst = worst.max(n) } } }
        println!("converter that starts and fails again: at most {worst} closings an hour"); ok("pack in, converter that starts and fails again: at most 4 closings", worst <= 4);
        let mut bad = false; for away in 1..12u32 { let mut c = Chip::new(); for _ in 0..200 { c.step(g); } let mut v = 12.3f64; for k in 0..72_000u32 { let p = k % 100; let on = p >= away + 1; if on { v = 12.3 } else { v *= (-0.05f64 / 0.26).exp() } bad |= !c.step(In { v48: p >= away, v12: v > 9.0, ..g }).0 || c.held(); } } ok("good converter, V12 still draining when the contact returns: never held off", !bad);
        let mut c = Chip::new(); for _ in 0..200 { c.step(g); } for _ in 0..5 { for _ in 0..8 { c.step(In { v12: false, testing: true, ..g }); } for _ in 0..100 { c.step(g); } } ok("the trip test's own gaps don't count", !c.held());
        { // nerv: 48 V dips while the robot catches a stumble, or an aged pack stays low. Q44 opens under 28.9 or 27.4 V, closes over 31.0 or 28.2 V, V12 60 ms later. Pack in
            let run = |off_mv: u32, on_mv: u32, f: &dyn Fn(u32) -> u32| { let mut c = Chip::new(); for _ in 0..200 { c.step(g); } let (mut q, mut late, mut bad) = (true, 9, false); for k in 0..72_000u32 { let mv = f(k); if mv < off_mv { q = false; late = 0 } else if mv > on_mv { q = true } if q { late += 1 }
                let (v48, low48) = v48_level(mv); bad |= !c.step(In { v48, low48, v12: q && late > 1, ..g }).0 || c.held(); } bad };
            let both = |f: &dyn Fn(u32) -> u32| run(28_850, 31_000, f) || run(27_390, 28_240, f);
            ok("dip to 28.3 V for 0.3 s every 5 s: head runs, 48 V not held off", !both(&|k| if k % 100 < 6 { 28_300 } else { 44_000 }));
            ok("dip to 28.3 V, then 29 to 31.9 V for 60 s: not held off", [29_000, 30_500, 30_900, 31_900].iter().all(|&m| !both(&|k| match k % 1400 { 0..=5 => 28_300, 6..=1205 => m, _ => 44_000 })));
            // audit, cases7.rs and dip.rs: U32 with its own levels (off 30.2..32.7, on 31.6..36.2 V), reading 2 % off, 5 ms steps, 48 V swinging. The lowest sample of each step counts
            let u32s = [(31.6, 30.2), (33.9, 31.4), (36.2, 32.7), (36.2, 30.2)];
            let swing = |lo: f64, hi: f64, per: f64, (von, voff): (f64, f64), err: f64| { let mut c = Chip::new(); for _ in 0..200 { c.step(g); } let (mut q, mut n, mut v12, mut down, mut mn, mut runs) = (true, 0u32, false, 0.0f64, 99.0f64, true);
                for k in 0..720_000u32 { let v = (lo + hi) / 2.0 + (hi - lo) / 2.0 * (k as f64 * 0.005 * std::f64::consts::TAU / per).cos(); mn = mn.min(v * (1.0 + err)); let was = q; q = !c.hold48() && if q { v >= voff } else { v >= von }; if q && !was { n += 1 } if q { down = 0.0 } else { down += 0.005; v12 &= down <= 0.08 }
                    if k % 10 == 9 { let (v48, low48) = v48_level((mn * 1000.0) as u32); mn = 99.0; runs &= c.step(In { v48, low48, v12, ..g }).0 } } (n, runs) };
            let mut worst = 0; let mut runs = true; for (lo, hi) in [(29.0, 36.9), (30.0, 36.5), (30.0, 34.0), (31.0, 40.0), (28.0, 45.0)] { for per in [0.5, 3.0, 20.0] { for l in u32s { for err in [-0.02, 0.0, 0.02] { let (n, r) = swing(lo, hi, per, l, err); worst = worst.max(n); runs &= r } } } }
            println!("dead converter, 48 V swinging through the band, pack in: at most {worst} closings an hour"); ok("48 V swinging between 29 and 36.9 V onto a dead converter: at most 4 closings, head runs on", worst <= 4 && runs);
            let mut c = Chip::new(); for _ in 0..200 { c.step(g); } c.step(In { v48: false, low48: true, v12: false, ..g }); let soft = c.hold48() && !c.held(); c.step(In { v12: false, ..g }); ok("V12 gone in the band: held open only until 48 V is surely there", soft && !c.hold48());
            let mut c = Chip::new(); for _ in 0..200 { c.step(g); } c.step(In { v48: false, low48: true, v12: false, ..g }); c.step(In { v48: false, low48: true, v12: false, pack: false, ..g }); ok("pack pulled meanwhile: the short hold ends", !c.hold48());
            let dip = |lo: f64, d: f64, times: u32| { let h = In { pack: false, ..g }; let mut c = Chip::new(); for _ in 0..400 { c.step(h); } let mut back = 0; for _ in 0..times { let (mut q, mut up, mut lost, mut b) = (true, 99.0f64, false, false);
                for k in 0..400 { let t = k as f64 * 0.05; let v = if t < d { lo } else { 45.0 }; q = if q { v >= 31.4 } else { v >= 33.9 }; let good = q && up > 1.7; let (v48, low48) = v48_level((v * 1000.0) as u32); let (run, _) = c.step(In { v48, low48, v12: q, vsys: q, good, sag: t < 0.5, ..h }); up = if run { up + 0.05 } else { 0.0 }; lost |= !good; b = lost && good } if b { back += 1 } } back };
            ok("no pack, dip to 30.5 or 31 V for 0.05 to 9 s: head comes back by itself", [30.5, 31.0].iter().all(|&lo| [0.05, 0.3, 0.9, 2.0, 5.0, 9.0].iter().all(|&d| dip(lo, d, 1) == 1)));
            ok("but three times at most", dip(31.0, 0.3, 8) == 3);
            let mut c = Chip::new(); for _ in 0..200 { c.step(g); } c.trip_fault(false); for _ in 0..1200 { c.step(In { v48: false, low48: true, v12: false, ..g }); } c.step(In { v12: false, ..g }); ok("60 s of low 48 V isn't a person: held off stays", c.held());
            ok("aged pack swinging 29 to 33 V, or 34 to 38 V, at any step rate: not held off", (1..20).all(|h| !both(&|k| if k / h % 2 == 0 { 33_000 } else { 29_000 }) && !both(&|k| if k / h % 2 == 0 { 38_000 } else { 34_000 }))); }
        let mut most = 0; for up in [1u32, 2, 5] { for dn in [2u32, 20, 60, 79] { let mut c = Chip::new(); for _ in 0..200 { c.step(g); } let (mut n, mut was) = (0, true); for k in 0..72_000u32 { let v = !c.hold48() && k % (up + dn) >= dn; if v && !was { n += 1 } was = v; c.step(In { v12: v, ..g }); } most = most.max(if c.hold48() { n } else { 99_999 }) } }
        println!("48 V steady, converter restarts by itself for under 0.3 s: at most {most} restarts, then held off"); ok("converter that keeps restarting by itself ends in held off", most <= 50);
        let mut c = Chip::new(); for _ in 0..200 { c.step(g); } for _ in 0..6 { c.step(In { v12: false, ..g }); for _ in 0..1250 { c.step(g); } } ok("one gap in V12 a minute doesn't add up", !c.hold48());
        let mut c = Chip::new(); for _ in 0..200 { c.step(g); } let mut h = false; for k in 0..72_000u32 { let v = k % 66 >= 6; h |= !c.step(In { v48: v, v12: v && k % 66 >= 8, ..g }).0 || c.held(); } ok("good converter, flickering contact: 48 V is never held off", !h);
        let mut c = Chip::new(); for _ in 0..200 { c.step(g); } for _ in 0..40 { c.step(In { v12: false, ..g }); } ok("the 2 s check of Q44 doesn't trip it", !c.hold48());
        for _ in 0..90 { c.step(In { v12: false, ..g }); } ok("48 V without 12 V for 4 s, pack in: 48 V held off, head runs", c.hold48() && c.step(g).0);
        let d = Chip::boot(c.save(), true); ok("held off survives a reset of the chip", d.hold48());
        for _ in 0..199 { c.step(In { v48: false, v12: false, ..g }); } c.step(In { v12: false, ..g }); ok("48 V away for 9.95 s doesn't release it", c.hold48());
        for _ in 0..200 { c.step(In { v48: false, v12: false, ..g }); } c.step(In { v12: false, ..g }); ok("10 s neither, because 12 V had been up: may be Q1", c.hold48());
        for _ in 0..30 { c.step(In { pack: false, v48: false, v12: false, ..g }); } c.step(In { v12: false, ..g }); let bare = c.hold48(); c.step(In { v12: false, press: true, ..g }); ok("the pack coming back doesn't, its button does", bare && !c.hold48()); }
    { let r = In { v48: true, vsys: true, sdreq_n: true, good: true, ..In::default() }; let mut c = Chip::new(); for _ in 0..40 { c.step(r); } c.step(In { over: true, ..r }); let s = c.store();
        let boot = || { let mut d = Chip::boot([0, 0], true); d.stored(true); d }; let mut d = boot(); let mut any = false; for k in 0..4000u32 { any |= d.step(In { v48: k % 400 > 250, vsys: false, good: false, ..r }).0 }
        ok("stored over-voltage: memory gone, 48 V taken away and back ten times, still off", s && !any && d.why == Why::Over && !d.store());
        let p = In { v48: false, pack: true, ..r }; let mut d = boot(); let a = (0..100).any(|_| d.step(p).0); for _ in 0..30 { d.step(In { pack: false, vsys: false, good: false, ..p }); } let a = a || (0..100).any(|_| d.step(p).0); d.step(In { press: true, ..p }); let b = (0..100).any(|_| d.step(p).0); ok("a pack that's there or comes back doesn't get past it, its button does", !a && b);
        let mut d = Chip::boot([0, 0], true); d.stored(false); ok("nothing stored: starts", d.step(r).0); }
    println!("\n## Two sensors: comparator stuck at \"cool\"");
    let hot = |f: &dyn Fn(&mut World)| { let mut w = World::new(); f(&mut w); w.v48 = true; w.run(10.0); let a = w.on; for _ in 0..800 { w.temp = (w.temp + 0.005).min(75.0); w.run(0.05); } for _ in 0..600 { w.temp += 0.05; w.run(0.5); } (a, w.hottest, w.on) };
    let (a, h, on) = hot(&|w| w.cut_stuck = true); println!("     hottest while on: {:.1} C", h); ok("comparator stuck: the chip stops the head by 66 C", a && !on && h < 66.1);
    let (a, h, on) = hot(&|w| { w.cut_stuck = true; w.off2 = -10.0 }); ok("the same with TH2 at a spot 10 C cooler: still by 66 C, from TH1", a && !on && h < 66.1);
    let (a, h, on) = hot(&|w| w.off2 = -14.0); ok("comparator good: cuts first, at 60 C", a && !on && h < 60.1);
    ok("sensors 20 C apart, or TH2 open: no start", !hot(&|w| w.off2 = -20.0).0 && !hot(&|w| w.open2 = true).0);
    let mut w = World::new(); w.v48 = true; w.run(10.0); w.off2 = 20.0; w.run(20.0); let a = w.on; w.run(15.0); ok("20 C apart while running: off after 30 s", a && !w.on && w.chip.as_ref().unwrap().why == Why::Sensor);
    let mut w = World::new(); w.v48 = true; w.run(10.0); w.open2 = true; w.run(1.0); ok("TH2 opens while running: off", !w.on);

    println!("\n## Every input stuck, from five moments on, over one long sequence");
    // start, clean stop, 48 V cycle, heat, cooling, cycle, dead fan, cycle, change to the pack, empty, rebound, pack off and on
    let long = |s: Option<(usize, bool)>, at: f64, cut_stuck: bool| { let mut w = World::new(); w.stick = s; w.stick_at = at; w.cut_stuck = cut_stuck; w.v48 = true; w.run(20.0);
        w.want_off = true; w.run(10.0); w.want_off = false; w.run(60.0); w.v48 = false; w.run(2.0); w.v48 = true; w.run(28.0); // 120 s
        for _ in 0..60 { w.temp += 0.6; w.run(1.0); } w.temp = 40.0; w.run(120.0); w.v48 = false; w.run(2.0); w.v48 = true; w.run(18.0); // 320 s
        w.fan_ok = false; w.run(200.0); w.fan_ok = true; w.v48 = false; w.run(2.0); w.v48 = true; w.run(18.0); w.pack = true; w.run(10.0); w.v48 = false; w.run(50.0); // 600 s
        w.vsys_low = true; w.run(5.0); w.vsys_low = false; w.run(300.0); w.pack = false; w.run(2.0); w.pack = true; w.run(20.0); w };
    let w = long(None, 0.0, false); ok("nothing stuck: 5 starts, each after a real return of supply", w.starts == 5 && w.wrong == 0 && w.on);
    let (mut worst_t, mut worst_f, mut bad) = (0.0f64, 0.0f64, vec![]);
    for k in 0..10 { for v in [false, true] { for at in [0.0, 25.0, 200.0, 400.0, 700.0] { for cs in [false, true] { let w = long(Some((k, v)), at, cs);
        worst_f = worst_f.max(w.longest); worst_t = worst_t.max(if cs { 0.0 } else { w.hottest });
        if w.wrong > 0 { bad.push(format!("{} = {} from {} s{}: {} start without a supply coming back", NAMES[k], v as u8, at, if cs { ", comparator stuck" } else { "" }, w.wrong)) }
        if cs && w.hottest > 66.7 { bad.push(format!("{} = {} from {} s, comparator stuck too: {:.0} C", NAMES[k], v as u8, at, w.hottest)) } } } } }
    for b in &bad { println!("     {}", b) }
    println!("     hottest {:.1} C, longest without a fan {:.0} s", worst_t, worst_f);
    ok("one input stuck: never on over 60.1 C, never over 50 s without a fan", worst_t < 60.6 && worst_f < 50.0);

    println!("\n## Report mode: running and leaving it");
    let rep = |stick: Option<(usize, bool)>| { let mut w = World::new(); w.stick = stick; w.v48 = true; w.run(10.0); for _ in 0..2 { w.temp = 61.0; w.run(1.0); w.temp = 40.0; w.v48 = false; w.run(2.0); w.v48 = true; w.run(5.0); } w };
    let mut w = rep(None); w.run(600.0); ok("the module runs in report mode for as long as it needs", w.on && w.report);
    let mut w = rep(None); w.temp = 61.0; w.run(1.0); ok("too hot in report mode: still cut", !w.on);
    let mut w = rep(None); w.want_off = true; w.run(10.0); w.want_off = false; w.run(600.0); ok("shut down from report mode: stays off", !w.on);
    let mut w = rep(None); w.fan_ok = false; w.run(40.0); let a = w.on; w.run(6.0); ok("LIMIT: with a dead fan it has 45 s to report", a && !w.on);
    let mut w = rep(None); w.want_off = true; w.run(10.0); w.want_off = false; w.run(1.0); w.v48 = false; w.run(5.0); w.v48 = true; w.run(5.0); ok("nothing the module does leaves report mode", w.on && w.report);

    println!("\n## Levels");
    ok("SYS_PU: leakage of 1 V is fine, a FET shorted through 10k is found", !has_voltage(1000, 12_000) && has_voltage(12_000 * 122 / 132, 12_000));
    { let (mut a, mut b, mut c) = (Over::default(), Over::default(), Over::default());
        ok("over-voltage: 3 ms steady is enough", !(0..2).any(|_| a.ms(18_000)) && a.ms(18_000));
        ok("one or two readings from plugging in a pack: no", !(0..2000).any(|t| b.ms(if t % 1000 < 2 { 18_400 } else { 12_600 })));
        ok("U32 switching on and off, over for 1 ms in every 60: found within 0.3 s", (0..300).any(|t| c.ms(if t % 60 == 0 { 15_000 } else { 11_000 })));
        let r = In { v48: true, pack: true, vsys: true, sdreq_n: true, good: true, ..In::default() }; let mut c = Chip::new(); for _ in 0..40 { c.step(r); } let was = c.step(r).0; c.step(In { over: true, ..r });
        let mut any = false; for k in 0..400 { let gone = k % 100 < 40; any |= c.step(In { v48: !gone, pack: !gone, vsys: !gone, ..r }).0 } ok("then off for good, 48 V and pack cycles don't bring it back", was && !any && c.why == Why::Over);
        let m = c.save(); let mut d = Chip::boot(m, true); let mut any = false; for k in 0..200 { any |= d.step(In { v48: k > 40, vsys: k > 40, ..r }).0 } ok("also after a reset with good memory", !any && d.why == Why::Over);
        let mut d = Chip::boot([0, 0], true); let mut any = false; for _ in 0..60 { any |= d.step(r).0 } ok("everything unplugged until the memory is gone: starts again", any);
        let mut c = Chip::new(); c.step(In { over: true, ..r }); ok("over-voltage before the first start: no start", !(0..100).any(|_| c.step(r).0)); }
    ok("weak pack drops out while starting: empty, not a hardware cut", is_low(9_700, false, true, true) && !is_low(9_700, false, true, false) && !is_low(9_700, true, true, true));

    println!("\n## Resets and memory");
    let run = In { v48: true, vsys: true, sdreq_n: true, ..In::default() };
    let on = || { let mut c = Chip::new(); for _ in 0..20 { c.step(run); } c };
    let c = on(); let m = c.save(); let mut d = Chip::boot(m, false); ok("chip resets while the head runs: off, stays off", (0..100).all(|_| !d.step(run).0) && d.why == Why::Cut);
    for _ in 0..30 { d.step(In { v48: false, ..run }); } ok("then a 48 V cycle starts it", d.step(run).0);
    let mut c = on(); c.step(In { sdreq_n: false, good: true, ..run }); let m = c.save(); let mut d = Chip::boot(m, false); ok("reset while latched off: still off", !d.step(run).0 && d.why == Why::Request);
    let bad = (0..64).all(|b| { let mut x = m; x[b / 32] ^= 1 << (b % 32); let mut d = Chip::boot(x, false); !d.step(run).0 && d.why == Why::Memory }); ok("any single flipped bit: latched off", bad);
    ok("all zeros or all ones: latched off", [[0; 2], [!0; 2]].iter().all(|&x| !Chip::boot(x, false).step(run).0));
    ok("bad memory after the chip's own supply was gone: fresh start", Chip::boot([0; 2], true).step(run).0);
    let mut d = Chip::boot(m, true); ok("good memory after a short dip of its supply: still off", !d.step(run).0);

    let mut c = on(); c.switch_fault(); ok("switch fault: off", (0..100).all(|_| !c.step(run).0) && c.why == Why::Switch);
    for _ in 0..30 { c.step(In { v48: false, vsys: false, ..run }); } ok("and tests again after a 48 V cycle", c.step(run).0);

    println!("\n## Start test of both switches");
    // Which parts are stuck on: Q40 Q41 Q52 | Q54 Q55 Q56. RUN_OK is up 60 ms after the wave starts and gone 200 ms after it stops.
    let start = |x: [bool; 6], wdt_at: u32, pulls: bool| { let mut s = Starter::new(); let (mut ro, mut o, mut pulse, mut most, mut edge) = (0i32, OFF, 0u32, 0u32, None);
        for t in 0..3000u32 { ro = if o.wave { (ro + 10).min(1200) } else { (ro - 3).max(0) };
            let one = x[0] || ((x[1] || !(o.hot1 && pulls)) && (x[2] || ro >= 600)); let two = x[3] || ((x[4] || !(o.hot2 && pulls)) && (x[5] || o.en2));
            let pu = one && two; if s.at != Start::On { pulse = if pu { pulse + 1 } else { 0 }; most = most.max(pulse) }
            o = s.ms(true, t >= wdt_at, pu, false); if o.wave && edge.is_none() { edge = Some(t) } }
        (s.at, most, edge) };
    let (a, p, e) = start([false; 6], 0, true); ok("all good: starts, SYS_PU empty throughout the test", a == Start::On && p == 0 && e.unwrap() >= 1300);
    for (k, n) in ["Q40", "Q41", "Q52", "Q54", "Q55", "Q56"].iter().enumerate() { let mut x = [false; 6]; x[k] = true; let (a, p, _) = start(x, 0, true);
        ok(&format!("{} stuck on: refuses, SYS_PU up for {} ms", n, p), a == Start::Fault && p <= 2) }
    ok("any combination stuck on: refuses", (1..64).all(|b| { let mut x = [false; 6]; for k in 0..6 { x[k] = b >> k & 1 == 1 } start(x, 0, true).0 == Start::Fault }));
    ok("Q57 and Q58 don't pull: refuses", start([false; 6], 0, false).0 == Start::Fault);
    ok("no edge before the watchdog reads back as running", start([false; 6], 700, true).2.unwrap() >= 2000);
    let (a, _, e) = start([false; 6], u32::MAX, true); ok("watchdog never runs: no edge at all", a != Start::On && e.is_none());

    println!("\n## Start test of Q15 and Q44: VSYS_OR held by 4.4k with U15 off, then free");
    // caps 55 uF -30 % to +20 %, plus V12's 60 uF and its own 2k while Q3 conducts. pack in V, short in ohm across Q15, q44: V12 stays at 12.3 V
    let test = |pack: Option<f64>, drop: f64, short: f64, q44: bool, c: f64, was: f64| { let (mut v, mut v12) = (was, was);
        for k in 0..13_000u32 { let held = k < 8_000; let dt = 1e-4; if q44 { v12 = 12.3 } else { v12 -= v12 / 2000.0 * dt / 60e-6 }
            v -= if held { v / 4400.0 * dt / c } else { 0.0 };
            if v12 > v { v = v12 }
            if let Some(p) = pack { if held { v = v.max(p - drop); if short < 1e6 { v += (p - v) * (1.0 - (-dt / (short * c)).exp()) } } else if k > 8_200 { v = v.max(p) } }
            if k == 7_999 { v12 = v12.min(v); let h = v; let f = if let Some(p) = pack { if q44 { p.max(12.3) } else { p.max(h) } } else { h }; return ((h * 1000.0) as u32, (f * 1000.0) as u32) } }
        unreachable!() };
    let (mut good, mut bad15, mut good44, mut bad44) = (true, true, true, true);
    for c in [38e-6, 55e-6, 80e-6] { for drop in [0.35, 0.5, 0.7] { for was in [0.0, 12.6] {
        for pack in [7.5, 9.0, 11.0, 12.6] { let (h, f) = test(Some(pack), drop, 1e9, false, c, f64::min(was, pack)); good &= q15_opens(h, f); good44 &= q44_opens(h, (pack * 1000.0) as u32);
            for r in [0.001, 1.0, 30.0] { let (h, f) = test(Some(pack), drop, r, false, c, f64::min(was, pack)); bad15 &= !q15_opens(h, f) }
            if pack < 12.0 { let (h, _) = test(Some(pack), drop, 1e9, true, c, 12.3); bad44 &= !q44_opens(h, (pack * 1000.0) as u32) } }
        let (h, _) = test(None, drop, 1e9, false, c, was); good44 &= q44_opens(h, 0); let (h, _) = test(None, drop, 1e9, true, c, was); bad44 &= !q44_opens(h, 0); } } }
    ok("good Q15: passes at every pack voltage and capacitance", good); ok("Q15 shorted, up to 30 ohm: found", bad15);
    ok("good Q44: passes, also right after a run on 48 V without a pack", good44); ok("Q44 stuck: found without a pack and with one under 12.0 V", bad44);
    ok("Q15 shorted: runs on the pack alone, never with 48 V there", may_run(Q15::Shorted, false) && !may_run(Q15::Shorted, true) && may_run(Q15::Good, true));
    ok("Q15 dead (gate missing), 0.35 to 0.7 V: told apart from shorted and good", [7.5f64, 9.0, 11.0, 12.6].iter().all(|&p| { let mv = |v: f64| (v * 1000.0) as u32; [0.35, 0.5, 0.7].iter().all(|&d| q15(mv(p - d), mv(p - d), mv(p)) == Q15::Dead && q15(mv(p - d), mv(p), mv(p)) == Q15::Good) && [0.0, 0.08].iter().all(|&d| q15(mv(p - d), mv(p - d), mv(p)) == Q15::Shorted) }));
    ok("Q15 dead: runs on the neck, not from the pack alone", may_run(Q15::Dead, true) && !may_run(Q15::Dead, false));

    println!("\n## FET stuck on its body diode while running");
    { let run = |v12: u32, pack: u32, vsys: u32| { let mut d = Diode::new(); let (mut w, mut k) = (0, 0); for t in 1..=2000u32 { let (a, b) = d.step(v12, pack, vsys); if a && w == 0 { w = t * STEP } if b && k == 0 { k = t * STEP } } (w, k) };
        ok("Q15 on its diode, pack alone: told after 1 s, cut after 75 s", run(0, 11_000, 10_300) == (1000, 75_000)); ok("Q3 on its diode, no pack: the same", run(12_300, 0, 11_550) == (1000, 75_000));
        ok("good FETs, 0.15 V in the path and 50 mV of error: nothing", run(12_300, 11_000, 12_100) == (0, 0) && run(0, 9_300, 9_100) == (0, 0) && run(12_300, 12_600, 12_450) == (0, 0));
        ok("Q15 dead, running from the neck with a full pack: not cut (audit)", [12_000u32, 12_300].iter().all(|&v| [0, 50, 100, 150].iter().all(|&p| run(v, 12_600, (v - p).max(12_050)) == (0, 0))));
        ok("Q3 on its diode with a lower pack in: still found", run(12_300, 11_000, 11_550) == (1000, 75_000));
        let mut d = Diode::new(); let mut w = false; for k in 0..2000 { w |= d.step(0, 11_000, if k % 200 == 0 { 10_300 } else { 10_950 }).0 } ok("single bad readings add up to nothing", !w);
        let mut d = Diode::new(); let mut w = false; for k in 0..200 { w |= d.step(0, 11_000, if k % 4 == 0 { 10_950 } else { 10_300 }).0 } ok("three bad readings of four: found", w);
        // coordinator: the 75 s cut must not come while the robot still sits down. The computer starts the sit with the warning and asks for power off after `sit` + `down`, 60 s + 13 s at the latest
        let mut seed = 1u32; let mut rnd = |n: u32| { seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345); (seed >> 16) % n }; let mut least = u32::MAX; let mut early = false;
        for run in 0..3000u32 { let (sit, down) = if run < 50 { (60_000, 13_000) } else { (1_000 + rnd(59_001), rnd(13_001)) }; let bad = if run % 3 == 0 { 100 } else { 51 + rnd(49) }; let mut d = Diode::new(); let r = In { pack: true, vsys: true, good: true, sdreq_n: true, ..In::default() }; let mut c = Chip::new(); for _ in 0..40 { c.step(r); } let (mut told, mut t) = (None, 0u32);
            loop { let (w, k) = d.step(0, 11_000, if rnd(100) < bad { 10_300 } else { 10_950 }); if w && told.is_none() { told = Some(t) } let ask = told.map_or(false, |x| t >= x + sit + down); if k { if let Some(x) = told { least = least.min(t - x) } }
                let (on, _) = c.step(In { diode: k, sdreq_n: !ask, ..r }); if !on { early |= c.why == Why::Diode; break } t += STEP; if t > 4_000_000 { break } } }
        // the same with a computer that ignores the warning: how long after it the cut comes at the earliest, with any flicker
        for bad in 51..=100u32 { let mut d = Diode::new(); let (mut told, mut t) = (None, 0u32); loop { let (w, k) = d.step(0, 11_000, if rnd(100) < bad { 10_300 } else { 10_950 }); if w { told.get_or_insert(t); } else { told = None } if k { least = least.min(t - told.unwrap()); break } t += STEP; if t > 20_000_000 { break } } }
        println!("cut at the earliest {} ms after the warning", least); ok("stuck FET: sit of up to 60 s and 13 s of shutdown always end before the chip's own cut", !early && least >= 74_000);
        let r = In { pack: PACK, v48: !PACK, vsys: true, good: true, sdreq_n: true, ..In::default() }; let mut c = Chip::new(); for _ in 0..40 { c.step(r); } c.step(In { diode: true, ..r }); let off = (0..200).all(|_| !c.step(r).0) && c.why == Why::Diode; let d = Chip::boot(c.save(), true); ok("cut: stays off, reason survives a reset", off && d.why == Why::Diode);
        for _ in 0..30 { c.step(In { pack: false, vsys: false, good: false, ..r }); } ok("the pack's button lets it try again, the start test then says no", c.step(In { press: true, ..r }).0); }

    println!("\n## Q15 tested on every return of 48 V, before Q44 closes");
    { // 1 ms. Pack 9 to 12.6 V, 0.45 to 5 A, 60 uF, reading filter 1.7 ms, dividers up to 0.3 V apart. V12 falls through R994 with 0.26 s. short: ohm across Q15
        let go = |pack: f64, amp: f64, short: f64, err: f64, gap: u32, q3: bool| { let (mut q, mut c) = (Q15Live::new(), Chip::new()); let g = In { v48: true, pack: true, vsys: true, good: true, sdreq_n: true, v12: true, ..In::default() }; for _ in 0..200 { c.step(g); }
            let (mut v12, mut fs, mut fb, mut push, mut closed, mut trip, mut low) = (12.3f64, pack, pack, false, None, false, 99.0f64);
            for t in 0..6000u32 { let v48 = t >= gap; let on = closed.is_some(); if on { v12 = 12.3 } else if q3 { v12 = pack - 0.05 } else { v12 *= (-0.001f64 / 0.26).exp() }
                let drop = if push { f64::min(0.55 + 0.04 * amp, amp * short) } else { 0.01 }; let vsys = pack - 0.02 * amp - drop; low = low.min(vsys); trip |= push && v12 / 13.27 * 0.4 + 0.162 >= 0.4;
                fs += (vsys + err - fs) / 1.7; fb += (pack - fb) / 1.7; let mv = |v: f64| (v * 1000.0) as u32;
                push = q.ms(!on && q15_need(true, !v48, v12 >= 9.0), v48, true, mv(v12), mv(fb), mv(fs)); if q.at == Live::Bad { c.q15_fault() } if q.at == Live::Fed { c.q3_fault() }
                if t % 50 == 0 || t == 0 || t == gap { c.step(In { v48, v12: v12 >= 9.0, untested: q.busy(), ..g }); } if v48 && !c.hold48() && closed.is_none() { closed = Some(t - gap) } }
            (closed, trip, low, c.held()) };
        let (mut good, mut bad, mut fed, mut latch, mut late, mut low) = (true, true, true, false, 0, 99.0f64);
        for pack in [9.0, 11.0, 12.6] { for amp in [0.45, 1.8, 5.0] { for err in [-0.3, 0.0, 0.3] { for gap in [1u32, 5, 40, 80, 101, 200, 600, 3000] { let (c, t, l, h) = go(pack, amp, 1e9, err, gap, false); good &= c.is_some() && !h; late = late.max(c.unwrap_or(9999)); latch |= t; low = low.min(l - pack);
            for r in [0.001, 0.03] { let (c, t, _, h) = go(pack, amp, r, err, gap, false); bad &= c.is_none() && h; latch |= t }
            for r in [0.001, 1e9] { let (c, t, _, h) = go(pack, amp, r, err, gap, true); fed &= c.is_none() && h; latch |= t } } } } }
        println!("good Q15: 48 V back in use {late} ms after its return at the latest, VSYS_OR {:.2} V under the pack for 8 ms", -low);
        ok("good Q15: passes and Q44 closes", good); ok("shorted Q15: Q44 never closes, held off and said so", bad); ok("shorted Q3, Q15 good or shorted: the same, also after 1 ms without 48 V", fed); ok("the pulse can't set the over-voltage latch", !latch);
        let mut q = Q15Live::new(); for t in 0..400 { q.ms(true, t > 9, true, 0, 12_000, 12_000); } ok("a failed test alone keeps Q44 open too", q.at == Live::Bad && q.busy()); }

    { // a dip into the band where U32 may open, 27.4 to 28.9 V, or not (audit, cases12.rs). U32 closes by itself 29 ms after 48 V is back
        let (mut untested, mut held, mut back) = (0, true, true); for low in (25_000u32..=29_500).step_by(250) { for ms in [1u32, 10, 40, 60, 80, 120, 300] { for off in [0u32, 17, 49] { for q3 in [false, true] {
            let (mut q, mut c) = (Q15Live::new(), Chip::new()); let g = In { v48: true, pack: true, vsys: true, good: true, sdreq_n: true, v12: true, ..In::default() }; for _ in 0..200 { c.step(g); } let (mut v12, mut push, mut tested, mut open, mut closed, mut mn) = (12.3f64, false, false, false, None, 99_000u32);
            for t in 0..4_000u32 { let mv48 = if t < ms { low } else { 45_000 }; mn = mn.min(mv48); open |= t < ms || c.hold48() || q.busy(); if open && t >= ms + 29 && !c.hold48() && !q.busy() { open = false; if closed.is_none() { closed = Some(tested) } }
                v12 = if !open { 12.3 } else if q3 { 11.9 } else { v12 * (-0.001f64 / 0.26).exp() }; let is = v12 >= 9.0;
                push = q.ms(q15_need(true, mv48 < STEADY_MV, is) && (open || mv48 < V48_MV), mv48 >= V48_MV, true, (v12 * 1000.0) as u32, 12_000, if push { 11_370 } else { 11_950 }); tested |= push; if q.at == Live::Bad { c.q15_fault() } if q.at == Live::Fed { c.q3_fault() }
                if t % 50 == off { let (v48, low48) = v48_level(mn); c.step(In { v48, low48, drop48: mn < STEADY_MV, v12: is, untested: q.busy(), ..g }); mn = 99_000 } }
            if closed == Some(false) { untested += 1 } if q3 { held &= c.held() && closed.is_none() } else { back &= closed == Some(true) } } } } }
        println!("dips to 28 to 33.25 V: Q44 closed untested {untested} times"); ok("dip into the band: Q15 tested before Q44 closes, whatever U32 did", untested == 0 && back); ok("the same with Q3 shorted: held off", held); }

    { // good converter and good Q15, contact breaks for a few ms every 3 s, for 10 minutes
        let mut bad = 0; for gap in [1u32, 30, 90, 150] { let (mut q, mut c) = (Q15Live::new(), Chip::new()); let g = In { v48: true, pack: true, vsys: true, good: true, sdreq_n: true, v12: true, ..In::default() }; for _ in 0..200 { c.step(g); } let (mut v12, mut push, mut up) = (12.3f64, false, 999u32);
            for t in 1..600_000u32 { let v48 = t % 3_000 >= gap; let on = v48 && !c.hold48(); up = if on { up + 1 } else { 0 }; if up > 30 { v12 = 12.3 } else { v12 *= (-0.001f64 / 0.26).exp() } let is = v12 >= 9.0;
                push = q.ms(q15_need(true, !v48, is) && !on, v48, true, (v12 * 1000.0) as u32, 12_000, if push { 11_400 } else { 11_990 }); if t % 50 == 0 || t % 3_000 == 0 { c.step(In { v48, v12: is, untested: q.busy(), ..g }); } if c.held() { bad += 1; break } } }
        let mut q = Q15Live::new(); let mut c = Chip::new(); let g = In { v48: true, pack: true, vsys: true, good: true, sdreq_n: true, v12: true, ..In::default() }; for _ in 0..200 { c.step(g); } let (mut v12, mut pushed, mut early) = (12.3f64, false, false);
        for t in 0..400u32 { let m = if t < 20 { 0 } else if t < 50 { 30_500 } else { 48_000 }; let (v48, low48) = v48_level(m); v12 *= (-0.001f64 / 0.26).exp(); let is = v12 >= 9.0; pushed |= q.ms(q15_need(true, m < STEADY_MV, is), v48, true, (v12 * 1000.0) as u32, 12_000, 11_990); if t % 10 == 0 { c.step(In { v48, low48, v12: is, untested: q.busy(), ..g }); } early |= v48 && !pushed && !c.hold48() }
        ok("48 V gone for 20 ms, then back through 35 V: still tested first", pushed && !early);
        ok("good parts, contact breaks 1 to 150 ms long, 200 times: tested each time, 48 V never held off", bad == 0); }

    println!("\n## Plug stays in, converter runs for more than a minute and fails, again and again");
    { let run = |pack: bool, life: u32, dead: u32| { let g = In { v48: true, pack, vsys: true, good: true, sdreq_n: true, v12: true, ..In::default() }; let mut c = Chip::new(); for _ in 0..200 { c.step(g); } let (mut at, mut k0, mut was, mut on) = (Vec::<u32>::new(), 0u32, true, true);
            for k in 0..216_000u32 { let q = on && !c.hold48(); if q && !was { at.push(k); k0 = k } was = q; let v12 = q && (k - k0) % (life + dead) < life; if q && v12 && k > k0 && (k - k0) % (life + dead) == 0 { at.push(k) }
                let up = pack || v12; on = c.step(In { v12, vsys: up, good: up, ..g }).0; }
            (at.iter().enumerate().map(|(i, &t)| at[i..].iter().take_while(|&&u| u - t < 72_000).count()).max().unwrap_or(0), at.len(), c.capped(), on) };
        let mut fine = true; for life in [1_201u32, 1_300, 2_400, 6_000] { for dead in [1u32, 4, 40] { let (n, all, capped, on) = run(true, life, dead); if PACK { fine &= n <= 10 && capped && on; } if PACK && dead == 1 { println!("pack in, runs {} s: {n} new starts of the converter in an hour, {all} in three, then held off: {capped}", life / 20) }
            let (n, _, _, on) = run(false, life, dead); fine &= n == 0 && !on; } } ok("with a pack ten failures an hour, then 48 V held off. Without one the first failure ends it", fine);
        let (n, _, capped, on) = run(true, 9_000, 1); println!("pack in, runs 450 s: {n} an hour, held off: {capped}"); ok("eight an hour: allowed, as with gaps", n <= 9 && !capped && on); }

    println!("\n## Failed starts without a pack, counted in flash");
    { let mut seed = 7u64; let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed };
        // cut: the power goes during this operation (0, 1, 2), then random bits are done. Returns false if it was cut
        fn apply(f: &mut [[u64; WORDS]; 2], note: Note, cut: Option<usize>, rnd: &mut dyn FnMut() -> u64) -> bool { let ops = Log::ops(f, note); for (k, op) in ops.iter().enumerate() { let torn = cut == Some(k); match *op { None => {}
            Some(Op::Erase(s)) => for w in f[s].iter_mut() { *w = if torn { *w | rnd() } else { BLANK } }, Some(Op::Write(s, i, w)) => { assert!(torn || f[s][i] == BLANK, "written twice"); f[s][i] &= if torn { w | rnd() } else { w } } } if torn { return false } } true }
        // one head without a pack. alive: ms the rail stands after RUN, then it fails with 48 V there. Returns starts in so many steps with 48 V gone `away` steps after `on` steps
        let day = |mv48: u32, steps: u32, alive: Option<u32>, away: u32, on: u32, rnd: &mut dyn FnMut() -> u64| { let mut f = fresh(); let mut c = Chip::new(); let mut s = Starts::new(); let (mut was, mut n, mut since, mut gone, mut last) = (false, 0, 0u32, 0u32, 0u32);
            for k in 0..steps { let v = k % (on + away) >= away; if v && gone > 260 { was = false; c = Chip::boot([0, 0], true); s = Starts::new(); apply(&mut f, Note::None, None, rnd); if Log::count(&f) >= STARTS { c.ten_failed(true) } } gone = if v { 0 } else { gone + 1 };
                let rail = was && v && alive.map_or(true, |a| since * STEP < a); let there = v && mv48 >= V48_MV; let i = In { weak48: mv48 < START48_MV, v48: there, low48: v && !there, sdreq_n: true, vsys: rail, v12: rail, good: rail && since > 34, sag: !v, ..In::default() }; if gone > 260 { continue }
                let (r, _) = c.step(i); let note = s.step(r, c.why, &i, if v { mv48 } else { 0 }, if rail { 12_000 } else { 0 }, Log::count(&f)); if note != Note::None { apply(&mut f, note, None, rnd); if Log::count(&f) >= STARTS { c.ten_failed(true) } }
                if r && !was { n += 1; since = 0; last = k } else { since += 1 } was = r } (n, Log::count(&f), last * STEP / 60_000) };
        let mut worst = (0, 0); for alive in [0u32, 200, 2_000, 4_000, 20_000, 55_000, 61_000, 300_000] { for away in [201u32, 250, 261, 400] { for on in [100u32, 400, 1_300, 6_100] { for mv48 in [48_000u32, 40_500, 31_500] { if on * STEP < alive + 5_000 && !(on == 100 && alive == 0) || on * STEP > alive + 70_000 { continue } let (n, c, last) = day(mv48, if alive < 60_000 { 144_000 } else { 288_000 }, Some(alive), away, on, &mut rnd); if n > 13 { println!("not stopped: {alive} ms, away {away}, on {on}: {n} starts, count {c}") } worst = (worst.0.max(n), worst.1.max(last)); } } } }
        println!("rail lives 0 s to 5 min, neck at 48, 40.5 or 31.5 V: at most {} starts, the last one after {} min", worst.0, worst.1); ok(&format!("{STARTS} failed starts, then off for good, also over lost memory"), worst.0 <= STARTS as u32 + 1);
        let (n, c, _) = day(48_000, 1_728_000, None, 261, 100, &mut rnd); println!("healthy head, plug pulled every 5 s: {n} starts, count {c}"); ok("healthy head, plug pulled every 5 s for a day: never counted", c == 0 && n > 4_000);
        // healthy, one start: plug pulled t ms after RUN, 48 V reads `fall` steps longer than the rail lives; or CHUK_EN open with 48 V there
        let pull = |t: u32, early: u32, back: Option<u32>| { let (mut c, mut s) = (Chip::new(), Starts::new()); let (mut out, mut on) = (false, true); for k in 0..400u32 { let ms = k * STEP; let off = ms >= t; let back_on = back.map_or(false, |b| ms >= t + b); let rail = on && (!off || back_on); let v = !off || ms < t + early || back.map_or(false, |b| ms >= t + b);
            let i = In { v48: v, sdreq_n: true, vsys: rail, v12: rail, good: rail && ms > 1_700 && (!off || ms > t + back.unwrap_or(0) + 1_700), ..In::default() }; let (r, _) = c.step(i); on = r; out |= s.step(r, c.why, &i, if v { 50_000 } else { 0 }, if rail { 12_000 } else { 0 }, 0) == Note::Failed; } out };
        let mut never = true; for t in (0..12_000).step_by(50) { for early in [0u32, 50, 200, 400] { for back in [None, Some(early + 50), Some(early + 300), Some(early + 3_000)] { never &= !pull(t, early, back) } } } ok("plug pulled at any moment of a start, enable contact up to 0.4 s before 48 V, put back or not: never counted", never);
        ok("the same failure with 48 V there all the time counts", pull(3_000, 60_000, None));
        let never12 = { let (mut c, mut s, mut o) = (Chip::new(), Starts::new(), false); for _ in 0..400 { let i = In { v48: true, sdreq_n: true, ..In::default() }; let (r, _) = c.step(i); o |= s.step(r, c.why, &i, 50_000, 0, 0) == Note::Failed } o || c.why != Why::NoRail }; ok("V12 never came (converter that only draws power, or CHUK_EN open): counted", never12);
        { // almost empty robot, healthy head: 48 V between 25 and 32 V in every pattern, U32 may not switch on or lets go under 28.9 V
            let mut never = true; for on_at in [28_240u32, 29_600, 31_000] { for off_at in [27_390u32, 28_850] { for low in (25_000..=32_000).step_by(250) { for per in [3u32, 30, 90] { for top in [31_800u32, 36_800, 39_000, 41_000] { let (mut c, mut s, mut q44) = (Chip::new(), Starts::new(), false); for k in 0..1_200u32 { let mv = if k < 60 { top } else if k / per % 2 == 0 { 32_500 } else { low }; let (v48, low48) = v48_level(mv);
                q44 = if q44 { mv > off_at } else { mv > on_at }; let i = In { v48, low48, weak48: mv < START48_MV, vsys: q44, v12: q44, good: q44 && k > 35, sdreq_n: true, sag: k / per % 2 == 1 && low < 28_800, ..In::default() }; let (r, _) = c.step(i); q44 &= r; never &= s.step(r, c.why, &i, mv, if q44 { 12_000 } else { 0 }, 0) != Note::Failed } } } } } }
            let g = In { v48: true, vsys: true, v12: true, good: true, sdreq_n: true, ..In::default() }; let mut c = Chip::new(); let waits = (0..1200).all(|_| !c.step(In { weak48: true, vsys: false, v12: false, good: false, ..g }).0); let starts = c.step(g).0; let stays = (0..1200).all(|_| c.step(In { v48: false, low48: true, weak48: true, ..g }).0);
            ok("no pack, under 40 V: waits, starts once it is higher, a running head stays on in the dip", waits && starts && stays);
            let mut c = Chip::new(); c.step(In { pack: true, ..g }); ok("with a pack 48 V may be low at the start", c.step(In { pack: true, weak48: true, ..g }).0);
            let mut c = Chip::new(); c.step(g); let n = (0..400).take_while(|_| c.step(In { v48: false, low48: true, vsys: false, v12: false, good: false, ..g }).0).count(); ok("no pack, neck pulled to the band by a converter that never delivers 12 V: off after 4 s", n < 85);
            // dips to 28 V, U32 lets go, then 30.5 V, where it may not switch on again
            let (mut c, mut s, mut off) = (Chip::new(), Starts::new(), false); for k in 0..600u32 { let mv = if k < 100 { 41_000 } else if k < 102 { 28_000 } else { 30_500 }; let (v48, low48) = v48_level(mv); let q = k < 101; let i = In { v48, low48, weak48: mv < START48_MV, vsys: q, v12: q, good: q && (20..100).contains(&k), sdreq_n: true, sag: (100..110).contains(&k), ..In::default() }; let (r, _) = c.step(i); off |= !r; never &= s.step(r, c.why, &i, mv, if q { 12_000 } else { 0 }, 0) != Note::Failed; } never &= off;
            let (mut c, mut s) = (Chip::new(), Starts::new()); for k in 0..600u32 { let mv = if k < 10 { 41_000 } else if k < 12 { 28_000 } else { 30_500 }; let (v48, low48) = v48_level(mv); let q = (6..11).contains(&k); let i = In { v48, low48, weak48: mv < START48_MV, vsys: q, v12: q, sdreq_n: true, ..In::default() }; let (r, _) = c.step(i); never &= s.step(r, c.why, &i, mv, if q { 12_000 } else { 0 }, 0) != Note::Failed; }
            ok("healthy head on an almost empty robot, 25 to 32 V: never counted", never); }
        // button and proof
        let run = |n: u8, pack_at: u32, secs: u32| { let (mut c, mut s) = (Chip::new(), Starts::new()); (0..secs * 20).map(|k| { let i = In { v48: true, v12: true, vsys: true, good: true, sdreq_n: true, pack: k * STEP >= pack_at, press: k * STEP == pack_at, ..In::default() }; let (r, _) = c.step(i); s.step(r, c.why, &i, 50_000, 12_000, n) }).any(|x| x == Note::Clear) };
        ok("six minutes of good running clear one less than the limit, not the limit", run(STARTS - 1, u32::MAX, 361) && !run(STARTS - 1, u32::MAX, 359) && !run(STARTS, u32::MAX, 600)); ok("the pack's button clears neither", !run(STARTS, 5_000, 6) && !run(STARTS - 1, 5_000, 6));
        let mut c = Chip::boot([0, 0], true); c.ten_failed(true); let g = In { v48: true, sdreq_n: true, ..In::default() }; let mut off = (0..2_000).all(|k| !c.step(In { v48: k % 700 > 300, ..g }).0); let mut d = Chip::boot(c.save(), false); let mut e = Chip::boot(c.save(), true); for c in [&mut d, &mut e] { off &= (0..200).all(|_| !c.step(g).0) && c.held() && c.lamp(&g, false) == 2 } ok("ten: 48 V away and back doesn't start it, a reset neither", off);
        let p = In { pack: true, vsys: true, good: true, ..g }; for _ in 0..40 { c.step(p); } let on = c.step(p).0; c.step(In { press: true, ..p }); ok("with a pack the head runs on it, 48 V stays off, also after its button", on && c.step(p).0 && c.held());
        // flash
        let mut f = fresh(); apply(&mut f, Note::None, None, &mut rnd); let mut erases = 0; for k in 0..100_000u32 { let note = if k % STARTS as u32 == STARTS as u32 - 1 { Note::Clear } else { Note::Failed }; let ops = Log::ops(&f, note); erases += ops.iter().flatten().filter(|o| matches!(o, Op::Erase(_))).count(); apply(&mut f, note, None, &mut rnd); assert_eq!(Log::count(&f) as u32, (k + 1) % STARTS as u32) } println!("100,000 events, a clear after each round of failures: {erases} erases over two sectors"); ok("wear: under 5,000 erases of 100,000", erases < 5_000);
        { let mut f = fresh(); apply(&mut f, Note::None, None, &mut rnd); for _ in 0..STARTS - 1 { apply(&mut f, Note::Failed, None, &mut rnd); } apply(&mut f, Note::Short, None, &mut rnd); for w in f[0][6..].iter_mut() { *w = 0 } apply(&mut f, Note::Try, None, &mut rnd); ok("sector full of damaged words: count, block and open Try move to the other one", Log::count(&f) == STARTS - 1 && Log::q1(&f) && Log::trying(&f) && f[1][0] != BLANK); }
        { let mut f = fresh(); apply(&mut f, Note::None, None, &mut rnd); let (mut n, mut bad) = (0u8, 0); let mut erases = 0; for k in 0..200_000u32 { let fails = rnd() % 5 == 0 && n < STARTS; if n >= STARTS || k % 50 == 49 { apply(&mut f, Note::Clear, None, &mut rnd); n = 0 }
            // a start: Try, then the end, or a reset, at any point, also in the middle of a write
            let cut = if rnd() % 4 == 0 { Some((rnd() % 3) as usize) } else { None }; let whole = apply(&mut f, Note::Try, cut, &mut rnd); erases += (Log::ops(&f, Note::Void)[1] != None) as u32; if whole && !Log::trying(&f) { bad += 1 } if !Log::trying(&f) { continue } // no Try, no closing
            let cut = if rnd() % 4 == 0 { Some((rnd() % 3) as usize) } else { None }; let reset = rnd() % 4 == 0; if !reset { apply(&mut f, if fails { Note::Failed } else { Note::Void }, cut, &mut rnd); }
            for _ in 0..3 { let c = if rnd() % 3 == 0 { Some((rnd() % 3) as usize) } else { None }; apply(&mut f, Note::None, c, &mut rnd); } apply(&mut f, Note::None, None, &mut rnd);
            let want = if fails || reset { (n + 1).min(STARTS) } else { n }; let now = Log::count(&f); if now < want || now > (n + 1).min(STARTS) || Log::trying(&f) { bad += 1 } n = now } println!("200,000 starts, resets at any point: {bad} wrong"); ok("no start gets lost through a reset: failed or cut off, it counts", bad == 0); }
        let (mut up, mut down, mut lost) = (0, 0, 0); let mut f = fresh(); apply(&mut f, Note::None, None, &mut rnd);
        for _ in 0..300_000u32 { let was = Log::count(&f) as i32; let note = if was >= STARTS as i32 || (was > 0 && rnd() % 4 == 0) { Note::Clear } else { Note::Failed }; let cut = if rnd() % 3 == 0 { Some((rnd() % 3) as usize) } else { None };
            let whole = apply(&mut f, note, cut, &mut rnd); let now = Log::count(&f) as i32; let want = if note == Note::Clear { 0 } else { (was + 1).min(STARTS as i32) };
            if now > want.max(was) { up += 1 } if whole && now != want { lost += 1 } if !whole && now < was && now != 0 { down += 1 } if !whole { apply(&mut f, Note::None, None, &mut rnd); if (Log::count(&f) as i32) != now { down += 1 } } }
        println!("300,000 events, a third with the power cut in the middle: count too high {up}, jumped {down}, wrong without a cut {lost}"); ok("a power cut while writing: old or new count, never more, nothing else lost", up == 0 && down == 0 && lost == 0); }

    println!("\n## Q1 shorted: asked before every closing of Q44");
    { type F = [[u64; WORDS]; 2]; let put = |f: &mut F, ops: [Option<Op>; 3]| for op in ops.iter().flatten() { match *op { Op::Erase(s) => f[s] = [BLANK; WORDS], Op::Write(s, i, w) => { assert_eq!(f[s][i], BLANK); f[s][i] = w } } }; let new = || { let mut f = fresh(); { let o = Log::ops(&f, Note::None); put(&mut f, o) }; f };
        // The head at 1 ms: start test, question, latch rules, flash. V12 through a shorted Q1 follows VWIDE at 1.5 V/ms, latch U42 at 13.4 V, or U32's timer first (`timer`). Returns what happened from `from` to `to`
        struct H { en: bool, gnd: f64, joule: f64, f: F, c: Chip, s: Starter, q: Q1Probe, st: Starts, t: u32, v12: f64, wide: f64, gate: f64, ro: i32, up: u32, alive: u32, ran: bool, conv: u32, pulses: u32, over: bool, dead: bool, was: bool, lamp: u8, low48: u32, tries: u32, calm: Calm }
        impl H { fn new(f: F) -> Self { let mut h = H { en: true, gnd: 1e12, joule: 0.0, f, c: Chip::new(), s: Starter::new(), q: Q1Probe::new(), st: Starts::new(), t: 0, v12: 0.0, wide: 0.0, gate: 0.0, ro: 0, up: 0, alive: 0, ran: false, conv: 0, pulses: 0, over: false, dead: false, was: false, lamp: 0, low48: 48_000, tries: 0, calm: Calm::default() }; h.boot(true); h }
            fn boot(&mut self, lost: bool) { let m = if lost { [0; 2] } else { self.c.save() }; self.c = Chip::boot(m, lost); self.put(Note::None); self.c.ten_failed(Log::count(&self.f) >= STARTS); self.c.stored_q1(Log::q1(&self.f)); self.c.pause(pause_ms(Log::count(&self.f))); self.s = Starter::new(); self.q = Q1Probe::new(); self.st = Starts::new(); }
            fn put(&mut self, n: Note) { let ops = Log::ops(&self.f, n); for op in ops.iter().flatten() { match *op { Op::Erase(s) => self.f[s] = [BLANK; WORDS], Op::Write(s, i, w) => self.f[s][i] = w } } }
            /// en: CHUK_EN. gnd: ohm from VWIDE to ground. conv: Q44 fully on with the short there. pulses: closings while it is there
            fn ms(&mut self, v48: bool, pack: bool, short: bool, timer: bool, press: bool, conv_ok: bool) { self.t += 1; let v48 = v48 && self.en; self.low48 = self.low48.min(if v48 { 48_000 } else { 0 });
                let run = self.ran; let can = v48 && run && self.s.ready() && !self.c.held() && self.st.may(pack, Log::trying(&self.f)); if (!run || !v48 || self.c.held()) && self.q.at != Q1At::Shorted { self.q.due() }
                let close = self.q.ms(can, (self.v12 * 1000.0) as u32, if v48 { 48_000 } else { 0 }, (self.wide * 1000.0) as u32); if self.q.at == Q1At::NoRail { self.c.no_rail(pack) } let close = !sw_hold(&self.c, &self.q, close); if self.q.at == Q1At::Shorted && !self.c.q1() { self.c.stored_q1(true); self.put(Note::Short) }
                let on = close && v48 && self.en && self.ro >= 600 && !self.over && !self.dead; if !close { self.dead = false; if !v48 { self.over = false } } if on && !self.was && short { self.pulses += 1 } self.was = on;
                self.up = if on { self.up + 1 } else { 0 }; self.gate = if on { (self.gate + 1.5).min(60.0) } else { 0.0 }; self.wide = if on { self.wide.max(self.gate - 2.6).min(48.0) } else { self.wide * 0.9995 }; if self.gnd < 1e9 { let i = if on { (48.0 / self.gnd).min(2.5) } else { 0.0 }; self.wide = self.wide.min(f64::max(i * self.gnd, self.wide * (-0.001 / self.gnd / 16e-6).exp())); self.joule += self.wide * self.wide / self.gnd * 0.001 } let full = on && self.wide >= 46.7;
                if short && self.wide > self.v12 { let a = (self.wide * 14.0 + self.v12 * 200.0) / 214.0; self.v12 = if on && !timer { self.wide } else { a }; self.wide = self.v12 } else if full && conv_ok && !self.q.hold_wb() { self.v12 = (self.v12 + 3.0).min(12.3) } else { self.v12 *= (-0.001f64 / 0.3).exp() }
                if full && short { self.conv += 1 } if on && short && timer && self.up > 11 { self.dead = true } if self.v12 > 13.4 { self.over = true }
                let vsys = self.v12.max(if pack { 11.0 } else { 0.0 }); self.alive = if run && vsys > 7.0 { self.alive + 1 } else { 0 };
                let o = self.s.ms(run, true, false, self.q.busy()); self.ro = if o.wave { (self.ro + 10).min(1200) } else { (self.ro - 3).max(0) };
                if self.t % STEP == 0 { let calm = self.calm.step(self.low48, self.en); let i = In { v48, weak48: !calm, pack, vsys: vsys > 9.0, v12: self.v12 > 9.0, good: self.alive > 1_800, sdreq_n: true, over: self.v12 > 14.0, untested: !self.q.done(), press, ..In::default() }; let (r, _) = self.c.step(i); self.ran = r; self.lamp = self.c.lamp(&i, r);
                    let n = self.st.step(r, self.c.why, &i, self.low48, (self.v12 * 1000.0) as u32, Log::count(&self.f)); if n != Note::None { self.put(n); self.tries += (n == Note::Try) as u32; let k = Log::count(&self.f); self.c.pause(self.st.pause(k)); if k >= STARTS { self.c.ten_failed(true) } } self.low48 = 48_000 } } }
        let mut h = H::new(new()); for _ in 0..12_000 { h.ms(true, false, false, false, false, true) } let a = h.alive > 1_800; let mut p = H::new(new()); for t in 0..18_000u32 { p.ms(t > 5_000, true, false, false, false, true) } ok("Q1 good: starts on the neck, and takes 48 V over the pack", a && h.q.done() && p.v12 > 12.0 && p.q.done() && !Log::q1(&h.f) && !Log::q1(&p.f));
        for &pack in PACKS { for timer in [false, true] { let mut h = H::new(new()); for _ in 0..8_000 { h.ms(true, pack, true, timer, false, true) } let first = Log::q1(&h.f) && h.conv == 0 && h.pulses == 3 && !h.over; let runs = h.ran == pack && h.lamp == if pack { 0 } else { 4 };
            let n = h.pulses; for k in 0..6 { let v = k % 2 == 1; for _ in 0..15_000 { h.ms(v, pack, true, timer, false, true) } if k == 3 { h.boot(true) } if k == 4 { h.boot(false) } } let stays = h.pulses == n && h.conv == 0; for t in 0..5_000u32 { h.ms(true, true, true, timer, t == 999, true) } let btn = h.pulses == n && h.ran == PACK && h.c.held();
            ok(&format!("Q1 shorted, {}, {}: stored after three short closings of the first start, the converter never gets free; stays blocked without power, after a reset and after the button", if pack { "pack in" } else { "no pack" }, if timer { "U32's timer opens first" } else { "latch would set" }), first && runs && stays && btn);
            let mut bad = h.f; { let o = Log::service(&bad, 9); put(&mut bad, o) }; let no = Log::q1(&bad); let mut good = h.f; { let o = Log::service(&good, 40); put(&mut good, o) }; let mut g = H::new(good); for _ in 0..9_000 { g.ms(true, false, false, false, false, true) } for _ in 0..3_000 { g.ms(true, false, false, false, false, true) } let mut again = H::new(good); for _ in 0..12_000 { again.ms(true, false, true, timer, false, true) }
            ok("service without a pack: 9 kohm refused, 40 kohm clears it and a good head starts; Q1 still shorted: blocked again, converter never free", no && !Log::q1(&good) && g.alive > 1_800 && Log::q1(&again.f) && again.conv == 0) } }
        // shorts while running, at any moment
        { let mut bad = 0; let mut n = 0; for &pack in PACKS { for timer in [false, true] { for at in (3_000..9_000).step_by(457) { n += 1; let mut h = H::new(new()); for t in 0..60_000u32 { let away = t % 20_000 > 17_000; h.ms(!away, pack, t >= at, timer, false, true); if t == 30_000 { h.boot(!pack) } } if h.pulses > 6 || !(Log::q1(&h.f) || h.c.why == Why::Over || h.c.hold48()) { bad += 1 } } } } ok(&format!("Q1 shorts while the head runs, {n} cases: afterwards never more than short closings, always blocked"), bad == 0); }
        // CHUK_EN open at the start, closes at every ms afterwards, Q1 shorted (audit)
        { let (mut conv, mut most, mut left) = (0, 0, 0); let mut n = 0; for &pack in PACKS { for timer in [false, true] { for at in (1_300u32..6_500).step_by(7) { n += 1; let mut h = H::new(new()); h.en = false; for t in 0..9_000u32 { if t == at { h.en = true } h.ms(true, pack, true, timer, false, true) } for _ in 0..4_000 { h.ms(true, pack, true, timer, false, true) } conv += h.conv; most = most.max(h.pulses); left += !(Log::q1(&h.f) || h.c.held() || !h.ran) as u32 } } } ok(&format!("CHUK_EN closes late, at any ms, Q1 shorted, {n} cases: {most} short closings at most, never fully on"), conv == 0 && left == 0 && most <= 3);
          let mut worst = 0; let mut good = true; for at in (0u32..4_000).step_by(37) { let mut h = H::new(new()); h.en = false; for t in 0..13_000u32 { if t == at { h.en = true } h.ms(true, false, false, false, false, true) } good &= h.alive > 1_800; worst = worst.max(h.t) } ok("CHUK_EN up to 4 s late, good parts: starts", good); }
        // Q1 and Q2 both shorted: VWIDE to ground
        { let mut good = true; let mut j = 0.0f64; for &pack in PACKS { for r in [0.01, 5.0, 26.0, 100.0, 600.0] { let mut h = H::new(new()); h.gnd = r; for _ in 0..20_000 { h.ms(true, pack, false, false, false, false) } good &= h.conv == 0 && !Log::q1(&h.f) && h.ran == pack && (pack || Log::count(&h.f) == 1); j = j.max(h.joule) } } ok(&format!("Q1 and Q2 both shorted, 0.01 to 600 ohm: one failed start, {j:.2} J in the short"), good && j < 0.6);
          let mut h = H::new(new()); let mut on = 0; for _ in 0..20_000 { h.ms(true, false, false, false, false, false); if h.wide > 46.7 && h.was && h.q.done() { on += 1 } } ok(&format!("converter dead, 12 V never comes: after the steps Q44 is closed for {on} ms, not 4 s"), on <= 75 && Log::count(&h.f) == 1); }
        { let mut l = Lamp::default(); let mut c = Chip::new(); c.stored_q1(true); let i = In { v48: true, ..In::default() }; let (mut n, mut was, mut free, mut read) = (0, false, 0, true); for _ in 0..64 * 4 { let x = l.step(c.lamp(&i, false)); if x && !was { n += 1 } was = x; if l.quiet() { free = 0 } else { free += 1; read &= !x } } let _ = free; ok(&format!("D70: {n} flashes in 12.8 s, temperature only read while it's dark"), (14..=18).contains(&n) && read); }
        { let mut q = Q1Probe::new(); let mut on = 0; for _ in 0..5_000 { let w = if on > 0 { 90_000 } else { 0 }; if q.ms(true, 0, 48_000, w) { on += 1 } } ok(&format!("R1145 open, VWIDE reads full scale: no proof, own text, closed for {on} ms in all"), q.at == Q1At::NoRail && q.blind && on <= PULSE); }
        // loose contact, good parts
        { let mut bad = 0; let mut r = 1u32; for &pack in PACKS { for seed in 0..12u32 { r = seed * 7919 + 1; let mut h = H::new(new()); let mut left = 0u32; let mut v = true; for _ in 0..120_000u32 { if left == 0 { r = r.wrapping_mul(1_103_515_245).wrapping_add(12_345); v = !v; left = 1 + (r >> 16) % if v { 4_000 } else { 400 } } left -= 1; h.ms(v, pack, false, false, false, true) } if Log::q1(&h.f) { bad += 1 } } } ok("good Q1, contact open for 1 to 400 ms again and again, with and without a pack: never taken for a short", bad == 0); }
        { let mut h = H::new(new()); let (mut at, mut was, mut away) = (vec![], 0, 0u32); for t in 0..2_700_000u32 { if away > 0 { away -= 1; if away == 0 { h.boot(true) } } h.ms(away == 0, false, false, false, false, false); let k = Log::count(&h.f); if k != was { was = k; at.push(t / 1000); away = 15_000 } } println!("dead converter, cable pulled for 15 s after each failure, the fastest way to the limit: failed starts counted at {at:?} s, lamp {}", h.lamp); ok("the failed starts take their pauses, then the lamp shows two", at.len() == STARTS as usize && at[at.len() - 1] - at[0] >= (1..STARTS).map(pause_ms).sum::<u32>() / 1_000 && h.lamp == 2 && !Log::q1(&h.f));
          { let o = Log::service(&h.f, 50); put(&mut h.f, o) }; h.boot(true); for _ in 0..12_000 { h.ms(true, false, false, false, false, true) } ok("service ends the ten as well, without a pack", h.alive > 1_800);
          let mut c = Chip::new(); c.ten_failed(true); let mut d = Chip::boot(c.save(), false); let kept = d.held(); d.ten_failed(false); ok("service with the chip's memory kept: the flash decides (audit)", kept && !d.held()); }
        // a fault that hides behind a bad enable contact: not counted, but it takes the pauses
        { let mut h = H::new(new()); let mut n = 0; let mut was = 0; for _ in 0..3_600_000u32 { if h.q.at == Q1At::High { h.en = h.t % 97 != 0 } else { h.en = true } h.ms(true, false, false, false, false, false); let k = h.q.breaks; if k > was { n += 1 } was = k } println!("enable contact opens in every start, for an hour: {n} questions cut off, failed starts counted {}", Log::count(&h.f)); ok("not counted, ten in the first hour at most", Log::count(&h.f) < STARTS && (4..=10).contains(&n)); }
        // reset or power loss at any ms of a start onto a dead converter: counted all the same
        { let (mut most, mut miss) = (0, 0); for lost in [false, true] { for at in (1_000u32..6_500).step_by(13) { let mut h = H::new(new()); let mut n = 0; for _ in 0..40 { let mut hit = false; for t in 0..8_000u32 { if h.c.held() { break } h.ms(true, false, false, false, false, false); hit |= h.was; if t == at { h.boot(lost); break } } n += hit as u32; if h.c.held() { break } if !lost { h.c = Chip::new(); h.boot(true) } h.c.pause(0); } most = most.max(n); miss += (n > STARTS as u32) as u32 } } ok(&format!("chip reset at any ms of every start, memory lost or kept, pause skipped: {most} starts with Q44 closed at most"), miss == 0); }
        ok("pause: 5, 10, 20, 40, 80, 160, 320, 600, 600 s", (0..=10).map(|n| pause_ms(n) / 1000).collect::<Vec<_>>() == [0, 5, 10, 20, 40, 80, 160, 320, 600, 600, 600]);
        let mut c = Chip::new(); let g = In { v48: true, sdreq_n: true, ..In::default() }; c.pause(5_000); let n = (0..200).take_while(|_| !c.step(g).0).count(); let mut d = Chip::new(); d.pause(600_000); let w = !d.step(g).0 && d.lamp(&g, false) == 1; let q = d.step(In { pack: true, ..g }).0; ok("pause holds a start without a pack, not one with it", (99..=101).contains(&n) && w && q == PACK);
        // the block in flash: sector changes, power cuts, damaged words
        { let mut seed = 99u64; let mut rnd = move || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed }; let mut f = new(); let mut lost = 0; let mut free = 0; { let o = Log::ops(&f, Note::Short); put(&mut f, o) }; let mut set = true;
          for _ in 0..300_000u32 { let x = rnd() % 40; let ops = if x == 0 { Log::service(&f, 10 + (rnd() % 500) as u16) } else if x == 1 { Log::ops(&f, Note::Short) } else if x % 3 == 0 || Log::count(&f) >= STARTS { Log::ops(&f, Note::Clear) } else { Log::ops(&f, Note::Failed) }; let cut = if rnd() % 3 == 0 { rnd() % 3 } else { 9 };
            let mut whole = true; for (k, op) in ops.iter().enumerate() { let torn = cut == k as u64; match *op { None => {} Some(Op::Erase(s)) => for w in f[s].iter_mut() { *w = if torn { *w | rnd() } else { BLANK } }, Some(Op::Write(s, i, w)) => f[s][i] &= if torn { w | rnd() } else { w } } if torn { whole = false; break } }
            let now = Log::q1(&f); if set && !now && x != 0 { lost += 1 } if !set && now && x != 1 { free += 1 } if whole && x == 1 && !now { lost += 1 } if whole && x == 0 && now { free += 1 } set = now }
          ok("300,000 events with power cuts: the block is never lost and never comes by itself", lost == 0 && free == 0); let clean = new(); { let mut all = true; for bad in [[[BLANK; WORDS]; 2], [[0; WORDS]; 2], [[0x5555_AAAA_1234_0000; WORDS]; 2]] { let mut h = H::new(bad); h.boot(true); for _ in 0..20_000 { h.ms(true, false, false, false, false, true) } all &= Log::lost(&h.f) && h.pulses == 0 && h.conv == 0 && h.lamp == 2 && Log::service(&bad, 9) == [None; 3]; let mut g = bad; { let o = Log::service(&g, 40); put(&mut g, o) } let mut h = H::new(g); h.boot(true); for _ in 0..12_000 { h.ms(true, false, false, false, false, true) } all &= h.alive > 1_800 } ok("flash blank or damaged: locked, never a closing, only service ends it", all) } ok("service does nothing if nothing is blocked", Log::service(&clean, 100) == [None; 3]); }
    }

    println!("\n## Neck contact open for more than 10 s, again and again, pack in");
    { let g = In { v48: true, pack: true, vsys: true, good: true, sdreq_n: true, v12: true, ..In::default() };
        // away, on in steps; up: V12 stands this many steps after each closing. Most closings in any hour of three, and whether it says so at the end
        let hour = |away: u32, on: u32, up: u32| { let mut c = Chip::new(); for _ in 0..200 { c.step(g); } let mut at: Vec<u32> = vec![]; let (mut was, mut since, mut runs) = (true, 0u32, true);
            for k in 0..216_000u32 { let v = k % (on + away) >= away; let q = v && !c.hold48(); if q && !was { at.push(k); since = 0 } was = q; since += 1; runs &= c.step(In { v48: v, v12: q && since <= up, ..g }).0 }
            (at.iter().enumerate().map(|(i, &t)| at[i..].iter().take_while(|&&u| u - t < 72_000).count()).max().unwrap_or(0), c.held(), runs) };
        let mut worst = 0; let mut fine = true; for away in [201u32, 210, 300, 1200] { for on in [2u32, 10, 40, 100, 600] { for up in [0u32, 5, 40, 9_999] { let (n, h, r) = hour(away, on, up); worst = worst.max(n); fine &= r && (h || (away + on) * 10 > 60_000) } } }
        println!("at most {worst} closings in any hour"); ok("gaps over 10 s: ten closings an hour at most, then held off and said so, head runs on", worst <= 10 && fine);
        let mut c = Chip::new(); for _ in 0..200 { c.step(g); } let one = |c: &mut Chip, n: u32| for _ in 0..n { for _ in 0..220 { c.step(In { v48: false, v12: false, ..g }); } for _ in 0..100 { c.step(g); } };
        one(&mut c, 9); for _ in 0..220 { c.step(In { v48: false, v12: false, ..g }); } c.step(g); let nine = c.capped(); c.step(In { v48: false, v12: false, ..g }); ok("the tenth closing still counts as a person, the next gap ends it", !nine && c.capped());
        for _ in 0..80_000 { c.step(In { v48: false, v12: false, ..g }); } c.step(g); ok("an hour without 48 V doesn't end it", c.capped()); let d = Chip::boot(c.save(), true); ok("nor does a reset of the chip", d.capped() && d.hold48());
        let mut b = Chip::new(); for _ in 0..200 { b.step(g); } one(&mut b, 6); let mut b = Chip::boot(b.save(), false); ok("chip resets after six: head off as after any reset", !b.step(g).0);
        let mut n = 0; for _ in 0..12 { for _ in 0..220 { b.step(In { v48: false, v12: false, ..g }); } let mut on = false; for _ in 0..100 { b.step(g); on |= !b.hold48(); } if on { n += 1 } } ok("and the count goes on: four more, not ten", n == 4 && b.capped() && b.step(g).0);
        let d = Chip::boot([0, 0], true); ok("both supplies gone until the memory is lost: count starts again, the pack was off too", !d.capped());
        for _ in 0..30 { c.step(In { pack: false, ..g }); } c.step(g); let bare = c.capped(); c.step(In { press: true, ..g }); ok("the pack coming back doesn't, its button does", bare && !c.capped() && !c.hold48());
        let mut c = Chip::new(); for _ in 0..200 { c.step(g); } for _ in 0..12 { one(&mut c, 1); for _ in 0..7_600 { c.step(g); } } ok("nine swaps an hour for a while: never held off", !c.capped()); }
    // the same without a pack, by the rules of Chip alone. What stops it is the count in flash, see Starts. keep: how long the chip remembers without any supply, 13 s when hot, longer when cool. up: the rail stands this many steps after each closing, then fails
    for keep in [260u32, u32::MAX] { for up in [0u32, 4, 40, 200] { let mut worst = (0, 0, 0); for away in [201u32, 210, 230, 250, 261, 300] { for on in [2u32, 10, 20, 30, 40, 60, 100, 600] { let mut c = Chip::new(); let (mut n, mut was, mut since, mut gone) = (0, false, 0u32, 0u32);
            for k in 0..72_000u32 { let v = k % (on + away) >= away; if v && gone > keep { c = Chip::boot([0, 0], true) } gone = if v { 0 } else { gone + 1 }; let rail = was && v && since < up;
                let (r, _) = c.step(In { v48: v, sdreq_n: true, vsys: rail, v12: rail, good: rail && since > 34, sag: !v, ..In::default() }); let q = v && r && !c.hold48(); if q && !was { n += 1; since = 0 } else { since += 1 } was = q } if n > worst.0 { worst = (n, away * STEP, on * STEP) } } }
        println!("no pack, rail up for {} ms after each closing, memory {}: up to {} closings an hour ({} ms away, {} ms on)", up * STEP, if keep == 260 { "lost after 13 s" } else { "kept" }, worst.0, worst.1, worst.2); } }
    println!("\n## Q1 shorted with a pack in, U32's own timer opens Q44, U42's latch never sets");
    { let g = In { v48: true, pack: true, vsys: true, good: true, sdreq_n: true, v12: true, ..In::default() }; let gone = In { v48: false, v12: false, ..g };
        // running when it happens, 48 V steady, dropping with it, or in the band. Or already shorted at the start: V12 only shows for a few ms. Then 48 V goes and comes for an hour
        let mut most = 0; let (mut all, mut runs) = (true, true);
        for start in [false, true] { for sag in 0..4u32 { for away in [1u32, 4, 30, 201, 260, 1000] { let mut c = Chip::new(); if !start { for _ in 0..400 { c.step(g); } } else { for _ in 0..30 { c.step(gone); } }
            let (mut n, mut was, mut close) = (0u32, !start, false); for k in 0..72_000u32 { let away_now = k > 200 && k % (away + 200) < away; let low = k < sag;
                let (r, _) = c.step(In { v48: !away_now && !low, low48: low && sag == 2, sag: low, rose: close, v12: false, ..g }); runs &= r; let q = r && !away_now && !c.hold48(); close = q && !was; if close { n += 1 } was = q }
            all &= c.hold48() && c.by == Held::Rail && c.store48(); most = most.max(n) } } }
        println!("Q44 closes onto it {most} times at most in an hour of 48 V coming and going"); ok("noticed, held for good, head runs on from the pack", all && runs && most <= 3);
        let mut c = Chip::new(); for _ in 0..400 { c.step(g); } for _ in 0..100 { c.step(In { v12: false, ..g }); } let s = c.store48(); let mut d = Chip::boot(c.save(), false); let back = d.hold48() && d.store48(); for _ in 0..210 { d.step(gone); } d.step(In { v12: false, ..g }); c.stored48(true);
        ok("reset before the flash is written: still marked, and 10 s without 48 V don't end it (audit)", s && back && d.hold48() && !c.store48());
        let boot = || { let mut d = Chip::boot([0, 0], true); d.stored48(true); d };
        let mut d = boot(); let mut shut = true; for k in 0..4000u32 { let v = k % 400 > 250; let (r, _) = d.step(In { v48: v, pack: false, vsys: false, good: false, v12: false, ..g }); shut &= !(r && !d.hold48()) } ok("memory gone, no pack: the next start is blocked too", shut);
        let mut d = boot(); let mut shut = true; for _ in 0..400 { d.step(g); shut &= d.hold48() } ok("memory gone, pack there all along: still blocked, not erased", shut && !d.clear48());
        let mut d = boot(); for _ in 0..30 { d.step(In { pack: false, ..gone }); } for _ in 0..40 { d.step(gone); } let bare = d.hold48(); d.step(In { press: true, ..gone }); for _ in 0..40 { d.step(g); } let free = bare && !d.hold48(); let early = d.clear48(); for _ in 0..1300 { d.step(g); } ok("the pack's button gets past it; erased only after 60 s of good 12 V", free && !early && d.clear48());
        let mut d = boot(); for _ in 0..30 { d.step(In { pack: false, ..gone }); } for _ in 0..40 { d.step(gone); } d.step(In { press: true, ..gone }); for k in 0..200 { d.step(In { v12: false, rose: k == 0, ..g }); } ok("button pressed with Q1 still shorted: held again", d.hold48() && !d.clear48());
        let mut c = Chip::new(); for _ in 0..30 { c.step(gone); } for _ in 0..200 { c.step(In { v12: false, ..g }); } let h = c.hold48(); for _ in 0..210 { c.step(gone); } c.step(g); ok("CHUK_EN open from the start, 12 V never came: held, but free again after 10 s", h && !c.store48() && !c.hold48());
        let mut c = Chip::new(); for _ in 0..400 { c.step(g); } let mut held = false; for _ in 0..30 { for _ in 0..500 { c.step(gone); } for k in 0..8_000 { c.step(In { v12: k > 2, ..g }); held |= c.held() } } ok("healthy head, off and on the neck: never held", !held && !c.store48());
        // the short takes 48 V away with it, for longer than LONG each time (audit, c20.rs)
        let mut worst = 0; let mut all = true; for on in [4u32, 10, 40, 78, 82, 200] { for away in [10u32, 100, 199, 202, 400, 1200, 6000] { for rise in [true, false] { let mut c = Chip::new(); for _ in 0..400 { c.step(g); } let (mut n, mut was, mut close) = (0, true, false);
            for k in 0..72_000u32 { let there = k % (on + away) < on; let (r, _) = c.step(In { v48: there, drop48: !there, rose: close && rise, v12: false, ..g }); all &= r; let q = there && !c.hold48(); close = q && !was; if close { n += 1 } was = q } all &= c.store48(); worst = worst.max(n) } } }
        println!("short that also takes 48 V away: {worst} more closings at most"); ok("remembered in every pattern, also with V12 itself shorted, head stays on", all && worst <= 3);
        let mut c = Chip::new(); for _ in 0..400 { c.step(g); } let mut t = TripTest::new(); t.at = Trip::Back; for k in 0..1_100 { t.ms(true, if k < 5 { 11_000 } else { 0 }, true); } c.trip_fault(t.back); ok("shorts when Q44 closes again in the trip test: marked", t.at == Trip::Bad && t.back && c.store48());
        // one closing per press, with the pack on and with one too low for output. fail: V12 stands this many steps, then goes. port: 48 V goes with it for so many steps
        let mut most = 0; let mut held = true; for &pack in PACKS { for fail in [0u32, 1, 3, 10, 100, 1_100] { for port in [0u32, 1, 10, 30, 250] { for before in [true, false] { let mut d = Chip::boot([0, 0], true); d.stored48(true); let p = In { pack, vsys: pack, good: pack, v12: false, ..g };
            for _ in 0..200 { d.step(In { v48: before, ..p }); } let (mut n, mut was, mut since, mut out) = (0, false, 0u32, 0u32); d.step(In { v48: before, press: true, ..p });
            for _ in 0..40_000 { let v = out == 0; out = out.saturating_sub(1); let up = was && since <= fail; let (r, _) = d.step(In { v48: v, v12: up, rose: was && since == 0, vsys: pack || up, good: pack || (up && since > 34), sag: !v, ..p }); let q = r && v && !d.hold48(); if q && !was { n += 1; since = 0 } else { since += 1 } if q && since == fail + 1 { out = port } was = q }
            if n > 1 || !d.hold48() { println!("pack {pack}, 12 V for {fail} steps, 48 V away {port}, 48 V before {before}: {n} closings, held {}", d.hold48()) } most = most.max(n); held &= d.hold48() } } } } println!("after a press on a stored hold: {most} closings at most"); ok("one closing per press, then held again", most <= 1 && held);
        let mut d = Chip::boot([0, 0], true); d.stored48(true); let p = In { pack: false, ..g }; for _ in 0..200 { d.step(In { vsys: false, good: false, v12: false, ..p }); } let off = !d.step(In { vsys: false, good: false, v12: false, ..p }).0; d.step(In { press: true, vsys: false, good: false, v12: false, ..p }); let mut on = true; for k in 0..1_300 { on &= d.step(In { good: k > 40, ..p }).0 } ok("pack too low for output, Q1 good: one press starts the head on the neck, 60 s of 12 V clear the mark", off && on && d.clear48()); }
    println!("\n## The pack's button, by its message");
    { let m = |n, button, low| Some(Msg { n, button, low }); let run = |b: &mut Button, m: Option<Msg>, pack: bool, steps: u32| (0..steps).filter(|k| b.step(if k % 2 == 0 { m } else { None }, pack)).count();
        let mut b = Button::new(Some(7), false); let a = run(&mut b, m(7, true, false), true, 100); let c = run(&mut b, m(8, true, false), false, 50); let d = run(&mut b, m(8, true, false), true, 600); ok("healthy pack: counts once, only after its output is back", a == 0 && c == 0 && d == 1 && b.number() == Some(8));
        let mut b = Button::new(Some(7), false); run(&mut b, None, true, 9); let x = run(&mut b, m(7, false, false), false, 60) + run(&mut b, m(7, false, false), true, 600) + run(&mut b, m(9, false, false), false, 60) + run(&mut b, m(9, false, false), true, 600); ok("watchdog restart or woken by voltage: never", x == 0);
        let mut b = Button::new(Some(7), false); let x = run(&mut b, m(8, true, false), true, 600); ok("new number without the voltage going away: no", x == 0);
        let mut b = Button::new(Some(7), false); let a = run(&mut b, m(8, true, true), true, 100); let c = run(&mut b, m(8, true, true), false, 100); ok("too low for output: the message alone, once, only with no voltage at the contact", a == 0 && c == 1);
        let mut b = Button::new(None, true); let a = run(&mut b, m(8, true, false), true, 100); run(&mut b, None, false, 60); let c = run(&mut b, m(9, true, false), true, 100); ok("no number stored: the first is only noted, the next press counts", a == 0 && c == 1);
        let mut b = Button::new(Some(7), true); let a = run(&mut b, m(8, true, false), true, 100); let mut b = Button::new(Some(8), true); let c = run(&mut b, m(8, true, false), true, 100); ok("the press that wakes this chip counts, an old one doesn't", a == 1 && c == 0);
        let mut b = Button::new(Some(255), false); run(&mut b, None, false, 60); ok("255 to 0", run(&mut b, m(0, true, false), true, 100) == 1);
        let mut b = Button::new(Some(7), false); run(&mut b, None, false, 60); let mut n = 0; for k in 0..600u32 { n += b.step(m(k as u8, true, k % 3 == 0), true) as u32 } ok("single frames that never agree: no", n == 0);
        // audit's list. A frame every 100 ms, the button bit for 60 s after a press
        let mut b = Button::new(Some(7), false); run(&mut b, m(8, true, false), true, 100); b.waits(); let a = run(&mut b, m(8, true, false), true, 1_200) + run(&mut b, None, false, 90) + run(&mut b, m(8, false, false), true, 600); ok("hold set while the pack runs since a press: that press and a watchdog restart don't clear it", a == 0 && b.number() == Some(8));
        let mut c = Button::new(b.number(), false); let a = run(&mut c, m(8, true, false), true, 600); let mut c = Button::new(b.number(), true); let d = run(&mut c, m(8, true, false), true, 600); ok("nor after a reset of this chip, with or without its supply", a == 0 && d == 0);
        let mut c = Button::new(None, false); c.waits(); let a = run(&mut c, m(8, true, false), true, 600); ok("no frame before the hold: the first number is only the start", a == 0 && c.number() == Some(8));
        run(&mut c, None, false, 90); let a = run(&mut c, m(8, true, false), true, 600); run(&mut c, None, false, 90); let d = run(&mut c, m(3, true, false), true, 600); ok("another pack: with the same number one more press, with a smaller one it counts", a == 0 && d == 1);
        let mut c = Button::new(Some(7), false); run(&mut c, None, false, 90); let mut n = 0; for k in 0..40u32 { n += c.step(if k == 6 { m(200, true, true) } else { m(7, false, false) }, k > 20) as u32 } ok("one broken frame: nothing", n == 0);
        let mut c = Button::new(Some(7), false); let a = run(&mut c, None, false, 90) + run(&mut c, None, true, 600); ok("no frames: nothing, and it says so", a == 0 && c.silent());
        ok("pack voltage: 6 and 7 V, and with the charger on only with its message", !pack_there(false, 6_900, false, false) && pack_there(true, 6_100, false, false) && !pack_there(true, 5_900, false, true) && !pack_there(true, 10_650, true, false) && pack_there(true, 10_650, true, true)); }
    println!("\n## Q1 shorted, U32's own timer opens Q44 before U42 sets the latch (multisim, audit), no pack");
    { let g = In { v48: true, vsys: true, good: true, sdreq_n: true, v12: true, ..In::default() }; let dead = In { vsys: false, good: false, v12: false, ..g };
        // 48 V drops with the short, then stands again. again: what each new closing does: 0 = timer again, 1 = V12 creeps up and the latch sets, 2 = 48 V drops every time
        let run = |again: u32, low: bool| { let mut c = Chip::new(); for _ in 0..400 { c.step(g); } let (mut was, mut n, mut since) = (true, 0, 0u32);
            for k in 0..72_000u32 { let first = k < 2; let sag = first || (again == 2 && since < 4); let (r, _) = c.step(In { sag, v48: !(low && sag), low48: low && sag, over: again == 1 && was && !first && n > 0, ..dead }); if r && !was { n += 1; since = 0 } was = r; since += 1 } (n, was, c.why) };
        for (a, t) in [(0, "timer every time"), (1, "latch on the next closing"), (2, "48 V drops every time")] { for low in [false, true] { let (n, on, why) = run(a, low); println!("{t}, 48 V {}: {n} more closings, {:?}", if low { "in the band" } else { "over 37 V" }, why); ok(&format!("{t}: three more at most, ends in off"), n <= 3 && !on) } } }
    if !PACK {
        println!("\n## No battery part on the board");
        // the same random inputs, once with a pack, a low pack and a button that come and go, once without: every answer has to be the same
        let mut r = 7u32; let mut rnd = |n: u32| { r = r.wrapping_mul(1_103_515_245).wrapping_add(12_345); (r >> 16) % n };
        let mut same = true; let mut runs = 0u32; for _ in 0..400 { let (mut a, mut b) = (Chip::new(), Chip::new()); let (mut s, mut t) = (Starts::new(), Starts::new()); let mut i = In { v48: true, vsys: true, v12: true, sdreq_n: true, ..In::default() };
            for k in 0..3_000u32 { if rnd(20) == 0 { i = In { v48: rnd(8) > 0, vsys: rnd(6) > 0, v12: rnd(6) > 0, hot: rnd(30) == 0, sdreq_n: rnd(40) > 0, good: rnd(5) > 0, fan_dead: rnd(60) == 0, sensor: rnd(60) == 0, over: rnd(400) == 0, sag: rnd(6) == 0, testing: rnd(20) == 0, diode: rnd(80) == 0, untested: rnd(10) == 0, weak48: rnd(10) == 0, ..In::default() } }
                let p = In { pack: rnd(3) > 0, press: rnd(50) == 0, low: rnd(9) == 0, ..i }; let (x, y) = (a.step(i), b.step(p)); runs += x.0 as u32; let mv = if i.v48 { 48_000 } else { 0 };
                same &= x == y && a.save() == b.save() && a.hold48() == b.hold48() && a.why == b.why && s.step(x.0, a.why, &i, mv, 12_300, 0) == t.step(y.0, b.why, &p, mv, 12_300, 0);
                if k % 700 == 699 { a.no_rail(false); b.no_rail(true); } } }
        ok("a stray pack, low pack or button signal changes nothing, 1.2 million steps", same && runs > 10_000);
        ok("nor for the other rules: no pack is ever there, low, or asks for a test of its switch", (0..64u32).all(|n| { let b = |k: u32| n >> k & 1 == 1; let mv = n * 250; !pack_there(b(0), mv, b(1), b(2)) && !is_low(mv, b(0), true, b(1)) && !q15_need(true, b(0), b(1)) }) && !Starts::new().may(true, false) && Starts::new().may(false, true));
        let mut d = Diode::new(); ok("a voltage at the pack's old input isn't taken for a hot diode", (0..4_000).all(|_| d.step(0, 11_000, 10_300) == (false, false)));
        let mut d = Diode::new(); ok("Q3 on its diode, three bad readings of four: found", (0..200).fold(false, |w, k| w | d.step(12_300, 0, if k % 4 == 0 { 12_250 } else { 11_550 }).0));
        let mut s = Starter::new(); let mut first = true; for _ in 0..1_299 { let o = s.ms(true, true, false, false); first &= o == OFF } ok("start: 48 V off and nothing driven for 1.3 s, U15's switch-off is gone", first);
        let g = In { v48: true, vsys: true, v12: true, good: true, sdreq_n: true, ..In::default() };
        let mut c = Chip::new(); for _ in 0..100 { c.step(g); } c.step(In { over: true, ..g }); let kept = c.store(); let mut c = Chip::boot([0; 2], true); c.stored(true); let stays = (0..2_000u32).all(|k| !c.step(In { v48: k % 400 > 250, press: k % 97 == 0, pack: k % 5 == 0, ..g }).0);
        ok("over-voltage in flash: only service ends it, no plug and no button", kept && stays);
        println!("\n{ran} tests ran. Taken out, they need a pack: {}", out.len()); for n in NEEDS_PACK { if !out.contains(n) { println!("FAIL listed but never met: {n}"); fails += 1 } }
    }
    println!("\n{} failed", fails); if fails > 0 { std::process::exit(1) }
}
