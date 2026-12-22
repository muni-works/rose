use std::collections::HashSet;
use vcad_ir::ecad::{PadShape, PcbLayer};

fn dist_pt_seg(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = bx - ax; let dy = by - ay;
    let l2 = dx * dx + dy * dy;
    if l2 < 1e-12 { return (px - ax).hypot(py - ay); }
    let t = (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0);
    (px - (ax + t * dx)).hypot(py - (ay + t * dy))
}

fn pad_hx_hy(f: &vcad_ir::ecad::Footprint, p: &vcad_ir::ecad::Pad) -> (f64, f64) {
    let (w, h) = match p.shape {
        PadShape::Circle { diameter } => (diameter, diameter),
        PadShape::Rect { width, height } | PadShape::Oval { width, height } | PadShape::RoundRect { width, height, .. } => (width, height),
        PadShape::Custom { .. } => (1.0, 1.0),
    };
    let ang = (f.rotation + p.rotation).to_radians();
    let (s, c) = (ang.sin().abs(), ang.cos().abs());
    (0.5 * (w * c + h * s), 0.5 * (w * s + h * c))
}

fn is_hv(net: &str) -> bool {
    matches!(net, "VBUS48" | "VIN" | "VIN_F" | "VIN_S" | "BK1_SW" | "BK1_BST" | "HS_G" | "HS_BST" | "HS_SRC" | "Q3_G")
        || net.ends_with("_OUT") || net.ends_with("_SN") || net.ends_with("_SNN") || net.ends_with("_G") || net.ends_with("_GB")
}

