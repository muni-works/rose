//! frog line sizing: mini / pro / max. Stance, trot, walk, peak, hop; arm/thermal_v10's thermal method.
//! Ported 1:1 from the deleted `frog/sizing.py`; the frozen `frog/out/sizing.json` is its test baseline.
//!
//! Tags: [manual] RobStride RS spec book 2026-10-09; [kp] kinepedia list price; [lymb] lymb-line-spec.md cost
//! notes; [est] estimate; everything else is a model output from this file and the frozen v2 geometry
//! (`frog/out/<v>/geometry.json`, `mass.json`).
//!
//! Load cases (foot in the leg plane; planar Jacobian about hip pitch and knee, lever about ab/ad):
//!   stand   4 feet, F = m g / 4, foot under the hip                          vs stall-continuous x f (a hold)
//!   trot    duty 0.5, half-sine Fz peak m g pi / (8 D), +-0.15 Fz fore-aft, 0.10 Fz lateral, +10 % swing,
//!           foot sweeps +-STRIDE/2                                            RMS vs rotating-rated x f
//!   walk    the same at duty 0.75
//!   peak    trot peak x 1.5                                                   vs vendor peak
//!   hop     vertical, all four legs: knees extend from a 50 deg crouch to the best take-off angle in 90-135 deg.
//!           ENERGY (peak torque x 0.7 through the linkage over the stroke) and POWER (take-off speed at half
//!           the motor's no-load speed) ceilings; the hop is the lower.
//! Thermal: f = sqrt(P_max / P_rated) for a bare can on its plates; rotating-rated = rated x f;
//! stall-continuous = 0.63 x rated x f ([est]).
use crate::leg::{Geometry, Leg};
use serde_json::{json, Map, Value};
use std::f64::consts::PI;
use std::path::Path;

pub const G: f64 = 9.81;
pub const VARIANTS: [&str; 3] = ["mini", "pro", "max"];

/// [manual] rated N.m, sink plate side a (m), rated phase A pk, line ohm, peak N.m, kg, no-load rpm @ 48 V
#[derive(Clone, Copy, Debug)]
pub struct Man {
    pub rated: f64,
    pub a: f64,
    pub ipk: f64,
    pub r: f64,
    pub peak: f64,
    pub kg: f64,
    pub rpm: f64,
}

pub fn man(m: &str) -> Man {
    match m {
        "RS02" => Man { rated: 7.0, a: 0.150, ipk: 7.0, r: 0.55, peak: 17.0, kg: 0.380, rpm: 410.0 },
        "RS06" => Man { rated: 11.0, a: 0.200, ipk: 14.3, r: 0.23, peak: 36.0, kg: 0.621, rpm: 480.0 },
        "RS03" => Man { rated: 21.0, a: 0.200, ipk: 13.0, r: 0.39, peak: 60.0, kg: 0.900, rpm: 195.0 },
        "RS04" => Man { rated: 40.0, a: 0.345, ipk: 27.0, r: 0.16, peak: 120.0, kg: 1.420, rpm: 200.0 },
        _ => panic!("unknown motor {m}"),
    }
}

/// [kp] robstride/<m>.yaml, retrieved 2026-11-29..12-15
pub fn list_usd(m: &str) -> u32 {
    match m {
        "RS02" => 145,
        "RS06" => 210,
        "RS03" => 225,
        "RS04" => 255,
        _ => panic!("unknown motor {m}"),
    }
}

/// [lymb]; RS06 [est]
pub fn landed_usd(m: &str) -> u32 {
    match m {
        "RS02" => 190,
        "RS06" => 235,
        "RS03" => 251,
        "RS04" => 275,
        _ => panic!("unknown motor {m}"),
    }
}

/// can envelope (d, l), m
fn env(m: &str) -> (f64, f64) {
    match m {
        "RS02" => (0.0785, 0.0415),
        "RS06" => (0.0826, 0.049),
        "RS03" => (0.098, 0.054),
        "RS04" => (0.120, 0.052),
        _ => panic!("unknown motor {m}"),
    }
}

