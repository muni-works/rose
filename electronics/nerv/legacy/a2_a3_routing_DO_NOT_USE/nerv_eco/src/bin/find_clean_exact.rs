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

    // Exact Q3 & F1 pads from a1
    for r in ["Q3", "F1"] {
        let f = a1.footprints.iter().find(|f| f.reference == r).unwrap();
        for p in &f.pads {
            let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
            let (hx, hy) = pad_hx_hy(f, p);
            println!("{} pad {} net={:?} x=[{:.2}..{:.2}] y=[{:.2}..{:.2}]", r, p.number, p.net, pos.x-hx, pos.x+hx, pos.y-hy, pos.y+hy);
        }
    }

    let via_margin = |x: f64, y: f64| -> f64 {
        let mut m = 999.0_f64;
        for t in &a1.traces {
            if matches!(t.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
            let req = if is_hv(&t.net) { 0.205 } else { 0.105 };
            m = m.min(dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) - t.width * 0.5 - 0.175 - req);
        }
        for v in &a1.vias {
            if matches!(v.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
            let req = if is_hv(&v.net) { 0.205 } else { 0.105 };
            m = m.min((x - v.position.x).hypot(y - v.position.y) - v.diameter * 0.5 - 0.175 - req);
        }
        for f in &a1.footprints {
            for p in &f.pads {
                if !p.layers.iter().any(|l| l.is_copper()) { continue; }
                let net = p.net.as_deref().unwrap_or("");
                if matches!(net, "HS_INP" | "HS_INP_G") { continue; }
                let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                let (hx, hy) = pad_hx_hy(f, p);
                // Real Q3 Pad 2 custom copper extends y=7.35..10.15, Q3 Pad 3 extends y=12.65..20.65!
                let (hx, hy) = if f.reference == "Q3" && p.number == "2" { (4.05, 1.45) }
                    else if f.reference == "Q3" && p.number == "3" { (4.55, 4.10) }
                    else { (hx, hy) };
                let (px, py) = if f.reference == "Q3" && p.number == "2" { (53.90, 8.75) }
                    else if f.reference == "Q3" && p.number == "3" { (54.50, 16.65) }
                    else { (pos.x, pos.y) };
                let copper_req: f64 = if is_hv(net) { 0.205 } else { 0.105 };
                let needed = (0.175_f64 + copper_req).max(0.075 + 0.195);
                m = m.min(((x - px).abs() - hx).max(0.0).hypot(((y - py).abs() - hy).max(0.0)) - needed);
            }
        }
        m
    };

    // Print why each unused U7 pin + each U2 slot is blocked or clean!
    println!("\n=== Top 12 unused U7 pins (even if slightly tight) ===");
    let u7 = a1.footprints.iter().find(|f| f.reference == "U7").unwrap();
    let used: HashSet<String> = a2.footprints.iter().find(|f| f.reference == "U7").unwrap()
        .pads.iter().filter(|p| p.net.as_deref().map_or(false, |n| !n.is_empty() && !n.starts_with("~nc~") && n != "HS_INP" && n != "HS_INP_G"))
        .map(|p| p.number.clone()).collect();
    let mut u7_all = Vec::new();
    for p in &u7.pads {
        if used.contains(&p.number) { continue; }
        let pos = vcad_ecad_pcb::geometry::pad_world_position(u7, p);
        let (dx, dy) = (pos.x - u7.position.x, pos.y - u7.position.y);
        let (ux, uy) = if dx.abs() > dy.abs() { (dx.signum(), 0.0) } else { (0.0, dy.signum()) };
        let mut best = (-999.0_f64, 0.0, 0.0, -999.0, -999.0);
        for step in 9..=32 {
            let d = step as f64 * 0.1;
            let vx = pos.x + ux * d; let vy = pos.y + uy * d;
            let vm = via_margin(vx, vy);
            let mut sm = 999.0_f64;
            for t in &a1.traces {
                if t.layer != PcbLayer::BCu || matches!(t.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
                for k in 1..=10 {
                    let u = k as f64 / 10.0;
                    let sx = pos.x + u * (vx - pos.x); let sy = pos.y + u * (vy - pos.y);
                    let req = if is_hv(&t.net) { 0.205 } else { 0.105 };
                    sm = sm.min(dist_pt_seg(sx, sy, t.start.x, t.start.y, t.end.x, t.end.y) - t.width*0.5 - 0.05 - req);
                }
            }
            for v in &a1.vias {
                if matches!(v.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
                for k in 1..=10 {
                    let u = k as f64 / 10.0;
                    let sx = pos.x + u * (vx - pos.x); let sy = pos.y + u * (vy - pos.y);
                    let req = if is_hv(&v.net) { 0.205 } else { 0.105 };
                    sm = sm.min((sx-v.position.x).hypot(sy-v.position.y) - v.diameter*0.5 - 0.05 - req);
                }
            }
            let sc = vm.min(sm);
            if sc > best.0 { best = (sc, vx, vy, vm, sm); }
        }
        u7_all.push((best.0, p.number.clone(), pos.x, pos.y, best.1, best.2, best.3, best.4));
    }
    u7_all.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    for c in u7_all.iter().take(12) {
        println!("  U7.{:<3} pad=({:5.2},{:5.2}) -> via=({:5.2},{:5.2}) vm={:+.3} sm={:+.3}", c.1, c.2, c.3, c.4, c.5, c.6, c.7);
    }

    // 2) Top 15 U2 via slots in x=50.5..58.0, y=3.5..12.6
    println!("\n=== Top 15 U2 via slots (x=50.5..58.0, y=3.5..12.6) ===");
    let mut slots = Vec::new();
    for ix in 505..=580 {
        for iy in 35..=126 {
            let x = ix as f64 * 0.1; let y = iy as f64 * 0.1;
            let vm = via_margin(x, y);
            slots.push((vm, x, y));
        }
    }
    slots.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let mut kept: Vec<(f64, f64, f64)> = Vec::new();
    for s in slots {
        if kept.iter().all(|k| (k.1 - s.1).hypot(k.2 - s.2) >= 0.55) {
            kept.push(s);
            if kept.len() >= 15 { break; }
        }
    }
    for s in &kept {
        println!("  via=({:5.2},{:5.2}) margin={:+.3}", s.1, s.2, s.0);
    }
}
