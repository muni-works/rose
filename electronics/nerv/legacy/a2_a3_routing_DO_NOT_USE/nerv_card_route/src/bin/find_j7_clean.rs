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
            if blk.contains("NERV_SILK") { i = end; continue; }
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
            if xy.len() >= 2 && !r.is_empty() {
                let (fx, fy, fa) = (xy[0], xy[1], xy.get(2).copied().unwrap_or(0.0));
                let rad = (-fa).to_radians();
                let mut x0 = fx - 1.0; let mut x1 = fx + 1.0;
                let mut y0 = fy - 1.0; let mut y1 = fy + 1.0;
                if r == "J1" { x0 = 31.5; x1 = 53.5; y0 = 27.5; y1 = 56.0; }
                else if r == "C7" { x0 = fx - 5.5; x1 = fx + 5.5; y0 = fy - 5.5; y1 = fy + 5.5; }
                else if r == "J11" || r == "J12" { x0 = 0.0; x1 = 15.0; y0 = fy - 6.0; y1 = fy + 10.0; }
                else if r == "J13" || r == "J14" { x0 = 70.0; x1 = 85.0; y0 = fy - 10.0; y1 = fy + 6.0; }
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
                                x0 = x0.min(wx - 0.7); x1 = x1.max(wx + 0.7);
                                y0 = y0.min(wy - 0.7); y1 = y1.max(wy + 0.7);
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

    // Score spots: penalize big ICs/connectors/FETs (U*, Q1-Q3, J*, F1, C7, L*, H*) heavily (100), passives (R*, C*, D*, Q6+) lightly (1)
    fps.sort_by(|a,b| ((b.3-b.2)*(b.5-b.4)).partial_cmp(&((a.3-a.2)*(a.5-a.4))).unwrap()); for f in fps.iter().take(15) { println!("BIG {:8} {:4} x=[{:.1}..{:.1}] y=[{:.1}..{:.1}]", f.0, f.1, f.2, f.3, f.4, f.5); } for &(orient, w, h) in &[("HORIZ 4x2", 7.62, 2.54), ("VERT 2x4", 2.54, 7.62)] {
        let mut cands = Vec::new();
        for ix in 7..=(78 - w as i32) {
            for iy in 3..=(52 - h as i32) {
                let px = ix as f64; let py = iy as f64;
                let (bx0, bx1, by0, by1) = (px - 1.4, px + w + 1.4, py - 1.4, py + h + 1.4);
                let mut score = 0usize;
                let mut hits = Vec::new();
                for (r, l, x0, x1, y0, y1) in &fps {
                    if bx0 < *x1 && bx1 > *x0 && by0 < *y1 && by1 > *y0 {
                        let heavy = r.starts_with('U') || r.starts_with('J') || r.starts_with('H')
                            || r == "F1" || r == "C7" || r.starts_with("RS") || r.starts_with('L')
                            || (r.starts_with('Q') && r.len() <= 3 && r != "Q6" && r != "Q10");
                        score += if heavy { 100 } else { 1 };
                        hits.push(format!("{}({})", r, l));
                    }
                }
                if !hits.iter().any(|h| ["J1(","J11(","J12(","J13(","J14(","J15(","C7(","U7(","Q1(","Q2(","Q3(","F1("].iter().any(|k| h.starts_with(k))) && score < 250 {
                    let d = (px - 29.8).hypot(py - 3.8);
                    cands.push((score, d, px, py, hits.join(",")));
                }
            }
        }
        cands.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.partial_cmp(&b.1).unwrap()));
        println!("=== {} (zero-IC spots: {}) ===", orient, cands.len());
        for (sc, d, x, y, h) in cands.iter().take(12) {
            println!("  passives={} Pin1=({:4.1}, {:4.1}) dJ5={:4.1} [{}]", sc, x, y, d, h);
        }
    }
}
