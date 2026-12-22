use std::fs;
fn find_end(b: &[u8], s: usize) -> usize {
    let mut d = 0i32; let mut q = false; let mut i = s;
    while i < b.len() {
        let c = b[i];
        if c == b'"' && (i == 0 || b[i-1] != b'\\') { q = !q; }
        else if !q { if c == b'(' { d += 1; } else if c == b')' { d -= 1; if d == 0 { return i + 1; } } }
        i += 1;
    }
    b.len()
}
fn get_val<'a>(blk: &'a str, key: &str) -> Option<&'a str> {
    let p = blk.find(key)?; let rest = &blk[p + key.len()..]; Some(rest[..rest.find(')')?].trim())
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let drc_path = &args[1];
    let pcb_in = &args[2];
    let pcb_out = &args[3];

    let drc: serde_json::Value = serde_json::from_str(&fs::read_to_string(drc_path).unwrap()).unwrap();
    // Extract exact (x, y, len, layer) of each track_dangling!
    let mut targets: Vec<(f64, f64, f64, String)> = Vec::new();
    for v in drc["violations"].as_array().unwrap() {
        if v["type"].as_str() == Some("track_dangling") {
            if let Some(it) = v["items"].as_array().and_then(|a| a.first()) {
                let desc = it["description"].as_str().unwrap_or("");
                let x = it["pos"]["x"].as_f64().unwrap_or(-99.0);
                let y = it["pos"]["y"].as_f64().unwrap_or(-99.0);
                let lay = desc.split(" on ").nth(1).and_then(|s| s.split(',').next()).unwrap_or("").to_string();
                let len: f64 = desc.split("length ").nth(1).and_then(|s| s.split(' ').next()).and_then(|s| s.parse().ok()).unwrap_or(-1.0);
                if len >= 0.0 { targets.push((x, y, len, lay)); }
            }
        }
    }

    let text = fs::read_to_string(pcb_in).unwrap();
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0; let mut last = 0; let mut dropped = 0;
    while i < b.len() {
        if b[i] == b'(' {
            if text[i..].starts_with("(segment") {
                let end = find_end(b, i); let blk = &text[i..end];
                let sxy: Vec<f64> = get_val(blk, "(start ").unwrap_or("").split_whitespace().filter_map(|x| x.parse().ok()).collect();
                let exy: Vec<f64> = get_val(blk, "(end ").unwrap_or("").split_whitespace().filter_map(|x| x.parse().ok()).collect();
                let lay = get_val(blk, "(layer ").unwrap_or("").trim_matches('"');
                if sxy.len() == 2 && exy.len() == 2 {
                    let slen = (sxy[0]-exy[0]).hypot(sxy[1]-exy[1]);
                    let hit = targets.iter().any(|(tx, ty, tlen, tlay)| {
                        tlay == lay && (slen - tlen).abs() < 0.005 && ((sxy[0]-tx).hypot(sxy[1]-ty) < 0.02 || (exy[0]-tx).hypot(exy[1]-ty) < 0.02)
                    });
                    if hit {
                        out.push_str(&text[last..i]); last = end; dropped += 1; i = end; continue;
                    }
                }
                i = end; continue;
            }
            if text[i..].starts_with("(gr_text \"SHUNT 1-2") {
                let end = find_end(b, i); let mut blk = text[i..end].to_string();
                // Place at clean open F.SilkS spot (54.5, 4.2) or check (65.5, 1.8) -> let's test (79.80, 44.60) OR right next to J5 at (29.80, 1.25) -> wait: J5 is at (29.8, 3.8), top of J5 is Y=2.0!
                // Actually let's check (77.3, 14.8) -> move to (79.80, 44.60) AND we'll trim any NERV_SILK_FRONT line under it? Better: keep it RIGHT near J5/J7 on F.SilkS at (55.0, 2.2) or (77.3, 14.8) -> wait: let's test (79.5, 43.2)!
                if let Some(a0) = blk.find("(at ") {
                    let a1 = blk[a0..].find(')').unwrap() + a0 + 1;
                    blk.replace_range(a0..a1, "(at 79.5 43.2)");
                }
                out.push_str(&text[last..i]); out.push_str(&blk); last = end; i = end; continue;
            }
        }
        i += 1;
    }
    out.push_str(&text[last..]);
    fs::write(pcb_out, out).unwrap();
    println!("Surgically dropped {} exact track_dangling segments", dropped);
}
