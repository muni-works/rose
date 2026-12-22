//! hart-bms-hv power path: short circuit, overvoltage latch. Built from the loon netlist.
//! Every number it prints is predicted.
mod loon;
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::board::{Board, BoardBuilder};
use vcad_ecad_sim::circuit::margin::{Recorder, Sample, SoaLine, Stress};
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice, SwitchModel};
use vcad_ecad_sim::circuit::{BjtModel, Device, MosfetModel, Polarity};

#[derive(Clone)]
struct Opt {
    max: bool, r: f64, l: f64, cell: f64, pack: f64, delay: f64, tj: f64, slow: bool, beta: f64, r_afe: f64,
    step: f64, run: String, on: f64, load: f64, tvs: f64, slow_at: String, open: String, count: Option<f64>, vth: f64, fw: f64, extra: f64, leak: f64, hv: bool, level: f64, nf: usize, aq: f64, filt: f64, acc: f64, cut: bool, pull: f64, vfd1: f64, set: BTreeMap<String, f64>, trace: Option<(f64, f64, f64)>,
}

struct Fet { id: usize, body: usize, d: String, s: String, g: String, soa: Recorder, e: f64, i: f64, v: f64, vlin: f64, w: f64, t_lin: f64, foster: [f64; 5], hot: f64, vgs: (f64, f64), ea: f64, hv: bool }

/// Single-pulse Zth(jc) of IPT015N10N5 (maximum curve, diagram 4) as five RC stages.
const ZTH: [(f64, f64); 5] = [(4.4e-3, 3e-6), (10e-3, 30e-6), (40e-3, 300e-6), (150e-3, 3e-3), (195e-3, 30e-3)];

fn soa() -> Vec<SoaLine> {
    let l = |t, p: &[(f64, f64)]| SoaLine { t, points: p.to_vec() };
    vec![l(1e-6, &[(0.1, 1412.), (72., 1412.), (100., 1000.)]), l(1e-5, &[(0.1, 1412.), (14., 1412.), (70., 290.), (100., 150.)]),
         l(1e-4, &[(0.1, 1412.), (4., 1300.), (20., 270.), (100., 10.)]), l(1e-3, &[(0.1, 700.), (2., 650.), (6., 240.), (100., 0.8)]),
         l(1e-2, &[(0.1, 480.), (1.4, 480.), (2.8, 270.), (100., 0.2)])]
}

/// IPT034N15NM6 rev 1.0, diagrams 3 and 4, read by eye.
const ZTH_HV: [(f64, f64); 5] = [(9e-3, 6e-6), (28e-3, 60e-6), (130e-3, 0.8e-3), (160e-3, 5e-3), (180e-3, 40e-3)];
fn soa_hv() -> Vec<SoaLine> {
    let l = |t, p: &[(f64, f64)]| SoaLine { t, points: p.to_vec() };
    vec![l(1e-6, &[(0.1, 776.), (90., 776.), (150., 480.)]), l(1e-5, &[(0.1, 776.), (17., 776.), (125., 105.), (150., 73.)]),
         l(1e-4, &[(0.1, 680.), (5.5, 680.), (35., 105.), (150., 5.8)]), l(1e-3, &[(0.1, 360.), (3., 360.), (10.5, 105.), (150., 0.5)]),
         l(1e-2, &[(0.1, 245.), (2., 245.), (4.8, 100.), (150., 0.1)])]
}
fn lines(hv: bool) -> Vec<SoaLine> { if hv { soa_hv() } else { soa() } }

struct Sim { b: Board, fets: BTreeMap<String, Fet>, clamps: Vec<(String, usize, String, String, f64, f64, f64)>, bolt: usize, dsg: [usize; 2], chg: [usize; 2], count: usize, t: f64, tj: f64, shunt: f64, peak_i: f64, next: f64, trace: Option<(f64, f64, f64)>, fw: Option<usize>, fw_i: (f64, f64), bad: Vec<String> }

