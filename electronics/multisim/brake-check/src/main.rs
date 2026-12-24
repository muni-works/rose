//! brake board, motors push up to 1000 W back through ONE nerv port with every port off: highest voltage at that port and at the motor. Predicted, nothing measured.
//! Values from electronics/brake/brake.loon on claude/brake-board, typed in by hand, not read from the file. Written apart from brake's own chain.ts, to check it.
//! Chain: motor (constant power, cm= uF) - limb cable - port (2.2 uF, SMBJ58A, cp= uF with rx= ohm and track= nH) - FSV20100V - brake cable - bus. The other ports are behind their own diodes and take no part.
//! Bus: n= capacitors 470 uF, each with its own wires; four strings of rd= ohm and 2x 4.7 uF; two channels, each resistor - choke - Y with its two freewheel diodes. X is taken as on from its first decision (held 2 ms).
//! By rule: the comparators (delay dly=, threshold on=, output 0 or 12.1 V through 40 ohm). Real circuit: divider with 100 pF, 9.1M and 1.3M/22 pF feedback, gate of Y through 10 ohm.
//! bad= ohm, cbad= share of 470 uF: one more capacitor that has gone bad without anyone noticing, beside the n= others.
//! mode=one prints one run. mode=search tries n_try= sets of tolerances, random and then climbing, and reports the worst; every value stays inside brake's own ranges. row=0 four new, 20 C; 1 four old, -10 C; 2 three old, -10 C.
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice};
use vcad_ecad_sim::circuit::{Circuit, CircuitEnv, Device, MosfetModel, Polarity};

type P = BTreeMap<&'static str, f64>;
struct Out { port: f64, motor: f64, bus: f64, at: f64, khz: f64, clamp: f64, ok: bool }

