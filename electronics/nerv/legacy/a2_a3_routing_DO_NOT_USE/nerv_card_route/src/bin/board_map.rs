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
    let mut grid_f = vec![vec!['.'; 85]; 56];
    let mut grid_b = vec![vec!['.'; 85]; 56];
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
                if lt.starts_with("(property \"Reference\" \"") {
                    let s = &lt[23..];
                    if let Some(q) = s.find('"') { r = s[..q].to_string(); }
                }
            }
            if xy.len() >= 2 && !r.is_empty() {
                let (fx, fy, fa) = (xy[0], xy[1], xy.get(2).copied().unwrap_or(0.0));
                let rad = (-fa).to_radians();
                let ch = r.chars().next().unwrap_or('#');
                let mut x0 = fx - 0.6; let mut x1 = fx + 0.6;
                let mut y0 = fy - 0.6; let mut y1 = fy + 0.6;
                if r == "J1" { x0 = 32.0; x1 = 53.0; y0 = 28.0; y1 = 55.5; }
                else if r == "C7" { x0 = fx - 5.2; x1 = fx + 5.2; y0 = fy - 5.2; y1 = fy + 5.2; }
                else if r == "J11" || r == "J12" { x0 = 0.0; x1 = 14.5; y0 = fy - 5.5; y1 = fy + 9.5; }
                else if r == "J13" || r == "J14" { x0 = 70.5; x1 = 85.0; y0 = fy - 9.5; y1 = fy + 5.5; }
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
                                x0 = x0.min(wx - 0.5); x1 = x1.max(wx + 0.5);
                                y0 = y0.min(wy - 0.5); y1 = y1.max(wy + 0.5);
                            }
                        }
                        p = pe; continue;
                    }
                    p += 1;
                }
                let g = if layer == "F.Cu" { &mut grid_f } else { &mut grid_b };
                for y in (y0.floor() as i32).max(0)..=(y1.ceil() as i32).min(55) {
                    for x in (x0.floor() as i32).max(0)..=(x1.ceil() as i32).min(84) {
                        g[y as usize][x as usize] = ch;
                    }
                }
            }
            i = end; continue;
        }
        i += 1;
    }
    println!("=== F.Cu ONLY ==="); for y in (0..56).step_by(2) { print!("{:2} ", y); for x in 0..85 { print!("{}", grid_f[y][x]); } println!(); } println!("=== B.Cu ONLY ==="); for y in (0..56).step_by(2) { print!("{:2} ", y); for x in 0..85 { print!("{}", grid_b[y][x]); } println!(); } return;
    println!("   0123456789012345678901234567890123456789012345678901234567890123456789012345678901234");
    for y in (0..56).step_by(2) {
        print!("{:2} ", y);
        for x in 0..85 {
            let f = grid_f[y][x] != '.';
            let b = grid_b[y][x] != '.';
            let c = match (f, b) {
                (false, false) => '.',
                (true, false) => grid_f[y][x],
                (false, true) => grid_b[y][x].to_ascii_lowercase(),
                (true, true) => '#',
            };
            print!("{}", c);
        }
        println!();
    }
}