fn build(o: &Opt, parts: &[loon::Part]) -> Sim {
    let mut b = BoardBuilder::new(&[], vec![], "B_NEG").unwrap();
    let mut fets = BTreeMap::new();
    let mut clamps = vec![];
    let diode = |b: &mut BoardBuilder, a: &str, k: &str, m: ClampModel| { let (a, k) = (b.net(a), b.net(k)); b.add(Device::Power(PowerDevice::Clamp { a, k, model: m })) };
    let zener = |v: f64, r: f64| ClampModel { v_br: v, i_test: 2e-3, r_br: r, v_f0: 0.7, r_f: 1.0 };
    let cap = |b: &mut BoardBuilder, p: &str, n: &str, c: f64| { let (p, n) = (b.net(p), b.net(n)); b.add(Device::Capacitor { p, n, c }) };
    let keep = |r: &str| { // the parts these runs need; the rest of the board is left out
        let n: u32 = r[1..].parse().unwrap_or(0);
        match r.as_bytes()[0] { b'R' => matches!(n, 2..=3 | 23 | 25 | 30..=39 | 77..=90), b'C' => matches!(n, 22 | 60..=62), b'D' => matches!(n, 1 | 7..=10 | 12..=23), b'Q' => matches!(n, 1..=8 | 11..=16), _ => false }
    };
    let left: Vec<&str> = parts.iter().map(|p| p.refdes.as_str()).filter(|r| matches!(r.as_bytes()[0], b'Q' | b'D' | b'R' | b'C' | b'U' | b'L' | b'F') && !keep(r)).collect();
    println!("  not modelled, so a fault there cannot be seen: {}", left.join(" "));
    let mut shunts = 0.0;
    for p in parts.iter().filter(|p| keep(&p.refdes)) {
        let r = p.refdes.as_str();
        let pin = |n: &str| p.pins[n].as_str();
        if !o.max && ["Q3", "Q4", "R32", "R33"].contains(&r) { continue }
        if o.nf == 2 && ["Q7", "Q8", "R36", "R37"].contains(&r) { continue }
        if o.open == r { continue }
        match r.as_bytes()[0] {
            b'R' if r == "R2" || r == "R3" => shunts += 1.0 / 1e-3,
            b'R' => {
                let slow = o.slow && r[1..].parse::<u32>().ok() == o.slow_at[1..].parse::<u32>().ok().map(|n| n + 29);
                let a = if r == "R78" && o.cut { "#cutd" } else { pin("1") };
                let (a, c) = (b.net(a), b.net(pin("2")));
                b.add(Device::Resistor { p: a, n: c, r: o.set.get(r).copied().unwrap_or_else(|| loon::number(&p.value).unwrap()) * if slow { 2.0 } else { 1.0 } });
            }
            b'C' => { let c = loon::number(&p.value).unwrap() * if r == "C60" { 1.0 } else { 0.5 }; cap(&mut b, pin("1"), pin("2"), c); }
            b'D' => {
                let v = &p.value;
                let m = if v.contains("SMDJ51A") { ClampModel::tvs(56.7 + o.tvs, 1e-3, 82.4 + o.tvs, 60.7) }
                    else if v.contains("SMDJ58A") { ClampModel { r_f: o.vfd1, ..ClampModel::tvs(67.8, 1e-3, 93.6, 32.1) } }
                    else if v.contains("16V") { zener(16.0, 10.0) } else if v.contains("C75") { zener(75.0, 60.0) } else if v.contains("C68") { zener(68.0, 60.0) }
                    else if v.contains("4148") { ClampModel::rectifier(0.6, 1.0) } else if v.contains("ES1D") { ClampModel::rectifier(0.7, 0.1) }
                    else if v.contains("BAS21") { ClampModel::rectifier(0.7, 1.5) } else { panic!("{r} {v}") };
                let (k, a) = (pin("1"), pin("2"));
                let id = diode(&mut b, a, k, m);
                if v.contains("1N4148") { cap(&mut b, a, k, 3e-12); }
                clamps.push((r.to_string(), id, a.to_string(), k.to_string(), 0.0, 0.0, 0.0));
            }
            b'Q' if r[1..].parse::<u32>().unwrap() <= 8 => {
                let slow = o.slow && r == o.slow_at;
                let hv = o.hv && r[1..].parse::<u32>().unwrap() >= 5;
                let (g, s, d) = (pin("1").to_string(), pin("2").to_string(), pin("3").to_string());
                // Rg of the die.
                let (gi, di) = (format!("{r}#g"), format!("{r}#d"));
                let (gn, gin, dn, din, sn) = (b.net(&g), b.net(&gi), b.net(&d), b.net(&di), b.net(&s));
                b.add(Device::Resistor { p: gn, n: gin, r: match (hv, slow) { (false, true) => 2.1, (false, false) => 1.4, (true, true) => 1.47, (true, false) => 0.98 } });
                let warm = 1.0 + 0.006 * (o.tj - 25.0);
                b.add(Device::Resistor { p: dn, n: din, r: if hv { 1.7e-3 } else { 0.9e-3 } * warm });
                // HV: large-signal threshold and gain from the transfer curve (100 A at 6 V, 400 A at 7.4 V); slow is 0.5 V lower, as the table's minimum.
                let vt0 = match (hv, slow) { (true, true) => 4.1, (true, false) => 4.6, (false, true) => 2.2, (false, false) => o.vth } - if hv { 4e-3 } else { 6e-3 } * (o.tj - 25.0);
                // gfs 280 S typical at 100 A gives kp = gfs^2 / 2I.
                let model = MosfetModel { kp: if hv { 102.0 } else { 392.0 } / warm, vt0, lambda: 0.0, polarity: Polarity::N };
                let id = b.add(Device::Mosfet { d: din, g: gin, s: sn, model });
                let body = b.add(Device::Power(PowerDevice::Clamp { a: sn, k: din, model: ClampModel { v_br: if hv { 150.0 } else { 100.0 }, i_test: 1e-3, r_br: 0.01, v_f0: 0.75, r_f: 1e-3 } }));
                let (ciss, qgd) = match (hv, slow) { (false, true) => (16e-9, 51e-9), (false, false) => (12e-9, 34e-9), (true, true) => (6.4e-9, 24e-9), (true, false) => (4.9e-9, 15.7e-9) };
                let (vq, ci) = if hv { (75.0f64, 25e-12) } else { (50.0, 80e-12) };
                b.add(Device::Capacitor { p: gin, n: sn, c: ciss });
                // Gate-drain charge over 0 to 50 V, falling with voltage.
                let c0 = (qgd - ci * vq) / (8.0 * (vq / 8.0).atan());
                b.add(Device::Power(PowerDevice::Mlcc { p: din, n: gin, model: MlccModel { c0: c0 + ci, c_inf: ci, v_half: 8.0 } }));
                b.add(Device::Power(PowerDevice::Mlcc { p: din, n: sn, model: MlccModel { c0: 1e-8, c_inf: 1.5e-9, v_half: 10.0 } }));
                fets.insert(r.to_string(), Fet { id, body, d: di, s, g: gi, soa: Recorder::new(Stress::Soa { lines: lines(hv) }), e: 0.0, i: 0.0, v: 0.0, vlin: 0.0, w: 0.0, t_lin: 0.0, foster: [0.0; 5], hot: 0.0, vgs: (0.0, 0.0), ea: 0.0, hv });
            }
            b'Q' => {
                let npn = p.value.contains("NPN");
                let (bn, e, c) = (pin("1"), pin("2"), pin("3"));
                let beta = if p.value.contains("FMMT") { o.beta } else { 60.0 };
                let model = BjtModel { is: if p.value.contains("FMMT") { 1e-13 } else { 1e-14 }, beta_f: beta, beta_r: 2.0, polarity: if npn { Polarity::N } else { Polarity::P } };
                let ids = (b.net(c), b.net(bn), b.net(e));
                b.add(Device::Bjt { c: ids.0, b: ids.1, e: ids.2, model });
                cap(&mut b, bn, e, 30e-12); cap(&mut b, bn, c, 8e-12);
            }
            _ => {}
        }
    }
    // Cells, wiring, load.
    let (v0, v1, bf, pp, pn, x) = (b.net("#cells"), b.net("#c1"), b.net("B_FUSED"), b.net("PACK_POS"), b.net("PACK_NEG"), b.net("#l1"));
    let cells = b.add(Device::VSource { p: v0, n: 0, v: o.pack });
    let _ = cells;
    let r_sh = 1.0 / shunts;
    let r_load = (0.12 * o.r).max(1e-3);
    let r_cell = o.r - r_load - r_sh;
    b.add(Device::Resistor { p: v0, n: v1, r: r_cell });
    b.add(Device::Inductor { p: v1, n: bf, l: o.l * o.cell });
    b.add(Device::Inductor { p: pp, n: x, l: (o.l * (1.0 - o.cell)).max(1e-9) });
    let bolt = b.add(Device::Resistor { p: x, n: pn, r: o.load });
    let y = b.net("#sh");
    b.add(Device::Resistor { p: pn, n: y, r: r_sh });
    let shunt = b.add(Device::VSource { p: y, n: 0, v: 0.0 });
    let mut fw = None;
    if o.fw > 0.0 { fw = Some(b.add(Device::Power(PowerDevice::Clamp { a: pn, k: pp, model: ClampModel::rectifier(0.7, o.fw) }))); }
    for k in 0..o.extra as usize { let id = diode(&mut b, "B_NEG", "B_FUSED", ClampModel::tvs(56.7 + o.tvs, 1e-3, 82.4 + o.tvs, 60.7)); clamps.push((format!("D21+{k}"), id, "B_NEG".into(), "B_FUSED".into(), 0.0, 0.0, 0.0)); }
    if o.cut {
        // Q21 ZXMP10A13F: source on the AFE, body diode carries the turn-off current. Q22 MMBT5401 holds it off from LAT_N.
        let (s, d, g, pp, bb, ln) = (b.net("AFE_DSG"), b.net("#cutd"), b.net("#cutg"), b.net("PACK_POS"), b.net("#cutb"), b.net("LAT_N"));
        b.add(Device::Mosfet { d, g, s, model: MosfetModel { kp: 0.14, vt0: -3.0, lambda: 0.0, polarity: Polarity::P } });
        diode(&mut b, "#cutd", "AFE_DSG", ClampModel::rectifier(0.7, 0.3));
        cap(&mut b, "#cutg", "AFE_DSG", 130e-12); cap(&mut b, "#cutg", "#cutd", 12e-12); cap(&mut b, "#cutd", "PACK_POS", 12e-12);
        diode(&mut b, "#cutg", "AFE_DSG", zener(15.0, 30.0));
        b.add(Device::Resistor { p: g, n: pp, r: 470e3 });
        b.add(Device::Bjt { c: g, b: bb, e: s, model: BjtModel { is: 1e-14, beta_f: 60.0, beta_r: 2.0, polarity: Polarity::P } });
        b.add(Device::Resistor { p: bb, n: s, r: 100e3 });
        let k = b.net("#cutk"); b.add(Device::Resistor { p: bb, n: k, r: 470e3 }); let _ = ln;
        diode(&mut b, "#cutk", "LAT_N", ClampModel::rectifier(0.7, 1.5));
    }
    if o.pull > 0.0 { let k = b.net("#pull"); let d = b.net("DSG_DRV"); b.add(Device::Resistor { p: d, n: k, r: o.pull }); diode(&mut b, "#pull", "LAT_N", ClampModel::rectifier(0.7, 1.5)); }
    // AFE. On: BAT + 11 V behind 2.5 k (21 us rise into 20 nF). DSG off: pulls towards VSS until it is below LD.
    // CHG off: towards BAT, 46 us into 20 nF, about 1 k.
    let ideal = |r: f64, on: bool| SwitchModel { r_on_25: r, alpha: 0.0, t_j: 25.0, r_off: o.leak, diode: ClampModel::rectifier(1e6, 1.0), on };
    let (bat, cp, chg, dsg) = (b.net("AFE_BAT"), b.net("#cp"), b.net("AFE_CHG"), b.net("AFE_DSG"));
    b.add(Device::VSource { p: cp, n: bat, v: o.on });
    let mut sw = |d, s, r, on| b.add(Device::Power(PowerDevice::Switch { d, s, model: ideal(r, on) }));
    let dsg = [sw(cp, dsg, 2500.0, true), sw(dsg, 0, o.r_afe, false)];
    let chg = [sw(cp, chg, 2500.0, true), sw(chg, bat, 1000.0, false)];
    let sc = b.net("SEC_COUT");
    let count = b.add(Device::VSource { p: sc, n: 0, v: 0.0 });
    Sim { b: b.build(1e-9), fets, clamps, bolt, dsg, chg, count, t: 0.0, tj: o.tj, shunt: shunt as f64, peak_i: 0.0, next: 0.0, trace: o.trace, fw, fw_i: (0.0, 0.0), bad: vec![] }
}

