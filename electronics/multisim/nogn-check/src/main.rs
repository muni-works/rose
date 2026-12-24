//! nogn's 12 V converter: one switching cycle in steady state, FET losses and switch-node peak.
//! Every number is predicted. FET edges and conduction are simulated; inductor core loss is not.
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice};
use vcad_ecad_sim::circuit::{Circuit, CircuitEnv, Device, MosfetModel, Polarity};

/// One FET, fitted to typical datasheet values.
#[derive(Clone, Copy)]
struct Fet { kp: f64, vt: f64, rs: f64, rg: f64, cgs: f64, cgd: MlccModel, cds: MlccModel, body: Option<Body> }
/// Body diode with stored charge (Lauritzen and Ma): `t` transit time, `tau` lifetime.
#[derive(Clone, Copy)]
struct Body { vf: f64, rf: f64, t: f64, tau: f64 }

fn lerp(x: f64, pts: &[(f64, f64)]) -> f64 {
    let j = (1..pts.len() - 1).find(|j| x < pts[*j].0).unwrap_or(pts.len() - 1);
    let (a, b) = (pts[j - 1], pts[j]);
    a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)
}
fn cap(c0: f64, c_inf: f64, v_half: f64) -> MlccModel { MlccModel { c0: c0 * 1e-12, c_inf: c_inf * 1e-12, v_half } }

/// IGB110S101 rev 1.1: 9.4 mOhm, Vth 2.0 V, plateau 2.8 V at 10 A, Qgd 0.9 nC, Qoss 14 nC, Qrr 0.
fn gan(tj: f64) -> Fet {
    let vt = lerp(tj, &[(25.0, 2.0), (150.0, 2.5)]);
    let r = 9.4e-3 * lerp(tj, &[(25.0, 1.0), (75.0, 1.42), (100.0, 1.68), (125.0, 2.0), (150.0, 2.37)]);
    let rs = 0.3e-3;
    Fet { kp: 1.0 / ((r - rs) * (5.0 - vt)), vt, rs, rg: 0.5, cgs: 340e-12, cgd: cap(60.0, 2.1, 8.0), cds: cap(440.0, 120.0, 18.0), body: None }
}
/// CSD19537Q3: gfs 45 S and plateau 4.5 V at 10 A, Qgd 2.9 nC, Qoss 44 nC.
fn csd(tj: f64, vgs: f64, body: Body) -> Fet {
    let (kp, vt) = (103.0, lerp(tj, &[(25.0, 4.06), (125.0, 3.7)]));
    let r = lerp(vgs, &[(6.0, 13.8e-3), (7.5, 12.6e-3), (10.0, 12.1e-3)]) * lerp(tj, &[(25.0, 1.0), (75.0, 1.35), (100.0, 1.55), (125.0, 1.8), (150.0, 2.0)]);
    let rs = r - 1.0 / (kp * (vgs - vt));
    Fet { kp, vt, rs, rg: 1.2, cgs: 1270e-12, cgd: cap(220.0, 12.0, 8.0), cds: cap(2270.0, 140.0, 12.0), body: Some(body) }
}
/// Recovery test: `i0` falling at `a` A/s. Returns (charge, time to 10 % of peak).
fn recovery(b: Body, i0: f64, a: f64) -> (f64, f64) {
    let (h, mut q, mut i, mut blocking) = (1e-11, i0 * b.tau, i0, false);
    let (mut qrr, mut t0, mut t, mut pk) = (0.0, None, 0.0, 0.0f64);
    loop {
        t += h;
        if !blocking { i -= a * h; if i < 0.0 && -i >= q / b.t { blocking = true; } } else { i = -q / b.t; }
        q += (i - q / b.tau) * h;
        if i < 0.0 { t0.get_or_insert(t); qrr -= i * h; pk = pk.max(-i); if blocking && -i < 0.1 * pk { return (qrr, t - t0.unwrap()); } }
        if t > 5e-6 { return (qrr, f64::NAN); }
    }
}
/// Fit lifetime and transit time to a datasheet charge and time at 10 A, 300 A/us.
fn fit(q: f64, trr: f64) -> Body {
    let mut best = (f64::MAX, Body { vf: 0.0, rf: 1.0, t: 1e-9, tau: 1e-9 });
    for a in 0..60 { for c in 0..60 {
        let b = Body { vf: 0.72, rf: 8e-3, tau: 5e-9 * 1.06f64.powi(a), t: 1e-9 * 1.06f64.powi(c) };
        let (x, y) = recovery(b, 10.0, 3e8);
        let e = (x / q).ln().powi(2) + (y / trr).ln().powi(2);
        if e < best.0 { best = (e, b); }
    } }
    best.1
}

