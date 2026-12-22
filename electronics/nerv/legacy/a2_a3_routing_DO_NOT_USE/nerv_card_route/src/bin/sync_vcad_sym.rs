use std::fs;
fn find_end(b: &[u8], s: usize) -> usize {
    let mut d = 0i32; let mut q = false; let mut j = s;
    while j < b.len() {
        match b[j] { b'"' => q = !q, b'(' if !q => d += 1, b')' if !q => { d -= 1; if d == 0 { return j+1; } } _ => {} }
        j += 1;
    }
    b.len()
}
fn main() {
    let sch = fs::read_to_string("<rose>/electronics/nerv/nerv.kicad_sch").unwrap();
    let idx = sch.find("(lib_symbols").expect("lib_symbols");
    let end = find_end(sch.as_bytes(), idx);
    let blk = &sch[idx + "(lib_symbols".len() .. end - 1];
    // Strip "vcad:" prefix from top-level symbol names inside vcad.kicad_sym
    let mut out = String::from("(kicad_symbol_lib\n\t(version 20231120)\n\t(generator \"vcad\")\n");
    let b = blk.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'(' && blk[i..].starts_with("(symbol \"vcad:") {
            let se = find_end(b, i);
            let sym = &blk[i..se];
            out.push_str("\t");
            out.push_str(&sym.replacen("(symbol \"vcad:", "(symbol \"", 1));
            out.push('\n');
            i = se; continue;
        }
        i += 1;
    }
    out.push_str(")\n");
    fs::write("<rose>/electronics/nerv/vcad.kicad_sym", out).unwrap();
    println!("Synced electronics/nerv/vcad.kicad_sym");
}
