//! nogn: Q44 stuck on, the head pulls SEAT2 to ground. Built from the part table in SAFETY_LATCH.md and PEDESTAL.md at 304e4c8e (fourth version), NOT from a netlist: it isn't drawn. Predicted, nothing measured.
//! Real circuit: both dividers, SW_MID, Q78 with its gate network, the 10 V zener supply, timer, the two FETs at SW_ASK_N, output stage and SEAT2. By rule: comparators (open collectors), Q44, U32's gate drive.
//! ASSUMED, because the table doesn't say: comparators empty the timer through rd= 1k; the timer's output has a pull-up of rp= 22k; 100 nF on the 10 V; comparator 4 at 2 V; comparator 2 at 27.8 V; zl= 48 makes the 3.3 V zener leak 5 uA at 1 V (Vishay, maximum), 28 about 0.05 uA; RUN_OK falls with 0.11 s from 1.8 V.
//! rg= kohm and cg= nF at Q77's gate: 1M and 220 nF (176 left) in 304e4c8e, 100k and 2.2 uF from a1ec3000 on.
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::board::{Board, BoardBuilder};
use vcad_ecad_sim::circuit::power::{ClampModel, PowerDevice, SwitchModel};
use vcad_ecad_sim::circuit::{Device, MosfetModel, Polarity};

