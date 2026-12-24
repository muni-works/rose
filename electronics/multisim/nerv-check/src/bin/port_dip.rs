//! A dead short behind one nerv port: how far and how long does VBUS48 fall, and does the tripped port's own chip lose its supply (and so its latched trip)?
//! nerv `cc9e3c3a`: TPS48111 supply pin straight on the port's feed, 2.2 uF there, 2 mOhm, instant trip 38.9 to 50.1 A, at most 1.6 us later the chip pulls the gates down through 10 ohm; 22 nF behind 470 ohm.
//! Bus: 47 uF aluminium (series resistance `esr`), 2x 2.2 uF, and 2.2 uF at each other feed. Everything is predicted. SLUSEE5E: supply reset falling 2.65 to 3.1 V; power cycling below it clears the latch.
//! NOT in the sheet: how short a dip still clears it. So any time under 3.1 V is reported and has to be read as "may forget".
//! collapse= A: no short; the breaker opens and that constant current empties the bus. c7=0 takes the aluminium capacitor away, extra= uF adds plain capacitance. Prints the time from each level down to 3.1 V.
//! below=1: the short sits on VBUS48 itself (l=, r=), all ports on. How far below ground do the bus and the port chip's CS- go, how long under -1 V, how steep? SMBJ58A forward: 0.8 V plus rff= ohm (3.5 V at 35 A: 0.077), lcl= nH each: D3, the port's own and nd= more behind the other ports.
//! pins=1: the port chip's pins against their limits, CS- and VS to ground (-1 V, 60 V/us) and the voltage across the shunt (0.3 V between CS+ and CS-, 100 ohm in series with CS+). The shunt has no inductance here.
//! off=1: how the port opens. SRC of the chip (-30 V to ground), drain to source of both transistors, all with lcl= nH at each clamp. With iload= A there is no short: the port is told off while that current flows through l=. rcg= ohm in series with the 22 nF, gck= V a Zener and diode from ground to the gates.
//! coil= uH between the port's clamp and the plug, rcoil= mohm; isat= A where it has lost 20 % (0: never). cplug=1 puts the port's 2.2 uF behind the coil. sch=1 adds a Schottky beside the clamp, same stray inductance.
//! fet= limb, csd19532, csd19537, bsz146: gain from gfs at its current, lowest threshold, typical on-resistance (rds= mohm each, x0.8 cold), drain-source breakdown va=. back= A: no short, the motor pushes that current in while the port opens; brk=1 gives the brake bus behind its diode, 1500 uF.
//! The port as drawn from 7106946e on: nf= 2.2 uF capacitors at the feed with lcf= nH in series with all of them, cf= share of their capacitance left; cal= uF aluminium at the output behind resr= ohm.
//! pf=1: 100 ohm and 3.4 nF at CS+, CS- and the ISCP tap, two BAV21WS from each to 1 uF at 3.3 V. The trip then looks at the filtered difference ISCP tap minus CS-. mis= %: the CS- filter is that much slower (minus: faster). one=1..3: one 6.8 nF shorted at CS+, CS-, ISCP tap. hs=1..3: that pin's 1 uF is shorted.
//! c1= uF: the breaker's input capacitor, with lpk= uH of pack cable ahead of it; lp= is then the choke. Prints how long the breaker's input stays under uv= V without a break.
//! fet=psmn2r3: Nexperia PSMN2R3-100SSE, sheet of 6 February 2023: gain and threshold from its transfer curve between 100 and 250 A, minus the 0.6 V between typical and lowest threshold; largest input capacitance. Prints the first transistor's share of the safe area:
//! the mean power of every stretch from 10 us up against fig. 3 at that length and mean voltage, interpolated between the 25 and 125 C lines at tc= C (default 125). Anything shorter counts against the 10 us line as it stands, with the highest current and voltage taken together.
//! into=1: the port is switched ON into the short that is already there, through pu= kohm (default 10).
//! cfil= nF: the filter capacitor of all three pins.
//! lsh= nH in the shunt, inside the sense taps. nbr= A: a healthy neighbour with the same parts carries that current while this port is shorted; its filtered signal and its real current are printed, and how long the signal stays over ntrip= A without a break.
//! tj= C moves the thresholds (-4 mV/C) and the clamps (0.1 %/C); rsh= mohm shunt.
//! rvs=/cvs=/dvs=1 put a resistor or a diode with a capacitor in front of the supply pin (TI recommends 100 ohm and 0.1 to 10 uF).
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice, SatInductor};
use vcad_ecad_sim::circuit::{Circuit, CircuitEnv, Device, MosfetModel, Polarity};

