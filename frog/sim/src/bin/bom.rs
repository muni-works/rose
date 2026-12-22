//! frog costed BOM + margins, from frog/out/sizing.json; `--write` regenerates frog/BOM.csv and frog/out/bom.json
fn main() {
    let f = frog_sim::frog_dir();
    let sz = frog_sim::sizing::read_json(&f.join("out").join("sizing.json"));
    let b = frog_sim::bom::run(&sz);
    print!("{}", b.report);
    if frog_sim::write_flag() {
        std::fs::write(f.join("BOM.csv"), &b.csv).unwrap();
        std::fs::write(f.join("out").join("bom.json"), frog_sim::to_json(&b.json)).unwrap();
    }
}