impl Sim {
    fn v(&self, n: &str) -> f64 { self.b.volts(n).unwrap_or(f64::NAN) }
    fn set(&mut self, id: usize, x: f64) { if self.b.env().value(id) != Some(x) { self.b.env().set_value(id, x); self.b.env().mark_discontinuity(); } }
    fn step(&mut self, h: f64) -> Result<f64, String> {
        self.b.step(h).map_err(|e| format!("{e} (t = {:.3} us)", self.t * 1e6))?;
        self.t += h;
        let cur = self.b.env().observe().device_currents;
        let total = cur[self.shunt as usize];
        self.peak_i = self.peak_i.max(total.abs());
        if let Some(f) = self.fw { let i = cur[f].max(0.0); self.fw_i.0 = self.fw_i.0.max(i); self.fw_i.1 += i * i * h; }
        let b = &self.b;
        let v = |n: &str| b.volts(n).unwrap();
        for f in self.fets.values_mut() {
            let (vds, vgs, ch, av) = (v(&f.d) - v(&f.s), v(&f.g) - v(&f.s), cur[f.id], -cur[f.body]);
            let i = ch + av;
            let w = vds * i;
            f.soa.push(Sample { t: self.t, dt: h, v: vds.abs(), i, p: w.max(0.0) });
            f.i = f.i.max(i.abs()); f.v = f.v.max(vds); f.w = f.w.max(w);
            f.vgs = (f.vgs.0.min(vgs), f.vgs.1.max(vgs));
            if vds > if f.hv { 140.0 } else { 90.0 } && av > 0.1 { f.ea += vds * av * h; }
            if vds > 2.0 && i > 1.0 { f.t_lin += h; f.e += w * h; f.vlin = f.vlin.max(i); }
            let mut rise = 0.0;
            for (x, (r, tau)) in f.foster.iter_mut().zip(if f.hv { ZTH_HV } else { ZTH }) { *x += h * (w.max(0.0) * r - *x) / tau; rise += *x; }
            f.hot = f.hot.max(rise);
        }
        for c in &mut self.clamps { let i = -cur[c.1]; let w = i * (v(&c.3) - v(&c.2)); c.4 = c.4.max(w); c.5 += w.max(0.0) * h; c.6 = c.6.max(i.abs()); }
        if let Some((a, z, every)) = self.trace { if self.t >= a && self.t < z && self.t >= self.next { self.next = self.t + every;
            println!("    {:8.2} us  I {total:6.0}  B+ {:5.1}  mid {:5.1}  P+ {:6.1}  AFE_DSG {:5.1}  drv {:5.1}  bus-src {:5.1}  freewheel {:5.0} A  Ich {:?}", self.t * 1e6, v("B_FUSED"), v("FET_MID"), v("PACK_POS"), v("AFE_DSG"), v("DSG_DRV"), v("DSG_GB") - v("PACK_POS"), self.fw.map_or(0.0, |f| cur[f]), self.fets.iter().skip(self.fets.len() / 2).map(|(_, f)| cur[f.id].round()).collect::<Vec<_>>()) } }
        Ok(total)
    }
    fn afe(&mut self, dsg_on: bool, chg_on: bool) {
        let pull = !dsg_on && self.v("AFE_DSG") > self.v("AFE_LD") - 0.2;
        let (d, c) = (self.dsg, self.chg);
        self.set(d[0], dsg_on as u8 as f64); self.set(d[1], pull as u8 as f64);
        self.set(c[0], chg_on as u8 as f64); self.set(c[1], !chg_on as u8 as f64);
    }
    fn settle(&mut self, v: f64, live: bool) -> Result<(), String> {
        let g = v + 10.0;
        let mut n = vec![("#cells", v), ("#c1", v), ("B_FUSED", v), ("AFE_BAT_D", v), ("AFE_BAT", v), ("BUCK_D", v), ("BUCK_VIN", v), ("CHG_OFF", v), ("CHG_PD", v), ("LAT_N", v), ("LAT_PB", v), ("LAT_PD", v)];
        if live { n.extend([("#cutd", v + 11.0), ("#cutg", v), ("#cutb", v + 11.0), ("#cutk", v + 11.0), ("FET_MID", v), ("PACK_POS", v), ("#l1", v), ("DSG_OFF", v), ("DSG_PD", v), ("AFE_LD", v), ("#cp", v + 11.0), ("AFE_CHG", v + 11.0), ("AFE_DSG", v + 11.0), ("CHG_DRV", g), ("DSG_DRV", g), ("CHG_GB", g), ("DSG_GB", g), ("CHG_G1", g), ("CHG_G2", g), ("CHG_G3", g), ("CHG_G4", g), ("DSG_G1", g), ("DSG_G2", g), ("DSG_G3", g), ("DSG_G4", g)]); }
        let own: Vec<(String, f64)> = if live { (1..=8).flat_map(|k| [(format!("Q{k}#g"), g), (format!("Q{k}#d"), v)]).collect() } else { vec![] };
        n.extend(own.iter().map(|(a, b)| (a.as_str(), *b)));
        self.b.precharge(&n);
        for _ in 0..2000 { self.step(0.5e-6)?; }
        for _ in 0..1000 { self.step(5e-6)?; }
        self.reset(); Ok(())
    }
    fn reset(&mut self) {
        self.t = 0.0; self.fw_i = (0.0, 0.0); self.peak_i = 0.0; self.next = 0.0; self.b.restart_recorders();
        for f in self.fets.values_mut() { f.soa = Recorder::new(Stress::Soa { lines: lines(f.hv) }); f.e = 0.0; f.i = 0.0; f.v = 0.0; f.vlin = 0.0; f.w = 0.0; f.t_lin = 0.0; f.foster = [0.0; 5]; f.hot = 0.0; f.vgs = (0.0, 0.0); f.ea = 0.0; }
        for c in &mut self.clamps { c.4 = 0.0; c.5 = 0.0; c.6 = 0.0; }
    }
    fn verdict(&self) -> Result<(), String> {
        for x in &self.bad { println!("  {x}"); }
        if self.bad.is_empty() { println!("  PASS: every limit this run checks"); Ok(()) } else { Err(format!("{} limits failed", self.bad.len())) }
    }
    fn report(&mut self) {
        let rating = |hv: bool| vcad_ecad_sim::circuit::margin::Rating { name: "SOA".into(), stress: Stress::Soa { lines: lines(hv) }, min: None, max: Some(1.0), source: String::new(), needs: vec![] };
        // The chart is for 25 C; its thermal part scales with the headroom to 175 C.
        let derate = (175.0 - self.tj) / 150.0;
        let mut bad = vec![];
        let mut lim = |part: &str, what: &str, x: f64, max: f64| if !(x <= max) { bad.push(format!("FAIL {part}: {what} {x:.2}, limit {max}")) };
        for (n, f) in &self.fets {
            let s = f.soa.margin(n, &rating(f.hv), 0.1, &[], false, None).value.unwrap_or(f64::NAN) / derate;
            lim(n, "share of the limit curve", s, 0.8);
            lim(n, "VDS", f.v, 90.0);
            lim(n, "VGS", f.vgs.1.max(-f.vgs.0), 20.0);
            lim(n, "junction C", self.tj + f.hot, 175.0);
            println!("  {n}: peak {:5.0} A, {:5.0} A while VDS > 2 V, VDS {:5.1} V, {:7.4} J, {:6.0} W, half on {:6.2} us, SOA {s:5.2}, junction {:4.0} C, VGS {:5.1} to {:4.1} V{}", f.i, f.vlin, f.v, f.e, f.w, f.t_lin * 1e6, self.tj + f.hot, f.vgs.0, f.vgs.1, if f.ea > 0.0 { format!(", AVALANCHE {:.3} J", f.ea) } else { String::new() });
        }
        for (n, max) in [("AFE_BAT", 85.0), ("AFE_CHG", 85.0), ("AFE_DSG", 85.0), ("AFE_LD", 85.0), ("BUCK_VIN", 100.0)] { match self.b.range(n) { Some((_, b)) => lim(n, "volts", b, max), None => lim(n, "net not found, volts", f64::NAN, max) } }
        for (n, _, a, k, w, j, i) in &self.clamps { let _ = (a, k, i); let e = if n.starts_with("D2") || n == "D1" { 5.0 } else { 0.05 }; if *j > e { bad.push(format!("FAIL {n}: {j:.3} J absorbed, {w:.0} W peak, limit {e} J (rule of thumb)")) } }
        self.bad.extend(bad);
        if self.fw.is_some() { println!("  freewheel diode: peak {:.0} A, {:.3} A2s", self.fw_i.0, self.fw_i.1); }
        for c in &self.clamps { if c.4 > 0.3 || c.6 > 0.05 { println!("  {}: peak {:6.1} W, {:.4} J, {:.2} A", c.0, c.4, c.5, c.6); } }
        for n in ["B_FUSED", "PACK_POS", "FET_MID", "AFE_BAT", "AFE_CHG", "AFE_DSG", "AFE_LD", "BUCK_VIN", "LAT_B", "LAT_N"] { if let Some((a, b)) = self.b.range(n) { print!("  {n} {a:.1}..{b:.1}"); } }
        println!();
    }
}