fn sim(p: &P, h: f64, end: f64, every: f64) -> Out {
    let g = |k: &str| p[k]; let mut k = Circuit::new(); let v0 = g("v0"); let mut pre = vec![];
    let (m, port, sock, bus) = (k.node(), k.node(), k.node(), k.node()); let src = k.add(Device::ISource { p: m, n: 0, i: 0.0 });
    pre.push((k.add(Device::Capacitor { p: m, n: 0, c: g("cm") * 1e-6 }), v0));
    let cable = |k: &mut Circuit, a: usize, b: usize, l: f64, r: f64| { let x = k.node(); k.add(Device::Inductor { p: a, n: x, l }); k.add(Device::Resistor { p: x, n: b, r }); };
    cable(&mut k, m, port, g("ll") * 1e-6, g("rl")); cable(&mut k, sock, bus, g("lk") * 1e-6, g("rk"));
    { let x = k.node(); k.add(Device::Resistor { p: port, n: x, r: 5e-3 }); pre.push((k.add(Device::Power(PowerDevice::Mlcc { p: x, n: 0, model: MlccModel { c0: 2.2e-6, c_inf: 0.55e-6, v_half: 40.0 } })), v0)); }
    if g("cp") > 0.0 { let (x, y) = (k.node(), k.node()); k.add(Device::Inductor { p: port, n: x, l: g("track").max(0.1) * 1e-9 }); k.add(Device::Resistor { p: x, n: y, r: g("rx") }); pre.push((k.add(Device::Capacitor { p: y, n: 0, c: g("cp") * 1e-6 }), v0)); }
    let tvs = k.add(Device::Power(PowerDevice::Clamp { a: 0, k: port, model: ClampModel::tvs(64.4, 1e-3, 93.6, 6.4) }));
    k.add(Device::Power(PowerDevice::Clamp { a: port, k: sock, model: ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.05, v_f0: 0.45, r_f: 0.013 } })); pre.push((k.add(Device::Capacitor { p: sock, n: 0, c: 0.2e-6 }), v0));
    for _ in 0..g("n") as usize { let (x, y) = (k.node(), k.node()); k.add(Device::Inductor { p: bus, n: x, l: g("lw") * 1e-9 }); k.add(Device::Resistor { p: x, n: y, r: 0.033 * g("esr") }); pre.push((k.add(Device::Capacitor { p: y, n: 0, c: 470e-6 * g("c") }), v0)); }
    if g("bad") > 0.0 { let (x, y) = (k.node(), k.node()); k.add(Device::Inductor { p: bus, n: x, l: g("lw") * 1e-9 }); k.add(Device::Resistor { p: x, n: y, r: g("bad") }); pre.push((k.add(Device::Capacitor { p: y, n: 0, c: 470e-6 * g("cbad") }), v0)); }
    { let (x, y) = (k.node(), k.node()); k.add(Device::Inductor { p: bus, n: x, l: g("ls") * 1e-9 / 4.0 }); k.add(Device::Resistor { p: x, n: y, r: g("rd") / 4.0 + 2e-3 }); pre.push((k.add(Device::Capacitor { p: y, n: 0, c: g("cb") * 1e-6 }), v0)); }
    // Four deciders: 0 = AX, 1 = AY, 2 = BX, 3 = BY. The reference stands where the switching point comes out at on=.
    let (rt, rb, rf) = (400e3, 41675.0, 9.1e6); let gg: f64 = 1.0 / rt + 1.0 / rb + 1.0 / rf; let mut dec = vec![];
    for i in 0..4 {
        let (s, kk, o, e) = (k.node(), k.node(), k.node(), k.node()); k.add(Device::Resistor { p: bus, n: s, r: rt }); k.add(Device::Resistor { p: s, n: 0, r: rb }); k.add(Device::Resistor { p: o, n: s, r: rf });
        k.add(Device::Resistor { p: o, n: kk, r: 1.3e6 * g("kr") }); let s0 = v0 / rt / gg; pre.push((k.add(Device::Capacitor { p: kk, n: s, c: 22e-12 * g("kc") }), -s0)); pre.push((k.add(Device::Capacitor { p: s, n: 0, c: 100e-12 * g("cs") }), s0));
        let drive = k.add(Device::VSource { p: e, n: 0, v: 0.0 }); k.add(Device::Resistor { p: e, n: o, r: 40.0 });
        let on = g(["on0", "on1", "on2", "on3"][i]); dec.push((s, o, drive, on / rt / gg, (on - g("hy")) / rt / gg + 12.09 / rf / gg));
    }
    let mut xs = vec![];
    for c in 0..2 {
        if c == 1 && g("chb") == 0.0 { continue }
        let (a, b, d, gate, f) = (k.node(), k.node(), k.node(), k.node(), k.node()); let x = k.add(Device::Resistor { p: bus, n: a, r: 1e7 }); xs.push((c, x)); k.add(Device::Resistor { p: a, n: b, r: g(if c == 0 { "ra" } else { "rbb" }) }); k.add(Device::Inductor { p: b, n: d, l: g("lc") * 1e-6 }); k.add(Device::Resistor { p: b, n: d, r: 300.0 });
        k.add(Device::Resistor { p: dec[2 * c + 1].1, n: gate, r: 11.0 }); k.add(Device::Mosfet { d, g: gate, s: 0, model: MosfetModel { kp: 200.0, vt0: 2.6, lambda: 0.0, polarity: Polarity::N } });
        pre.push((k.add(Device::Capacitor { p: gate, n: 0, c: 4.8e-9 }), 0.0)); pre.push((k.add(Device::Power(PowerDevice::Mlcc { p: d, n: gate, model: MlccModel { c0: 6e-10, c_inf: 2e-11, v_half: 8.0 } })), 0.8 * v0)); pre.push((k.add(Device::Power(PowerDevice::Mlcc { p: d, n: 0, model: MlccModel { c0: 3e-9, c_inf: 6e-10, v_half: 12.0 } })), 0.8 * v0));
        let fd = |k: &mut Circuit, a, b| { k.add(Device::Power(PowerDevice::Clamp { a, k: b, model: ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.1, v_f0: 0.45, r_f: 0.013 } })); }; fd(&mut k, d, f); fd(&mut k, f, bus);
        k.add(Device::Resistor { p: d, n: f, r: 47e3 }); k.add(Device::Resistor { p: f, n: bus, r: 47e3 });
    }
    let mut e = CircuitEnv::new(k, h); e.set_newton_tolerance(1e-5); for (c, v) in pre { e.precharge(c, v); }
    let mut st = [(false, false, f64::MAX); 4]; let mut o = Out { port: 0.0, motor: 0.0, bus: 0.0, at: 0.0, khz: 0.0, clamp: 0.0, ok: true }; let (mut t, mut vm, mut flips, mut nx) = (0.0, v0, 0u32, 0.0); let mut xon = [false; 2];
    while t < end {
        e.set_value(src, g("p") * (t / 20e-6).min(1.0) / vm.max(45.0)); let ob = e.step(); if !ob.converged { o.ok = false; return o } t += h; let v = &ob.node_voltages; vm = v[m]; let mut mark = false;
        for i in 0..4 {
            let (s, _, drive, up, dn) = dec[i]; let _ = dn; let want = if v[s] > up { true } else if v[s] < up - 1e-3 { false } else { st[i].1 };
            if want != st[i].1 { st[i].1 = want; st[i].2 = t + g("dly") * 1e-6; }
            if t >= st[i].2 && st[i].0 != st[i].1 { st[i].0 = st[i].1; e.set_value(drive, if st[i].0 { 12.09 } else { 0.0 }); mark = true; if i % 2 == 1 { flips += 1; } if i % 2 == 0 && st[i].0 && !xon[i / 2] { xon[i / 2] = true; if let Some(x) = xs.iter().find(|x| x.0 == i / 2) { e.set_value(x.1, 0.06); } } }
        }
        if mark { e.mark_discontinuity(); }
        if v[port] > o.port { o.port = v[port]; o.at = t; } o.motor = o.motor.max(v[m]); o.bus = o.bus.max(v[bus]); o.clamp = o.clamp.max(-ob.device_currents[tvs]);
        if every > 0.0 && t >= nx { nx = t + every; println!("  {:8.2} us  motor {:5.2}  port {:5.2}  bus {:5.2}  S {:?}", t * 1e6, v[m], v[port], v[bus], st.map(|x| x.0 as u8)); }
    }
    o.khz = flips as f64 / 2.0 / xs.len() as f64 / end / 1e3; o
}

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into())).expect("key=value")).collect();
    let row = a.get("row").map_or(2, |x| x.parse::<usize>().unwrap()); let plan = a.get("plan").map_or(1.0, |x| x.parse::<f64>().unwrap()); let (n, elo, ehi) = [(4.0, 0.7, 1.2), (4.0, 3.6, 8.8), (3.0, 3.6, 8.8)][row]; let ehi = if plan >= 2.0 { f64::min(5.0, ehi) } else { ehi };
    // name, low, high. A value given on the command line is fixed.
    let r: Vec<(&'static str, f64, f64)> = vec![("p", 200.0, 1000.0), ("c", 0.8, 1.2), ("esr", elo, ehi), ("lw", 20.0, 60.0), ("cb", 5.0, 10.0), ("rd", if plan > 0.0 { 0.15 } else { 0.22 }, if plan > 0.0 { 0.15 } else { 0.22 }), ("ls", 2.0, 20.0), ("ra", 2.12, 2.87), ("rbb", 2.12, 2.87), ("chb", 0.0, 1.0),
        ("lc", if plan > 0.0 { 0.2 } else { 0.7 }, if plan > 0.0 { 0.25 } else { 1.2 }), ("on0", 52.76, 53.81), ("on1", 52.76, 53.81), ("on2", 52.76, 53.81), ("on3", 52.76, 53.81), ("hy", 0.45, 0.8), ("dly", 0.6, 1.6), ("cs", 0.93, 1.12), ("kr", 0.98, 1.02), ("kc", 0.92, 1.08), ("v0", 46.0, 51.5),
        ("lk", 0.1, 0.2), ("rk", 0.005, 0.015), ("ll", 0.3, 0.8), ("rl", 0.01, 0.04), ("cm", 1.0, 1.0), ("cp", 20.0, 20.0), ("rx", 0.5, 0.5), ("track", 5.0, 20.0), ("n", n, n), ("bad", 0.0, 0.0), ("cbad", 0.8, 0.8)];
    let own = ["row", "plan", "mode", "tries", "seed", "h", "ms", "trace"]; for k in a.keys() { assert!(own.contains(&k.as_str()) || r.iter().any(|x| x.0 == k), "unknown option {k}"); }
    let num = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap()); let (h, end) = (num("h", 20.0) * 1e-9, num("ms", 0.8) * 1e-3);
    let mut seed = num("seed", 7.0) as u64; let mut u = move || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as f64 / (1u64 << 31) as f64 };
    let mut pick = |x: &(&'static str, f64, f64)| -> f64 { if let Some(v) = a.get(x.0) { return v.parse().unwrap() } let q = u(); if x.0 == "chb" { return if q < 0.4 { 0.0 } else { 1.0 } } if q < 0.35 { x.1 } else if q < 0.7 { x.2 } else { x.1 + (x.2 - x.1) * u() } };
    if a.get("mode").is_some_and(|m| m == "one") { let p: P = r.iter().map(|x| (x.0, a.get(x.0).map_or(if x.0 == "chb" { 0.0 } else { x.2 }, |v| v.parse().unwrap()))).collect(); let o = sim(&p, h, end, num("trace", 0.0) * 1e-6); println!("port {:.2} V at {:.0} us, motor {:.2}, bus {:.2}, {:.0} kHz, clamp {:.2} A {}", o.port, o.at * 1e6, o.motor, o.bus, o.khz, o.clamp, if o.ok { "" } else { "FAIL: the solver gave up" }); return }
    let tries = num("tries", 120.0) as usize; let mut best: Option<(f64, P)> = None; let (mut mot, mut gave) = (0.0f64, 0);
    for i in 0..tries {
        let p: P = match &best { Some((_, b)) if i > tries * 2 / 5 => { let mut q = b.clone(); for _ in 0..1 + i % 3 { let j = (pick(&("#", 0.0, 1.0)) * 0.999 * r.len() as f64) as usize; let v = pick(&r[j]); q.insert(r[j].0, v); } q } _ => r.iter().map(|x| (x.0, pick(x))).collect() };
        let o = sim(&p, h, end, 0.0); if !o.ok { gave += 1; continue } mot = mot.max(o.motor); if best.as_ref().is_none_or(|b| o.port > b.0) { best = Some((o.port, p)); }
    }
    let (top, p) = best.expect("no run finished"); let f = sim(&p, h / 4.0, end, 0.0);
    println!("row {row} plan {plan} {} | {tries} sets, port at most {top:.2} V (step/4: {:.2}, at {:.0} us), motor {mot:.2} V, bus {:.2} V, {:.0} kHz | solver gave up {gave}", a.iter().filter(|x| !own.contains(&x.0.as_str())).map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" "), f.port, f.at * 1e6, f.bus, f.khz);
    println!("   worst set: {}", p.iter().map(|(k, v)| format!("{k}={v:.3}")).collect::<Vec<_>>().join(" "));
}
