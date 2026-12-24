//! hart-bms-hv power path: short circuit, overvoltage latch. Built from the loon netlist.
//! Every number it prints is predicted.
mod clamps;
mod loon;
mod lv;
mod pins;
mod rules;
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::board::{Board, BoardBuilder};
use vcad_ecad_sim::circuit::margin::{Recorder, Sample, SoaLine, Stress};
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice, SwitchModel};
use loon::pin;
use vcad_ecad_sim::circuit::{BjtModel, Device, MosfetModel, Polarity};

#[derive(Clone)]
struct Opt {
    max: bool, r: f64, l: f64, cell: f64, pack: f64, delay: f64, tj: f64, slow: bool, beta: f64, r_afe: f64,
    step: f64, lring: f64, aneg: bool, run: String, on: f64, load: f64, tvs: f64, slow_at: String, open: String, count: Option<f64>, vth: f64, fw: f64, extra: f64, leak: f64, hv: bool, level: f64, nf: usize, esl: f64, aq: f64, acc: f64, pull: f64, vfd1: f64, dv: f64, dr: f64, dl: f64, dn: f64, hw: [f64; 5], hwh: f64, cj: f64, dcl: bool, afe: bool, u10: [f64; 2], pump: f64, vgr: f64, b54: f64, ro: f64, lead: f64, old: String, charge: f64, drop: bool, fade: [f64; 5], q40g: f64, mon: [f64; 3], up: f64, s33: std::cell::Cell<usize>, dc: f64, mis: f64, v33: f64, q7: bool, set: BTreeMap<String, f64>, trace: Option<(f64, f64, f64)>,
}

struct Fet { id: usize, body: usize, d: String, s: String, g: String, soa: Recorder, e: f64, i: f64, v: f64, vlin: f64, w: f64, t_lin: f64, foster: [f64; 5], hot: f64, vgs: (f64, f64), ea: f64, kind: u8, log: Vec<[f64; 5]>, top: f64 }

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
/// IAUTN10S7N009 rev 1.0, diagrams 3 and 4, read by eye; diagram 4 is slightly rounded up.
const ZTH_7: [(f64, f64); 5] = [(2.2e-3, 2.5e-6), (19e-3, 50e-6), (60e-3, 600e-6), (100e-3, 8e-3), (199e-3, 25e-3)];
fn soa_7() -> Vec<SoaLine> {
    let l = |t, p: &[(f64, f64)]| SoaLine { t, points: p.to_vec() };
    vec![l(1e-6, &[(0.1, 1790.), (65., 1790.), (100., 1180.)]), l(1e-5, &[(0.1, 1790.), (13., 1790.), (53., 440.), (100., 122.)]),
         l(1e-4, &[(0.1, 1600.), (3.5, 1600.), (13., 430.), (100., 7.5)]), l(1e-3, &[(0.1, 950.), (2., 950.), (4.7, 430.), (100., 0.12)])]
}

/// The other counts, each on its own (audit, 2026-12-22): the worst real time window of 0.1 us and more (the rule of nerv's programs; under 1 us the 1 us line holds, the chart has none faster),
/// the running count (all energy so far at the present power) with its pulse never longer than the time since VDS passed 2 V, and where the uncapped one is highest: [share, A, V, J, us since then, equivalent pulse us].
/// window: only while over 1 % of the peak current flows. tail: also up to 15 us after it has fallen under 5 A, where nerv's programs stop. A window over the dead time after that says nothing: the energy is averaged over a time without current.
struct Counts { window: (f64, f64, f64), tail: f64, capped: f64, running: [f64; 6] }
fn counts(log: &[[f64; 5]], from: f64, kind: u8, tj: f64) -> Counts {
    let l = lines(kind); let cold = (175.0 - tj) / 150.0; let mut c = Counts { window: (0.0, 0.0, 0.0), tail: 0.0, capped: 0.0, running: [0.0; 6] }; let m = log.len(); if m < 3 { return c }
    let share = |i: f64, v: f64, t: f64| i / vcad_ecad_sim::circuit::margin::soa_current(&l, v, t.max(1e-6)) / cold;
    let amps: Vec<f64> = log.windows(2).map(|q| { let de = q[1][1] - q[0][1]; if q[1][0] < from || de <= 0.0 { 0.0 } else { de / (q[1][0] - q[0][0]).max(1e-12) / ((q[1][2] - q[0][2]) / de).max(0.1) } }).collect(); let top = amps.iter().copied().fold(0.0, f64::max);
    let end = |x: f64| amps.iter().rposition(|i| *i > x).map_or(0.0, |j| log[j + 1][0]); let (flow, gone) = (end(0.01 * top), end(5.0) + 15e-6);
    let first = log.iter().position(|q| q[0] >= from).unwrap_or(0).saturating_sub(1); let last = log.iter().rposition(|q| q[0] <= gone.max(flow)).unwrap_or(0); let k = (last.saturating_sub(first) / 1500).max(1);
    for a in (first..last).step_by(k) { for b in (a + 1..=last).step_by(k) { let w = log[b][0] - log[a][0]; if w < 0.1e-6 { continue } let p = (log[b][1] - log[a][1]) / w; if p < 10.0 { continue } let v = ((log[b][4] - log[a][4]) / w).max(5.0); let x = share(p / v, v, w); c.tail = c.tail.max(x); if log[b][0] <= flow + 1e-9 && x > c.window.0 { c.window = (x, w, log[a][0] - from); } } }
    for q in log.windows(2) { let (h, de) = (q[1][0] - q[0][0], q[1][1] - q[0][1]); let p = de / h.max(1e-12); if q[1][0] < from || p < 1.0 { continue } let v = ((q[1][2] - q[0][2]) / de.max(1e-15)).max(0.1); let (i, long, real) = (p / v, q[1][1] / p, q[1][0] - from);
        c.capped = c.capped.max(share(i, v, long.min(real))); let x = share(i, v, long); if x > c.running[0] { c.running = [x, i, v, q[1][1], real * 1e6, long * 1e6]; } }
    c
}

/// Share of the safe area, the same rule as run=lv: the highest current and power as one rectangular pulse that holds all the energy, at the voltage P / I, against the chart scaled for the start temperature.
/// Then the same for what is left once the power has fallen to 1/2, 1/5 ... of its peak, starting from the hottest junction so far. And the highest current of any instant against the 1 us line.
/// Returns the share and the pulse length it came from. The engine's running pulse is printed beside it; it counts all energy so far at the present power, which calls a few ampere left after a big pulse a very long one.
fn pulses(log: &[[f64; 5]], top: f64, kind: u8, tj: f64, hot: f64) -> (f64, f64) {
    let l = lines(kind); let cold = (175.0 - tj) / 150.0; let warm = ((175.0 - tj - hot) / 150.0).max(1e-3);
    let _ = top; let mut worst = (0.0, 0.0);
    let p: Vec<f64> = log.windows(2).map(|w| (w[1][1] - w[0][1]) / (w[1][0] - w[0][0]).max(1e-12)).collect();
    let peak = p.iter().copied().fold(0.0, f64::max);
    for k in [1.0, 0.5, 0.2, 0.1, 0.05, 0.02, 0.01] {
        let from = if k == 1.0 { 0 } else { match p.iter().rposition(|x| *x > k * peak) { Some(x) => x + 1, None => continue } };
        if from + 1 >= log.len() { continue }
        let (e, ev) = (log[log.len() - 1][1] - log[from][1], log[log.len() - 1][2] - log[from][2]);
        let (q, v0) = p[from..].iter().zip(from..).map(|(x, a)| (*x, (log[a + 1][2] - log[a][2]) / (log[a + 1][1] - log[a][1]).max(1e-15))).fold((0.0, 0.0), |m, x| if x.0 > m.0 { x } else { m });
        if q < 10.0 { continue }
        let (v, t) = (v0.max(ev / e.max(1e-15)), (e / q).max(1e-6));
        let x = q / v / vcad_ecad_sim::circuit::margin::soa_current(&l, v, t) / if k == 1.0 { cold } else { warm };
        if x > worst.0 { worst = (x, t); }
    }
    worst
}

/// soa1= and soa10= scale the 1 us line and the 10 us and longer ones: what a stronger FET would need.
static STRONGER: std::sync::OnceLock<(f64, f64)> = std::sync::OnceLock::new();
fn lines(kind: u8) -> Vec<SoaLine> {
    let (a, b) = STRONGER.get().copied().unwrap_or((1.0, 1.0));
    let mut l = match kind { 0 => soa(), 1 => soa_hv(), _ => soa_7() };
    for l in &mut l { let k = if l.t < 2e-6 { a } else { b }; for p in &mut l.points { p.1 *= k; } }
    l
}

