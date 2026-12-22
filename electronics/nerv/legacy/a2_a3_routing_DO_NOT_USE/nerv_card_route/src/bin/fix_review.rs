use std::fs;
use std::collections::{HashMap, HashSet};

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
fn pt_seg_dist(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1; let dy = y2 - y1;
    let l2 = dx*dx + dy*dy;
    if l2 < 1e-12 { return (px - x1).hypot(py - y1); }
    let t = (((px - x1)*dx + (py - y1)*dy) / l2).clamp(0.0, 1.0);
    (px - (x1 + t*dx)).hypot(py - (y1 + t*dy))
}

fn main() {
    let mut text = fs::read_to_string("/tmp/nerv_card_fin.bak.kicad_pcb").unwrap();

    // 1. Replace (stackup ...) with full JLCPCB 8L JLC08161H-3313 controlled-impedance stackup
    let st_idx = text.find("\t\t(stackup").expect("stackup");
    let st_end = find_end(text.as_bytes(), st_idx + 2);
    let new_stackup = r#"		(stackup
			(layer "F.SilkS" (type "Top Silk Screen") (color "White"))
			(layer "F.Paste" (type "Top Solder Paste"))
			(layer "F.Mask" (type "Top Solder Mask") (color "Black") (thickness 0.01))
			(layer "F.Cu" (type "copper") (thickness 0.035))
			(layer "dielectric 1" (type "prepreg") (thickness 0.099) (material "FR4") (epsilon_r 4.05) (loss_tangent 0.02))
			(layer "In1.Cu" (type "copper") (thickness 0.0152))
			(layer "dielectric 2" (type "core") (thickness 0.2) (material "FR4") (epsilon_r 4.6) (loss_tangent 0.02))
			(layer "In2.Cu" (type "copper") (thickness 0.0152))
			(layer "dielectric 3" (type "prepreg") (thickness 0.2) (material "FR4") (epsilon_r 4.16) (loss_tangent 0.02))
			(layer "In3.Cu" (type "copper") (thickness 0.0152))
			(layer "dielectric 4" (type "core") (thickness 0.45) (material "FR4") (epsilon_r 4.6) (loss_tangent 0.02))
			(layer "In4.Cu" (type "copper") (thickness 0.0152))
			(layer "dielectric 5" (type "prepreg") (thickness 0.2) (material "FR4") (epsilon_r 4.16) (loss_tangent 0.02))
			(layer "In5.Cu" (type "copper") (thickness 0.0152))
			(layer "dielectric 6" (type "core") (thickness 0.2) (material "FR4") (epsilon_r 4.6) (loss_tangent 0.02))
			(layer "In6.Cu" (type "copper") (thickness 0.0152))
			(layer "dielectric 7" (type "prepreg") (thickness 0.099) (material "FR4") (epsilon_r 4.05) (loss_tangent 0.02))
			(layer "B.Cu" (type "copper") (thickness 0.035))
			(layer "B.Mask" (type "Bottom Solder Mask") (color "Black") (thickness 0.01))
			(layer "B.Paste" (type "Bottom Solder Paste"))
			(layer "B.SilkS" (type "Bottom Silk Screen") (color "White"))
			(copper_finish "ENIG")
			(dielectric_constraints yes)
		)"#;
    text.replace_range(st_idx..st_end, new_stackup);

    // 2. Add (net 240 "STOP_NC")
    let net_anchor = "\t(net 239 \"Y6_OSC2\")";
    let na_idx = text.find(net_anchor).expect("net 239");
    text.insert_str(na_idx + net_anchor.len(), "\n\t(net 240 \"STOP_NC\")\n\t(net 241 \"ARM_STAT\")");
    text = text.replace("(net 13 \"BTN_MODE\")", "(net 13 \"PANEL_INT\")");

    // 3. Edit footprints in-place
    let moves: HashMap<&str, (f64, f64, f64)> = [
        ("F1",   (42.93, 24.00, 0.0)),
        ("C45",  (76.00,  2.00, 0.0)),
        ("R500", (75.60,  4.00, 0.0)),
        ("R501", (75.60,  5.10, 0.0)),
        ("C83",  (74.60,  2.60, 0.0)),
        ("R38",  (77.00,  6.20, 0.0)),
        ("C85",  (76.80,  2.60, 0.0)),
        ("Q5",   (79.50, 14.80, 0.0)),
    ].into_iter().collect();

    let mut old_pad_pts: Vec<(f64, f64, usize)> = Vec::new();
    let mut new_text = String::with_capacity(text.len() + 16384);
    let bytes = text.as_bytes();
    let mut i = 0;
    let mut last = 0;
    let mut q6_template = String::new();
    let mut r38_template = String::new();

    while i < bytes.len() {
        if bytes[i] == b'(' && text[i..].starts_with("(footprint ") {
            let end = find_end(bytes, i);
            let blk = &text[i..end];
            let mut r = String::new();
            for l in blk.lines() {
                let lt = l.trim();
                if lt.starts_with("(property \"Reference\" \"") {
                    let s = &lt[23..];
                    if let Some(q) = s.find('"') { r = s[..q].to_string(); }
                }
            }
            if r == "Q6" { q6_template = blk.to_string(); }
            if r == "R38" { r38_template = blk.to_string(); }

            let mut mod_blk: Option<String> = None;
            if let Some(&(nx, ny, na)) = moves.get(r.as_str()) {
                if r != "F1" {
                    if let Some(at) = get_val(blk, "(at ") {
                        let xy: Vec<f64> = at.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                        if xy.len() >= 2 {
                            let (fx, fy, fa) = (xy[0], xy[1], xy.get(2).copied().unwrap_or(0.0));
                            let rad = (-fa).to_radians();
                            let bb = blk.as_bytes();
                            let mut p = 0;
                            while p < bb.len() {
                                if bb[p] == b'(' && blk[p..].starts_with("(pad ") {
                                    let pe = find_end(bb, p);
                                    let pblk = &blk[p..pe];
                                    if let Some(pat) = get_val(pblk, "(at ") {
                                        let pxy: Vec<f64> = pat.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                                        let net: usize = get_val(pblk, "(net ").and_then(|s| s.split_whitespace().next()).and_then(|s| s.parse().ok()).unwrap_or(0);
                                        if pxy.len() >= 2 && net > 0 {
                                            let wx = fx + pxy[0]*rad.cos() - pxy[1]*rad.sin();
                                            let wy = fy + pxy[0]*rad.sin() + pxy[1]*rad.cos();
                                            old_pad_pts.push((wx, wy, net));
                                        }
                                    }
                                    p = pe; continue;
                                }
                                p += 1;
                            }
                        }
                    }
                }
                if let Some(at_pos) = blk.find("\t\t(at ") {
                    let at_end = blk[at_pos..].find(')').unwrap() + at_pos + 1;
                    let mut s = blk.to_string();
                    let new_at = if na == 0.0 {
                        format!("\t\t(at {:.2} {:.2})", nx, ny)
                    } else {
                        format!("\t\t(at {:.2} {:.2} {:.0})", nx, ny, na)
                    };
                    s.replace_range(at_pos..at_end, &new_at);
                    if r == "R500" || r == "R501" {
                        s = s.replace("\"F.Cu\"", "\"B.Cu\"")
                             .replace("\"F.Paste\"", "\"B.Paste\"")
                             .replace("\"F.Mask\"", "\"B.Mask\"")
                             .replace("\"F.CrtYd\"", "\"B.CrtYd\"")
                             .replace("\"F.Fab\"", "\"B.Fab\"")
                             .replace("\"F.SilkS\"", "\"B.SilkS\"")
                             .replace("(effects\n\t\t\t\t(font", "(effects\n\t\t\t\t(justify mirror)\n\t\t\t\t(font").replace("(effects (font", "(effects (justify mirror) (font");
                    }
                    if r == "R501" || r == "C83" || r == "R38" {
                        s = s.replace(" 270)", ")").replace(" 90)", ")");
                    }
                    if r == "J6" {
                        s = s.replace("TC2030 SWD (back)", "TC2030 SWD (front)");
                    }
                    mod_blk = Some(s);
                }
            } else if r == "J6" {
                mod_blk = Some(blk.replace("TC2030 SWD (back)", "TC2030 SWD (front)"));
            } else if r == "J13" {
                mod_blk = Some(blk.replace("(end 1.050 12.250)", "(end 1.050 10.100)"));
            } else if r == "R69" || r == "R70" || r == "R71" {
                mod_blk = Some(String::new());
            } else if r == "R68" {
                mod_blk = Some(
                    blk.replace("(net 72 \"LED1\")", "(net 206 \"STOP_QN\")")
                       .replace("(net 73 \"LED1_A\")", "(net 241 \"ARM_STAT\")")
                       .replace("\"1k\"", "\"330\"")
                );
            } else if r == "U7" {
                mod_blk = Some(
                    blk.replace("(net 72 \"LED1\")", "(net 0 \"\")")
                       .replace("(net 74 \"LED2\")", "(net 0 \"\")")
                       .replace("(net 76 \"LED3\")", "(net 0 \"\")")
                       .replace("(net 78 \"LED4\")", "(net 0 \"\")")
                       .replace("(net 13 \"BTN_MODE\")", "(net 13 \"PANEL_INT\")")
                );
            } else if r == "R66" {
                mod_blk = Some(blk.replace("(net 13 \"BTN_MODE\")", "(net 13 \"PANEL_INT\")"));
            } else if r == "J5" {
                if let Some(at) = get_val(blk, "(at ") {
                    let xy: Vec<f64> = at.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                    if xy.len() >= 2 {
                        let (fx, fy, fa) = (xy[0], xy[1], xy.get(2).copied().unwrap_or(0.0));
                        let rad = (-fa).to_radians();
                        let bb = blk.as_bytes();
                        let mut p = 0;
                        while p < bb.len() {
                            if bb[p] == b'(' && blk[p..].starts_with("(pad \"2\"") {
                                let pe = find_end(bb, p);
                                let pblk = &blk[p..pe];
                                if let Some(pat) = get_val(pblk, "(at ") {
                                    let pxy: Vec<f64> = pat.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                                    if pxy.len() >= 2 {
                                        let wx = fx + pxy[0]*rad.cos() - pxy[1]*rad.sin();
                                        let wy = fy + pxy[0]*rad.sin() + pxy[1]*rad.cos();
                                        old_pad_pts.push((wx, wy, 204));
                                        old_pad_pts.push((30.425, 5.65, 13));
                                    }
                                }
                                break;
                            }
                            p += 1;
                        }
                    }
                }
                let s = blk.replace("(net 204 \"STOP_PRE\")", "(net 240 \"STOP_NC\")")
                    .replace("(net 13 \"BTN_MODE\")", "(net 2 \"+5V\")")
                    .replace("(net 13 \"PANEL_INT\")", "(net 2 \"+5V\")")
                    .replace("(net 73 \"LED1_A\")", "(net 63 \"I2C_SDA\")")
                    .replace("(net 75 \"LED2_A\")", "(net 62 \"I2C_SCL\")")
                    .replace("(net 77 \"LED3_A\")", "(net 13 \"PANEL_INT\")")
                    .replace("(net 79 \"LED4_A\")", "(net 241 \"ARM_STAT\")")
                    .replace("GND, STOP, PWR", "GND, STOP_NC, PWR");
                mod_blk = Some(s);
            }

            if let Some(mb) = mod_blk {
                new_text.push_str(&text[last..i]);
                new_text.push_str(&mb);
                last = end;
            }
            i = end; continue;
        }
        i += 1;
    }
    new_text.push_str(&text[last..]);

    // J7 THT pins (for keepout cleanup)
    let j7_pins: [(f64, f64, usize); 8] = [
        (73.50,  9.00,  40), // GND
        (73.50, 11.54, 240), // STOP_NC
        (76.04,  9.00,  14), // BTN_PWR
        (76.04, 11.54,   2), // BTN_MODE
        (78.58,  9.00,  73), // LED1_A
        (78.58, 11.54,  75), // LED2_A
        (81.12,  9.00,  77), // LED3_A
        (81.12, 11.54,  79), // LED4_A
    ];

    // 4. Parse all (via ...) blocks: merge same-net < 0.265 mm h2h, drop U21 (61.95, 17.50) redundant GND via, drop vias colliding with J7 pins
    #[derive(Clone)]
    struct Via { start: usize, x: f64, y: f64, drill: f64, net: usize }
    let mut vias: Vec<Via> = Vec::new();
    {
        let b = new_text.as_bytes();
        let mut p = 0;
        while p < b.len() {
            if b[p] == b'(' && new_text[p..].starts_with("(via") && (b[p+4] == b' ' || b[p+4] == b'\n' || b[p+4] == b'\t') {
                let end = find_end(b, p);
                let blk = &new_text[p..end];
                let at = get_val(blk, "(at ").unwrap_or("");
                let xy: Vec<f64> = at.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                let drill: f64 = get_val(blk, "(drill ").and_then(|s| s.parse().ok()).unwrap_or(0.3);
                let net: usize = get_val(blk, "(net ").and_then(|s| s.parse().ok()).unwrap_or(0);
                if xy.len() >= 2 { vias.push(Via { start: p, x: xy[0], y: xy[1], drill, net }); }
                p = end; continue;
            }
            p += 1;
        }
    }
    let mut drop_via_idx: HashSet<usize> = HashSet::new();
    let mut snap_map: Vec<(f64, f64, f64, f64, usize)> = Vec::new();
    let mut dropped_j7_vias: Vec<(f64, f64, usize)> = Vec::new();

    for (idx, v) in vias.iter().enumerate() {
        if v.net >= 72 && v.net <= 79 { drop_via_idx.insert(idx); continue; }
        // Drop vias colliding with F1 moved to Y=24.00 (F1 pads cover X=[36.2..40.1] & [45.8..49.6], Y=[21.1..26.9])
        if (v.x - 37.89).hypot(v.y - 21.10) < 0.08 || (v.x - 37.10).hypot(v.y - 21.27) < 0.08 || (v.x - 46.30).hypot(v.y - 21.26) < 0.08 {
            drop_via_idx.insert(idx);
            dropped_j7_vias.push((v.x, v.y, v.net));
            continue;
        }
        // Drop stale STOP_PRE via sitting on J5 Pad 2 (now STOP_NC) and +3V3 via touching J7 Pad 1
        if (v.x - 33.106).abs() < 0.25 && (v.y - 5.504).abs() < 0.25 { drop_via_idx.insert(idx); continue; }
        if (v.x - 74.35).abs() < 0.20 && (v.y - 8.09).abs() < 0.20 { drop_via_idx.insert(idx); continue; }
        if (v.x - 44.95).abs() < 0.10 && (v.y - 26.30).abs() < 0.10 { drop_via_idx.insert(idx); continue; }
        if (v.x - 74.88).abs() < 0.10 && (v.y - 12.40).abs() < 0.10 { drop_via_idx.insert(idx); continue; }
        // Drop P3_IMON via colliding with Q5, P3_CANH via colliding with R500, GND via in H2 keepout
        if (v.x - 77.80).hypot(v.y - 15.50) < 0.08
            || (v.x - 70.6625).hypot(v.y - 10.25) < 0.08
            || (v.x - 72.30).hypot(v.y - 6.20) < 0.20
            || (v.x - 60.50).hypot(v.y - 5.65) < 0.15
            || (v.x - 60.90).hypot(v.y - 4.10) < 0.15
        {
            drop_via_idx.insert(idx);
            dropped_j7_vias.push((v.x, v.y, v.net));
            continue;
        }
        // Drop redundant U21 thermal GND via at (61.95, 17.50)
        if v.net == 40 && (v.x - 61.95).hypot(v.y - 17.50) < 0.05 {
            drop_via_idx.insert(idx);
            continue;
        }
        // Check J7 THT pins (drill 1.0 + via drill 0.3 => need center dist >= 0.5 + 0.15 + 0.26 = 0.91 mm, pad 1.7 => 1.15 mm)
        for &(jx, jy, jnet) in &j7_pins {
            let d = (v.x - jx).hypot(v.y - jy);
            if d < 1.15 {
                drop_via_idx.insert(idx);
                if v.net == jnet {
                    // Same net! Snap its tracks straight to J7's THT pin!
                    snap_map.push((v.x, v.y, jx, jy, v.net));
                } else {
                    dropped_j7_vias.push((v.x, v.y, v.net));
                }
                break;
            }
        }
    }
    for a in 0..vias.len() {
        if drop_via_idx.contains(&a) { continue; }
        for b in (a+1)..vias.len() {
            if drop_via_idx.contains(&b) { continue; }
            if vias[a].net == vias[b].net {
                let d = (vias[a].x - vias[b].x).hypot(vias[a].y - vias[b].y);
                let h2h = d - 0.5 * (vias[a].drill + vias[b].drill);
                if h2h < 0.265 {
                    drop_via_idx.insert(b);
                    snap_map.push((vias[b].x, vias[b].y, vias[a].x, vias[a].y, vias[a].net));
                }
            }
        }
    }
    println!("Dropped/merged {} vias ({} diff-net under J7)", drop_via_idx.len(), dropped_j7_vias.len());

    // Rebuild text dropping merged/J7 vias & dropping segments colliding with J7 THT pins or old moved pads
    let drop_ranges: HashSet<usize> = drop_via_idx.iter().map(|&idx| vias[idx].start).collect();
    let mut cleaned = String::with_capacity(new_text.len() + 16384);
    let mut dropped_segs = 0usize;
    let mut snapped_segs = 0usize;
    let mut kept_segs: Vec<(f64, f64, f64, f64, usize)> = Vec::new();
    {
        let b = new_text.as_bytes();
        let mut p = 0;
        let mut last_c = 0;
        while p < b.len() {
            if b[p] == b'(' {
                if new_text[p..].starts_with("(via") && drop_ranges.contains(&p) {
                    let end = find_end(b, p);
                    cleaned.push_str(&new_text[last_c..p]);
                    last_c = end;
                    p = end; continue;
                }
                if new_text[p..].starts_with("(segment") {
                    let end = find_end(b, p);
                    let blk = &new_text[p..end];
                    if let (Some(st), Some(en), Some(ns)) = (get_val(blk, "(start "), get_val(blk, "(end "), get_val(blk, "(net ")) {
                        let sxy: Vec<f64> = st.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                        let exy: Vec<f64> = en.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                        let net: usize = ns.parse().unwrap_or(0);
                        if sxy.len() >= 2 && exy.len() >= 2 {
                            let mut drop_me = (net >= 72 && net <= 79)
                                || (blk.contains("\"F.Cu\"") && sxy[0].min(exy[0]) < 61.0 && sxy[0].max(exy[0]) > 58.8 && sxy[1].min(exy[1]) < 6.0 && sxy[1].max(exy[1]) > 3.5)
                                || (net == 229 && blk.contains("\"F.Cu\"") && sxy[0].min(exy[0]) < 50.2 && sxy[0].max(exy[0]) > 45.2 && sxy[1].min(exy[1]) < 22.0 && sxy[1].max(exy[1]) > 20.8);
                            for &(ox, oy, onet) in &old_pad_pts {
                                if net == onet && ((sxy[0]-ox).hypot(sxy[1]-oy) < 0.45 || (exy[0]-ox).hypot(exy[1]-oy) < 0.45) {
                                    drop_me = true; break;
                                }
                            }
                            if !drop_me {
                                for &(ox, oy, onet) in &dropped_j7_vias {
                                    if net == onet && ((sxy[0]-ox).hypot(sxy[1]-oy) < 0.05 || (exy[0]-ox).hypot(exy[1]-oy) < 0.05) {
                                        drop_me = true; break;
                                    }
                                }
                            }
                            if !drop_me {
                                for &(jx, jy, jnet) in &j7_pins {
                                    if net != jnet && pt_seg_dist(jx, jy, sxy[0], sxy[1], exy[0], exy[1]) < 1.15 {
                                        drop_me = true; break;
                                    }
                                }
                            }
                            if !drop_me {
                                // Strip pre-existing clearance stubs near J5/F1/J7 + orphaned VIN stub
                                let (sx, sy, ex, ey) = (sxy[0], sxy[1], exy[0], exy[1]);
                                if net == 13 && blk.contains("\"F.Cu\"") && ((sx - 30.725).hypot(sy - 6.55) < 0.5 || (ex - 30.725).hypot(ey - 6.55) < 0.5) { drop_me = true; }
                                if blk.contains("\"F.Cu\"") && ((sx - 33.225).hypot(sy - 4.75) < 0.4 || (ex - 33.225).hypot(ey - 4.75) < 0.4) { drop_me = true; }
                                if blk.contains("\"F.Cu\"") && sx > 37.8 && sx < 42.6 && sy > 20.8 && sy < 21.5 && ex > 37.8 && ex < 42.6 && ey > 20.8 && ey < 21.5 { drop_me = true; }
                                if blk.contains("\"F.Cu\"") && ((sx - 51.9).hypot(sy - 23.55) < 0.25 || (ex - 51.9).hypot(ey - 23.55) < 0.25) { drop_me = true; }
                                if blk.contains("\"In6.Cu\"") && sx > 73.8 && sx < 75.4 && sy > 11.5 && sy < 13.2 && ex > 73.8 && ex < 75.4 && ey > 11.5 && ey < 13.2 { drop_me = true; }
                            }
                            if drop_me {
                                cleaned.push_str(&new_text[last_c..p]);
                                last_c = end;
                                dropped_segs += 1;
                                p = end; continue;
                            }
                            let (mut sx, mut sy, mut ex, mut ey) = (sxy[0], sxy[1], exy[0], exy[1]);
                            let mut changed = false;
                            for &(ox, oy, nx, ny, vnet) in &snap_map {
                                if net == vnet {
                                    if (sx - ox).hypot(sy - oy) < 0.03 { sx = nx; sy = ny; changed = true; }
                                    if (ex - ox).hypot(ey - oy) < 0.03 { ex = nx; ey = ny; changed = true; }
                                }
                            }
                            if changed {
                                cleaned.push_str(&new_text[last_c..p]);
                                if (sx - ex).hypot(sy - ey) >= 0.01 {
                                    let mut nb = blk.to_string();
                                    let s0 = nb.find("(start ").unwrap();
                                    let s1 = nb[s0..].find(')').unwrap() + s0 + 1;
                                    nb.replace_range(s0..s1, &format!("(start {:.4} {:.4})", sx, sy));
                                    let e0 = nb.find("(end ").unwrap();
                                    let e1 = nb[e0..].find(')').unwrap() + e0 + 1;
                                    nb.replace_range(e0..e1, &format!("(end {:.4} {:.4})", ex, ey));
                                    cleaned.push_str(&nb);
                                    kept_segs.push((sx, sy, ex, ey, net));
                                    snapped_segs += 1;
                                }
                                last_c = end;
                                p = end; continue;
                            }
                            kept_segs.push((sxy[0], sxy[1], exy[0], exy[1], net));
                        }
                    }
                    p = end; continue;
                }
            }
            p += 1;
        }
        cleaned.push_str(&new_text[last_c..]);
    }
    println!("Dropped {} colliding/old segments, snapped {} segments", dropped_segs, snapped_segs);

    // 5. Add collision-free multi-via HV stitching on P2_SH (118) and P5_SH (178)
    let mut stitch_vias_str = String::new();
    let mut kept_vias: Vec<(f64, f64, usize)> = vias.iter().enumerate()
        .filter(|(idx, _)| !drop_via_idx.contains(idx))
        .map(|(_, v)| (v.x, v.y, v.net)).collect();
    let sh_targets: [(usize, &str, f64, f64, f64, f64); 2] = [
        (118, "P2_SH", 21.5, 25.5, 36.2, 39.2), // around Q12 (23.0, 37.1) & RS12 (24.24, 37.98)
        (178, "P5_SH", 60.5, 66.0, 45.0, 48.2), // around Q15 (59.6, 44.5) & RS15 (66.78, 49.07)
    ];
    for &(net_id, name, x0, x1, y0, y1) in &sh_targets {
        let mut added = 0;
        let mut y = y0;
        while y <= y1 && added < 6 {
            let mut x = x0;
            while x <= x1 && added < 6 {
                let mut ok = true;
                for &(vx, vy, vnet) in &kept_vias {
                    let min_d = if vnet == net_id { 0.72 } else { 0.85 };
                    if (vx - x).hypot(vy - y) < min_d { ok = false; break; }
                }
                if ok {
                    for &(sx, sy, ex, ey, snet) in &kept_segs {
                        if snet != net_id && pt_seg_dist(x, y, sx, sy, ex, ey) < 0.65 {
                            ok = false; break;
                        }
                    }
                }
                if ok {
                    stitch_vias_str.push_str(&format!(
                        "\t(via (at {:.3} {:.3}) (size 0.6) (drill 0.3) (layers \"F.Cu\" \"B.Cu\") (net {}) (uuid \"00000000-0000-0000-0000-0000sh{:03}{:02}\"))\n",
                        x, y, net_id, net_id, added
                    ));
                    kept_vias.push((x, y, net_id));
                    added += 1;
                }
                x += 0.40;
            }
            y += 0.40;
        }
        println!("Added {} stitching vias on {} (net {})", added, name, net_id);
    }

    // 6. Build J7, Q7, R90 footprints + J7 silkscreen note
    let j7_fp = r#"	(footprint "Connector_PinSocket_2.54mm:PinSocket_2x04_P2.54mm_Vertical"
		(layer "F.Cu")
		(uuid "00000000-0000-0000-0000-00000000a700")
		(at 73.50 9.00)
		(descr "Samtec ESW-104-12-x-D 2x4 2.54mm THT vertical female stacking header (11.05mm body, klik HAT)")
		(property "Reference" "J7"
			(at 3.81 -2.0 0)
			(layer "F.SilkS")
			(uuid "00000000-0000-0000-0000-00000000a701")
			(effects (font (size 0.8 0.8) (thickness 0.14)))
		)
		(property "Value" "ESW-104-12-x-D (klik HAT)"
			(at 3.81 4.5 0)
			(layer "F.Fab")
			(uuid "00000000-0000-0000-0000-00000000a702")
			(effects (font (size 0.8 0.8) (thickness 0.12)))
		)
		(fp_rect (start -1.27 -1.27) (end 8.89 3.81) (stroke (width 0.12) (type solid)) (fill none) (layer "F.SilkS") (uuid "00000000-0000-0000-0000-00000000a703"))
		(fp_rect (start -1.27 -1.27) (end 8.89 3.81) (stroke (width 0.10) (type solid)) (fill none) (layer "F.Fab") (uuid "00000000-0000-0000-0000-00000000a704"))
		(fp_rect (start -1.52 -1.48) (end 9.14 4.06) (stroke (width 0.05) (type solid)) (fill none) (layer "F.CrtYd") (uuid "00000000-0000-0000-0000-00000000a705"))
		(fp_circle (center -1.85 0) (end -1.65 0) (stroke (width 0.25) (type solid)) (fill solid) (layer "F.SilkS") (uuid "00000000-0000-0000-0000-00000000a706"))
		(pad "1" thru_hole rect (at 0 0) (size 1.45 1.45) (drill 1.0) (layers "*.Cu" "*.Mask") (net 40 "GND") (uuid "00000000-0000-0000-0000-00000000a711"))
		(pad "2" thru_hole oval (at 0 2.54) (size 1.45 1.45) (drill 1.0) (layers "*.Cu" "*.Mask") (net 240 "STOP_NC") (uuid "00000000-0000-0000-0000-00000000a712"))
		(pad "3" thru_hole oval (at 2.54 0) (size 1.45 1.45) (drill 1.0) (layers "*.Cu" "*.Mask") (net 14 "BTN_PWR") (uuid "00000000-0000-0000-0000-00000000a713"))
		(pad "4" thru_hole oval (at 2.54 2.54) (size 1.45 1.45) (drill 1.0) (layers "*.Cu" "*.Mask") (net 2 "+5V") (uuid "00000000-0000-0000-0000-00000000a714"))
		(pad "5" thru_hole oval (at 5.08 0) (size 1.45 1.45) (drill 1.0) (layers "*.Cu" "*.Mask") (net 63 "I2C_SDA") (uuid "00000000-0000-0000-0000-00000000a715"))
		(pad "6" thru_hole oval (at 5.08 2.54) (size 1.45 1.45) (drill 1.0) (layers "*.Cu" "*.Mask") (net 62 "I2C_SCL") (uuid "00000000-0000-0000-0000-00000000a716"))
		(pad "7" thru_hole oval (at 7.62 0) (size 1.45 1.45) (drill 1.0) (layers "*.Cu" "*.Mask") (net 13 "PANEL_INT") (uuid "00000000-0000-0000-0000-00000000a717"))
		(pad "8" thru_hole oval (at 7.62 2.54) (size 1.45 1.45) (drill 1.0) (layers "*.Cu" "*.Mask") (net 241 "ARM_STAT") (uuid "00000000-0000-0000-0000-00000000a718"))
	)
	(gr_text "SHUNT 1-2 = RUN w/o klik"
		(at 77.3 14.50 0)
		(layer "F.SilkS")
		(uuid "00000000-0000-0000-0000-00000000a799")
		(effects (font (size 0.8 0.8) (thickness 0.14)))
	)
