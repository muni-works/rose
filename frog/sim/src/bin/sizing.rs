//! frog line sizing report; `--write` regenerates frog/out/sizing.json
fn main() {
    let f = frog_sim::frog_dir();
    let s = frog_sim::sizing::run(&f);
    print!("{}", s.report);
    if frog_sim::write_flag() {
        std::fs::write(f.join("out").join("sizing.json"), frog_sim::to_json(&s.json)).unwrap();
    }
}