fn main() {
    let a1_text = std::fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap();
    let a1 = vcad_ecad_symbols::kicad_pcb::parse_kicad_pcb(&a1_text).unwrap();
    let a2_doc: vcad_ir::Document = serde_json::from_str(&std::fs::read_to_string("/tmp/nerv_a2.vcad").unwrap()).unwrap();
    let a2 = a2_doc.pcb.unwrap();

    // Check exact Q3 and F1 pad extents
    for r in ["Q3", "F1", "U7", "U2", "U3", "U14", "L1", "C12", "Q7", "R85", "R86", "C89", "C90"] {
        if let Some(f) = a1.footprints.iter().find(|f| f.reference == r).or_else(|| a2.footprints.iter().find(|f| f.reference == r)) {
            let mut xmin = 1e9_f64; let mut xmax = -1e9_f64; let mut ymin = 1e9_f64; let mut ymax = -1e9_f64;
            for p in &f.pads {
                let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                let (hx, hy) = pad_hx_hy(f, p);
                xmin = xmin.min(pos.x - hx); xmax = xmax.max(pos.x + hx);
                ymin = ymin.min(pos.y - hy); ymax = ymax.max(pos.y + hy);
            }
            println!("{r:4} front={:<5} pos=({:5.2},{:5.2}) rot={:5.1} pads=[{:.2}..{:.2}, {:.2}..{:.2}]",
                f.front, f.position.x, f.position.y, f.rotation, xmin, xmax, ymin, ymax);
        }
    }

    // All-layer via clearance against EVERY trace, via, and EVERY pad (both F.Cu & B.Cu)
    let via_margin = |x: f64, y: f64, ignore_nets: &[&str]| -> f64 {
        let mut m = 999.0_f64;
        for t in &a1.traces {
            if ignore_nets.contains(&t.net.as_str()) { continue; }
            let req = if is_hv(&t.net) { 0.21 } else { 0.11 };
            let d = dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) - t.width * 0.5 - 0.175 - req;
            m = m.min(d);
        }
        for v in &a1.vias {
            if ignore_nets.contains(&v.net.as_str()) { continue; }
            let req = if is_hv(&v.net) { 0.21 } else { 0.11 };
            let d = (x - v.position.x).hypot(y - v.position.y) - v.diameter * 0.5 - 0.175 - req;
            m = m.min(d);
        }
        for f in &a2.footprints {
            if f.reference == "R84" { continue; }
            for p in &f.pads {
                let net = p.net.as_deref().unwrap_or("");
                if ignore_nets.contains(&net) { continue; }
                let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                let (hx, hy) = pad_hx_hy(f, p);
                // KiCad checks: copper edge-to-edge (r_via=0.175 + 0.10/0.20) AND hole-to-copper (r_drill=0.075 + 0.19) AND mask bridge (r_via+0.05 = 0.225 -> pad+0.05)
                let copper_req: f64 = if is_hv(net) { 0.21 } else { 0.11 };
                let needed = (0.175_f64 + copper_req).max(0.075 + 0.20);
                let d = ((x - pos.x).abs() - hx).max(0.0).hypot(((y - pos.y).abs() - hy).max(0.0)) - needed;
                m = m.min(d);
            }
        }
        // Check real a1 Q3/F1 custom pad boxes
        for f in &a1.footprints {
            if !matches!(f.reference.as_str(), "Q3" | "F1") { continue; }
            for p in &f.pads {
                let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                let (hx, hy) = pad_hx_hy(f, p);
                let d = ((x - pos.x).abs() - (hx + 0.25)).max(0.0).hypot(((y - pos.y).abs() - (hy + 0.25)).max(0.0)) - (0.175 + 0.21);
                m = m.min(d);
            }
        }
        m
    };

    // 1) Find clean R84 placement on B.Cu or F.Cu near U14 (29.0, 42.5) / L1 / C89 / C90
    println!("\n=== Clean R84 (0603) placements ===");
    let mut r84_cands = Vec::new();
    for &front in &[false, true] {
        for &rot in &[0.0_f64, 90.0] {
            let (cw, ch) = if rot == 0.0 { (1.85, 0.95) } else { (0.95, 1.85) }; // generous half-courtyard (3.7x1.9)
            let layer = if front { PcbLayer::FCu } else { PcbLayer::BCu };
            for ix in 160..=360 {
                if ix % 5 != 0 { continue; }
                for iy in 350..=525 {
                    if iy % 5 != 0 { continue; }
                    let x = ix as f64 * 0.1; let y = iy as f64 * 0.1;
                    let mut ok = true;
                    let mut min_clr = 999.0_f64;
                    // Check courtyard vs all same-side footprints + THT pads
                    for f in &a2.footprints {
                        if f.reference == "R84" { continue; }
                        for p in &f.pads {
                            let same_side = f.front == front || p.layers.contains(&layer);
                            if !same_side { continue; }
                            let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                            let (hx, hy) = pad_hx_hy(f, p);
                            let dx = ((x - pos.x).abs() - (cw + hx)).max(0.0);
                            let dy = ((y - pos.y).abs() - (ch + hy)).max(0.0);
                            let d = dx.hypot(dy);
                            if d < 0.35 { ok = false; break; }
                            min_clr = min_clr.min(d);
                        }
                        if !ok { break; }
                    }
                    if !ok { continue; }
                    // Check zero trace/via hit on this layer
                    for t in &a1.traces {
                        if t.layer != layer { continue; }
                        // sample 10 points along segment
                        for k in 0..=8 {
                            let u = k as f64 / 8.0;
                            let px = t.start.x + u * (t.end.x - t.start.x);
                            let py = t.start.y + u * (t.end.y - t.start.y);
                            let dx = ((px - x).abs() - (cw - 0.35)).max(0.0);
                            let dy = ((py - y).abs() - (ch - 0.25)).max(0.0);
                            let d = dx.hypot(dy) - t.width * 0.5;
                            if d < 0.25 { ok = false; break; }
                            min_clr = min_clr.min(d);
                        }
                        if !ok { break; }
                    }
                    if !ok { continue; }
                    for v in &a1.vias {
                        let dx = ((v.position.x - x).abs() - (cw - 0.35)).max(0.0);
                        let dy = ((v.position.y - y).abs() - (ch - 0.25)).max(0.0);
                        let d = dx.hypot(dy) - v.diameter * 0.5;
                        if d < 0.25 { ok = false; break; }
                        min_clr = min_clr.min(d);
                    }
                    if ok {
                        let dist_c90 = (x - 29.0).hypot(y - 45.0);
                        r84_cands.push((dist_c90, front, rot, x, y, min_clr));
                    }
                }
            }
        }
    }
    r84_cands.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    for c in r84_cands.iter().take(10) {
        println!("  front={:<5} rot={:4.0} pos=({:5.2},{:5.2}) dist_u14={:.2} clr={:.3}", c.1, c.2, c.3, c.4, c.0, c.5);
    }

    // 2) Find ALL unused U7 pins whose B.Cu escape stub + all-layer via is 100% clean (margin >= 0.05)
    println!("\n=== Clean ALL-LAYER unused U7 pins ===");
    let u7 = a1.footprints.iter().find(|f| f.reference == "U7").unwrap();
    let used_in_a2: HashSet<String> = a2.footprints.iter().find(|f| f.reference == "U7").unwrap()
        .pads.iter().filter(|p| p.net.as_deref().map_or(false, |n| !n.is_empty() && !n.starts_with("~nc~") && n != "HS_INP" && n != "HS_INP_G"))
        .map(|p| p.number.clone()).collect();
    let mut u7_cands = Vec::new();
    for p in &u7.pads {
        if used_in_a2.contains(&p.number) { continue; }
        let pos = vcad_ecad_pcb::geometry::pad_world_position(u7, p);
        // Escape direction outward from U7 center
        let (dx, dy) = (pos.x - u7.position.x, pos.y - u7.position.y);
        let (ux, uy) = if dx.abs() > dy.abs() { (dx.signum(), 0.0) } else { (0.0, dy.signum()) };
        for step in 12..=30 {
            let dist = step as f64 * 0.1;
            let vx = pos.x + ux * dist;
            let vy = pos.y + uy * dist;
            let vm = via_margin(vx, vy, &["HS_INP", "HS_INP_G"]);
            if vm < 0.03 { continue; }
            // Check B.Cu stub from pos to (vx, vy)
            let mut sm = 999.0_f64;
            for t in &a1.traces {
                if t.layer != PcbLayer::BCu || matches!(t.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
                for k in 1..=10 {
                    let u = k as f64 / 10.0;
                    let sx = pos.x + u * (vx - pos.x);
                    let sy = pos.y + u * (vy - pos.y);
                    let req = if is_hv(&t.net) { 0.21 } else { 0.11 };
                    sm = sm.min(dist_pt_seg(sx, sy, t.start.x, t.start.y, t.end.x, t.end.y) - t.width * 0.5 - 0.05 - req);
                }
            }
            for v in &a1.vias {
                if matches!(v.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
                for k in 1..=10 {
                    let u = k as f64 / 10.0;
                    let sx = pos.x + u * (vx - pos.x);
                    let sy = pos.y + u * (vy - pos.y);
                    let req = if is_hv(&v.net) { 0.21 } else { 0.11 };
                    sm = sm.min((sx - v.position.x).hypot(sy - v.position.y) - v.diameter * 0.5 - 0.05 - req);
                }
            }
            if sm >= 0.03 {
                u7_cands.push((p.number.clone(), pos.x, pos.y, vx, vy, vm, sm));
                break;
            }
        }
    }
    u7_cands.sort_by(|a, b| (b.5.min(b.6)).partial_cmp(&(a.5.min(a.6))).unwrap());
    for c in u7_cands.iter().take(15) {
        println!("  U7.{:<3} pad=({:5.2},{:5.2}) -> via=({:5.2},{:5.2}) via_margin=+{:.3} stub_margin=+{:.3}",
            c.0, c.1, c.2, c.3, c.4, c.5, c.6);
    }

    // 3) Find ALL clean all-layer via slots near U2 (x=47..60, y=2.5..13.5) for HS_INP & HS_INP_G
    println!("\n=== Clean ALL-LAYER via slots near U2 (x=47..60, y=2.5..13.5) ===");
    let mut u2_slots = Vec::new();
    for ix in 470..=600 {
        for iy in 25..=135 {
            let x = ix as f64 * 0.1; let y = iy as f64 * 0.1;
            let vm = via_margin(x, y, &["HS_INP", "HS_INP_G"]);
            if vm >= 0.0 {
                u2_slots.push((vm, x, y));
            }
        }
    }
    u2_slots.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let mut kept: Vec<(f64, f64, f64)> = Vec::new();
    for s in u2_slots {
        if kept.iter().all(|k| (k.1 - s.1).hypot(k.2 - s.2) >= 0.65) {
            kept.push(s);
            if kept.len() >= 15 { break; }
        }
    }
    for s in &kept {
        println!("  via=({:5.2},{:5.2}) all_layer_margin=+{:.3}", s.1, s.2, s.0);
    }
}