fn short(o: &Opt, parts: &[loon::Part]) -> Result<(), String> {
    let mut s = build(o, parts);
    let trip = o.acc * o.level;
    let mut acc = 0.0;
    s.settle(o.pack, true)?;
    let bolt = s.bolt;
    s.set(bolt, (0.12 * o.r).max(1e-3));
    let (mut over, mut at, mut done) = (None, None, None);
    let (mut off, mut seen) = (0.0, 0.0);
    while s.t < 400e-6 {
        let h = o.step * if s.t < 150e-6 { 5e-9 } else { 20e-9 };
        s.afe(at.is_none(), true);
        let i = s.step(h)?;
        seen += (i - seen) * h / (h + o.filt);
        if over.is_none() && seen > trip { over = Some(s.t); }
        acc = f64::max(acc + (seen - trip) * 0.5e-3 * h, 0.0);
        if at.is_none() && if o.aq > 0.0 { acc >= o.aq } else { over.is_some_and(|t| s.t >= t + o.delay) } { at = Some(s.t); off = i; }
        if at.is_some() && done.is_none() && i < 0.02 * off { done = Some(s.t); }
    }
    let (t0, t1) = (at.ok_or("never tripped")?, done);
    println!("  trip at {:.1} us, off command at {:.1} us with {off:.0} A; peak {:.0} A; current gone {} after the command", over.unwrap() * 1e6, t0 * 1e6, s.peak_i, t1.map_or("NEVER".into(), |t| format!("{:.2} us", (t - t0) * 1e6)));
    if done.is_none() { s.bad.push("FAIL: the current never stopped".into()) }
    s.report();
    s.verdict()
}

