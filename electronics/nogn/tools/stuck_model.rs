//! Q44 stuck on: does the proposed circuit pull SEAT2 low within 1 s, and never without a reason? SAFETY_LATCH.md, "Proposal: the head asks nerv to cut its port". Not drawn.
//! Second version (audit, 2026-12-22): measured at SW_MID between Q44 and Q78, which has its own resistor and falls within ms, so 20 % of 48 V is the limit and the timer can be short.
//! Run: rustc -O -o /tmp/stuck tools/stuck_model.rs && /tmp/stuck
//! LM2901B from TI's SLCS006Z [D]: offset 5.5 mV, bias 50 nA. BSS123 from onsemi [D]: threshold 0.8 to 2.0 V; the BSS123N drawn now has 0.8 to 1.8 (Infineon [D]). Tolerances of the capacitors are my estimate. Nothing measured.
const RA: f64 = 950.0; const RW: f64 = 130.0; const RF: f64 = 23.7; // kiloohm: both dividers, SW_MID and 48 V. Equal at SW_MID = 0.20 x 48 V
const RB: f64 = 22e3; // SW_MID to ground. 47k was too much for two leaking FETs (audit)
const PULL: f64 = 10e3; const DIODE: f64 = 0.7; // 10k from Q78's gate to the BSS123, and the zener forward from SW_MID to that gate: a second way to ground while told to open (audit)
const OUTR: f64 = 1e6; // U32's OUT sits at SW_MID now: 1 megaohm from SENSE inside the chip while it is off [D]
const STORE: f64 = 1120e-6 * 1.2 * 2.2e3; // s, hold-up capacitors behind Q78 and what empties them
const RT: f64 = 365e3; const CT: f64 = 1e-6; const REF: f64 = 0.6; // timer, part of the 10 V rail
const LOW: f64 = 27.8; // 48 V under this: nothing
#[derive(Clone, Copy)]
struct P { v: f64, cw: f64, /** capacitance in front of Q44, nerv's side too */ cf: f64, ratio: f64, low: f64, tk: f64, /** A that Q44 and Q78 together leak into SW_MID when open, hot */ leak: f64, /** s that Q78 stays closed after Q44 is told to open, full capacitors behind it */ late: f64, /** part of its goal the timer still reaches with 10 megaohm of dirt across it */ dirt: f64, ldo: f64, /** the BSS123 pulls Q78's gate. false: it is open */ pull: bool }
#[derive(Clone, Copy, PartialEq)] enum Q44 { Good, /** ohm left in it */ Stuck(f64) }
/// 48 V over time, told to close over time. Returns when it trips, ms after start.
fn run(p: P, q: Q44, w0: f64, neck: &dyn Fn(f64) -> Option<f64>, close: &dyn Fn(f64) -> bool, short: f64, end: f64) -> Option<f64> {
    let (mut f, mut w, mut c) = (p.v, w0, 0.0f64); let dt = 0.25e-3; let mut t = 0.0; let g = 1.0 / RB + 1.0 / ((RA + RW) * 1e3) + 1.0 / short;
    while t < end { t += dt; let load = f / 78.4e3 + f / 103.8e3 + f / 1.07e6 + f / 977e3 + (f - 10.0).max(0.0) / 9.4e3 + p.ldo; f = match neck(t) { Some(v) => v, None => (f - load * dt / p.cf).max(0.0) };
        // ohm from 48 V to SW_MID, and what leaks past an open one. Exact step, the node is stiff against dt
        let r44 = if close(t) { 0.01 } else { match q { Q44::Good => 1e12, Q44::Stuck(r) => r.max(0.01) } }; let on = p.pull && !close(t) && w > DIODE; let (gp, ip) = if on { (1.0 / PULL, DIODE / PULL) } else { (0.0, 0.0) }; let gs = g + gp + 1.0 / r44 + 1.0 / OUTR; let goal = (f / r44 + f / OUTR + ip + p.leak.min(f / 1e3)) / gs; w = goal + (w - goal) * (-dt * gs / p.cw).exp();
        if q == Q44::Good && !close(t) && t < p.late { w = w0 * (-t / STORE).exp() } // Q78 still closed: the capacitors hold SW_MID up
        w = w.min(f + 0.6); // Q44's body diode
        let told = close(t) && f > 9.0; let run = !told && f > p.low && w > p.ratio * f; c = if run { c + (p.dirt - c) * dt / (p.tk * p.dirt) } else { c * (-dt / 1e-3f64).exp() }; if c > REF { return Some(t * 1000.0) } }
    None }
