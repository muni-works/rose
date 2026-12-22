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
    let mut fps: Vec<(String, String, f64, f64, f64, f64)> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'(' && text[i..].starts_with("(footprint ") {
            let end = find_end(bytes, i);
            let blk = &text[i..end];
            let layer = get_val(blk, "(layer ").unwrap_or("?").trim_matches('"').to_string();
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
            if xy.len() >= 2 && !r.starts_with("NERV_SILK") && !r.is_empty() {
                let (fx, fy, fa) = (xy[0], xy[1], xy.get(2).copied().unwrap_or(0.0));
                let rad = (-fa).to_radians();
                let mut x0 = fx - 1.2; let mut x1 = fx + 1.2;
                let mut y0 = fy - 1.2; let mut y1 = fy + 1.2;
                // Expand known big bodies
                if r == "J1" { x0 = 31.5; x1 = 53.5; y0 = 27.5; y1 = 56.0; }
                else if r == "C7" { x0 = fx - 6.0; x1 = fx + 6.0; y0 = fy - 6.0; y1 = fy + 6.0; }
                else if r.starts_with("J11") || r.starts_with("J12") { x0 = 0.0; x1 = 15.0; y0 = fy - 6.0; y1 = fy + 10.0; }
                else if r.starts_with("J13") || r.starts_with("J14") { x0 = 70.0; x1 = 85.0; y0 = fy - 10.0; y1 = fy + 6.0; }
                let bb = blk.as_bytes();
                let mut p = 0;
                while p < bb.len() {
                    if bb[p] == b'(' && blk[p..].starts_with("(pad ") {
                        let pe = find_end(bb, p);
                        let pblk = &blk[p..pe];
                        if let Some(pat) = get_val(pblk, "(at ") {
                            let pxy: Vec<f64> = pat.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                            if pxy.len() >= 2 {
                                let wx = fx + pxy[0]*rad.cos() - pxy[1]*rad.sin();
                                let wy = fy + pxy[0]*rad.sin() + pxy[1]*rad.cos();
                                x0 = x0.min(wx - 0.9); x1 = x1.max(wx + 0.9);
                                y0 = y0.min(wy - 0.9); y1 = y1.max(wy + 0.9);
                            }
                        }
                        p = pe; continue;
                    }
                    p += 1;
                }
                fps.push((r, layer, x0, x1, y0, y1));
            }
            i = end; continue;
        }
        i += 1;
    }

    println!("=== 2x4 HORIZONTAL (10.6 x 5.5 mm) — 0 or 1 hit ===");
    let mut cands: Vec<(usize, f64, f64, f64, String)> = Vec::new();
    for ix in 6..=72 {
        for iy in 3..=48 {
            let px = ix as f64; let py = iy as f64;
            let (bx0, bx1, by0, by1) = (px - 1.5, px + 7.62 + 1.5, py - 1.5, py + 2.54 + 1.5);
            let mut hits = Vec::new();
            for (r, l, x0, x1, y0, y1) in &fps {
                if bx0 < *x1 && bx1 > *x0 && by0 < *y1 && by1 > *y0 {
                    hits.push(format!("{}({})", r, l));
                }
            }
            if !hits.iter().any(|h| h.starts_with("J1(")) && hits.len() <= 4 {
                let d = (px - 29.8).hypot(py - 3.8);
                cands.push((hits.len(), d, px, py, hits.join(",")));
            }
        }
    }
    cands.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.partial_cmp(&b.1).unwrap()));
    for (nh, d, x, y, h) in cands.iter().take(15) {
        println!("  hits={} Pin1=({:4.1}, {:4.1}) dJ5={:4.1} [{}]", nh, x, y, d, h);
    }

    println!("\n=== 2x4 VERTICAL (5.5 x 10.6 mm) — 0 or 1 hit ===");
    cands.clear();
    for ix in 6..=76 {
        for iy in 3..=43 {
            let px = ix as f64; let py = iy as f64;
            let (bx0, bx1, by0, by1) = (px - 1.5, px + 2.54 + 1.5, py - 1.5, py + 7.62 + 1.5);
            let mut hits = Vec::new();
            for (r, l, x0, x1, y0, y1) in &fps {
                if bx0 < *x1 && bx1 > *x0 && by0 < *y1 && by1 > *y0 {
                    hits.push(format!("{}({})", r, l));
                }
            }
            if !hits.iter().any(|h| h.starts_with("J1(")) && hits.len() <= 4 {
                let d = (px - 29.8).hypot(py - 3.8);
                cands.push((hits.len(), d, px, py, hits.join(",")));
            }
        }
    }
    cands.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.partial_cmp(&b.1).unwrap()));
    for (nh, d, x, y, h) in cands.iter().take(15) {
        println!("  hits={} Pin1=({:4.1}, {:4.1}) dJ5={:4.1} [{}]", nh, x, y, d, h);
    }
}
