//! brake board, one channel: a hard short at the resistor's pads (run=short), or normal switching into the resistor (run=normal, does the short-circuit trip act by mistake?).
//! Values from electronics/brake/brake.loon at 7ff6347f, typed in by hand. Predicted, nothing measured.
//! Bus capacitors (4x 470 uF with wires, four strings of ceramics behind 0.15 ohm) - X - pads - coil lc= - Y - shunt with lsh= - ground. Two FSV20100V from Y's drain back to the bus, lfw= nH in that whole return path.
//! The trip as drawn: 1k and 1.5 nF at the shunt, comparator at thr= mV with delay dcmp= us (assumed, not the maker's curve), 40 ohm output, 2N7002 at Y's gate, which works against Y's own comparator (40 + 10 ohm) until its shutdown acts after dsd= us.
//! x= ohm: X as a plain resistor. x=0: X as a P-channel FET that lets about xsat= A through at 10 V on its gate (typical curve only).
//! i0= A flow before the short (0 = Y switches on into it). Not modelled: Y's own current limit (it only helps), heating of Y, coil loss, coil field in the sense wires (use lsh= for it).
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice};
use vcad_ecad_sim::circuit::{Circuit, CircuitEnv, Device, MosfetModel, Polarity};

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into())).expect("key=value")).collect();
    let known = ["run", "lc", "lfw", "lsh", "x", "xsat", "vin", "thr", "tau", "dcmp", "dsd", "rq", "i0", "r", "h", "trace", "lw", "esr", "ls", "cb", "lp", "tj", "vt", "span"];
    for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let n = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse::<f64>().unwrap()); let short = a.get("run").is_none_or(|x| x == "short");
    let (v0, tj, i0) = (n("vin", 56.0), n("tj", 25.0), if short { n("i0", 0.0) } else { 0.0 }); let mut k = Circuit::new(); let mut pre = vec![];
    let (bus, p, rd, d, sh, gate, cs) = (k.node(), k.node(), k.node(), k.node(), k.node(), k.node(), k.node());
    for _ in 0..4 { let (x, y) = (k.node(), k.node()); k.add(Device::Inductor { p: bus, n: x, l: n("lw", 20.0) * 1e-9 }); k.add(Device::Resistor { p: x, n: y, r: n("esr", 0.023) }); pre.push((k.add(Device::Capacitor { p: y, n: 0, c: 560e-6 }), v0)); }
    { let (x, y) = (k.node(), k.node()); k.add(Device::Inductor { p: bus, n: x, l: n("ls", 5.0) * 1e-9 / 4.0 }); k.add(Device::Resistor { p: x, n: y, r: 0.0395 }); pre.push((k.add(Device::Capacitor { p: y, n: 0, c: n("cb", 10.0) * 1e-6 }), v0)); }
    // X, fully on from the start.
    let xr = n("x", 0.02);
    if xr > 0.0 { k.add(Device::Resistor { p: bus, n: p, r: xr }); } else { let (g, y) = (k.node(), k.node()); k.add(Device::VSource { p: bus, n: g, v: 10.0 }); k.add(Device::Resistor { p: bus, n: y, r: 0.015 });
        k.add(Device::Mosfet { d: p, g, s: y, model: MosfetModel { kp: 2.0 * n("xsat", 100.0) / 49.0, vt0: 3.0, lambda: 0.0, polarity: Polarity::P } }); }
    // The pads: the resistor, and beside it the short.
    let x = k.node(); let load = k.add(Device::Resistor { p, n: x, r: if short && i0 == 0.0 { 1e-3 } else if short { v0 / i0 } else { n("r", 2.12) } }); k.add(Device::Inductor { p: x, n: rd, l: n("lp", 5.0) * 1e-9 });
    let lc = k.add(Device::Inductor { p: rd, n: d, l: n("lc", 0.2) * 1e-6 }); k.add(Device::Resistor { p: rd, n: d, r: 1e4 });
    // Y and the shunt: 0.5 nH for the source leads, then 2 mohm with lsh=, tapped at its own ends.
    let (s, z) = (k.node(), k.node()); k.add(Device::Inductor { p: s, n: sh, l: 0.5e-9 }); let shunt = k.add(Device::Resistor { p: sh, n: z, r: 2e-3 }); k.add(Device::Inductor { p: z, n: 0, l: n("lsh", 3.0) * 1e-9 });
    let ch = k.add(Device::Mosfet { d, g: gate, s, model: MosfetModel { kp: 200.0, vt0: n("vt", 2.6) - 5e-3 * (tj - 25.0), lambda: 0.0, polarity: Polarity::N } });
    let av = k.add(Device::Power(PowerDevice::Clamp { a: s, k: d, model: ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.02, v_f0: 0.7, r_f: 3e-3 } }));
    pre.push((k.add(Device::Capacitor { p: gate, n: s, c: 4.8e-9 }), 0.0)); pre.push((k.add(Device::Power(PowerDevice::Mlcc { p: d, n: gate, model: MlccModel { c0: 6e-10, c_inf: 2e-11, v_half: 8.0 } })), v0)); pre.push((k.add(Device::Power(PowerDevice::Mlcc { p: d, n: s, model: MlccModel { c0: 3e-9, c_inf: 6e-10, v_half: 12.0 } })), v0));
    // Return path of the coil's current: two Schottky diodes in series, each with its own capacitance.
    let (e1, f, q) = (k.node(), k.node(), k.node()); k.add(Device::Inductor { p: d, n: e1, l: n("lfw", 10.0) * 1e-9 }); let fd = k.add(Device::Power(PowerDevice::Clamp { a: e1, k: f, model: ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.1, v_f0: 0.45, r_f: 0.013 } })); k.add(Device::Power(PowerDevice::Clamp { a: f, k: q, model: ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.1, v_f0: 0.45, r_f: 0.013 } })); k.add(Device::Resistor { p: q, n: bus, r: 1e-4 });
    for (u, w) in [(f, e1), (q, f)] { pre.push((k.add(Device::Power(PowerDevice::Mlcc { p: u, n: w, model: MlccModel { c0: 1.5e-9, c_inf: 1.2e-10, v_half: 8.0 } })), 0.0)); }
    // Drive of Y, the trip's filter and the 2N7002 that pulls the gate down.
    let e = k.node(); let drive = k.add(Device::VSource { p: e, n: 0, v: 0.0 }); let out = k.add(Device::Resistor { p: e, n: gate, r: 50.0 }); k.add(Device::Resistor { p: gate, n: sh, r: 1e5 });
    let tau = n("tau", 1.5) * 1e-9; k.add(Device::Resistor { p: sh, n: cs, r: 1e3 }); pre.push((k.add(Device::Capacitor { p: cs, n: 0, c: tau }), 0.0));
    let (qg, qe) = (k.node(), k.node()); let qd = k.add(Device::VSource { p: qe, n: 0, v: 0.0 }); k.add(Device::Resistor { p: qe, n: qg, r: 40.0 }); pre.push((k.add(Device::Capacitor { p: qg, n: 0, c: 60e-12 }), 0.0));
    k.add(Device::Mosfet { d: gate, g: qg, s: 0, model: MosfetModel { kp: 1.0 / (n("rq", 5.0) * 10.0), vt0: 2.0, lambda: 0.0, polarity: Polarity::N } });
    let h = n("h", 1.0) * 1e-9; let mut fq = [0.0f64; 5]; let mut eon = 0.0f64; let mut c = CircuitEnv::new(k, h); c.set_newton_tolerance(1e-5); for (x, v) in pre { c.precharge(x, v); }
    let (thr, dcmp, dsd) = (n("thr", 86.0) * 1e-3, n("dcmp", 0.35) * 1e-6, n("dsd", 1.0) * 1e-6); let settle = 5e-6; let at = settle + if i0 > 0.0 { 15e-6 } else { 0.0 };
    let (mut over, mut hit, mut shut, mut hi, mut came) = (None::<f64>, None::<f64>, false, false, i0 == 0.0); let (mut iy, mut il, mut vd, mut ia, mut ea, mut ey, mut fm, mut ifd, mut vb, mut gone, mut pwm) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0, 0.0, 0.0f64, 0.0f64, 0.0f64, None::<f64>, 0u32);
    let (mut t, mut nx, every) = (0.0, 0.0, n("trace", 0.0) * 1e-6); let end = settle + n("span", if short { 25.0 } else { 60.0 }) * 1e-6;
    while t < end {
        let mut mark = false;
        if short { if !hi && t >= settle { hi = true; c.set_value(drive, 12.1); mark = true; } if !came && t >= at { came = true; c.set_value(load, 1e-3); mark = true; } }
        // Normal switching: Y on and off every 10 us.
        else { let w = t >= settle && ((t - settle) / 10e-6) as u64 % 2 == 0; if w != hi && !shut { hi = w; pwm += w as u32; c.set_value(drive, if w { 12.1 } else { 0.0 }); mark = true; } }
        if hit.is_some_and(|x: f64| t >= x + dsd) && !shut { shut = true; c.set_value(drive, 0.0); mark = true; }
        if over.is_some_and(|x: f64| t >= x + dcmp) && hit.is_none() { hit = Some(t); c.set_value(qd, 12.0); mark = true; }
        if mark { c.mark_discontinuity(); }
        let o = match c.try_step() { Ok(o) => o, Err(x) => { println!("FAIL: the solver gave up at {:.2} us: {x}", t * 1e6); std::process::exit(1) } }; t += h; let (v, i) = (&o.node_voltages, &o.device_currents);
        if t < settle - 1e-7 { continue }
        if over.is_none() && v[cs] > thr { over = Some(t); } fm = fm.max(v[cs]); let _ = i[shunt]; let y = i[ch] - i[av]; iy = iy.max(y); il = il.max(i[lc]); vd = vd.max(v[d] - v[s]); ia = ia.max(-i[av]); let w = (v[d] - v[s]).max(0.0); ea += (-i[av]).max(0.0) * w * h; { let q = i[fd]; for (x, l) in fq.iter_mut().zip([270.0, 200.0, 100.0, 50.0, 10.0]) { if q > l { *x += h; } } eon += y.max(0.0) * w * h; } if hit.is_some() { ey += y.max(0.0) * w * h; } ifd = ifd.max(i[fd]); vb = vb.max(v[bus]); let _ = out;
        if hit.is_some() && gone.is_none() && y < 1.0 { gone = Some(t); }
        if every > 0.0 && t >= nx && t > at - 1e-7 { nx = t + every; println!("  {:7.3} us  Y {y:6.1} A  coil {:6.1}  VDS {:5.1}  gate-source {:5.2}  filter {:5.1} mV  bus {:5.1}", (t - at) * 1e6, i[lc], v[d] - v[s], v[gate] - v[s], v[cs] * 1e3, v[bus]); }
    }
    let us = |x: Option<f64>| x.map_or("never".into(), |x| format!("{:.2} us", (x - at) * 1e6));
    println!("Y at most {iy:.0} A | coil {il:.0} A | VDS {vd:.1} V, avalanche {ia:.0} A {:.2} mJ | Y's energy while opening {:.2} mJ | diodes {ifd:.0} A | bus {vb:.1} V | filter {:.1} mV of {:.0} | over {} gate pulled {} Y open {}{}", ea * 1e3, ey * 1e3, fm * 1e3, thr * 1e3, us(over), us(hit), us(gone), if short { format!(" | diodes over 270 / 200 / 100 / 50 / 10 A for {} us", fq.map(|x| format!("{:.2}", x * 1e6)).join(" / ")) } else { format!(" | {pwm} switchings, Y {:.0} uJ each", eon * 1e6 / pwm.max(1) as f64) });
}