const STALL_K: f64 = 0.63;
const H: f64 = 10.0;
const ETA_REF: f64 = 0.7;
const ETA_P: f64 = 0.5;
const DT: f64 = 95.0;
pub const D_TROT: f64 = 0.5;
pub const D_WALK: f64 = 0.75;
const SWING: f64 = 1.10;
const DYN: f64 = 1.5;
const DERATE: f64 = 0.70;
const NERV_KG: f64 = 0.30; // [est]
const CORTEX_KG: f64 = 1.10; // [est]

/// per variant: motors (ab/ad, hip, knee), hart brick (Wh, kg [est]), harness kg [est]
pub struct Line {
    pub motors: [&'static str; 3],
    pub pack: (f64, f64),
    pub harness: f64,
}

pub fn line(v: &str) -> Line {
    match v {
        "mini" => Line { motors: ["RS02", "RS02", "RS02"], pack: (216.0, 1.24), harness: 0.45 },
        "pro" => Line { motors: ["RS03", "RS06", "RS06"], pack: (216.0, 1.24), harness: 0.60 },
        // hart max 12S2P (or 2x hart pro: Cam undecided)
        "max" => Line { motors: ["RS04", "RS04", "RS04"], pack: (432.0, 2.23), harness: 1.00 },
        _ => panic!("unknown variant {v}"),
    }
}

/// one variant's frozen v2 inputs
pub struct Variant {
    pub name: String,
    pub geometry: Geometry,
    /// raw geometry.json, echoed into sizing.json
    pub geometry_raw: Value,
    /// structure masses from mass.json, in file order
    pub structure: Vec<f64>,
    pub leg: Leg,
}

impl Variant {
    pub fn load(frog: &Path, v: &str) -> Variant {
        let raw: Value = read_json(&frog.join("out").join(v).join("geometry.json"));
        let geometry: Geometry = serde_json::from_value(raw.clone()).expect("geometry.json");
        let ms: Map<String, Value> = serde_json::from_value(read_json(&frog.join("out").join(v).join("mass.json"))).unwrap();
        let structure = ms.values().map(|x| x.as_f64().unwrap()).collect();
        let leg = Leg::from_geometry(&geometry);
        Variant { name: v.to_string(), geometry, geometry_raw: raw, structure, leg }
    }
}

pub fn read_json(p: &Path) -> Value {
    let s = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    serde_json::from_str(&s).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

#[derive(Clone, Copy, Debug)]
pub struct Thermal {
    pub f: f64,
    pub rot: f64,
    pub stall: f64,
}

pub fn thermal(name: &str, plate_m2: f64) -> Thermal {
    let m = man(name);
    let p = 1.5 * m.r * (m.ipk / 2f64.sqrt()).powi(2);
    let r_ref = 1.0 / (H * ETA_REF * 2.0 * m.a * m.a);
    let r_int = DT / p - r_ref;
    let (d, l) = env(name);
    let gc = H * (PI * d * l + PI * d * d / 4.0 + ETA_P * plate_m2);
    let f = (DT / (r_int + 1.0 / gc) / p).sqrt().min(1.0);
    Thermal { f, rot: m.rated * f, stall: STALL_K * m.rated * f }
}

/// [est] plate area (both faces) a motor sinks into: (hip, knee, abad)
fn plates(name: &str) -> (f64, f64, f64) {
    let d = env(name).0;
    let flange = PI * (d / 2.0 + 0.004).powi(2) * 1.6;
    (3.0 * flange, 3.0 * flange, 2.0 * (0.6 * flange + 0.25 * 0.02))
}

#[derive(Clone, Copy, Debug)]
pub struct Mass {
    pub act: f64,
    pub structure: f64,
    pub fixed: f64,
    pub robot: f64,
    pub total: f64,
}

pub fn mass(vr: &Variant, payload: f64) -> Mass {
    let c = line(&vr.name);
    let act = 4.0 * c.motors.iter().map(|m| man(m).kg).sum::<f64>();
    let st = vr.structure.iter().sum::<f64>();
    let fixed = c.pack.1 + 2.0 * NERV_KG + CORTEX_KG + c.harness;
    Mass { act, structure: st, fixed, robot: act + st + fixed, total: act + st + fixed + payload }
}

/// |ab/ad|, |hip|, |knee| (at the joint, N.m) for a GRF at the foot (x, -hh) (m)
fn torques(x: f64, fz: f64, fx: f64, fy: f64, lg: &Leg, hh: f64) -> [f64; 3] {
    let (lt, ls) = (lg.lt / 1000.0, lg.ls / 1000.0);
    let r = x.hypot(hh);
    let a1 = x.atan2(hh) - ((lt * lt + r * r - ls * ls) / (2.0 * lt * r)).clamp(-1.0, 1.0).acos(); // knee behind
    let (kx, kz) = (lt * a1.sin(), -lt * a1.cos());
    let t_hip = (-hh) * fx - x * fz;
    let t_knee = (-hh - kz) * fx - (x - kx) * fz;
    [(fz * lg.lever / 1000.0 + fy * hh).abs(), t_hip.abs(), t_knee.abs()]
}

pub struct Gait {
    pub rms: [f64; 3],
    pub peak: [f64; 3],
    pub stand: [f64; 3],
}

/// knee figures are motor torque (through the linkage)
pub fn gait(vr: &Variant, payload: f64, duty: f64) -> Gait {
    let lg = &vr.leg;
    let kr = vr.geometry.knee_ratio_stance;
    let w = mass(vr, payload).total * G;
    let hh = (lg.lt + lg.ls) * 0.78 / 1000.0;
    let stride = 0.24 * lg.lt / 200.0;
    let fpk = w * PI / (8.0 * duty);
    let (mut sq, mut pk) = ([0.0; 3], [0.0f64; 3]);
    let n = 200;
    for i in 0..n {
        let u = (i as f64 + 0.5) / n as f64;
        let fz = fpk * (PI * u).sin();
        let t = torques(stride / 2.0 - stride * u, fz, -0.15 * fz * (PI * u).cos(), 0.10 * fz, lg, hh);
        for j in 0..3 {
            sq[j] += t[j] * t[j] / n as f64;
            pk[j] = pk[j].max(t[j]);
        }
    }
    let rms = sq.map(|s| (duty * s).sqrt() * SWING);
    let st = torques(0.0, w / 4.0, 0.0, 0.0, lg, hh);
    Gait {
        rms: [rms[0], rms[1], rms[2] / kr],
        peak: [pk[0] * DYN, pk[1] * DYN, pk[2] * DYN / kr],
        stand: [st[0], st[1], st[2] / kr],
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Hop {
    pub q1: i64,
    pub h_energy: f64,
    pub h_power: f64,
    pub hop: f64,
    pub v: f64,
    pub rise: f64,
}

/// vertical hop ceiling; the take-off knee angle q1 is the best in 90..135 deg (a jump policy picks it)
pub fn hop(vr: &Variant, payload: f64) -> Hop {
    let q0 = 50.0;
    let lg = &vr.leg;
    let (th, _) = lg.stance(None);
    let mot = man(line(&vr.name).motors[2]);
    let m = mass(vr, payload).total;
    let lm = lg.lt / 1000.0;
    let z = |q: f64| 2.0 * lm * (q.to_radians() / 2.0).sin();
    let mut best: Option<Hop> = None;
    for q1 in (90..136).step_by(5) {
        let q1f = q1 as f64;
        let n = 30;
        let mut rs: Vec<f64> = (0..n).map(|i| lg.ratio(th, q0 + (q1f - q0) * (i as f64 + 0.5) / n as f64)).collect();
        rs.push(lg.ratio(th, q1f));
        if !rs.iter().all(|r| (0.8..=2.5).contains(r)) {
            continue; // past the linkage's usable stroke (toggle / singular)
        }
        let w: f64 = rs[..n].iter().map(|r| 4.0 * mot.peak * DERATE * r * ((q1f - q0) / n as f64).to_radians()).sum();
        let rise = z(q1f) - z(q0);
        let h_energy = w / (m * G) - rise;
        let v_take = 0.5 * mot.rpm * 2.0 * PI / 60.0 / lg.ratio(th, q1f) * lm * (q1f.to_radians() / 2.0).cos();
        let h_power = v_take * v_take / (2.0 * G);
        let r = Hop { q1, h_energy, h_power, hop: h_energy.min(h_power), v: v_take, rise };
        if best.map_or(true, |b| r.hop > b.hop) {
            best = Some(r);
        }
    }
    best.expect("no take-off angle inside the linkage's usable stroke")
}

#[derive(Clone, Debug)]
pub struct Row {
    pub joint: &'static str,
    pub motor: &'static str,
    pub stand: f64,
    pub rms: f64,
    pub peak_need: f64,
    pub rot: f64,
    pub stall: f64,
    pub f: f64,
    pub x_rot: f64,
    pub x_stall: f64,
    pub x_hold: f64,
    pub x_peak: f64,
}

pub fn margins(vr: &Variant, payload: f64, duty: f64) -> Vec<Row> {
    let c = line(&vr.name);
    let pl = plates(c.motors[1]);
    let th = [thermal(c.motors[0], plates(c.motors[0]).2), thermal(c.motors[1], pl.0), thermal(c.motors[2], pl.1)];
    let gt = gait(vr, payload, duty);
    ["abad", "hip", "knee"]
        .iter()
        .enumerate()
        .map(|(j, &nm)| {
            let mot = man(c.motors[j]);
            Row {
                joint: nm,
                motor: c.motors[j],
                stand: gt.stand[j],
                rms: gt.rms[j],
                peak_need: gt.peak[j],
                rot: th[j].rot,
                stall: th[j].stall,
                f: th[j].f,
                x_rot: th[j].rot / gt.rms[j],
                x_stall: th[j].stall / gt.rms[j],
                x_hold: (th[j].stall / gt.stand[j].max(1e-9)).min(99.0),
                x_peak: mot.peak / gt.peak[j],
            }
        })
        .collect()
}

/// largest payload (kg) that keeps every joint above `floor` on `key` (x_rot or x_stall), holds and peaks
pub fn payload(vr: &Variant, floor: f64, duty: f64, stall: bool) -> f64 {
    let (mut lo, mut hi) = (0.0, 80.0);
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        let ok = margins(vr, mid, duty)
            .iter()
            .all(|r| (if stall { r.x_stall } else { r.x_rot }) >= floor && r.x_hold >= 1.0 && r.x_peak >= 1.0);
        if ok {
            lo = mid
        } else {
            hi = mid
        }
    }
    lo
}

#[derive(Clone, Copy, Debug)]
pub struct Runtime {
    pub stand_w: f64,
    pub walk_w: f64,
    pub stand_h: f64,
    pub walk_h: f64,
    pub wh: f64,
}

pub fn runtime(vr: &Variant) -> Runtime {
    let c = line(&vr.name);
    let m = mass(vr, 0.0).robot;
    let elec = 20.0 + 2.0 * 3.0 + 12.0 * 1.5; // cortex, 2 nerv, 12 drivers idle [est]
    let copper = |stand: bool, duty: f64| -> f64 {
        margins(vr, 0.0, duty)
            .iter()
            .map(|r| {
                let mot = man(r.motor);
                let kt = mot.rated / (mot.ipk / 2f64.sqrt());
                let t = if stand { r.stand } else { r.rms };
                4.0 * 1.5 * mot.r * (t / kt).powi(2)
            })
            .sum()
    };
    let wh = c.pack.0 * 0.85;
    let stand = elec + copper(true, D_TROT);
    let walk = elec + copper(false, D_WALK) + 0.35 * m * G * 0.5 / 0.85; // 0.5 m/s, mechanical CoT 0.35 [est]
    Runtime { stand_w: stand, walk_w: walk, stand_h: wh / stand, walk_h: wh / walk, wh: c.pack.0 }
}

pub struct Sizing {
    pub json: Value,
    pub report: String,
}

fn hop_json(h: &Hop) -> Value {
    json!({"q1": h.q1, "h_energy": h.h_energy, "h_power": h.h_power, "hop": h.hop, "v": h.v, "rise": h.rise})
}

/// the whole line from the frozen v2 inputs in frog/out -> the sizing.json document and the printed report
pub fn run(frog: &Path) -> Sizing {
    run_variants(VARIANTS.iter().map(|v| Variant::load(frog, v)).collect())
}

/// the same, on given inputs (same keys as the v2 Python)
pub fn run_variants(variants: Vec<Variant>) -> Sizing {
    use std::fmt::Write as _;
    let mut out = Map::new();
    let mut rep = String::new();
    for vr in variants {
        let v = vr.name.as_str();
        let (g, ms, c) = (&vr.geometry, mass(&vr, 0.0), line(v));
        let rows = margins(&vr, 0.0, D_TROT);
        let (hp, hp3, rt) = (hop(&vr, 0.0), hop(&vr, 3.0), runtime(&vr));
        let pt = payload(&vr, 1.25, D_TROT, false);
        let pw = payload(&vr, 1.25, D_WALK, false);
        let pts = payload(&vr, 1.0, D_WALK, true);
        writeln!(
            rep,
            "\n== frog {v}: {}  {:.1} kg (act {:.2}, structure {:.2}, fixed {:.2})  L {:.0}/{:.0}  knee ratio {}  ab/ad lever {:.0} mm",
            c.motors.join("/"), ms.robot, ms.act, ms.structure, ms.fixed, g.lt, g.ls, g.knee_ratio_stance, g.abad_lever
        )
        .unwrap();
        writeln!(
            rep,
            "{:5} {:5} {:>6} {:>8} {:>6} {:>6} {:>6} {:>6} {:>6} {:>8} {:>6}",
            "joint", "motor", "stand", "trotRMS", "rot", "stall", "xrot", "xstall", "xhold", "pk need", "xpeak"
        )
        .unwrap();
        for r in &rows {
            writeln!(
                rep,
                "{:5} {:5} {:6.2} {:8.2} {:6.2} {:6.2} {:6.2} {:6.2} {:6.2} {:8.2} {:6.2}",
                r.joint, r.motor, r.stand, r.rms, r.rot, r.stall, r.x_rot, r.x_stall, r.x_hold, r.peak_need, r.x_peak
            )
            .unwrap();
        }
        writeln!(rep, "payload (trot, x1.25 rotating): {pt:.1} kg   walk x1.25: {pw:.1} kg   walk vs stall x1.0: {pts:.1} kg").unwrap();
        writeln!(
            rep,
            "hop (take-off knee {} deg): energy {:.0} cm, power {:.0} cm -> {:.0} cm (take-off {:.2} m/s);  with 3 kg: {:.0} cm",
            hp.q1, hp.h_energy * 100.0, hp.h_power * 100.0, hp.hop * 100.0, hp.v, hp3.hop * 100.0
        )
        .unwrap();
        writeln!(
            rep,
            "runtime [est]: standing {:.0} W -> {:.1} h, walking 0.5 m/s {:.0} W -> {:.1} h  ({:.0} Wh)",
            rt.stand_w, rt.stand_h, rt.walk_w, rt.walk_h, rt.wh
        )
        .unwrap();
        let rows_json: Vec<Value> = rows
            .iter()
            .map(|r| {
                json!({"joint": r.joint, "motor": r.motor, "stand": r.stand, "rms": r.rms, "peak_need": r.peak_need,
                       "rot": r.rot, "stall": r.stall, "f": r.f, "x_rot": r.x_rot, "x_stall": r.x_stall,
                       "x_hold": r.x_hold, "x_peak": r.x_peak})
            })
            .collect();
        out.insert(
            v.to_string(),
            json!({
                "motors": c.motors,
                "mass": {"act": ms.act, "struct": ms.structure, "fixed": ms.fixed, "robot": ms.robot, "total": ms.total},
                "rows": rows_json,
                "payload_trot": pt, "payload_walk": pw, "payload_walk_stall": pts,
                "hop": hop_json(&hp), "hop_3kg": hop_json(&hp3),
                "runtime": {"stand_w": rt.stand_w, "walk_w": rt.walk_w, "stand_h": rt.stand_h, "walk_h": rt.walk_h, "wh": rt.wh},
                "geometry": vr.geometry_raw,
                "motors_list": 4 * c.motors.iter().map(|m| list_usd(m)).sum::<u32>(),
                "motors_landed": 4 * c.motors.iter().map(|m| landed_usd(m)).sum::<u32>(),
            }),
        );
    }
    Sizing { json: Value::Object(out), report: rep }
}