struct Sim { five: Option<[usize; 3]>, fade: [f64; 5], mon: ([f64; 3], Option<f64>, bool), cold: bool, small: Vec<(String, String, String)>, b: Board, u: Chips, unseen: Vec<String>, charger: usize, hw: usize, clear: usize, pd: [usize; 2],  fets: BTreeMap<String, Fet>, clamps: Vec<(String, usize, String, String, f64, f64, f64)>, bolt: usize, own: Option<Own>, pump: Option<(usize, usize, f64, f64)>, dsg: [usize; 2], chg: [usize; 2], count: usize, t: f64, tj: f64, shunts: Vec<usize>, peak_i: f64, next: f64, trace: Option<(f64, f64, f64)>, bjts: Vec<(String, String, String, bool, f64, usize, f64)>, low: Vec<(&'static str, String, f64, f64)>, fw: Option<usize>, fw_i: (f64, f64), bad: Vec<String> }

/// U10 (INA301A1, SBOS713A): 80 uA into LIMIT, gain 20, open-drain ALERT that stays low while RESET is high. Its amplifier and comparator are one delay. Below 1.8 V supply it lets go of everything.
/// With it the nets the processor drives (reset, two test inputs) and reads (state, gate reading), found by pin.
struct Own { vs: String, limit: String, arm: String, alert: String, inn: String, inp: String, hold: String, state: String, sense: String, read: Option<String>, src: usize, od: usize, rst: usize, test: [usize; 2], delay: f64, scale: f64, since: Option<f64>, low: bool, at: Option<f64> }

/// Nets at the chip pins these runs drive or read, found by pin number, never by net name.
struct Chips { bat: String, chg: String, dsg: String, ld: String, pack: String, pdsg: String, srp: String, srn: String, cout: String, ovp_afe: String, ovp_mcu: String, lat_mcu: String, buck: String, buck_en: String }
impl Chips {
    fn new(p: &[loon::Part]) -> Self {
        let u1 = |n| pin(p, "U1", n);
        Chips { bat: u1("47"), chg: u1("45"), dsg: u1("43"), ld: u1("41"), pack: u1("42"), pdsg: u1("39"), srp: u1("18"), srn: u1("20"), ovp_afe: u1("29"),
            cout: pin(p, "U2", "22"), ovp_mcu: pin(p, "U3", "10"), lat_mcu: pin(p, "U3", "12"), buck: pin(p, "U7", "2"), buck_en: pin(p, "U7", "3") }
    }
}

/// Parts the power runs leave out: cell taps, logic, supplies. `run=pins` covers most of them at rest.
fn quiet(r: &str) -> bool {
    let n: u32 = r[1..].parse().unwrap_or(0);
    match r.as_bytes()[0] {
        b'R' => matches!(n, 10..=22 | 26 | 41..=56 | 61..=73 | 91..=98 | 138..=143 | 154 | 155 | 160..=165),
        b'C' => matches!(n, 10..=21 | 23..=59 | 64..=73 | 92..=94 | 99 | 100 | 102 | 103),
        b'D' => matches!(n, 2..=5 | 24 | 40 | 44 | 46),
        b'Q' => matches!(n, 17 | 18 | 23 | 41 | 42),
        b'U' | b'L' | b'F' | b'T' | b'J' | b'Y' | b'S' | b'B' | b'#' => true,
        _ => false,
    }
}

fn build(o: &Opt, parts: &[loon::Part]) -> Sim {
    let u = Chips::new(parts);
    let mut b = BoardBuilder::new(&[], vec![], "B_NEG").unwrap();
    let mut fets = BTreeMap::new();
    let mut clamps = vec![];
    let diode = |b: &mut BoardBuilder, a: &str, k: &str, m: ClampModel| { let (a, k) = (b.net(a), b.net(k)); b.add(Device::Power(PowerDevice::Clamp { a, k, model: m })) };
    let zener = |v: f64, r: f64| ClampModel { v_br: v, i_test: 2e-3, r_br: r, v_f0: 0.7, r_f: 1.0 };
    let cap = |b: &mut BoardBuilder, p: &str, n: &str, c: f64| { let (p, n) = (b.net(p), b.net(n)); b.add(Device::Capacitor { p, n, c }) };
    let keep = |r: &str| !quiet(r);
    let unseen: Vec<String> = parts.iter().map(|p| p.refdes.clone()).filter(|r| quiet(r) && matches!(r.as_bytes()[0], b'Q' | b'D' | b'R' | b'C' | b'U' | b'L') || o.open == *r).collect();
    let mut bad: Vec<String> = vec![];
    let mut shunts = vec![];
    let mut fw = None;
    let mut bjts = vec![];
    for p in parts.iter().filter(|p| keep(&p.refdes)) {
        let r = p.refdes.as_str();
        let pin = |n: &str| p.pins.get(n).map_or("#nowhere", |x| x.as_str());
        if !o.max && ["Q3", "Q4", "R32", "R33"].contains(&r) { continue }
        if o.nf == 2 && ["Q7", "Q8", "R36", "R37"].contains(&r) { continue }
        if o.open == r { continue }
        match r.as_bytes()[0] {
            // Kelvin shunt: 1 and 4 carry the current, 2 and 3 are taps beside them.
            b'R' if p.pins.contains_key("4") => {
                let n = ["1", "2", "3", "4"].map(|x| b.net(pin(x)));
                // esl= nH in series with each shunt, inside the taps.
                let m = if o.esl > 0.0 { let m = b.net(&format!("{r}#l")); b.add(Device::Inductor { p: n[0], n: m, l: o.esl }); m } else { n[0] };
                shunts.push(b.add(Device::Resistor { p: m, n: n[3], r: loon::number(&p.value).unwrap_or(1e-3) }));
                b.add(Device::Resistor { p: n[0], n: n[1], r: 0.01 }); b.add(Device::Resistor { p: n[3], n: n[2], r: 0.01 });
            }
            b'R' => {
                let slow = o.slow && r[1..].parse::<u32>().ok() == o.slow_at[1..].parse::<u32>().ok().map(|n| n + 29);
                let a = pin("1");
                let (a, c) = (b.net(a), b.net(pin("2")));
                b.add(Device::Resistor { p: a, n: c, r: o.set.get(r).copied().unwrap_or_else(|| loon::number(&p.value).unwrap()) * if slow { 2.0 } else { 1.0 } });
            }
            b'C' => { let c = o.set.get(r).copied().unwrap_or_else(|| loon::number(&p.value).unwrap() * if p.value.contains("100V") { 0.5 } else { 1.0 }); // 100 V ceramics lose about half at 50 V
 cap(&mut b, pin("1"), pin("2"), c); }
            b'D' => {
                let v = &p.value;
                if v.contains("BAS21") && o.old.split(',').any(|x| x == r) { let id = diode(&mut b, pin("2"), pin("1"), ClampModel::rectifier(0.7, 1.5)); clamps.push((r.to_string(), id, pin("2").to_string(), pin("1").to_string(), 0.0, 0.0, 0.0)); continue }
                if v.contains("BAS21") || v.contains("BAS16") { let id = small_diode(&mut b, pin("2"), pin("1"), o.tj, o.dc, if r == "D33" { o.mis } else { 0.0 }); clamps.push((r.to_string(), id, pin("2").to_string(), pin("1").to_string(), 0.0, 0.0, 0.0)); continue }
                // BAV199: two diodes in series, 1 to 3 to 2.
                if v.contains("BAV199") { for (a, k) in [("1", "3"), ("3", "2")] { small_diode(&mut b, pin(a), pin(k), o.tj, 2e-12, 0.0); } continue }
                if v.contains("BAS416") { small_diode(&mut b, pin("2"), pin("1"), o.tj, 2e-12, 0.0); continue }
                // onsemi BAT54HT1G: 0.32 V at 1 mA, 0.5 V at 30 mA, 10 pF.
                if v.contains("BAT54HT1G") { cap(&mut b, pin("2"), pin("1"), 10e-12); clamps.push((r.to_string(), diode(&mut b, pin("2"), pin("1"), ClampModel { v_br: 30.0, i_test: 1e-4, r_br: 10.0, v_f0: 0.30, r_f: 6.0 }), pin("2").to_string(), pin("1").to_string(), 0.0, 0.0, 0.0)); continue }
                let m = if v.contains("SMDJ51A") { ClampModel::tvs(56.7 + o.tvs, 1e-3, 82.4 + o.tvs, 60.7) }
                    else if v.contains("SMDJ58A") { ClampModel { r_f: o.vfd1, ..ClampModel::tvs(67.8, 1e-3, 93.6, 32.1) } }
                    else if v.contains("16V") { zener(16.0, 10.0) } else if v.contains("15V") { zener(15.0, 30.0) } else if v.contains("STPST80H100") { ClampModel::rectifier(o.dv, o.dr / o.dn) } else if v.contains("C75") { zener(75.0, 60.0) } else if v.contains("SMF60A") { ClampModel::tvs(66.7, 1e-3, 96.8, 2.1) } else if v.contains("C68") { zener(68.0, 60.0) } else if v.contains("BZT52C12S") { zener(12.0, 25.0) } else if v.contains("BZT52C6V8") { zener(6.8, 15.0) }
                    else if v.contains("4148") { ClampModel::rectifier(0.6, 1.0) } else if v.contains("ES1D") { ClampModel::rectifier(0.7, 0.1) }
                    else { bad.push(format!("FAIL {r}: no model for \"{v}\"")); continue };
                let (k, a) = (pin("1"), pin("2"));
                // loop= nH: the whole way round through D25, hart's split of its 20 nH (d7800aac): clamps 2, Q1/Q2 1.5, Q5/Q6 1.5, bar 4.5, D25 8, P- copper 0.5, shunts 2 (outside the sense taps, so it cannot bring the trip forward). The lugs, D1 and D25 sit behind the bar.
                let (k, a) = if o.lring > 0.0 && (r == "D25" || r == "D1") { ("#pplug", "#pnlug") } else { (k, a) };
                // aneg=1: D25 returns to B_NEG, on the cells' side of the shunts.
                let a = if o.aneg && r == "D25" { "B_NEG" } else { a };
                let kk = format!("{r}#l"); let k = if o.lring > 0.0 && v.contains("SMDJ51A") { let (x, y) = (b.net(&kk), b.net(k)); b.add(Device::Inductor { p: y, n: x, l: 12.0 * o.lring }); b.add(Device::Resistor { p: y, n: x, r: 100.0 }); kk.as_str() } else { k };
                // The freewheel diode's leads and traces, which the file cannot give.
                let k = if v.contains("STPST80H100") { let (x, y) = (b.net("#dl"), b.net(k)); b.add(Device::Inductor { p: x, n: y, l: o.dl / o.dn }); b.add(Device::Resistor { p: x, n: y, r: 100.0 }); "#dl" } else { k };
                let id = diode(&mut b, a, k, m);
                if v.contains("STPST80H100") { fw = Some(id); }
                if v.contains("1N4148") { cap(&mut b, a, k, 3e-12); }
                clamps.push((r.to_string(), id, a.to_string(), k.to_string(), 0.0, 0.0, 0.0));
            }
            b'Q' if r[1..].parse::<u32>().unwrap() <= 8 => {
                let slow = o.slow && r == o.slow_at;
                let hv = o.hv && r[1..].parse::<u32>().unwrap() >= 5;
                // Infineon IAUTN10S7N009. Large-signal threshold and gain from diagram 7: 3.87 V, 150 A at 4.5 V, 1080 A at 5.5 V. The one slow FET has the sheet's lowest threshold (0.5 V under typical), all others its highest (0.4 V over).
                let v = &p.value; let new = !hv && v.contains("IAUTN10S7N009");
                if !new && !v.contains("IPT015N10N5") { bad.push(format!("FAIL {r}: no model for \"{v}\"")); }
                let kind = if new { 2 } else { hv as u8 };
                let (g, s, d) = (pin("1").to_string(), pin("2").to_string(), pin("3").to_string());
                // Rg of the die.
                let (gi, di) = (format!("{r}#g"), format!("{r}#d"));
                let (gn, gin, dn, din, sn) = (b.net(&g), b.net(&gi), b.net(&d), b.net(&di), b.net(&s)); let dn = if o.lring > 0.0 { let q = b.net(&format!("{r}#ld")); b.add(Device::Inductor { p: dn, n: q, l: 3.0 * o.lring }); b.add(Device::Resistor { p: dn, n: q, r: 100.0 }); q } else { dn };
                b.add(Device::Resistor { p: gn, n: gin, r: if new { if slow { 3.9 } else { 2.6 } } else { match (hv, slow) { (false, true) => 2.1, (false, false) => 1.4, (true, true) => 1.47, (true, false) => 0.98 } } });
                let warm = 1.0 + 0.006 * (o.tj - 25.0);
                b.add(Device::Resistor { p: dn, n: din, r: if new { 0.55e-3 } else if hv { 1.7e-3 } else { 0.9e-3 } * warm });
                // HV: large-signal threshold and gain from the transfer curve (100 A at 6 V, 400 A at 7.4 V); slow is 0.5 V lower, as the table's minimum.
                let vt0 = if new { (if slow { 3.37 } else { 4.27 }) - 4e-3 * (o.tj - 25.0) } else { (match (hv, slow) { (true, true) => 4.1, (true, false) => 4.6, (false, true) => 2.2, (false, false) => o.vth }) - if hv { 4e-3 } else { 6e-3 } * (o.tj - 25.0) };
                // gfs 280 S typical at 100 A gives kp = gfs^2 / 2I.
                let model = MosfetModel { kp: if new { 800.0 } else if hv { 102.0 } else { 392.0 } / warm, vt0, lambda: 0.0, polarity: Polarity::N };
                let id = b.add(Device::Mosfet { d: din, g: gin, s: sn, model });
                let body = b.add(Device::Power(PowerDevice::Clamp { a: sn, k: din, model: ClampModel { v_br: if hv { 150.0 } else { 100.0 }, i_test: 1e-3, r_br: 0.01, v_f0: 0.75, r_f: 1e-3 } }));
                let (ciss, qgd) = if new { if slow { (17.6e-9, 44e-9) } else { (13.6e-9, 29e-9) } } else { match (hv, slow) { (false, true) => (16e-9, 51e-9), (false, false) => (12e-9, 34e-9), (true, true) => (6.4e-9, 24e-9), (true, false) => (4.9e-9, 15.7e-9) } };
                let (vq, ci) = if new { (50.0, if slow { 67e-12 } else { 44e-12 }) } else if hv { (75.0f64, 25e-12) } else { (50.0, 80e-12) };
                b.add(Device::Capacitor { p: gin, n: sn, c: ciss });
                // Gate-drain charge over 0 to 50 V, falling with voltage.
                let c0 = (qgd - ci * vq) / (8.0 * (vq / 8.0).atan());
                b.add(Device::Power(PowerDevice::Mlcc { p: din, n: gin, model: MlccModel { c0: c0 + ci, c_inf: ci, v_half: 8.0 } }));
                b.add(Device::Power(PowerDevice::Mlcc { p: din, n: sn, model: if new { MlccModel { c0: 2.2e-8, c_inf: 4.5e-9, v_half: 10.0 } } else { MlccModel { c0: 1e-8, c_inf: 1.5e-9, v_half: 10.0 } } }));
                fets.insert(r.to_string(), Fet { id, body, d: di, s, g: gi, soa: Recorder::new(Stress::Soa { lines: lines(kind) }), e: 0.0, i: 0.0, v: 0.0, vlin: 0.0, w: 0.0, t_lin: 0.0, foster: [0.0; 5], hot: 0.0, vgs: (0.0, 0.0), ea: 0.0, kind, log: vec![], top: 0.0 });
            }
            b'Q' if p.value.contains("ZXMP10A13F") => {
                let (g, s, d) = (pin("1"), pin("2"), pin("3"));
                let ids = (b.net(d), b.net(g), b.net(s));
                b.add(Device::Mosfet { d: ids.0, g: ids.1, s: ids.2, model: MosfetModel { kp: 0.14, vt0: -3.0, lambda: 0.0, polarity: Polarity::P } });
                diode(&mut b, d, s, ClampModel::rectifier(0.7, 0.3));
                cap(&mut b, g, s, 130e-12); cap(&mut b, g, d, 12e-12);
            }
            b'Q' if p.value.contains("AO3401A") => {
                // AOS sheet: threshold -0.5 to -1.3 V, 17 S at 4 A, 645 pF.
                let (g, s, d) = (b.net(pin("1")), b.net(pin("2")), b.net(pin("3")));
                b.add(Device::Mosfet { d, g, s, model: MosfetModel { kp: 25.0, vt0: -0.9, lambda: 0.0, polarity: Polarity::P } });
                diode(&mut b, pin("3"), pin("2"), ClampModel::rectifier(0.7, 0.1)); cap(&mut b, pin("1"), pin("2"), 600e-12); cap(&mut b, pin("1"), pin("3"), 55e-12);
            }
            b'Q' if p.value.contains("BSS138") => {
                // onsemi BSS138: threshold 0.8 to 1.5 V, 0.7 Ohm at 10 V, 27 pF.
                let (g, s, d) = (b.net(pin("1")), b.net(pin("2")), b.net(pin("3")));
                b.add(Device::Mosfet { d, g, s, model: MosfetModel { kp: 0.17, vt0: o.set.get(r).copied().unwrap_or(1.3), lambda: 0.0, polarity: Polarity::N } });
                diode(&mut b, pin("2"), pin("3"), ClampModel::rectifier(0.7, 1.0)); cap(&mut b, pin("1"), pin("2"), 21e-12); cap(&mut b, pin("1"), pin("3"), 6e-12);
            }
            b'Q' if p.value.contains("2N7002") || p.value.contains("BSS123") => {
                let (g, s, d) = (b.net(pin("1")), b.net(pin("2")), b.net(pin("3")));
                b.add(Device::Mosfet { d, g, s, model: MosfetModel { kp: 0.2, vt0: o.set.get(r).copied().unwrap_or(if o.vgr > 0.0 { o.vgr } else { 1.8 }), lambda: 0.0, polarity: Polarity::N } });
                diode(&mut b, pin("2"), pin("3"), ClampModel::rectifier(0.7, 1.0)); if p.value.contains("BSS123L") { cap(&mut b, pin("1"), pin("2"), if r == "Q40" { o.q40g } else { 21.5e-12 }); cap(&mut b, pin("1"), pin("3"), 3e-12); } else { cap(&mut b, pin("1"), pin("2"), 40e-12); }
            }
            b'Q' if !["FMMT593", "MMBT5401", "MMBT5551"].iter().any(|m| p.value.contains(m)) => bad.push(format!("FAIL {r}: no model for \"{}\"", p.value)),
            b'Q' => {
                let npn = p.value.contains("NPN");
                let (bn, e, c) = (pin("1"), pin("2"), pin("3"));
                                let beta = if p.value.contains("FMMT") { o.beta } else if npn { 60.0 } else { o.b54 };
                let model = BjtModel { is: if p.value.contains("FMMT") { 1e-13 } else { 1e-14 }, beta_f: beta, beta_r: 2.0, polarity: if npn { Polarity::N } else { Polarity::P } };
                let ids = (b.net(c), b.net(bn), b.net(e));
                let id = b.add(Device::Bjt { c: ids.0, b: ids.1, e: ids.2, model }); bjts.push((r.to_string(), bn.to_string(), e.to_string(), npn, 0.0, id, 0.0));
                cap(&mut b, bn, e, 30e-12); cap(&mut b, bn, c, 8e-12);
            }
            _ => {}
        }
    }
    // Cells, wiring, load.
    let (v0, v1, bf, pp, pn, x) = (b.net("#cells"), b.net("#c1"), b.net("B_FUSED"), b.net("PACK_POS"), b.net("PACK_NEG"), b.net("#l1"));
    let (pp, pn) = if o.lring > 0.0 { let (x, y) = (b.net("#pplug"), b.net("#pnlug")); for (p, q, l) in [(pp, x, 4.5), (y, pn, 2.5)] { b.add(Device::Inductor { p, n: q, l: l * o.lring }); b.add(Device::Resistor { p, n: q, r: 100.0 }); } (x, y) } else { (pp, pn) };
    b.add(Device::VSource { p: v0, n: 0, v: o.pack });
    let r_sh = 0.5e-3;
    let r_load = (0.12 * o.r).max(1e-3);
    let r_cell = o.r - r_load - r_sh;
    b.add(Device::Resistor { p: v0, n: v1, r: r_cell });
    b.add(Device::Inductor { p: v1, n: bf, l: o.l * o.cell });
    b.add(Device::Inductor { p: pp, n: x, l: (o.l * (1.0 - o.cell)).max(1e-9) });
    let bolt = if o.run == "join" && o.cj > 0.0 { let k = b.net("#cj"); b.add(Device::Capacitor { p: k, n: pn, c: o.cj }); b.add(Device::Resistor { p: x, n: k, r: 1e9 }) } else { b.add(Device::Resistor { p: x, n: pn, r: o.load }) };
    if o.v33 >= 0.0 { let k = b.net("+3V3"); o.s33.set(b.add(Device::VSource { p: k, n: 0, v: if o.up >= 0.0 { 0.0 } else { o.v33 } })); }
    // The AFE is awake: its 1.8 V is up, which switches U7 on where a board uses it for that.
    if parts.iter().any(|p| p.refdes == "Q50" && p.value.contains("AFE awake")) { let k = b.net("AFE_REG18"); b.add(Device::VSource { p: k, n: 0, v: 1.8 }); }
    // +5V from rose#36 on: fed through 10 mOhm until a run lets it fade into a constant current. F1 is a wire here, +5V_RAW follows +5V, both test pins are low.
    let five = parts.iter().any(|p| p.refdes == "R149").then(|| { let (k, v, raw) = (b.net("#5"), b.net("+5V"), b.net("+5V_RAW")); b.add(Device::VSource { p: k, n: 0, v: 5.0 }); b.add(Device::Resistor { p: v, n: raw, r: 1.0 });
        let (f, bf) = (b.net(&pin(parts, "F1", "2")), b.net("B_FUSED")); b.add(Device::Resistor { p: f, n: bf, r: 0.1 }); let t = b.net("SUP_TEST"); b.add(Device::Resistor { p: t, n: 0, r: 50.0 });
        let h = b.net("SUP_H"); [b.add(Device::Resistor { p: k, n: v, r: 0.01 }), b.add(Device::ISource { p: v, n: 0, i: 0.0 }), b.add(Device::Resistor { p: h, n: 0, r: 1e9 })] });
    let own = parts.iter().find(|p| p.value.contains("INA301A1")).map(|u10| {
        let at = |r: &str, n: &str| pin(parts, r, n); let p = |n: &str| pin(parts, &u10.refdes, n);
        let (vs, limit, arm, alert, inn, inp) = (p("1"), p("3"), p("5"), p("6"), p("7"), p("8"));
        let (vn, ln, an) = (b.net(&vs), b.net(&limit), b.net(&alert));
        b.add(Device::Resistor { p: vn, n: 0, r: 6.6e3 });
        let src = b.add(Device::ISource { p: ln, n: 0, i: if o.v33 > 1.8 && o.up < 0.0 { 80e-6 } else { 0.0 } });
        let od = b.add(Device::Resistor { p: an, n: 0, r: 1e9 }); // 0.3 V at 3 mA is the most TI allows: 100 Ohm
        let (r0, r1) = (b.net("#rst"), b.net(&at("C89", "1"))); let rst = b.add(Device::VSource { p: r0, n: 0, v: 0.0 }); b.add(Device::Resistor { p: r0, n: r1, r: 50.0 });
        let test = ["Q32", "Q33"].map(|q| { let g = b.net(&at(q, "1")); b.add(Device::Resistor { p: g, n: 0, r: 1e9 }) });
        Own { vs, limit, arm, alert, inn, inp, hold: at("Q29", "1"), state: at("Q29", "3"), sense: at("Q35", "3"), read: parts.iter().any(|p| p.refdes == "Q36").then(|| at("Q36", "3")), src, od, rst, test, delay: o.u10[0], scale: o.u10[1], since: None, low: false, at: None }
    });
    // A charger on the output, off (1 MOhm) unless a run asks for it.
    let (cv, ci) = (b.net("#charger"), pp);
    b.add(Device::VSource { p: cv, n: pn, v: o.pack + 3.0 });
    let hw = { let (a, c) = (b.net(if o.hw[4] == 2.0 { "DSG_OFF" } else { "DSG_DRV" }), if o.hw[4] == 1.0 { pp } else { b.net("B_NEG") }); b.add(Device::Resistor { p: a, n: c, r: 1e10 }) };
    if o.dcl { let id = small_diode(&mut b, "NEG_CLAMP", "AFE_DSG", o.tj, o.dc, 0.0); clamps.push(("D+DSG".into(), id, "NEG_CLAMP".into(), "AFE_DSG".into(), 0.0, 0.0, 0.0)); }
    let charger = b.add(Device::Resistor { p: cv, n: ci, r: 1e6 });
    // TP4 to TP5, open until the latch is cleared by hand.
    let clear = { let (a, c) = (b.net(&pin(parts, "TP4", "1")), b.net(&pin(parts, "TP5", "1"))); b.add(Device::Resistor { p: a, n: c, r: 1e9 }) };
    // Buck input current, about 1.3 W, and the logic pins that watch the latch.
    for (net, r) in [(&u.buck, 1.8e3), (&u.buck_en, 1e6), (&u.ovp_afe, 1e6), (&u.ovp_mcu, 1e6), (&u.lat_mcu, 1e6), (&u.srp, 1e7), (&u.srn, 1e7), (&u.pack, 1e6)] { let n = b.net(net); b.add(Device::Resistor { p: n, n: 0, r }); }
    if o.fw > 0.0 { fw = Some(b.add(Device::Power(PowerDevice::Clamp { a: pn, k: pp, model: ClampModel::rectifier(0.7, o.fw) }))); }
    for k in 0..o.extra as usize { let id = diode(&mut b, "B_NEG", "B_FUSED", ClampModel::tvs(56.7 + o.tvs, 1e-3, 82.4 + o.tvs, 60.7)); clamps.push((format!("D21+{k}"), id, "B_NEG".into(), "B_FUSED".into(), 0.0, 0.0, 0.0)); }
    if o.pull > 0.0 { let k = b.net("#pull"); let d = b.net("DSG_DRV"); b.add(Device::Resistor { p: d, n: k, r: o.pull }); diode(&mut b, "#pull", "LAT_N", ClampModel::rectifier(0.7, 1.5)); }
    // AFE. On: BAT + 11 V behind 2.5 k (21 us rise into 20 nF). DSG off: pulls towards VSS until it is below LD.
    // CHG off: towards BAT, 46 us into 20 nF, about 1 k.
    let ideal = |r: f64, on: bool| SwitchModel { r_on_25: r, alpha: 0.0, t_j: 25.0, r_off: o.leak, diode: ClampModel::rectifier(1e6, 1.0), on };
    let (bat, cp, chg, dsg) = (b.net(&u.bat), b.net("#cp"), b.net(&u.chg), b.net(&u.dsg));
    // pump= uA: C23 at CP1, refilled by what TI gives the pump (470 nF to 11 V in about 60 ms, 86 uA). A diode from BAT stands in for its way below 11 V, which TI does not give.
    let pump = if o.pump > 0.0 { b.add(Device::Capacitor { p: cp, n: bat, c: loon::number(&parts.iter().find(|p| p.pins.values().any(|x| *x == pin(parts, "U1", "46")) && p.refdes.starts_with('C')).expect("no capacitor at CP1").value).unwrap() }); diode(&mut b, &u.bat, "#cp", ClampModel::rectifier(0.7, 10.0)); Some((b.add(Device::ISource { p: cp, n: 0, i: 0.0 }), b.add(Device::ISource { p: bat, n: 0, i: 0.0 }), o.pump, o.on)) } else { b.add(Device::VSource { p: cp, n: bat, v: o.on }); None };
    let mut sw = |d, s, r, on| b.add(Device::Power(PowerDevice::Switch { d, s, model: ideal(r, on) }));
    let dsg = [sw(cp, dsg, 2500.0, true), sw(dsg, 0, o.r_afe, false)];
    let chg = [sw(cp, chg, 2500.0, true), sw(chg, bat, 1000.0, false)];
    // PDSG: 8.4 V below BAT when on, BAT when off.
    let (pd, pg) = (b.net("#pd"), b.net(&u.pdsg));
    b.add(Device::VSource { p: bat, n: pd, v: 8.4 });
    let pd = [b.add(Device::Power(PowerDevice::Switch { d: pg, s: pd, model: ideal(2e3, false) })), b.add(Device::Power(PowerDevice::Switch { d: pg, s: bat, model: ideal(2e3, true) }))];
    let sc = b.net(&u.cout);
    let count = b.add(Device::VSource { p: sc, n: 0, v: 0.0 });
    let (u42, u41, u43) = (u.pack.clone(), u.ld.clone(), u.dsg.clone());
    let small = parts.iter().filter(|p| p.refdes.starts_with('D') && ["BAS21", "BAS16", "1N4148"].iter().any(|x| p.value.contains(x))).filter_map(|p| Some((p.refdes.clone(), p.pins.get("1")?.clone(), p.pins.get("2")?.clone()))).collect();
    Sim { five, fade: o.fade, mon: (o.mon, None, false), cold: o.up >= 0.0, small, b: b.build(1e-9), fets, clamps, bolt, own, pump, dsg, chg, count, t: 0.0, tj: o.tj, shunts, u, unseen, charger, hw, clear, pd, peak_i: 0.0, next: 0.0, trace: o.trace, bjts, low: vec![("U1.42 PACK", u42, 0.0, 0.0), ("U1.41 LD", u41, 0.0, 0.0), ("U1.43 DSG", u43, 0.0, 0.0)], fw, fw_i: (0.0, 0.0), bad }
}

impl Sim {
    fn v(&self, n: &str) -> f64 { self.b.volts(n).unwrap_or(f64::NAN) }
    fn set(&mut self, id: usize, x: f64) { if self.b.env().value(id) != Some(x) { self.b.env().set_value(id, x); self.b.env().mark_discontinuity(); } }
    fn step(&mut self, h: f64) -> Result<f64, String> {
        // A step the solver can't take is tried again in fifths.
        if let Err(e) = self.b.step(h) { if h < 1e-12 { return Err(format!("{e} (t = {:.3} us)", self.t * 1e6)) } let mut i = 0.0; for _ in 0..5 { i = self.step(h / 5.0)?; } return Ok(i) }
        self.t += h;
        let cur = self.b.env().observe().device_currents;
        let total: f64 = -self.shunts.iter().map(|k| cur[*k]).sum::<f64>();
        self.peak_i = self.peak_i.max(total.abs());
        if let Some(f) = self.fw { let i = cur[f].max(0.0); self.fw_i.0 = self.fw_i.0.max(i); self.fw_i.1 += i * i * h; }
        let b = &self.b;
        let v = |n: &str| b.volts(n).unwrap();
        for f in self.fets.values_mut() {
            let (vds, vgs, ch, av) = (v(&f.d) - v(&f.s), v(&f.g) - v(&f.s), cur[f.id], -cur[f.body]);
            let i = ch + av;
            let w = vds * i;
            f.soa.push(Sample { t: self.t, dt: h, v: vds.abs(), i, p: w.max(0.0) });
            if vds.abs() < 100.0 { f.top = f.top.max(i.max(0.0) / vcad_ecad_sim::circuit::margin::soa_current(&lines(f.kind), vds.abs().max(0.1), 1e-6)); } else { f.top = f64::INFINITY; }
            // Every 50 ns: time, energy so far, energy times voltage so far.
            { let e = f.log.last().map_or([self.t, 0.0, 0.0, 0.0, 0.0], |x| *x); let (de, dv) = (w.max(0.0) * h, w.max(0.0) * h * vds.abs()); if f.log.is_empty() || self.t - e[3] >= 50e-9 { f.log.push([self.t, e[1] + de, e[2] + dv, self.t, e[4] + vds.abs() * h]); } else { let l = f.log.last_mut().unwrap(); *l = [self.t, e[1] + de, e[2] + dv, e[3], e[4] + vds.abs() * h]; } }
            f.i = f.i.max(i.abs()); f.v = f.v.max(vds); f.w = f.w.max(w);
            f.vgs = (f.vgs.0.min(vgs), f.vgs.1.max(vgs));
            if vds > if f.kind == 1 { 140.0 } else { 90.0 } && av > 0.1 { f.ea += vds * av * h; }
            if vds > 2.0 && i > 1.0 { f.t_lin += h; f.e += w * h; f.vlin = f.vlin.max(i); }
            let mut rise = 0.0;
            for (x, (r, tau)) in f.foster.iter_mut().zip(match f.kind { 0 => ZTH, 1 => ZTH_HV, _ => ZTH_7 }) { *x += h * (w.max(0.0) * r - *x) / tau; rise += *x; }
            f.hot = f.hot.max(rise);
        }
        for q in &mut self.low { let x = v(&q.1); q.2 = q.2.min(x); if x < -0.3 { q.3 += h; } }
        for q in &mut self.bjts { let x = v(&q.1) - v(&q.2); q.4 = q.4.max(if q.3 { -x } else { x }); { let c = cur[q.5].abs(); if c < 50.0 { q.6 = q.6.max(c); } } }
        for c in &mut self.clamps { let i = -cur[c.1]; let w = i * (v(&c.3) - v(&c.2)); c.4 = c.4.max(w); c.5 += w.max(0.0) * h; c.6 = c.6.max(i.abs()); }
        if let Some((a, z, every)) = self.trace { if self.t >= a && self.t < z && self.t >= self.next { self.next = self.t + every;
            println!("    {:8.2} us  I {total:6.0}  B+ {:5.1}  mid {:5.1}  P+ {:6.1}  AFE_DSG {:5.1}  drv {:5.1}  bus-src {:5.1}  freewheel {:5.0} A  Ich {:?}", self.t * 1e6, v("B_FUSED"), v("FET_MID"), v("PACK_POS"), v("AFE_DSG"), v("DSG_DRV"), v("DSG_GB") - v("PACK_POS"), self.fw.map_or(0.0, |f| cur[f]), self.fets.iter().skip(self.fets.len() / 2).map(|(_, f)| cur[f.id].round()).collect::<Vec<_>>()) } }
        self.u10();
        if let Some((a, z, max, on)) = self.pump { let i = max * ((on - self.v("#cp") + self.v(&self.u.bat)) / 0.2).clamp(0.0, 1.0); self.b.env().set_value(a, i); self.b.env().set_value(z, -i); }
        Ok(total)
    }
    /// +3V3 while +5V fades: U9 as 0.15 V of drop. sup= V: a supply monitor that shorts SUP_H below that voltage.
    fn supply(&mut self, s33: &std::cell::Cell<usize>) {
        let v5 = self.v("+5V"); self.set(s33.get(), (v5 - 0.15).clamp(0.0, 3.3));
        let f = self.five.unwrap(); if v5 < 0.05 { self.set(f[1], 0.0); }
        // U12 (TPS3700): mon= V is the falling threshold at +5V. The delay starts 0.1 V under it (10 mV at the pin), the output is 50 Ohm (250 mV at 5 mA), and it lets go
        // without delay 0.05 V above, which is the shortest pull TI's typical hysteresis allows.
        let (m, _, _) = self.mon; if m[0] > 0.0 { if v5 < m[0] - 0.105 { self.mon.1.get_or_insert(self.t); } if v5 > m[0] + 0.05 { self.mon.1 = None; self.mon.2 = false; } if self.mon.1.is_some_and(|t| self.t >= t + m[1]) { self.mon.2 = true; } }
        let low = v5 < self.fade[4] || self.mon.2; self.set(f[2], if self.mon.2 { 50.0 } else if low { 100.0 } else { 1e9 });
    }
    fn u10(&mut self) {
        let Some(mut u) = self.own.take() else { return };
        let up = self.v(&u.vs) > self.fade[3];
        let over = up && 20.0 * (self.v(&u.inp) - self.v(&u.inn)) > self.v(&u.limit) * u.scale;
        u.since = if over { u.since.or(Some(self.t)) } else { None };
        if !up && u.low { println!("  U10 loses its supply at {:.2} us while it holds ALERT: TRIP_VS {:.2} V, +3V3 {:.2}, +5V {:.2}", self.t * 1e6, self.v(&u.vs), self.v("+3V3"), self.v("+5V")); }
        if u.since.is_some_and(|t| self.t >= t + u.delay) { if !u.low { u.at.get_or_insert(self.t); } u.low = true; } else if !up || self.v(&u.arm) < 0.9 && !over { u.low = false; }
        let (src, od, low) = (u.src, u.od, u.low); self.own = Some(u);
        self.set(src, if up { 80e-6 } else { 0.0 }); self.set(od, if low { 100.0 } else { 1e9 });
    }
    /// The trip latch at rest, or set.
    fn latched(&mut self, want: bool, when: &str) {
        let Some(u) = &self.own else { return };
        let (h, st) = (self.v(&u.hold), self.v(&u.state));
        self.need(if want { h > 4.0 } else { h < 0.5 }, format!("own trip latch: {h:.2} V on its gate, should be {} ({when})", if want { "set" } else { "clear" }));
        if self.v("+3V3") > 3.0 { self.need(if want { st < 0.5 } else { st > 2.6 }, format!("own trip state to the processor: {st:.2} V ({when})")); }
    }
    fn afe(&mut self, dsg_on: bool, chg_on: bool) {
        let pull = !dsg_on && self.v(&self.u.dsg) > self.v(&self.u.ld) - 0.2;
        let (d, c) = (self.dsg, self.chg);
        self.set(d[0], dsg_on as u8 as f64); self.set(d[1], pull as u8 as f64);
        self.set(c[0], chg_on as u8 as f64); self.set(c[1], !chg_on as u8 as f64);
    }
    fn settle(&mut self, v: f64, live: bool) -> Result<(), String> {
        let g = v + 10.0;
        let mut n = vec![("#cells", v), ("#c1", v), ("B_FUSED", v), ("AFE_BAT_D", v), ("AFE_BAT", v), ("BUCK_D", v), ("BUCK_VIN", v), ("CHG_OFF", v), ("CHG_PD", v), ("TRIP_N", v), ("TRIP_PB", v), ("TRIP_PBD", v), ("TRIP_C", 1.0f64.max(v)), ("TRIP_RB", 3.3), ("TRIP_RD", 3.3), ("TRIP_LOW", 0.0), ("TRIP_VS", self.b.volts("+3V3").map_or(0.0, |_| if self.cold { 0.0 } else { 3.3 })), ("TRIP_ALERT_N", 3.3), ("TRIP_ARM", 3.3), ("TRIP_E", 3.3), ("TRIP_LIMIT", 1.99), ("TRIP_T1_N", 3.3), ("TRIP_T2_N", 3.3), ("TRIP_SENSE_N", 3.3), ("+5V", 5.0), ("#5", 5.0), ("+5V_RAW", 5.0), ("SUP_H", 2.94), ("SUP_G", 0.0), ("SUP_N", v), ("SUP_CPD", v), ("SUP_DIV", 1.25), ("BUCK_F", v), ("LAT_N", v), ("LAT_PB", v), ("LAT_PD", v), ("+3V3", 3.3), ("NEG_CLAMP", if self.cold { 0.0 } else { 0.5 })];
        if live { n.extend([("DSG_SW", v + 11.0), ("DSG_SWG", v), ("DSG_SWB", v + 11.0), ("DSG_SWPD", v + 11.0), ("PDSG_G", v), ("PDSG_RES", v), ("AFE_PACK", v), ("#pd", v - 8.4), ("#charger", v + 3.0), ("FET_MID", v), ("PACK_POS", v), ("#dl", v), ("#l1", v), ("DSG_OFF", v + 10.0), ("DSG_PD", v + 10.0), ("TRIP_PD", v + 10.0), ("TRIP_SWPD", v + 11.0), ("GSN_G", v), ("GSN_D", v + 10.0), ("GSN_L", 0.149 * (v + 10.0)), ("AFE_LD", v), ("#cp", v + 11.0), ("AFE_CHG", v + 11.0), ("AFE_DSG", v + 11.0), ("CHG_DRV", g), ("DSG_DRV", g), ("CHG_GB", g), ("DSG_GB", g), ("CHG_G1", g), ("CHG_G2", g), ("CHG_G3", g), ("CHG_G4", g), ("DSG_G1", g), ("DSG_G2", g), ("DSG_G3", g), ("DSG_G4", g)]); }
        let own: Vec<(String, f64)> = if live { (1..=8).flat_map(|k| [(format!("Q{k}#g"), g), (format!("Q{k}#d"), v)]).collect() } else { vec![] };
        n.extend(own.iter().map(|(a, b)| (a.as_str(), *b)));
        self.b.precharge(&n);
        for _ in 0..2000 { self.step(0.5e-6)?; }
        for _ in 0..1000 { self.step(5e-6)?; }
        self.reset(); Ok(())
    }
    /// The clock back to 0; U12's running delay moves with it.
    fn zero(&mut self) { if let Some(t) = &mut self.mon.1 { *t -= self.t; } self.t = 0.0; }
    fn reset(&mut self) {
        self.zero(); self.fw_i = (0.0, 0.0); self.peak_i = 0.0; self.next = 0.0; self.b.restart_recorders();
        for f in self.fets.values_mut() { f.soa = Recorder::new(Stress::Soa { lines: lines(f.kind) }); f.e = 0.0; f.i = 0.0; f.v = 0.0; f.vlin = 0.0; f.w = 0.0; f.t_lin = 0.0; f.foster = [0.0; 5]; f.hot = 0.0; f.vgs = (0.0, 0.0); f.ea = 0.0; f.log.clear(); f.top = 0.0; }
        for c in &mut self.clamps { c.4 = 0.0; c.5 = 0.0; c.6 = 0.0; }
        for q in &mut self.bjts { q.4 = 0.0; q.6 = 0.0; }
        for q in &mut self.low { q.2 = 0.0; q.3 = 0.0; }
        if let Some(u) = &mut self.own { u.at = None; u.since = None; }
    }
    fn need(&mut self, ok: bool, what: String) { if !ok && !self.bad.iter().any(|b| b[5..] == what) { self.bad.push(format!("FAIL {what}")) } }
    /// What must be true with everything on and current flowing.
    fn healthy(&mut self, pack: f64, when: &str) {
        let gates: Vec<(String, f64)> = self.fets.iter().map(|(n, f)| (n.clone(), self.v(&f.g) - self.v(&f.s))).collect();
        for (n, v) in gates { self.need((9.0..17.0).contains(&v), format!("{n}: gate {v:.1} V over source with the pack on, needs 9 to 17 ({when})")); }
        let drop = self.v("B_FUSED") - self.v("PACK_POS");
        self.need(drop.abs() < 0.5, format!("{drop:.2} V lost across the FETs with the pack on, limit 0.5 ({when})"));
        let bf = self.v("B_FUSED");
        for (pin, net, lo, hi) in [("U1.47 BAT", self.u.bat.clone(), bf - 2.0, pack + 2.0), ("U7.2 VIN", self.u.buck.clone(), bf - 2.0, pack + 1.0), ("U7.3 EN", self.u.buck_en.clone(), 1.8, 100.0),
            ("U3.12 latch sense, low = latched", self.u.lat_mcu.clone(), 2.6, 3.6), ("U3.10 backup trip, low = tripped", self.u.ovp_mcu.clone(), 2.6, 3.6), ("U1.29 overvoltage", self.u.ovp_afe.clone(), -0.3, 0.6), ("U1.41 LD", self.u.ld.clone(), bf - 2.0, pack + 1.0), ("U1.42 PACK", self.u.pack.clone(), bf - 2.0, pack + 1.0)] {
            let v = self.v(&net);
            self.need((lo..=hi).contains(&v), format!("{pin}: {v:.2} V with the pack on, needs {lo:.1} to {hi:.1} ({when})"));
        }
        self.latched(false, when);
        if let Some(u) = &self.own { let (x, a) = (self.v(&u.sense), self.v(&u.alert)); self.need(x < 0.5, format!("gate reading {x:.2} V with the discharge gates up, should be low ({when})")); self.need(a > 2.6, format!("U10.6 ALERT {a:.2} V, should be high ({when})")); }
        let i = { let c = self.b.env().observe().device_currents; -self.shunts.iter().map(|k| c[*k]).sum::<f64>() };
        let seen = (self.v(&self.u.srn) - self.v(&self.u.srp)) / 0.5e-3;
        if i.abs() > 10.0 { self.need((seen / i - 1.0).abs() < 0.05, format!("U1.18/U1.20 read {seen:.1} A while {i:.1} A flows, limit 5 % ({when})")); }
    }
    fn dead(&mut self, when: &str) { let v = self.v("PACK_POS") - self.v("PACK_NEG"); self.need(v.abs() < 2.0, format!("P+ is at {v:.1} V when it should be dead ({when})")); }
    fn verdict(&self) -> Result<(), String> {
        // The most each small diode can have seen backwards: its cathode's highest less its anode's lowest, whenever they came, so an upper bound.
        for (n, k, a) in &self.small { if let (Some(x), Some(y)) = (self.b.range(k), self.b.range(a)) { println!("  {n} backwards: at most {:.0} V ({k} {:.0}, {a} {:.0})", x.1 - y.0, x.1, y.0); } }
        for x in &self.bad { println!("  {x}"); }
        println!("  this run leaves out: {}", self.unseen.join(" "));
        if self.bad.is_empty() { println!("  PASS for the parts it models"); Ok(()) } else { Err(format!("{} limits failed", self.bad.len())) }
    }
    fn report(&mut self) {
        let rating = |kind: u8| vcad_ecad_sim::circuit::margin::Rating { name: "SOA".into(), stress: Stress::Soa { lines: lines(kind) }, min: None, max: Some(1.0), source: String::new(), needs: vec![] };
        // The chart is for 25 C; its thermal part scales with the headroom to 175 C.
        let derate = (175.0 - self.tj) / 150.0;
        let mut bad = vec![];
        let mut lim = |part: &str, what: &str, x: f64, max: f64| if !(x <= max) { bad.push(format!("FAIL {part}: {what} {x:.2}, limit {max}")) };
        for (n, f) in &self.fets {
            let s = f.soa.margin(n, &rating(f.kind), 0.1, &[], false, None).value.unwrap_or(f64::NAN) / derate;
            let run = s; let (one, at) = pulses(&f.log, f.top, f.kind, self.tj, f.hot); let peak = f.top / ((175.0 - self.tj) / 150.0);
            let from = f.log.windows(2).find(|q| (q[1][4] - q[0][4]) / (q[1][0] - q[0][0]).max(1e-12) > 2.0).map_or(f64::INFINITY, |q| q[0][0]); let c = counts(&f.log, from, f.kind, self.tj); let s = peak.max(one).max(c.window.0).max(c.tail); // audit, 2026-12-22: the window with 15 us of tail decides
            lim(n, "share of the limit curve", s, 0.7);
            lim(n, "VDS", f.v, 90.0);
            lim(n, "VGS", f.vgs.1.max(-f.vgs.0), 20.0);
            lim(n, "junction C", self.tj + f.hot, 175.0);
            println!("  {n}: peak {:5.0} A, {:5.0} A while VDS > 2 V, VDS {:5.1} V, {:7.4} J, {:6.0} W, half on {:6.2} us, share {s:5.2} = highest of: peak current {peak:.2}, one pulse {one:.2} (over {:.1} us), worst window {:.2} ({:.2} us long, {:.2} us after VDS passed 2 V; {:.2} with 15 us of tail); running, capped {:.2}, uncapped {:.2} ({run:.2}) at {:.1} A {:.1} V {:.4} J {:.2} us after 2 V as a pulse of {:.0} us; junction {:4.0} C, VGS {:5.1} to {:4.1} V{}", f.i, f.vlin, f.v, f.e, f.w, f.t_lin * 1e6, at * 1e6, c.window.0, c.window.1 * 1e6, c.window.2 * 1e6, c.tail, c.capped, c.running[0], c.running[1], c.running[2], c.running[3], c.running[4], c.running[5], self.tj + f.hot, f.vgs.0, f.vgs.1, if f.ea > 0.0 { format!(", AVALANCHE {:.3} J", f.ea) } else { String::new() });
        }
        for (n, max) in [(self.u.bat.as_str(), 85.0), (&self.u.chg, 85.0), (&self.u.dsg, 85.0), (&self.u.ld, 85.0), (&self.u.pack, 85.0), (&self.u.buck, 100.0), (&self.u.srp, 2.1), (&self.u.srn, 2.1), (&self.u.ovp_afe, 5.5), (&self.u.ovp_mcu, 5.5), (&self.u.lat_mcu, 5.5)] { match self.b.range(n) { Some((_, b)) => lim(n, "volts", b, max), None => lim(n, "net not found, volts", f64::NAN, max) } }
        for q in &self.bjts { lim(&q.0, "reverse base-emitter V", q.4, 5.0); }
        for (n, _, a, k, w, j, i) in &self.clamps { let _ = (a, k, i); let e = if n.starts_with("D2") && n != "D29" || n == "D1" { 5.0 } else { 0.05 }; if *j > e { bad.push(format!("FAIL {n}: {j:.3} J absorbed, {w:.0} W peak, limit {e} J (rule of thumb)")) } }
        for q in &self.low { if q.2 < -0.3 { bad.push(format!("FAIL {}: down to {:.2} V, below -0.3 V for {:.1} us, limit -0.3 (no pin diode in the model)", q.0, q.2, q.3 * 1e6)) } }
        println!("  lowest: {}", self.low.iter().map(|q| format!("{} {:.2} V, {:.1} us below -0.3", q.0, q.2, q.3 * 1e6)).collect::<Vec<_>>().join("; "));
        self.bad.extend(bad);
        if let Some(q) = self.bjts.iter().find(|q| q.0 == "Q36") { println!("  Q36 emitter over base backwards: at most {:.2} V, limit 5", q.4); }
        println!("  transistors, peak current: {}", self.bjts.iter().filter(|q| q.6 > 0.02).map(|q| format!("{} {:.2} A", q.0, q.6)).collect::<Vec<_>>().join(", "));
        if self.fw.is_some() { println!("  freewheel diode: peak {:.0} A, {:.3} A2s", self.fw_i.0, self.fw_i.1); }
        for c in &self.clamps { if c.4 > 0.3 || c.6 > 0.05 { println!("  {}: peak {:6.1} W, {:.4} J, {:.2} A", c.0, c.4, c.5, c.6); } }
        for n in ["B_FUSED", "PACK_POS", "FET_MID", "AFE_BAT", "AFE_CHG", "AFE_DSG", "AFE_LD", "BUCK_VIN", "LAT_B", "LAT_N"] { if let Some((a, b)) = self.b.range(n) { print!("  {n} {a:.1}..{b:.1}"); } }
        println!();
    }
}

fn short(o: &Opt, parts: &[loon::Part]) -> Result<(), String> {
    let mut s = build(o, parts);
    let trip = o.acc * o.level;
    let mut acc = 0.0; let mut late = None::<f64>; // delay= beyond 15 us comes on top of the overdrive model
    s.settle(o.pack, true)?;
    s.healthy(o.pack, "before the short");
    let bolt = s.bolt;
    // The latch already pulling the gates down when the short lands.
    if o.lead >= 0.0 { let c = s.count; s.set(c, 6.0); let end = s.t + o.lead; while s.t < end { s.afe(true, true); s.step(50e-9)?; } println!("  latch triggered {:.0} us before the short: gates {:.1} and {:.1} V", o.lead * 1e6, s.v("CHG_GB") - s.v("B_FUSED"), s.v("DSG_GB") - s.v("PACK_POS")); s.reset(); }
    // The clamp's 47 k and 1 uF are slow: a short soon after +3.3 V comes up, or +3.3 V lost with the short.
    if o.up >= 0.0 { let k = o.s33.get(); s.set(k, 3.3); let end = s.t + o.up; while s.t < end { s.afe(true, true); s.step(2e-6)?; } println!("  +3.3 V up {:.0} ms before the short: NEG_CLAMP {:.3} V", o.up * 1e3, s.v("NEG_CLAMP")); s.reset(); }
    if o.drop { s.set(o.s33.get(), 0.0); }
    // i5= A: the 5 V converter stops and +5V fades into that current; the short lands wait= us after +5V has reached v5=.
    let fade = o.fade[0] > 0.0;
    if fade {
        assert!(!parts.iter().any(|p| p.refdes == "U12") || o.mon[0] > 0.0, "this netlist has U12: give mon= (4.06 to 4.23)");
        let f = s.five.expect("no +5V cut-off in this netlist"); s.set(f[0], 1e9); s.b.env().set_value(f[1], -o.fade[0]);
        let mut since = None; let gates = |s: &Sim| (s.v("CHG_GB") - s.v("B_FUSED"), s.v("DSG_GB") - s.v("PACK_POS"));
        let (mut dead, mut off) = (None, [None::<(f64, f64)>; 2]);
        let end = s.t + 0.5;
        // dip= V: +5V comes back as soon as it has reached that voltage. The latch has to be set before SUP_H is up again.
        if o.mon[2] > 0.0 {
            while s.v("+5V") > o.mon[2] { s.supply(&o.s33); s.afe(true, true); s.step(1e-6)?; }
            s.set(f[0], 0.01); let (t0, mut up, mut set) = (s.t, None, None); let (mut lo, mut nmax) = ((99.0f64, 99.0f64), 0.0f64);
            while s.t < t0 + 6e-3 { s.supply(&o.s33); s.afe(true, true); s.step(1e-6)?; let g = gates(&s); lo = (lo.0.min(g.0), lo.1.min(g.1)); if s.t > t0 + 3e-3 { nmax = nmax.max(g.1); } if s.v("TRIP_H") > 4.0 { set.get_or_insert(s.t - t0); } if s.v("SUP_N") < 2.0 { up = Some(s.t - t0); } }
            let us = |x: Option<f64>| x.map_or("never".into(), |t| format!("{:.0} us", t * 1e6));
            println!("  dip to {:.2} V: U12 pulled {}, latch gate over 4 V {}, SUP_N last low {}, latch gate {:.2} V at the end, lowest gates {:.1} and {:.1} V, discharge gates at most {nmax:.1} V after 3 ms", o.mon[2], if s.v("SUP_H") < 2.9 { "yes" } else { "no or long ago" }, us(set), us(up), s.v("TRIP_H"), lo.0, lo.1);
            if lo.1 < 8.0 && nmax > 2.0 { s.bad.push("FAIL the FETs went off and on again: the latch was not set in time".into()) }
            return s.verdict();
        }
        loop { s.supply(&o.s33); s.afe(true, true); s.step(if since.is_some() || s.v("+5V") < 4.5 { 0.5e-6 * o.step } else { 2e-6 })?;
            let g = gates(&s); if s.v("TRIP_VS") < o.fade[3] { dead.get_or_insert((s.t, s.v("+5V"))); }
            for (k, x) in [g.0, g.1].into_iter().enumerate() { if x < 2.0 { off[k].get_or_insert((s.t, s.v("+5V"))); } }
            if s.v("+5V") <= o.fade[1] { since.get_or_insert(s.t); } if since.is_some_and(|t| s.t >= t + o.fade[2]) || s.t > end { break } }
        let from = |k: usize| off[k].map_or("not yet".into(), |(t, _)| format!("{:.1} us", (t - since.unwrap_or(t)) * 1e6));
        println!("  after +5V has passed {:.3} V: charge gates off {}, discharge gates off {}", o.fade[1], from(0), from(1));
        let g = gates(&s); let ms = |x: Option<(f64, f64)>| x.map_or("not yet".into(), |(t, v)| format!("{:.3} ms at {v:.2} V", t * 1e3));
        println!("  +5V {:.2} V, +3V3 {:.2} V, {:.3} ms after the 5 V stops: U10 without supply {}, charge gates off {}, discharge gates off {}; gates {:.1} and {:.1} V, SUP_G {:.1} V, TRIP_N {:.1} V, latch gate {:.2} V", s.v("+5V"), s.v("+3V3"), s.t * 1e3, ms(dead), ms(off[0]), ms(off[1]), g.0, g.1, s.v("SUP_G"), s.v("TRIP_N"), s.v("TRIP_H"));
        for (n, f) in &s.fets { println!("  {n} while fading: {:.4} J, junction {:.0} C", f.e, s.tj + f.hot); }
        if off.iter().all(|x| x.is_some()) { println!("  both banks are already off when the short lands"); s.report(); return s.verdict() }
        if s.fets.values().all(|f| f.vlin == 0.0) { s.reset(); } else { s.zero(); s.next = 0.0; for f in s.fets.values_mut() { f.log.clear(); } if let Some(u) = &mut s.own { u.at = None; } }
    }
    s.set(bolt, (0.12 * o.r).max(1e-3));
    let (mut over, mut at, mut done) = (None, None, None); let mut own = None::<f64>;
    // hwt= A, hwf= us, hwd= us, hwl= us (sense loop inductance over its shunt's resistance, 1 us for 1 nH at 1 mOhm): a trip of its own beside the AFE. It pulls DSG_DRV to B- through 20 Ohm, or with hwp=1 to PACK_POS.
    let (mut hf, mut was, mut hot, mut hwat) = (0.0, 0.0, None::<f64>, None::<f64>);
    let (mut off, mut last) = (0.0, 0.0f64);
    while s.t < 400e-6 {
        let h = o.step * if s.t < 150e-6 { 5e-9 } else { 20e-9 };
        if fade { s.supply(&o.s33); }
        s.afe(at.is_none() || !o.afe, true);
        let i = s.step(h)?; last = i;
        if own.is_none() { if let Some(t) = s.own.as_ref().and_then(|u| u.at) { own = Some(t); off = i; println!("  own trip as drawn: U10 pulls ALERT at {:.2} us with {i:.0} A", t * 1e6); } }
        if o.hw[0] > 0.0 {
            let x = i + o.hw[3] * (i - was) / h; was = i; hf += (x - hf) * h / (o.hw[1] + h);
            if hot.is_none() && hf > o.hw[0] { hot = Some(s.t); }
            if hwat.is_none() && hot.is_some_and(|t| s.t >= t + o.hw[2]) { hwat = Some(s.t); s.set(s.hw, o.ro); if at.is_none() { at = Some(s.t); off = i; over.get_or_insert(s.t); } println!("  own trip: {:.1} us, gates pulled at {:.1} us with {i:.0} A", hot.unwrap() * 1e6, s.t * 1e6); }
        }
        if hwat.is_some_and(|t| s.t >= t + o.hwh) { s.set(s.hw, 100e3); }
        // What the AFE compares: its own two pins, after the filter on the board.
        let seen = (s.v(&s.u.srn) - s.v(&s.u.srp)) / 0.5e-3;
        if over.is_none() && seen > trip { over = Some(s.t); }
        acc = f64::max(acc + (seen - trip) * 0.5e-3 * h, 0.0);
        if at.is_none() && if o.aq > 0.0 { if acc >= o.aq { late.get_or_insert(s.t); } late.is_some_and(|t| s.t >= t + (o.delay - 15e-6).max(0.0)) } else { over.is_some_and(|t| s.t >= t + o.delay) } { at = Some(s.t); if own.is_none() { off = i; } }
        if (at.is_some() || own.is_some()) && done.is_none() && i < 0.02 * off { done = Some(s.t); }
    }
    if at.is_none() && own.is_none() && fade && last.abs() < 1.0 { println!("  neither trip needed: U12 had switched off, peak {:.0} A, {last:.2} A left after 400 us", s.peak_i); s.report(); return s.verdict() }
    if at.is_none() && own.is_none() { s.bad.push(format!("FAIL: the AFE never trips; peak {:.0} A", s.peak_i)); s.report(); return s.verdict() }
    let (t0, t1) = (own.unwrap_or_else(|| at.unwrap()), done); if let (Some(_), Some(x)) = (own, at) { println!("  the AFE's own command comes at {:.1} us", x * 1e6); } over.get_or_insert(t0);
    if s.own.is_some() && own.is_none() { if fade { println!("  the drawn trip does not fire") } else { s.bad.push("FAIL: the drawn trip never fires".into()) } }
    println!("  trip at {:.1} us, off command at {:.1} us with {off:.0} A; peak {:.0} A; current gone {} after the command", over.unwrap() * 1e6, t0 * 1e6, s.peak_i, t1.map_or("NEVER".into(), |t| format!("{:.2} us", (t - t0) * 1e6)));
    if done.is_none() { s.bad.push("FAIL: the current never stopped".into()) }
    s.report();
    // Short removed, 1 kOhm left on the output: it must stay dead.
    s.set(bolt, 1e3);
    let end = s.t + 60e-3;
    while s.t < end { let h = if s.t < 500e-6 { 20e-9 } else { 5e-6 }; s.afe(!o.afe, true); s.step(h)?; }
    s.dead("60 ms after a short-circuit trip"); if own.is_some() { s.latched(true, "60 ms after a short-circuit trip"); }
    s.verdict()
}

/// The own trip fires with no load while something else keeps the output at vbus (rbus ohms), holds 3 ms, then lets go.
fn hold(o: &Opt, parts: &[loon::Part], vbus: f64, _c: f64, rbus: f64) -> Result<(), String> {
    let mut s = build(o, parts);
    s.settle(o.pack, true)?;
    let (bolt, ch, hw) = (s.bolt, s.charger, s.hw); s.set(bolt, 1e4);
    let src = s.b.env().circuit().devices.iter().position(|x| matches!(x, Device::VSource { v, .. } if *v == o.pack + 3.0)).unwrap();
    s.b.env().set_value(src, vbus); if rbus < 1e4 { s.set(ch, rbus); }
    let go = |s: &mut Sim, t: f64, h: f64, on: bool| -> Result<(), String> { let end = s.t + t; while s.t < end { s.afe(on, true); s.step(h)?; } Ok(()) };
    go(&mut s, 5e-3, 2e-6, true)?; s.healthy(o.pack, "before the trip"); s.reset();
    let (gate, out) = (|s: &Sim| s.v("DSG_GB") - s.v("PACK_POS"), if o.hw[4] == 2.0 { "DSG_OFF" } else { "DSG_DRV" });
    let g0 = gate(&s); s.set(hw, o.ro);
    let (mut peak, mut down, mut last) = (0.0f64, None, 0.0);
    while s.t < 3e-3 { if s.t >= o.hwh { s.set(hw, 100e3); } s.afe(true, true); s.step(if s.t < 100e-6 { 10e-9 } else { 0.5e-6 })?; let r = s.b.env().value(hw).unwrap(); last = (s.v(out) - if o.hw[4] == 1.0 { s.v("PACK_POS") } else { 0.0 }) / r; peak = peak.max(last); if down.is_none() && gate(&s) < 1.5 { down = Some(s.t); } }
    println!("  output held at {vbus} V through {rbus} Ohm: gate {g0:.1} V, under 1.5 V after {}, {:.2} V at 3 ms; pull-down {:.1} mA at first, {:.2} mA at 3 ms; DSG_DRV {:.1}, AFE_DSG {:.1}, P+ {:.2}", down.map_or("NEVER".into(), |t| format!("{:.2} us", t * 1e6)), gate(&s), peak * 1e3, last * 1e3, s.v("DSG_DRV"), s.v("AFE_DSG"), s.v("PACK_POS"));
    s.need(down.is_some(), "the gate never falls with the output held up".into());
    let g = gate(&s); s.need(g < 1.5, format!("gate at {g:.1} V while tripped"));
    if let Some((a, b)) = s.b.range("PACK_POS") { println!("  P+ between {a:.2} and {b:.2} V during the trip"); }
    s.report();
    s.set(hw, 1e10); let t0 = s.t; let mut up = None; while s.t < t0 + 5e-3 { s.afe(true, true); s.step(0.5e-6)?; if up.is_none() && gate(&s) > 9.0 { up = Some(s.t - t0); } }
    println!("  let go: gate over 9 V after {}, {:.1} V in the end", up.map_or("NEVER".into(), |t| format!("{:.0} us", t * 1e6)), gate(&s));
    s.need(up.is_some(), "the gate doesn't come back".into());
    s.verdict()
}

/// The live output joined to an empty capacitor, or shorted (cbus=0) through the outside inductance for 3 us: what a trip behind the 5.5 us filter reads.
fn join(o: &Opt, parts: &[loon::Part], c: f64, r: f64) -> Result<(), String> {
    let mut s = build(o, parts);
    s.settle(o.pack, true)?;
    let bolt = s.bolt; s.set(bolt, r); let mut was = 0.0; let mut hf = [0.0f64; 3]; let mut top = [0.0f64; 3]; let mut peak = 0.0f64; let mut spot = 0.0f64;
    while s.t < 60e-6 {
        let h = 5e-9 * o.step; s.afe(true, true);
        let i = s.step(h)?; peak = peak.max(i);
        let di = (i - was) / h; was = i;
        for k in 0..3 { hf[k] += (i + k as f64 * 1e-6 * di - hf[k]) * h / (o.hw[1] + h); top[k] = top[k].max(hf[k]); }
        spot = spot.max(i);
    }
    println!("  live into {:.1} uF, {} mOhm, {:.2} uH in all: peak {peak:.0} A, behind the {:.1} us filter {:.0} / {:.0} / {:.0} A with 0 / 1 / 2 nH per shunt", c * 1e6, r * 1e3, o.l * 1e6, o.hw[1] * 1e6, top[0], top[1], top[2]);
    Ok(())
}

/// The drawn trip's latch, the AFE keeping its output high throughout: set by the self-test, held without 3.3 V and through steps on P+, cleared by TRIP_RST. Then, with the AFE off, the same steps must not set it.
fn own(o: &Opt, parts: &[loon::Part], vbus: f64, rbus: f64) -> Result<(), String> {
    let mut s = build(o, parts);
    if s.own.is_none() { return Err("the netlist has no INA301".into()) }
    s.settle(o.pack, true)?;
    let (bolt, ch, s33) = (s.bolt, s.charger, o.s33.get()); s.set(bolt, 1e4);
    let src = s.b.env().circuit().devices.iter().position(|x| matches!(x, Device::VSource { v, .. } if *v == o.pack + 3.0)).unwrap();
    let go = |s: &mut Sim, t: f64, h: f64, on: bool| -> Result<(), String> { let end = s.t + t; while s.t < end { s.afe(on, true); s.step(h)?; } Ok(()) };
    let say = |s: &Sim, what: &str| { let u = s.own.as_ref().unwrap(); println!("  {what}: gate {:.2} V over P+, P+ {:.1}, latch gate {:.2}, ALERT {:.2}, state {:.2}, gate reading {:.2} V", s.v("DSG_GB") - s.v("PACK_POS"), s.v("PACK_POS"), s.v(&u.hold), s.v(&u.alert), s.v(&u.state), s.v(&u.sense)); };
    let (rst, test) = { let u = s.own.as_ref().unwrap(); (u.rst, u.test) };
    go(&mut s, 20e-3, 5e-6, true)?; s.healthy(o.pack, "before the self-test"); say(&s, "on");
    s.reset(); s.set(test[0], 50.0); go(&mut s, 5e-3, 0.5e-6, true)?;
    let d = |s: &Sim| { let u = s.own.as_ref().unwrap(); (s.v(&u.inp) - s.v(&u.inn)) / 0.5e-3 };
    println!("  first test input low: U10 sees {:.1} A", d(&s)); say(&s, "after 5 ms"); s.healthy(o.pack, "first test input low, which must not trip");
    if vbus > 0.0 { let v = s.v("PACK_POS"); s.b.env().set_value(src, vbus.min(v + 5.0)); s.set(ch, rbus); }
    let t0 = s.t; s.set(test[1], 50.0); let mut down = None; let mut set = None; let mut most = 0.0f64; let (mut read, mut early) = (None, None); const SNAPS: [f64; 7] = [10e-6, 20e-6, 50e-6, 100e-6, 150e-6, 200e-6, 300e-6]; let (mut snap, mut snaps, mut sum, mut at100) = (0, vec![], vec![], 0.0);  let rd = s.own.as_ref().unwrap().read.clone();
    while s.t < t0 + 5e-3 { s.afe(true, true); s.step(if s.t < t0 + 100e-6 { 10e-9 } else { 0.5e-6 })?; most = most.max(d(&s)); if down.is_none() && s.v("DSG_GB") - s.v("PACK_POS") < 1.5 { down = Some(s.t - t0); } let h = s.v(&s.own.as_ref().unwrap().hold.clone()); if early.is_none() && h > 1.0 { early = Some(s.t - t0); } if let Some(n) = &rd { let x = s.v(n); if x > 2.5 { read.get_or_insert(s.t - t0); } else { read = None; } if snap < SNAPS.len() && s.t >= t0 + SNAPS[snap] { snaps.push(format!("{:.2}", x)); sum.push(s.v("TRIP_N")); if SNAPS[snap] == 100e-6 { at100 = x; } snap += 1; } } if set.is_none() && h > 4.0 { set = Some(s.t - t0); } }
    let us = |x: Option<f64>| x.map_or("NEVER".into(), |t: f64| format!("{:.1} us", t * 1e6));
    println!("  both low: U10 sees {most:.1} A, gate under 1.5 V after {}, latch set after {}", us(down), us(set)); say(&s, "5 ms later");
    println!("  latch gate over 1 V, so it may help, after {}; TRIP_LOW stays over 2.5 V from {}", us(early), us(read)); println!("  at 10, 20, 50, 100, 150, 200, 300 us: TRIP_LOW {} V, TRIP_N {:.2?} V", snaps.join(" "), sum); if rd.is_some() { s.need(at100 > 2.5 && read.is_some_and(|t| t < 100e-6), format!("TRIP_LOW reads {at100:.2} V 100 us into the self-test, should be high")); } else { println!("  no TRIP_N reading in this netlist"); }
    if s.pump.is_some() { println!("  gate supply (CP1 over BAT) {:.2} V 5 ms after the test, charge gates {:.2} V", s.v("#cp") - s.v(&s.u.bat), s.v("CHG_GB") - s.v("B_FUSED")); }
    s.need(down.is_some_and(|t| t < 100e-6), "the self-test doesn't pull the gates down within 100 us".into()); s.latched(true, "after the self-test"); let x = s.v(&s.own.as_ref().unwrap().sense.clone()); s.need(x > 2.6, format!("gate reading {x:.2} V with the gates down, should be high"));
    s.set(test[0], 1e9); s.set(test[1], 1e9); go(&mut s, 5e-3, 1e-6, true)?; s.latched(true, "test inputs released");
    let g = |s: &Sim| s.v("DSG_GB") - s.v("PACK_POS");
    let k = g(&s); s.need(k < 1.5, format!("gates at {k:.1} V with the latch set and the output at {:.1} V", s.v("PACK_POS")));
    println!("  what the held state draws: {:.0} uA out of B_FUSED through the latch", (s.v("B_FUSED") - s.v("TRIP_PB")) / 100e3 * 1e6);
    // 3.3 V gone 1 ms after a trip.
    s.set(rst, 3.3); go(&mut s, 30e-3, 1e-6, true)?; s.set(rst, 0.0); go(&mut s, 30e-3, 1e-6, true)?; say(&s, "cleared by TRIP_RST"); s.healthy(o.pack, "after the reset");
    for x in test { s.set(x, 50.0); } go(&mut s, 1e-3, 0.1e-6, true)?; s.set(s33, 0.0); for x in test { s.set(x, 1e9); } go(&mut s, 100e-3, 2e-6, true)?; say(&s, "3.3 V gone 1 ms after the trip, 100 ms on"); s.latched(true, "without 3.3 V"); let k = g(&s); s.need(k < 1.5, format!("gates at {k:.1} V without 3.3 V"));
    s.set(s33, 3.3); go(&mut s, 50e-3, 2e-6, true)?; say(&s, "3.3 V back"); s.latched(true, "3.3 V back");
    // The output pushed between 0 and the pack in 1 us, latched. Then the same with the latch clear and the AFE off.
    for (what, want, on) in [("latched", true, true), ("clear, AFE off", false, false)] {
        if !want { s.set(rst, 3.3); go(&mut s, 30e-3, 1e-6, false)?; s.set(rst, 0.0); go(&mut s, 30e-3, 1e-6, false)?; s.latched(false, "AFE off, after the reset"); }
        s.b.env().set_value(src, 0.0); s.set(ch, 0.05); go(&mut s, 20e-3, 2e-6, on)?; let (mut lo, mut hi, mut gm) = (f64::MAX, 0.0f64, 0.0f64); let hold = s.own.as_ref().unwrap().hold.clone();
        for k in 0..6 { let to = if k % 2 == 0 { o.pack - 0.4 } else { 0.0 }; let from = o.pack - 0.4 - to; let t0 = s.t; while s.t < t0 + 10e-3 { let x = ((s.t - t0) / 1e-6).min(1.0); s.b.env().set_value(src, from + (to - from) * x); s.afe(on, true); s.step(if s.t < t0 + 50e-6 { 10e-9 } else { 1e-6 })?; let h = s.v(&hold); lo = lo.min(h); hi = hi.max(h); gm = gm.max(g(&s)); } }
        println!("  P+ stepped 0 to {:.0} V six times, {what}: latch gate {lo:.2} to {hi:.2} V, discharge gate at most {gm:.2} V", o.pack - 0.4); s.latched(want, &format!("after steps on P+, {what}")); s.need(gm < 2.0, format!("the discharge gate jumps to {gm:.1} V when P+ is stepped, {what}"));
    }
    s.verdict()
}

/// The self-test in hart's order: both test inputs low, TRIP_LOW read at 75 us, AFE outputs off at 100 us, latch reset, 100 ms, outputs on. low=1 starts with CP1 empty.
fn seq(o: &Opt, parts: &[loon::Part], empty: bool) -> Result<(), String> {
    let mut s = build(o, parts);
    let (rst, test, read) = { let u = s.own.as_ref().ok_or("the netlist has no INA301")?; (u.rst, u.test, u.read.clone().ok_or("no TRIP_N reading")?) };
    if s.pump.is_none() { return Err("needs pump=".into()) }
    s.settle(o.pack, true)?;
    let bolt = s.bolt; s.set(bolt, 1e4);
    let go = |s: &mut Sim, t: f64, h: f64, on: bool| -> Result<(), String> { let end = s.t + t; while s.t < end { s.afe(on, on); s.step(h)?; } Ok(()) };
    let cp = |s: &Sim| s.v("#cp") - s.v(&s.u.bat);
    go(&mut s, 20e-3, 5e-6, true)?; s.reset();
    for x in test { s.set(x, 50.0); }
    go(&mut s, 75e-6, 10e-9, true)?; let x = s.v(&read); println!("  TRIP_LOW {x:.2} V at 75 us, CP1 {:.2} V", cp(&s)); s.need(x > 2.5, format!("TRIP_LOW reads {x:.2} V at 75 us"));
    if empty { go(&mut s, 15e-3, 1e-6, true)?; println!("  outputs left on for 15 ms: CP1 {:.2} V", cp(&s)); } else { go(&mut s, 25e-6, 10e-9, true)?; }
    go(&mut s, 5e-3, 1e-6, false)?; println!("  outputs off for 5 ms: CP1 {:.2} V", cp(&s)); s.latched(true, "after the test");
    for x in test { s.set(x, 1e9); } s.set(rst, 3.3); go(&mut s, 30e-3, 2e-6, false)?; s.set(rst, 0.0); s.latched(false, "after the reset"); println!("  reset for 30 ms: CP1 {:.2} V", cp(&s));
    go(&mut s, 100e-3, 5e-6, false)?; println!("  100 ms later: CP1 {:.2} V", cp(&s));
    let mut lo = f64::MAX; let end = s.t + 2e-3; while s.t < end { s.afe(true, true); s.step(1e-6)?; lo = lo.min(cp(&s)); }
    println!("  outputs on: CP1 falls to {lo:.2} V; after 2 ms the gates are at {:.2} and {:.2} V", s.v("CHG_GB") - s.v("B_FUSED"), s.v("DSG_GB") - s.v("PACK_POS"));
    let gates = |s: &Sim| s.fets.iter().map(|(_, f)| s.v(&f.g) - s.v(&f.s)).fold(f64::MAX, f64::min);
    let (t0, mut under, mut worst) = (s.t - 2e-3, None::<f64>, f64::MAX);
    while s.t < t0 + 60e-3 { s.afe(true, true); s.step(5e-6)?; let g = gates(&s); worst = worst.min(g); if g < 9.0 { under = Some(s.t - t0); } }
    println!("  lowest gate from 2 ms on {worst:.2} V, last under 9 V at {}, {:.2} V at 60 ms with CP1 {:.2} V", under.map_or("never".into(), |x| format!("{:.1} ms", x * 1e3)), gates(&s), cp(&s));
    s.healthy(o.pack, "60 ms after switching on again");
    s.verdict()
}

/// Each AFE output on its own: charge FETs off against a charger, discharge off, precharge on.
fn trip(o: &Opt, parts: &[loon::Part]) -> Result<(), String> {
    let mut s = build(o, parts);
    s.settle(o.pack, true)?;
    s.healthy(o.pack, "steady");
    let (bolt, ch, pd) = (s.bolt, s.charger, s.pd);
    let run = |s: &mut Sim, t: f64, d: bool, c: bool| -> Result<f64, String> { let end = s.t + t; let mut i = 0.0; let t0 = s.t; while s.t < end { s.afe(d, c); i = s.step(if s.t < t0 + 200e-6 { 20e-9 } else { 5e-6 })?; } Ok(i) };
    // 3 V of charger over 0.2 ohm.
    s.set(bolt, 1e4); s.set(ch, 0.2);
    let i = run(&mut s, 5e-3, true, true)?;
    let seen = (s.v(&s.u.srn) - s.v(&s.u.srp)) / 0.5e-3;
    println!("  charging {i:.1} A, AFE reads {seen:.1} A");
    s.need(i < -3.0, format!("charger current is {i:.1} A, should be -3 or more"));
    s.need((seen / i - 1.0).abs() < 0.05, format!("AFE reads {seen:.1} A of {i:.1} A charging"));
    let i = run(&mut s, 60e-3, true, false)?;
    println!("  charge FETs off: {i:.2} A");
    s.need(i.abs() < 0.1, format!("charge current {i:.2} A flows with the charge FETs commanded off"));
    s.set(ch, 1e6); s.set(bolt, 1e3);
    let _ = run(&mut s, 60e-3, false, true)?;
    println!("  discharge FETs off: P+ {:.2} V", s.v("PACK_POS"));
    s.dead("discharge FETs commanded off");
    s.set(pd[1], 0.0); s.set(pd[0], 1.0);
    let _ = run(&mut s, 60e-3, false, true)?;
    // Averaged over 5 ms: the AFE model's pull-down hunts around LD, which the pin itself would not do.
    let v = { let (mut sum, end) = (0.0, s.t + 5e-3); let mut k = 0.0; while s.t < end { s.afe(false, true); s.step(5e-6)?; sum += s.v("PACK_POS"); k += 1.0; } sum / k };
    println!("  precharge on, 1 kOhm load: P+ {v:.2} V, FET_MID {:.2}, PDSG_G {:.2}, PDSG_RES {:.2}, charge gates {:.1}", s.v("FET_MID"), s.v("PDSG_G"), s.v("PDSG_RES"), s.v("CHG_GB") - s.v("B_FUSED"));
    s.need((0.34 * o.pack..0.46 * o.pack).contains(&v), format!("precharge puts {v:.1} V on a 1 kOhm load, should be about 20"));
    s.set(pd[0], 0.0); s.set(pd[1], 1.0);
    let _ = run(&mut s, 60e-3, false, true)?;
    s.dead("precharge commanded off");
    s.report();
    s.verdict()
}

fn latch(o: &Opt, parts: &[loon::Part]) -> Result<(), String> {
    let mut s = build(o, parts);
    s.settle(o.pack, true)?;
    let go = |s: &mut Sim, t: f64, h: f64| -> Result<(), String> { let end = s.t + t; while s.t < end { s.afe(true, true); s.step(h)?; } Ok(()) };
    let bus = |s: &Sim| format!("CHG bus {:.2} V, DSG bus {:.2} V over source, LAT_N {:.1}, LAT_B {:.2}, P+ {:.1}", s.v("CHG_GB") - s.v("B_FUSED"), s.v("DSG_GB") - s.v("PACK_POS"), s.v("LAT_N"), s.v("LAT_B"), s.v("PACK_POS"));
    println!("  before: {}", bus(&s));
    s.healthy(o.pack, "before the latch");
    let c = s.count; s.set(c, 6.0);
    let mut t_off = None;
    while s.t < 60e-3 { s.afe(true, true); s.step(if t_off.is_none() { 0.05e-6 } else { 1e-6 } * o.step)?; if t_off.is_none() && s.v("DSG_GB") - s.v("PACK_POS") < 1.5 && s.v("CHG_GB") - s.v("B_FUSED") < 1.5 { t_off = Some(s.t); } if t_off.is_some_and(|t| s.t > t + 3e-3) { break } }
    println!("  6 V on SEC_COUT: both buses under 1.5 V after {}; {}", t_off.map_or("NEVER".into(), |t| format!("{:.2} ms", t * 1e3)), bus(&s));
    s.need(t_off.is_some_and(|t| t < 2e-3), format!("latch: a gate bus is above 1.5 V {:.1} ms after the trigger, limit 2", t_off.unwrap_or(s.t) * 1e3));
    for (pin, net, lo, hi) in [("U3.10", s.u.ovp_mcu.clone(), -0.3, 0.5), ("U1.29", s.u.ovp_afe.clone(), 2.1, 5.5)] { let v = s.v(&net); s.need((lo..=hi).contains(&v), format!("{pin}: {v:.2} V while U2 reports overvoltage, needs {lo:.1} to {hi:.1}")); }
    s.report();
    s.set(c, 0.0);
    go(&mut s, 50e-3, 5e-6)?;
    println!("  50 ms after SEC_COUT returns to 0: {}", bus(&s));
    if s.v("CHG_GB") - s.v("B_FUSED") > 1.5 || s.v("DSG_GB") - s.v("PACK_POS") > 1.5 { s.bad.push("FAIL latch: does not hold after SEC_COUT returns to 0".into()) }
    s.dead("latched");
    let v = s.v(&s.u.lat_mcu.clone()); s.need((-0.3..=0.5).contains(&v), format!("U3.12: latch sense {v:.2} V while latched, needs to be under 0.5"));
    // Cleared by hand: LAT_B to B-.
    let clear = s.clear; s.set(clear, 1.0); go(&mut s, 5e-3, 1e-6)?; s.set(clear, 1e9); go(&mut s, 50e-3, 5e-6)?;
    println!("  latch cleared at TP4: {}", bus(&s));
    s.healthy(o.pack, "after the latch is cleared");
    s.verdict()
}

/// Cells connected: 0 to pack voltage in 1 us through the wiring.
fn plug(o: &Opt, parts: &[loon::Part]) -> Result<(), String> {
    let mut s = build(o, parts);
    let src = s.b.env().circuit().devices.iter().position(|d| matches!(d, Device::VSource { v, .. } if *v == o.pack)).unwrap();
    s.b.env().set_value(src, 0.0);
    // v33= above 0: the clamp's bias already up when the cells are joined, as a comparison. The board can't do that, its 3.3 V comes from the cells.
    if o.v33 > 0.0 { s.b.precharge(&[("+3V3", o.v33), ("NEG_CLAMP", 0.55 - 2e-3 * (o.tj - 25.0))]); }
    // Unpowered AFE: outputs float.
    let (d, c) = (s.dsg, s.chg); for x in [d[0], d[1], c[0], c[1]] { s.set(x, 0.0); }
    while s.t < 20e-3 {
        let v = o.pack * (s.t / 1e-6).min(1.0); s.b.env().set_value(src, v);
        let h = if s.t < 100e-6 { 5e-9 } else { 0.5e-6 }; s.step(h * o.step)?;
    }
    println!("  20 ms after plug-in: LAT_N {:.1}, LAT_B {:.3} (0.6 V latches), P+ {:.2}", s.v("LAT_N"), s.v("LAT_B"), s.v("PACK_POS"));
    if s.own.is_some() { let h = s.b.range(&s.own.as_ref().unwrap().hold.clone()).map_or(f64::NAN, |x| x.1); println!("  own trip latch: its gate reached {h:.2} V"); s.latched(false, "20 ms after the cells are joined"); }
    if s.v("LAT_B") > 0.4 { s.bad.push("FAIL latch: trips at plug-in".into()) }
    s.dead("cells just connected, AFE off");
    s.report();
    s.verdict()
}

/// A slow overvoltage on the output: what U1's pins see. The charge FETs are off, or on with the cells limiting the rise.
fn ramp(o: &Opt, parts: &[loon::Part]) -> Result<(), String> {
    for (what, d, c, top, r) in [("charge off, discharge on", true, false, 93.6, 0.01), ("both off", false, false, 93.6, 0.01), ("both on, 93.6 V behind 1 ohm", true, true, 93.6, 1.0)] {
        let mut s = build(o, parts);
        s.settle(o.pack, true)?;
        let (bolt, ch) = (s.bolt, s.charger); s.set(bolt, 1e4);
        let end = s.t + 20e-3; while s.t < end { s.afe(d, c); s.step(5e-6)?; }
        let src = s.b.env().circuit().devices.iter().position(|x| matches!(x, Device::VSource { v, .. } if *v == o.pack + 3.0)).unwrap();
        let v0 = s.v("PACK_POS"); s.b.env().set_value(src, v0); s.set(ch, r);
        s.reset();
        while s.t < 80e-3 { let v = v0 + (top - v0) * (s.t / 50e-3).min(1.0); s.b.env().set_value(src, v); s.afe(d, c); s.step(5e-6)?; }
        let top = |s: &Sim, n: &str| s.b.range(n).map_or(f64::NAN, |x| x.1);
        let (dsg, chg, bat) = (top(&s, &s.u.dsg), top(&s, &s.u.chg), top(&s, &s.u.bat));
        println!("  {what}: P+ {:.1} V, B+ {:.1}, BAT {bat:.1}, CP1 {:.1} (BAT + {:.0}), DSG {dsg:.1}, CHG {chg:.1}, LD {:.1}, PACK {:.1}", top(&s, "PACK_POS"), top(&s, "B_FUSED"), bat + o.on, o.on, top(&s, &s.u.ld), top(&s, &s.u.pack));
        for (n, v) in [("U1.43 DSG", dsg), ("U1.45 CHG", chg), ("U1.46 CP1", bat + o.on), ("U1.41 LD", top(&s, &s.u.ld)), ("U1.42 PACK", top(&s, &s.u.pack))] { if v > 85.0 { println!("  FAIL {n}: {v:.1} V, limit 85 ({what})"); s.bad.push(String::new()); } }
        if !s.bad.is_empty() { return Err("limits failed".into()) }
    }
    println!("  PASS for the parts it models"); Ok(())
}

/// The standard set, with fixed conditions, so a pass always means the same thing.
const STANDARD: [(&str, &[&str]); 5] = [
    ("short", &["tj=85", "acc=1.15", "aq=24"]), ("latch", &["tj=85", "load=0.7"]), ("plug", &["tj=25", "on=0"]), ("trip", &["tj=85"]), ("pins", &[]),
];
fn all(a: &BTreeMap<String, String>) -> i32 {
    let me = std::env::current_exe().unwrap();
    let r = if a.get("board").is_none_or(|b| b == "max") { "r=0.042" } else { "r=0.084" };
    let kids: Vec<_> = STANDARD.iter().map(|(n, x)| (n, std::process::Command::new(&me).args(a.iter().filter(|(k, _)| *k != "run").map(|(k, v)| format!("{k}={v}"))).arg(format!("run={n}")).arg(r).args(*x).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap())).collect();
    let mut worst = 0;
    for (n, k) in kids {
        let out = k.wait_with_output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        println!("{n}: {}", if out.status.success() { "pass" } else { "FAIL" });
        for l in text.lines().filter(|l| l.contains("FAIL")) { println!("{l}"); }
        if !out.status.success() { worst = 1; if !text.contains("FAIL") { println!("  FAIL: stopped without a result: {}", String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or("")); } }
    }
    println!("{}", if worst == 0 { "PASS for the parts it models" } else { "FAIL" });
    println!("NOT CHECKED BY ANY RUN: {NOT_CHECKED}");
    worst
}
/// Kept next to the measured result of the self-test (README).
const NOT_CHECKED: &str = "firmware settings; what each chip does inside; copper, footprints and placement";

/// Differences between this reader's parts and `vcad export`'s.
fn against(parts: &[loon::Part], json: &str) -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(json).expect("vcad export: JSON");
    let mut bad = vec![];
    let s = &v["schematic"];
    let theirs: std::collections::BTreeSet<String> = s["components"].as_array().into_iter().flatten().filter_map(|c| c["ref"].as_str().map(String::from)).collect();
    let ours: std::collections::BTreeSet<String> = parts.iter().map(|p| p.refdes.clone()).collect();
    for r in theirs.difference(&ours) { bad.push(format!("{r} is in vcad's netlist, not here")) }
    for r in ours.difference(&theirs) { bad.push(format!("{r} is here, not in vcad's netlist")) }
    let pins: BTreeMap<String, String> = s["nets"].as_object().into_iter().flatten().flat_map(|(n, l)| l.as_array().into_iter().flatten().filter_map(move |c| c.as_str().map(|c| (c.to_string(), n.clone())))).collect();
    let mine: std::collections::BTreeSet<String> = parts.iter().flat_map(|p| p.pins.keys().map(move |k| format!("{}.{k}", p.refdes))).collect();
    for (p, net) in &pins { if !mine.contains(p) { bad.push(format!("{p} is on {net} in vcad's netlist, not here")) } }
    let mut n = 0;
    for p in parts { for (k, net) in &p.pins { match pins.get(&format!("{}.{k}", p.refdes)) { Some(x) if x == net => n += 1, x => bad.push(format!("{}.{k} is on {net} here, {} in vcad's netlist", p.refdes, x.map_or("nothing", |x| x.as_str()))) } } }
    println!("  netlist: {} parts and {n} pins agree with vcad's export", ours.intersection(&theirs).count());
    bad
}

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|x| { let (k, v) = x.split_once('=').expect("key=value"); (k.into(), v.into()) }).collect();
    let n = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap());
    let max = a.get("board").is_none_or(|b| b == "max");
    let ring = n("loop", 0.0) / 20.0; let o = Opt { lring: ring * 1e-9, aneg: n("aneg", 0.0) > 0.0, esl: n("esl", 0.0) * 1e-9, max, hw: [n("hwt", 0.0), n("hwf", 7.0) * 1e-6, n("hwd", 0.5) * 1e-6, n("hwl", 0.0) * 1e-6, n("hwp", 0.0)], hwh: n("hwh", 1e9) * 1e-6, cj: n("cbus", 0.0) * 1e-6, dcl: n("dcl", 0.0) > 0.0, afe: n("afe", 1.0) > 0.0, pump: n("pump", 0.0) * 1e-6, u10: [n("u10d", 1.5) * 1e-6, n("u10a", 199.0) / 199.0], vgr: n("vgr", 0.0), b54: n("b54", 60.0), ro: n("hwr", if n("hwp", 0.0) == 2.0 { 10e3 } else { 20.0 }), r: n("r", if max { 0.042 } else { 0.083 }), l: n("l", 1.0) * 1e-6, cell: n("cell", 0.5), pack: n("pack", 50.4), delay: n("delay", if a.get("run").is_some_and(|r| r == "lv") { 30.0 } else { 15.0 }) * 1e-6, tj: n("tj", 25.0), slow: n("slow", 1.0) > 0.0, beta: n("beta", 100.0), r_afe: n("rafe", 45.0), step: n("step", 1.0), run: a.get("run").cloned().unwrap_or("short".into()), on: n("on", 11.0), load: n("load", 1.0), tvs: n("tvs", 0.0), slow_at: a.get("slow_at").cloned().unwrap_or("Q5".into()), open: a.get("open").cloned().unwrap_or_default(), count: None, vth: n("vth", 3.0), fw: n("fw", 0.0), extra: n("extra", 0.0), leak: n("leak", 1e8), hv: n("hv", 0.0) > 0.0, level: n("trip", if max { 200.0 } else { 160.0 }), nf: n("nf", if max { 4.0 } else { 2.0 }) as usize, aq: n("aq", 0.0) * 1e-9, acc: n("acc", 1.0), pull: n("pull", 0.0), vfd1: n("vfd1", 0.02), dv: n("dv", 0.47), dr: n("dr", 0.003), dl: if ring > 0.0 { 8.0 * ring } else { n("dl", 5.0) } * 1e-9, dn: n("dn", 1.0), lead: n("lead", -1.0) * 1e-6, old: a.get("old").cloned().unwrap_or_default(), charge: n("charge", 0.0), drop: n("drop", 0.0) > 0.0, fade: [n("i5", 0.0), n("v5", 0.0), n("wait", 0.0) * 1e-6, n("vdead", 1.8), n("sup", 0.0)], q40g: n("q40g", 21.5) * 1e-12, mon: [n("mon", 0.0), n("mond", 18.0) * 1e-6, n("dip", 0.0)], up: n("up", -1.0) * 1e-3, s33: Default::default(), dc: n("dc", 2.0) * 1e-12, mis: n("mis", 0.0) * 1e-3, v33: n("v33", if a.get("run").is_some_and(|r| r == "plug") { 0.0 } else { 3.3 }), q7: n("q7", 1.0) > 0.0,
        set: a.get("set").map_or(BTreeMap::new(), |t| t.split(',').map(|x| { let (k, v) = x.split_once(':').unwrap(); (k.into(), v.parse().unwrap()) }).collect()),
        trace: a.get("trace").map(|t| { let v: Vec<f64> = t.split(',').map(|x| x.parse().unwrap()).collect(); (v[0] * 1e-6, v[1] * 1e-6, v[2] * 1e-6) }) };
    let _ = o.count; let _ = STRONGER.set((n("soa1", 1.0), n("soa10", 1.0)));
    let src = std::fs::read_to_string(a.get("loon").map_or(concat!(env!("CARGO_MANIFEST_DIR"), "/../../hart-bms-hv/hart_bms_hv.loon"), |s| s)).unwrap();
    let (mut parts, mut odd) = loon::read_all(&src);
    // vcad's own export of the same file, when given: every name, pin and net must agree.
    if let Some(p) = a.get("vcad") { odd.extend(against(&parts, &std::fs::read_to_string(p).expect("vcad export"))); }
    // "100n 50V (max: 10n)": the max pack fits the other value.
    if max { for p in &mut parts { if let Some((_, x)) = p.value.split_once("(max: ") { p.value = x.trim_end_matches(')').to_string() } } }
    if !odd.is_empty() { for x in odd.iter().take(20) { println!("  FAIL reading the netlist: {x}"); } println!("FAIL: {} problems reading the netlist, so nothing was checked", odd.len()); std::process::exit(1) }
    // fet=NAME: another FET in Q1 to Q8.
    if let Some(f) = a.get("fet") { for p in &mut parts { if (1..=8).any(|k| p.refdes == format!("Q{k}")) { p.value = f.clone() } } }
    if let Some(f) = a.get("fetd") { for p in &mut parts { if (5..=8).any(|k| p.refdes == format!("Q{k}")) { p.value = f.clone() } } }
    // Self-test: fault=REF:open | x100 | d100 | swap:1:2 | net:PIN:NET
    if let Some(f) = a.get("fault") {
        let w: Vec<&str> = f.split(':').collect();
        let k = parts.iter().position(|p| p.refdes == w[0]).expect("fault: no such part");
        match w[1] {
            "open" => { parts.remove(k); }
            m if m[1..].parse::<f64>().is_ok() && (m.starts_with('x') || m.starts_with('d')) => { let f: f64 = m[1..].parse().unwrap(); let x = loon::number(&parts[k].value).expect("fault: no value") * if m.starts_with('x') { f } else { 1.0 / f }; let rest = parts[k].value.split_once(' ').map_or(String::new(), |r| format!(" {}", r.1)); parts[k].value = format!("{x:.15}{rest}"); }
            "swap" => { let q = &mut parts[k].pins; let (i, j) = (q.get(w[2]).cloned(), q.get(w[3]).cloned()); if let Some(i) = i { q.insert(w[3].into(), i); } else { q.remove(w[3]); } if let Some(j) = j { q.insert(w[2].into(), j); } else { q.remove(w[2]); } }
            "net" => { parts[k].pins.insert(w[2].into(), w[3].into()); }
            x => panic!("fault {x}"),
        }
    }
    if o.run == "all" { std::process::exit(all(&a)) }
    println!("{:?}", a);
    let known = ["loop", "aneg", "esl", "q40g", "hwt", "hwh", "dcl", "afe", "pump", "low", "u10d", "u10a", "vgr", "fetd", "b54", "hwr", "vbus", "cbus", "rbus", "hwf", "hwd", "hwl", "hwp", "fet", "soa1", "soa10", "loon", "board", "run", "r", "l", "cell", "pack", "delay", "tj", "slow", "beta", "rafe", "step", "on", "load", "tvs", "slow_at", "open", "vth", "fw", "extra", "leak", "hv", "trip", "nf", "aq", "acc", "pull", "vfd1", "dv", "dr", "dl", "dn", "lead", "old", "charge", "drop", "i5", "v5", "wait", "vdead", "sup", "mon", "mond", "dip", "up", "dc", "mis", "v33", "q7", "set", "trace", "fault", "vcad"];
    if let Some(k) = a.keys().find(|k| !known.contains(&k.as_str())) { println!("  FAIL: unknown option {k}"); std::process::exit(1) }
    if let Some(k) = o.set.keys().find(|k| !parts.iter().any(|p| p.refdes == **k) && !(o.run == "lv" && lv::TRIES.contains(&k.as_str()))) { println!("  FAIL: set= names {k}, which is not in the netlist"); std::process::exit(1) }
    let changed: Vec<&String> = a.keys().filter(|k| ["hwt", "hwp", "dcl", "fet", "fetd", "soa1", "soa10", "open", "set", "fw", "extra", "hv", "nf", "pull", "fault", "dn"].contains(&k.as_str())).collect();
    if !changed.is_empty() { println!("  NOT THE BOARD AS DRAWN, changed by {changed:?}") }
    let r = match o.run.as_str() { "short" => short(&o, &parts), "latch" => latch(&o, &parts), "plug" => plug(&o, &parts), "trip" => trip(&o, &parts), "ramp" => ramp(&o, &parts), "lv" => lv::run(&o, &parts), "hold" => hold(&o, &parts, n("vbus", 50.4), n("cbus", 100.0) * 1e-6, n("rbus", 0.05)), "own" => own(&o, &parts, n("vbus", 0.0), n("rbus", 0.05)), "seq" => seq(&o, &parts, n("low", 0.0) > 0.0), "join" => join(&o, &parts, n("cbus", 4.5) * 1e-6, n("rbus", 0.01)), "clamps" => clamps::run(&parts), "pins" => pins::run(&parts, o.pack, o.max), "parts" => { for p in &parts { println!("{} {} {:?}", p.refdes, p.value, p.pins) } Ok(()) } x => Err(format!("no run {x}")) };
    if let Err(e) = r { println!("  {}{e}", if e.ends_with("limits failed") { "" } else { "FAIL, the solver gave up, so nothing is shown to be right: " }); std::process::exit(1) }
}

/// BAS21 as an exponential diode: 0.60 V at 1 mA and 25 C, about 115 mV per decade, -2 mV/K, 1 Ohm, 2 pF.
/// `low` lowers its drop, for a mismatched part. Typical curve; the sheet only limits it at 100 and 200 mA.
fn small_diode(b: &mut BoardBuilder, a: &str, k: &str, tj: f64, dc: f64, low: f64) -> usize {
    let n = 1.9 * (tj + 273.15) / 298.15;
    let is = 1e-3 / ((0.60 - 2e-3 * (tj - 25.0) - low) / (n * 0.025852)).exp();
    let (x, y, m) = (b.net(a), b.net(k), b.net(&format!("#{a}-{k}")));
    b.add(Device::Capacitor { p: x, n: y, c: dc });
    b.add(Device::Resistor { p: m, n: y, r: 1.0 });
    b.add(Device::Diode { p: x, n: m, model: vcad_ecad_sim::circuit::DiodeModel { is, n } })
}
