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
    matches!(net, "VBUS48" | "VIN" | "VIN_F" | "VIN_S" | "VIN_RAW" | "BK1_SW" | "P1_OUT" | "P2_OUT" | "P3_OUT" | "P4_OUT" | "P5_OUT")
}

fn main() {
    let a1_text = std::fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap();
    let a1 = vcad_ecad_symbols::kicad_pcb::parse_kicad_pcb(&a1_text).unwrap();
    let a2_doc: vcad_ir::Document = serde_json::from_str(&std::fs::read_to_string("/tmp/nerv_a2.vcad").unwrap()).unwrap();
    let a2 = a2_doc.pcb.unwrap();

    // What is near (52.20, 4.80) in a1?
    println!("Near (52.20, 4.80):");
    for t in &a1.traces {
        let d = dist_pt_seg(52.20, 4.80, t.start.x, t.start.y, t.end.x, t.end.y) - t.width*0.5 - 0.175;
        if d < 0.25 { println!("  trace {} {:?} w={:.2} d={:.3}", t.net, t.layer, t.width, d); }
    }
    for v in &a1.vias {
        let d = (52.20-v.position.x).hypot(4.80-v.position.y) - v.diameter*0.5 - 0.175;
        if d < 0.25 { println!("  via {} ({:.2},{:.2}) d={:.3}", v.net, v.position.x, v.position.y, d); }
    }

    // Check ALL unused U7 pins with inward escape (d = 0.8..3.5mm) skipping ONLY U7's own pad of same pin and checking actual blocker!
    let u7 = a1.footprints.iter().find(|f| f.reference == "U7").unwrap();
    let used: HashSet<String> = a2.footprints.iter().find(|f| f.reference == "U7").unwrap()
        .pads.iter().filter(|p| p.net.as_deref().map_or(false, |n| !n.is_empty() && !n.starts_with("~nc~") && n != "HS_INP" && n != "HS_INP_G"))
        .map(|p| p.number.clone()).collect();
    // Remember U7 pad size is 1.55 x 0.30 mm, so pad center is 0.775 mm from its tip; neighboring pads are 0.50 mm away -> inward stub MUST only be checked starting outside the pad tip, and neighboring U7 pads are only 0.20mm from pad centerline (which is fine because 0.50 pitch - 0.30 pad - 0.10 trace = 0.10 clearance? Wait: 0.50 - 0.15 - 0.05 = 0.30! That's 0.30mm from neighbor pad center, 0.15mm from neighbor pad edge >= 0.10!)
    println!("\n=== ALL unused U7 pins (checking neighbor U7 pads properly, +0.005 margin) ===");
    let via_margin = |x: f64, y: f64| -> (f64, String) {
        let mut m = 999.0_f64;
        let mut why = String::new();
        for t in &a1.traces {
            if matches!(t.net.as_str(), "HS_INP" | "HS_INP_G" | "INA_VBUS" | "NRST" | "STOP_Q" | "STOP_QN" | "STOP_PRE" | "STOP_CLR" | "BUS_CUT" | "PANEL_INT") { continue; }
            let req = if is_hv(&t.net) { 0.205 } else { 0.105 };
            let d = dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) - t.width * 0.5 - 0.175 - req;
            if d < m { m = d; why = format!("tr:{}:{:?}", t.net, t.layer); }
        }
        for v in &a1.vias {
            if matches!(v.net.as_str(), "HS_INP" | "HS_INP_G" | "INA_VBUS" | "NRST" | "STOP_Q" | "STOP_QN" | "STOP_PRE" | "STOP_CLR" | "BUS_CUT" | "PANEL_INT") { continue; }
            let req = if is_hv(&v.net) { 0.205 } else { 0.105 };
            let d = (x - v.position.x).hypot(y - v.position.y) - v.diameter * 0.5 - 0.175 - req;
            if d < m { m = d; why = format!("via:{}", v.net); }
        }
        for f in &a1.footprints {
            for p in &f.pads {
                if !p.layers.iter().any(|l| l.is_copper()) { continue; }
                let net = p.net.as_deref().unwrap_or("");
                if matches!(net, "HS_INP" | "HS_INP_G") { continue; }
                let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                let (hx, hy) = pad_hx_hy(f, p);
                let (hx, hy) = if f.reference == "Q3" && p.number == "2" { (4.05, 1.45) }
                    else if f.reference == "Q3" && p.number == "3" { (4.55, 4.10) }
                    else { (hx, hy) };
                let (px, py) = if f.reference == "Q3" && p.number == "2" { (53.90, 8.75) }
                    else if f.reference == "Q3" && p.number == "3" { (54.50, 16.65) }
                    else { (pos.x, pos.y) };
                let copper_req: f64 = if is_hv(net) { 0.205 } else { 0.105 };
                let needed = (0.175_f64 + copper_req).max(0.075 + 0.195);
                let d = ((x - px).abs() - hx).max(0.0).hypot(((y - py).abs() - hy).max(0.0)) - needed;
                if d < m { m = d; why = format!("pad:{}.{}({})", f.reference, p.number, net); }
            }
        }
        (m, why)
    };

    let mut u7_hits = Vec::new();
    for p in &u7.pads {
        if used.contains(&p.number) { continue; }
        let pos = vcad_ecad_pcb::geometry::pad_world_position(u7, p);
        let (dx, dy) = (pos.x - u7.position.x, pos.y - u7.position.y);
        let (ux, uy) = if dx.abs() > dy.abs() { (dx.signum(), 0.0) } else { (0.0, dy.signum()) };
        for &dir in &[1.0_f64, -1.0_f64] {
            for step in 12..=34 {
                let d = step as f64 * 0.1;
                let vx = pos.x + dir * ux * d; let vy = pos.y + dir * uy * d;
                let (vm, _) = via_margin(vx, vy);
                if vm < 0.01 { continue; }
                // Check B.Cu stub starting 0.85mm from pad center (past neighboring pads) to (vx, vy)
                let sx0 = pos.x + dir * ux * 0.85; let sy0 = pos.y + dir * uy * 0.85;
                let mut sm = 999.0_f64;
                for t in &a1.traces {
                    if t.layer != PcbLayer::BCu || matches!(t.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
                    for k in 0..=12 {
                        let u = k as f64 / 12.0;
                        let sx = sx0 + u * (vx - sx0); let sy = sy0 + u * (vy - sy0);
                        let req = if is_hv(&t.net) { 0.205 } else { 0.105 };
                        sm = sm.min(dist_pt_seg(sx, sy, t.start.x, t.start.y, t.end.x, t.end.y) - t.width*0.5 - 0.05 - req);
                    }
                }
                for v in &a1.vias {
                    if matches!(v.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
                    for k in 0..=12 {
                        let u = k as f64 / 12.0;
                        let sx = sx0 + u * (vx - sx0); let sy = sy0 + u * (vy - sy0);
                        let req = if is_hv(&v.net) { 0.205 } else { 0.105 };
                        sm = sm.min((sx-v.position.x).hypot(sy-v.position.y) - v.diameter*0.5 - 0.05 - req);
                    }
                }
                if sm >= 0.01 {
                    u7_hits.push((vm.min(sm), p.number.clone(), if dir > 0.0 { "OUT" } else { "IN " }, pos.x, pos.y, vx, vy, vm, sm));
                    break;
                }
            }
        }
    }
    u7_hits.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    for h in u7_hits.iter().take(15) {
        println!("  U7.{:<3} {} pad=({:5.2},{:5.2}) -> via=({:5.2},{:5.2}) vm=+{:.3} sm=+{:.3}", h.1, h.2, h.3, h.4, h.5, h.6, h.7, h.8);
    }

    // Also check clean U2 via slots (x=47..59, y=3..12.6) with actual via_margin!
    println!("\n=== Clean U2 via slots (ignoring ECO-ripped nets) ===");
    let mut slots = Vec::new();
    for ix in 470..=590 {
        for iy in 30..=126 {
            let x = ix as f64 * 0.1; let y = iy as f64 * 0.1;
            let (vm, _) = via_margin(x, y);
            if vm >= 0.01 { slots.push((vm, x, y)); }
        }
    }
    slots.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let mut kept: Vec<(f64, f64, f64)> = Vec::new();
    for s in slots {
        if kept.iter().all(|k| (k.1 - s.1).hypot(k.2 - s.2) >= 0.55) {
            kept.push(s);
            if kept.len() >= 18 { break; }
        }
    }
    for s in &kept {
        println!("  via=({:5.2},{:5.2}) vm=+{:.3}", s.1, s.2, s.0);
    }
}
