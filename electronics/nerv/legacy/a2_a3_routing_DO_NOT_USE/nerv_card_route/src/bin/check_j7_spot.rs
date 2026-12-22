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
    // Check Pin 1 = (73.50, 8.20), HORIZ 4x2: X in [72.0..83.0], Y in [6.8..12.3]
    let (bx0, bx1, by0, by1) = (72.0, 83.0, 6.8, 12.3);
    println!("=== Footprints overlapping J7 body X=[{bx0}..{bx1}] Y=[{by0}..{by1}] ===");
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'(' && text[i..].starts_with("(footprint ") {
            let end = find_end(bytes, i);
            let blk = &text[i..end];
            if blk.contains("NERV_SILK") { i = end; continue; }
            let layer = get_val(blk, "(layer ").unwrap_or("?").trim_matches('"');
            let at = get_val(blk, "(at ").unwrap_or("");
            let xy: Vec<f64> = at.split_whitespace().filter_map(|s| s.parse().ok()).collect();
            let mut r = String::new();
            for l in blk.lines() {
                let lt = l.trim();
                if lt.starts_with("(property \"Reference\" \"") { let s = &lt[23..]; if let Some(q) = s.find('"') { r = s[..q].to_string(); } }
            }
            if xy.len() >= 2 && xy[0] >= bx0 - 1.5 && xy[0] <= bx1 + 1.5 && xy[1] >= by0 - 1.5 && xy[1] <= by1 + 1.5 {
                println!("  {:6} {:4} at ({:5.2}, {:5.2})", r, layer, xy[0], xy[1]);
            }
            i = end; continue;
        }
        i += 1;
    }
    // Check vias inside the J7 pin pads (1.7mm dia + 0.3mm clr = 1.15mm radius from each pin)
    let pins = [
        (73.50, 8.20), (73.50, 10.74),
        (76.04, 8.20), (76.04, 10.74),
        (78.58, 8.20), (78.58, 10.74),
        (81.12, 8.20), (81.12, 10.74),
    ];
    let mut via_hits = 0;
    let mut seg_hits = 0;
    for l in text.lines() {
        let lt = l.trim();
        if lt.starts_with("(via ") {
            if let Some(at) = get_val(lt, "(at ") {
                let xy: Vec<f64> = at.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                if xy.len() >= 2 {
                    for &(px, py) in &pins {
                        if (xy[0]-px).hypot(xy[1]-py) < 1.3 { via_hits += 1; break; }
                    }
                }
            }
        } else if lt.starts_with("(segment ") {
            if let (Some(st), Some(en)) = (get_val(lt, "(start "), get_val(lt, "(end ")) {
                let sxy: Vec<f64> = st.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                let exy: Vec<f64> = en.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                if sxy.len() >= 2 && exy.len() >= 2 {
                    let mx = 0.5*(sxy[0]+exy[0]); let my = 0.5*(sxy[1]+exy[1]);
                    if mx >= bx0 && mx <= bx1 && my >= by0 && my <= by1 { seg_hits += 1; }
                }
            }
        }
    }
    println!("Vias within 1.3mm of J7 pins: {}", via_hits);
    println!("Segments with midpoint in J7 bbox: {}", seg_hits);
}
