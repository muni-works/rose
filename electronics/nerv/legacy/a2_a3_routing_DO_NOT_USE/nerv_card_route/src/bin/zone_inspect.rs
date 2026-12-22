use std::fs;
fn find_end(b: &[u8], s: usize) -> usize {
    let mut d = 0i32; let mut q = false; let mut j = s;
    while j < b.len() {
        match b[j] { b'"' => q = !q, b'(' if !q => d += 1, b')' if !q => { d -= 1; if d == 0 { return j+1; } } _ => {} }
        j += 1;
    }
    b.len()
}
fn get_val<'a>(blk: &'a str, key: &str) -> Option<&'a str> {
    let idx = blk.find(key)?;
    let rest = &blk[idx + key.len()..];
    Some(&rest[..rest.find(')')?])
}
fn main() {
    let text = fs::read_to_string("<rose>/electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap();
    let bytes = text.as_bytes();
    let mut i = 0;
    println!("=== TOP-RIGHT (X >= 65, Y <= 15) ===");
    while i < bytes.len() {
        if bytes[i] == b'(' && text[i..].starts_with("(footprint ") {
            let end = find_end(bytes, i);
            let blk = &text[i..end];
            if blk.contains("NERV_SILK") { i = end; continue; }
            let layer = get_val(blk, "(layer ").unwrap_or("?").trim_matches('"');
            let at = get_val(blk, "(at ").unwrap_or("");
            let xy: Vec<f64> = at.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            let mut r = String::new();
            let mut val = String::new();
            for l in blk.lines() {
                let lt = l.trim();
                if lt.starts_with("(property \"Reference\" \"") { let s = &lt[23..]; if let Some(q) = s.find('"') { r = s[..q].to_string(); } }
                if lt.starts_with("(property \"Value\" \"") { let s = &lt[19..]; if let Some(q) = s.find('"') { val = s[..q].to_string(); } }
            }
            if xy.len() >= 2 && xy[0] >= 65.0 && xy[1] <= 15.0 {
                println!("  {:6} {:4} at ({:5.2}, {:5.2}) rot={:5.1}  val={}", r, layer, xy[0], xy[1], xy.get(2).copied().unwrap_or(0.0), val);
            }
            i = end; continue;
        }
        i += 1;
    }
}
