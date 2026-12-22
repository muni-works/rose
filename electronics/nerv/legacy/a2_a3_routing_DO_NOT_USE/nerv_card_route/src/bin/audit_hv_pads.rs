use std::collections::HashMap;
use std::fs;

fn main() {
    let text = fs::read_to_string("<rose>/electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap();
    let bytes = text.as_bytes();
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

    let targets: Vec<String> = (1..=5).flat_map(|p| vec![format!("P{}_SRC", p), format!("P{}_SH", p)]).collect();
    let mut by_net: HashMap<String, Vec<String>> = HashMap::new();

    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'(' && text[i..].starts_with("(footprint ") {
            let end = find_end(bytes, i);
            let blk = &text[i..end];
            let fp_layer = get_val(blk, "(layer ").unwrap_or("?").trim_matches('"');
            let at = get_val(blk, "(at ").unwrap_or("");
            let fxy: Vec<f64> = at.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            let (fx, fy, fa) = (fxy.get(0).copied().unwrap_or(0.0), fxy.get(1).copied().unwrap_or(0.0), fxy.get(2).copied().unwrap_or(0.0));
            let mut r = String::new();
            for l in blk.lines() {
                let lt = l.trim();
                if lt.starts_with("(property \"Reference\" \"") {
                    let s = &lt[23..];
                    if let Some(q) = s.find('"') { r = s[..q].to_string(); }
                }
            }
            // scan pads inside blk
            let mut p = 0;
            let bb = blk.as_bytes();
            while p < bb.len() {
                if bb[p] == b'(' && blk[p..].starts_with("(pad ") {
                    let pe = find_end(bb, p);
                    let pblk = &blk[p..pe];
                    if let Some(ns) = get_val(pblk, "(net ") {
                        let parts: Vec<&str> = ns.splitn(2, ' ').collect();
                        if parts.len() == 2 {
                            let nname = parts[1].trim_matches('"');
                            if targets.iter().any(|t| t == nname) {
                                let pat = get_val(pblk, "(at ").unwrap_or("");
                                let pxy: Vec<f64> = pat.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                                let (lx, ly) = (pxy.get(0).copied().unwrap_or(0.0), pxy.get(1).copied().unwrap_or(0.0));
                                let rad = (-fa).to_radians();
                                let wx = fx + lx * rad.cos() - ly * rad.sin();
                                let wy = fy + lx * rad.sin() + ly * rad.cos();
                                let layers = get_val(pblk, "(layers ").unwrap_or("?");
                                let pnum = pblk[5..].split_whitespace().next().unwrap_or("?").trim_matches('"');
                                by_net.entry(nname.to_string()).or_default().push(
                                    format!("{}.{} [{}] ({:.2},{:.2})", r, pnum, fp_layer, wx, wy)
                                );
                            }
                        }
                    }
                    p = pe;
                    continue;
                }
                p += 1;
            }
            i = end;
            continue;
        }
        i += 1;
    }

    for t in &targets {
        println!("{:7}:", t);
        if let Some(v) = by_net.get(t) {
            for s in v { println!("   {}", s); }
        }
    }
}
