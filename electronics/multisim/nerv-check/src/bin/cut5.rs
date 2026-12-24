//! nerv's 5 V supply and its cut-off U58, values from the netlist, chip behaviour from TI's sheets (LM5164, TPS25947 SLVSFC9C). Predicted.
//! run=short: U5's upper switch shorted. run=fb: U5's feedback lost. run=up: power-up. run=drop: the load drops from i0 to i1.
//! Not modelled: what the fuse does as it opens (arc), U28's own behaviour (a plain 37 mOhm), the 3.3 V converter's dynamics.
#[path = "../../../hart-check/src/loon.rs"]
mod loon;
use loon::{number, pin, Part};
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice, SatInductor};
use vcad_ecad_sim::circuit::{BjtModel, Circuit, CircuitEnv, Device, Polarity};

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into())).expect("key=value")).collect();
    let known = ["loon", "run", "vin", "ls", "lsat", "isat", "ru5", "rf", "i2t", "craw", "cbk", "tov", "ov", "ft", "vbr", "i0", "i1", "span", "step", "trace", "ref", "ipk", "ten", "ron", "ss", "ovf", "l", "vref", "rs58", "rawf", "bkf", "ocp", "toc", "fivef"];
    for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let o = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap()); let run = a.get("run").map_or("short", |s| s.as_str());
    let (parts, odd) = loon::read_all(&std::fs::read_to_string(&a["loon"]).unwrap()); assert!(odd.is_empty(), "netlist: {odd:?}");
    let part = |r: &str| -> &Part { parts.iter().find(|p| p.refdes == r).unwrap_or_else(|| panic!("{r} is not in the netlist")) };
    let val = |r: &str| number(&part(r).value).unwrap_or_else(|| panic!("{r}: no value")); let at = |r: &str, n: &str| pin(&parts, r, n);
    for (r, x) in [("U58", "TPS259470A"), ("U5", "LM5164"), ("D86", "SMBJ12A"), ("D107", "BZT52C6V8"), ("Q56", "MMBT5551"), ("L1", "SRN6045TA-470M"), ("F3", "1A")] { assert!(part(r).value.contains(x), "{r} is {}, the model is for {x}", part(r).value); }
    assert!(at("U58", "5") == "+5V_RAW" && at("U58", "6") == "+5V_BK" && at("U28", "3") == "+5V_BK" && at("U28", "7") == "+5V");

    let mut k = Circuit::new(); let mut ids: BTreeMap<String, usize> = BTreeMap::new(); ids.insert("GND".into(), 0);
    macro_rules! n { ($s:expr) => {{ let s: &str = $s; if let Some(x) = ids.get(s) { *x } else { let x = k.node(); ids.insert(s.to_string(), x); x } }}; }
    let mut pre: Vec<(usize, String, String)> = vec![];
    let vin = o("vin", 50.4); let short = run == "short"; let v5 = 5.0; let live = run != "up";
    let src = n!("#pack"); k.add(Device::VSource { p: src, n: 0, v: vin });
    let (x, y) = (n!("#pack"), n!(&at("F3", "1"))); k.add(Device::Inductor { p: x, n: y, l: o("ls", 0.5) * 1e-6 });
    let (x, y) = (n!(&at("F3", "1")), n!(&at("F3", "2"))); let fuse = k.add(Device::Resistor { p: x, n: y, r: o("rf", 0.15) });
    let (x, y) = (n!(&at("R200", "1")), n!(&at("R200", "2"))); k.add(Device::Resistor { p: x, n: y, r: val("R200") });
    let (x, y) = (n!(&at("FB1", "1")), n!("#fb")); k.add(Device::Inductor { p: x, n: y, l: 0.3e-6 }); let z = n!(&at("FB1", "2")); k.add(Device::Resistor { p: y, n: z, r: 0.03 });
    let mut mlcc = |k: &mut Circuit, ids: &BTreeMap<String, usize>, net: &str, c: f64, v: f64, end: f64| { let m = k.node(); k.add(Device::Resistor { p: ids[net], n: m, r: 2e-3 }); let i = k.add(Device::Power(PowerDevice::Mlcc { p: m, n: 0, model: MlccModel { c0: c, c_inf: c * end, v_half: v } })); pre.push((i, net.into(), "GND".into())); };
    for m in ["+5V_RAW", "+5V_BK", "+5V", "BK1_SW"] { n!(m); }
    let on = |net: &str| parts.iter().filter(|p| p.refdes.starts_with('C') && p.pins.len() == 2 && p.pins.values().any(|x| x == net) && p.pins.values().any(|x| x == "GND")).filter_map(|p| number(&p.value)).filter(|x| *x > 0.5e-6).sum::<f64>();
    // 25 V 0805: 22 uF is about 13 at 5 V, 4 at 15 V. 10 V 0805: 10 to 11 at 5 V.
    mlcc(&mut k, &ids, "VIN_BUCK", on("VIN_BUCK"), 45.0, 0.15); for (net, key, share, half) in [("+5V_RAW", "rawf", o("craw", 1.0), 6.0), ("+5V_BK", "bkf", o("cbk", 1.0), 4.5), ("+5V", "fivef", o("cbk", 1.0), 4.5)] { if a.contains_key(key) { mlcc(&mut k, &ids, net, o(key, 0.0) * 1e-6, 1e6, 1.0) } else { mlcc(&mut k, &ids, net, on(net) * share, half, 0.08) } }
    println!("  from the netlist: +5V_RAW {:.0} uF, +5V_BK {:.0} uF, +5V {:.0} uF before voltage loss", on("+5V_RAW") * 1e6, on("+5V_BK") * 1e6, on("+5V") * 1e6);
    // U5 and L1.
    let (vb, sw, raw) = (n!("VIN_BUCK"), n!(&at("U5", "8")), n!("+5V_RAW")); let u5 = k.add(Device::Resistor { p: vb, n: sw, r: 1e8 }); k.add(Device::Power(PowerDevice::Clamp { a: 0, k: sw, model: ClampModel { v_br: 110.0, i_test: 1e-3, r_br: 1.0, v_f0: 0.75, r_f: 0.1 } }));
    let l = val("L1").max(47e-6) * o("l", 1.0); let dc = n!("#l1"); let coil = k.add(Device::Power(PowerDevice::SatInductor { p: sw, n: dc, model: SatInductor::from_isat(l, o("isat", 2.0), 0.3, o("lsat", 5.0) * 1e-6) })); k.add(Device::Resistor { p: dc, n: raw, r: 0.2 });
    let feed = k.add(Device::ISource { p: raw, n: 0, i: 0.0 }); let draw = k.add(Device::ISource { p: 0, n: vb, i: 0.0 }); // U5 working: L1's current is worked out in the loop
    // D86, the divider, D107 and Q56.
    let vbr = o("vbr", 14.0); let d86 = k.add(Device::Power(PowerDevice::Clamp { a: 0, k: raw, model: ClampModel { r_f: 0.02, ..ClampModel::tvs(vbr, 1e-3, vbr + 5.2, 30.2) } }));
    for r in ["R292", "R293", "R294", "R295", "R297", "R298", "R20", "R21"] { let (x, y) = (n!(&at(r, "1")), n!(&at(r, "2"))); k.add(Device::Resistor { p: x, n: y, r: val(r) }); }
    let (x, y) = (n!(&at("D107", "2")), n!(&at("D107", "1"))); k.add(Device::Power(PowerDevice::Clamp { a: x, k: y, model: ClampModel { v_br: o("ref", 7.2), i_test: 5e-3, r_br: 15.0, v_f0: 0.7, r_f: 1.0 } }));
    let (bb, ee, cc) = (n!(&at("Q56", "1")), n!(&at("Q56", "2")), n!(&at("Q56", "3"))); k.add(Device::Bjt { c: cc, b: bb, e: ee, model: BjtModel { is: 1e-14, beta_f: 60.0, beta_r: 1.0, polarity: Polarity::N } });
    // U58, U28, load.
    // rs58=: a resistor between U58 and +5V_BK. rawf=, bkf=, fivef=: that many uF, already with the voltage loss, in place of the netlist's.
    let ron = o("ron", 0.0282) + o("rs58", 0.0) * 1e-3;
    let (bk, out) = (n!("+5V_BK"), n!("+5V")); let u58 = k.add(Device::Resistor { p: raw, n: bk, r: if live { ron } else { 1e8 } }); let limit = k.add(Device::ISource { p: bk, n: raw, i: 0.0 });
    k.add(Device::Resistor { p: bk, n: out, r: 0.037 }); let load = k.add(Device::ISource { p: 0, n: out, i: 0.0 });

    let h0 = o("step", 1.0) * if short { 5e-9 } else { 20e-9 }; let n_ids = ids.clone(); let mut e = CircuitEnv::new(k, h0); e.set_newton_tolerance(1e-6);
    let init = |s: &str| match s { "VIN_BUCK" => vin, "+5V_RAW" | "+5V_BK" | "+5V" => if live { v5 } else { 0.0 }, _ => 0.0 };
    for (i, x, _) in &pre { e.precharge(*i, init(x)); }
    let mut v: Vec<f64> = vec![0.0; 200]; for (s, i) in &n_ids { v[*i] = init(s); }
    let (tov, ovr, ovf) = (o("tov", 1.2) * 1e-6, o("ov", 1.223), o("ovf", 1.09)); let ft = o("ft", 1.0) > 0.0; let ilim = 1.8;
    let (mut mode, mut ov_t, mut lo_t, mut ft_t, mut tgt) = (if live { 2 } else { 0 }, 0.0f64, 0.0f64, 0.0f64, 0.0f64); let sr = 2000.0 / (val("C208") * 1e12) * 1e3; let mut quick = false;
    let (mut m_raw, mut m_bk, mut m_5, mut lo5, mut e86, mut i86, mut i2t, mut opened, mut blown, mut trips, mut il_max) = (0.0f64, 0.0f64, 0.0f64, f64::MAX, 0.0, 0.0f64, 0.0, None::<f64>, None::<f64>, 0u32, 0.0f64);
    let t0 = if short { 2e-6 } else { 0.0 }; let mut e86f = 0.0; let mut why = "";
    let (i0, i1) = (o("i0", 0.3), o("i1", 0.0)); let span = o("span", if short { 0.1 } else { 8.0 }) * 1e-3;
    // U5 as a switching model: on-time from R22, 1.25 to 1.75 A peak, soft start 1.75 to 4.75 ms, EN 1.5 / 1.4 V.
    let (r23, r24, ra, ca, cb) = (val("R23"), val("R24"), val("R84"), val("C89"), val("C90")); let ton = val("R22") / 1e3 / (vin * 2.5) * 1e-6;
    let (mut il, mut hi, mut tsw, mut x_ca, mut w_cb, mut ss, mut en_t, mut en_ok, mut vall) = (if live { i0 } else { 0.0 }, false, 1e-6, 0.0, 3.8, if live { 1.0f64 } else { 0.0 }, 0.0f64, live, false); w_cb += 0.0;
    let trace: Option<Vec<f64>> = a.get("trace").map(|t| t.split(',').map(|x| x.parse().unwrap()).collect()); let mut next = 0.0; let mut t = 0.0; let mut hit = false; let mut dropped = false;
    while t < span {
        let h = if short && t > 60e-6 { h0 * 10.0 } else { h0 }; e.set_dt(h); let g = |s: &str| v[n_ids[s]]; let (r, b, five) = (g("+5V_RAW"), g("+5V_BK"), g("+5V"));
        if short && !hit && t >= t0 { hit = true; e.set_value(u5, o("ru5", 0.1)); e.mark_discontinuity(); }
        let want = if run == "drop" && t > 2e-3 { i1 } else { i0 }; if run == "drop" && t > 2e-3 && !dropped { dropped = true; e.mark_discontinuity(); }
        e.set_value(load, if five > 1.0 { want } else { 0.0 });
        if !short {
            let en = g("BK1_EN"); let good = if en_ok { en > 1.4 } else { en > 1.5 }; en_t = if good != en_ok { en_t + h } else { 0.0 }; if en_t > o("ten", 5.0) * 1e-6 { en_ok = good; en_t = 0.0; if !good { ss = 0.0; } }
            if en_ok { ss = (ss + h / (o("ss", 3.0) * 1e-3)).min(1.0); }
            let vsw = if hi { vin } else if il > 0.0 { 0.0 } else { r };
            let lost = run == "fb"; let f = if lost { 0.0 } else { r + x_ca - w_cb }; let i = (f - r) / r23 + f / r24; w_cb += if lost { 0.0 } else { i / cb * h }; x_ca += (vsw - r - x_ca) / (ra * ca) * h;
            tsw += h; let peak = o("ipk", 1.75); let vref = o("vref", 1.2) * ss;
            if hi { if tsw >= ton || il >= peak { vall = il >= peak; hi = false; tsw = 0.0; } } else if en_ok && tsw > 0.15e-6 && f < vref && !(vall && il > 1.2) { hi = true; vall = false; tsw = 0.0; }
            if !en_ok { hi = false; }
            il = (il + (if hi { vin - 0.725 * il } else { -0.33 * il } - r - 0.2 * il) / l * h).max(0.0); il_max = il_max.max(il); e.set_value(feed, il); e.set_value(draw, if hi { il } else { 0.0 });
        }
        // U58.
        let (ov, en) = (g("U58_OV"), g("U58_EN")); let iu = (r - b) / ron;
        ov_t = if ov > ovr { ov_t + h } else { 0.0 }; lo_t = if ov < ovf { lo_t + h } else { 0.0 };
        if mode > 0 && ov_t >= tov { mode = 0; quick = true; trips += 1; opened.get_or_insert(t); if why.is_empty() { why = "over-voltage"; } e.set_value(u58, 1e8); e.set_value(limit, 0.0); e.mark_discontinuity(); }
        ft_t = if mode == 2 && iu > o("ocp", 2.0 * ilim * 1.115) { ft_t + h } else { 0.0 }; if ft && ft_t > o("toc", 0.5) * 1e-6 { mode = 1; quick = true; tgt = 0.0; if why.is_empty() { why = "over-current"; } opened.get_or_insert(t); e.set_value(u58, 1e8); e.mark_discontinuity(); }
        if mode == 0 && en > 1.2 && lo_t > if quick { 90e-6 } else { 200e-6 } { mode = 1; tgt = b; }
        if mode == 1 { tgt = if quick { r } else { (tgt + sr * h).min(r) }; if r - b < 0.03 { mode = 2; e.set_value(u58, ron); e.set_value(limit, 0.0); e.mark_discontinuity(); } else { let c = ((tgt - b) * 40.0 + if quick { ilim } else { 0.0 }).clamp(0.0, ilim); e.set_value(limit, c); } }
        let ob = e.step(); if !ob.converged { println!("  FAIL: the solver gave up at {:.2} us", t * 1e6); std::process::exit(1) }
        t += h; v[..ob.node_voltages.len()].copy_from_slice(&ob.node_voltages); let i = &ob.device_currents; let g = |s: &str| v[n_ids[s]];
        let (r, b, five) = (g("+5V_RAW"), g("+5V_BK"), g("+5V")); if t > t0 { m_raw = m_raw.max(r); m_bk = m_bk.max(b); m_5 = m_5.max(five); if run == "drop" && t > 2e-3 { lo5 = lo5.min(five); } }
        let c86 = (-i[d86]).max(0.0); i86 = i86.max(c86); e86 += c86 * r * h; if blown.is_none() { i2t += i[fuse] * i[fuse] * h; e86f = e86; if short { il_max = il_max.max(i[coil]); } }
        if short && blown.is_none() && i2t > o("i2t", 0.15) { blown = Some(t); e.set_value(fuse, 1e6); e.mark_discontinuity(); }
        if let Some(w) = &trace { let y = (t - t0) * 1e6; if y >= w[0] && y <= w[1] && y >= next { next = y.max(w[0]) + w[2]; println!("  {y:9.2} us  L1 {:6.2} A  RAW {r:6.3}  BK {b:6.3}  5V {five:6.3}  OV {:5.3} EN {:5.3} BK1_EN {:5.2}  U58 {}  D86 {c86:5.1} A  fuse {:5.1} A", if short { i[coil] } else { il }, g("U58_OV"), g("U58_EN"), g("BK1_EN"), ["off", "limit", "on"][mode as usize], i[fuse]); } }
    }
    let us = |x: Option<f64>| x.map_or("never".into(), |x| format!("{:.2} us", (x - t0) * 1e6));
    println!("  = behind U58 {m_bk:.3} V, +5V {m_5:.3}, RAW {m_raw:.2} | U58 first opens {} {why}, over-voltage trips {trips}, at the end {} | L1 {il_max:.1} A | D86 {i86:.1} A {:.0} mJ (until the fuse {:.0}) | fuse opens {} after {i2t:.3} A2s{}", us(opened), ["off", "limiting", "on"][mode as usize], e86 * 1e3, e86f * 1e3, us(blown), if run == "drop" { format!(" | lowest +5V after the drop {lo5:.3}") } else { String::new() });
}
