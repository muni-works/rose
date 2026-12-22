//! frog pro jointed .loon (the v2 CAD meshes, grouped per link) + vcad timeline from the phyz trajectory.
//! Ported 1:1 from the deleted `frog/sim/make_anim.py`; the frozen `frog/sim/out/frog-pro-anim.loon` and
//! `timeline.json` are its baselines. Inputs: the frozen static `frog/out/pro/frog-pro.loon` (mesh list,
//! materials, cortex head), `frog/out/pro/geometry.json`, and `out/traj.json` from the walk sim.
//! The base floats through a prismatic x/y/z + yaw/pitch/roll chain; joint states are degrees (mm for
//! sliders) measured from the CAD stance.
use serde_json::{json, Map, Value};

const ABAD: [&str; 9] = ["yoke-f1", "yoke-f2", "yoke-base", "yoke-brackets", "rs06-hip", "rs06-knee", "cap-hip", "cap-hip-ring", "cap-knee"];
const THIGH: [&str; 9] = ["thigh-outer", "thigh-inner", "spacers", "knee-axle", "thigh-cover", "pushrod", "rod-ends", "pins", "knee-crank"];
const SHIN: [&str; 2] = ["shin", "paw"];
const LEGS: [(&str, f64, f64); 4] = [("fl", 1.0, 1.0), ("fr", 1.0, -1.0), ("rl", -1.0, 1.0), ("rr", -1.0, -1.0)];

pub struct Anim {
    /// None when the static frog-pro.loon is missing (it and the STLs are gitignored v2 outputs)
    pub loon: Option<String>,
    pub timeline: Value,
    pub summary: String,
}

struct Geo {
    hx: f64,
    yab: f64,
    yc: f64,
    hz: f64,
    kx: f64,
    kz: f64,
}

fn link_of(fn_: &str) -> (&'static str, Option<String>) {
    let stem_tag = &fn_[..fn_.len() - 4];
    let (stem, tag) = stem_tag.rsplit_once('_').unwrap_or_else(|| panic!("no link tag in {fn_}"));
    if tag == "body" || stem == "rs03-abad" {
        return ("body", None);
    }
    for (nm, s) in [("abad", &ABAD[..]), ("thigh", &THIGH[..]), ("shin", &SHIN[..])] {
        if s.contains(&stem) {
            return (nm, Some(tag.to_string()));
        }
    }
    panic!("unknown mesh {fn_}")
}

fn pivot(g: &Geo, link: &str, tag: Option<&str>) -> [f64; 3] {
    if link == "body" {
        return [0.0, 0.0, g.hz];
    }
    let (_, xs, ys) = *LEGS.iter().find(|l| Some(l.0) == tag).unwrap();
    match link {
        "abad" => [xs * g.hx, ys * g.yab, g.hz],
        "thigh" => [xs * g.hx, ys * g.yc, g.hz],
        _ => [xs * g.hx + g.kx, ys * g.yc, g.hz + g.kz],
    }
}

fn f3(v: [f64; 3]) -> String {
    format!("{:.3} {:.3} {:.3}", v[0], v[1], v[2])
}

/// Python's round(x, n): the double nearest the correctly rounded decimal
fn round_n(x: f64, n: usize) -> f64 {
    format!("{x:.n$}").parse().unwrap()
}

