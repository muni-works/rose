//! nerv's fast trip as drawn (c8b4ec79), one copy, every part of it: shunt with its own inductance, supply hanging 5 V below the shunt, threshold, filter, comparator, strike driver, strike transistor, and the latch path to U2.
//! Values are typed in from nerv.loon. Predicted. The shunt current and the pack side's voltage are given: a straight rise of rate= A/us from i0= A, and a fall within fall= us once both gates are empty (breaker_a: 226 A in about 0.1 us). VIN falls from vin= to vlow= while the current rises.
//! By rule: the comparator (delay tpd= ns, offset vos= mV on top of the threshold, output 40 ohm), the latches (logic delays), U2 (toff= us from its enable pin to the pull-down).
//! old=1: the latch path of c8b4ec79 (47k, both latches through diodes, C185 to empty). Without it 7106946e: copy 1 pulls STOP_CLR (C11 behind 470 ohm) with Q74 and L2_CLR with Q92, copy 2 only L2_CLR, 10k at every gate, L2_CLR held up by U51 through 2.2k.
//! tshort=1 with test=1: the test pulse ends the moment both pads are empty, as the current of a real short does.
//! cg= pF at the strike transistor's gate: less of it makes the strike shorter. pn2=0: only one PNP per pad.
//! kpn= gain of the latch transistor BSS123W, vtn= its threshold, c2= nF at STOP2_CLR.
//! copy=1 pulls STOP_BOTH (both latches), copy=2 only STOP2_CLR with its 470 nF. stop= the stop input is ideal. test=1: no short, the test transistor pulls the measuring input down instead.
//! Not modelled: LM4040/LM4050 start-up, how the comparator behaves with an input outside its supply, coupling between traces.
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::power::{ClampModel, PowerDevice, SwitchModel};
use vcad_ecad_sim::circuit::{BjtModel, Circuit, CircuitEnv, Device, MosfetModel, Polarity};

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into())).expect("key=value")).collect();
    for k in a.keys() { assert!(["copy", "rate", "i0", "vin", "vlow", "fall", "lsh", "tj", "tpd", "vos", "toff", "test", "span", "h", "trace", "rin", "vtn", "cb", "thr", "kpn", "c2", "old", "cg", "pn2", "tshort"].contains(&k.as_str()), "unknown option {k}"); }
    let o = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap());
    let old = o("old", 0.0) > 0.0; let (copy, tj, vin) = (o("copy", 1.0), o("tj", 25.0), o("vin", 58.1)); let test = o("test", 0.0) > 0.0;
    let mut k = Circuit::new(); let mut nm: Vec<(usize, f64)> = vec![];
    let r = |k: &mut Circuit, p: usize, n: usize, r: f64| k.add(Device::Resistor { p, n, r }); let mut caps: Vec<(usize, f64)> = vec![];
    let schottky = ClampModel { v_br: 100.0, i_test: 1e-4, r_br: 100.0, v_f0: 0.28, r_f: 2.0 }; let zen = |v: f64, r: f64| ClampModel { v_br: v, i_test: 1e-3, r_br: r, v_f0: 0.7, r_f: 1.0 };
    let dio = |k: &mut Circuit, a: usize, c: usize, m: ClampModel| k.add(Device::Power(PowerDevice::Clamp { a, k: c, model: m }));
    let [hi, sl, sn, p, n, rf, th, ip, inn, out, bc, b, c, sg, d, lg, stop, nr] = std::array::from_fn(|_| k.node());
    let src = k.add(Device::VSource { p: hi, n: 0, v: vin });
    // Shunt: hi is its pack side, sn its far tap.
    let lsh = o("lsh", 1.0).max(0.01) * 1e-9; k.add(Device::Inductor { p: hi, n: sl, l: lsh }); r(&mut k, sl, sn, 1e-3); r(&mut k, hi, sl, 5.0); let load = k.add(Device::ISource { p: 0, n: sn, i: o("i0", 0.0) });
    // Supply 5 V below.
    r(&mut k, hi, p, 10.0); r(&mut k, n, nr, 6.8e3); r(&mut k, nr, 0, 6.8e3); caps.push((k.add(Device::Capacitor { p, n, c: 0.5e-6 }), 5.0)); caps.push((k.add(Device::Capacitor { p, n, c: 100e-9 }), 5.0));
    dio(&mut k, n, p, ClampModel { v_br: 5.0, i_test: 1e-3, r_br: 0.5, v_f0: 0.7, r_f: 0.5 }); dio(&mut k, n, p, zen(5.9, 25.0));
    dio(&mut k, rf, hi, ClampModel { v_br: 2.5, i_test: 2e-4, r_br: 0.5, v_f0: 0.7, r_f: 0.5 }); r(&mut k, rf, n, 3.3e3); r(&mut k, hi, th, 499.0); r(&mut k, th, rf, 8060.0); caps.push((k.add(Device::Capacitor { p: hi, n: th, c: 100e-12 }), 0.1457));
    r(&mut k, sn, ip, 1000.0); caps.push((k.add(Device::Capacitor { p: hi, n: ip, c: 300e-12 }), 0.0)); r(&mut k, ip, inn, o("rin", 1.0) * 1e3); caps.push((k.add(Device::Capacitor { p: inn, n, c: 2e-12 }), 5.0));
    let esd = ClampModel { v_br: 60.0, i_test: 1e-3, r_br: 1.0, v_f0: 0.6, r_f: 10.0 }; let (dp, dn) = (dio(&mut k, inn, p, esd), dio(&mut k, n, inn, esd));
    // Comparator output: 40 ohm to the upper or lower supply.
    let sw = |on| SwitchModel { r_on_25: 40.0, alpha: 0.0, t_j: 25.0, r_off: 1e8, diode: ClampModel::rectifier(1e6, 1.0), on };
    let hs = k.add(Device::Power(PowerDevice::Switch { d: p, s: out, model: sw(true) })); let ls = k.add(Device::Power(PowerDevice::Switch { d: out, s: n, model: sw(false) }));
    r(&mut k, out, bc, 330.0); caps.push((k.add(Device::Capacitor { p: bc, n: b, c: o("cb", 100.0) * 1e-9 }), 0.0)); dio(&mut k, b, hi, schottky); r(&mut k, b, hi, 10e3);
    k.add(Device::Bjt { c, b, e: hi, model: BjtModel { is: 2e-15 * ((tj - 25.0) / 12.0).exp(), beta_f: if tj < 0.0 { 40.0 } else { 80.0 }, beta_r: 2.0, polarity: Polarity::P } }); caps.push((k.add(Device::Capacitor { p: c, n: b, c: 6e-12 }), -vin)); caps.push((k.add(Device::Capacitor { p: b, n: hi, c: 60e-12 }), 0.0));
    r(&mut k, c, sg, 680.0); dio(&mut k, 0, sg, zen(15.0, 15.0)); r(&mut k, sg, 0, 4700.0); caps.push((k.add(Device::Capacitor { p: sg, n: 0, c: o("cg", 345.0) * 1e-12 }), 0.0));
    k.add(Device::Mosfet { d, g: sg, s: 0, model: MosfetModel { kp: 14.0, vt0: (if test { 4.0 } else { 3.5 }) - 5e-3 * (tj - 25.0), lambda: 0.0, polarity: Polarity::N } }); caps.push((k.add(Device::Capacitor { p: d, n: sg, c: 20e-12 }), vin)); caps.push((k.add(Device::Capacitor { p: d, n: 0, c: 60e-12 }), vin));
    // Two gate pads: 12 nF and the 15 V Zener to the breaker's source, which sits on the pack side while it is on. U2 holds them up through 100 ohm.
    let s = k.node(); r(&mut k, hi, s, 1e-3); let bst = k.node(); k.add(Device::VSource { p: bst, n: s, v: 12.0 }); let g = k.node(); let up = r(&mut k, bst, g, 111.0); let ss = SwitchModel { r_on_25: 11.0, ..sw(false) }; let pd = k.add(Device::Power(PowerDevice::Switch { d: g, s, model: ss })); let mut pads = vec![];
    for _ in 0..2 { let (q, x) = (k.node(), k.node()); r(&mut k, q, x, 20.0); dio(&mut k, x, d, ClampModel { v_br: 200.0, i_test: 1e-5, r_br: 100.0, v_f0: 0.6, r_f: 0.3 }); let y = k.node(); r(&mut k, g, y, 2.35); dio(&mut k, y, q, ClampModel { r_f: 2.0, ..schottky }); caps.push((k.add(Device::Capacitor { p: q, n: s, c: 12e-9 }), 12.0)); dio(&mut k, s, q, ClampModel { v_br: 15.0, i_test: 5e-3, r_br: 3.0, v_f0: 0.7, r_f: 0.1 }); r(&mut k, y, s, 1e6);
        for _ in 0..if old || o("pn2", 1.0) == 0.0 { 1 } else { 2 } { let (cc, bb) = (k.node(), k.node()); r(&mut k, cc, s, 10.0); r(&mut k, bb, y, 100.0); caps.push((k.add(Device::Capacitor { p: q, n: bb, c: 25e-12 }), 0.0)); k.add(Device::Bjt { c: cc, b: bb, e: q, model: BjtModel { is: 2e-14 * ((tj - 25.0) / 12.0).exp(), beta_f: 100.0, beta_r: 4.0, polarity: Polarity::P } }); } pads.push(q); }
    // Latch: BSS123W through 47k; highest threshold unless vtn=.
    let vtn = o("vtn", 2.0) - 3e-3 * (tj - 25.0); r(&mut k, sg, lg, if old { 47e3 } else { 10e3 }); caps.push((k.add(Device::Capacitor { p: lg, n: 0, c: if old { 50e-12 } else { 60e-12 } }), 0.0)); let v33 = k.node(); k.add(Device::VSource { p: v33, n: 0, v: 3.3 });
    k.add(Device::Mosfet { d: stop, g: lg, s: 0, model: MosfetModel { kp: o("kpn", 0.05), vt0: vtn, lambda: 0.0, polarity: Polarity::N } }); caps.push((k.add(Device::Capacitor { p: stop, n: 0, c: 60e-12 }), 3.3));
    let (l1, l2) = (k.node(), k.node()); r(&mut k, v33, l1, 100e3); let cx = k.node(); r(&mut k, l1, cx, 470.0); caps.push((k.add(Device::Capacitor { p: cx, n: 0, c: 47e-6 }), 3.3)); if old { r(&mut k, v33, l2, 10e3); caps.push((k.add(Device::Capacitor { p: l2, n: 0, c: o("c2", 470.0) * 1e-9 }), 3.3)); } else { r(&mut k, v33, l2, 2.25e3); r(&mut k, l2, 0, 100e3); caps.push((k.add(Device::Capacitor { p: l2, n: 0, c: 30e-12 }), 3.2)); } caps.push((k.add(Device::Capacitor { p: l1, n: 0, c: 50e-12 }), 3.3));
    if copy > 1.5 { r(&mut k, stop, l2, 0.01); } else if old { dio(&mut k, l1, stop, schottky); dio(&mut k, l2, stop, schottky); } else { r(&mut k, stop, l1, 0.01); let q = k.node(); r(&mut k, sg, q, 10e3); caps.push((k.add(Device::Capacitor { p: q, n: 0, c: 60e-12 }), 0.0));
        k.add(Device::Mosfet { d: l2, g: q, s: 0, model: MosfetModel { kp: o("kpn", 0.05), vt0: vtn, lambda: 0.0, polarity: Polarity::N } }); }
    // STOP_KILL: 100k up, Q6/Q52 behind 10k and 60 pF; port enables hang on it with 200 pF.
    let (kq, kk, en, enp) = (k.node(), k.node(), k.node(), k.node()); let kd = k.node(); let kdrv = k.add(Device::VSource { p: kd, n: 0, v: 0.0 }); r(&mut k, kd, kq, 10e3); caps.push((k.add(Device::Capacitor { p: kq, n: 0, c: 60e-12 }), 0.0));
    r(&mut k, v33, kk, 100e3); caps.push((k.add(Device::Capacitor { p: kk, n: 0, c: 200e-12 }), 3.3)); k.add(Device::Mosfet { d: kk, g: kq, s: 0, model: MosfetModel { kp: 0.3, vt0: 1.4 - 3e-3 * (tj - 25.0), lambda: 0.0, polarity: Polarity::N } });
    r(&mut k, hi, en, 469e3); r(&mut k, en, 0, 20e3); dio(&mut k, en, kk, ClampModel { v_br: 200.0, i_test: 1e-5, r_br: 100.0, v_f0: 0.55, r_f: 1.0 }); r(&mut k, en, enp, 47e3); let v_en = vin * 20.0 / 489.0; caps.push((k.add(Device::Capacitor { p: enp, n: 0, c: 15e-12 }), v_en)); caps.push((k.add(Device::Capacitor { p: en, n: 0, c: 30e-12 }), v_en));
    // Test: 499 and a diode pull IP towards TK, which the test transistor pulls down through 47k from 2.2k.
    let (ta, tk, td) = (k.node(), k.node(), k.node()); r(&mut k, ta, tk, 499.0); dio(&mut k, ip, ta, ClampModel { v_br: 200.0, i_test: 1e-5, r_br: 100.0, v_f0: 0.6, r_f: 1.0 }); r(&mut k, hi, tk, 2200.0); r(&mut k, tk, td, 47e3); let ts = r(&mut k, td, 0, 1e9);
    nm.push((sg, 0.0));
    let h = o("h", 2.0) * 1e-9; let mut e = CircuitEnv::new(k, h); e.set_newton_tolerance(1e-5); for (c, v) in caps { e.precharge(c, v); }
    for _ in 0..(20e-6 / h) as usize { e.step(); }
    if test { e.set_value(ts, 10.0); e.mark_discontinuity(); }
    let (rate, i0, vlow, tf) = (o("rate", 60.0), o("i0", 0.0), o("vlow", 21.0), o("fall", 0.1)); let lim = o("thr", 0.1457) + o("vos", 0.0) * 1e-3; let i_trip = lim * 1000.0;
    let (mut t, mut low, mut f, mut fx, mut ideal) = (0.0f64, false, i0, i0, None::<f64>); let mut flip = None::<(f64, bool)>; let mut at: BTreeMap<&str, f64> = BTreeMap::new(); let mut on = (f64::NAN, 0.0f64); let (mut ipos, mut ineg, mut vpn, mut vpnl, mut over) = (0.0f64, 0.0f64, 0.0f64, 9e9f64, 0.0f64); let mut empty = None::<(f64, f64)>; let mut nx = 0.0; let mut again = false; let mut lowest = [9e9f64; 2]; let mut peak = 0.0f64; let mut gmin = 0.0f64; let mut held = [0.0f64; 2]; let mut freed = false; let _ = &nm;
    while t < o("span", 60.0) * 1e-6 {
        let i = if test { i0 } else if let Some((te, ie)) = empty { (ie * (1.0 - (t - te) / (tf * 1e-6))).max(0.0) } else { i0 + rate * t * 1e6 };
        peak = peak.max(i); e.set_value(load, i); if !test { let frac = ((i - i0) / (rate * 3.7)).clamp(0.0, 1.0); if empty.is_none() { e.set_value(src, vin + (vlow - vin) * frac); } else { let x = ((t - empty.unwrap().0) / 1e-6).min(1.0); let v0 = vin + (vlow - vin) * ((peak - i0) / (rate * 3.7)).clamp(0.0, 1.0); e.set_value(src, v0 + (80.0 - v0) * x); } }
        f += (i - f) * h / (0.3e-6 + h); if f > i_trip && ideal.is_none() { ideal = Some(t); } fx = fx.max(i);
        let ob = match e.try_step() { Ok(x) => x, Err(x) => { println!("FAIL: the solver gave up at {:.2} us: {x}", t * 1e6); std::process::exit(1) } }; t += h; let (v, c) = (&ob.node_voltages, &ob.device_currents);
        let lat = [v[l1], v[l2]]; for j in 0..2 { lowest[j] = lowest[j].min(lat[j]); } let want = v[inn] < v[th] - o("vos", 0.0) * 1e-3; if want != low && flip.is_none() { flip = Some((t + o("tpd", 55.0) * 1e-9, want)); at.entry("filter at the threshold").or_insert(t); }
        if let Some((x, w)) = flip { if t >= x { flip = None; low = w; e.set_value(hs, !w as u8 as f64); e.set_value(ls, w as u8 as f64); e.mark_discontinuity(); if w { at.entry("comparator low").or_insert(t); } else { again = true; } } }
        if v[d] < 10.0 { at.entry("strike drain low").or_insert(t); if on.0.is_nan() { on.0 = t; } on.1 = t; }
        for (j, &q) in pads.iter().enumerate() { if v[q] - v[s] < 10.0 { at.entry(if j == 0 { "gate falling (10 V)" } else { "gate 2 falling" }).or_insert(t); } if v[q] - v[s] < 2.0 { at.entry(if j == 0 { "gate empty (2 V)" } else { "gate 2 empty" }).or_insert(t); } } gmin = gmin.min(v[pads[0]] - v[s]);
        if empty.is_none() && pads.iter().all(|&q| v[q] - v[s] < 2.5) && !test { empty = Some((t, i)); }
        if test && !freed && o("tshort", 0.0) > 0.0 && pads.iter().all(|&q| v[q] - v[s] < 2.5) { freed = true; e.set_value(ts, 1e9); e.mark_discontinuity(); }
        ipos = ipos.max(c[dp]); ineg = ineg.max(c[dn]); vpn = vpn.max(v[p] - v[n]); vpnl = vpnl.min(v[p] - v[n]); over = over.max(v[inn] - v[p]);
        // Latch 1: preset below 0.9 V, 10 ns. Latch 2: Schmitt gate 0.8 V lowest falling threshold, 10 ns more.
        for (j, x, y) in [(0, "latch 1", 0.9), (1, "latch 2", 0.8)] { if lat[j] < y && (j == 1 || copy < 1.5) { held[j] += h; if !at.contains_key(x) { at.insert(x, t); } if !at.contains_key("latch set") { at.insert("latch set", t); e.set_value(kdrv, 3.3); e.mark_discontinuity(); } } }
        if v[kk] < 1.0 { at.entry("STOP_KILL low (1 V)").or_insert(t); } if v[enp] < 1.09 { if !at.contains_key("U2 enable low") { at.insert("U2 enable low", t); } }
        if at.get("U2 enable low").is_some_and(|x| t > x + o("toff", 6.0) * 1e-6) && !at.contains_key("U2 pulls down") { at.insert("U2 pulls down", t); e.set_value(up, 1e9); e.set_value(pd, 1.0); e.mark_discontinuity(); }
        let tr = o("trace", 0.0); if tr > 0.0 && t >= nx { nx = t + tr * 1e-6; println!("  {:7.3} us I {i:6.1} IP {:7.3} IN {:7.3} TH {:7.3} P-N {:.2} B {:6.2} SG {:5.1} D {:5.1} G-S {:5.1} stop {:.2} kill {:.2} en {:.2}", t * 1e6, v[ip] - v[hi], v[inn] - v[hi], v[th] - v[hi], v[p] - v[n], v[b] - v[hi], v[sg], v[d], v[pads[0]] - v[s], v[stop], v[kk], v[enp]); }
    }
    let us = |x: Option<&f64>| x.map_or("never".into(), |x| format!("{:.2}", x * 1e6)); let g = |k: &str| us(at.get(k)); let base = ideal.unwrap_or(0.0);
    let gap = |k: &str| at.get(k).map_or("never".into(), |x| format!("{:.2}", (x - base) * 1e6));
    println!("latch 1 {} us, input {:.2} V (needs 0.9), low for {:.2} us; latch 2 {} us, {:.2} V (needs 0.8), low for {:.2} us | times us: filter {} comparator {} strike {} gates falling {} / {} empty {} / {} | after the plain 0.3 us filter: gates falling {} | strike lasts {:.1} us | latch {} STOP_KILL {} U2 enable {} U2 opens {} | from strike to U2 {:.1} us | comparator pin current +{:.2} / -{:.2} mA, {over:.2} V above its supply | P to N {vpnl:.2}..{vpn:.2} V | shunt peak {peak:.0} A{}", g("latch 1"), lowest[0], held[0] * 1e6, g("latch 2"), lowest[1], held[1] * 1e6, g("filter at the threshold"), g("comparator low"), g("strike drain low"), g("gate falling (10 V)"), g("gate 2 falling"), g("gate empty (2 V)"), g("gate 2 empty"), gap("gate falling (10 V)"), (on.1 - on.0) * 1e6, g("latch set"), g("STOP_KILL low (1 V)"), g("U2 enable low"), g("U2 pulls down"), at.get("U2 pulls down").map_or(f64::NAN, |x| (x - at.get("strike drain low").copied().unwrap_or(f64::NAN)) * 1e6), ipos * 1e3, ineg * 1e3, if again { " | comparator went high again" } else { "" });
}
