//! `run=lv`: a short on hart-bms-lv's output, and what its AFE and charger pins see below B-.
use crate::loon::{number, Part};
use crate::{small_diode, Opt};
use vcad_ecad_sim::circuit::margin::{Rating, Recorder, Sample, SoaLine, Stress};
use vcad_ecad_sim::circuit::board::BoardBuilder;
use vcad_ecad_sim::circuit::{BjtModel, Device, DiodeModel, MosfetModel, Polarity};
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice, SwitchModel};

/// What the FET models need: threshold at 25 C (least, typical), kp, on-resistance beyond the channel, Ciss - Crss, Crss at 0 V and far out, breakdown,
/// body diode (0.72 V and slope), pulsed current, and the safe-area lines for 10 and 100 us as (V, A), read by eye.
struct Kind { name: &'static str, vth: (f64, f64), kp: f64, cgs: f64, crss: (f64, f64), coss: f64, v_br: f64, body: (f64, f64), idm: f64, tj: f64, us1: &'static [(f64, f64)], us10: &'static [(f64, f64)], us100: &'static [(f64, f64)], ms1: &'static [(f64, f64)] }
const KINDS: [(f64, Kind); 4] = [
    // Infineon sheet 2.3: 40 V, 0.62 mOhm, 300 S at 50 A, 6500/2100/51 pF at 20 V, 1524 A, 674 mJ at 50 A. Threshold and kp fitted to diagram 7; its 1.3 to 2.3 V at 250 uA moved up by 0.3.
    (7.0, Kind { name: "BSC007N04LS6", vth: (1.6, 2.1), kp: 715.0, cgs: 6450e-12, crss: (1500e-12, 50e-12), coss: 2000e-12, v_br: 43.0, body: (0.70, 1.0e-3), idm: 1524.0, tj: 175.0, us1: &[(25.0, 1524.0), (40.0, 950.0)], us10: &[(5.8, 1524.0), (28.0, 300.0), (40.0, 160.0)], us100: &[(1.8, 1300.0), (8.2, 300.0), (40.0, 13.0)], ms1: &[(0.95, 750.0), (2.4, 300.0), (40.0, 1.05)] }),
    (17578.0, Kind { name: "CSD17578Q5A", vth: (1.3, 1.7), kp: 20.0, cgs: 1110e-12, crss: (400e-12, 45e-12), coss: 100e-12, v_br: 32.0, body: (0.72, 5e-3), idm: 132.0, tj: 150.0, us1: &[], us10: &[(3.0, 132.0), (30.0, 4.0)], us100: &[(1.3, 132.0), (30.0, 1.2)], ms1: &[] }),
    // 40 V, 0.79 mOhm, 147 S at 32 A, 8770/832/424 pF at 20 V, 400 A, 328 mJ at 81 A.
    (18510.0, Kind { name: "CSD18510Q5B", vth: (1.2, 1.7), kp: 340.0, cgs: 8350e-12, crss: (2500e-12, 350e-12), coss: 400e-12, v_br: 43.0, body: (0.70, 1.2e-3), idm: 400.0, tj: 150.0, us1: &[], us10: &[(10.0, 400.0), (40.0, 100.0)], us100: &[(4.0, 400.0), (10.0, 150.0), (30.0, 55.0), (40.0, 12.0)], ms1: &[(1.8, 400.0), (10.0, 25.0), (40.0, 2.7)] }),
    // 30 V, 0.84 mOhm, 6920/769/300 pF at 15 V, 400 A, 289 mJ at 76 A.
    (17573.0, Kind { name: "CSD17573Q5B", vth: (1.1, 1.4), kp: 340.0, cgs: 6620e-12, crss: (1800e-12, 250e-12), coss: 470e-12, v_br: 32.0, body: (0.71, 1.2e-3), idm: 400.0, tj: 150.0, us1: &[], us10: &[(14.0, 400.0), (30.0, 180.0)], us100: &[(4.0, 400.0), (12.0, 130.0), (30.0, 23.0)], ms1: &[(1.2, 400.0), (6.0, 80.0), (30.0, 3.0)] }),
];
/// Straight line on log paper, held flat to the left and carried on to the right.
fn line(p: &[(f64, f64)], v: f64) -> f64 {
    if v <= p[0].0 { return p[0].1 }
    let k = p.windows(2).position(|w| v <= w[1].0).unwrap_or(p.len() - 2);
    let (a, b) = (p[k], p[k + 1]);
    a.1 * (v / a.0).powf((b.1 / a.1).ln() / (b.0 / a.0).ln())
}

/// Tries, all through set=: FET:18510, FET:17573 or FET:7 (BSC007N04LS6), both FETs, BODY:1 the same FET as a diode across the output, TVS:n SMDJ13A across the cells after the fuses, PNP:1 the pro board's gate pull-off, TAP:1 the charger on FET_MID instead of
/// VBAT_OUT, GZ:16 a zener from gate to source, NEG:1 NEG_CLAMP also on the charger's sense pins, RS:Ohm for R51 and R52, AGAIN:1 a second short 1 s later.
pub const TRIES: [&str; 20] = ["FET", "BODY", "TVS", "TV", "PNP", "TAP", "GZ", "GG", "NEG", "RS", "PF", "PA", "PB", "SK", "AGAIN", "CAP", "START", "FREE", "LOAD", "DROP"];
pub fn run(o: &Opt, parts: &[Part]) -> Result<(), String> {
    let opt = |k: &str| o.set.get(k).copied().unwrap_or(0.0);
    // The FETs' kind comes from the file; FET: only replaces it.
    let kinds = [(7.0, "BSC007N04LS6"), (17578.0, "CSD17578Q5A"), (18510.0, "CSD18510Q5B"), (17573.0, "CSD17573Q5B")];
    let is = |p: &Part, x: &str| p.value.contains(x);
    let of = |r: &str| parts.iter().find(|p| p.refdes == r).and_then(|p| kinds.iter().find(|k| is(p, k.1))).map(|k| k.0).ok_or(format!("{r}: no model for this FET, 1 limits failed"));
    let (q1, q2) = (of("Q1")?, of("Q2")?); if q1 != q2 { return Err("Q1 and Q2 differ, the model has one kind for both".into()) }
    let kind = &KINDS.iter().find(|k| k.0 == if opt("FET") > 0.0 { opt("FET") } else { q1 }).expect("FET: not known").1;
    // What the file already has can't be tried on top.
    let has = |x: &str| parts.iter().any(|p| is(p, x));
    for (k, x) in [("TVS", "SMDJ1"), ("PNP", "FMMT593"), ("GZ", "BZT52C16"), ("PF", "AO3407A")] { if opt(k) > 0.0 && has(x) { return Err(format!("{k}: the file has this part already")) } }
    let at = |p: &Part, k: &str| p.pins.get(k).cloned().unwrap_or_else(|| format!("#open {}.{k}", p.refdes));
    let mut used: Vec<String> = vec![];
    let val = |r: &str| o.set.get(r).copied().or_else(|| parts.iter().find(|p| p.refdes == r).and_then(|p| number(&p.value))).unwrap_or_else(|| panic!("{r}: no value"));
    let mut b = BoardBuilder::new(&[], vec![], "B_NEG").unwrap();
    macro_rules! n { ($x:expr) => { b.net($x) }; }
    macro_rules! r { ($a:expr, $c:expr, $v:expr) => {{ let (x, y) = (n!($a), n!($c)); b.add(Device::Resistor { p: x, n: y, r: $v }) }}; }
    macro_rules! l { ($a:expr, $c:expr, $v:expr) => {{ let (x, y) = (n!($a), n!($c)); b.add(Device::Inductor { p: x, n: y, l: $v }) }}; }
    macro_rules! c { ($a:expr, $c:expr, $v:expr) => {{ let (x, y) = (n!($a), n!($c)); b.add(Device::Capacitor { p: x, n: y, c: $v }) }}; }
    let v0 = n!("#cells");
    b.add(Device::VSource { p: v0, n: 0, v: o.pack });
    // Cells, fuses F1 and F5 and the wiring in one resistance; the inductance is split by cell=.
    let shunt = val("R2");
    r!("#cells", "#c1", (o.r - shunt - if kind.idm > 200.0 { 1.6e-3 } else { 0.012 } - 3e-3).max(1e-3)); l!("#c1", "B_PROT", o.l * o.cell);
    let sh = r!("GND", "B_NEG", shunt);
    // The load loop: wiring, then the short.
    l!("VBAT_OUT", "#x", o.l * (1.0 - o.cell)); r!("#x", "#y", 3e-3);
    // CAP: uF across the far end instead of the short, empty. START:1 the FETs close onto it, else the pack is plugged in with its FETs on. FREE:1 the AFE never trips.
    let cap = opt("CAP"); if cap > 0.0 { c!("#cap", "GND", cap * 1e-6); r!("#cap", "GND", 1e5); }
    // LOAD: a steady load in A at the far end, behind CAP. DROP:1 it lets go at once; without DROP the pack cuts it off (acc= sets the trip).
    let lamps = opt("LOAD"); let bulb = if lamps > 0.0 { Some(r!("#cap", "GND", o.pack / lamps)) } else { None };
    let start = opt("START") > 0.0;
    let bolt = r!("#y", if cap > 0.0 { "#cap" } else { "GND" }, 1e6);
    let mut fets = vec![];
    for q in ["Q1", "Q2"] {
        let p = parts.iter().find(|p| p.refdes == q).unwrap(); let (g, s, dr) = (&at(p, "4"), &at(p, "1"), &at(p, "5"));
        let gi = format!("{q}#g"); r!(g, &gi, 1.8 + if q == "Q2" { opt("GG") } else { 0.0 });
        let (d, gg, ss) = (n!(dr), n!(&gi), n!(s));
        // Values of each kind: see KINDS.
        let id = b.add(Device::Mosfet { d, g: gg, s: ss, model: MosfetModel { kp: kind.kp, vt0: (if o.slow { kind.vth.0 } else if o.vth != 3.0 { o.vth } else { kind.vth.1 }) - 4e-3 * (o.tj - 25.0), lambda: 0.0, polarity: Polarity::N } });
        let body = b.add(Device::Power(PowerDevice::Clamp { a: ss, k: d, model: ClampModel { v_br: kind.v_br, i_test: 1e-3, r_br: 0.02, v_f0: kind.body.0, r_f: kind.body.1 } }));
        let more = if o.slow { 1.3 } else { 1.0 }; c!(&gi, s, kind.cgs * more);
        b.add(Device::Power(PowerDevice::Mlcc { p: d, n: gg, model: MlccModel { c0: kind.crss.0 * more, c_inf: kind.crss.1 * more, v_half: 2.5 } }));
        c!(dr, s, kind.coss);
        if opt("GZ") > 0.0 { let (a, k) = (n!(s), n!(g)); b.add(Device::Power(PowerDevice::Clamp { a, k, model: ClampModel { v_br: opt("GZ"), i_test: 5e-3, r_br: 10.0, v_f0: 0.7, r_f: 1.0 } })); }
        fets.push((id, body));
    }
    r!("AFE_CHG", "CHG_G", val("R16"));
    let two = |r: &str| { let p = parts.iter().find(|p| p.refdes == r).unwrap_or_else(|| panic!("{r}: not in the file")); (at(p, "1"), at(p, "2")) };
    if has("FMMT593") {
        // The gate stage as drawn.
        for x in ["R18", "R60"] { let (a, c) = two(x); r!(&a, &c, val(x)); }
        for p in parts.iter().filter(|p| is(p, "FMMT593")) {
            let (k, e, c) = (n!(&at(p, "1")), n!(&at(p, "2")), n!(&at(p, "3"))); used.push(p.refdes.clone());
            b.add(Device::Bjt { c, b: k, e, model: BjtModel { is: 1e-13, beta_f: 80.0, beta_r: 2.0, polarity: Polarity::P } }); b.add(Device::Capacitor { p: e, n: k, c: 30e-12 });
        }
        for p in parts.iter().filter(|p| is(p, "1N4148WS") && p.pins.values().any(|x| x.starts_with("DSG_"))) { let (a, k) = (n!(&at(p, "2")), n!(&at(p, "1"))); used.push(p.refdes.clone()); b.add(Device::Power(PowerDevice::Clamp { a, k, model: ClampModel::rectifier(0.65, 0.5) })); }
        for p in parts.iter().filter(|p| is(p, "BZT52C16")) { let (a, k) = (n!(&at(p, "2")), n!(&at(p, "1"))); used.push(p.refdes.clone()); b.add(Device::Power(PowerDevice::Clamp { a, k, model: ClampModel { v_br: 16.0, i_test: 5e-3, r_br: 10.0, v_f0: 0.7, r_f: 1.0 } })); }
    } else if opt("PNP") > 0.0 {
        // The pro board's gate drive: on through a 1N4148, off through a PNP that ties the gate to the source.
        r!("AFE_DSG", "#base", val("R18")); let (e, k, c) = (n!("DSG_G"), n!("#base"), n!("VBAT_OUT"));
        b.add(Device::Power(PowerDevice::Clamp { a: k, k: e, model: ClampModel::rectifier(0.65, 0.5) }));
        b.add(Device::Bjt { c, b: k, e, model: BjtModel { is: 1e-13, beta_f: 80.0, beta_r: 2.0, polarity: Polarity::P } });
        c!("DSG_G", "#base", 30e-12);
    } else { r!("AFE_DSG", "DSG_G", val("R18")); } { let (a, c) = two("R19"); r!(&a, &c, val("R19")); } r!("CHG_G", "B_PROT", val("R17"));
    // SMBJ15A: 16.7 V, 24.4 V at 24.6 A; forwards 0.8 V and 20 mOhm (vfd1 changes the slope).
    let (a, k) = (n!("GND"), n!("VBAT_OUT"));
    let d1 = b.add(Device::Power(PowerDevice::Clamp { a, k, model: ClampModel { v_f0: 0.8, r_f: o.vfd1, ..ClampModel::tvs(16.7, 1e-3, 24.4, 24.6) } }));
    // Tries: fw= a Schottky across the output (its slope in Ohm), pull=1 a third BAS21 from NEG_CLAMP to the DSG pin.
    if o.fw > 0.0 { b.add(Device::Power(PowerDevice::Clamp { a, k, model: ClampModel::rectifier(0.42, o.fw) })); }
    // SMDJ13A from B_PROT to B-: 14.4 to 15.9 V, 21.5 V at 139.5 A; SMDJ15A: 16.7 to 18.5 V, 24.4 V at 123 A.
    let (t0, t1, ti) = if opt("TV") == 15.0 { (18.5, 24.4, 123.0) } else { (15.9, 21.5, 139.5) };
    for _ in 0..opt("TVS") as usize { let (a, k) = (0, n!("B_PROT")); b.add(Device::Power(PowerDevice::Clamp { a, k, model: ClampModel::tvs(t0, 1e-3, t1, ti) })); }
    if opt("BODY") > 0.0 { b.add(Device::Power(PowerDevice::Clamp { a, k, model: ClampModel { v_br: kind.v_br, i_test: 1e-3, r_br: 0.02, v_f0: kind.body.0 - 1.5e-3 * (o.tj - 25.0), r_f: kind.body.1 } })); c!("VBAT_OUT", "GND", kind.coss); }
    for p in parts.iter().filter(|p| is(p, "SMDJ1")) { let (a, k) = (n!(&at(p, "2")), n!(&at(p, "1"))); used.push(p.refdes.clone()); let (v, c, i) = if is(p, "SMDJ15A") { (18.5, 24.4, 123.0) } else { (15.9, 21.5, 139.5) }; b.add(Device::Power(PowerDevice::Clamp { a, k, model: ClampModel::tvs(v, 1e-3, c, i) })); }
    // A FET with its gate on its source, drawn as a diode.
    for p in parts.iter().filter(|p| !["Q1", "Q2"].contains(&p.refdes.as_str()) && is(p, kind.name)) {
        if at(p, "4") != at(p, "1") { return Err(format!("{}: gate not on its source, no model for that", p.refdes)) }
        let (s, d) = (at(p, "1"), at(p, "5")); let (a, k) = (n!(&s), n!(&d)); used.push(p.refdes.clone());
        b.add(Device::Power(PowerDevice::Clamp { a, k, model: ClampModel { v_br: kind.v_br, i_test: 1e-3, r_br: 0.02, v_f0: kind.body.0 - 1.5e-3 * (o.tj - 25.0), r_f: kind.body.1 } })); c!(&d, &s, kind.coss);
    }
    if o.pull > 0.0 { small_diode(&mut b, "NEG_CLAMP", "AFE_DSG", o.tj, o.dc, 0.0); }
    r!("VBAT_OUT", "#c17", 5e-3); c!("#c17", "GND", val("C17") * 0.6);
    // PACK and LD, and their clamp.
    r!("VBAT_OUT", "AFE_PACK", val("R20")); r!("VBAT_OUT", "AFE_LD", val("R21"));
    r!("AFE_PACK", "B_NEG", 1e6); r!("AFE_LD", "B_NEG", 1e6);
    let v33 = n!("+3V3"); let s33 = b.add(Device::VSource { p: v33, n: 0, v: 3.3 });
    r!("+3V3", "NEG_CLAMP", val("R56")); c!("NEG_CLAMP", "B_NEG", val("C57"));
    for p in parts.iter().filter(|p| is(p, "BAS21")) { let (a, k) = (at(p, "2"), at(p, "1")); used.push(p.refdes.clone()); small_diode(&mut b, &a, &k, o.tj, o.dc, if k == "B_NEG" { o.mis } else { 0.0 }); }
    // Charger output, wired as the file has it. Q7 on: 50 mOhm (a real one limits near 30 A). Off: its body diode, drain to source.
    let net = |r: &str, k: &str| { let x = parts.iter().find(|p| p.refdes == r).and_then(|p| p.pins.get(k)).unwrap_or_else(|| panic!("{r}.{k}: not in the file")).clone(); if opt("TAP") > 0.0 && x == "VBAT_OUT" { "FET_MID".into() } else { x } };
    let (q7s, q7d) = if parts.iter().any(|p| p.refdes == "Q7" && p.pins.len() == 8) { ("1", "5") } else { ("2", "3") };
    if o.q7 { r!(&net("Q7", q7s), &net("Q7", q7d), 0.05); } else { let (x, y) = (n!(&net("Q7", q7d)), n!(&net("Q7", q7s))); b.add(Device::Power(PowerDevice::Clamp { a: x, k: y, model: ClampModel::rectifier(0.7, 0.05) })); }
    for x in ["C52", "C53"] { let m = format!("#{x}"); r!(&net(x, "1"), &m, 5e-3); c!(&m, &net(x, "2"), val(x) * 0.5); }
    // The same two as drawn; PA for the one on the SRP side, PB for the other.
    for p in parts.iter().filter(|p| is(p, "AO3407A")) {
        let (gn, sn, dn) = (at(p, "1"), at(p, "2"), at(p, "3")); let (g, s, d) = (n!(&gn), n!(&sn), n!(&dn)); used.push(p.refdes.clone());
        let t = opt(if sn.contains("SRP") { "PA" } else { "PB" }); if t == 0.0 { return Err("PA and PB: give the thresholds of the two AO3407A".into()) }
        b.add(Device::Mosfet { d, g, s, model: MosfetModel { kp: 8.0, vt0: -(t - 2.5e-3 * (o.tj - 25.0)), lambda: 0.0, polarity: Polarity::P } });
        b.add(Device::Power(PowerDevice::Clamp { a: d, k: s, model: ClampModel::rectifier(0.7, 0.05) }));
        c!(&sn, &gn, 465e-12); c!(&dn, &sn, 45e-12); c!(&dn, &gn, 55e-12);
    }
    for p in parts.iter().filter(|p| is(p, "BZT52B13")) { let (a, k) = (n!(&at(p, "2")), n!(&at(p, "1"))); used.push(p.refdes.clone()); b.add(Device::Power(PowerDevice::Clamp { a, k, model: ClampModel { v_br: 13.26, i_test: 5e-3, r_br: 15.0, v_f0: 0.7, r_f: 1.0 } })); c!(&at(p, "1"), &at(p, "2"), 100e-12); }
    if parts.iter().any(|p| p.refdes == "R61") { let (a, c) = two("R61"); r!(&a, &c, val("R61")); }
    let pf: Vec<(String, String)> = parts.iter().filter(|p| is(p, "AO3407A")).map(|p| (at(p, "2"), at(p, "1"))).collect();
    for p in parts.iter().filter(|p| is(p, "BAT54") && p.pins.values().all(|x| x.starts_with("CHG_SR"))) {
        let (a, k) = (n!(&at(p, "2")), n!(&at(p, "1"))); let mid = b.net(&format!("#sk{}", p.refdes)); used.push(p.refdes.clone());
        b.add(Device::Diode { p: a, n: mid, model: DiodeModel { is: 1.0e-7 * 2f64.powf((o.tj - 25.0) / 10.0), n: 1.05 * (o.tj + 273.0) / 298.0 } }); b.add(Device::Resistor { p: mid, n: k, r: 3.0 });
    }
    // PF:1 an AO3407A in each sense line, drain at the board, source to the resistor, gate on GND; PA and PB their thresholds. SK:1 two BAT54 back to back between the pins.
    if opt("PF") > 0.0 { for (x, t) in [("R51", opt("PA")), ("R52", opt("PB"))] {
        let (board, inner) = (net(x, "1"), format!("#{x}")); let (d, s) = (n!(&board), n!(&inner));
        let g = n!("GND"); b.add(Device::Mosfet { d, g, s, model: MosfetModel { kp: 8.0, vt0: -(t - 2.5e-3 * (o.tj - 25.0)), lambda: 0.0, polarity: Polarity::P } });
        b.add(Device::Power(PowerDevice::Clamp { a: d, k: s, model: ClampModel::rectifier(0.7, 0.05) }));
        c!(&inner, "GND", 465e-12); c!(&board, &inner, 45e-12); c!(&board, "GND", 55e-12);
    } }
    if opt("SK") > 0.0 { let (x, y) = (n!("CHG_SRP_PIN"), n!("CHG_SRN_PIN")); let m = DiodeModel { is: 1.0e-7 * 2f64.powf((o.tj - 25.0) / 10.0), n: 1.05 * (o.tj + 273.0) / 298.0 };
        for (a, k) in [(x, y), (y, x)] { let mid = b.net(&format!("#sk{a}")); b.add(Device::Diode { p: a, n: mid, model: m }); b.add(Device::Resistor { p: mid, n: k, r: 3.0 }); } }
    for x in ["R50", "R51", "R52"] { r!(&(if x != "R50" && opt("PF") > 0.0 { format!("#{x}") } else { net(x, "1") }), &net(x, "2"), if x != "R50" && opt("RS") > 0.0 { opt("RS") } else { val(x) }); }
    if opt("NEG") > 0.0 { small_diode(&mut b, "NEG_CLAMP", "CHG_SRN_PIN", o.tj, o.dc, 0.0); small_diode(&mut b, "NEG_CLAMP", "CHG_SRP_PIN", o.tj, o.dc, 0.0); }
    for x in ["C54", "C55", "C56"] { c!(&net(x, "1"), &net(x, "2"), val(x)); }
    if o.charge > 0.0 { let k = n!("CHG_VSYS"); b.add(Device::ISource { p: 0, n: k, i: o.charge }); }
    // Shunt filter.
    r!("GND", "AFE_SRN", val("R14")); r!("B_NEG", "AFE_SRP", val("R13")); for x in ["C14", "C15", "C16"] { if parts.iter().any(|p| p.refdes == x) { let (a, c) = two(x); c!(&a, &c, val(x)); } }
    // Parts on the output and the gates that this model leaves out.
    let hand = ["Q1", "Q2", "Q7", "D1", "R2", "R13", "R14", "R16", "R17", "R18", "R19", "R20", "R21", "R50", "R51", "R52", "R56", "R60", "R61", "C14", "C15", "C16", "C17", "C52", "C53", "C54", "C55", "C56", "C57"];
    println!("  modelled from the file: {} {}", hand.iter().filter(|x| parts.iter().any(|p| p.refdes == **x)).copied().collect::<Vec<_>>().join(" "), used.join(" "));
    println!("  touching the same nets, not modelled: {}", parts.iter().filter(|p| !hand.contains(&p.refdes.as_str()) && !used.contains(&p.refdes) && p.pins.values().any(|x| ["VBAT_OUT", "FET_MID", "B_PROT", "DSG_G", "DSG_GB", "DSG_DRV", "CHG_G", "NEG_CLAMP", "AFE_PACK", "AFE_LD", "AFE_DSG", "AFE_CHG", "AFE_SRP", "AFE_SRN", "CHG_SRP_PIN", "CHG_SRN_PIN", "CHG_SRP_S", "CHG_SRN_S", "CHG_BAT", "CHG_VSYS"].contains(&x.as_str()))).map(|p| p.refdes.as_str()).collect::<Vec<_>>().join(" "));
    // AFE drivers: on, BAT + 11 V behind 2.5 k; DSG off, 45 Ohm to VSS while the pin is above LD; CHG off, 1 k to BAT.
    let cp = n!("#cp"); b.add(Device::VSource { p: cp, n: 0, v: o.pack + 11.0 });
    let sw = |r: f64, on: bool| SwitchModel { r_on_25: r, alpha: 0.0, t_j: 25.0, r_off: 1e8, diode: ClampModel::rectifier(1e6, 1.0), on };
    let (dsg, chg, bp) = (n!("AFE_DSG"), n!("AFE_CHG"), n!("B_PROT"));
    let mut add = |d, s, r, on| b.add(Device::Power(PowerDevice::Switch { d, s, model: sw(r, on) }));
    let (don, doff, con, coff) = (add(cp, dsg, 2500.0, true), add(dsg, 0, o.r_afe, false), add(cp, chg, 2500.0, true), add(chg, bp, 1000.0, false));
    let mut b = b.build(1e-9);
    let g = o.pack + 11.0;
    b.precharge(&[("#cells", o.pack), ("#c1", o.pack), ("B_PROT", o.pack), ("FET_MID", o.pack), ("VBAT_OUT", o.pack), ("#x", o.pack), ("#y", o.pack), ("#c17", o.pack), ("CHG_VSYS", o.pack), ("#C52", o.pack), ("#C53", o.pack), ("CHG_SRN", o.pack), ("CHG_BAT", o.pack), ("CHG_SRN_PIN", o.pack), ("CHG_SRP_PIN", o.pack), ("AFE_PACK", o.pack), ("AFE_LD", o.pack), ("+3V3", 3.3), ("NEG_CLAMP", 0.55), ("#cp", g), ("AFE_CHG", g), ("AFE_DSG", g), ("CHG_G", g), ("DSG_G", g), ("Q1#g", g), ("Q2#g", g), ("#base", g), ("#R51", o.pack), ("#R52", o.pack), ("DSG_DRV", g), ("DSG_GB", g), ("CHG_SRP_S", o.pack), ("CHG_SRN_S", o.pack)]);
    if start { let z = 0.0; b.precharge(&[("#cells", o.pack), ("#c1", o.pack), ("B_PROT", o.pack), ("FET_MID", o.pack - 0.5), ("VBAT_OUT", z), ("#x", z), ("#y", z), ("#cap", z), ("#c17", z), ("CHG_VSYS", z), ("#C52", z), ("#C53", z), ("CHG_SRN", z), ("CHG_BAT", z), ("CHG_SRN_PIN", z), ("CHG_SRP_PIN", z), ("AFE_PACK", z), ("AFE_LD", z), ("AFE_CHG", o.pack), ("AFE_DSG", z), ("CHG_G", o.pack), ("DSG_G", z), ("Q1#g", o.pack), ("Q2#g", z), ("#base", z), ("#R51", z), ("#R52", z), ("DSG_DRV", z), ("DSG_GB", z), ("CHG_SRP_S", z), ("CHG_SRN_S", z)]); }
    let h = 5e-9 * o.step;
    let put = |b: &mut vcad_ecad_sim::circuit::board::Board, id: usize, x: f64| { if b.env().value(id) != Some(x) { b.env().set_value(id, x); b.env().mark_discontinuity(); } };
    if lamps > 0.0 { b.precharge(&[("#cap", o.pack)]); put(&mut b, bolt, 1e-3); }
    if start { for (d, x) in [(don, 0.0), (doff, 1.0), (con, 0.0), (coff, 1.0)] { put(&mut b, d, x); } put(&mut b, bolt, 1e-3); }
    // Settle the slow nodes with long steps first.
    for _ in 0..4000 { b.step(1e-6).map_err(|e| format!("{e} (settling)"))?; }
    println!("  before the short: NEG_CLAMP {:.3} V, PACK {:.2} V, DSG {:.1} V", b.volts("NEG_CLAMP").unwrap(), b.volts("AFE_PACK").unwrap(), b.volts("AFE_DSG").unwrap());
    let mut verdict = Ok(());
    for shot in 0..=(opt("AGAIN") > 0.0) as usize {
    if shot == 1 {
        println!("  -- a second short, 1 s later. The junctions start at {:.0} C: what is left of the first pulse after 1 s is under 1 K and is left out", o.tj);
        put(&mut b, bolt, 1e6); put(&mut b, s33, 3.3); for (d, x) in [(don, 1.0), (doff, 0.0), (con, 1.0), (coff, 0.0)] { put(&mut b, d, x); }
        // One second in growing steps; a step the solver can't take is tried again shorter.
        let (mut rest, mut h) = (0.0, 1e-7);
        while rest < 1.0 { match b.step(h) { Ok(_) => { rest += h; h = (h * 1.1).min(1e-3) } Err(e) => { h /= 4.0; if h < 1e-10 { return Err(format!("{e} (between the shorts)")) } } } }
        println!("  before it: NEG_CLAMP {:.3} V, output {:.2} V", b.volts("NEG_CLAMP").unwrap(), b.volts("VBAT_OUT").unwrap());
    }
    put(&mut b, bolt, 1e-3); if let Some(x) = bulb { if opt("DROP") > 0.0 { put(&mut b, x, 1e5); } } if o.drop { put(&mut b, s33, 0.0); }
    let watch = ["VBAT_OUT", "AFE_PACK", "AFE_LD", "AFE_DSG", "DSG_G", "CHG_SRN_PIN", "CHG_SRP_PIN", "FET_MID"]; let mut high = [0.0f64; 8]; let mut gs = (0.0f64, 0.0f64); let mut pgs = 0.0f64;
    let mut low = watch.map(|_| (0.0f64, 0.0f64));
    let (mut pw, mut iq2, mut diff) = (0.0f64, 0.0f64, 0.0f64); let (mut t, mut over, mut off, mut peak, mut vds, mut id1, mut ed1, mut eq2, mut gone, mut hold) = (0.0, None::<f64>, None::<f64>, 0.0f64, 0.0f64, 0.0f64, 0.0, 0.0, 0.0, 0.0f64);
    let mut next = 0.0;
    let mut soa = Recorder::new(Stress::Soa { lines: [(1e-6, kind.us1), (1e-5, kind.us10), (1e-4, kind.us100), (1e-3, kind.ms1)].iter().filter(|x| !x.1.is_empty()).map(|x| SoaLine { t: x.0, points: std::iter::once((0.01, x.1[0].1)).chain(x.1.iter().copied()).collect() }).collect() });
    let (mut half, mut back, mut eback) = (0.0f64, 0.0f64, 0.0f64);
    while t < off.unwrap_or(400e-6) + 250e-6 {
        b.step(h).map_err(|e| format!("{e} (t = {:.3} us)", t * 1e6))?; t += h;
        let cur = b.env().observe().device_currents;
        let v = |x: &str| b.volts(x).unwrap();
        let i = cur[sh];
        peak = peak.max(i);
        if i.abs() > 1.0 { gone = t; }
        for (q, x) in high.iter_mut().zip(watch) { *q = q.max(v(x)); } let y = v("Q2#g") - v("VBAT_OUT"); gs = (gs.0.min(y), gs.1.max(y));
        diff = diff.max((v("CHG_SRP_PIN") - v("CHG_SRN_PIN")).abs()); for (q, x) in low.iter_mut().zip(watch) { let y = v(x); q.0 = q.0.min(y); if y < -0.3 { q.1 += h; } }
        for (s, g) in &pf { pgs = pgs.max((v(s) - v(g)).abs()); } let w = v("FET_MID") - v("VBAT_OUT"); vds = vds.max(w); let iq = cur[fets[1].0] - cur[fets[1].1];
        if w > 2.0 { eq2 += w * iq * h; pw = pw.max(w * iq); iq2 = iq2.max(iq); }
        soa.push(Sample { t, dt: h, v: w.abs(), i: iq.max(0.0), p: (w * iq).max(0.0) }); if w > 1.0 && iq > 0.5 { half += h; }
        let f = -cur[d1]; if f > 0.1 { back = back.max(f); eback += f * v("VBAT_OUT") * h; }
        if v("VBAT_OUT") < 0.0 && off.is_some() { hold = hold.max(cur[fets[1].0]); }
        let f = cur[d1]; if f > 0.0 { id1 = id1.max(f); ed1 += f * -(v("VBAT_OUT") - v("GND")) * h; }
        if off.is_none() && opt("FREE") == 0.0 { if v("AFE_SRN") - v("AFE_SRP") > 0.08 * o.acc { over.get_or_insert(t); } if over.is_some_and(|x| t - x >= o.delay) { off = Some(t); } }
        let pull = off.is_some() && v("AFE_DSG") > v("AFE_LD") - 0.2;
        if let Some((a, z, e)) = o.trace { let y = t - off.unwrap_or(t); if off.is_some() && y >= a && y < z && t >= next { next = t + e; println!("    off + {:6.2} us: I {i:6.1}  OUT {:6.2}  DSG {:6.3}  gate {:6.2}  LD {:6.3}  D1 {f:5.1} A  Q2 {:5.1} A", y * 1e6, v("VBAT_OUT"), v("AFE_DSG"), v("DSG_G"), v("AFE_LD"), cur[fets[1].0]); } }
        let on = off.is_none() as u8 as f64;
        put(&mut b, don, on); put(&mut b, doff, pull as u8 as f64); put(&mut b, con, on); put(&mut b, coff, 1.0 - on);
    }
    if off.is_none() && cap == 0.0 { return Err("no trip in 400 us".into()) }
    let off = off.unwrap_or(0.0); if off == 0.0 { println!("  no trip"); }
    println!("  peak {peak:.0} A, DSG off at {:.1} us, current gone at {:.1} us; Q2 VDS {vds:.1} V, {:.1} mJ; D1 forwards {id1:.0} A, {:.2} mJ; Q2 still carries {hold:.1} A with the output below B-", off * 1e6, gone * 1e6, eq2 * 1e3, ed1 * 1e3);
    // Between 10 and 100 us the sheet's two lines are joined; below 10 us the sheet's 1 us line if it has one, else the square root of time down to 1 us (the TI sheets' two lines differ by 2.7 to 8 times per decade). Falls to nothing at 150 C.
    let tp = eq2 / pw.max(1.0); let vq = pw / iq2.max(1.0); let f = (tp / 10e-6).max(1.0).log10().min(1.0);
    let long = line(kind.us10, vq).powf(1.0 - f) * line(kind.us100, vq).powf(f);
    let s = (10e-6 / tp.clamp(1e-6, 10e-6)).log10(); // 1 at 1 us and shorter
    let short = if kind.us1.is_empty() { long * 10f64.powf(s / 2.0) } else { long.powf(1.0 - s) * line(kind.us1, vq).powf(s) };
    let line = (short * ((kind.tj - o.tj) / (kind.tj - 25.0))).min(kind.idm);
    // Two ways: the largest current and power of the whole event as one pulse, and the engine's own running one, which follows a slow closing.
    let max = Rating { name: "SOA".into(), stress: Stress::Soa { lines: vec![] }, min: None, max: Some(1.0), source: String::new(), needs: vec![] };
    let run = soa.margin("Q2", &max, 0.1, &[], false, None).value.unwrap_or(f64::NAN) / ((kind.tj - o.tj) / (kind.tj - 25.0)).min(1.0);
    let share = if cap > 0.0 { run } else { iq2 / line };
    println!("  half on for {:.1} us; share by the running pulse {run:.2}, as one pulse {:.2}; D1 backwards {back:.1} A, {:.2} mJ", half * 1e6, iq2 / line, eback * 1e3);
    println!("  Q2 while switching: {iq2:.0} A, {:.1} kW, like {:.1} us at {vq:.0} V; {}: safe area {share:.2} of the limit; peak current {:.2} of its pulsed rating{}", pw / 1e3, tp * 1e6, kind.name, peak / kind.idm, if share > 0.7 || peak > kind.idm { "  FAIL" } else { "" });
    println!("  SRP to SRN: at most {diff:.2} V, limit 0.5{}", if diff > 0.5 { "  FAIL" } else { "" });
    let mut bad = (diff > 0.5) as i32 + (share > 0.7 || peak > kind.idm) as i32;
    for (x, q) in watch.iter().zip(low) {
        let pin = ["AFE_PACK", "AFE_LD", "AFE_DSG", "CHG_SRN_PIN", "CHG_SRP_PIN"].contains(x);
        let fail = pin && q.0 < -0.3; bad += fail as i32;
        println!("  {x}: lowest {:.3} V{}{}", q.0, if q.1 > 0.0 { format!(", below -0.3 V for {:.2} us", q.1 * 1e6) } else { String::new() }, if fail { "  FAIL" } else { "" });
    }
    println!("  Q2 gate to source: {:.1} to {:.1} V, limit 20{}", gs.0, gs.1, if gs.1 > 20.0 || gs.0 < -20.0 { bad += 1; "  FAIL" } else { "" });
    for (x, hi) in [(5, 30.0), (6, 30.0)] { let v = high[x]; println!("  {}: highest {v:.1} V, limit {hi}{}", watch[x], if v > hi { bad += 1; "  FAIL" } else { "" }); }
    println!("  FET_MID: highest {:.1} V; output highest {:.1} V, limit 25{}", high[7], high[0], if high[0] > 25.0 { bad += 1; "  FAIL" } else { "" });
    if !pf.is_empty() { println!("  sense line FETs, gate to source: at most {pgs:.1} V, limit 16{}", if pgs > 16.0 { bad += 1; "  FAIL" } else { "" }); }
    println!("  = share {share:.3} pulse {:.3} mid {:.1} diff {diff:.2} dsg {:.3} pack {:.3} srn {:.3} srp {:.3} out {:.2} top {:.1} half {:.0} run {run:.3} peak {peak:.0} off {:.1} gs {:.1} {:.1} pgs {pgs:.1} fails {bad}", peak / kind.idm, high[7], low[3].0, low[1].0.min(low[2].0), low[5].0, low[6].0, low[0].0, high[0], half * 1e6, off * 1e6, gs.0, gs.1);
    if bad > 0 { verdict = Err(format!("{bad} limits failed")); }
    }
    verdict
}
