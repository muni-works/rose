use std::fs;
fn main() {
    let s = fs::read_to_string("/tmp/nerv_eco/src/bin/conn_audit.rs").unwrap();
    for (i, line) in s.lines().enumerate() {
        if line.contains("H1") || line.contains("2.75") || line.contains("MOUNTING") {
            println!("{}: {}", i+1, line);
        }
    }
}
