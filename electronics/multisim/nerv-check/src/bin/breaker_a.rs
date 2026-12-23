//! nerv's proposed input breaker, option A: a choke between the breaker and the bus, a fast trip of its own, a hold from drain-source voltage.
//! From nerv's description of 2026-12-22, not from a netlist. Every number is predicted.
//! run=short: the bus is shorted while the breaker carries `load`. run=close: it switches on onto a short, with the bus check failed. run=after: it switches on with the bus at 90 %, shorted `wait` us later. run=ripple: pulsed load, does it trip?
//! run=stop: no short, U2 alone opens the breaker through rdn= while it carries `load`. run=cut: short, nothing at nerv trips, the pack lead opens within cutus= once cuta= A flow. run=plug: no short, the pack lead opens under `load` for plugus= us, then closes again.
//! Not modelled: the latch itself (the trip holds for good after the first strike), U52, layout beyond the inductances given as options, the short's own arc.
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice, SatInductor, SwitchModel};
use vcad_ecad_sim::circuit::{BjtModel, Circuit, CircuitEnv, Device, MosfetModel, Polarity};

/// IPT015N10N5: single-pulse Zth(jc), maximum curve, and the 1, 10 and 100 us lines at 25 C (same as nerv-check).
const ZTH: [(f64, f64); 5] = [(4.4e-3, 3e-6), (10e-3, 30e-6), (40e-3, 300e-6), (150e-3, 3e-3), (195e-3, 30e-3)];
fn soa(t: f64, v: f64) -> f64 {
    let at = |p: &[(f64, f64)]| { let k = p.windows(2).position(|w| v <= w[1].0).unwrap_or(p.len() - 2); let (a, b) = (p[k], p[k + 1]); let x = (v.max(a.0) / a.0).ln() / (b.0 / a.0).ln(); (a.1.ln() + x * (b.1 / a.1).ln()).exp() };
    let l = [at(&[(0.1, 1412.), (72., 1412.), (100., 1000.)]), at(&[(0.1, 1412.), (14., 1412.), (70., 290.), (100., 150.)]), at(&[(0.1, 1412.), (4., 1300.), (20., 270.), (100., 10.)])];
    let x = (t.max(1e-6) / 1e-6).log10().min(2.0); let k = (x as usize).min(1);
    (l[k].ln() + (x - k as f64) * (l[k + 1] / l[k]).ln()).exp()
}

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|x| { let (k, v) = x.split_once('=').expect("name=value"); (k.into(), v.into()) }).collect();
    let known = ["run", "vin", "lp", "rp", "c1", "tvs", "vbr", "dr", "vz", "rz", "vt1", "vt2", "tj", "tz", "choke", "ltol", "trip", "tau", "td", "rs", "rh", "vh", "th", "fwv", "fw", "lfw", "cuta", "cutus", "plugus", "gck", "gckr", "gckn", "gckx", "gearly", "rbs", "rbb", "rbbx", "gl", "trace1", "rbb2", "pout", "cout", "srcc", "srcl", "load", "wait", "r6", "u2", "bolt", "lbus", "cbus", "esr", "resr", "span", "h", "trace", "strike", "dz", "lclamp", "holdoff", "amp", "khz", "mid", "one", "fast", "u2trip", "u2tau", "u2d", "cp", "limb", "ptrip", "pwait", "trip2", "td2", "vh2", "ks", "rg", "gopen", "zf", "stuck", "cm", "resrm", "regen", "far", "lfar", "rdn", "snub", "snubr", "snubl", "sd", "sg", "rsg", "gres", "zp", "b0", "lsh", "rsh", "rgs", "gfloat", "long", "cdist", "sdist", "nhmm", "cpkg", "spkg", "pnp", "bf", "rpc", "pn2", "ts", "clear", "back"];
    for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let n = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap());
    let run = a.get("run").map_or("short", |s| s.as_str()); assert!(["short", "close", "after", "ripple", "stuck", "start", "brake", "stop", "cut", "plug"].contains(&run), "run={run}"); let after = run == "after" || run == "start"; let ripple = run == "ripple" || run == "brake" || run == "stuck"; let close = run == "close" || after;
    let (v0, tj, load) = (n("vin", 58.1), n("tj", 95.0), if close { 0.0 } else { n("load", 64.0) });
    let mut k = Circuit::new();
    let [pack, pa, vin, pc, vs, g, gs, bst, src, x, bus, bc, be, m, fa] = std::array::from_fn(|_| k.node());
    k.add(Device::VSource { p: pack, n: 0, v: v0 });
    let (pack, lead) = { let q = k.node(); let r = k.add(Device::Resistor { p: pack, n: q, r: 1e-4 }); (q, r) };
    // run=brake: Q1 sits in the lead and lets nothing back into the pack; its body diode alone, 0.7 V.
    let pack = if run == "brake" { let q = k.node(); k.add(Device::Power(PowerDevice::Clamp { a: pack, k: q, model: ClampModel::rectifier(0.7, 2e-3) })); q } else { pack };
    let l1 = k.add(Device::Inductor { p: pack, n: pa, l: n("lp", 0.3) * 1e-6 }); k.add(Device::Resistor { p: pa, n: vin, r: n("rp", 30.0) * 1e-3 });
    // C1: uF left at 58 V. 0 takes it out.
    let c1 = n("c1", 1.0); k.add(Device::Resistor { p: vin, n: pc, r: 5e-3 }); let c1 = k.add(Device::Capacitor { p: pc, n: 0, c: c1.max(1e-4) * 1e-6 });
    let hot = 1.0 + 0.001 * (n("tz", 85.0) - 25.0);
    // Input clamps 5.0SMDJ54A: highest breakdown 66.3 V, 0.72 ohm each, one lumped device.
    let kd = k.node(); k.add(Device::Inductor { p: vin, n: kd, l: n("lclamp", 0.5) * 1e-9 });
    // far= of the tvs= clamps sit further away, lfar= nH more in series with each of them; lclamp= is then for the near group alone.
    let far = n("far", 0.0); let cl = |c: f64| ClampModel { v_br: n("vbr", 66.3) * hot, i_test: 1e-3, r_br: n("dr", 0.72) / c, v_f0: 0.8, r_f: 3e-3 };
    // cdist= mm,mm,..: every clamp on its own, cpkg= nH for the part plus nhmm= nH per mm of distance. Replaces tvs=, far= and lclamp=.
    let mm = |x: &str| -> Vec<f64> { a.get(x).map_or(vec![], |s| s.split(',').map(|y| y.parse().unwrap()).collect()) }; let nhmm = n("nhmm", 0.4);
    let each: Vec<usize> = mm("cdist").iter().map(|d| { let x = k.node(); k.add(Device::Inductor { p: vin, n: x, l: (n("cpkg", 3.0) + nhmm * d) * 1e-9 }); k.add(Device::Power(PowerDevice::Clamp { a: 0, k: x, model: cl(1.0) })) }).collect();
    let d1 = k.add(Device::Power(PowerDevice::Clamp { a: 0, k: kd, model: cl(if each.is_empty() { n("tvs", 4.0) - far } else { 1e-6 }) }));
    if far > 0.0 { let kf = k.node(); k.add(Device::Inductor { p: vin, n: kf, l: n("lfar", 5.0) * 1e-9 / far }); k.add(Device::Power(PowerDevice::Clamp { a: 0, k: kf, model: cl(far) })); }
    // rsh= mohm: both shunts, one behind the other.
    let sh = k.add(Device::Resistor { p: vin, n: vs, r: n("rsh", 1.0) * 1e-3 });
    // one=1: the second transistor is open, only vt1= carries current.
    let mut left = None; let mut fets = vec![]; let mut pads = vec![]; let mut pnps: Vec<[usize; 2]> = vec![]; let mut stores: Vec<(usize, usize, usize)> = vec![]; let one = n("one", 0.0) > 0.0; let warm = 1.0 + 0.006 * (tj - 25.0);
    for vt in [n("vt1", 2.2), n("vt2", 3.8)] {
        let (gi, di, rg, gt) = (k.node(), k.node(), k.node(), k.node());
        // pnp=1: a BC857C at each pad (emitter pad, collector source, base on the shared line), 1 M from base to source, a diode from the line to the pad. bf= gain, rpc= ohm in its collector: a stand-in for its gain falling away, 40 lets about 0.25 A through (sheet: 0.2 A peak). With gopen= the line to that transistor breaks at the moment of the short. pnp=2: the same, but that PNP is open.
        let pnp = n("pnp", 0.0); let cell = fets.len() + 1; let me = |k: &str| n(k, 0.0) as usize == cell; let gl = n("gl", 0.0) > 0.0; if pnp > 0.0 { let (ln, dk) = (k.node(), k.node()); let own = n("gopen", 0.0) as usize == fets.len() + 1; let early = own && n("gearly", 0.0) > 0.0; let l = k.add(Device::Resistor { p: g, n: ln, r: if early { 1e10 } else if gl { if me("trace1") { 4.7 } else { 2.35 } } else { 1e-3 } }); if own { left = Some(l); }
            k.add(Device::Resistor { p: ln, n: dk, r: if gl { 1e-3 } else { n("rg", 2.2) } }); k.add(Device::Power(PowerDevice::Clamp { a: dk, k: rg, model: ClampModel::rectifier(0.65 - 2e-3 * (tj - 25.0), 1.0) }));
            k.add(Device::Resistor { p: ln, n: src, r: n("rbs", 1000.0) * 1e3 }); k.add(Device::Capacitor { p: rg, n: ln, c: 10e-12 }); k.add(Device::Capacitor { p: ln, n: src, c: 5e-12 });
            for first in [true, false] { let me = |k: &str| first && me(k); if (!first && n("pn2", 0.0) == 0.0) || (pnp >= 2.0 && own) || me("pout") { continue } let cc = k.node(); k.add(Device::Resistor { p: cc, n: src, r: if me("cout") { 1e7 } else { n("rpc", 40.0) } }); let (em, ba) = (k.node(), k.node()); pnps.push([k.add(Device::VSource { p: rg, n: em, v: 0.0 }), { let bb = k.node(); let _ = &me; k.add(Device::Resistor { p: bb, n: ln, r: if me("rbbx") { 1e7 } else if me("rbb2") { 200.0 } else { n("rbb", 1e-3) } }); k.add(Device::Capacitor { p: rg, n: ba, c: 25e-12 }); k.add(Device::VSource { p: ba, n: bb, v: 0.0 }) }]); k.add(Device::Bjt { c: cc, b: ba, e: em, model: BjtModel { is: 2e-14 * ((tj - 25.0) / 12.0).exp(), beta_f: n("bf", 250.0), beta_r: 4.0, polarity: Polarity::P } });
                if n("ts", 0.0) > 0.0 { stores.push((k.add(Device::Power(PowerDevice::Switch { d: em, s: cc, model: SwitchModel { r_on_25: 0.3, alpha: 0.0, t_j: 25.0, r_off: 1e8, diode: ClampModel::rectifier(1e6, 1.0), on: false } })), em, ba)); } } } else {
        k.add(Device::Resistor { p: g, n: rg, r: if n("gopen", 0.0) as usize == fets.len() + 1 { 1e8 } else { n("rg", 2.2) } }); }
        // gfloat=1 with gopen=: the joint at the gate itself is gone, so neither strike, hold nor Zener reach it.
        let lost = n("gfloat", 0.0) > 0.0 && n("gopen", 0.0) as usize == fets.len() + 1;
        k.add(Device::Resistor { p: rg, n: gi, r: if lost { 1e9 } else { 1.4 } }); pads.push(rg);
        // gres= V: with gopen=, what is left on the cut-off gate when the short comes. 100 ohm to that voltage until the short, so it stands there from the start; then nothing feeds it any more.
        if pnp == 0.0 && n("gopen", 0.0) as usize == pads.len() { let gb = k.node(); k.add(Device::VSource { p: gb, n: src, v: n("gres", 12.0) }); left = Some(k.add(Device::Resistor { p: gb, n: if lost { gi } else { rg }, r: 100.0 })); }
        let heat = k.add(Device::VSource { p: gt, n: gi, v: 0.0 }); k.add(Device::Resistor { p: vs, n: di, r: 0.9e-3 * warm });
        let ch = k.add(Device::Mosfet { d: di, g: gt, s: src, model: MosfetModel { kp: if one && !fets.is_empty() { 1e-9 } else { 392.0 / warm }, vt0: vt - 6e-3 * (tj - 25.0), lambda: 0.0, polarity: Polarity::N } });
        let av = k.add(Device::Power(PowerDevice::Clamp { a: src, k: di, model: ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.01, v_f0: 0.75, r_f: 1e-3 } }));
        if n("rgs", 0.0) > 0.0 { k.add(Device::Resistor { p: rg, n: src, r: n("rgs", 0.0) }); }
        k.add(Device::Capacitor { p: gi, n: src, c: 12e-9 }); let c0 = (34e-9 - 80e-12 * 50.0) / (8.0 * (50.0f64 / 8.0).atan());
        k.add(Device::Power(PowerDevice::Mlcc { p: di, n: gi, model: MlccModel { c0: c0 + 80e-12, c_inf: 80e-12, v_half: 8.0 } }));
        k.add(Device::Power(PowerDevice::Mlcc { p: di, n: src, model: MlccModel { c0: 1e-8, c_inf: 1.5e-9, v_half: 10.0 } }));
        fets.push((ch, av, heat, di, gi));
    }
    // zp=1: a 15 V Zener of its own from every transistor's pad to the source, instead of the common one (set dz=0 with it).
    if n("zp", 0.0) > 0.0 { for &p in &pads { k.add(Device::Power(PowerDevice::Clamp { a: src, k: p, model: ClampModel { v_br: 15.0, i_test: 5e-3, r_br: 3.0, v_f0: 0.7, r_f: 0.1 } })); } }
    // gck= V: a Zener and a diode from ground to every gate pad: when the source swings below ground, the pad stays at -gck and the transistor itself catches the source. gckr= ohm in series.
    // gl=1: as drawn in 8c9cc28c, 2x 4.7 ohm from the shared line to Qn_GL, where the PNP's base, the 1 M and the pad diode hang. trace1= cell with only one of the two traces, rbb2= cell with one of two 200 ohm at the base,
    // pout= cell without its PNP, cout= cell with the collector resistor open (10 M).
    // pn2=1: a second PNP at each pad with its own rbb= and rpc=; the fault options above only hit the first. ts= us: once a PNP was driven it stays a 0.3 ohm switch for that long after its drive ends (a bound for its storage time, not a charge model).
    // clear= us: the short goes away that long after it came. back= A: from then on the motors feed that much into the bus.
    // rbb= ohm in series with each PNP's base, rbbx= 1 or 2: that one is open.
    // rbs= kohm from each PNP's base to the source.
    // gckx= 1 or 2: that pad's Zener is shorted, only its diode is left. gearly=1 with gopen= and pnp=1: the line broke long before, that gate starts empty.
    // gckn= how many pads have one (all by default): 1 = one of them cracked.
    let gcks: Vec<usize> = if n("gck", 0.0) > 0.0 { pads.iter().take(n("gckn", 9.0) as usize).enumerate().map(|(i, &p)| k.add(Device::Power(PowerDevice::Clamp { a: p, k: 0, model: ClampModel { v_br: if n("gckx", 0.0) as usize == i + 1 { 0.7 } else { n("gck", 0.0) + 0.7 }, i_test: 5e-3, r_br: n("gckr", 1.0) + 1.0, v_f0: 1e6, r_f: 1.0 } }))).collect() } else { vec![] }; let mut gcki = 0.0f64;
    // srcc= uF ceramic from the source to ground, srcl= nH in series, 5 mohm.
    let srcc = if n("srcc", 0.0) > 0.0 { let (x, y) = (k.node(), k.node()); k.add(Device::Inductor { p: src, n: x, l: n("srcl", 1.5) * 1e-9 }); k.add(Device::Resistor { p: x, n: y, r: 5e-3 }); Some(k.add(Device::Power(PowerDevice::Mlcc { p: y, n: 0, model: MlccModel { c0: n("srcc", 0.0) * 1e-6, c_inf: 0.25e-6 * n("srcc", 0.0), v_half: 40.0 } }))) } else { None };
    // D72 with its series diode, drain to gate; the 15 V Zener gate to source, both directions.
    let dz = k.add(Device::Power(PowerDevice::Clamp { a: g, k: vs, model: ClampModel { v_br: n("vz", 71.1) * hot + 0.7, i_test: 1e-3, r_br: n("rz", 10.7) + 0.3, v_f0: 1e6, r_f: 1.0 } }));
    if n("dz", 1.0) > 0.0 { k.add(Device::Power(PowerDevice::Clamp { a: src, k: gs, model: ClampModel { v_br: 15.0, i_test: 5e-3, r_br: 3.0, v_f0: if n("zf", 0.0) > 0.0 { 0.7 } else { 15.0 }, r_f: if n("zf", 0.0) > 0.0 { 0.1 } else { 3.0 } } })); k.add(Device::Resistor { p: gs, n: g, r: 0.1 }); } else { k.add(Device::Resistor { p: gs, n: g, r: 0.1 }); }
    // U2: 12 V over the source through R6 and its 11 ohm; after its own reaction through R7 and 1 ohm to the source.
    k.add(Device::VSource { p: bst, n: src, v: 12.0 });
    let sw = |r: f64, on| SwitchModel { r_on_25: r, alpha: 0.0, t_j: 25.0, r_off: 1e8, diode: ClampModel::rectifier(1e6, 1.0), on };
    let up = k.add(Device::Power(PowerDevice::Switch { d: bst, s: g, model: sw(11.0 + n("r6", 47.0), !close) }));
    // rdn= ohm: everything between the gates and the source while U2 pulls them down.
    let dn = k.add(Device::Power(PowerDevice::Switch { d: g, s: src, model: sw(n("rdn", 11.0), close) }));
    // Two copies of the fast trip and of the hold. Without trip2= and vh2= the second ones never act.
    // sd=1: a diode in each strike path, so it can't lift the gate above a source that sits below ground.
    // sg=1: every strike reaches each gate at the transistor's own pad, through a diode and rsg= ohm of its own.
    let strikes = [0; 2].map(|_| { let top = if n("sg", 0.0) > 0.0 { let q = k.node(); for &p in &pads { let d = k.node(); k.add(Device::Resistor { p, n: d, r: n("rsg", 10.0) }); k.add(Device::Power(PowerDevice::Clamp { a: d, k: q, model: ClampModel::rectifier(0.7, 0.1) })); } k.add(Device::Resistor { p: q, n: 0, r: 1e8 }); q } else if n("sd", 0.0) > 0.0 { let q = k.node(); k.add(Device::Power(PowerDevice::Clamp { a: g, k: q, model: ClampModel::rectifier(0.7, 0.1) })); k.add(Device::Resistor { p: q, n: 0, r: 1e6 }); q } else { g }; k.add(Device::Power(PowerDevice::Switch { d: top, s: 0, model: sw(n("rs", 10.0), false) })) });
    // snub= pairs of 2.2 uF 100 V X7S (two in series each) across the transistors, snubr= mohm and snubl= nH in series with all of them.
    let ns = n("snub", 0.0); if ns > 0.0 { let (qa, qb) = (k.node(), k.node()); k.add(Device::Inductor { p: vs, n: qa, l: n("snubl", 2.0) * 1e-9 }); k.add(Device::Resistor { p: qa, n: qb, r: n("snubr", 5.0) * 1e-3 });
        k.add(Device::Power(PowerDevice::Mlcc { p: qb, n: src, model: MlccModel { c0: 1.1e-6 * ns, c_inf: 0.25e-6 * ns, v_half: 74.8 } })); }
    let holds = [0; 2].map(|_| k.add(Device::Power(PowerDevice::Switch { d: g, s: src, model: sw(n("rh", 10.0), false) })));
    // Freewheel diode from ground to the choke's input: fwv = volts at 225 A. fw=open|shorted|good.
    let (fw, fwv) = (a.get("fw").map_or("good", |s| s.as_str()), n("fwv", 1.5));
    k.add(Device::Inductor { p: fa, n: src, l: n("lfw", 5.0) * 1e-9 });
    // sdist= mm,mm,..: every freewheel string on its own, spkg= nH plus nhmm= per mm. fwv= is then one string's volts at 75 A.
    let strs: Vec<usize> = mm("sdist").iter().map(|d| { let x = k.node(); k.add(Device::Inductor { p: x, n: fa, l: (n("spkg", 8.0) + nhmm * d) * 1e-9 }); k.add(Device::Power(PowerDevice::Clamp { a: 0, k: x, model: ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.05, v_f0: 0.5, r_f: (fwv - 0.5) / 75.0 } })) }).collect(); let fw = if strs.is_empty() { fw } else { "open" };
    let dfw = match fw { "good" => Some(k.add(Device::Power(PowerDevice::Clamp { a: 0, k: fa, model: ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.05, v_f0: 0.5, r_f: (fwv - 0.5) / 225.0 } }))), "open" => { k.add(Device::Resistor { p: fa, n: 0, r: 1e6 }); None } _ => { k.add(Device::Resistor { p: fa, n: 0, r: 2e-3 }); None } };
    // Choke, fitted to nerv's readings of the makers' graphs (they stop at 75 to 80 A, the rest is extrapolated). Bourns falls faster than this form allows: same flux at 225 A, 7 % less at 150 A.
    let (l0, li, ih, rl) = match a.get("choke").map_or("vishay", |s| s.as_str()) { "vishay" => (1.10, 0.11, 141.0, 1.28e-3), "bourns" => (1.00, 0.10, 76.0, 1.6e-3), "none" => (0.002, 0.001, 1e3, 1e-4), c => panic!("choke {c}") };
    let t = n("ltol", 0.8) * 1e-6; let lk = k.add(Device::Power(PowerDevice::SatInductor { p: src, n: x, model: SatInductor { l0: l0 * t, l_inf: li * t, i_half: ih } })); k.add(Device::Resistor { p: x, n: bus, r: rl });
    k.add(Device::Resistor { p: x, n: src, r: 200.0 });
    // Bus: ceramics, C7, D3, the load, the short with its loop.
    k.add(Device::Resistor { p: bus, n: bc, r: n("esr", 2.0) * 1e-3 }); let cb = k.add(Device::Capacitor { p: bc, n: 0, c: n("cbus", 8.5) * 1e-6 });
    k.add(Device::Resistor { p: bus, n: be, r: n("resr", 0.3) }); let ce = k.add(Device::Capacitor { p: be, n: 0, c: 47e-6 });
    // cm= uF: the motors' own capacitors on the bus.
    let bm = k.node(); k.add(Device::Resistor { p: bus, n: bm, r: n("resrm", 5.0) * 1e-3 }); let cmot = k.add(Device::Capacitor { p: bm, n: 0, c: n("cm", 0.0).max(1e-4) * 1e-6 });
    k.add(Device::Power(PowerDevice::Clamp { a: 0, k: bus, model: ClampModel::tvs(64.4, 1e-3, 93.6, 6.4) }));
    let il = k.add(Device::ISource { p: bus, n: 0, i: if run == "brake" { 0.0 } else { -load } });
    // limb=uH: the short sits at the end of a limb cable behind its port, which opens by itself above ptrip= after pwait=.
    let limb = n("limb", 0.0); let pn = k.node(); let port = k.add(Device::Power(PowerDevice::Switch { d: bus, s: pn, model: sw(if limb > 0.0 { 13e-3 } else { 1e-5 }, true) }));
    if limb > 0.0 { k.add(Device::Power(PowerDevice::Clamp { a: 0, k: pn, model: ClampModel { r_f: 0.03, v_f0: 0.8, ..ClampModel::tvs(64.4, 1e-3, 93.6, 16.0) } })); }
    let lb = k.add(Device::Inductor { p: pn, n: m, l: if limb > 0.0 { limb * 1e-6 } else { n("lbus", 5.0) * 1e-9 } }); let bolt = k.add(Device::Resistor { p: m, n: 0, r: if close && !after { n("bolt", 0.5) * 1e-3 } else { 1e4 } });
    let h = n("h", 1.0) * 1e-9; let mut e = CircuitEnv::new(k, h); e.set_newton_tolerance(1e-5);
    if let Some(c) = srcc { e.precharge(c, if close { 0.0 } else { v0 }); }
    for c in [c1] { e.precharge(c, v0) } for c in [cb, ce, cmot] { e.precharge(c, if after { n("b0", 0.9) * v0 } else if close { 0.0 } else { v0 }) }
    for _ in 0..(150e-6 / h) as usize { e.step(); }
    let (thr, tau, td) = (n("trip", 180.0), n("tau", 0.3) * 1e-6, n("td", 0.35) * 1e-6);
    let fast = a.get("fast").is_none_or(|s| s != "dead"); let (u2t, u2tau, u2d) = (n("u2trip", 202.0), n("u2tau", 3.7) * 1e-6, n("u2d", 1.6) * 1e-6); let (mut f2, mut o2) = (load, None::<f64>);
    let cp = n("cp", 0.0); let (ptrip, pwait) = (n("ptrip", 50.0), n("pwait", 2.2) * 1e-6); let (mut pov, mut pop) = (None::<f64>, None::<f64>); let (mut vlow, mut blow, mut v_at, mut pport) = (1e9f64, 1e9f64, 0.0, 0.0f64);
    let (vh, th, u2) = (n("vh", 8.0), n("th", 0.1) * 1e-6, n("u2", 5.0) * 1e-6);
    if close { e.set_value(dn, 0.0); e.set_value(up, 1.0); } else if run == "stop" || run == "plug" {} else if !ripple { e.set_value(bolt, n("bolt", 0.5) * 1e-3); e.set_value(il, 0.0); } e.mark_discontinuity();
    if let Some(x) = left { e.set_value(x, 1e10); e.mark_discontinuity(); }
    if run == "stop" { e.set_value(up, 0.0); e.set_value(dn, 1.0); } let mut cut_at = if run == "plug" { Some(0.0) } else { None::<f64> }; let mut back = false;
    // long=1: go on after the breaker has opened, and say when each transistor passes 175 and 300 C and with how much energy.
    let long = n("long", 0.0) > 0.0; let mut dead = [[None::<(f64, f64, f64)>; 2]; 2]; let mut en = [0.0f64; 2];
    let (thrs, tds, vhs, ks) = ([thr, n("trip2", 1e9)], [td, n("td2", td * 1e6) * 1e-6], [vh, n("vh2", 1e9)], [1.0, n("ks", 1.0)]);
    let stuck = if run == "stuck" { a.get("stuck").map_or("trip", |s| s.as_str()) } else { "" }; assert!(["", "trip", "hold"].contains(&stuck));
    let (mut t, mut f, mut over, mut struck, mut u2off, mut gone) = (0.0, load, None::<f64>, None::<f64>, false, None::<f64>);
    let (mut ovr, mut hit, mut done, mut big, mut held, mut vdm, mut vsl) = ([None::<f64>; 2], [None::<f64>; 2], [false; 2], [None::<f64>; 2], [false; 2], 0.0f64, 1e9f64);
    if stuck == "hold" { held[0] = true; e.set_value(holds[0], 1.0); e.mark_discontinuity(); }
    let (mut pk, mut pi, mut psrc, mut pb, mut idz, mut ed, mut ef, mut pf, mut relit, mut wf, mut gmax) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0, 0.0, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut pe = vec![(0.0f64, 0.0f64); each.len()]; let mut ps = vec![(0.0f64, 0.0f64); strs.len()];
    let mut q = [[0.0f64; 5]; 2]; let mut fo = [[0.0f64; 5]; 2]; let mut pi_ = [[(0.0f64, 0.0f64, 0.0f64); 2]; 4]; let mut last = vec![(None::<f64>, false); stores.len()]; let mut cleared = false; let mut kept = (0.0f64, 0.0f64); let (mut car, mut pre, mut vg0) = ([0.0f64; 2], [0.0f64; 2], [-99f64; 2]); let mut log: Vec<(f64, [(f64, f64); 2])> = vec![]; let every = n("trace", 0.0) * 1e-6; let mut nx = 0.0;
    // run=ripple: the load jumps between two values, amp= A apart, khz=, half the time each. mid=1: load= is the average, else the lower value.
    let (amp, half, lo) = (n("amp", 57.0), 0.5e-3 / n("khz", 20.0), load - if n("mid", 0.0) > 0.0 { n("amp", 57.0) / 2.0 } else { 0.0 }); let mut iold = load; let (mut high, mut fm, mut shorted) = (false, 0.0f64, !after);
    while t < n("span", if ripple { 600.0 } else { 80.0 }) * 1e-6 {
        // The lead opens: its resistance rises evenly in decades, 0.1 mohm to 1 Mohm, within cutus=.
        if let Some(x) = cut_at { let f = ((t - x) / (n("cutus", 1.0) * 1e-6)).clamp(0.0, 1.0); let over = run == "plug" && t > n("plugus", 1e9) * 1e-6; if over && !back { back = true; e.set_value(lead, 1e-4); e.mark_discontinuity(); } else if !over { e.set_value(lead, 1e-4 * 10f64.powf(10.0 * f)); } }
        if (run == "stop" || run == "plug") && load > 0.0 { let y = -load * (e.observe().node_voltages[bus] / 5.0).clamp(0.0, 1.0); e.set_value(il, y); }
        if stuck != "" { let y = -load * (e.observe().node_voltages[bus] / 5.0).clamp(0.0, 1.0); e.set_value(il, y); }
        // run=brake: the bus is fed regen= A until it stands at 57 V, then load= A at once.
        else if run == "brake" { let y = e.observe().node_voltages[bus]; if y > 57.0 { high = true; } e.set_value(il, if high { -load } else { n("regen", 14.0) }); }
        else if ripple { let on = (t / half) as u64 % 2 == 0; if on != high { high = on; e.set_value(il, -(lo + if on { amp } else { 0.0 })); e.mark_discontinuity(); } }
        if run != "start" && !shorted && t >= n("wait", 0.0) * 1e-6 { shorted = true; e.set_value(bolt, n("bolt", 0.5) * 1e-3); e.mark_discontinuity(); }
        if run == "short" && !cleared && n("clear", 0.0) > 0.0 && t >= n("clear", 0.0) * 1e-6 { cleared = true; e.set_value(bolt, 1e4); e.set_value(il, n("back", 0.0)); e.mark_discontinuity(); }
        let o = match e.try_step() { Ok(o) => o, Err(x) => { println!("FAIL: the solver gave up at {:.2} us: {x}", t * 1e6); std::process::exit(1) } };
        t += h; let (v, c) = (&o.node_voltages, &o.device_currents); let i = c[sh];
        // lsh= nH: the shunt's own inductance; the comparator's filter sees its voltage too.
        let seen = i + if n("lsh", 0.0) > 0.0 && t > 2.5 * h { n("lsh", 0.0) * 1e-9 / 1e-3 * (i - iold) / h } else { 0.0 }; iold = i; f += (seen - f) * h / (tau + h); fm = fm.max(f);
        if run == "cut" && cut_at.is_none() && i > n("cuta", 577.0) { cut_at = Some(t); }
        for c in 0..2 { if fast && ovr[c].is_none() && (f * ks[c] > thrs[c] || (c == 0 && stuck == "trip")) { ovr[c] = Some(t); over.get_or_insert(t); } }
        f2 += (i - f2) * h / (u2tau + h); if o2.is_none() && f2 > u2t { o2 = Some(t); }
        let mut mark = false;
        if !fast && !u2off && o2.is_some_and(|x| t >= x + u2d) { u2off = true; struck = Some(t); done = [true; 2]; e.set_value(up, 0.0); e.set_value(dn, 1.0); mark = true; }
        if struck.is_none() { v_at = v[vin]; vlow = vlow.min(v[vin]); } blow = blow.min(v[bus]); pport = pport.max(c[lb]);
        if limb > 0.0 { if pov.is_none() && c[lb] > ptrip { pov = Some(t); } if pop.is_none() && pov.is_some_and(|x| t >= x + pwait) { pop = Some(t); e.set_value(port, 0.0); mark = true; } }
        // cp= W: motors that draw constant power, down to 24 V.
        if cp > 0.0 && !(shorted && !ripple) && run != "brake" { e.set_value(il, -(cp / v[bus].max(24.0))); }
        for c in 0..2 {
            if hit[c].is_none() && ovr[c].is_some_and(|x| t >= x + tds[c]) { hit[c] = Some(t); struck.get_or_insert(t); e.set_value(strikes[c], 1.0); mark = true; }
            if hit[c].is_some_and(|x| t >= x + n("strike", 10.0) * 1e-6) && !done[c] { done[c] = true; e.set_value(strikes[c], 0.0); mark = true; }
        }
        // U2 follows whichever copy acted first.
        if fast && !u2off && struck.is_some_and(|x| t >= x + u2) { u2off = true; e.set_value(up, 0.0); e.set_value(dn, 1.0); mark = true; }
        let vds = v[vs] - v[src]; if struck.is_none() { vdm = vdm.max(vds); } vsl = vsl.min(v[vs]);
        for c in 0..2 { if n("holdoff", 0.0) != 0.0 || (stuck == "hold" && c == 0) { continue }
            if vds > vhs[c] { if t >= *big[c].get_or_insert(t) + th && !held[c] { held[c] = true; e.set_value(holds[c], 1.0); mark = true; } } else { big[c] = None; if held[c] && vds < vhs[c] - 1.0 { held[c] = false; e.set_value(holds[c], 0.0); mark = true; } } }
        for (y, &(s, em, ba)) in last.iter_mut().zip(&stores) { let driven = v[em] - v[ba] > 0.5 - 2e-3 * (tj - 25.0); if driven { y.0 = Some(t); } let on = !driven && y.0.is_some_and(|x| t < x + n("ts", 0.0) * 1e-6); if y.1 { kept.0 += h; kept.1 = kept.1.max(c[s].abs()); } if on != y.1 { y.1 = on; e.set_value(s, on as u8 as f64); mark = true; } }
        if mark { e.mark_discontinuity(); }
        for &x in &gcks { gcki = gcki.max(-c[x]); }
        pk = pk.max(v[vin]); pi = pi.max(i); psrc = psrc.min(v[src]); pb = pb.max(v[bus]); idz = idz.max(-c[dz]); let wd = (-c[d1] * v[kd]).max(0.0); ed += wd * h; wf = wf.max(wd);
        if let Some(d) = dfw { pf = pf.max(c[d]); ef += (c[d] * -v[fa]).max(0.0) * h; }
        for (y, d) in pe.iter_mut().zip(&each) { let i = (-c[*d]).max(0.0); y.0 = y.0.max(i); y.1 += i * h; } for (y, d) in ps.iter_mut().zip(&strs) { let i = c[*d].max(0.0); y.0 = y.0.max(i); y.1 += i * h; }
        let (mut now, mut tot) = ([(0.0, 0.0); 2], 0.0); for (j, p) in pnps.iter().enumerate() { for q in 0..2 { let i = c[p[q]].abs(); let m = &mut pi_[j][q]; m.0 = m.0.max(i); if i > 0.2 { m.1 += h; } m.2 += i * h; } } let vgs = [0, 1].map(|j: usize| v[fets[j].4] - v[src]);
        for j in 0..2 { let (ch, av, heat, di, gi) = fets[j]; let (ic, ia, vd) = (c[ch], -c[av], v[di] - v[src]); let w = (vd * (ic + ia)).max(0.0); tot += ic; if struck.is_none() { pre[j] = pre[j].max(ic); vg0[j] = vg0[j].max(vgs[j]); } else if ic > 5.0 { car[j] += h; } gmax = gmax.max((v[gi] - v[src]).abs());
            q[j][2] += if vd > 5.0 { w * h } else { 0.0 }; q[j][0] = q[j][0].max(ic + ia); q[j][1] = q[j][1].max(vd); if vd > 5.0 { q[j][3] += ia.max(0.0) * vd * h; } now[j] = (log.last().map_or(0.0, |l| l.1[j].0) + w * h, vd);
            let mut r = 0.0; for (x, (rr, tau)) in fo[j].iter_mut().zip(ZTH) { *x += h * (w * rr - *x) / tau; r += *x; } q[j][4] = q[j][4].max(r); en[j] += w * h; for (d, lim) in dead[j].iter_mut().zip([175.0, 300.0]) { if d.is_none() && tj + r > lim { *d = Some((t, en[j], ic)); } } if long && j == 1 && every > 0.0 && t + h >= nx { println!("      energy {:.3} {:.3} J, rise {:.0} {:.0} C, VDS {:.1} V", en[0], en[1], q[0][4], q[1][4], vd); } e.set_value(heat, 6e-3 * r); }
        log.push((t, now));
        if gone.is_some_and(|x| t > x + 0.5e-6) { relit = relit.max(tot); }
        if struck.is_some() && gone.is_none() && tot < 5.0 { gone = Some(t); }
        if every > 0.0 && t >= nx { nx = t + every; println!("   {:7.3} us  shunt {i:6.1}  filt {f:6.1}  VIN {:5.1}  src {:6.1}  G-S {:6.2}  choke {:6.1}  bus {:5.1}  Q {:5.1} {:5.1}  D72 {:.2} hold {held:?}", t * 1e6, v[vin], v[src], v[g] - v[src], c[lk], v[bus], c[fets[0].0], c[fets[1].0], -c[dz]); }
        if !long && gone.is_some_and(|x| t > x + 15e-6) && c[l1].abs() < 5.0 { break }
    }
    for (j, _) in pnps.iter().enumerate() { let (e, b) = (pi_[j][0], pi_[j][1]); println!("  PNP {}: emitter {:.2} A peak, {:.2} us over 0.2 A, {:.0} nC; base {:.2} A peak, {:.2} us over 0.2 A, {:.0} nC", j + 1, e.0, e.1 * 1e6, e.2 * 1e9, b.0, b.1 * 1e6, b.2 * 1e9); }
    println!("  Q2/Q3: carries over 5 A for {:.2}/{:.2} us after the strike; before it at most {:.0}/{:.0} A, gate-source at most {:.2}/{:.2} V", car[0] * 1e6, car[1] * 1e6, pre[0], pre[1], vg0[0], vg0[1]);
    if !stores.is_empty() { println!("  storage: the {} PNPs stayed on after their drive for {:.2} us in all, at most {:.2} A", stores.len(), kept.0 * 1e6, kept.1); }
    if long { for j in 0..2 { println!("  Q{}: {:.3} J in all; 175 C {:?}, 300 C {:?} (s, J, A)", j + 2, en[j], dead[j][0], dead[j][1]); } }
    let m = log.len(); let stride = (m / 500).max(1); let mut out = String::new();
    for (j, y) in q.iter().enumerate() {
        let p = y[0] * y[1]; let tp = y[2] / p.max(1.0); let s = if y[2] > 1e-6 { y[0] / soa(tp, y[1]) / ((175.0 - tj) / 150.0) } else { 0.0 }; let mut run = 0.0f64;
        for a in (0..m).step_by(stride) { let (mut sv, mut c) = (0.0, 0.0); for b in (a..m).step_by(stride) { sv += log[b].1[j].1.max(0.0); c += 1.0; let w = log[b].0 - log[a].0; if w < 0.1e-6 { continue } let g = (log[b].1[j].0 - log[a].1[j].0) / w; let v = (sv / c as f64).max(5.0); if g > 1.0 { run = run.max(g / v / soa(w, v) / ((175.0 - tj) / 150.0)); } } }
        out += &format!(" | Q{} {:.0} A {:.1} mJ avalanche {:.1} mJ +{:.0} C SOA {s:.2} window {run:.2} VDS {:.1} V", j + 2, y[0], y[2] * 1e3, y[3] * 1e3, y[4], y[1]);
    }
    for (n, x) in [("clamps", &pe), ("strings", &ps)] { if !x.is_empty() { println!("  {n}, peak A / uC:{}", x.iter().map(|y| format!(" {:.0}/{:.0}", y.0, y.1 * 1e6)).collect::<String>()); } }
    let us = |x: Option<f64>| x.map_or("never".into(), |x: f64| format!("{:.2} us", x * 1e6));
    if !gcks.is_empty() { println!("  gate clamp to ground: at most {gcki:.2} A in one"); }
    println!("SOA below = the highest voltage and the highest current of the whole event taken together, against the safe-area line for its length. It OVERESTIMATES: the two never happen at the same instant. Limit 0.70; 'window' is the smaller count from the real course.");
    println!("trip {} strike {} off {} | shunt peak {pi:.0} A, filtered {fm:.0} A | VIN {pk:.1} V | source lowest {psrc:.1} V | bus {pb:.1} V | gate {gmax:.1} V | D72 {idz:.2} A | clamps {:.1} kW {:.1} mJ | freewheel {pf:.0} A {:.2} mJ | on again {relit:.0} A | lowest before the trip {vlow:.1} V, at the trip {v_at:.1} V, bus lowest {blow:.1} V | port {} {pport:.0} A | highest across the breaker before a trip {vdm:.2} V, VIN_S lowest {vsl:.1} V, strikes {} {}{out}", us(over), us(struck), us(gone), wf / 1e3, ed * 1e3, ef * 1e3, us(pop), us(hit[0]), us(hit[1]));
}
