//! frog pro walk sim: `cargo run --release` -> frog/sim/out/{frog-pro.xml, traj.json}
fn main() {
    let w = frog_sim::walk::run();
    let out = frog_sim::frog_dir().join("sim").join("out");
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(out.join("frog-pro.xml"), &w.xml).unwrap();
    std::fs::write(out.join("traj.json"), &w.traj).unwrap();
    println!("{}", w.summary);
}