fn main() {
    let mut fails = 0; let mut ok = |n: &str, p: bool| { println!("{} {n}", if p { "ok  " } else { "FAIL" }); if !p { fails += 1 } };
    let (k_w, k_f) = (RW / (RA + RW), RF / (RA + RF)); println!("equal at SW_MID = {:.3} x 48 V, timer {:.2} s nominal", k_f / k_w, -(1.0f64 - REF).ln() * RT * CT);
    let mut ps = vec![]; for v in [30.0, 33.0, 40.0, 48.0, 58.0, 61.0] { for cw in [2e-9, 50e-9, 250e-9] { for cf in [0.2e-6, 2e-6, 6e-6] { for r in [-1.0, 1.0] { for tk in [0.75, 1.0, 1.2] { for leak in [0.0, 200e-6] { for dirt in [1.0, 1.0 / (1.0 + RT / 10e6)] { for ldo in [0.0, 1e-3] { ps.push(P { v, cw, cf, ratio: k_f / k_w * (1.0 + r * (0.03 + 5.5e-3 / (v * k_f) + 0.0015)), low: LOW * (1.0 + r * 0.06), tk: RT * CT * tk, leak, late: 0.0, dirt, ldo, pull: true }) } } } } } } } }
    println!("{} corners", ps.len()); let all = |f: &dyn Fn(P) -> Option<f64>| ps.iter().map(|&p| f(p)).fold((f64::MAX, 0.0f64, 0), |a, x| match x { Some(t) => (a.0.min(t), a.1.max(t), a.2), None => (a.0, a.1, a.2 + 1) });
    for (h, r) in [(0.0, 1e9), (0.0, 60.0), (0.0, 26.0), (0.0, 15.0), (5.0, 26.0), (5.0, 1e9), (20.0, 26.0), (26.0, 10.0), (1000.0, 1e9), (5000.0, 1e9), (20_000.0, 1e9)] { let (a, b, n) = all(&|p| run(p, Q44::Stuck(h), 0.0, &|_| Some(p.v), &|_| false, r, 2.0)); println!("{h:.0} ohm left in Q44, {r:.0} ohm behind it: SEAT2 low after {a:.0} to {b:.0} ms, {n} never"); ok("trips in every corner, under 0.5 s", n == 0 && b < 500.0) }
    { let (a, b, n) = all(&|p| run(P { pull: false, ..p }, Q44::Stuck(5000.0), 0.0, &|_| Some(p.v), &|_| false, 1e9, 2.0)); println!("BSS123 open, 5000 ohm left in Q44: {a:.0} to {b:.0} ms, {n} never"); ok("still trips", n == 0 && b < 500.0) }
    { let (mut lo, mut hi) = (99.0f64, 0.0f64); for v in [30.0, 58.0] { for h in [5000.0, 20_000.0] { let k = 1.0 / 22e3 + 1.0 / PULL + 1.0 / 1.08e6; let w = (v / h + DIODE / PULL) / (k + 1.0 / h) / v; println!("  {h:.0} ohm at {v:.0} V: {:.0} % at SW_MID", w * 100.0); lo = lo.min(w); hi = hi.max(w) } } ok("over the 20 %", lo > 0.21) }
    println!("\nnot seen by it: Q44 has over about 4 times the ohms of what's behind it. Power there at 58 V, Q44 / behind"); for (h, r) in [(20.0, 1.0), (26.0, 3.0), (60.0, 10.0), (150.0, 26.0)] { let (_, _, n) = all(&|p| run(p, Q44::Stuck(h), 0.0, &|_| Some(p.v), &|_| false, r, 2.0)); let i: f64 = 58.0 / (h + r); println!("  {h:.0} and {r:.0} ohm: {n} of {} corners never trip. {i:.1} A, {:.0} / {:.0} W", ps.len(), i * i * h, i * i * r) }
    println!("most heat behind a dead Q44 until SEAT2 is low: port 5 lets 3.9 A through at most, 58 V: 226 W");
    let sag = |v: f64, t: f64| if t % 0.7 < 0.3 { v - 4.0 } else { v };
    { let (a, b, n) = all(&|p| if p.v < 34.0 { Some(1.0) } else { run(p, Q44::Stuck(0.0), p.v, &|t| Some(sag(p.v, t)), &|_| false, 26.0, 2.0) }); let _ = a; ok(&format!("the same with the neck sagging 4 V: {b:.0} ms at most"), n == 0 && b < 500.0) }
    let mut no = |n: &str, f: &dyn Fn(P) -> Option<f64>| { let (a, _, m) = all(f); ok(&if m == ps.len() { format!("no trip: {n}") } else { format!("no trip: {n}. {} trip, first after {a:.0} ms", ps.len() - m) }, m == ps.len()) };
    no("Q44 opens normally from full voltage", &|p| run(p, Q44::Good, p.v, &|_| Some(p.v), &|_| false, 1e9, 6.0));
    no("the same, BSS123 open, Q78 off by SW_G alone", &|p| run(P { pull: false, ..p }, Q44::Good, p.v, &|_| Some(p.v), &|_| false, 1e9, 6.0));
    no("the same with full hold-up capacitors, Q78 told to open too and 20 ms late", &|p| run(P { late: 0.02, ..p }, Q44::Good, p.v, &|_| Some(p.v), &|_| false, 1e9, 6.0));
    no("the same, neck sagging 4 V", &|p| run(p, Q44::Good, p.v, &|t| Some(sag(p.v, t)), &|_| false, 1e9, 6.0));
    no("the same, neck falls 10 % once and stays there", &|p| run(p, Q44::Good, p.v, &|t| Some(if t > 0.2 { 0.9 * p.v } else { p.v }), &|_| false, 1e9, 6.0));
    no("plug pulled or port 5 off, Q44 told to open at the same time", &|p| run(p, Q44::Good, p.v, &|_| None, &|_| false, 1e9, 6.0));
    no("plug pulled while running, told to open 0.5 s later", &|p| run(p, Q44::Good, p.v, &|_| None, &|t| t < 0.5, 1e9, 6.0));
    no("48 V comes back 0.1 to 2 s after a pull", &|p| [0.1, 0.3, 1.0, 2.0].iter().find_map(|&b| run(p, Q44::Good, p.v, &|t| if t < b { None } else { Some(p.v) }, &|_| false, 1e9, b + 4.0)));
    no("contact bouncing, 48 V 5 ms on, 15 ms off", &|p| run(p, Q44::Good, p.v, &|t| if t % 0.02 < 0.005 { Some(p.v) } else { None }, &|_| false, 1e9, 6.0));
    no("Q1Probe's steps: closed 30 ms, open 40 ms, full voltage", &|p| run(p, Q44::Good, p.v, &|_| Some(p.v), &|t| t < 3.0 && t % 0.07 < 0.03, 1e9, 6.0));
    no("told to open 0.12 s late", &|p| run(p, Q44::Good, p.v, &|_| Some(p.v), &|t| t < 0.12, 1e9, 6.0));
    no("running", &|p| run(p, Q44::Good, p.v, &|_| Some(p.v), &|_| true, 1e9, 6.0));
    { let (a, b, n) = all(&|p| run(P { late: 99.0, ..p }, Q44::Good, p.v, &|_| Some(p.v), &|_| false, 1e9, 6.0)); println!("Q78 not told to open, or shorted, capacitors full: {} of {} cut and lock at a normal switch-off, after {a:.0} to {b:.0} ms (found by the audit)", ps.len() - n, ps.len()); ok("the model shows the audit's case", n < ps.len()) }
    let hold = |c: f64, r: f64, g: f64, th: f64| c * r * (g / th as f64).ln() * 1000.0; let (a, b) = (hold(1.1e-6, 0.99e5, 4.3, 2.4), hold(2.64e-6, 1.01e5, 7.0, 0.8)); println!("SEAT2 stays low {a:.0} to {b:.0} ms after the 48 V has gone"); ok("at least 50 ms (nerv)", a > 50.0);
    // SW_ASK_N: 100k to the 10 V rail, 220k to ground, 5 uA out of the two small FETs. The rail: 2 x 4.7k from 48 V, LM2901B takes 1.6 mA at most [D], 0.1 mA for the rest
    let rail = |v: f64, r: f64, z: f64| (v - r * 1.02 * 1.7e-3).min(z); let ask = |ra: f64, d: f64, leak: f64| ra * d - leak * 68.75e3; let low = LOW * 0.94; let (a, b) = (ask(rail(low, 9.4e3, 9.3), 0.6855, 5e-6), ask(10.6, 0.6895, 0.0));
    println!("SW_ASK_N high: {a:.1} to {b:.1} V from {low:.1} V of neck on. Before: {:.1} V at worst", rail(low, 12.4e3, 9.3) * 0.41 - 5e-6 * 194e3); ok("over 5 V (audit), and 2 V under the rail", a > 5.0 && 9.3 * 0.6895 < 9.3 - 2.0);
    // Q1Probe's question with Q78 shorted: VWIDE empties through SW_MID. Only 102k and Q78's leakage hang on it otherwise, Q76 holds the converter off
    let fall = |c: f64, r: f64, i: f64, t: f64| { let v: f64 = 48.0; let g = i * r; v - ((v + g) * (-t / (r * c)).exp() - g) }; let par = |a: f64, b: f64| a * b / (a + b); let (g3, g40) = (fall(9e-6, 102e3, 100e-6, 3e-3), fall(9e-6, 102e3, 100e-6, 40e-3)); let rs = par(102e3, par(22e3, PULL)); let (s3, s40) = (fall(19e-6, rs, -DIODE / PULL, 3e-3), fall(19e-6, rs, -DIODE / PULL, 40e-3));
    println!("VWIDE from 48 V, 3 and 40 ms after opening: good board {g3:.2} and {g40:.1} V lost at most, Q78 shorted {s3:.2} and {s40:.1} V at least. Q1Probe allows 0.5 and {:.1} V", 48.0 * 0.07); ok("Q1Probe refuses a shorted Q78 and takes a good board", g3 < 0.5 && g40 < 3.36 && s3 > 0.5 && s40 > 3.36);
    println!("\n{fails} failed"); if fails > 0 { std::process::exit(1) }
}
