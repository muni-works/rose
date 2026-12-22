//! frog knee four-bar strength, per variant: pushrod force at the knee motor's peak torque over the usable
//! stroke, pins, rod net section / bearing / buckling, and where the hard stops go. [model] + [est] allowables.
//! Ported 1:1 from the deleted `frog/linkage.py`; the frozen `frog/out/linkage.json` is its test baseline.
//! Materials: plates 5052-H32 (yield 193 MPa [est]); pins hardened dowels / shoulder bolts (shear allow 250 MPa
//! [est]); tube pushrod with female rod ends (leg::rod). Design force = peak torque x 2 (impact) at the worst
//! lever in the stroke.
use crate::sizing::{Variant, VARIANTS};
use serde_json::{json, Map, Value};
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::path::Path;

/// [manual] peak N.m
fn peak(m: &str) -> f64 {
    match m {
        "rs02" => 17.0,
        "rs06" => 36.0,
        "rs03" => 60.0,
        "rs04" => 120.0,
        _ => panic!("unknown motor {m}"),
    }
}

const SY: f64 = 193.0;
const TAU: f64 = 250.0;
const IMPACT: f64 = 2.0;
const PIN_SY: f64 = 1080.0; // ISO 7379 12.9 shoulder bolt yield [est]

/// [est] PTFE-lined female rod end static radial, POS class, by pin diameter; check the datasheet
fn re_static(pin: f64) -> f64 {
    match pin as u32 {
        6 => 9000.0,
        8 => 15000.0,
        10 => 25000.0,
        _ => panic!("no rod-end rating for pin {pin}"),
    }
}

pub struct Linkage {
    pub json: Value,
    pub report: String,
}

pub fn run(frog: &Path) -> Linkage {
    let mut res = Map::new();
    let mut rep = String::new();
    for v in VARIANTS {
        let vr = Variant::load(frog, v);
        let (lg, g) = (&vr.leg, &vr.geometry);
        let (th, _) = lg.stance(None);
        let t = peak(&g.mot);
        // (knee deg, ratio, motor axis to the rod line mm, rod force N)
        let mut rows: Vec<(i64, f64, f64, f64)> = Vec::new();
        for q in (30..146).step_by(2) {
            let qf = q as f64;
            let p1 = lg.crank(th, qf);
            let (_, _, p2, _) = lg.pose(th, qf);
            let r = lg.ratio(th, qf);
            if !(0.8..=2.5).contains(&r) {
                continue;
            }
            let (dx, dz) = (p2.0 - p1.0, p2.1 - p1.1);
            let d = (p1.0 * dz - p1.1 * dx).abs() / dx.hypot(dz);
            if !d.is_finite() {
                continue;
            }
            rows.push((q, r, d, t / (d / 1000.0)));
        }
        let (q_lo, q_hi) = (rows[0].0, rows[rows.len() - 1].0);
        // firmware torque cap near the stops: where the rod's lever d is under half the crank radius, the knee
        // motor's torque limit falls with d so the rod force never exceeds peak / (0.5 CR). Design force = that x IMPACT.
        let dmin = 0.5 * lg.cr;
        let capped: Vec<i64> = rows.iter().filter(|x| x.2 < dmin).map(|x| x.0).collect();
        let fmax = t / (dmin / 1000.0) * IMPACT;
        let rd = lg.rod;
        let (d_o, tw, mat) = rd.tube;
        let tw = tw.unwrap_or(d_o / 2.0); // solid rod
        let (es, sy_t) = if mat.contains("4130") { (200e3, 460.0) } else { (69e3, 240.0) };
        let i = PI / 64.0 * (d_o.powi(4) - (d_o - 2.0 * tw).powi(4));
        let lr = lg.rod_len;
        let euler = PI * PI * es * i / (lr * lr);
        let tube_y = PI / 4.0 * (d_o * d_o - (d_o - 2.0 * tw).powi(2)) * sy_t;
        let (d, tk) = (rd.pin, rd.lay as f64 * 3.2);
        let bearing = d * tk * SY * 1.5;
        let shear = PI * d * d / 4.0 * TAU; // single shear: cantilevered shoulder bolt
        let arm = rd.ball / 2.0 + 0.5; // load at the ball centre, from the plate face
        let bend = PIN_SY * PI * d.powi(3) / 32.0 / arm; // force that yields the pin in bending
        let stops = (q_lo + 4, q_hi - 4);
        let sf = [
            ("buckling", euler / fmax),
            ("rod_yield", tube_y / fmax),
            ("rod_end_static", re_static(rd.pin) / fmax),
            ("pin_shear", shear / fmax),
            ("pin_bending", bend / fmax),
            ("plate_bearing", bearing / fmax),
        ];
        let mut sfm = Map::new();
        for (k, x) in sf {
            sfm.insert(k.into(), json!(x));
        }
        res.insert(
            v.into(),
            json!({
                "stroke": [q_lo, q_hi],
                "torque_cap_where_lever_below_mm": dmin,
                "capped_knee_deg": capped,
                "rod_len": lr,
                "F_rod_design": fmax,
                "rod": {"tube": [rd.tube.0, rd.tube.1, rd.tube.2], "pin": rd.pin, "rod_end": rd.rod_end,
                        "eye": rd.eye, "ball": rd.ball, "lay": rd.lay, "axle": rd.axle},
                "sf": sfm,
            }),
        );
        writeln!(rep, "{v}: knee {} peak {t} N.m; usable stroke {q_lo}-{q_hi} deg (ratio 0.8-2.5); hard stops at {} and {} deg", g.mot, stops.0, stops.1).unwrap();
        writeln!(rep, "   pushrod {mat}, OD {d_o}, {lr:.0} mm pin to pin, {}, pin {d} mm, crank/shin {} x 3.2 mm", rd.rod_end, rd.lay).unwrap();
        let cl = capped.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ");
        writeln!(rep, "   torque cap where the lever < {dmin:.1} mm: knee {} deg", if cl.is_empty() { "none".into() } else { cl }).unwrap();
        let sfs = sf.iter().map(|(k, x)| format!("{k} {x:.2}")).collect::<Vec<_>>().join("  ");
        writeln!(rep, "   design force {fmax:.0} N (peak / 0.5 CR x {IMPACT})   SF {sfs}").unwrap();
    }
    Linkage { json: Value::Object(res), report: rep }
}
