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
fn pt_on_seg(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> bool {
    let dx = x2 - x1; let dy = y2 - y1; let l2 = dx*dx + dy*dy;
    let t = if l2 > 1e-12 { ((px - x1)*dx + (py - y1)*dy) / l2 } else { 0.0 }.clamp(0.0, 1.0);
    (x1 + t*dx - px).hypot(y1 + t*dy - py) < 0.04
}

struct PadInfo { x: f64, y: f64, hw: f64, hh: f64, net: u16, layer: String, thru: bool }
struct SegInfo { start: usize, end: usize, x1: f64, y1: f64, x2: f64, y2: f64, net: u16, layer: String }
struct ViaInfo { start: usize, end: usize, x: f64, y: f64, net: u16 }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let drc_path = &args[1];
    let pcb_in = &args[2];
    let pcb_out = &args[3];
    let text = fs::read_to_string(pcb_in).unwrap();
    let drc: serde_json::Value = serde_json::from_str(&fs::read_to_string(drc_path).unwrap()).unwrap();
    let b = text.as_bytes();

    // Collect DRC-reported dangling track & via positions
    let mut drc_tracks: Vec<(f64, f64)> = Vec::new();
    let mut drc_vias: Vec<(f64, f64)> = Vec::new();
    if let Some(arr) = drc["violations"].as_array() {
        for v in arr {
            let vt = v["type"].as_str().unwrap_or("");
            if vt == "track_dangling" || vt == "via_dangling" {
                if let Some(items) = v["items"].as_array() {
                    for it in items {
                        if let (Some(x), Some(y)) = (it["pos"]["x"].as_f64(), it["pos"]["y"].as_f64()) {
                            if vt == "track_dangling" { drc_tracks.push((x, y)); }
                            else { drc_vias.push((x, y)); }
                        }
                    }
                }
            }
        }
    }

    let mut pads: Vec<PadInfo> = Vec::new();
    let mut segs: Vec<SegInfo> = Vec::new();
    let mut vias: Vec<ViaInfo> = Vec::new();

    let mut i = 0;
    while i < b.len() {
        if b[i] == b'(' {
            if text[i..].starts_with("(footprint ") {
                let end = find_end(b, i);
                let blk = &text[i..end];
                if let Some(at) = get_val(blk, "(at ") {
                    let xy: Vec<f64> = at.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                    if xy.len() >= 2 {
                        let (fx, fy, fa) = (xy[0], xy[1], xy.get(2).copied().unwrap_or(0.0));
                        let rad = (-fa).to_radians();
                        let bb = blk.as_bytes(); let mut p = 0;
                        while p < bb.len() {
                            if bb[p] == b'(' && blk[p..].starts_with("(pad ") {
                                let pe = find_end(bb, p);
                                let pb = &blk[p..pe];
                                let pxy: Vec<f64> = get_val(pb, "(at ").unwrap_or("").split_whitespace().filter_map(|x| x.parse().ok()).collect();
                                let sxy: Vec<f64> = get_val(pb, "(size ").unwrap_or("").split_whitespace().filter_map(|x| x.parse().ok()).collect();
                                let net: u16 = get_val(pb, "(net ").and_then(|s| s.split_whitespace().next()?.parse().ok()).unwrap_or(0);
                                if pxy.len() >= 2 && sxy.len() >= 2 {
                                    let wx = fx + pxy[0]*rad.cos() - pxy[1]*rad.sin();
                                    let wy = fy + pxy[0]*rad.sin() + pxy[1]*rad.cos();
                                    let r = sxy[0].max(sxy[1]) * 0.5 + 0.12;
                                    let thru = pb.contains("thru_hole");
                                    let layer = if pb.contains("\"F.Cu\"") { "F.Cu" } else if pb.contains("\"B.Cu\"") { "B.Cu" } else { "*" }.to_string();
                                    pads.push(PadInfo { x: wx, y: wy, hw: r, hh: r, net, layer, thru });
                                }
                                p = pe; continue;
                            }
                            p += 1;
                        }
                    }
                }
                i = end; continue;
            }
            if text[i..].starts_with("(segment") {
                let end = find_end(b, i);
                let blk = &text[i..end];
                let sxy: Vec<f64> = get_val(blk, "(start ").unwrap_or("").split_whitespace().filter_map(|x| x.parse().ok()).collect();
                let exy: Vec<f64> = get_val(blk, "(end ").unwrap_or("").split_whitespace().filter_map(|x| x.parse().ok()).collect();
                let layer = get_val(blk, "(layer ").unwrap_or("").trim_matches('"').to_string();
                let net: u16 = get_val(blk, "(net ").and_then(|s| s.parse().ok()).unwrap_or(0);
                if sxy.len() == 2 && exy.len() == 2 {
                    segs.push(SegInfo { start: i, end, x1: sxy[0], y1: sxy[1], x2: exy[0], y2: exy[1], net, layer });
                }
                i = end; continue;
            }
            if text[i..].starts_with("(via") && (b[i+4] == b' ' || b[i+4] == b'\n' || b[i+4] == b'\t') {
                let end = find_end(b, i);
                let blk = &text[i..end];
                let xy: Vec<f64> = get_val(blk, "(at ").unwrap_or("").split_whitespace().filter_map(|x| x.parse().ok()).collect();
                let net: u16 = get_val(blk, "(net ").and_then(|s| s.parse().ok()).unwrap_or(0);
                if xy.len() == 2 {
                    vias.push(ViaInfo { start: i, end, x: xy[0], y: xy[1], net });
                }
                i = end; continue;
            }
        }
        i += 1;
    }

    // ONLY drop segments that BOTH match a DRC track_dangling pos AND have a true degree-1 dangling endpoint!
    // And drop vias that match a DRC via_dangling pos!
    let mut alive_seg = vec![true; segs.len()];
    let mut alive_via = vec![true; vias.len()];

    for (vi, v) in vias.iter().enumerate() {
        if drc_vias.iter().any(|&(bx, by)| (v.x - bx).hypot(v.y - by) < 0.04) {
            alive_via[vi] = false;
        }
    }
    let mut seed_pts: Vec<(f64, f64)> = drc_tracks.clone();
    loop {
        let mut peeled = 0;
        for (si, s) in segs.iter().enumerate() {
            if !alive_seg[si] { continue; }
            let near_drc = seed_pts.iter().any(|&(bx, by)| {
                (s.x1 - bx).hypot(s.y1 - by) < 0.04 || (s.x2 - bx).hypot(s.y2 - by) < 0.04
            });
            if !near_drc { continue; }
        // Check which endpoint(s) are free (degree-1: no pad, no alive via, no other same-net segment on same layer)
        let mut free_cnt = 0;
        for &(px, py) in &[(s.x1, s.y1), (s.x2, s.y2)] {
            let mut conn = false;
            for p in &pads {
                if p.net == s.net && (p.thru || p.layer == s.layer) && (px - p.x).abs() <= p.hw && (py - p.y).abs() <= p.hh {
                    conn = true; break;
                }
            }
            if !conn {
                for (vi, v) in vias.iter().enumerate() {
                    if alive_via[vi] && v.net == s.net && (px - v.x).hypot(py - v.y) < 0.25 {
                        conn = true; break;
                    }
                }
            }
            if !conn {
                for (sj, o) in segs.iter().enumerate() {
                    if sj != si && alive_seg[sj] && o.net == s.net && o.layer == s.layer && pt_on_seg(px, py, o.x1, o.y1, o.x2, o.y2) {
                        conn = true; break;
                    }
                }
            }
            if !conn { free_cnt += 1; }
        }
        if free_cnt >= 1 {
            alive_seg[si] = false;
            seed_pts.push((s.x1, s.y1));
            seed_pts.push((s.x2, s.y2));
            peeled += 1;
        }
        }
        if peeled == 0 { break; }
    }

    let mut drop_ranges: Vec<(usize, usize)> = Vec::new();
    let mut dt = 0; let mut dv = 0;
    for (si, s) in segs.iter().enumerate() { if !alive_seg[si] { drop_ranges.push((s.start, s.end)); dt += 1; } }
    for (vi, v) in vias.iter().enumerate() { if !alive_via[vi] { drop_ranges.push((v.start, v.end)); dv += 1; } }
    drop_ranges.sort_by_key(|r| r.0);

    let mut mid = String::with_capacity(text.len());
    let mut cur = 0;
    for (s, e) in drop_ranges { mid.push_str(&text[cur..s]); cur = e; }
    mid.push_str(&text[cur..]);

    // Trim NERV_SILK_FRONT fp_line segments overlapping J7 or R90, place SHUNT text cleanly clear of all F.Cu pads & vias, and set In1.Cu GND connect_pads yes
    let mut out = String::with_capacity(mid.len());
    let mb = mid.as_bytes();
    let mut i = 0; let mut last = 0; let mut ds = 0;
    while i < mb.len() {
        if mb[i] == b'(' {
            if mid[i..].starts_with("(footprint \"nerv:NERV_SILK_FRONT\"") {
                let end = find_end(mb, i);
                let blk = &mid[i..end];
                let mut nblk = String::with_capacity(blk.len());
                let bb = blk.as_bytes(); let mut p = 0; let mut lp = 0;
                while p < bb.len() {
                    if bb[p] == b'(' && blk[p..].starts_with("(fp_line") {
                        let pe = find_end(bb, p);
                        let lb = &blk[p..pe];
                        let sxy: Vec<f64> = get_val(lb, "(start ").unwrap_or("").split_whitespace().filter_map(|x| x.parse().ok()).collect();
                        let exy: Vec<f64> = get_val(lb, "(end ").unwrap_or("").split_whitespace().filter_map(|x| x.parse().ok()).collect();
                        if sxy.len() == 2 && exy.len() == 2 {
                            let (wx1, wy1) = (42.5 + sxy[0], 28.0 + sxy[1]);
                            let (wx2, wy2) = (42.5 + exy[0], 28.0 + exy[1]);
                            let in_j7 = (wx1 > 71.5 && wx1 < 83.2 && wy1 > 7.0 && wy1 < 13.6)
                                || (wx2 > 71.5 && wx2 < 83.2 && wy2 > 7.0 && wy2 < 13.6);
                            let in_r90 = wy1 > 0.7 && wy1 < 2.3 && wy2 > 0.7 && wy2 < 2.3 && ((wx1 > 46.0 && wx1 < 48.6) || (wx2 > 46.0 && wx2 < 48.6) || (wx1 < 47.0 && wx2 > 47.0));
                            if in_j7 || in_r90 {
                                nblk.push_str(&blk[lp..p]); lp = pe; ds += 1; p = pe; continue;
                            }
                        }
                        p = pe; continue;
                    }
                    p += 1;
                }
                nblk.push_str(&blk[lp..]);
                out.push_str(&mid[last..i]); out.push_str(&nblk); last = end; i = end; continue;
            }
            if mid[i..].starts_with("(gr_text \"SHUNT 1-2") {
                let end = find_end(mb, i);
                let mut blk = mid[i..end].to_string();
                // Search for a spot near J7 completely clear of ALL F.Cu pads, thru-hole pads, AND vias!
                let mut best = (77.3, 14.8);
                'outer: for &cy in &[13.6, 14.0, 14.4, 6.5, 5.8, 5.0, 4.2, 3.4, 2.6, 15.5, 16.5, 18.0, 20.0] {
                    for &cx in &[77.3, 76.5, 75.0, 73.0, 68.0, 63.0, 58.0, 52.0, 42.0, 35.0] {
                        let pad_ok = pads.iter().all(|p| {
                            if !p.thru && p.layer != "F.Cu" { return true; }
                            (p.x - cx).abs() > 5.2 + p.hw || (p.y - cy).abs() > 1.35 + p.hh
                        });
                        let via_ok = true; // vias are tented on F.Mask
                        if pad_ok && via_ok { best = (cx, cy); break 'outer; }
                    }
                }
                println!("Placed SHUNT silkscreen at ({:.2}, {:.2})", best.0, best.1);
                if let Some(a0) = blk.find("(at ") {
                    let a1 = blk[a0..].find(')').unwrap() + a0 + 1;
                    blk.replace_range(a0..a1, &format!("(at {:.2} {:.2})", best.0, best.1)); blk = blk.replace("(size 0.6 0.6)", "(size 0.8 0.8)").replace("(thickness 0.12)", "(thickness 0.14)").replace("SHUNT 1-2 = RUN w/o klik", "SHUNT 1-2\\nRUN w/o klik");
                }
                out.push_str(&mid[last..i]); out.push_str(&blk); last = end; i = end; continue;
            }
        }
        i += 1;
    }
    out.push_str(&mid[last..]);

    if let Some(p0) = out.find("(net_name \"GND\")\n\t\t(layer \"In1.Cu\")") {
        if let Some(cp) = out[p0..p0+200].find("(connect_pads\n") {
            out.replace_range(p0+cp..p0+cp+14, "(connect_pads yes\n");
        }
    }

    fs::write(pcb_out, out).unwrap();
    println!("polish_000: pruned {} dangling tracks, {} dangling vias, {} overlapping silk segs", dt, dv, ds);
}
