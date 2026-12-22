//! frog pro jointed .loon + vcad timeline from frog/sim/out/traj.json (run the walk sim first);
//! `--write` regenerates frog/sim/out/timeline.json, and frog-pro-anim.loon when the gitignored v2 static
//! frog/out/pro/frog-pro.loon (and its STLs) are present locally
fn main() {
    let f = frog_sim::frog_dir();
    let static_loon = std::fs::read_to_string(f.join("out").join("pro").join("frog-pro.loon")).ok();
    let geo = frog_sim::sizing::read_json(&f.join("out").join("pro").join("geometry.json"));
    let traj = frog_sim::sizing::read_json(&f.join("sim").join("out").join("traj.json"));
    let a = frog_sim::anim::run(static_loon.as_deref(), &geo, &traj);
    println!("{}", a.summary);
    if a.loon.is_none() {
        eprintln!("frog/out/pro/frog-pro.loon missing (gitignored v2 output): timeline only");
    }
    if frog_sim::write_flag() {
        let out = f.join("sim").join("out");
        if let Some(l) = &a.loon {
            std::fs::write(out.join("frog-pro-anim.loon"), l).unwrap();
        }
        std::fs::write(out.join("timeline.json"), serde_json::to_string(&a.timeline).unwrap()).unwrap();
    }
}
