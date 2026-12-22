//! Do nerv's SMBJ58A on the motor side share a short pulse? `D3` on VBUS48 and one at each motor port (`D61`-`D64`, `D66`, `D87`), every port closed, breaker and brake board out of it. nerv cc9e3c3a. Predicted.
//! Motors: constant power into the bus from 60 V for `ms`, then nothing. low= breakdown of the one at `at`, high= of all others (V at 25 C, 1 mA). rlow=/rhigh= ohm: electrical slope; the sheet only gives 93.6 V at 6.4 A with heating, so at most 3.5 ohm.
//! Heating: rise = a x power x sqrt(time), summed over the real course; a= 8 K/(W sqrt(s)) puts one diode at 175 C with audit's reading of Vishay's curve, 0.23 J in 0.15 ms from 25 C. Breakdown rises 0.1 % per C of it.
//! Alive = junction at most `max` C. 175 C is where audit's cold limit sits; audit's hot limit, 0.12 J in 0.15 ms at 85 C, comes out at 163 C, so that is the default. The curve is read off a graph, no sheet gives hot square pulses.
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::power::{ClampModel, PowerDevice};
use vcad_ecad_sim::circuit::{Circuit, CircuitEnv, Device};

struct Out { v: f64, amp: Vec<f64>, joule: Vec<f64>, tj: Vec<f64>, vport: f64 }
fn pulse(o: &dyn Fn(&str, f64) -> f64, from: usize, power: f64) -> Out {
    let n = 7; let (tj, h) = (o("tj", 85.0), o("h", 0.5) * 1e-6); let mut k = Circuit::new(); let bus = k.node(); let mut caps = vec![k.add(Device::Capacitor { p: bus, n: 0, c: o("c", 25.0) * 1e-6 })];
    let (mut at, mut heat, mut cl, mut src, mut vb) = (vec![], vec![], vec![], vec![], vec![]);
    for j in 0..n {
        // 0 = D3, 1..4 = P1..P4, 5 = P6, 6 = P7. Shunt plus two transistors, hot.
        let p = if j == 0 { bus } else { let p = k.node(); k.add(Device::Resistor { p: bus, n: p, r: if j < 5 { 0.02 } else if j == 5 { 0.072 } else { 0.057 } }); p };
        if j > 0 && j < 5 && o("cp", 0.0) > 0.0 { let q = k.node(); k.add(Device::Resistor { p, n: q, r: 0.5 }); caps.push(k.add(Device::Capacitor { p: q, n: 0, c: o("cp", 0.0) * 1e-6 })); }
        let low = j == o("at", 1.0) as usize; let v = (if low { o("low", 64.4) } else { o("high", 71.2) }) * (1.0 + 1e-3 * (tj - 25.0)); vb.push(v);
        let m = k.node(); let r = if low { o("rlow", 1.5) } else { o("rhigh", 3.5) };
        heat.push(k.add(Device::VSource { p, n: m, v: 0.0 })); cl.push(k.add(Device::Power(PowerDevice::Clamp { a: 0, k: m, model: ClampModel { v_br: v, i_test: 1e-3, r_br: r, v_f0: 0.8, r_f: 0.02 } })));
        src.push(k.add(Device::ISource { p, n: 0, i: 0.0 })); at.push(p);
    }
    let mut e = CircuitEnv::new(k, h); e.set_newton_tolerance(1e-6); for c in caps { e.precharge(c, 60.0); }
    let (tp, steps) = (o("ms", 0.15) * 1e-3, ((o("ms", 0.15) + 0.35) * 1e-3 / h) as usize); let a = o("a", 8.0);
    let (mut out, mut dp, mut last) = (Out { v: 0.0, amp: vec![0.0; n], joule: vec![0.0; n], tj: vec![tj; n], vport: 0.0 }, vec![Vec::<f64>::with_capacity(steps); n], vec![0.0f64; n]); let mut volts = vec![60.0f64; n];
    for s in 0..steps {
        let t = s as f64 * h; for j in 0..n { let share = if from == 0 { if j == 0 { 0.0 } else { 1.0 / 6.0 } } else if j == from { 1.0 } else { 0.0 }; e.set_value(src[j], if t < tp { power * share / volts[j].max(45.0) } else { 0.0 }); }
        let ob = e.step(); if !ob.converged { println!("FAIL: the solver gave up at {:.1} us", t * 1e6); std::process::exit(1) }
        for j in 0..n {
            volts[j] = ob.node_voltages[at[j]]; let i = (-ob.device_currents[cl[j]]).max(0.0); let p = i * volts[j]; out.amp[j] = out.amp[j].max(i); out.joule[j] += p * h; dp[j].push(p - last[j]); last[j] = p;
            let rise: f64 = a * dp[j].iter().enumerate().map(|(q, d)| d * (((s - q) as f64 + 0.5) * h).sqrt()).sum::<f64>(); out.tj[j] = out.tj[j].max(tj + rise);
            if o("selfheat", 1.0) > 0.0 { e.set_value(heat[j], 1e-3 * vb[j] * rise); }
        }
        out.v = out.v.max(ob.node_voltages[bus]); out.vport = out.vport.max(volts.iter().cloned().fold(0.0, f64::max));
    }
    out
}
fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into())).expect("key=value")).collect();
    let known = ["low", "high", "rlow", "rhigh", "at", "from", "p", "ms", "c", "cp", "tj", "a", "max", "selfheat", "h"]; for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let o = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap()); let (from, max) = (o("from", 0.0) as usize, o("max", 163.0)); let p = o("p", 1900.0);
    let r = pulse(&o, from, p); let j = (0..7).max_by(|x, y| r.tj[*x].total_cmp(&r.tj[*y])).unwrap(); let name = ["D3", "D61", "D62", "D63", "D64", "D66", "D87"];
    // Most power that keeps every diode under the limit, same length.
    let (mut lo, mut hi) = (50.0, 20000.0); for _ in 0..16 { let m = (lo * hi as f64).sqrt(); if pulse(&o, from, m).tj.iter().all(|x| *x <= max) { lo = m } else { hi = m } }
    println!("bus {:.1} V, port {:.1} V | most loaded {}: {:.3} J, {:.1} A, junction {:.0} C ({}) | the others {:.3} J, {:.1} A at most | in all {:.2} J | most for all together {:.2} J", r.v, r.vport, name[j], r.joule[j], r.amp[j], r.tj[j], if r.tj[j] <= max { "alive" } else { "OVER ITS LIMIT" }, (0..7).filter(|x| *x != j).map(|x| r.joule[x]).fold(0.0, f64::max), (0..7).filter(|x| *x != j).map(|x| r.amp[x]).fold(0.0, f64::max), p * o("ms", 0.15) * 1e-3, lo * o("ms", 0.15) * 1e-3);
}