fn latch(o: &Opt, parts: &[loon::Part]) -> Result<(), String> {
    let mut s = build(o, parts);
    s.settle(o.pack, true)?;
    let go = |s: &mut Sim, t: f64, h: f64| -> Result<(), String> { let end = s.t + t; while s.t < end { s.afe(true, true); s.step(h)?; } Ok(()) };
    let bus = |s: &Sim| format!("CHG bus {:.2} V, DSG bus {:.2} V over source, LAT_N {:.1}, LAT_B {:.2}, P+ {:.1}", s.v("CHG_GB") - s.v("B_FUSED"), s.v("DSG_GB") - s.v("PACK_POS"), s.v("LAT_N"), s.v("LAT_B"), s.v("PACK_POS"));
    println!("  before: {}", bus(&s));
    let c = s.count; s.set(c, 6.0);
    let mut t_off = None;
    while s.t < 60e-3 { s.afe(true, true); s.step(if t_off.is_none() { 0.05e-6 } else { 1e-6 } * o.step)?; if t_off.is_none() && s.v("DSG_GB") - s.v("PACK_POS") < 1.5 && s.v("CHG_GB") - s.v("B_FUSED") < 1.5 { t_off = Some(s.t); } if t_off.is_some_and(|t| s.t > t + 3e-3) { break } }
    println!("  6 V on SEC_COUT: both buses under 1.5 V after {}; {}", t_off.map_or("NEVER".into(), |t| format!("{:.2} ms", t * 1e3)), bus(&s));
    if t_off.is_none() { s.bad.push("FAIL latch: a gate bus stays above 1.5 V".into()) }
    s.report();
    for n in ["DSG_DRV", "DSG_GB", "DSG_OFF", "DSG_PD", "AFE_DSG", "#cp", "#cutd", "#cutg", "#cutb", "LAT_N", "PACK_POS", "Q5#g", "FET_MID"] { print!("  {n} {:.2}", s.v(n)); }
    println!();
    s.set(c, 0.0);
    go(&mut s, 50e-3, 5e-6)?;
    println!("  50 ms after SEC_COUT returns to 0: {}", bus(&s));
    if s.v("CHG_GB") - s.v("B_FUSED") > 1.5 || s.v("DSG_GB") - s.v("PACK_POS") > 1.5 { s.bad.push("FAIL latch: does not hold after SEC_COUT returns to 0".into()) }
    s.verdict()
}

