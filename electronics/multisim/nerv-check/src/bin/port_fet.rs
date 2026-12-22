//! nerv limb port with its 22 nF gate capacitor: FET A opens into a short, or switches on into a short or a capacitor. Default FET: Toshiba TPH2R70AR5 (sheet Rev.1.0.A, 2026-04-14).
//! Port values as drawn: 10k from PU, 10 ohm from PD, 22 nF from the gate to GND, 2 mOhm shunt, trip 38.9 to 50.1 A. Everything is predicted.
//! run=open|onshort|oncap. rc= tries a resistor in series with the 22 nF. Safe area read off figure 8.16, 25 C, scaled by (175 - tj)/150; under 10 us it is carried on with the slope between 10 and 100 us, which the sheet does not give.
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice};
use vcad_ecad_sim::circuit::{Circuit, CircuitEnv, Device, MosfetModel, Polarity};

/// Amps allowed at v volts for a pulse of t seconds.
fn soa(t: f64, v: f64) -> f64 {
    let v = v.max(1.0); let l = [(1e-5, 10.0, 2.6), (1e-4, 6.0, 0.95), (1e-3, 6.0, 0.28), (1e-2, 3.3, 0.14)]; let top = [500.0, 500.0, 150.0, 90.0];
    let at = |k: usize| -> f64 { let (_, a, b) = l[k]; let s = (b / top[k] as f64).ln() / (100.0f64 / a).ln(); (top[k] * (v / a).powf(s)).min(500.0) };
    let x = (t.max(1e-7).log10() + 5.0).min(3.0); let k = (x.max(0.0) as usize).min(2); let f = x - k as f64;
    (at(k).ln() * (1.0 - f) + at(k + 1).ln() * f).exp().min(500.0)
}

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into())).expect("key=value")).collect();
    let known = ["run", "vin", "l", "r", "lb", "trip", "wait", "cg", "rc", "rpd", "rpu", "vt", "kp", "tj", "cload", "step", "i0", "trace", "ciss", "iload", "rf"];
    for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let o = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap()); let run = a.get("run").map_or("open", |s| s.as_str());
    let tj = o("tj", 85.0); let vin = o("vin", 54.8);
    let mut k = Circuit::new(); let n: Vec<usize> = (0..12).map(|_| k.node()).collect();
    let (s, bus, d, src, out, y, gb, ga, gbb, bst, pu) = (n[0], n[1], n[2], n[3], n[4], n[5], n[6], n[7], n[8], n[9], n[10]);
    k.add(Device::VSource { p: s, n: 0, v: vin }); k.add(Device::Inductor { p: s, n: bus, l: o("lb", 20.0) * 1e-9 }); k.add(Device::Resistor { p: s, n: bus, r: 20.0 });
    let sh = k.add(Device::Resistor { p: bus, n: d, r: 2e-3 });
    let vt = o("vt", 4.6) - 4e-3 * (tj - 25.0); let model = MosfetModel { kp: o("kp", 170.0), vt0: vt, lambda: 0.0, polarity: Polarity::N };
    let ciss = o("ciss", 4.1e-9);
    let mut ids = vec![]; let mut caps = vec![];
    for (dr, g) in [(d, ga), (out, gbb)] {
        ids.push(k.add(Device::Mosfet { d: dr, g, s: src, model }));
        k.add(Device::Power(PowerDevice::Clamp { a: src, k: dr, model: ClampModel { v_br: 105.0, i_test: 1e-3, r_br: 0.02, v_f0: 0.75, r_f: 2e-3 } }));
        k.add(Device::Resistor { p: gb, n: g, r: 0.8 }); caps.push((k.add(Device::Capacitor { p: g, n: src, c: ciss }), if run == "open" { 12.0 } else { 0.0 }));
        // Gate-drain: 9.1 nC over 50 V, 23 pF at 50 V.
        caps.push((k.add(Device::Power(PowerDevice::Mlcc { p: dr, n: g, model: MlccModel { c0: 7e-10, c_inf: 2.3e-11, v_half: 8.0 } })), match (run, dr == d) { ("open", _) => -12.0, (_, true) => vin, _ => 0.0 }));
        caps.push((k.add(Device::Power(PowerDevice::Mlcc { p: dr, n: src, model: MlccModel { c0: 6e-9, c_inf: 9e-10, v_half: 12.0 } })), if run == "open" || dr == out { 0.0 } else { vin }));
    }
    caps.push(({ let gc = if o("rc", 0.0) > 0.0 { let x = k.node(); k.add(Device::Resistor { p: gb, n: x, r: o("rc", 0.0) }); x } else { gb }; k.add(Device::Capacitor { p: gc, n: 0, c: o("cg", 22.0) * 1e-9 }) }, if run == "open" { vin + 12.0 } else { 0.0 }));
    k.add(Device::VSource { p: bst, n: src, v: 12.0 });
    let up = k.add(Device::Resistor { p: bst, n: pu, r: if run == "open" { 1.0 } else { 1.0 } }); k.add(Device::Resistor { p: pu, n: gb, r: o("rpu", 10e3) });
    let dn = k.add(Device::Resistor { p: gb, n: src, r: 1e8 });
    caps.push((k.add(Device::Capacitor { p: out, n: 0, c: 1.1e-6 }), if run == "open" { vin } else { 0.0 }));
    k.add(Device::Power(PowerDevice::Clamp { a: 0, k: out, model: ClampModel { r_f: o("rf", 0.05), v_f0: 0.8, ..ClampModel::tvs(64.4, 1e-3, 93.6, 6.4) } }));
    let lead = k.add(Device::Inductor { p: out, n: y, l: o("l", 0.3) * 1e-6 });
    let bolt = k.add(Device::Resistor { p: y, n: 0, r: if run == "onshort" { o("r", 10.0) * 1e-3 } else { 1e5 } });
    if run == "oncap" { let e = n[11]; k.add(Device::Resistor { p: y, n: e, r: 0.03 }); caps.push((k.add(Device::Capacitor { p: e, n: 0, c: o("cload", 20.0) * 1e-6 }), 0.0)); } else { k.add(Device::Resistor { p: n[11], n: 0, r: 1.0 }); }
    let h = o("step", 1.0) * 1e-9 * if run == "oncap" { 10.0 } else { 1.0 }; let mut e = CircuitEnv::new(k, h); e.set_newton_tolerance(1e-5);
    for (c, v) in caps { e.precharge(c, v); }
    if run == "open" { for _ in 0..500 { e.step(); } e.set_value(bolt, o("r", 10.0) * 1e-3); e.mark_discontinuity(); }
    let (trip, wait) = (o("trip", 50.1), o("wait", 2.2) * 1e-6);
    let (mut t, mut over, mut open, mut at, mut pw, mut en, mut im, mut vm, mut worst, mut low, mut next) = (0.0, None::<f64>, None::<f64>, 0.0, 0.0f64, 0.0, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0);
    let mut log: Vec<(f64, f64, f64)> = vec![(0.0, 0.0, 0.0)];
    let span = if run == "oncap" { 6e-3 } else if run == "onshort" { 1.5e-3 } else { 60e-6 }; let mut done = None::<f64>; let (mut ipk, mut r5, mut r50) = (0.0f64, None::<f64>, None::<f64>);
    while t < span {
        let ob = e.step(); if !ob.converged { println!("FAIL: the solver gave up at {:.2} us", t * 1e6); std::process::exit(1) } t += h;
        let (v, c) = (&ob.node_voltages, &ob.device_currents); let i = c[ids[0]]; let vds = v[d] - v[src]; let p = (vds * i).max(0.0); let is = c[sh];
        if is > trip { over.get_or_insert(t); }
        if open.is_none() && over.is_some_and(|x| t >= x + wait) { open = Some(t); at = is; e.set_value(up, 1e8); e.set_value(dn, o("rpd", 11.0)); e.mark_discontinuity(); }
        if vds > 2.0 { en += p * h; pw = pw.max(p); im = im.max(i); vm = vm.max(vds); } low = low.min(v[out]); ipk = ipk.max(is); if v[out] > 5.0 { r5.get_or_insert(t); } if v[out] > 0.9 * vin { r50.get_or_insert(t); }
        let last = *log.last().unwrap(); if t - last.0 >= 5e-8 || p > 0.0 && log.len() < 2 { log.push((t, en, vds)); }
        if open.is_some() && i.abs() < 0.5 && done.is_none() { done = Some(t); }
        let tr = o("trace", 0.0); if tr > 0.0 && t >= next { next = t + tr * 1e-6; println!("  {:8.2} us  I {i:6.1}  VDS {vds:5.1}  G-S {:5.2}  gate {:5.1}  out {:5.1}", t * 1e6, v[ga] - v[src], v[gb], v[out]); }
        if done.is_some_and(|x| t > x + 3e-6) { break }
    }
    // Every window of the pulse against the line for its length: mean power at the mean voltage of that window.
    let m = log.len(); let stride = (m / 400).max(1); let mut where_ = (0.0, 0.0, 0.0);
    for i in (0..m).step_by(stride) { for j in (i + 1..m).step_by(stride) { let w = log[j].0 - log[i].0; if w < 0.5e-6 { continue } let q = (log[j].1 - log[i].1) / w; if q < 1.0 { continue } let v = log[i..=j].iter().map(|x| x.2.max(0.0)).sum::<f64>() / (j - i + 1) as f64; let v = v.max(5.0); let s = q / v / soa(w, v) / ((175.0 - tj) / 150.0); if s > worst { worst = s; where_ = (w, v, q / v); } } }
    println!("{run}: {}FET A at most {im:.0} A, {vm:.0} V, {:.1} kW, {:.2} mJ in linear operation{} | safe area {worst:.2} of the limit ({:.1} A at {:.0} V for {:.1} us) | output lowest {low:.1} V | {}", if open.is_some() { format!("opens at {at:.0} A, ") } else { "no trip, ".into() }, pw / 1e3, en * 1e3, match (open, done) { (Some(a), Some(b)) => format!(", off after {:.2} us", (b - a) * 1e6), _ => String::new() }, where_.2, where_.1, where_.0 * 1e6, if worst > 0.7 { "FAIL" } else { "ok" });
    if run == "oncap" { println!("  input current at most {ipk:.1} A, output from 5 V to 90 % in {}", match (r5, r50) { (Some(a), Some(b)) => format!("{:.0} us", (b - a) * 1e6), _ => "never".into() }); }
    let _ = lead;
}
