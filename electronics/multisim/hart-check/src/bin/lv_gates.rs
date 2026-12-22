//! hart-bms-lv in the millisecond range: the two gate checks (U9 for Q2, U10 for Q1), the heartbeat, Q15 and the AFE's gate supply. Everything is predicted, nothing measured.
//! run=fail: a gate drive stands still at v= V over its source (what=q1|q2). run=quiet: ev=step|motor|sag|charger, nothing may switch off. run=on: switching on with both quiet pins. run=beat: the heartbeat stops.
//! Not modelled: the AFE's own trips, precharge, the firmware, fuses, U8 and the 3.3 V supply, leakage across the board.
#[path = "../loon.rs"]
mod loon;
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::board::{Board, BoardBuilder};
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice};
use vcad_ecad_sim::circuit::{BjtModel, Device, MosfetModel, Polarity};

/// A comparator of U9 or U10: sees its input below `at` for `wait`, then its output is low (or, turned round, open).
struct Cmp { net: &'static str, at: f64, back: f64, wait: f64, since: Option<f64>, low: bool }
impl Cmp { fn step(&mut self, v: f64, t: f64) -> bool { if self.low { if v > self.back { self.low = false; self.since = None } } else if v < self.at { if t >= *self.since.get_or_insert(t) + self.wait { self.low = true } } else { self.since = None } self.low } }

fn put(b: &mut Board, id: usize, x: f64) { if b.env().value(id) != Some(x) { b.env().set_value(id, x); b.env().mark_discontinuity(); } }

/// A step the solver can't take is tried again in fifths.
fn walk(b: &mut Board, h: f64) -> Result<(), String> { if let Err(e) = b.step(h) { if h < 1e-11 { return Err(e.to_string()) } for _ in 0..5 { walk(b, h / 5.0)?; } } Ok(()) }

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|x| { let (k, v) = x.split_once('=').expect("name=value"); (k.into(), v.into()) }).collect();
    let known = ["loon", "run", "what", "v", "ev", "pack", "rcell", "load", "to", "lead", "tj", "zt", "tol", "foff", "pump", "vf", "rdrv", "vthq", "rate", "trace", "span", "h", "set", "arm", "crise", "gap", "feed", "uvlo"];
    for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let n = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap());
    let (parts, odd) = loon::read_all(&std::fs::read_to_string(&a["loon"]).unwrap()); assert!(odd.is_empty(), "netlist: {odd:?}");
    let run = a.get("run").map_or("fail", |s| s.as_str()); let ev = a.get("ev").map_or("step", |s| s.as_str());
    assert!(["fail", "quiet", "on", "beat"].contains(&run) && ["step", "motor", "sag", "charger"].contains(&ev));
    let set: BTreeMap<String, f64> = a.get("set").map_or(BTreeMap::new(), |t| t.split(',').map(|x| { let (k, v) = x.split_once(':').unwrap(); (k.into(), v.parse().unwrap()) }).collect());
    let part = |r: &str| parts.iter().find(|p| p.refdes == r).unwrap_or_else(|| panic!("{r} is not in the netlist"));
    for k in set.keys() { part(k); }
    // tol: 1 = everything that makes the checks and Q15 late at its worst, -1 = early, 0 = nominal. zt: the same for the voltage at which a gate counts as high enough (1 = needs the most).
    let (tol, zt, tj) = (n("tol", 0.0), n("zt", 0.0), n("tj", 25.0));
    let at = |r: &str, k: &str| -> String { let x = part(r).pins[k].clone(); if x == "B_NEG" { "GND".into() } else { x } };
    let mut b = BoardBuilder::new(&[], vec![], "GND").unwrap();
    macro_rules! r { ($a:expr, $c:expr, $v:expr) => {{ let (x, y) = (b.net($a), b.net($c)); b.add(Device::Resistor { p: x, n: y, r: $v }) }}; }
    macro_rules! c { ($a:expr, $c:expr, $v:expr) => {{ let (x, y) = (b.net($a), b.net($c)); b.add(Device::Capacitor { p: x, n: y, c: $v }) }}; }
    macro_rules! d { ($a:expr, $k:expr, $m:expr) => {{ let (x, y) = (b.net($a), b.net($k)); b.add(Device::Power(PowerDevice::Clamp { a: x, k: y, model: $m })) }}; }
    let val = |r: &str| set.get(r).copied().unwrap_or_else(|| loon::number(&part(r).value).unwrap());
    // Resistors and capacitors as drawn. Timing capacitors +-10 % and resistors +-1 % in the direction of tol.
    let late = ["C75", "C76", "C67", "R72", "R82"];
    for x in ["R11", "R16", "R17", "R18", "R19", "R60", "R72", "R82", "R73", "R74", "R75", "R76", "R77", "R78", "R79", "R84", "R83", "R86", "R87", "R90", "R88", "R91", "R92", "R93", "R89", "R94", "R20", "R21"] { let t = if late.contains(&x) { 1.0 + 0.01 * tol } else { 1.0 }; r!(&at(x, "1"), &at(x, "2"), val(x) * t); }
    for x in ["C9", "C10", "C67", "C68", "C71", "C72", "C73", "C74", "C75", "C76", "C77", "C78", "C17"] { let t = if late.contains(&x) { 1.0 + 0.1 * tol } else { 1.0 }; c!(&at(x, "1"), &at(x, "2"), val(x) * t * if x == "C17" { 0.6 } else { 1.0 }); }
    r!("AFE_PACK", "GND", 1e6); r!("AFE_LD", "GND", 1e6);
    // Cells and their path.
    let (pack, rc) = (n("pack", 9.9), n("rcell", 86.0) * 1e-3); { let k = b.net("#cells"); b.add(Device::VSource { p: k, n: 0, v: pack }); }
    let rcell = r!("#cells", "#c1", rc); { let (x, y) = (b.net("#c1"), b.net("B_PROT")); b.add(Device::Inductor { p: x, n: y, l: 0.2e-6 }); } d!("GND", "B_PROT", ClampModel::tvs(18.5, 1e-3, 24.4, 60.0));
    // Q1 and Q2, BSC007N04LS6 (fit of the short-circuit model): threshold 1.6 to 2.1 V, kp 715.
    let vth = n("vthq", 2.1) - 4e-3 * (tj - 25.0); let mut fets = vec![];
    for q in ["Q1", "Q2"] { assert!(part(q).value.contains("BSC007N04LS6")); let (g, s, dr) = (at(q, "4"), at(q, "1"), at(q, "5")); let (gi, sn, dn) = (b.net(&g), b.net(&s), b.net(&dr));
        let ch = b.add(Device::Mosfet { d: dn, g: gi, s: sn, model: MosfetModel { kp: 715.0, vt0: vth, lambda: 0.0, polarity: Polarity::N } });
        let body = b.add(Device::Power(PowerDevice::Clamp { a: sn, k: dn, model: ClampModel { v_br: 43.0, i_test: 1e-3, r_br: 0.02, v_f0: 0.70 - 1.5e-3 * (tj - 25.0), r_f: 1e-3 } }));
        c!(&g, &s, 6450e-12); b.add(Device::Power(PowerDevice::Mlcc { p: dn, n: gi, model: MlccModel { c0: 1500e-12, c_inf: 50e-12, v_half: 2.5 } })); c!(&dr, &s, 2000e-12); fets.push((ch, body, s, dr, g)); }
    // The discharge gate stage: D19, Q12, D20.
    d!(&at("D19", "2"), &at("D19", "1"), ClampModel::rectifier(0.55, 1.0)); { let (k, e, cc) = (b.net(&at("Q12", "1")), b.net(&at("Q12", "2")), b.net(&at("Q12", "3"))); b.add(Device::Bjt { c: cc, b: k, e, model: BjtModel { is: 1e-13, beta_f: 80.0, beta_r: 2.0, polarity: Polarity::P } }); }
    d!(&at("D20", "2"), &at("D20", "1"), ClampModel { v_br: 16.0, i_test: 5e-3, r_br: 10.0, v_f0: 0.7, r_f: 1.0 });
    // Small diodes: D3 Schottky; D30 to D32 towards SUP_N; D36 and D37 pump the heartbeat; D40 and D42 the quiet pins.
    for x in ["D3", "D36"] { d!(&at(x, "2"), &at(x, "1"), ClampModel::rectifier(0.22, 2.0)); } for x in ["D30", "D31", "D32", "D37"] { d!(&at(x, "2"), &at(x, "1"), ClampModel::rectifier(0.55, 2.0)); }
    for x in ["D40", "D42"] { d!(&at(x, "1"), &at(x, "3"), ClampModel::rectifier(0.55, 2.0)); d!(&at(x, "3"), &at(x, "2"), ClampModel::rectifier(0.55, 2.0)); }
    // Zener and P-FET of each check at about 7 uA: BZT52C3V0S 0.9 to 2.4 V there (assumed: at most 10 uA at 1 V, 2.8 to 3.2 V at 5 mA); ZXMP10A13F 2 to 4 V at 250 uA, 0.25 V less at 7 uA.
    let (vz, vp) = (1.65 + 0.75 * zt, 2.75 + 1.0 * zt - 4e-3 * (tj - 25.0));
    for (z, q) in [("D39", "Q19"), ("D41", "Q20")] { assert!(part(z).value.contains("BZT52C3V0") && part(q).value.contains("ZXMP10A13F"));
        d!(&at(z, "2"), &at(z, "1"), ClampModel { v_br: vz, i_test: 7e-6, r_br: 1000.0, v_f0: 0.7, r_f: 1.0 });
        let (g, s, dn) = (b.net(&at(q, "1")), b.net(&at(q, "2")), b.net(&at(q, "3"))); b.add(Device::Mosfet { d: dn, g, s, model: MosfetModel { kp: 0.3, vt0: -vp, lambda: 0.0, polarity: Polarity::P } }); d!(&at(q, "3"), &at(q, "2"), ClampModel::rectifier(0.6, 1.0)); c!(&at(q, "1"), &at(q, "2"), 140e-12); }
    // Q15 BSS123L 0.8 to 2.0 V, Q17 holds it on.
    { let (g, s, dn) = (b.net(&at("Q15", "1")), b.net(&at("Q15", "2")), b.net(&at("Q15", "3"))); b.add(Device::Mosfet { d: dn, g, s, model: MosfetModel { kp: 0.2, vt0: 1.4 + 0.6 * tol - 2.7e-3 * (tj - 25.0), lambda: 0.0, polarity: Polarity::N } }); c!(&at("Q15", "3"), "GND", 20e-12); }
    { let (k, e, cc) = (b.net(&at("Q17", "1")), b.net(&at("Q17", "2")), b.net(&at("Q17", "3"))); b.add(Device::Bjt { c: cc, b: k, e, model: BjtModel { is: 1e-14, beta_f: 60.0, beta_r: 2.0, polarity: Polarity::P } }); }
    r!("+3V3", &at("Q15", "3"), 1e8); { let k = b.net("+3V3"); b.add(Device::VSource { p: k, n: 0, v: 3.3 }); }
    // U9 and U10: open drains of 50 Ohm; thresholds 0.387 to 0.400 V falling, 0.404 V at most rising; 18 us, slowest counted as 54.
    let (thr, wait) = (0.3935 - 0.0065 * tol, if tol > 0.0 { 54e-6 } else { 18e-6 });
    let hd = at("U9", "1"); assert!(hd == at("U10", "1") && at("U9", "4") == hd && at("U9", "6") == "SUP_G"); let (o9, o10, og) = (r!(&hd, "GND", 1e9), r!(&hd, "GND", 1e9), r!("SUP_G", "GND", 1e9));
    let mut cm = [Cmp { net: "GOK_IN", at: thr, back: thr + 0.004, wait, since: None, low: false }, Cmp { net: "COK_IN", at: thr, back: thr + 0.004, wait, since: None, low: false }, Cmp { net: "SUP_HD", at: thr, back: thr + 0.004, wait, since: None, low: false }];
    // The AFE's gate supply: vf= V over its BAT, at most pump= uA. 43 uA is what fills 470 nF + 2 x 10 nF to 90 % in TI's longest start-up time, 100 ms. Drivers 2.6 k, from TI's rise time (21 us into 20 nF); off: 1 k to BAT, 45 Ohm to LD.
    let (pmax, vf) = (n("pump", 43.0) * 1e-6, n("vf", if pack < 8.0 { 8.0 } else { 10.0 })); let (pa, pz) = { let (x, y) = (b.net("AFE_CP1"), b.net("AFE_BAT")); (b.add(Device::ISource { p: x, n: 0, i: 0.0 }), b.add(Device::ISource { p: y, n: 0, i: 0.0 })) };
    // Emptied, a charge pump falls back to its supply through its own diodes (assumed, TI doesn't draw it; feed=0 leaves that out).
    if n("feed", 1.0) > 0.0 { d!("AFE_BAT", "AFE_CP1", ClampModel::rectifier(0.6, 50.0)); }
    let rd = n("rdrv", 2600.0); let on = run != "on"; let (con, coff) = (r!("AFE_CP1", "AFE_CHG", if on { rd } else { 1e9 }), r!("AFE_CHG", "AFE_BAT", if on { 1e9 } else { 1e3 })); let (don, doff) = (r!("AFE_CP1", "AFE_DSG", if on { rd } else { 1e9 }), r!("AFE_DSG", "AFE_LD", if on { 1e9 } else { 45.0 }));
    // The fault: that driver replaced by v= over the FET's own source, 100 Ohm.
    let what = a.get("what").map_or("q1", |s| s.as_str()); let (fs, fp) = if what == "q1" { ("B_PROT", "AFE_CHG") } else { ("VBAT_OUT", "AFE_DSG") }; { let (x, y) = (b.net("#f"), b.net(fs)); b.add(Device::VSource { p: x, n: y, v: n("v", 0.0) }); } let flt = r!("#f", fp, 1e9);
    // Pins of the processor, load, charger.
    let mut pin = |k: &str| { let m = format!("#{k}"); let x = b.net(&m); let id = b.add(Device::VSource { p: x, n: 0, v: 0.0 }); let y = b.net(k); b.add(Device::Resistor { p: x, n: y, r: 50.0 }); id };
    let (hb, ga, ca) = (pin("HEARTBEAT"), pin("GATE_ARM"), pin("CHG_ARM"));
    { let (x, y) = (b.net("VBAT_OUT"), b.net("#l")); b.add(Device::Inductor { p: x, n: y, l: n("lead", 0.5) * 1e-6 }); } c!("#l", "GND", 10e-6); let il = { let x = b.net("#l"); b.add(Device::ISource { p: x, n: 0, i: 0.0 }) }; d!("GND", "#l", ClampModel::rectifier(0.7, 1e-3)); d!("GND", "VBAT_OUT", ClampModel::tvs(16.7, 1e-3, 24.4, 24.6));
    let ich = { let x = b.net("VBAT_OUT"); b.add(Device::ISource { p: x, n: 0, i: 0.0 }) };
    let mut b = b.build(1e-9); let (bat, out) = (pack - 0.25, if run == "on" { pack - 0.5 } else { pack });
    let g = if on { bat + vf } else { bat }; let go = if on { g } else { out };
    b.precharge(&[("#cells", pack), ("#c1", pack), ("B_PROT", pack), ("FET_MID", pack), ("VBAT_OUT", out), ("#l", out), ("AFE_PACK", out), ("AFE_LD", out), ("AFE_BAT_R", bat), ("AFE_BAT", bat), ("AFE_CP1", bat + vf), ("AFE_CHG", g), ("CHG_G", if on { g } else { pack }), ("SUP_CD", g), ("AFE_DSG", go), ("DSG_DRV", go), ("SUP_DD", go), ("DSG_GB", if on { go - 0.5 } else { out }), ("DSG_G", if on { go - 0.5 } else { out }), ("SUP_VDD", pack), ("SUP_PB", pack), ("SUP_PBD", pack), ("SUP_N", g), ("SUP_H", 2.0), ("SUP_HD", 0.8), ("SUP_TV", pack * 0.9), ("GOK_IN", if on { 0.9 } else { 1.0 }), ("COK_IN", if on { 0.9 } else { 1.0 }), ("GOK_D", if on { go - 2.0 } else { 0.0 }), ("COK_D", if on { g - 2.0 } else { 0.0 }), ("GOK_R", if on { (go - 2.0) * 0.54 } else { 0.0 }), ("COK_R", if on { (g - 2.0) * 0.54 } else { 0.0 }), ("+3V3", 3.3)]);
    // SUP_N is precharged low enough not to matter: it follows the gates through D30 and D31.
    let (load, to, rate) = (n("load", 2.0), n("to", 8.6), n("rate", 500.0)); let h0 = n("h", 1.0) * 1e-6; let settle = if on { 60e-3 } else { 30e-3 }; let span = n("span", if run == "beat" { 900.0 } else { 80.0 }) * 1e-3; let gap = n("gap", 1.0) * 1e-3;
    let rcurve = [1e-4, 1e-3, 1e-2, 1e-1, 1.0, 10.0].map(|t: f64| (7.0 * t.sqrt(), t)); let mut hot = [[0.0f64; 6]; 2]; let mut peak = [0.0f64; 2]; let mut pw = [0.0f64; 2]; let mut e = [0.0f64; 2];
    let (mut t, mut nx, every) = (-settle, 0.0, n("trace", 0.0) * 1e-3); let (mut lowg, mut lowc, mut lowh, mut lows) = (9.0f64, 9.0f64, 9.0f64, 99.0f64); let mut lowv = 99.0f64; let mut gmin = [99.0f64; 2]; let (mut chk, mut q15, mut off, mut dead) = (None::<f64>, None::<f64>, [None::<f64>; 2], None::<f64>); let mut before = [0.0; 2]; let mut gaveup = false; let mut cmp_was = [false; 3];
    let ids = |k: usize| fets[k].clone();
    while t < span {
        let ev_on = t >= 0.0; let fine = h0.min(1e-6);
        let h = if t < -2e-3 { 2e-6 } else { fine };
        // The heartbeat turns over once per pass, 500 rising edges a second at rate= 500.
        let beat = run != "beat" || t < 0.0; if beat { put(&mut b, hb, if ((t + 10.0) * rate * 2.0) as u64 % 2 == 0 { 3.3 } else { 0.0 }); }
        // Quiet pins while switching on: a rising edge every gap= ms, high for 10 us (arm=0: never), the last one 1 ms after both gates were told to go on.
        if run == "on" { let last = n("arm", 1.0) > 0.0 && t < 1e-3 + n("crise", 0.0) * 1e-3; let x = if last && ((t + 10.0) % gap) < 100e-6 { 3.3 } else { 0.0 }; put(&mut b, ga, x); put(&mut b, ca, x);
            if ev_on { put(&mut b, con, rd); put(&mut b, coff, 1e9); put(&mut b, don, rd); put(&mut b, doff, 1e9); } }
        if run == "fail" && ev_on { put(&mut b, if what == "q1" { con } else { don }, 1e9); put(&mut b, flt, 100.0); }
        let vl = b.volts("#l").unwrap(); if ev_on && vl < n("uvlo", 0.0) { gaveup = true } let fold = if gaveup { 0.0 } else { (vl / 1.0).clamp(0.0, 1.0) };
        let want = if run != "quiet" || !ev_on { load } else { match ev { "step" => to, "motor" => load + (to - load) * (t / 1e-3).min(1.0) * if t < 20e-3 { 1.0 } else { 0.3 }, _ => load } };
        b.env().set_value(il, -want * fold); if run == "quiet" && ev == "sag" && ev_on { put(&mut b, rcell, 0.4); } if run == "quiet" && ev == "charger" && ev_on { let x = (load + 0.7) * ((11.05 - b.volts("VBAT_OUT").unwrap()) / 0.05).clamp(0.0, 1.0); put(&mut b, ich, x); }
        { let up = b.volts("AFE_CP1").unwrap() - b.volts("AFE_BAT").unwrap(); let i = pmax * ((vf - up) / 0.05).clamp(0.0, 1.0); b.env().set_value(pa, i); b.env().set_value(pz, -2.0 * i); }
        if let Err(x) = walk(&mut b, h) { println!("FAIL: the solver gave up at {:.3} ms: {x}", t * 1e3); std::process::exit(1) } t += h;
        let v = |k: &str| b.volts(k).unwrap(); let x: Vec<bool> = cm.iter_mut().map(|c| { let y = b.volts(c.net).unwrap(); c.step(y, t) }).collect();
        let (gin, cin, hin) = (v("GOK_IN"), v("COK_IN"), v("SUP_HD")); let sup = v("SUP_G"); let (cp, suph) = (v("AFE_CP1") - v("AFE_BAT"), v("SUP_H")); let (vb, vo) = (v("B_PROT"), v("VBAT_OUT")); let gs = [v("CHG_G") - vb, v("DSG_GB") - vo]; let mid = v("FET_MID"); let n15 = v("SUP_N");
        for k in 0..3 { if x[k] != cmp_was[k] { if every > 0.0 && t > -1e-3 { println!("   {:.3} ms {} {}", t * 1e3, cm[k].net, if x[k] { "too low" } else { "enough" }); } } } cmp_was = [x[0], x[1], x[2]];
        put(&mut b, o9, if x[0] { 50.0 } else { 1e9 }); put(&mut b, o10, if x[1] { 50.0 } else { 1e9 }); put(&mut b, og, if x[2] { 1e9 } else { 50.0 });
        if !ev_on { before = gs; }
        if ev_on { let cur = b.env().observe().device_currents;
            for k in 0..2 { let f = ids(k); let vds = if k == 0 { vb - mid } else { mid - vo }; let i = if k == 0 { -(cur[f.0]) + cur[f.1] } else { cur[f.0] - cur[f.1] }; let w = (vds * i).max(0.0); pw[k] = pw[k].max(if t > 0.2e-3 { w } else { 0.0 }); e[k] += w * h; let mut z = 0.0; for (s, (rr, tau)) in hot[k].iter_mut().zip(rcurve) { *s += h * (w * rr - *s) / tau; z += *s; } peak[k] = peak[k].max(z);
                if gs[k] < 1.0 { off[k].get_or_insert(t); } gmin[k] = gmin[k].min(gs[k]);
                if k == 1 && i < 0.02 * want { dead.get_or_insert(t); } else if k == 1 { dead = None } }
            lowg = lowg.min(gin); lowc = lowc.min(cin); lowh = lowh.min(hin); lows = lows.min(n15); lowv = lowv.min(vo); if x[0] || x[1] { chk.get_or_insert(t); } if sup > 1.0 && n15 < 1.0 { q15.get_or_insert(t); } }
        if every > 0.0 && t >= nx && t > -1e-3 { nx = t + every; println!("   {:8.3} ms  B+ {vb:5.2} mid {mid:5.2} out {vo:5.2}  gates {:5.2} {:5.2}  pump {:5.2}  GOK {gin:.3} COK {cin:.3} SUP_H {:.2} HD {hin:.3} SUP_G {sup:.2} SUP_N {n15:.2}", t * 1e3, gs[0], gs[1], cp, suph); }
        if run == "fail" && dead.is_some_and(|d| t > d + 5e-3) { break }
    }
    let ms = |x: Option<f64>| x.map_or("never".into(), |t| format!("{:.2} ms", t * 1e3));
    println!("before: gates {:.2} and {:.2} V | check acts {} Q15 on {} | gates off Q1 {} Q2 {} | current gone {} | Q1 {:.1} W +{:.0} C, Q2 {:.1} W +{:.0} C | lowest GOK {lowg:.3} COK {lowc:.3} SUP_HD {lowh:.3} V, SUP_N {lows:.2} V, gates {:.2} {:.2} V, output {lowv:.2} V", before[0], before[1], ms(chk), ms(q15), ms(off[0]), ms(off[1]), ms(dead), pw[0], peak[0], pw[1], peak[1], gmin[0], gmin[1]);
}
