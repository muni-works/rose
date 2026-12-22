//! `run=lv`: a short on hart-bms-lv's output, and what its AFE and charger pins see below B-.
use crate::loon::{number, Part};
use crate::{small_diode, Opt};
use vcad_ecad_sim::circuit::board::BoardBuilder;
use vcad_ecad_sim::circuit::{Device, MosfetModel, Polarity};
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice, SwitchModel};

pub fn run(o: &Opt, parts: &[Part]) -> Result<(), String> {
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
    r!("#cells", "#c1", (o.r - shunt - 0.012 - 3e-3).max(1e-3)); l!("#c1", "B_PROT", o.l * o.cell);
    let sh = r!("GND", "B_NEG", shunt);
    // The load loop: wiring, then the short.
    l!("VBAT_OUT", "#x", o.l * (1.0 - o.cell)); r!("#x", "#y", 3e-3);
    let bolt = r!("#y", "GND", 1e6);
    let mut fets = vec![];
    for (q, g, s) in [("Q1", "CHG_G", "B_PROT"), ("Q2", "DSG_G", "VBAT_OUT")] {
        let gi = format!("{q}#g"); r!(g, &gi, 1.8);
        let (d, gg, ss) = (n!("FET_MID"), n!(&gi), n!(s));
        // CSD17578Q5A: 44 S at 10 A, 1.5 V threshold, 5.9 mOhm at 10 V, 1170/136/58 pF at 15 V, 30 V.
        let id = b.add(Device::Mosfet { d, g: gg, s: ss, model: MosfetModel { kp: 20.0, vt0: (if o.slow { 1.3 } else if o.vth != 3.0 { o.vth } else { 1.7 }) - 4e-3 * (o.tj - 25.0), lambda: 0.0, polarity: Polarity::N } });
        let body = b.add(Device::Power(PowerDevice::Clamp { a: ss, k: d, model: ClampModel { v_br: 32.0, i_test: 1e-3, r_br: 0.02, v_f0: 0.72, r_f: 5e-3 } }));
        let more = if o.slow { 1.3 } else { 1.0 }; c!(&gi, s, 1110e-12 * more);
        b.add(Device::Power(PowerDevice::Mlcc { p: d, n: gg, model: MlccModel { c0: 400e-12 * more, c_inf: 45e-12 * more, v_half: 2.5 } }));
        c!("FET_MID", s, 100e-12);
        fets.push((id, body));
    }
    r!("AFE_CHG", "CHG_G", val("R16")); r!("AFE_DSG", "DSG_G", val("R18")); r!("DSG_G", "VBAT_OUT", val("R19")); r!("CHG_G", "B_PROT", val("R17"));
    // SMBJ15A: 16.7 V, 24.4 V at 24.6 A; forwards 0.8 V and 20 mOhm (vfd1 changes the slope).
    let (a, k) = (n!("GND"), n!("VBAT_OUT"));
    let d1 = b.add(Device::Power(PowerDevice::Clamp { a, k, model: ClampModel { v_f0: 0.8, r_f: o.vfd1, ..ClampModel::tvs(16.7, 1e-3, 24.4, 24.6) } }));
    // Tries: fw= a Schottky across the output (its slope in Ohm), pull=1 a third BAS21 from NEG_CLAMP to the DSG pin.
    if o.fw > 0.0 { b.add(Device::Power(PowerDevice::Clamp { a, k, model: ClampModel::rectifier(0.42, o.fw) })); }
    if o.pull > 0.0 { small_diode(&mut b, "NEG_CLAMP", "AFE_DSG", o.tj, o.dc, 0.0); }
    r!("VBAT_OUT", "#c17", 5e-3); c!("#c17", "GND", val("C17") * 0.6);
    // PACK and LD, and their clamp.
    r!("VBAT_OUT", "AFE_PACK", val("R20")); r!("VBAT_OUT", "AFE_LD", val("R21"));
    r!("AFE_PACK", "B_NEG", 1e6); r!("AFE_LD", "B_NEG", 1e6);
    let v33 = n!("+3V3"); let s33 = b.add(Device::VSource { p: v33, n: 0, v: 3.3 });
    r!("+3V3", "NEG_CLAMP", val("R56")); c!("NEG_CLAMP", "B_NEG", val("C57"));
    small_diode(&mut b, "NEG_CLAMP", "B_NEG", o.tj, o.dc, o.mis); small_diode(&mut b, "NEG_CLAMP", "AFE_PACK", o.tj, o.dc, 0.0); small_diode(&mut b, "NEG_CLAMP", "AFE_LD", o.tj, o.dc, 0.0);
    // Charger output, wired as the file has it. Q7 on: 50 mOhm (a real one limits near 30 A). Off: its body diode, drain to source.
    let net = |r: &str, k: &str| parts.iter().find(|p| p.refdes == r).and_then(|p| p.pins.get(k)).unwrap_or_else(|| panic!("{r}.{k}: not in the file")).clone();
    if o.q7 { r!(&net("Q7", "2"), &net("Q7", "3"), 0.05); } else { let (x, y) = (n!(&net("Q7", "3")), n!(&net("Q7", "2"))); b.add(Device::Power(PowerDevice::Clamp { a: x, k: y, model: ClampModel::rectifier(0.7, 0.05) })); }
    for x in ["C52", "C53"] { let m = format!("#{x}"); r!(&net(x, "1"), &m, 5e-3); c!(&m, &net(x, "2"), val(x) * 0.5); }
    for x in ["R50", "R51", "R52"] { r!(&net(x, "1"), &net(x, "2"), val(x)); }
    for x in ["C54", "C55", "C56"] { c!(&net(x, "1"), &net(x, "2"), val(x)); }
    if o.charge > 0.0 { let k = n!("CHG_VSYS"); b.add(Device::ISource { p: 0, n: k, i: o.charge }); }
    // Shunt filter.
    r!("GND", "AFE_SRN", val("R14")); r!("B_NEG", "AFE_SRP", val("R13")); c!("AFE_SRP", "AFE_SRN", val("C14")); c!("AFE_SRP", "B_NEG", val("C15")); c!("AFE_SRN", "B_NEG", val("C16"));
    // AFE drivers: on, BAT + 11 V behind 2.5 k; DSG off, 45 Ohm to VSS while the pin is above LD; CHG off, 1 k to BAT.
    let cp = n!("#cp"); b.add(Device::VSource { p: cp, n: 0, v: o.pack + 11.0 });
    let sw = |r: f64, on: bool| SwitchModel { r_on_25: r, alpha: 0.0, t_j: 25.0, r_off: 1e8, diode: ClampModel::rectifier(1e6, 1.0), on };
    let (dsg, chg, bp) = (n!("AFE_DSG"), n!("AFE_CHG"), n!("B_PROT"));
    let mut add = |d, s, r, on| b.add(Device::Power(PowerDevice::Switch { d, s, model: sw(r, on) }));
    let (don, doff, con, coff) = (add(cp, dsg, 2500.0, true), add(dsg, 0, o.r_afe, false), add(cp, chg, 2500.0, true), add(chg, bp, 1000.0, false));
    let mut b = b.build(1e-9);
    let g = o.pack + 11.0;
    b.precharge(&[("#cells", o.pack), ("#c1", o.pack), ("B_PROT", o.pack), ("FET_MID", o.pack), ("VBAT_OUT", o.pack), ("#x", o.pack), ("#y", o.pack), ("#c17", o.pack), ("CHG_VSYS", o.pack), ("#C52", o.pack), ("#C53", o.pack), ("CHG_SRN", o.pack), ("CHG_BAT", o.pack), ("CHG_SRN_PIN", o.pack), ("CHG_SRP_PIN", o.pack), ("AFE_PACK", o.pack), ("AFE_LD", o.pack), ("+3V3", 3.3), ("NEG_CLAMP", 0.55), ("#cp", g), ("AFE_CHG", g), ("AFE_DSG", g), ("CHG_G", g), ("DSG_G", g), ("Q1#g", g), ("Q2#g", g)]);
    let h = 5e-9 * o.step;
    let put = |b: &mut vcad_ecad_sim::circuit::board::Board, id: usize, x: f64| { if b.env().value(id) != Some(x) { b.env().set_value(id, x); b.env().mark_discontinuity(); } };
    // Settle the slow nodes with long steps first.
    for _ in 0..4000 { b.step(1e-6).map_err(|e| format!("{e} (settling)"))?; }
    println!("  before the short: NEG_CLAMP {:.3} V, PACK {:.2} V, DSG {:.1} V", b.volts("NEG_CLAMP").unwrap(), b.volts("AFE_PACK").unwrap(), b.volts("AFE_DSG").unwrap());
    put(&mut b, bolt, 1e-3); if o.drop { put(&mut b, s33, 0.0); }
    let watch = ["VBAT_OUT", "AFE_PACK", "AFE_LD", "AFE_DSG", "DSG_G", "CHG_SRN_PIN", "CHG_SRP_PIN"];
    let mut low = watch.map(|_| (0.0f64, 0.0f64));
    let (mut pw, mut iq2, mut diff) = (0.0f64, 0.0f64, 0.0f64); let (mut t, mut over, mut off, mut peak, mut vds, mut id1, mut ed1, mut eq2, mut gone, mut hold) = (0.0, None::<f64>, None::<f64>, 0.0f64, 0.0f64, 0.0f64, 0.0, 0.0, 0.0, 0.0f64);
    let mut next = 0.0;
    while t < off.unwrap_or(400e-6) + 250e-6 {
        b.step(h).map_err(|e| format!("{e} (t = {:.3} us)", t * 1e6))?; t += h;
        let cur = b.env().observe().device_currents;
        let v = |x: &str| b.volts(x).unwrap();
        let i = cur[sh];
        peak = peak.max(i);
        if i.abs() > 1.0 { gone = t; }
        diff = diff.max((v("CHG_SRP_PIN") - v("CHG_SRN_PIN")).abs()); for (q, x) in low.iter_mut().zip(watch) { let y = v(x); q.0 = q.0.min(y); if y < -0.3 { q.1 += h; } }
        let w = v("FET_MID") - v("VBAT_OUT"); vds = vds.max(w); let iq = cur[fets[1].0] - cur[fets[1].1];
        if w > 2.0 { eq2 += w * iq * h; pw = pw.max(w * iq); iq2 = iq2.max(iq); }
        if v("VBAT_OUT") < 0.0 && off.is_some() { hold = hold.max(cur[fets[1].0]); }
        let f = cur[d1]; if f > 0.0 { id1 = id1.max(f); ed1 += f * -(v("VBAT_OUT") - v("GND")) * h; }
        if off.is_none() { if v("AFE_SRN") - v("AFE_SRP") > 0.08 * o.acc { over.get_or_insert(t); } if over.is_some_and(|x| t - x >= o.delay) { off = Some(t); } }
        let pull = off.is_some() && v("AFE_DSG") > v("AFE_LD") - 0.2;
        if let Some((a, z, e)) = o.trace { let y = t - off.unwrap_or(t); if off.is_some() && y >= a && y < z && t >= next { next = t + e; println!("    off + {:6.2} us: I {i:6.1}  OUT {:6.2}  DSG {:6.3}  gate {:6.2}  LD {:6.3}  D1 {f:5.1} A  Q2 {:5.1} A", y * 1e6, v("VBAT_OUT"), v("AFE_DSG"), v("DSG_G"), v("AFE_LD"), cur[fets[1].0]); } }
        let on = off.is_none() as u8 as f64;
        put(&mut b, don, on); put(&mut b, doff, pull as u8 as f64); put(&mut b, con, on); put(&mut b, coff, 1.0 - on);
    }
    let off = off.ok_or("no trip in 400 us")?;
    println!("  peak {peak:.0} A, DSG off at {:.1} us, current gone at {:.1} us; Q2 VDS {vds:.1} V, {:.1} mJ; D1 forwards {id1:.0} A, {:.2} mJ; Q2 still carries {hold:.1} A with the output below B-", off * 1e6, gone * 1e6, eq2 * 1e3, ed1 * 1e3);
    // CSD17578Q5A sheet: 132 A pulsed; figure 10 at 10 us: 4 A at 30 V, falling as V^-1.5. Shorter pulses by the square root of time, which the sheet does not give.
    let tp = eq2 / pw.max(1.0); let vq = pw / iq2.max(1.0); let line = (4.0 * (30.0 / vq).powf(1.5) * (10e-6 / tp.min(10e-6)).sqrt()).min(132.0) * ((150.0 - o.tj) / 125.0);
    let share = iq2 / line;
    println!("  Q2 while switching: {iq2:.0} A, {:.1} kW, like {:.1} us at {vq:.0} V; safe area {share:.1} of the limit; peak current {:.1} of its 132 A{}", pw / 1e3, tp * 1e6, peak / 132.0, if share > 1.0 || peak > 132.0 { "  FAIL" } else { "" });
    println!("  SRP to SRN: at most {diff:.2} V, limit 0.5{}", if diff > 0.5 { "  FAIL" } else { "" });
    let mut bad = (diff > 0.5) as i32 + (share > 1.0 || peak > 132.0) as i32;
    for (x, q) in watch.iter().zip(low) {
        let pin = ["AFE_PACK", "AFE_LD", "AFE_DSG", "CHG_SRN_PIN", "CHG_SRP_PIN"].contains(x);
        let fail = pin && q.0 < -0.3; bad += fail as i32;
        println!("  {x}: lowest {:.3} V{}{}", q.0, if q.1 > 0.0 { format!(", below -0.3 V for {:.2} us", q.1 * 1e6) } else { String::new() }, if fail { "  FAIL" } else { "" });
    }
    if bad > 0 { Err(format!("{bad} limits failed")) } else { Ok(()) }
}
