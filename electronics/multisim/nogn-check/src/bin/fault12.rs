//! nogn: 48 V on the 12 V rail through a shorted Q1 or U3. Values come from the netlist; the chips' behaviour from their sheets (LM5069 SNVS452G, LM74700, LM5145).
//! run=short (default): the short, the 48 V switch, the latch, the pack contact. run=plug: 48 V plugged in hard. run=step: load step at V12. run=hold: V48F sinks slowly with the latch closed.
//! Everything is predicted. Not modelled: anything downstream of VSYS_OR beyond its capacitors and power, firmware, U36, nerv's own port protection.
#[path = "../../../hart-check/src/loon.rs"]
mod loon;
use loon::{number, pin, Part};
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice, SatInductor};
use vcad_ecad_sim::circuit::{BjtModel, Circuit, CircuitEnv, Device, MosfetModel, Polarity};

struct Net { k: Circuit, ids: BTreeMap<String, usize>, pre: Vec<(usize, String, String)> }
impl Net {
    fn n(&mut self, s: &str) -> usize { if s == "GND" { return 0 } if let Some(x) = self.ids.get(s) { return *x } let x = self.k.node(); self.ids.insert(s.into(), x); x }
    fn r(&mut self, a: &str, b: &str, r: f64) -> usize { let (p, n) = (self.n(a), self.n(b)); self.k.add(Device::Resistor { p, n, r }) }
    fn l(&mut self, a: &str, b: &str, l: f64) -> usize { let (p, n) = (self.n(a), self.n(b)); self.k.add(Device::Inductor { p, n, l }) }
    fn c(&mut self, a: &str, b: &str, c: f64) -> usize { let (p, n) = (self.n(a), self.n(b)); let i = self.k.add(Device::Capacitor { p, n, c }); self.pre.push((i, a.into(), b.into())); i }
    fn m(&mut self, a: &str, b: &str, model: MlccModel) -> usize { let (p, n) = (self.n(a), self.n(b)); let i = self.k.add(Device::Power(PowerDevice::Mlcc { p, n, model })); self.pre.push((i, a.into(), b.into())); i }
    fn d(&mut self, a: &str, k: &str, model: ClampModel) -> usize { let (a, k) = (self.n(a), self.n(k)); self.k.add(Device::Power(PowerDevice::Clamp { a, k, model })) }
    fn i(&mut self, a: &str, b: &str, i: f64) -> usize { let (p, n) = (self.n(a), self.n(b)); self.k.add(Device::ISource { p: n, n: p, i }) }
    fn v(&mut self, a: &str, v: f64) -> usize { let p = self.n(a); self.k.add(Device::VSource { p, n: 0, v }) }
}

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into())).expect("key=value")).collect();
    let known = ["flat12", "r15on", "chon", "dlag", "clamps", "vbr3", "rtvs3", "dcr", "r15", "loon", "run", "vin", "rs", "ls", "rq", "p", "keep", "ov", "cw", "c12", "l1", "linf", "vbr", "rtvs", "d40", "is", "beta", "vcl", "vcb", "tcb", "ig", "itm", "vtm", "pl", "uv", "vt", "tuv", "pack", "q15", "span", "step", "trace", "nolatch", "gm", "vload", "tj", "n39", "vbr2", "rtvs2", "at", "ref", "tref", "drv", "isk", "q2", "flat", "early", "rth", "bleed", "bleeds", "bleedc", "d1v", "d1r", "cp", "lc", "rc", "bms", "c934", "vth", "tstart", "cout", "cut", "bulkw", "bulk", "off", "pgd", "vcell", "bper", "bon", "nb", "cbe", "ibr", "vp", "sv12", "nobolt"];
    for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let o = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap());
    let run = a.get("run").map_or("short", |s| s.as_str());
    let (parts, odd) = loon::read_all(&std::fs::read_to_string(&a["loon"]).unwrap());
    assert!(odd.is_empty(), "netlist: {odd:?}");
    let part = |r: &str| -> &Part { parts.iter().find(|p| p.refdes == r).unwrap_or_else(|| panic!("{r} is not in the netlist")) };
    let val = |r: &str| number(&part(r).value).unwrap_or_else(|| panic!("{r}: no value"));
    let at = |r: &str, n: &str| pin(&parts, r, n);
    // nogn 901f7b68 on: two SMC30J13A and U42 (TLV6710) with Q63 in place of D40.
    let drawn = parts.iter().any(|p| p.refdes == "U42"); if drawn { assert!(part("D47").value.contains("SMC30J13A") && part("Q63").value.contains("MMBTA92")); }
    // Kinds this model stands for: a changed part must be looked at again.
    for (r, x) in [("Q44", "CSD19532Q5B"), ("U32", "LM5069MM-1"), ("D39", if drawn { "SMC30J13A" } else { "SMC30J16A" }), (if drawn { "U42" } else { "D40" }, if drawn { "TLV6710" } else { "BZT52C13" }), ("Q60", "MMBTA42"), ("Q61", "MMBTA92"), ("Q15", "CSD18510Q5B"), ("D17", "SMBJ15A"), ("D27", "5.0SMDJ54A"), ("D28", "5.0SMDJ54A")] { assert!(part(r).value.contains(x), "{r} is {}, the model is for {x}", part(r).value); }

    let mut b = Net { k: Circuit::new(), ids: BTreeMap::new(), pre: vec![] };
    let vin = o("vin", 53.0);
    // Cable and source, then the input filter.
    let src = b.v("#src", vin); let touch = b.r("#src", "#s1", o("rs", 0.04)); b.d("#src", "#s1", ClampModel { v_br: 25.0, i_test: 1e-3, r_br: 0.1, v_f0: 25.0, r_f: 0.1 }); // an opening contact arcs at about 25 V
    b.l("#s1", "CHUK_48V", o("ls", 1.5) * 1e-6);
    { let (p, n) = (b.n(&at("L11", "1")), b.n(&at("L11", "2"))); b.k.add(Device::Power(PowerDevice::SatInductor { p, n, model: SatInductor::from_isat(val("L11").max(15e-6), 15.0, 0.3, 3e-6) })); }
    b.r(&at("R912", "1"), &at("R912", "2"), val("R912"));
    for r in ["D27", "D28"] { b.d(&at(r, "2"), &at(r, "1"), ClampModel::tvs(63.0, 1e-3, 87.1, 57.4)); }
    // All plain resistors and capacitors around U32 and the latch, from the file.
    for r in ["R903", "R904", "R905", "R906", "R987", "R988", "R1039", "R1040", "R1036", "R909", "R977", "R978", "R979", "R980", "R981"] { if ["R987", "R988", "R1039", "R1040", "R1036"].contains(&r) && !parts.iter().any(|p| p.refdes == r) { continue } b.r(&at(r, "1"), &at(r, "2"), val(r)); }
    for r in ["C901", "C902", "C903", "C905", "C934"] { b.c(&at(r, "1"), &at(r, "2"), if r == "C934" { o("c934", val(r) * 1e9) * 1e-9 } else { val(r) }); }
    let shunt = b.r(&at("R908", "1"), &at("R908", "2"), val("R908"));
    // Q44: 84 S at 17 A gives kp = gfs^2 / 2I; 2.2 to 3.2 V at 250 uA, 0.4 V more at some ampere.
    let (d, g, s) = (at("Q44", "5"), at("Q44", "4"), at("Q44", "1"));
    let q44 = { let (d, g, s) = (b.n(&d), b.n(&g), b.n(&s)); b.k.add(Device::Mosfet { d, g, s, model: MosfetModel { kp: 207.0, vt0: o("vt", 3.0), lambda: 0.0, polarity: Polarity::N } }) };
    b.c(&g, &s, 3.7e-9); b.m(&d, &g, MlccModel { c0: 1.2e-9, c_inf: 14e-12, v_half: 5.0 }); b.d(&s, &d, ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.02, v_f0: 0.7, r_f: 5e-3 });
    b.d(&s, &g, ClampModel { v_br: 16.5, i_test: 1e-3, r_br: 50.0, v_f0: 0.7, r_f: 5.0 }); // inside U32, GATE to OUT
    let gate = b.i("GND", &g, 0.0);
    // Slow start: D29, C905, Q48.
    b.d(&at("D29", "2"), &at("D29", "1"), ClampModel::rectifier(0.6, 5.0));
    let bjt = |b: &mut Net, r: &str, pol: Polarity, beta: f64, is: f64| { let (x, e, c) = (b.n(&at(r, "1")), b.n(&at(r, "2")), b.n(&at(r, "3"))); b.k.add(Device::Bjt { c, b: x, e, model: BjtModel { is, beta_f: beta, beta_r: 1.0, polarity: pol } }) };
    let (is, beta) = (o("is", 1e-13), o("beta", 40.0));
    bjt(&mut b, "Q48", Polarity::P, beta, is); b.d(&at("D30", "2"), &at("D30", "1"), ClampModel::rectifier(0.5, 0.1));
    // The latch.
    let vref = if drawn { 0.0 } else { o("ref", 0.0) }; // variant: an exact comparator instead of D40, pulling OV12_A up to V12 through drv ohms, tref us late
    let cmp = if drawn { for r in ["R1001", "R1002", "R1003", "R1004", "R1005", "R1006"] { let to = if r == "R1006" { "GND".to_string() } else { at(r, "2") }; b.r(&at(r, "1"), &to, if r == "R1006" { 2.2e6 } else { val(r) }); }
        for r in ["C944", "C945"] { b.c(&at(r, "1"), &at(r, "2"), val(r)); } assert!(at("U42", "5") == "V12"); Some((b.r(&at("U42", "6"), "GND", 1e9), at("U42", "4"))) } else { None };
    let drive = if drawn { None } else if vref > 0.0 { Some(b.r("V12", &at("D40", "2"), 1e8)) } else { b.d(&at("D40", "2"), &at("D40", "1"), ClampModel { v_br: o("d40", 13.0), i_test: 5e-3, r_br: 12.0, v_f0: 0.7, r_f: 1.0 }); None };
    b.d(&at("D41", "2"), &at("D41", "1"), ClampModel::rectifier(0.55, 20.0)); b.d(&at("D42", "2"), &at("D42", "1"), ClampModel::rectifier(0.55, 20.0));
    if drawn { bjt(&mut b, "Q63", Polarity::P, beta, is); b.c("OV12_A", "OV12_QB", 6e-12); }
    if o("nolatch", 0.0) == 0.0 { bjt(&mut b, "Q60", Polarity::N, beta, is); bjt(&mut b, "Q61", Polarity::P, beta, is); }
    for (r, c) in [("Q60", 3e-12), ("Q61", 6e-12)] { b.c(&at(r, "3"), &at(r, "1"), c); b.c(&at(r, "1"), &at(r, "2"), o("cbe", 50.0) * 1e-12); }
    // From aaf614da: the trip's self-test (R1039, D51), the latch's release (Q67) and U36's hold (Q66), all three pins low or, for Q66, open. FDV301N: 0.65 V at least, 9.5/6/1.3 pF at 10 V, taken two to three times that near 0 V.
    if parts.iter().any(|p| p.refdes == "R1039") { b.r("OV_TEST", "GND", 50.0); b.d(&at("D51", "1"), &at("D51", "2"), ClampModel::rectifier(0.7, 2.0)); b.c(&at("D51", "1"), &at("D51", "2"), 4e-12); b.r("OV_CLEAR", "GND", 50.0); b.c(&at("C956", "1"), &at("C956", "2"), val("C956"));
        for q in ["Q66", "Q67"] { assert!(part(q).value.contains("FDV301N") && at(q, "2") == "GND"); let (g, d) = (at(q, "1"), at(q, "3")); let (gn, dn) = (b.n(&g), b.n(&d)); b.k.add(Device::Mosfet { d: dn, g: gn, s: 0, model: MosfetModel { kp: 0.3, vt0: 0.65, lambda: 0.0, polarity: Polarity::N } }); b.c(&g, "GND", 15e-12); b.c(&d, "GND", 15e-12); b.c(&d, &g, 4e-12); b.r(&d, "GND", 10e6); } }
    // Capacitors under voltage. 100 V 1210: about 0.4 left at 53 V. 25 V X5R 1210: about 0.45 left at 12 V, 0.25 at 25 V.
    let on = |net: &str| parts.iter().filter(move |p| p.refdes.starts_with('C') && p.pins.len() == 2 && p.pins.values().any(|x| x == net) && p.pins.values().any(|x| x == "GND")).filter_map(|p| number(&p.value).map(|v| (p.refdes.clone(), v))).filter(|x| x.1 > 0.5e-6).collect::<Vec<_>>();
    let mut listed = vec![];
    for (net, k, v, end) in [("VWIDE", o("cw", 1.0), 35.0, 0.12), ("V12", o("c12", 1.0), 9.0, 0.15), ("VSYS_OR", o("c12", 1.0), 9.0, 0.15)] {
        let c = on(net); let sum: f64 = c.iter().map(|x| x.1).sum(); listed.push(format!("{net} {:.1} uF ({})", sum * 1e6, c.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(" ")));
        let esr = format!("#esr {net}"); b.r(net, &esr, if net == "VWIDE" { 2e-3 } else { 1e-3 }); b.m(&esr, "GND", MlccModel { c0: sum * k, c_inf: sum * k * if net == "VWIDE" { o("flat", end) } else { o("flat12", end) }, v_half: v });
    }
    // The short, Q2's body diode, L1.
    let bolt = b.r("VWIDE", "WB_SW", 1e7); b.d("GND", "WB_SW", ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.05, v_f0: 0.75, r_f: 8e-3 });
    let coil = { let (p, n) = (b.n(&at("L1", "1")), b.n("#l1")); let l = val("L1").max(10e-6) * o("l1", 1.0); b.k.add(Device::Power(PowerDevice::SatInductor { p, n, model: SatInductor::from_isat(l, 7.5, 0.3, o("linf", 1.5) * 1e-6) })) };
    b.r("#l1", &at("L1", "2"), o("dcr", 17.5) * 1e-3);
    let low = b.r("WB_SW", "GND", 1e8); let suck = b.i("VWIDE", "GND", 0.0); let hold = b.i("GND", "V12", 0.0); // the converter's average current until the short lands
    // D39, ST DS8598: SMC30J16A 17.8 to 19.6 V at 1 mA, RD 55.7 mOhm at most, +0.088 %/K. Variant (n39=2): two SMC30J13A, 14.2 to 15.8 V, 40.7 mOhm, +0.084 %/K.
    let two = drawn || o("n39", 1.0) > 1.5; let warm = 1.0 + if two { 8.4e-4 } else { 8.8e-4 } * (o("tj", 25.0) - 25.0);
    let (v39, r39) = (o("vbr", if two { 15.0 } else { 18.7 }) * warm, o("rtvs", if two { 0.0407 } else { 0.0557 }) * warm);
    let mut d39 = vec![b.d(&at("D39", "2"), &at("D39", "1"), ClampModel { v_br: v39, i_test: 1e-3, r_br: r39, v_f0: 0.8, r_f: 0.01 })];
    // clamps= how many are fitted and whole; a third is proposed and not in the netlist.
    let fitted = o("clamps", if two { 2.0 } else { 1.0 }) as usize; if fitted > 2 { d39.push(b.d(&at("D39", "2"), &at("D39", "1"), ClampModel { v_br: o("vbr3", 15.0) * warm, i_test: 1e-3, r_br: o("rtvs3", 0.0407) * warm, v_f0: 0.8, r_f: 0.01 })); }
    if two && fitted > 1 { d39.push(b.d(&at("D39", "2"), &at("D39", "1"), ClampModel { v_br: o("vbr2", 15.0) * warm, i_test: 1e-3, r_br: o("rtvs2", 0.0407) * warm, v_f0: 0.8, r_f: 0.01 })); }
    if o("bulk", 0.0) > 0.0 { b.r("V12", "#bulk", 0.02); b.c("#bulk", "GND", o("bulk", 0.0) * 1e-6); }
    let bleed = [b.r("V12", "GND", 1e8), b.r("VBAT", "GND", 1e8), b.r("VSYS_OR", "GND", 1e8)]; if o("bulkw", 0.0) > 0.0 { b.r("VWIDE", "#bw", 0.05); b.c("#bw", "GND", o("bulkw", 0.0) * 1e-6); }
    // U4 and Q3: an ideal diode towards VSYS_OR.
    b.d(&at("Q3", "1"), &at("Q3", "5"), ClampModel::rectifier(0.02, 6e-3));
    let load = b.i("VSYS_OR", "GND", 0.0);
    // Pack contact: D17, Q15's body diode and channel, and the pack: 0 out, 1 all FETs off (asleep looks the same from outside), 2 live, 3 only its charge FETs off.
    let pack = o("pack", 0.0) as u8; let q15 = a.get("q15").map_or("works", |s| s.as_str());
    let small = ClampModel { r_f: 0.02, ..ClampModel::tvs(17.6, 1e-3, 24.4, 24.6) };
    b.d(&at("D17", "2"), &at("D17", "1"), small); b.d(&at("Q15", "1"), &at("Q15", "5"), ClampModel { v_br: 40.0, i_test: 1e-3, r_br: 0.02, v_f0: 0.7, r_f: 1.5e-3 });
    let ch = b.r(&at("Q15", "1"), &at("Q15", "5"), if q15 == "shorted" { o("r15", 0.001) } else if (pack >= 2 || o("chon", 0.0) > 0.0) && run == "short" { o("r15on", 1.2) * 1e-3 } else { 1e8 });
    b.r("VBAT", "GND", 1e6); b.c("VBAT", "GND", 0.1e-6);
    // hart's side: lc= and rc= the cable, cp= uF at the output, d1v= and d1r= its D1 (SMBJ15A).
    let mut over19 = [0.0f64; 2]; let mut d1 = None; let mut cells = None; if pack > 0 { b.l("VBAT", "#pk", o("lc", 0.1) * 1e-6); b.r("#pk", "#pk2", o("rc", 5.0) * 1e-3); let cp = o("cp", 21.6) * 1e-6; b.m("#pk2", "GND", MlccModel { c0: cp, c_inf: cp * 0.15, v_half: 9.0 }); d1 = Some(b.d("GND", "#pk2", ClampModel { v_br: o("d1v", 17.6), r_br: o("d1r", 0.276), ..small }));
        if pack == 2 { b.v("#cells", o("vcell", 12.2)); cells = Some(b.r("#cells", "#c2", o("bms", 35.0) * 1e-3)); b.l("#c2", "#pk2", 0.3e-6); }
        if pack == 3 { b.v("#cells", o("vcell", 12.2)); b.r("#cells", "#c2", 0.035); b.l("#c2", "#c3", 0.3e-6); b.d("#c3", "#pk2", ClampModel::rectifier(0.6, 2e-3)); } }
    for x in ["SW_UV", "OV12_OFF", "OV12_ON", "OV12_PB", "OV12_PC", "OV12_A", "OV12_B", "SW_DV", "WB_SW", "SW_G", "VSYS_OR"].iter().copied().chain(if drawn { vec!["OV12_CMP", "OV12_QB", "OV12_SNS_A", "SW_UV_A"] } else { vec![] }) { b.r(x, "GND", 1e9); }

    // Starting voltages.
    let p0 = o("p", 15.0); let v0 = o("vload", 12.1);
    let r988 = if parts.iter().any(|p| p.refdes == "R988") { val("R988") } else { 0.0 }; let uvp = vin * val("R904") / (val("R903") + r988 + val("R904")); let r987 = if parts.iter().any(|p| p.refdes == "R987") { val("R987") } else { 0.0 }; let ovi = vin / (val("R905") + r987 + val("R906")); let ovp = ovi * val("R906");
    let live = run != "plug" && run != "cold"; let cold = run == "cold"; let vp = o("vp", if cold { if pack == 2 { o("vcell", 12.2) } else { 0.0 } } else { 12.1 }); let z = |x: f64| if live { x } else { 0.0 };
    let init = |s: &str| -> f64 { if run == "hold" { match s { "OV12_ON" => return 0.65, "OV12_OFF" => return 0.1, "OV12_PB" => return vin - 0.65, "OV12_PC" => return vin - 0.1, _ => {} } } match s { "VWIDE" | "#esr VWIDE" | "#bw" => z(vin), "V12" | "#esr V12" | "#bulk" => if live { v0 } else { 0.0 }, "VSYS_OR" | "#esr VSYS_OR" => if cold { vp } else { z(v0 - 0.02) }, "V48F" | "SW48_D" | "OV12_PB" => z(vin), "OV12_OFF" => z(vin), "SW_UV" => z(uvp), "SW_UV_A" => z(uvp * (val("R904") + r988) / val("R904")), "SW_OV" => z(ovp), "SW_OV_A" => z(ovi * (val("R906") + r987)), "SW_G" => z(vin + 12.0), "SW_DV" => z(vin + 11.4), "#pk2" | "VBAT" => if pack > 0 || cold { vp } else { 0.0 }, _ => 0.0 } };
    let h0 = o("step", 1.0) * 20e-9; let pre: Vec<(usize, f64)> = b.pre.iter().map(|(i, x, y)| (*i, init(x) - init(y))).collect();
    let ids = b.ids.clone(); let mut e = CircuitEnv::new(b.k, h0); e.set_newton_tolerance(1e-6);
    for (i, v) in pre { e.precharge(i, v); }
    if !live { e.set_value(src, 0.0); } if cold && o("nobolt", 0.0) == 0.0 { e.set_value(bolt, o("rq", 0.005)); } if o("sv12", 0.0) > 0.0 { e.set_value(bleed[0], o("sv12", 0.0)); }
    println!("  from the netlist: {}", listed.join("; "));

    // U32.
    let (vcl, vcb, tcb) = (o("vcl", 55.0) * 1e-3, o("vcb", 105.0) * 1e-3, o("tcb", 1.2) * 1e-6);
    let (ig, gm) = (o("ig", 16.0) * 1e-6, o("gm", 0.04)); // 40 mA/V: 48 nC in the sheet's 45 us at 25 mV over the limit
    let (itm, vtm, ctm) = (o("itm", 85.0) * 1e-6, o("vtm", 4.0), val("C904"));
    let plim = 8e-6 * val("R907") * o("pl", 1.0); // V^2 across the shunt times VDS: 25 mV x 48 V at 150 kOhm
    let (uvth, ovth, tuv) = (o("uv", 2.5), 2.5, o("tuv", 11.0) * 1e-6);
    let (mut tmr, mut latched, mut off_t, mut on_t, mut enabled, mut cb_t, mut cb) = (0.0f64, false, 0.0f64, 0.0f64, live, 0.0f64, false);
    let mut late = None::<f64>;
    let t_f = if cold { 1e-6 } else { 100e-6 }; let span = o("span", 6.0) * 1e-3 + t_f;
    let (mut t, mut hit) = (0.0, false);
    let (mut m12, mut msys, mut mbat, mut i39, mut e39, mut e44, mut p44, mut i44, mut muv) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0, 0.0, 0.0f64, 0.0f64, 0.0f64);
    let (mut opened, mut why, mut starts, mut was_on, mut last15, mut ibat, mut latch_t, mut m_on, mut il, mut late_max) = (None::<f64>, "", 0u32, live, None::<f64>, 0.0f64, None::<f64>, 0.0f64, 0.0f64, 0.0f64);
    let (mut rev, mut q_open, mut u24) = (None::<f64>, None::<f64>, None::<f64>);
    let (mut out_lo, mut fell) = (f64::MAX, None::<f64>);
    let mut bled = false; let mut shed = false; let mut apart = false; let mut x12_lo = f64::MAX; let (mut ref_t, mut ref_on, mut a17, mut a15, mut each, mut end_i) = (0.0f64, false, 0.0f64, 0.0f64, vec![(0.0f64, 0.0f64); d39.len()], 0.0f64);
    let ov = o("ov", 0.0); let keep = o("keep", 15.0);
    let trace: Option<Vec<f64>> = a.get("trace").map(|t| t.split(',').map(|x| x.parse().unwrap()).collect()); let mut next = 0.0;
    // run=step: LM5145's averaged control with the board's own compensation. COMP state by the exact network would need an op-amp; one here, 6.5 MHz.
    let fb = run == "step" || run == "unplug"; let off = o("off", 1.0) * 1e-3; let (mut buck, mut ss, mut ch_on, mut ch_wait) = (true, 0.8f64, false, 0.0f64); let mut st = [0.0f64; 4]; let mut delay = std::collections::VecDeque::new(); let mut i_avg = p0 / v0;
    let volts = |v: &Vec<f64>, s: &str| ids.get(s).map_or(0.0, |i| v[*i]);
    let mut v: Vec<f64> = vec![0.0; ids.len() + 1]; for (s, i) in &ids { v[*i] = init(s); }
    let (mut pk, mut e1, mut i1, mut pk15, mut ic, mut eb, mut pb) = (0.0f64, 0.0, 0.0f64, 0.0, 0.0f64, 0.0, 0.0f64); let rb = o("bleeds", 0.0);
    let (mut awake, mut from136, mut mcon) = (0.0f64, None::<f64>, 0.0f64); let mut e_sh = 0.0; let mut b15 = 0.0f64;
    while t < span {
        let h = if cold && latch_t.is_none_or(|x| t > x + 200e-6) && volts(&v, "V12") < 12.0 { h0 * 10.0 } else if run == "short" && t > t_f + 3e-3 { h0 * 2.5 } else { h0 };
        e.set_dt(h);
        let vsys = volts(&v, "VSYS_OR");
        if live {
            if ov > 0.0 && u24.is_none() && vsys > ov { u24 = Some(t); }
            if t > 1e-6 && vsys < o("cut", 0.0) { shed = true; } let p = if shed { 0.2 } else if run == "step" && t >= t_f { keep } else if u24.is_some_and(|x| t > x + 5e-6) { keep.min(p0) } else { p0 };
            e.set_value(load, if vsys > 1.0 { p / vsys.max(7.0) } else { 0.0 });
            if !fb { e.set_value(hold, if t < t_f { p0 / v0 } else { 0.0 }); }
        }
        if fb {
            // LM5145: ramp of VIN/15, COMP 0 to 5 V, 6.5 MHz amplifier, 1.9 us delay, diode emulation (pin 8 at GND), about 9 A at most, UVLO 10 V up and 9 V down, soft start from C10.
            let (x, vw) = (volts(&v, "V12"), volts(&v, "VWIDE"));
            let (r1, r3, c3, r2, c1, c2) = (val("R13"), val("R18"), val("C28"), val("R15"), val("C11"), val("C12")); let r14 = 0.8 / ((v0 - 0.8) / r1);
            if t == 0.0 { st = [x - 0.8, x / 15.0 - 0.8, x / 15.0 - 0.8, x / 15.0]; }
            let frac = val("R11") / (val("R10") + val("R11"));
            if buck && (vw * frac < 1.08 || (o("pgd", 1.0) > 0.0 && !was_on)) { buck = false; } else if !buck && vw * frac > 1.2 && (o("pgd", 1.0) == 0.0 || (was_on && volts(&v, "SW48_D") - vw < 1.25)) { buck = true; ss = 0.0; }
            if buck { ss = (ss + 10e-6 / val("C10") * h).min(0.8); } else { ss = 0.0; }
            let n = (h / 4e-9).ceil() as usize; let q = h / n as f64;
            for _ in 0..n { let f = st[3] - st[2]; let i3 = (x - f - st[0]) / r3; let i2 = (st[2] - st[1]) / r2; let sum = (x - f) / r1 + i3 - f / r14 + i2;
                st[0] += i3 / c3 * q; st[1] += i2 / c1 * q; st[2] -= sum / c2 * q; st[3] = (st[3] + 4.08e7 * (ss - (st[3] - st[2])) * q).clamp(0.0, 5.0); st[2] = st[2].clamp(-20.0, 20.0); }
            delay.push_back(st[3]); while delay.len() as f64 * h > 1.9e-6 { delay.pop_front(); } let u = delay[0];
            let l = val("L1").max(10e-6) * o("l1", 1.0); let drive = if buck { (15.0 * u).clamp(0.0, 0.95 * vw.max(0.0)) } else { 0.0 };
            i_avg = (i_avg + (drive - x - 17.5e-3 * i_avg) / l * h).clamp(0.0, 9.0); e.set_value(hold, i_avg);
            let duty = if vw > 1.0 { drive / vw } else { 0.0 }; e.set_value(suck, i_avg * duty);
        }
        if run == "unplug" { let y = t - t_f; let gone = y >= 0.0 && (y < off || (y - off) < 1.5 * 2.0 * 50e-6 && ((y - off) / 50e-6).fract() > 0.6); if gone != apart { apart = gone; e.set_value(touch, if gone { 1e5 } else { o("rs", 0.04) }); e.mark_discontinuity(); }
            let up = volts(&v, "VBAT") - vsys > if ch_on { -0.01 } else { 0.02 }; if up != ch_on { ch_wait += h; if ch_wait > 0.75e-6 { ch_on = up; ch_wait = 0.0; e.set_value(ch, if up { 1.2e-3 } else { 1e8 }); e.mark_discontinuity(); } } else { ch_wait = 0.0; } }
        if run == "short" && !hit && t >= t_f { hit = true; e.set_value(bolt, o("rq", 0.005)); e.mark_discontinuity(); }
        if hit && run == "short" && o("q2", 0.0) > 0.0 && t > t_f + o("q2", 0.0) * 1e-6 && t < t_f + o("q2", 0.0) * 1e-6 + 2.0 * h { e.set_value(low, 0.012); e.mark_discontinuity(); }
        if let Some(id) = drive { let high = volts(&v, "V12") > vref; ref_t = if high { ref_t + h } else { 0.0 }; let want = high && ref_t > o("tref", 1.0) * 1e-6; if want != ref_on { ref_on = want; e.set_value(id, if want { o("drv", 1e3) } else { 1e8 }); e.mark_discontinuity(); } }
        if !live && !hit && t >= 1e-6 { hit = true; e.set_value(src, vin); e.mark_discontinuity(); }
        // U42: supply over 1.7 V for tstart, then INB over its threshold for tref pulls OUTB low; 28 us to let go, 5.5 mV of hysteresis.
        if let Some((id, sns)) = &cmp { let up = volts(&v, "V12") > 1.7; awake = if up { awake + h } else { 0.0 }; let x = volts(&v, sns); let th = o("vth", 0.403) - if ref_on { 5.5e-3 } else { 0.0 }; let want = awake > o("tstart", 155.0) * 1e-6 && x > th; ref_t = if want != ref_on { ref_t + h } else { 0.0 };
            if ref_t > if want { o("tref", 9.9) } else { 28e0 } * 1e-6 || (ref_on && !up) { ref_on = want && up; ref_t = 0.0; e.set_value(*id, if ref_on { 100.0 } else { 1e9 }); e.mark_discontinuity(); } }
        if run == "hold" && t > 1e-3 { e.set_value(src, vin - (vin - 5.0) * ((t - 1e-3) / (span - 1.2e-3)).min(1.0)); }
        if run == "plug" && o("nb", 0.0) > 0.0 { let x = (t - 1e-6) / (o("bper", 20.0) * 1e-6); if x >= 0.0 { let open = x < o("nb", 0.0) && x.fract() > o("bon", 0.5); if open != apart { apart = open; e.set_value(touch, if open { 1e5 } else { o("rs", 0.04) }); e.mark_discontinuity(); } } }
        if o("early", 0.0) > 0.0 && opened.is_some_and(|x| t > x + 100e-6) && a15 > 0.0 && volts(&v, "V12") < 14.0 && volts(&v, "VWIDE") < 14.0 { break }
        if let Some(x) = latch_t { if !bled && t > x + 10e-6 { bled = true; if o("bleed", 0.0) > 0.0 { e.set_value(bleed[0], o("bleed", 0.0)); } if o("bleeds", 0.0) > 0.0 { e.set_value(bleed[2], o("bleeds", 0.0)); } if o("bleedc", 0.0) > 0.0 { e.set_value(bleed[1], o("bleedc", 0.0)); } e.mark_discontinuity(); } }
        // --- U32, on the voltages of the last step
        let (v48, sd, out, gt) = (volts(&v, "V48F"), volts(&v, "SW48_D"), volts(&v, "VWIDE"), volts(&v, "SW_G"));
        let vs = v48 - sd; let vds = (sd - out).max(0.05);
        let good = volts(&v, "SW_UV") > uvth && volts(&v, "SW_OV") < ovth && v48 > 7.6;
        if good { on_t += h; off_t = 0.0; } else { off_t += h; on_t = 0.0; }
        if enabled && off_t > tuv { enabled = false; latched = false; tmr = 0.0; }
        if !enabled && on_t > 55e-6 { enabled = true; }
        cb_t = if vs > vcb { cb_t + h } else { 0.0 }; if cb_t >= tcb { cb = true; } if vs < vcb { cb = false; }
        let lim = vcl.min(plim / vds); let on = enabled && !latched;
        if on && (cb || vs > 0.97 * lim) { tmr += itm / ctm * h; } else { tmr = (tmr - 2.5e-6 / ctm * h).max(0.0); }
        if on && tmr >= vtm { let x = *late.get_or_insert(t); if t - x > 12e-6 { latched = true; late = None; if why.is_empty() { why = "its timer"; } } }
        let want = if cb && on { -o("ibr", 110.0) * 1e-3 } else if !on { -o("isk", 2.0) * 1e-3 } else { let up = if gt - out > 12.0 { 0.0 } else { ig }; (up - gm * (vs - lim).max(0.0)).max(-2e-3) };
        e.set_value(gate, if want < 0.0 && gt < 0.3 { 0.0 } else { want });
        if was_on && !on { if run == "short" && t < t_f { println!("  FAIL: U32 was off before the short"); std::process::exit(1) } opened.get_or_insert(t); if why.is_empty() { why = "UVLO"; } }
        if !was_on && on && t > t_f { starts += 1; }
        was_on = on;
        // --- U15 and Q15: opens 0.75 us after the current turns round
        if run == "short" && q15 == "works" && (pack >= 2 || o("chon", 0.0) > 0.0) && q_open.is_none() { if vsys - volts(&v, "VBAT") > o("rth", 11.0) * 1e-3 { let x = *rev.get_or_insert(t); if t - x > o("dlag", 0.75) * 1e-6 { q_open = Some(t); e.set_value(ch, 1e8); e.mark_discontinuity(); } } else { rev = None; } }
        let ob = e.step(); if !ob.converged { println!("  FAIL: the solver gave up at {:.2} us", (t - t_f) * 1e6); std::process::exit(1) }
        t += h; v.clone_from(&ob.node_voltages); let i = &ob.device_currents;
        let (x12, xs, xb) = (volts(&v, "V12"), volts(&v, "VSYS_OR"), volts(&v, "VBAT"));
        m_on = m_on.max(volts(&v, "OV12_ON")); let q60 = volts(&v, "OV12_OFF") < 2.0 && volts(&v, "V48F") > 5.0;
        if q60 && t > 5e-6 { latch_t.get_or_insert(t); }
        if x12 > 13.6 && from136.is_none() { from136 = Some(t); } mcon = mcon.max(i[touch].abs()); e_sh += i[shunt] * i[shunt] * val("R908") * h;
        if t > t_f || run == "plug" {
            m12 = m12.max(x12); msys = msys.max(xs); mbat = mbat.max(xb); muv = muv.max(volts(&v, "V48F"));
            if volts(&v, "#pk2") > 19.0 { over19[0] += h; } if xb > 19.0 { over19[1] += h; }
            if let Some(d) = d1 { let x = volts(&v, "#pk2"); let c = (-i[d]).max(0.0); pk = pk.max(x); i1 = i1.max(c); e1 += c * x * h; if x > 15.0 { pk15 += h; } } if let Some(c) = cells { ic = ic.max(-i[c]); } if bled && rb > 0.0 { let p = xs * xs / rb; pb = pb.max(p); eb += p * h; }
            for (x, d) in each.iter_mut().zip(&d39) { let c = (-i[*d]).max(0.0); x.0 = x.0.max(c); x.1 += c * x12 * h; }
            x12_lo = x12_lo.min(x12); if x12 > 17.0 { a17 += h; } if x12 > 15.0 { a15 += h; }
            let c: f64 = d39.iter().map(|d| (-i[*d]).max(0.0)).sum(); end_i = c; i39 = i39.max(c); e39 += c * x12 * h; il = il.max(i[coil]);
            let p = (volts(&v, "SW48_D") - volts(&v, "VWIDE")) * i[q44]; e44 += p.max(0.0) * h; p44 = p44.max(p); i44 = i44.max(-i[shunt]).max(i[shunt]);
            if xb > 15.0 { last15 = Some(t); b15 += h; }
            ibat = ibat.max(if q15 == "shorted" || pack >= 2 || o("chon", 0.0) > 0.0 { (-i[ch]).max(0.0) } else { 0.0 });
            if opened.is_some_and(|x| t > x + 200e-6) { late_max = late_max.max(i[q44].abs()); }
            out_lo = out_lo.min(x12); if x12 < 15.0 && fell.is_none() && m12 > 15.0 { fell = Some(t); } else if x12 > 15.0 { fell = None; }
        }
        if run == "hold" && latch_t.is_some() && !q60 && fell.is_none() { fell = Some(volts(&v, "V48F")); break }
        if let Some(w) = &trace { let y = (t - t_f) * 1e6; if y >= w[0] && y <= w[1] && y >= next { next = y.max(w[0]) + w[2];
            println!("  {y:9.2} us  48F {:6.2} UV {:5.2} g-s {:6.2}  Q44 {:6.2} A  WIDE {:6.2}  L1 {:6.1} A  V12 {x12:6.2} SYS {xs:6.2} BAT {xb:6.2}  D39 {:6.1} A  ON {:5.2} OFF {:6.2}  tmr {tmr:4.2} {}{}{}", volts(&v, "V48F"), volts(&v, "SW_UV"), volts(&v, "SW_G") - volts(&v, "VWIDE"), i[q44], volts(&v, "VWIDE"), i[coil], -i[d39[0]], volts(&v, "OV12_ON"), volts(&v, "OV12_OFF"), if on { "on" } else { "off" }, if cb { " CB" } else { "" }, if latched { " latched" } else { "" }); } }
    }
    let us = |x: Option<f64>| x.map_or("never".into(), |x| format!("{:.0} us", (x - t_f) * 1e6));
    if (run == "short" || cold) && pack > 0 { println!("  pack output: peak {pk:.2} V, over 19 V for {:.1} us (contact {:.1} us), over 15 V for {:.0} us, {:.2} V at the end | D1 {i1:.1} A, {:.2} mJ | into the cells at most {ic:.1} A | 27 ohm: {pb:.1} W at first, {:.1} mJ by the end", over19[0] * 1e6, over19[1] * 1e6, pk15 * 1e6, volts(&v, "#pk2"), e1 * 1e3, eb * 1e3); }
    if drawn && (run == "short" || cold) { println!("  13.6 V at {}, U32 open {} after that | contact at most {mcon:.1} A, R908 {:.2} mJ | latch still {}", us(from136), match (from136, opened) { (Some(a), Some(b)) => format!("{:.1} us", (b - a) * 1e6), _ => "-".into() }, e_sh * 1e3, if volts(&v, "OV12_OFF") < 2.0 { "closed" } else { "OPEN" }); }
    match run {
        "short" | "cold" => println!("  = V12 {m12:.2} VSYS {msys:.2} D39 {i39:.0} A {:.1} mJ (each {}, still {end_i:.2} A at the end), V12 over 17 V {:.0} us, over 15 V {:.0} us | Q44 {i44:.1} A {:.0} W {:.1} mJ | L1 {il:.0} A | latch {} | U32 opens {} by {why}, starts again {starts}x, later current {late_max:.3} A | V12 under 15 V {} | contact {mbat:.2} V, over 15 V until {} ({:.0} us in all), {ibat:.1} A back into it", e39 * 1e3, each.iter().map(|x| format!("{:.0} A {:.1} mJ", x.0, x.1 * 1e3)).collect::<Vec<_>>().join(" + "), a17 * 1e6, a15 * 1e6, p44, e44 * 1e3, us(latch_t), us(opened), us(fell), us(last15), b15 * 1e6),
        "hold" => println!("  = latch held down to V48F {}", fell.map_or(format!("the end, {:.1} V", volts(&v, "V48F")), |x| format!("{x:.1} V"))),
        _ => println!("  = {}V12 {m12:.2} (lowest {x12_lo:.2}) V48F {muv:.1} | OV12_ON at most {m_on:.3} V | latch {}", if run == "unplug" { if shed { "LOAD SHED, " } else if was_on { "rides through, " } else { "U32 OFF, " } } else { "" }, latch_t.map_or("stays open".into(), |x| format!("CLOSES at {:.1} us", x * 1e6))),
    }
}