/// static_loon: frog-pro.loon text (None: build only the timeline); geometry: pro geometry.json; traj: walk-sim traj.json
pub fn run(static_loon: Option<&str>, geometry: &Value, traj: &Value) -> Anim {
    let gf = |k: &str| geometry[k].as_f64().unwrap();
    let st: Vec<f64> = traj["stance"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    let (th0, l) = (st[1], gf("LT"));
    let g = Geo { hx: gf("hip_x"), yab: gf("y_ab"), yc: gf("leg_plane"), hz: gf("hip_z"), kx: l * th0.sin(), kz: -l * th0.cos() };
    let have_loon = static_loon.is_some();
    let static_loon = static_loon.unwrap_or("");

    // materials + cortex head from the static loon
    let lines: Vec<&str> = static_loon.lines().collect();
    let mut mats: Vec<String> = lines.iter().filter(|l| l.starts_with("[material")).map(|l| l.to_string()).collect();
    let uses: Vec<String> = lines.iter().filter(|l| l.starts_with("[use")).map(|l| l.to_string()).collect();
    let (mut meshes, mut cortex) = (Vec::new(), Vec::new());
    for l in &lines {
        let q: Vec<&str> = l.split('"').collect();
        if l.starts_with("[root [import-mesh-scaled") {
            let f = q[1];
            meshes.push((f.rsplit('/').next().unwrap().to_string(), q[q.len() - 2].to_string()));
        } else if l.starts_with("[root [translate") {
            let expr = l["[root ".len()..].rsplit_once(" \"").unwrap().0;
            cortex.push((expr.to_string(), q[q.len() - 2].to_string()));
        }
    }

    let (mut parts, mut inst, mut joints) = (Vec::<String>::new(), Vec::<String>::new(), Vec::<String>::new());
    let anchor = |n: &str, parts: &mut Vec<String>, inst: &mut Vec<String>| {
        parts.push(format!("[part \"L_{n}\" [translate -0.05 -0.05 -0.05 [cube 0.1 0.1 0.1]] \"satin_black\"]"));
        inst.push(format!("[instance \"L_{n}_i\" \"L_{n}\" 0.0 0.0 0.0]"));
    };
    for n in ["world", "bx", "by", "bz", "byaw", "bpitch", "body"] {
        anchor(n, &mut parts, &mut inst);
    }
    for (tag, _, _) in LEGS {
        for ln in ["abad", "thigh", "shin"] {
            anchor(&format!("{ln}_{tag}"), &mut parts, &mut inst);
        }
    }
    // floating base
    joints.push(format!("[prismatic-joint \"base_x\" 1.0 0.0 0.0 -9000.0 9000.0 \"L_world_i\" 0.0 0.0 {:.3} \"L_bx_i\" 0.0 0.0 0.0]", g.hz));
    joints.push("[prismatic-joint \"base_y\" 0.0 1.0 0.0 -9000.0 9000.0 \"L_bx_i\" 0.0 0.0 0.0 \"L_by_i\" 0.0 0.0 0.0]".into());
    joints.push("[prismatic-joint \"base_z\" 0.0 0.0 1.0 -9000.0 9000.0 \"L_by_i\" 0.0 0.0 0.0 \"L_bz_i\" 0.0 0.0 0.0]".into());
    joints.push("[revolute-joint \"base_yaw\" 0.0 0.0 1.0 -360.0 360.0 \"L_bz_i\" 0.0 0.0 0.0 \"L_byaw_i\" 0.0 0.0 0.0]".into());
    joints.push("[revolute-joint \"base_pitch\" 0.0 1.0 0.0 -360.0 360.0 \"L_byaw_i\" 0.0 0.0 0.0 \"L_bpitch_i\" 0.0 0.0 0.0]".into());
    joints.push("[revolute-joint \"base_roll\" 1.0 0.0 0.0 -360.0 360.0 \"L_bpitch_i\" 0.0 0.0 0.0 \"L_body_i\" 0.0 0.0 0.0]".into());
    for (tag, xs, ys) in LEGS {
        joints.push(format!(
            "[revolute-joint \"abad_{tag}\" {ys:.1} 0.0 0.0 -360.0 360.0 \"L_body_i\" {} \"L_abad_{tag}_i\" 0.0 0.0 0.0]",
            f3([xs * g.hx, ys * g.yab, 0.0])
        ));
        joints.push(format!(
            "[revolute-joint \"hip_{tag}\" 0.0 -1.0 0.0 -360.0 360.0 \"L_abad_{tag}_i\" {} \"L_thigh_{tag}_i\" 0.0 0.0 0.0]",
            f3([0.0, ys * (g.yc - g.yab), 0.0])
        ));
        joints.push(format!(
            "[revolute-joint \"knee_{tag}\" 0.0 -1.0 0.0 -360.0 360.0 \"L_thigh_{tag}_i\" {} \"L_shin_{tag}_i\" 0.0 0.0 0.0]",
            f3([g.kx, 0.0, g.kz])
        ));
    }
    for (fn_, mat) in &meshes {
        let (link, tag) = link_of(fn_);
        let p = pivot(&g, link, tag.as_deref());
        let n = &fn_[..fn_.len() - 4];
        parts.push(format!(
            "[part \"{n}\" [translate {} [import-mesh-scaled 0.001 0.001 0.001 \"../../out/pro/stl/{fn_}\"]] \"{mat}\"]",
            f3([-p[0], -p[1], -p[2]])
        ));
        inst.push(format!("[instance \"{n}_i\" \"{n}\" 0.0 0.0 0.0]"));
        let lk = match &tag {
            None => "body".to_string(),
            Some(t) => format!("{link}_{t}"),
        };
        joints.push(format!("[fixed-joint \"fix_{n}\" \"L_{lk}_i\" 0.0 0.0 0.0 \"{n}_i\" 0.0 0.0 0.0]"));
    }
    for (i, (expr, mat)) in cortex.iter().enumerate() {
        let n = format!("cortex_{i}");
        parts.push(format!("[part \"{n}\" [translate 0.000 0.000 {:.3} {expr}] \"{mat}\"]", -g.hz));
        inst.push(format!("[instance \"{n}_i\" \"{n}\" 0.0 0.0 0.0]"));
        joints.push(format!("[fixed-joint \"fix_{n}\" \"L_body_i\" 0.0 0.0 0.0 \"{n}_i\" 0.0 0.0 0.0]"));
    }
    // the floor at paw level: the studio backdrop would sit under the un-posed part bounds instead
    mats.push("[material \"floor\" 0.86 0.86 0.85 0.0 0.8]".into());
    parts.push("[part \"floor\" [translate -550.0 -420.0 -6.0 [cube 1500.0 840.0 6.0]] \"floor\"]".into());
    inst.push("[instance \"floor_i\" \"floor\" 0.0 0.0 0.0]".into());
    joints.push("[fixed-joint \"fix_floor\" \"L_world_i\" 0.0 0.0 0.0 \"floor_i\" 0.0 0.0 0.0]".into());
    let head: Vec<String> = mats.into_iter().chain(uses).collect();
    let body = format!(
        "{}\n[assembly\n #[{}]\n #[{}]\n #[{}]\n \"L_world_i\"]\n",
        head.join("\n"),
        parts.join("\n   "),
        inst.join("\n   "),
        joints.join("\n   ")
    );
    let loon = format!(";; frog pro, jointed for animation -- generated by frog/sim (make-anim) from the CAD meshes. mm, x fore, z up.\n{body}");

    // timeline
    let fr = traj["frames"].as_array().unwrap();
    let names: Vec<String> = traj["joints"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
    let mut order: Vec<String> = ["base_x", "base_y", "base_z", "base_yaw", "base_pitch", "base_roll"].iter().map(|s| s.to_string()).collect();
    order.extend(names.iter().cloned());
    let mut tracks: Map<String, Value> = order.iter().map(|n| (n.clone(), json!([]))).collect();
    let mut push = |n: &str, t: f64, v: f64| {
        tracks[n].as_array_mut().unwrap().push(json!({"t": round_n(t, 4), "value": round_n(v, 3)}));
    };
    for f in fr {
        let t = f["t"].as_f64().unwrap();
        let p: Vec<f64> = f["pos"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        let a: Vec<f64> = f["ypr"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        push("base_x", t, p[0] * 1000.0);
        push("base_y", t, p[1] * 1000.0);
        push("base_z", t, p[2] * 1000.0 - g.hz);
        push("base_yaw", t, a[0].to_degrees());
        push("base_pitch", t, a[1].to_degrees());
        push("base_roll", t, a[2].to_degrees());
        let q = f["q"].as_array().unwrap();
        for (i, n) in names.iter().enumerate() {
            push(n, t, (q[i].as_f64().unwrap() - st[i % 3]).to_degrees());
        }
    }
    let last_t = fr[fr.len() - 1]["t"].as_f64().unwrap();
    let tracks: Vec<Value> = order.iter().map(|n| json!({"joint": n, "keys": tracks[n]})).collect();
    let timeline = json!({"durationS": round_n(last_t, 4), "fps": 30, "tracks": tracks});
    let summary = format!("{} parts; {} joints; {} frames", parts.len(), joints.len(), fr.len());
    Anim { loon: have_loon.then_some(loon), timeline, summary }
}