/// Safe-area current of PSMN2R3-100SSE, read from fig. 3 by eye: 100 V values at 10 us, 100 us, 1 ms and 10 ms; straight lines of slope -1, at most 1020 A (25 C) or 720 A (125 C).
fn soa(w: f64, v: f64, tc: f64) -> f64 {
    let at = |p: [f64; 4], top: f64| { let x = (w.max(1e-5) / 1e-5).log10().min(2.999); let j = x as usize; let f = x - j as f64; (p[j] * (p[j + 1] / p[j]).powf(f) * 100.0 / v.max(1.0)).min(top) };
    let (a, b) = (at([275.0, 62.0, 17.5, 6.8], 1020.0), at([220.0, 50.0, 13.5, 5.4], 720.0)); a + (b - a) * ((tc - 25.0) / 100.0).clamp(0.0, 1.0)
}

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into())).expect("key=value")).collect();
    let known = ["vin", "l", "r", "lp", "rp", "lb", "esr", "trip", "delay", "vt", "kp", "ciss", "rpd", "rvs", "cvs", "dvs", "cm", "load", "collapse", "below", "tj", "rsh", "off", "rcg", "iload", "gck", "ccap", "pins", "coil", "rcoil", "isat", "cplug", "rds", "va", "fet", "sch", "brk", "back", "lcm", "lcl", "rff", "nd", "c7", "extra", "step", "trace", "span", "nf", "lcf", "cf", "cal", "resr", "pf", "mis", "one", "hs", "lsh", "nbr", "ntrip", "cfil", "c1", "lpk", "uv", "pu", "into", "tc"];
    for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let o = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap()); let vin = o("vin", 50.4);
    // fet, gain, lowest threshold, Ciss nF, on-resistance mohm
    let kind = a.get("fet").map_or("limb", |s| s.as_str()); let (dkp, dvt, dci, drd) = match kind { "limb" => (170.0, 2.6, 5.0, 0.0), "csd19532" => (84.0f64.powi(2) / 34.0, 2.2, 3.7, 4.0), "csd19537" => (45.0f64.powi(2) / 20.0, 2.6, 1.29, 12.0), "psmn2r3" => (67.0, 3.7, 17.2, 1.8), "bsz146" => (36.0f64.powi(2) / 40.0, 1.1, 1.0, 12.0), _ => panic!("fet={kind}") };
    let mut k = Circuit::new(); let (s, bus, f, d, src, out, y, gb, gc, ga, gbb, vs, oth, e7) = { let mut n = || k.node(); (n(), n(), n(), n(), n(), n(), n(), n(), n(), n(), n(), n(), n(), n()) };
    let mut caps = vec![];
    // Pack, cable and closed breaker.
    let p = k.node(); k.add(Device::VSource { p: s, n: 0, v: vin }); let pack = k.add(Device::Resistor { p: s, n: p, r: o("rp", 40.0) * 1e-3 }); let vb = if o("c1", 0.0) > 0.0 { let (x, y) = (k.node(), k.node()); k.add(Device::Inductor { p, n: x, l: o("lpk", 0.3) * 1e-6 }); k.add(Device::Resistor { p, n: x, r: 50.0 }); k.add(Device::Resistor { p: x, n: y, r: 5e-3 }); caps.push((k.add(Device::Capacitor { p: y, n: 0, c: o("c1", 0.0) * 1e-6 }), vin)); x } else { p }; let p = vb; let lp = k.add(Device::Inductor { p, n: bus, l: o("lp", 1.0) * 1e-6 }); k.add(Device::Resistor { p, n: bus, r: 100.0 });
    let mlcc = |c: f64| MlccModel { c0: c, c_inf: 0.25 * c, v_half: 40.0 };
    k.add(Device::Resistor { p: bus, n: e7, r: o("esr", 0.4) }); caps.push((k.add(Device::Capacitor { p: e7, n: 0, c: 47e-6 * 0.8 * o("c7", 1.0).max(1e-4) }), vin));
    let mut ceramic = |k: &mut Circuit, n: usize, c: f64, r: f64| { let x = k.node(); k.add(Device::Resistor { p: n, n: x, r }); caps.push((k.add(Device::Power(PowerDevice::Mlcc { p: x, n: 0, model: mlcc(c) })), vin)); };
    ceramic(&mut k, bus, 4.4e-6 * 0.9, 3e-3); { let nf = o("nf", 1.0); let at = if o("lcf", 0.0) > 0.0 { let q = k.node(); k.add(Device::Inductor { p: f, n: q, l: o("lcf", 0.0) * 1e-9 }); q } else { f }; ceramic(&mut k, at, 2.2e-6 * 0.9 * nf * o("cf", 1.0), 5e-3 / nf); } ceramic(&mut k, oth, 11e-6 * 0.9, 1.5e-3); let plug = if o("coil", 0.0) > 0.0 { k.node() } else { out }; let rc = o("coil", 0.0) * 1e-6; ceramic(&mut k, if o("cplug", 0.0) > 0.0 { plug } else { out }, 2.2e-6 * 0.9, 5e-3);
    let mut rcd = 0; if rc > 0.0 { let z = k.node(); rcd = k.add(Device::Resistor { p: out, n: z, r: o("rcoil", 4.0) * 1e-3 }); if o("isat", 0.0) > 0.0 { k.add(Device::Power(PowerDevice::SatInductor { p: z, n: plug, model: SatInductor::from_isat(rc, o("isat", 0.0), 0.2, 0.3 * rc) })); } else { k.add(Device::Inductor { p: z, n: plug, l: rc }); } }
    let lb = o("lb", 20.0) * 1e-9; for (n, l) in [(f, lb), (oth, lb / 3.0)] { k.add(Device::Inductor { p: bus, n, l }); k.add(Device::Resistor { p: bus, n, r: 1.0 }); }
    // Motor drives on the other ports, seen back through their closed ports: capacitance `cm` uF behind 0.3 uH and 20 mOhm.
    if o("cm", 0.0) > 0.0 { let (x, z) = (k.node(), k.node()); k.add(Device::Resistor { p: oth, n: x, r: 0.02 }); k.add(Device::Inductor { p: x, n: z, l: o("lcm", 0.3) * 1e-6 }); caps.push((k.add(Device::Capacitor { p: z, n: 0, c: o("cm", 0.0) * 1e-6 }), vin)); }
    if o("load", 0.0) > 0.0 { k.add(Device::Resistor { p: oth, n: 0, r: vin / o("load", 0.0) }); }
    if o("extra", 0.0) > 0.0 { caps.push((k.add(Device::Capacitor { p: bus, n: 0, c: o("extra", 0.0) * 1e-6 }), vin)); }
    if o("cal", 0.0) > 0.0 { let q = k.node(); k.add(Device::Resistor { p: out, n: q, r: o("resr", 0.3) }); caps.push((k.add(Device::Capacitor { p: q, n: 0, c: o("cal", 0.0) * 1e-6 }), vin)); }
    // Sense filters: returns the three filtered pins CS+, CS-, ISCP tap.
    let sense = |k: &mut Circuit, caps: &mut Vec<(usize, f64)>, f: usize, d: usize| { let mut w = [0; 3]; for (j, at) in [f, d, f].into_iter().enumerate() { let q = k.node(); w[j] = q; k.add(Device::Resistor { p: at, n: q, r: 100.0 });
        let c = o("cfil", 3.4) * 1e-9 * if j == 1 { 1.0 + o("mis", 0.0) / 100.0 } else { 1.0 } * if o("one", 0.0) as usize == j + 1 { 2.0 } else { 1.0 }; caps.push((k.add(Device::Capacitor { p: q, n: 0, c }), vin));
        let z = k.node(); k.add(Device::Power(PowerDevice::Clamp { a: z, k: q, model: ClampModel { v_br: 400.0, i_test: 1e-5, r_br: 100.0, v_f0: 1.3 - 4e-3 * (o("tj", 25.0) - 25.0), r_f: 2.5 } })); k.add(Device::Capacitor { p: z, n: q, c: 2.5e-12 }); if o("hs", 0.0) as usize == j + 1 { k.add(Device::Resistor { p: z, n: 0, r: 0.01 }); } else { caps.push((k.add(Device::Capacitor { p: z, n: 0, c: 1e-6 }), 3.3)); } } w };
    let pf = o("pf", 0.0) > 0.0; let w = if pf { sense(&mut k, &mut caps, f, d) } else { [f, d, f] };
    // The healthy neighbour: feed, shunt, two closed transistors, output capacitors, coil, 0.3 uH of cable and a motor that draws a fixed current from cm= uF (at least 1).
    let nbr = o("nbr", 0.0); let mut near = None; if nbr > 0.0 { let (f2, m2, d2, o2, q2, g2) = (k.node(), k.node(), k.node(), k.node(), k.node(), k.node()); k.add(Device::Inductor { p: bus, n: f2, l: lb }); k.add(Device::Resistor { p: bus, n: f2, r: 1.0 });
        let mut cap = |k: &mut Circuit, n: usize, c: f64, r: f64, l: f64| { let (x, y) = (k.node(), k.node()); k.add(Device::Resistor { p: n, n: x, r }); k.add(Device::Inductor { p: x, n: y, l: l.max(0.05) * 1e-9 }); caps.push((k.add(Device::Power(PowerDevice::Mlcc { p: y, n: 0, model: mlcc(c) })), vin)); }; cap(&mut k, f2, 2e-6 * o("nf", 1.0) * o("cf", 1.0), 5e-3 / o("nf", 1.0), o("lcf", 0.5)); cap(&mut k, o2, 2e-6, 5e-3, 0.5);
        let s2 = k.add(Device::Resistor { p: f2, n: m2, r: o("rsh", 2.0) * 1e-3 }); k.add(Device::Inductor { p: m2, n: d2, l: o("lsh", 0.0).max(0.01) * 1e-9 }); k.add(Device::Resistor { p: d2, n: o2, r: 10e-3 });
        if o("cal", 0.0) > 0.0 { let q = k.node(); k.add(Device::Resistor { p: o2, n: q, r: o("resr", 0.3) }); caps.push((k.add(Device::Capacitor { p: q, n: 0, c: o("cal", 0.0) * 1e-6 }), vin)); }
        k.add(Device::Inductor { p: o2, n: q2, l: (o("coil", 0.0) + 0.3) * 1e-6 }); k.add(Device::Resistor { p: q2, n: g2, r: 10e-3 }); caps.push((k.add(Device::Capacitor { p: g2, n: 0, c: o("cm", 0.0).max(1.0) * 1e-6 }), vin)); k.add(Device::ISource { p: g2, n: 0, i: -nbr }); let u = sense(&mut k, &mut caps, f2, d2); near = Some((s2, u)); }
    let drain = k.add(Device::ISource { p: bus, n: 0, i: 0.0 });
    // The port chip's supply pin: 0.7 mA.
    let supply = o("cvs", 0.0) * 1e-6;
    if o("dvs", 0.0) > 0.0 { let x = k.node(); k.add(Device::Power(PowerDevice::Clamp { a: f, k: x, model: ClampModel { v_br: 150.0, i_test: 1e-3, r_br: 1.0, v_f0: 0.6, r_f: 0.5 } })); k.add(Device::Resistor { p: x, n: vs, r: o("rvs", 100.0).max(1.0) }); } else { k.add(Device::Resistor { p: f, n: vs, r: o("rvs", 0.01) }); }
    if supply > 0.0 { caps.push((k.add(Device::Capacitor { p: vs, n: 0, c: supply }), vin - if o("dvs", 0.0) > 0.0 { 0.6 } else { 0.07 })); }
    k.add(Device::ISource { p: 0, n: vs, i: 0.7e-3 });
    let sm = if o("lsh", 0.0) > 0.0 { let q = k.node(); k.add(Device::Inductor { p: q, n: d, l: o("lsh", 0.0) * 1e-9 }); q } else { d }; let sh = k.add(Device::Resistor { p: f, n: sm, r: o("rsh", 2.0) * 1e-3 }); let hot = 1.0 + 1e-3 * (o("tj", 25.0) - 25.0);
    let model = MosfetModel { kp: o("kp", dkp), vt0: o("vt", dvt) - 4e-3 * (o("tj", 25.0) - 25.0), lambda: 0.0, polarity: Polarity::N }; let mut ids = vec![];
    let rds = o("rds", drd) * 1e-3 * if o("tj", 25.0) < 25.0 { 0.8 } else { 1.0 };
    for (dr, g) in [(d, ga), (out, gbb)] {
        let dr = if rds > 0.0 { let q = k.node(); k.add(Device::Resistor { p: dr, n: q, r: rds }); q } else { dr };
        ids.push(k.add(Device::Mosfet { d: dr, g, s: src, model })); k.add(Device::Resistor { p: dr, n: src, r: 1e6 });
        k.add(Device::Power(PowerDevice::Clamp { a: src, k: dr, model: ClampModel { v_br: o("va", 105.0), i_test: 1e-3, r_br: 0.02, v_f0: 0.75, r_f: 2e-3 } }));
        k.add(Device::Resistor { p: gb, n: g, r: 0.8 }); caps.push((k.add(Device::Capacitor { p: g, n: src, c: o("ciss", dci) * 1e-9 }), 12.0));
        caps.push((k.add(Device::Power(PowerDevice::Mlcc { p: dr, n: g, model: MlccModel { c0: 7e-10, c_inf: 3e-11, v_half: 8.0 } })), -12.0));
        caps.push((k.add(Device::Power(PowerDevice::Mlcc { p: dr, n: src, model: MlccModel { c0: 4e-9, c_inf: 6e-10, v_half: 12.0 } })), 0.0));
    }
    k.add(Device::Resistor { p: gb, n: gc, r: o("rcg", 470.0) }); caps.push((k.add(Device::Capacitor { p: gc, n: 0, c: 22e-9 }), vin + 12.0));
    let bst = k.node(); k.add(Device::VSource { p: bst, n: src, v: 12.0 }); let up = k.add(Device::Resistor { p: bst, n: gb, r: o("pu", 10.0) * 1e3 }); let dn = k.add(Device::Resistor { p: gb, n: src, r: 1e8 });
    if o("gck", 0.0) > 0.0 { k.add(Device::Power(PowerDevice::Clamp { a: gb, k: 0, model: ClampModel { v_br: o("gck", 0.0) + 0.7, i_test: 5e-3, r_br: 1.5, v_f0: 1e6, r_f: 1.0 } })); }
    let iload = o("iload", 0.0); let below = o("below", 0.0) > 0.0; let fwd = |c: f64| ClampModel { r_f: o("rff", 0.077) / c, v_f0: 0.8, ..ClampModel::tvs(64.4 * hot, 1e-3, 93.6 * hot, 6.4 * c) };
    let mut dcl = 0; { let mut clamp = |at: usize, c: f64, r: f64| { let (q, w) = (k.node(), k.node()); k.add(Device::Resistor { p: at, n: w, r: r.max(1e-5) }); k.add(Device::Inductor { p: w, n: q, l: o("lcl", 5.0) * 1e-9 / c }); let z = k.add(Device::Power(PowerDevice::Clamp { a: 0, k: q, model: fwd(c) })); (z, w) };
      dcl = clamp(out, 1.0, 0.0).0; clamp(bus, 1.0, 0.0); let nd = o("nd", 5.0); if nd > 0.0 { clamp(oth, nd, 0.018 / nd); } }
    let mut sd = 0; if o("sch", 0.0) > 0.0 { let q = k.node(); k.add(Device::Inductor { p: out, n: q, l: o("lcl", 5.0) * 1e-9 }); sd = k.add(Device::Power(PowerDevice::Clamp { a: 0, k: q, model: ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.1, v_f0: 0.4, r_f: 4e-3 } })); }
    let back = o("back", 0.0); if o("brk", 0.0) > 0.0 { let q = k.node(); k.add(Device::Power(PowerDevice::Clamp { a: out, k: q, model: ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.1, v_f0: 0.45, r_f: 6e-3 } })); caps.push((k.add(Device::Capacitor { p: q, n: 0, c: 1.5e-3 }), vin)); k.add(Device::Resistor { p: q, n: 0, r: 1e5 }); }
    let push = k.add(Device::ISource { p: plug, n: 0, i: 0.0 });
    k.add(Device::Inductor { p: if below { bus } else { plug }, n: y, l: o("l", 0.3) * 1e-6 }); let bolt = k.add(Device::Resistor { p: y, n: 0, r: if iload > 0.0 { vin / iload } else { 1e5 } });
    let h = o("step", 1.0) * 1e-9; let mut e = CircuitEnv::new(k, h); e.set_newton_tolerance(1e-5); for (c, v) in caps { e.precharge(c, v); }
    let fall = o("collapse", 0.0);
    if fall > 0.0 {
        for _ in 0..3000 { e.step(); } e.set_value(pack, 1e7); e.set_value(drain, -fall); e.mark_discontinuity(); let _ = lp;
        let lv = [33.0, 30.0, 28.0, 25.0, 22.0, 20.0, 15.0, 10.0, 3.1]; let (mut t, mut at) = (0.0, [[None::<f64>; 9]; 2]);
        while t < o("span", 60.0) * 1e-6 {
            let ob = e.step(); if !ob.converged { println!("FAIL: the solver gave up at {:.2} us", t * 1e6); std::process::exit(1) } t += h; let v = &ob.node_voltages;
            for (j, x) in [v[bus], v[vs]].into_iter().enumerate() { for q in 0..9 { if x < lv[q] { at[j][q].get_or_insert(t); } } }
            if v[bus] < 1.5 { e.set_value(drain, 0.0); }
        }
        let bus31 = at[0][8]; let show = |x: Option<f64>| x.map_or(format!("over {} us", o("span", 60.0)), |x| format!("{:.1} us", x * 1e6));
        println!("bus at 3.1 V after {}, chip supply at 3.1 V after {} | from each bus level until the CHIP is at 3.1 V: {}", show(bus31), show(at[1][8]), (0..8).filter(|q| lv[*q] < vin).map(|q| format!("{} V {}", lv[q], match (at[0][q], at[1][8]) { (Some(a), Some(b)) => format!("{:.1} us", (b - a) * 1e6), (Some(_), None) => "longer".into(), _ => "-".into() })).collect::<Vec<_>>().join(", ")); return;
    }
    if iload > 0.0 { for _ in 0..(12.0 * o("l", 0.3) * 1e-6 * iload / vin / h) as usize + 20000 { e.step(); } }
    if back > 0.0 { e.set_value(push, back); for _ in 0..40000 { e.step(); } }
    for _ in 0..3000 { e.step(); } if nbr > 0.0 || o("c1", 0.0) > 0.0 { for _ in 0..60000 { e.step(); } } if iload == 0.0 && back == 0.0 { e.set_value(bolt, o("r", 3.0) * 1e-3); } e.mark_discontinuity();
    if o("into", 0.0) > 0.0 { e.set_value(up, 1e8); e.set_value(dn, 11.0); e.mark_discontinuity(); for _ in 0..(200e-6 / h) as usize { e.step(); } e.set_value(dn, 1e8); e.set_value(up, o("pu", 10.0) * 1e3); e.mark_discontinuity(); }
    let mut run: Vec<(f64, f64, f64)> = vec![]; let mut sw = (9e9f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64); let mut i_off = 0.0; let mut cl = (0.0f64, 0.0f64, 0.0f64, 0.0f64); let mut sl = [0.0f64; 3]; let mut old = [f64::NAN; 3]; let mut under = [0.0f64; 2]; let mut df = (0.0f64, 0.0f64); let (mut vo, mut va) = (0.0f64, 9e9f64); let mut dmin = 9e9f64;
    let (trip, delay) = (o("trip", 50.1), o("delay", 1.6) * 1e-6); let lev = [3.1, 10.0, 15.0, 18.0, 20.0, 22.0, 25.0, 28.0, 30.0, 33.0];
    // Longest unbroken time under each level: bus, then the chip's supply pin.
    let (mut now, mut longest) = ([[0.0f64; 10]; 2], [[0.0f64; 10]; 2]); let (mut lo, mut hi, mut slew) = ([1e9f64; 3], [0.0f64; 2], 0.0f64); let (mut t, mut over, mut open, mut done) = (0.0, None::<f64>, None::<f64>, None::<f64>); let (mut im, mut ip, mut next, mut last) = (0.0f64, 0.0f64, 0.0, f64::NAN);
    let mut neg = [(9e9f64, 0.0f64, 0.0f64, 0.0f64, f64::NAN); 2]; let mut pin = [(9e9f64, 0.0f64, 0.0f64, f64::NAN); 2]; let mut span = (0.0f64, 0.0f64, 0.0f64);
    let mut ud = (9e9f64, 0.0f64, 0.0f64); let mut fp = [(9e9f64, 0.0f64, 0.0f64, f64::NAN); 3]; let mut sc = (0.0f64, 0.0f64, 0.0f64); let (mut ipl, mut ito, mut icc) = (0.0f64, 0.0f64, 0.0f64); let mut nrun = 0.0f64; let mut nat = 0.0f64; let mut nb = (-9e9f64, 9e9f64, 0.0f64, 0.0f64, 0.0f64); let rs = o("rsh", 2.0) * 1e-3;
    while t < o("span", 60.0) * 1e-6 {
        let ob = e.step(); if !ob.converged { println!("FAIL: the solver gave up at {:.2} us", t * 1e6); std::process::exit(1) } t += h;
        let (v, c) = (&ob.node_voltages, &ob.device_currents); let i = c[sh]; im = im.max(i); ip = ip.max(c[lp]);
        if kind == "psmn2r3" { run.push((v[d] - v[src], c[ids[0]].max(0.0), v[ga] - v[src])); }
        ud.0 = ud.0.min(v[vb]); if v[vb] < o("uv", 27.2) { ud.1 += h; ud.2 = ud.2.max(ud.1); } else { ud.1 = 0.0; }
        let raw = i; let i = if pf { (v[w[2]] - v[w[1]]) / rs } else { i }; ito = ito.max(raw);
        for (m, &q) in fp.iter_mut().zip(&w) { let x = v[q]; m.0 = m.0.min(x); if x < -1.0 { m.1 += h; } if m.3.is_finite() && t > 5e-9 { m.2 = m.2.max(((x - m.3) / h * 1e-6).abs()); } m.3 = x; } icc = icc.max((v[f] - v[d]).abs() / if pf { 200.0 } else { 100.0 });
        if sd > 0 { let q = c[sd]; sc.0 = sc.0.max(q); if q > 1.0 { sc.1 += h; sc.2 += (0.4 * q + 4e-3 * q * q) * h; } } if rcd > 0 { ipl = ipl.max(c[rcd].abs()); }
        if let Some((s2, u)) = near { let y = v[u[2]] - v[u[1]]; if y > nb.0 { nb.0 = y; nat = t; } nb.1 = nb.1.min(y); if y > o("ntrip", o("trip", 50.1)) * rs { nrun += h; nb.2 = nb.2.max(nrun); } else { nrun = 0.0; } nb.3 = nb.3.max(c[s2]); nb.4 = nb.4.max(v[u[0]].max(v[u[1]])); }
        if i > trip || (iload + back > 0.0 && t > 1e-7) { over.get_or_insert(t); } if open.is_none() && over.is_some_and(|x| t >= x + delay) { open = Some(t); i_off = raw; e.set_value(up, 1e8); e.set_value(dn, o("rpd", 11.0)); e.mark_discontinuity(); }
        if open.is_some() && done.is_none() && c[ids[0]].abs() < 0.5 { done = Some(t); }
        for (j, x) in [v[bus], v[vs]].into_iter().enumerate() { lo[j] = lo[j].min(x); hi[j] = hi[j].max(x); for q in 0..10 { if x < lev[q] { now[j][q] += h; longest[j][q] = longest[j][q].max(now[j][q]); } else { now[j][q] = 0.0; } } }
        lo[2] = lo[2].min(v[f]); if last.is_finite() { slew = slew.max(((v[f] - last) / h * 1e-6).abs()); } last = v[f];
        { let x = v[src]; dmin = dmin.min(v[d]); sw.0 = sw.0.min(x); if x < -30.0 { sw.1 += h; } if x < -27.0 { sw.2 += h; } sw.3 = sw.3.max(v[d] - x); sw.4 = sw.4.max(v[out] - x); if open.is_some() { sw.5 += (v[d] - x).max(0.0) * c[ids[0]].max(0.0) * h; } }
        // Port clamp forward: peak, time over 10 A, charge energy. Slew of CS-, VS and SRC over every step after the first 5 ns.
        if o("off", 0.0) > 0.0 { let q = c[dcl]; cl.0 = cl.0.max(q); if q > 10.0 { cl.1 += h; } cl.2 += (0.8 * q + 0.077 * q * q).max(0.0) * if q > 0.0 { h } else { 0.0 }; cl.3 = cl.3.max(-q);
            for (j, x) in [v[d], v[vs], v[src]].into_iter().enumerate() { if old[j].is_finite() && t > 5e-9 { sl[j] = sl[j].max(((x - old[j]) / h * 1e-6).abs()); } old[j] = x; } if v[d] < -1.0 { under[0] += h; } if v[f] < -1.0 { under[1] += h; } df = (df.0.min(v[f] - v[d]), df.1.max(v[f] - v[d])); vo = vo.max(v[out]); va = va.min(v[f]); }
        if o("pins", 0.0) > 0.0 { for (m, x) in pin.iter_mut().zip([v[d], v[vs]]) { m.0 = m.0.min(x); if x < -1.0 { m.1 += h; } if m.3.is_finite() { m.2 = m.2.max(((x - m.3) / h * 1e-6).abs()); } m.3 = x; } let x = v[f] - v[d]; span = (span.0.min(x), span.1.max(x), span.2 + if x.abs() > 0.3 { h } else { 0.0 }); }
        if below { for (q, x) in [v[bus], v[d]].into_iter().enumerate() { let m = &mut neg[q]; if x < m.0 { m.0 = x; m.3 = t; } if x < -1.0 { m.1 += h; } if m.4.is_finite() { m.2 = m.2.max(((x - m.4) / h * 1e-6).abs()); } m.4 = x; } }
        let tr = o("trace", 0.0); if tr > 0.0 && t >= next { next = t + tr * 1e-6; println!("  {:7.2} us  I {i:6.1}  bus {:5.1}  feed {:5.1}  chip {:5.1}  out {:5.1}  G-S {:5.2}", t * 1e6, v[bus], v[f], v[vs], v[out], v[ga] - v[src]); }
    }
    if !run.is_empty() { let tc = o("tc", 125.0); let (mut ep, mut vs, mut worst, mut im2, mut vm) = (vec![0.0], vec![0.0], (0.0f64, 0.0, 0.0, 0.0), 0.0f64, 0.0f64);
        // Only while the transistor carries current with more than 5 V across it; closed and fully on is no load here.
        for &(v, i, _) in &run { let on = v > 5.0 && i > 0.5; if on { im2 = im2.max(i); vm = vm.max(v); } ep.push(ep.last().unwrap() + if on { v * i * h } else { 0.0 }); vs.push(vs.last().unwrap() + if on { v * v * i * h } else { 0.0 }); }
        let mut w = 1e-5; while w < run.len() as f64 * h { let n = (w / h) as usize; for a in (0..run.len() - n).step_by((n / 20).max(1)) { let q = ep[a + n] - ep[a]; if q > 1e-6 { let v = (vs[a + n] - vs[a]) / q; let s = q / w / v / soa(w, v, tc); if s > worst.0 { worst = (s, w, q / w / v, v); } } } w *= 1.15; }
        let peak = if vm > 0.0 { im2 / soa(1e-5, vm, tc) } else { 0.0 }; print!("SHARE at {tc} C: {:.3} (over {:.0} us, {:.0} A at {:.0} V); highest {im2:.0} A and {vm:.0} V together on the 10 us line {peak:.3}; {:.1} mJ | ", worst.0, worst.1 * 1e6, worst.2, worst.3, ep.last().unwrap() * 1e3); }
    if pf { let g = |m: &(f64, f64, f64, f64)| format!("lowest {:.2} V, {:.0} ns under -1 V, {:.0} V/us", m.0, m.1 * 1e9, m.2); print!("pins behind the filters: CS+ {} | CS- {} | ISCP tap {} | current CS+ to CS- at most {:.0} mA | coil {ipl:.0} A, shunt {ito:.0} A, Schottky {:.0} A {:.1} us {:.2} mJ | ", g(&fp[0]), g(&fp[1]), g(&fp[2]), icc * 1e3, sc.0, sc.1 * 1e6, sc.2 * 1e3); }
    if o("c1", 0.0) > 0.0 { print!("breaker input lowest {:.1} V, under {} V for {:.2} us at a stretch | ", ud.0, o("uv", 27.2), ud.2 * 1e6); }
    if near.is_some() { print!("NEIGHBOUR: signal {:.1}..{:.1} mV (highest {:.2} us after the short), over its trip for {:.2} us at a stretch, real current up to {:.0} A | ", nb.1 * 1e3, nb.0 * 1e3, nat * 1e6, nb.2 * 1e6, nb.3); }
    if o("off", 0.0) > 0.0 { let head = (under[0] * 1e9, under[1] * 1e9, sl, df, cl); print!("peak {im:.0} A, CS- under -1 V {:.0} ns, CS+ and ISCP lowest {va:.1} V {:.0} ns, slew CS- {:.0} VS {:.0} SRC {:.0} V/us, CS+ minus CS- {:.2}..{:.2} V, clamp forward {:.0} A {:.1} us {:.2} mJ, breakdown {:.0} A, out at most {vo:.1} V | ", head.0, head.1, head.2[0], head.2[1], head.2[2], head.3.0, head.3.1, head.4.0, head.4.1 * 1e6, head.4.2 * 1e3, head.4.3); println!("opens at {i_off:.0} A, off in {} us | SRC lowest {:.1} V, CS- lowest {:.1} V, {:.0} ns under -27, {:.0} ns under -30 | A {:.1} V, B {:.1} V | {:.2} mJ in A{}", match (open, done) { (Some(a), Some(b)) => format!("{:.2}", (b - a) * 1e6), _ => "never".into() }, sw.0, dmin, sw.2 * 1e9, sw.1 * 1e9, sw.3, sw.4, sw.5 * 1e3, if sw.0 < -27.0 || sw.3 > 90.0 { " | OVER" } else { "" }); return; }
    if o("pins", 0.0) > 0.0 { let g = |m: &(f64, f64, f64, f64)| format!("lowest {:.1} V, {:.2} us under -1 V, {:.0} V/us", m.0, m.1 * 1e6, m.2); println!("CS- {} | VS {} | CS+ minus CS- {:.2}..{:.2} V, {:.2} us over 0.3 V", g(&pin[0]), g(&pin[1]), span.0, span.1, span.2 * 1e6); return; }
    if below { println!("VBUS48 lowest {:.1} V at {:.2} us, {:.2} us in all under -1 V, {:.0} V/us | CS- lowest {:.1} V at {:.2} us, {:.2} us under -1 V, {:.0} V/us", neg[0].0, neg[0].3 * 1e6, neg[0].1 * 1e6, neg[0].2, neg[1].0, neg[1].3 * 1e6, neg[1].1 * 1e6, neg[1].2); return; }
    let us = |x: f64| x * 1e6; let row = |j: usize| lev.iter().zip(longest[j]).filter(|(_, t)| *t > 0.0).map(|(l, t)| format!("<{l}V {:.2}us", us(t))).collect::<Vec<_>>().join(" ");
    println!("peak {im:.0} A, pack {ip:.0} A, off {} us after the short | bus {:.1}..{:.1} V {} | chip supply {:.1}..{:.1} V {} | feed lowest {:.1} V, {slew:.0} V/us | {}", done.map_or("never".into(), |x| format!("{:.2}", us(x))), lo[0], hi[0], row(0), lo[1], hi[1], row(1), lo[2], if longest[1][0] > 0.0 { "MAY FORGET THE TRIP" } else { "keeps the trip" });
}