"#;

    let mut q7_fp = q6_template.clone()
        .replace("\"Q6\"", "\"Q7\"")
        .replace("2N7002 (STOP kill)", "2N7002 (NC fail-safe STOP inverter)")
        .replace("(at 29.3 2.9)", "(at 28.50 43.40)");
    {
        let mut out = String::new();
        for l in q7_fp.lines() {
            if l.trim().starts_with("(pad \"1\"") {
                if let Some(np) = l.find("(net ") {
                    let ne = l[np..].find(')').unwrap() + np + 1;
                    let mut s = l.to_string(); s.replace_range(np..ne, "(net 240 \"STOP_NC\")");
                    out.push_str(&s); out.push('\n'); continue;
                }
            } else if l.trim().starts_with("(pad \"2\"") {
                if let Some(np) = l.find("(net ") {
                    let ne = l[np..].find(')').unwrap() + np + 1;
                    let mut s = l.to_string(); s.replace_range(np..ne, "(net 40 \"GND\")");
                    out.push_str(&s); out.push('\n'); continue;
                }
            } else if l.trim().starts_with("(pad \"3\"") {
                if let Some(np) = l.find("(net ") {
                    let ne = l[np..].find(')').unwrap() + np + 1;
                    let mut s = l.to_string(); s.replace_range(np..ne, "(net 204 \"STOP_PRE\")");
                    out.push_str(&s); out.push('\n'); continue;
                }
            } else if l.contains("(uuid ") {
                out.push_str(&l.replace("0000000001b", "00000000e7b")); out.push('\n'); continue;
            }
            out.push_str(l); out.push('\n');
        }
        q7_fp = format!("\t{}\n", out.trim_start());
    }

    let mut r90_fp = r38_template.clone()
        .replace("\"R38\"", "\"R90\"")
        .replace("2.2k (MDIO pull-up)", "100k (NC STOP_NC fail-safe pull-up)")
        .replace("(at 74 9.5 270)", "(at 47.20 1.60)").replace("\"B.", "\"F.").replace("(justify mirror)", "").replace(" mirror)", ")")
        .replace(" 270)", ")");
    {
        let mut out = String::new();
        for l in r90_fp.lines() {
            if l.trim().starts_with("(pad \"1\"") {
                if let Some(np) = l.find("(net ") {
                    let ne = l[np..].find(')').unwrap() + np + 1;
                    let mut s = l.to_string(); s.replace_range(np..ne, "(net 1 \"+3V3\")");
                    out.push_str(&s); out.push('\n'); continue;
                }
            } else if l.trim().starts_with("(pad \"2\"") {
                if let Some(np) = l.find("(net ") {
                    let ne = l[np..].find(')').unwrap() + np + 1;
                    let mut s = l.to_string(); s.replace_range(np..ne, "(net 240 \"STOP_NC\")");
                    out.push_str(&s); out.push('\n'); continue;
                }
            } else if l.contains("(uuid ") {
                out.push_str(&l.replace("00000000023", "00000000f90")); out.push('\n'); continue;
            }
            out.push_str(l); out.push('\n');
        }
        r90_fp = format!("\t{}\n", out.trim_start());
    }

    let close_pos = cleaned.rfind(')').expect("closing paren");
    cleaned.insert_str(close_pos, &format!("\n{}{}{}{}\n", j7_fp, q7_fp, r90_fp, stitch_vias_str));

    fs::write("/tmp/nerv_card_prezone.kicad_pcb", cleaned).unwrap();
    println!("Wrote /tmp/nerv_card_prezone.kicad_pcb");
}