struct Side { fet: Fet, m: usize, rs: usize, d: usize, di: usize, g: usize, si: usize, drv: usize, body: Option<(usize, usize, f64)> }

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).filter_map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into()))).collect();
    let known = ["fet", "vin", "tj", "f", "l", "dcr", "iout", "td", "td2", "vg", "up", "dn", "rgx", "lp", "lcs", "resr", "qrr", "qoss", "step", "cycles", "win", "trace"];
    for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let n = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap());
    let is_gan = a.get("fet").is_none_or(|f| f == "gan");
    let (vin, tj, freq, iout, vout) = (n("vin", 48.0), n("tj", 100.0), n("f", 300.0) * 1e3, n("iout", 5.54), 12.0);
    let l = n("l", if is_gan { 6.8 } else { 10.0 }) * 1e-6;
    let dcr = n("dcr", 17.5) * 1e-3 * (1.0 + 0.0039 * (tj - 25.0));
    let vg = n("vg", if is_gan { 5.0 } else { 7.5 });
    let (up, dn, rgx) = (n("up", if is_gan { 2.0 } else { 1.5 }), n("dn", if is_gan { 1.0 } else { 0.9 }), n("rgx", 0.0));
    let (td, h) = (n("td", if is_gan { 15.0 } else { 20.0 }) * 1e-9, n("step", 10.0) * 1e-12);
    let td2 = n("td2", td * 1e9) * 1e-9;
    let qrr = n("qrr", 90.0) * 1e-9;
    let hot = 1.0 + 0.4 * (tj - 25.0) / 100.0;
    let mut fet = if is_gan { gan(tj) } else {
        let mut b = fit(qrr, 36e-9);
        eprintln!("diode fit: lifetime {:.1} ns, transit {:.1} ns", b.tau * 1e9, b.t * 1e9);
        b.tau *= hot; b.vf -= 0.0015 * (tj - 25.0);
        csd(tj, vg, b)
    };
    let s = n("qoss", 1.0); fet.cds.c0 *= s; fet.cds.c_inf *= s;

    let mut k = Circuit::new();
    let (src, m1, bus, sw, mid, out) = (k.node(), k.node(), k.node(), k.node(), k.node(), k.node());
    let supply = k.add(Device::VSource { p: src, n: 0, v: vin });
    k.add(Device::Resistor { p: src, n: m1, r: n("resr", 10.0) * 1e-3 });
    k.add(Device::Inductor { p: m1, n: bus, l: n("lp", 1.0) * 1e-9 });
    let ind = k.add(Device::Inductor { p: sw, n: mid, l });
    k.add(Device::Resistor { p: mid, n: out, r: dcr });
    k.add(Device::VSource { p: out, n: 0, v: vout });
    let mut pre = vec![];
    let mut side = |k: &mut Circuit, d: usize, s: usize, v0: f64| {
        let (di, g, si, dr, gx) = (k.node(), k.node(), k.node(), k.node(), k.node());
        let rs = k.add(Device::Resistor { p: d, n: di, r: fet.rs });
        let m = k.add(Device::Mosfet { d: di, g, s: si, model: MosfetModel { kp: fet.kp, vt0: fet.vt, lambda: 0.002, polarity: Polarity::N } });
        k.add(Device::Inductor { p: si, n: s, l: n("lcs", 0.1) * 1e-9 });
        let drv = k.add(Device::VSource { p: dr, n: s, v: 0.0 });
        k.add(Device::Resistor { p: dr, n: gx, r: 1e-3 });
        k.add(Device::Resistor { p: gx, n: g, r: fet.rg });
        k.add(Device::Capacitor { p: g, n: si, c: fet.cgs });
        pre.push((k.add(Device::Power(PowerDevice::Mlcc { p: di, n: g, model: fet.cgd })), v0));
        pre.push((k.add(Device::Power(PowerDevice::Mlcc { p: di, n: si, model: fet.cds })), v0));
        let body = fet.body.map(|b| {
            let x = b.t / (b.tau + b.t);
            let c = k.add(Device::Power(PowerDevice::Clamp { a: si, k: di, model: ClampModel::rectifier(b.vf, b.rf * x) }));
            (c, k.add(Device::ISource { p: si, n: di, i: 0.0 }), 0.0)
        });
        (Side { fet, m, rs, d, di, g, si, drv, body }, m + 3)
    };
    let (mut hi, rh) = side(&mut k, bus, sw, vin);
    let (mut lo, rl) = side(&mut k, sw, 0, 0.0);
    let mut e = CircuitEnv::new(k, h);
    e.set_newton_tolerance(1e-6);
    for (id, v) in pre { e.precharge(id, v); }
    let t_sw = 1.0 / freq;
    let (d0, win, cycles) = (vout / vin, n("win", 120.0) * 1e-9, n("cycles", 14.0) as usize);
    let ripple = (vin - vout) * d0 * t_sw / l;
    e.precharge(ind, iout - ripple / 2.0);
    let mut ton = d0 * t_sw * (1.0 + iout * (fet.rs + dcr + 1.0 / (fet.kp * (vg - fet.vt))) / vout) + if fet.body.is_some() { 0.0 } else { 5e-9 };
    let trace = a.get("trace").map(|t| t.split(',').map(|x| x.parse::<f64>().unwrap()).collect::<Vec<_>>());
    let mut res = vec![];
    // Drivers' present targets and slewed outputs; the lower FET starts on.
    let (mut vh, mut vl) = (0.0, 0.0);
    let mut next_kick = 0.0;
    let mut i_end = iout - ripple / 2.0;
    for c in 0..cycles {
        let i_start = i_end;
        let kick = next_kick;
        let (on_h, off_h) = (td, td + ton);
        let on_l = off_h + td2;
        let (mut t, mut p) = (0.0, [0.0f64; 8]);
        let (mut pkh, mut pkl, mut iavg, mut gate_pk, mut edge) = (0.0f64, 0.0f64, 0.0, 0.0f64, [0.0f64; 4]);
        let mut next = 0.0;
        while t < t_sw - 1e-13 {
            let fine = t < on_h + win || (t > off_h - 1e-9 && t < on_l + win) || t > t_sw - 1e-9;
            let dt = (if fine { h } else { 0.5e-9 }).min(t_sw - t);
            e.set_dt(dt);
            t += dt;
            let (th, tl) = ((t >= on_h && t < off_h) as u8 as f64 * vg, (t >= on_l) as u8 as f64 * vg);
            let slew = vg / 2e-9 * dt;
            vh += (th - vh).clamp(-slew, slew); vl += (tl - vl).clamp(-slew, slew);
            for (sd, v, tgt, r) in [(&hi, vh, th, rh), (&lo, vl, tl, rl)] {
                e.set_value(sd.drv, v);
                e.set_value(r, rgx + if tgt > 0.0 { up } else { dn });
            }
            let o = e.step();
            if !o.converged { eprintln!("step did not converge at {:.3} ns", t * 1e9); std::process::exit(2); }
            let v = &o.node_voltages;
            for (j, sd) in [&mut hi, &mut lo].into_iter().enumerate() {
                let vds = v[sd.di] - v[sd.si];
                let ich = o.device_currents[sd.m];
                let ir = o.device_currents[sd.rs];
                let x = vds * ich * dt;
                p[j] += x + ir * ir * sd.fet.rs * dt;
                if j == 0 { edge[if t < on_h + win { 0 } else if t > off_h - 1e-9 { 2 } else { 1 }] += x + ir * ir * sd.fet.rs * dt; }
                if let (Some(b), Some((cl, is, q))) = (sd.fet.body, sd.body.as_mut()) {
                    let i = o.device_currents[*cl] - *q / b.t;
                    p[2 + j] += -vds * i * dt;
                    *q = (*q + (i - *q / b.tau) * dt).max(0.0);
                    e.set_value(*is, -*q / b.t);
                }
                gate_pk = gate_pk.max(v[sd.g] - v[sd.si]);
            }
            pkh = pkh.max(v[hi.d] - v[sw]); pkl = pkl.max(v[sw]);
            let i = o.device_currents[ind];
            iavg += i * dt; i_end = i;
            p[4] += i * i * dcr * dt;
            p[5] += -o.device_currents[supply] * vin * dt;
            p[6] += i * vout * dt;
            p[7] += (v[src] - v[m1]).powi(2) / (n("resr", 10.0) * 1e-3) * dt;
            if let Some(w) = &trace { if c == cycles - 1 && t * 1e9 >= w[0] && t * 1e9 <= w[1] && t * 1e9 >= next {
                next = t * 1e9 + w[2];
                println!("{:9.3} ns  sw {:7.2}  gh {:5.2} gl {:5.2}  ih {:7.2} il {:7.2}  ql {:.1} nC", t * 1e9, v[sw], v[hi.g] - v[hi.si], v[lo.g] - v[lo.si], o.device_currents[hi.rs], o.device_currents[lo.rs], lo.body.map_or(0.0, |b| b.2) * 1e9);
            } }
        }
        let iavg = iavg / t_sw;
        // Steady state: hold the average at the load current.
        ton += (i_start - i_end) * l / vin; let _ = kick;
        if c + 3 < cycles { ton += (iout - iavg) * l / vin; next_kick = (iout - iavg) * l / vin; } else { next_kick = 0.0; }
        res = p.iter().map(|x| x * freq).collect();
        let sum: f64 = res[..5].iter().sum::<f64>() + res[7];
        if c == cycles - 1 {
            println!("{} vin {vin} tj {tj} f {:.0}k td {:.0}/{:.0}: TOP {:.3} W (on-edge {:.3} cond {:.3} off-edge {:.3} body {:.3})  BOT {:.3} W (channel {:.3} body {:.3})  DCR {:.3}  loop {:.3} | iavg {iavg:.3} iend {i_end:.2} pk_top {pkh:.1} pk_bot {pkl:.1} vgs_pk {gate_pk:.2} unbal {:+.3}",
                if is_gan { "GaN" } else { "Si " }, freq / 1e3, td * 1e9, td2 * 1e9, res[0] + res[2], edge[0] * freq, edge[1] * freq, edge[2] * freq, res[2], res[1] + res[3], res[1], res[3], res[4], res[7], res[5] - res[6] - sum);
        }
    }
    let _ = res;
}
