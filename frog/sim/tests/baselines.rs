//! The Rust ports against the frozen v2 outputs the deleted Python wrote (frog/out/*.json, frog/BOM.csv,
//! frog/sim/out/*). A port matches when every number agrees to a relative 1e-9 (float summation order is the
//! only expected difference) and every string matches exactly.
use frog_sim::{anim, bom, frog_dir, leg::Leg, linkage, sizing, walk};
use serde_json::Value;

fn read(rel: &str) -> String {
    let p = frog_dir().join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn json(rel: &str) -> Value {
    serde_json::from_str(&read(rel)).unwrap()
}

/// structural compare; numbers to |a - b| <= atol + rtol |b|
fn close(path: &str, a: &Value, b: &Value, rtol: f64, atol: f64, errs: &mut Vec<String>) {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            if (x - y).abs() > atol + rtol * y.abs() {
                errs.push(format!("{path}: got {x}, baseline {y}"));
            }
        }
        (Value::Object(x), Value::Object(y)) => {
            let (mut kx, mut ky): (Vec<_>, Vec<_>) = (x.keys().collect(), y.keys().collect());
            kx.sort();
            ky.sort();
            if kx != ky {
                errs.push(format!("{path}: keys {kx:?} vs baseline {ky:?}"));
                return;
            }
            for (k, v) in y {
                close(&format!("{path}.{k}"), &x[k], v, rtol, atol, errs);
            }
        }
        (Value::Array(x), Value::Array(y)) => {
            if x.len() != y.len() {
                errs.push(format!("{path}: len {} vs baseline {}", x.len(), y.len()));
                return;
            }
            for (i, (p, q)) in x.iter().zip(y).enumerate() {
                close(&format!("{path}[{i}]"), p, q, rtol, atol, errs);
            }
        }
        _ if a == b => {}
        _ => errs.push(format!("{path}: got {a}, baseline {b}")),
    }
}

fn assert_close(a: &Value, b: &Value, rtol: f64, atol: f64) {
    let mut errs = Vec::new();
    close("$", a, b, rtol, atol, &mut errs);
    assert!(errs.is_empty(), "{} mismatches, first 20:\n{}", errs.len(), errs[..errs.len().min(20)].join("\n"));
}

#[test]
fn leg_matches_geometry() {
    for v in sizing::VARIANTS {
        let g: frog_sim::leg::Geometry = serde_json::from_value(json(&format!("out/{v}/geometry.json"))).unwrap();
        let lg = Leg::from_geometry(&g);
        // geometry.json rounds lengths to 0.1 mm
        assert!((lg.y_ab - g.y_ab).abs() <= 0.05, "{v} y_ab {} vs {}", lg.y_ab, g.y_ab);
        assert!((lg.c - g.leg_plane).abs() <= 0.05, "{v} leg plane {} vs {}", lg.c, g.leg_plane);
        assert!((lg.lever - g.abad_lever).abs() <= 0.05, "{v} ab/ad lever {} vs {}", lg.lever, g.abad_lever);
        // frog.py rounded this to 0.01 at its CAD stance pose (thigh_deg / knee_deg, themselves rounded)
        let (th, kq) = lg.stance(None);
        let r = lg.ratio(th, kq);
        assert!((r - g.knee_ratio_stance).abs() < 0.01, "{v} knee ratio at stance {r} vs {}", g.knee_ratio_stance);
    }
}

/// the v2 inputs sizing.json was generated from: geometry.json as committed, and the structure mass it
/// recorded. frog.py was re-run after sizing.py (dcc0619, saddle), so the committed mass.json is newer than
/// sizing.json by +0.03..0.05 kg per variant; the baseline is checked against the mass it was made with.
fn baseline_variants() -> Vec<sizing::Variant> {
    let sz = json("out/sizing.json");
    sizing::VARIANTS
        .iter()
        .map(|v| {
            let mut vr = sizing::Variant::load(&frog_dir(), v);
            vr.structure = vec![sz[v]["mass"]["struct"].as_f64().unwrap()];
            vr
        })
        .collect()
}

#[test]
fn sizing_matches_v2() {
    let s = sizing::run_variants(baseline_variants());
    assert_close(&s.json, &json("out/sizing.json"), 1e-9, 1e-12);
}

#[test]
fn linkage_matches_v2() {
    let l = linkage::run(&frog_dir());
    assert_close(&l.json, &json("out/linkage.json"), 1e-9, 1e-12);
}

#[test]
fn bom_matches_v2() {
    let b = bom::run(&json("out/sizing.json"));
    assert_close(&b.json, &json("out/bom.json"), 1e-12, 0.0);
    assert_eq!(b.csv, read("BOM.csv"));
}

#[test]
fn bom_from_ported_sizing_matches_v2() {
    let s = sizing::run_variants(baseline_variants());
    let b = bom::run(&s.json);
    assert_close(&b.json, &json("out/bom.json"), 1e-9, 0.0);
    assert_eq!(b.csv, read("BOM.csv"));
}

#[test]
fn anim_matches_v2() {
    // frog/out/pro/frog-pro.loon (+ STLs) is a gitignored v2 output: the loon half runs only where it exists
    let static_loon = std::fs::read_to_string(frog_dir().join("out/pro/frog-pro.loon")).ok();
    let a = anim::run(static_loon.as_deref(), &json("out/pro/geometry.json"), &json("sim/out/traj.json"));
    assert_close(&a.timeline, &json("sim/out/timeline.json"), 0.0, 0.0);
    let Some(loon) = a.loon else {
        eprintln!("skip: frog/out/pro/frog-pro.loon not present (gitignored v2 output); timeline checked only");
        return;
    };
    let base = read("sim/out/frog-pro-anim.loon");
    // The local static loon was regenerated after the baseline was made (nerv remodelled), so its mesh and
    // material lists differ. Compare every line that names only meshes and materials both have, byte for
    // byte (line 1, the generator comment, is skipped), and require the shared set to be most of the model.
    let (got, base) = (loon.lines().skip(1).collect::<Vec<_>>(), base.lines().skip(1).collect::<Vec<_>>());
    let names = |ls: &[&str]| -> std::collections::HashSet<String> {
        ls.iter()
            .filter(|l| l.trim_start().starts_with("[part \"") || l.starts_with("[material \""))
            .filter_map(|l| l.split('"').nth(1).map(str::to_string))
            .collect()
    };
    let (ng, nb) = (names(&got), names(&base));
    let only: Vec<&String> = ng.symmetric_difference(&nb).collect();
    let keep = |l: &&&str| !only.iter().any(|n| l.contains(&format!("\"{n}\"")) || l.contains(&format!("\"{n}_i\"")) || l.contains(&format!("\"fix_{n}\"")));
    let (g2, b2): (Vec<&&str>, Vec<&&str>) = (got.iter().filter(keep).collect(), base.iter().filter(keep).collect());
    assert!(b2.len() * 10 >= base.len() * 9, "only {} of {} baseline lines comparable", b2.len(), base.len());
    assert_eq!(g2, b2);
}

#[test]
fn walk_reproduces_v2_trajectory() {
    let w = walk::run();
    let got: Value = serde_json::from_str(&w.traj).unwrap();
    let base = json("sim/out/traj.json");
    for k in ["fps", "joints", "stance", "peak_tau", "tau_lim"] {
        assert_close(&got[k], &base[k], 0.0, 0.0);
    }
    // frames are written at 5 decimals; allow a few ulps of that for solver reordering across phyz revs
    assert_close(&got["frames"], &base["frames"], 0.0, 1e-4);
}