/// Cells connected: 0 to pack voltage in 1 us through the wiring.
fn plug(o: &Opt, parts: &[loon::Part]) -> Result<(), String> {
    let mut s = build(o, parts);
    let src = s.b.env().circuit().devices.iter().position(|d| matches!(d, Device::VSource { v, .. } if *v == o.pack)).unwrap();
    s.b.env().set_value(src, 0.0);
    // Unpowered AFE: outputs float.
    let (d, c) = (s.dsg, s.chg); for x in [d[0], d[1], c[0], c[1]] { s.set(x, 0.0); }
    while s.t < 20e-3 {
        let v = o.pack * (s.t / 1e-6).min(1.0); s.b.env().set_value(src, v);
        let h = if s.t < 100e-6 { 5e-9 } else { 0.5e-6 }; s.step(h * o.step)?;
    }
    println!("  20 ms after plug-in: LAT_N {:.1}, LAT_B {:.3} (0.6 V latches), P+ {:.2}", s.v("LAT_N"), s.v("LAT_B"), s.v("PACK_POS"));
    if s.v("LAT_B") > 0.4 { s.bad.push("FAIL latch: trips at plug-in".into()) }
    s.report();
    s.verdict()
}

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|x| { let (k, v) = x.split_once('=').expect("key=value"); (k.into(), v.into()) }).collect();
    let n = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap());
    let max = a.get("board").is_none_or(|b| b == "max");
    let o = Opt { max, r: n("r", if max { 0.042 } else { 0.083 }), l: n("l", 1.0) * 1e-6, cell: n("cell", 0.5), pack: n("pack", 50.4), delay: n("delay", 15.0) * 1e-6, tj: n("tj", 25.0), slow: n("slow", 1.0) > 0.0, beta: n("beta", 100.0), r_afe: n("rafe", 45.0), step: n("step", 1.0), run: a.get("run").cloned().unwrap_or("short".into()), on: n("on", 11.0), load: n("load", 1.0), tvs: n("tvs", 0.0), slow_at: a.get("slow_at").cloned().unwrap_or("Q5".into()), open: a.get("open").cloned().unwrap_or_default(), count: None, vth: n("vth", 3.0), fw: n("fw", 0.0), extra: n("extra", 0.0), leak: n("leak", 1e8), filt: n("filt", 15.0) * 1e-6, hv: n("hv", 0.0) > 0.0, level: n("trip", if max { 200.0 } else { 160.0 }), nf: n("nf", if max { 4.0 } else { 2.0 }) as usize, aq: n("aq", 0.0) * 1e-9, acc: n("acc", 1.0), cut: n("cut", 0.0) > 0.0, pull: n("pull", 0.0), vfd1: n("vfd1", 0.02),
        set: a.get("set").map_or(BTreeMap::new(), |t| t.split(',').map(|x| { let (k, v) = x.split_once(':').unwrap(); (k.into(), v.parse().unwrap()) }).collect()),
        trace: a.get("trace").map(|t| { let v: Vec<f64> = t.split(',').map(|x| x.parse().unwrap()).collect(); (v[0] * 1e-6, v[1] * 1e-6, v[2] * 1e-6) }) };
    let _ = o.count;
    let src = std::fs::read_to_string(a.get("loon").map_or(concat!(env!("CARGO_MANIFEST_DIR"), "/../../hart-bms-hv/hart_bms_hv.loon"), |s| s)).unwrap();
    let parts = loon::parts(&src);
    println!("{:?}", a);
    let r = match o.run.as_str() { "short" => short(&o, &parts), "latch" => latch(&o, &parts), "plug" => plug(&o, &parts), "parts" => { for p in &parts { println!("{} {} {:?}", p.refdes, p.value, p.pins) } Ok(()) } x => Err(format!("no run {x}")) };
    if let Err(e) = r { let over = e.ends_with("limits failed"); println!("  {}{e}", if over { "" } else { "ABORTED: " }); std::process::exit(if over { 1 } else { 2 }) }
}
