//! frog knee four-bar strength report; `--write` regenerates frog/out/linkage.json
fn main() {
    let f = frog_sim::frog_dir();
    let l = frog_sim::linkage::run(&f);
    print!("{}", l.report);
    if frog_sim::write_flag() {
        std::fs::write(f.join("out").join("linkage.json"), frog_sim::to_json(&l.json)).unwrap();
    }
}
