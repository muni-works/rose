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
    let text = fs::read_to_string("/tmp/nerv_card_fin.bak.kicad_pcb").unwrap();
    let bytes = text.as_bytes();
    let mut i = 0;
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
                if lt.starts_with("(property \"Reference\" \"") { let s = &lt[23..]; if let Some(q) = s.find('"') { r = s[..q].to_string(); } }
            }
            if xy.len() >= 2 {
                let (fx, fy, fa) = (xy[0], xy[1], xy.get(2).copied().unwrap_or(0.0));
                let rad = (-fa).to_radians();
                let bb = blk.as_bytes();
                let mut p = 0;
                while p < bb.len() {
                    if bb[p] == b'(' && blk[p..].starts_with("(pad ") {
                        let pe = find_end(bb, p);
                        let pblk = &blk[p..pe];
                        if let Some(ns) = get_val(pblk, "(net ") {
                            if ns.contains("_SH\"") {
                                let pat = get_val(pblk, "(at ").unwrap_or("");
                                let pxy: Vec<f64> = pat.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                                if pxy.len() >= 2 {
                                    let wx = fx + pxy[0]*rad.cos() - pxy[1]*rad.sin();
                                    let wy = fy + pxy[0]*rad.sin() + pxy[1]*rad.cos();
                                    println!("{:10} {:6} ({:4}) at ({:5.2}, {:5.2})", ns, r, layer, wx, wy);
                                }
                            }
                        }
                        p = pe; continue;
                    }
                    p += 1;
                }
            }
            i = end; continue;
        }
        i += 1;
    }
}
