//! nerv: the pins of U1 (LM5050Q1, 100 V to its own ground pin) and U3 (INA228, 85 V) while the input misbehaves. Values from the netlist, everything predicted.
//! run=spike wave=FILE: VIN_F and VIN follow a trace of nerv-check gate=1 (Q1 conducts, so both are one node). run=cut: the pack cuts a short, VIN_F goes to low= for hold= us, VIN stays. run=reversed: a pack the wrong way round onto a charged VIN.
//! Not modelled: U1's inside apart from its currents and its substrate diodes, Q1's gate, trace inductance.
#[path = "../../../hart-check/src/loon.rs"]
#[allow(dead_code)]
mod loon;
use loon::{number, pin, Part};
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::power::{ClampModel, PowerDevice};
use vcad_ecad_sim::circuit::{Circuit, CircuitEnv, Device};

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into())).expect("key=value")).collect();
    let known = ["loon", "run", "wave", "vin", "pack", "low", "hold", "lp", "rp", "clamps", "vbr", "vz", "rz", "c2", "r320", "r1", "rin", "cin", "bulk", "span", "trace", "step", "d81", "d111", "zout", "rout", "c1"];
    for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let o = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap());
    let run = a.get("run").map_or("reversed", |s| s.as_str());
    let (parts, odd) = loon::read_all(&std::fs::read_to_string(&a["loon"]).unwrap());
    assert!(odd.is_empty(), "netlist: {odd:?}");
    let part = |r: &str| -> &Part { parts.iter().find(|p| p.refdes == r).unwrap_or_else(|| panic!("{r} is not in the netlist")) };
    let val = |r: &str| number(&part(r).value).unwrap_or_else(|| panic!("{r}: no value"));
    let at = |r: &str, n: &str| pin(&parts, r, n);
    for (r, x) in [("U1", "LM5050"), ("U3", "INA228"), ("D111", "BZX384-C62"), ("D81", "BAT46"), ("D10", "BAV21"), ("D1", "5.0SMDJ54CA"), ("D79", "5.0SMDJ54CA")] { assert!(part(r).value.contains(x), "{r} is {}, the model is for {x}", part(r).value); }
    let mut k = Circuit::new(); let mut ids: BTreeMap<String, usize> = BTreeMap::new(); ids.insert("GND".into(), 0);
    let mut nd = |k: &mut Circuit, s: &str| -> usize { if let Some(x) = ids.get(s) { *x } else { let x = k.node(); ids.insert(s.into(), x); x } };
    let two = |k: &mut Circuit, nd: &mut dyn FnMut(&mut Circuit, &str) -> usize, r: &str| (nd(k, &at(r, "1")), nd(k, &at(r, "2")));
    let (f, v) = (nd(&mut k, "VIN_F"), nd(&mut k, "VIN"));
    let (v0, pack) = (o("vin", 48.0), o("pack", 54.8));
    let reversed = run == "reversed";
    let mut caps: Vec<(usize, f64)> = vec![];
    // The sources.
    let (sf, sv) = if reversed {
        let (s, m) = (nd(&mut k, "#pack"), nd(&mut k, "#m")); let src = k.add(Device::VSource { p: s, n: 0, v: 0.0 });
        k.add(Device::Resistor { p: s, n: m, r: o("rp", 40.0) * 1e-3 }); k.add(Device::Inductor { p: m, n: f, l: o("lp", 0.5) * 1e-6 });
        let e = nd(&mut k, "#c1"); k.add(Device::Resistor { p: f, n: e, r: 5e-3 }); caps.push((k.add(Device::Capacitor { p: e, n: 0, c: o("c1", 1.1) * 1e-6 }), 0.0));
        let z = o("vbr", 63.0); for _ in 0..o("clamps", 2.0) as usize { k.add(Device::Power(PowerDevice::Clamp { a: 0, k: f, model: ClampModel { v_br: z, i_test: 1e-3, r_br: 0.36, v_f0: z, r_f: 0.36 } })); }
        // VIN is held by the bus capacitors behind Q2's body diode.
        let b = nd(&mut k, "#bulk"); caps.push((k.add(Device::Capacitor { p: b, n: 0, c: o("bulk", 1000.0) * 1e-6 }), v0)); k.add(Device::Resistor { p: b, n: v, r: 0.02 });
        caps.push((k.add(Device::Capacitor { p: v, n: f, c: 4e-9 }), v0)); // Q1, off
        (src, None)
    } else { (k.add(Device::VSource { p: f, n: 0, v: v0 }), Some(k.add(Device::VSource { p: v, n: 0, v: v0 }))) };
    // U1 and what is around it.
    let (vs, g) = (nd(&mut k, &at("U1", "1")), nd(&mut k, &at("U1", "2"))); assert!(at("U1", "4") == "VIN_F" && at("U1", "6") == "VIN");
    let out = if o("rout", 0.0) > 0.0 { let x = nd(&mut k, "#out"); k.add(Device::Resistor { p: v, n: x, r: o("rout", 0.0) }); x } else { v };
    let (p, n) = two(&mut k, &mut nd, "R1"); k.add(Device::Resistor { p, n, r: if a.contains_key("r1") { o("r1", 0.0) } else { val("R1") } });
    let (p, n) = two(&mut k, &mut nd, "R320"); k.add(Device::Resistor { p, n, r: o("r320", val("R320")) });
    let (p, n) = two(&mut k, &mut nd, "C2"); caps.push((k.add(Device::Capacitor { p, n, c: o("c2", 60.0) * 1e-9 }), if v0 > 0.5 { v0 - 0.9 } else { 0.0 }));
    let (cath, an) = two(&mut k, &mut nd, "D10"); k.add(Device::Power(PowerDevice::Clamp { a: an, k: cath, model: ClampModel { v_br: 250.0, i_test: 1e-4, r_br: 100.0, v_f0: 0.6, r_f: 1.5 } }));
    if o("d81", 1.0) > 0.0 { let (c, x) = two(&mut k, &mut nd, "D81"); k.add(Device::Power(PowerDevice::Clamp { a: x, k: c, model: ClampModel { v_br: 100.0, i_test: 1e-4, r_br: 100.0, v_f0: 0.3, r_f: 4.0 } })); }
    if o("d111", 1.0) > 0.0 { let (c, x) = two(&mut k, &mut nd, "D111"); k.add(Device::Power(PowerDevice::Clamp { a: x, k: c, model: ClampModel { v_br: o("vz", 62.0), i_test: 2e-3, r_br: o("rz", 60.0), v_f0: 0.7, r_f: 1.0 } })); }
    // zout= V: a tried Zener from OUT and VS to U1's ground.
    if o("zout", 0.0) > 0.0 { for x in [out, vs] { k.add(Device::Power(PowerDevice::Clamp { a: g, k: x, model: ClampModel { v_br: o("zout", 0.0), i_test: 2e-3, r_br: 40.0, v_f0: 0.7, r_f: 1.0 } })); } }
    // Its own currents, 0.4 mA from IN and 0.15 mA from VS, as resistors at 50 V; its substrate diodes.
    k.add(Device::Resistor { p: f, n: g, r: 125e3 }); k.add(Device::Resistor { p: vs, n: g, r: 330e3 });
    for x in [f, vs, out] { k.add(Device::Power(PowerDevice::Clamp { a: g, k: x, model: ClampModel { v_br: 200.0, i_test: 1e-4, r_br: 100.0, v_f0: 0.75, r_f: 5.0 } })); }
    // U3's filter, if drawn.
    let ina = if parts.iter().any(|p| p.refdes == "R318") { let x = nd(&mut k, &at("U3", "10")); k.add(Device::Resistor { p: v, n: x, r: o("rin", val("R318")) }); caps.push((k.add(Device::Capacitor { p: x, n: 0, c: o("cin", val("C217") * 1e9 * 0.6) * 1e-9 }), if reversed { v0 } else { v0 })); Some(x) } else { None };
    let h = o("step", 1.0) * 1e-9; let mut e = CircuitEnv::new(k, h); e.set_newton_tolerance(1e-6);
    for (c, x) in &caps { e.precharge(*c, *x); }
    let wave: Vec<(f64, f64)> = a.get("wave").map_or(vec![], |w| std::fs::read_to_string(w).unwrap().lines().filter_map(|l| { let mut x = l.split_whitespace(); Some((x.next()?.parse().ok()?, x.next()?.parse().ok()?)) }).collect());
    assert!(run != "spike" || wave.len() > 10, "run=spike needs wave=FILE");
    let t0 = if reversed { 1e-6 } else { 300e-6 }; let span = o("span", if reversed { 200.0 } else { 100.0 }) * 1e-6 + t0;
    let names = ["IN", "VS", "OUT", "GATE (IN + 12 V)"]; let mut hi = [f64::MIN; 4]; let mut lo = [f64::MAX; 4]; let mut over = [0.0f64; 4]; let (mut gmin, mut gmax, mut fmin, mut fmax, mut um) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut t = 0.0; let mut next = 0.0;
    while t < span {
        let y = t - t0;
        if reversed { if y >= 0.0 { e.set_value(sf, -pack); } } else if y >= 0.0 {
            let x = if run == "spike" { let u = y * 1e6; let j = wave.partition_point(|w| w.0 <= u).clamp(1, wave.len() - 1); let (p, q) = (wave[j - 1], wave[j]); p.1 + (q.1 - p.1) * ((u - p.0) / (q.0 - p.0)).clamp(0.0, 1.0) }
                else { let hold = o("hold", 10.0) * 1e-6; let low = o("low", -2.6); if y < 0.2e-6 { v0 + (low - v0) * y / 0.2e-6 } else if y < hold { low } else { 0.0 } };
            e.set_value(sf, x); if run == "spike" { e.set_value(sv.unwrap(), x); } else if run == "cut" { e.set_value(sv.unwrap(), v0); } }
        let ob = e.step(); if !ob.converged { println!("FAIL: the solver gave up at {:.2} us", y * 1e6); std::process::exit(1) }
        t += h; if y < 0.0 { continue }
        let w = &ob.node_voltages; let gd = w[g]; let x = [w[f] - gd, w[vs] - gd, w[out] - gd, w[f] + 12.0 - gd];
        for j in 0..4 { hi[j] = hi[j].max(x[j]); lo[j] = lo[j].min(x[j]); if x[j] > 100.0 { over[j] += h; } }
        gmin = gmin.min(gd); gmax = gmax.max(gd); fmin = fmin.min(w[f]); fmax = fmax.max(w[f]); if let Some(i) = ina { um = um.max(w[i]); }
        let tr = o("trace", 0.0); if tr > 0.0 && y >= next { next = y + tr * 1e-6; println!("  {:8.2} us  VIN_F {:7.2}  VIN {:6.2}  U1 ground {gd:7.2} | IN {:6.1} VS {:6.1} OUT {:6.1}", y * 1e6, w[f], w[v], x[0], x[1], x[2]); }
    }
    println!("VIN_F {fmin:.1} to {fmax:.1} V, U1's ground {gmin:.1} to {gmax:.1} V | to U1's ground: {}{} | {}", (0..if reversed || run == "cut" { 3 } else { 4 }).map(|j| format!("{} {:.1} to {:.1} V{}", names[j], lo[j], hi[j], if over[j] > 0.0 { format!(" (over 100 V for {:.1} us{})", over[j] * 1e6, if over[j] > span - t0 - 60e-6 { ", still" } else { "" }) } else { String::new() })).collect::<Vec<_>>().join(", "), if ina.is_some() { format!(" | U3's pins at most {um:.1} V, limit 85") } else { String::new() }, if hi.iter().take(3).any(|x| *x > 100.0) || lo.iter().take(3).any(|x| *x < -0.35) || um > 85.0 { "FAIL" } else { "ok" });
}
