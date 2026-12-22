use std::fs;

fn main() {
    let text = fs::read_to_string("<rose>/electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap();
    let bytes = text.as_bytes();
    let mut i = 0;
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
    println!("=== Near F1 (X 34..52, Y 12..30) ===");
    let mut near_j6 = Vec::new();
    while i < bytes.len() {
        if bytes[i] == b'(' && text[i..].starts_with("(footprint ") {
            let end = find_end(bytes, i);
            let blk = &text[i..end];
            let layer = get_val(blk, "(layer ").unwrap_or("?").trim_matches('"');
            let at = get_val(blk, "(at ").unwrap_or("");
            let xy: Vec<f64> = at.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            let mut r = String::new();
            for l in blk.lines() {
                let lt = l.trim();
                if lt.starts_with("(property \"Reference\" \"") {
                    let s = &lt[23..];
                    if let Some(q) = s.find('"') { r = s[..q].to_string(); }
                }
            }
            if xy.len() >= 2 {
                if xy[0] >= 34.0 && xy[0] <= 52.0 && xy[1] >= 12.0 && xy[1] <= 32.0 {
                    println!("  {:6} {:5} ({:.2}, {:.2})", r, layer, xy[0], xy[1]);
                }
                if xy[0] >= 65.0 && xy[0] <= 78.0 && xy[1] >= 0.0 && xy[1] <= 12.0 {
                    near_j6.push(format!("  {:6} {:5} ({:.2}, {:.2})", r, layer, xy[0], xy[1]));
                }
            }
            i = end;
            continue;
        }
        i += 1;
    }
    println!("=== Near J6 (X 65..78, Y 0..12) ===");
    for s in near_j6 { println!("{}", s); }
}