fn put(b: &mut Board, id: usize, x: f64) { if b.env().value(id) != Some(x) { b.env().set_value(id, x); b.env().mark_discontinuity(); } }
fn walk(b: &mut Board, h: f64) -> Result<(), String> { if let Err(e) = b.step(h) { if h < 1e-10 { return Err(e.to_string()) } for _ in 0..5 { walk(b, h / 5.0)?; } } Ok(()) }

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|x| { let (k, v) = x.split_once('=').expect("name=value"); (k.into(), v.into()) }).collect();
    let known = ["run", "v", "rq", "rl", "cw", "cf", "cm", "tj", "tol", "leak", "dirt", "rmid", "bss", "swg", "end", "h", "trace", "rd", "rp", "icc", "slow", "sag", "c10", "vth", "late", "back", "zl", "vt77", "vt78", "rg", "cg"];
    for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let n = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap()); let run = a.get("run").map_or("stuck", |s| s.as_str());
    // stuck: Q44 has rq= ohm left, rl= ohm behind Q78, told to open from the start. open: a good Q44 opens. pull: 48 V goes. back: 48 V away for back= s. bounce: 5 ms on, 15 off. steps: Q1Probe. sag. run: closed all the time. runok: RUN_OK goes, SW_UV stays. rise: 48 V comes up in slow= s. hold: tripped, then 48 V goes.
    assert!(["stuck", "open", "pull", "back", "bounce", "steps", "sag", "run", "runok", "rise", "hold"].contains(&run), "unknown run");
    let (v0, tj, tol, h) = (n("v", 48.0), n("tj", 25.0), n("tol", 0.0), n("h", 50.0) * 1e-6);
    let (bad, rq) = (["stuck", "runok", "hold"].contains(&run), n("rq", 0.0).max(0.01));
    let mut b = BoardBuilder::new(&[], vec![], "GND").unwrap();
    macro_rules! r { ($a:expr, $c:expr, $v:expr) => {{ let (x, y) = (b.net($a), b.net($c)); b.add(Device::Resistor { p: x, n: y, r: $v }) }}; }
    macro_rules! c { ($a:expr, $c:expr, $v:expr) => {{ let (x, y) = (b.net($a), b.net($c)); b.add(Device::Capacitor { p: x, n: y, c: $v }) }}; }
    macro_rules! d { ($a:expr, $k:expr, $m:expr) => {{ let (x, y) = (b.net($a), b.net($k)); b.add(Device::Power(PowerDevice::Clamp { a: x, k: y, model: $m })) }}; }
    macro_rules! m { ($d:expr, $g:expr, $s:expr, $kp:expr, $vt:expr) => {{ let (x, y, z) = (b.net($d), b.net($g), b.net($s)); b.add(Device::Mosfet { d: x, g: y, s: z, model: MosfetModel { kp: $kp, vt0: $vt - 2.5e-3 * (tj - 25.0), lambda: 0.0, polarity: Polarity::N } }) }}; }
    let zener = |v: f64, i: f64, r: f64| ClampModel { v_br: v, i_test: i, r_br: r, v_f0: 0.65 - 2e-3 * (tj - 25.0), r_f: 2.0 };
    let small = ClampModel::rectifier(0.55 - 2e-3 * (tj - 25.0), 5.0); let leak = n("leak", 100.0) * 1e-6;
    // The neck: at most 3.9 A (nerv's own limit), plug as a resistor that opens.
    let src = { let k = b.net("#neck"); b.add(Device::VSource { p: k, n: 0, v: v0 }) }; let plug = r!("#neck", "V48F", 0.05); c!("V48F", "GND", n("cf", 2.0) * 1e-6);
    // What else hangs on V48F: UVLO divider, D70's supply and the rest, from nogn's own model.
    r!("V48F", "SW_UV", 71.4e3); r!("SW_UV", "GND", 6.98e3); c!("SW_UV", "GND", 15e-9); r!("V48F", "GND", 34.0e3);
    // Q44 by rule, its body diode, hot leakage as a resistor that lets leak= uA through at full voltage. Q78 for real, CSD19532Q5B.
    let q44 = r!("V48F", "SW_MID", 1e9); let pin = r!("V48F", "SW_MID", 1e9); // U32's OUT pin adds up to 60 uA through 1 M while it is off
     d!("SW_MID", "V48F", ClampModel::rectifier(0.6, 0.01)); if leak > 0.0 { r!("V48F", "SW_MID", v0 / leak); r!("VWIDE", "SW_MID", v0 / leak); }
    m!("VWIDE", "Q78_G", "SW_MID", 200.0, n("vth", 2.6)); d!("SW_MID", "VWIDE", ClampModel::rectifier(0.6, 0.01)); c!("Q78_G", "SW_MID", 4.8e-9);
    c!("SW_MID", "GND", n("cm", 1.0) * 1e-9); r!("SW_MID", "GND", n("rmid", 22.0) * 1e3 * (1.0 + 0.01 * tol)); r!("SW_G", "Q78_G", 100e3); d!("SW_MID", "Q78_G", zener(12.0, 5e-3, 25.0)); r!("Q78_G", "SW_MID", 4.7e6);
    let swg = { let (x, y) = (b.net("#swg"), b.net("SW_G")); b.add(Device::Resistor { p: x, n: y, r: 10e3 }); b.add(Device::VSource { p: x, n: 0, v: 0.0 }) };
    if n("bss", 1.0) > 0.0 { r!("SW_ASK_N", "#g78", 1e6); c!("#g78", "GND", 25e-12); m!("#q78p", "#g78", "GND", 0.17, n("vt78", 2.0)); r!("#q78p", "Q78_G", 10e3); }
    c!("VWIDE", "GND", n("cw", 14.0) * 1e-6); if n("rl", 0.0) > 0.0 { r!("VWIDE", "GND", n("rl", 26.0)); }
    // Its own supply: 2 x 6.2k, 10 V zener, LM2901B.
    r!("V48F", "V10", 9.4e3); d!("GND", "V10", zener(10.0, 1e-3, 30.0)); c!("V10", "GND", n("c10", 100.0) * 1e-9); let icc = r!("V10", "GND", 1e7);
    // Dividers: 1 % each, against each other in the direction of tol.
    r!("SW_MID", "A1", 950e3 * (1.0 + 0.01 * tol)); r!("A1", "GND", 130e3 * (1.0 - 0.01 * tol)); r!("V48F", "A2", 950e3 * (1.0 - 0.01 * tol)); r!("A2", "GND", 23.7e3 * (1.0 + 0.01 * tol));
    // Timer. tol = 1: late (also with dirt= Mohm across it).
    r!("V10", "TIM", 365e3 * (1.0 + 0.01 * tol)); c!("TIM", "GND", 1e-6 * (1.0 + if tol < 0.0 { 0.24 } else { 0.18 } * tol)); r!("TIM", "GND", n("dirt", 10.0) * 1e6); let empty = r!("TIM", "GND", 1e9);
    // SW_ASK_N: low only while both say closed. FDV301N.
    r!("V10", "SW_ASK_N", 100e3); r!("SW_ASK_N", "GND", 220e3); m!("SW_ASK_N", "SW_UV", "#ss", 0.4, 0.85); m!("#ss", "#rok", "GND", 0.4, 0.85); r!("RUN_OK", "#rok", 1e6); c!("#rok", "GND", 10e-12); c!("SW_ASK_N", "GND", 50e-12);
    let rok = { let k = b.net("#ro"); let y = b.net("RUN_OK"); b.add(Device::Resistor { p: k, n: y, r: 100.0 }); b.add(Device::VSource { p: k, n: 0, v: 1.8 }) };
    // U32's or Q46's hold on SW_UV when the head itself wants it open.
    let q46 = r!("SW_UV", "GND", 1e9);
    // Output: pull-up, comparator 3, diode, 3.3 V zener, 220 nF and 1M, Q77 (BSS123), SEAT2 as nerv shows it: 1.7 V behind 5k.
    r!("V10", "OUT", n("rp", 22.0) * 1e3); let o3 = r!("OUT", "GND", 200.0); d!("OUT", "#z", small); d!("G77", "#z", zener(3.3, 5e-3, n("zl", 48.0))); c!("G77", "GND", n("cg", 176.0) * 1e-9); r!("G77", "GND", n("rg", 1000.0) * 1e3); r!("G77", "#g77", 10e3); c!("#g77", "GND", 30e-12);
    m!("#s2", "#g77", "GND", 0.17, n("vt77", 2.0)); r!("#s2", "SEAT2", 1e3); { let k = b.net("#s2v"); b.add(Device::VSource { p: k, n: 0, v: 1.7 }); let y = b.net("SEAT2"); b.add(Device::Resistor { p: k, n: y, r: 5e3 }); } c!("SEAT2", "GND", 10e-9);
    let _ = SwitchModel { r_on_25: 1.0, alpha: 0.0, t_j: 25.0, r_off: 1e9, diode: ClampModel::rectifier(1.0, 1.0), on: false };
    let mut b = b.build(1e-6); let cold = ["rise", "back", "bounce"].contains(&run); let told0 = !bad && run != "open" && run != "sag"; // told to close at the start
    let up = if cold { 0.0 } else { v0 }; b.precharge(&[("#neck", v0), ("V48F", up), ("SW_MID", up), ("VWIDE", up), ("V10", if cold { 0.0 } else { 10.0 }), ("#s2v", 1.7), ("SEAT2", 1.7), ("RUN_OK", 1.8), ("#ro", 1.8), ("#rok", 1.8), ("SW_UV", up * 6.98 / 78.38), ("SW_G", if cold { 0.0 } else { up + 10.0 }), ("Q78_G", if cold { 0.0 } else { up + 10.0 })]);
    let (mut t, mut trip, mut first, mut lowest, mut e, mut dead, mut let_go, mut gmax, mut gmin, mut nx) = (0.0f64, None::<f64>, 0.0f64, 9.0f64, 0.0f64, None::<f64>, None::<f64>, -99.0f64, 99.0f64, 0.0f64); let mut ran = 0.0f64; let mut glow = 0.0f64; let mut c1 = false; let mut live = false; let mut out = false; let mut pk = 0.0f64; let mut q78off = None::<f64>;
    let end = n("end", if run == "steps" { 3.0 } else { 2.0 }); let late = n("late", 0.0) * 1e-3; let every = n("trace", 0.0) * 1e-3; let _ = &mut pk;
    while t < end {
        // What the head and the neck do.
        let on = match run { "pull" => t < 0.1, "back" => t >= n("back", 0.3), "bounce" => t % 0.02 < 0.005, "hold" => dead.is_none_or(|x| t < x), "rise" | _ => true };
        let want = match run { "steps" => t % 0.07 < 0.03, "run" | "rise" | "pull" | "back" | "bounce" => t < end * 0.6 || run != "pull", _ => t < late };
        let vs = match run { "sag" => if t % 0.7 < 0.3 { v0 - 4.0 } else { v0 }, "rise" => v0 * (t / n("slow", 0.01)).min(1.0), _ => v0 };
        // The port gives 3.9 A at most.
        let f = b.volts("V48F").unwrap(); let rl = n("rl", 0.0); let _ = f; let vs = if bad && rl > 0.0 { vs.min(3.9 * (rl + rq) + 0.7) } else { vs };
        put(&mut b, src, vs); put(&mut b, plug, if on { 0.05 } else { 1e9 });
        put(&mut b, q46, if want || run == "runok" { 1e9 } else { 50.0 }); let ok = if run == "runok" { 1.8 * (-t / 0.11f64).exp() } else if want { 1.8 } else { 1.8 }; put(&mut b, rok, ok);
        let alive = b.volts("SW_UV").unwrap() > 2.5 && want; let mid = b.volts("SW_MID").unwrap();
        put(&mut b, q44, if bad { rq } else if alive { 0.005 } else { 1e9 });
        put(&mut b, pin, if alive { 1e9 } else { 1e6 });
        put(&mut b, swg, if a.get("swg").is_some_and(|s| s == "high") { v0 + 10.0 } else if alive { mid + 10.0 } else { 0.0 });
        // LM2901B: works from 2 V on, 5.5 mV offset; its outputs are open without supply.
        let (r10, a1, a2, ask, tim) = (b.volts("V10").unwrap(), b.volts("A1").unwrap(), b.volts("A2").unwrap(), b.volts("SW_ASK_N").unwrap(), b.volts("TIM").unwrap()); live = r10 > if live { 1.5 } else { 2.0 };
        put(&mut b, icc, (r10.max(3.0) / (n("icc", 1.2) * 1e-3)).round()); // its supply current grows up to 3 V, then stays
        c1 = a1 + 0.0055 * -tol < a2 + if c1 { 0.0 } else { 0.0 }; let hold = live && (c1 || f < 27.8 || ask < 2.0); put(&mut b, empty, if hold { n("rd", 1.0) * 1e3 } else { 1e9 });
        let was = out; out = !live || tim > 0.6 * r10 + 0.0055 * tol; let _ = was; put(&mut b, o3, if out { 1e9 } else { 200.0 });
        let q = if run == "bounce" || run == "steps" { h.min(20e-6) } else { h };
        if let Err(x) = walk(&mut b, q) { println!("FAIL: the solver gave up at {:.3} ms: {x}", t * 1e3); std::process::exit(1) } t += q;
        let (s2, vw, md, g) = (b.volts("SEAT2").unwrap(), b.volts("VWIDE").unwrap(), b.volts("SW_MID").unwrap(), b.volts("Q78_G").unwrap());
        if q78off.is_none() && t > late && g - md < 1.0 { q78off = Some(t - late); }
        lowest = lowest.min(s2); ran = ran.max(tim / r10.max(1.0)); if rl > 0.0 && trip.is_none() { e += vw * vw / rl * q; } gmax = gmax.max(g - md); gmin = gmin.min(g - md); glow = glow.max(b.volts("#g77").unwrap());
        if s2 < 0.8 && trip.is_none() { trip = Some(t); first = t; if run == "hold" { dead = Some(t + 0.05); } }
        if run == "hold" && dead.is_some_and(|x| t > x) && s2 > 0.8 && let_go.is_none() { let_go = Some(t - dead.unwrap()); break }
        if trip.is_some() && t > first + 0.03 && run != "hold" { break }
        if every > 0.0 && t >= nx { nx = t + every; println!("{:8.2} ms  V48F {:5.1} MID {:5.2} VWIDE {:5.1} V10 {:5.2} ASK {:4.2} UV {:4.2} TIM {:5.2} OUT {:4.1} G77 {:4.2} SEAT2 {:4.2} Q78 {:5.1}", t * 1e3, b.volts("V48F").unwrap(), md, vw, r10, ask, b.volts("SW_UV").unwrap(), tim, b.volts("OUT").unwrap(), b.volts("G77").unwrap(), s2, g - md); }
    }
    println!("{run} {v0} V | SEAT2 under 0.8 V {} , lowest {lowest:.2} V | timer got to {:.0} % of its limit | Q77 gate at most {glow:.2} V | behind {:.1} J | Q78 gate to source {gmin:.1} to {gmax:.1} V, off after {} | {}", trip.map_or("never".into(), |x| format!("after {:.0} ms", x * 1e3)), ran / 0.6 * 100.0, e, q78off.map_or("-".into(), |x| format!("{:.2} ms", x * 1e3)), let_go.map_or(String::new(), |x| format!("held {:.0} ms after 48 V had gone", x * 1e3)));
}
