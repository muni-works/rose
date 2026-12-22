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
    // Print ALL B.Cu traces and ALL vias crossing y=7.6..10.5, x=46..54
    println!("B.Cu traces in x=46..54, y=7.6..10.5:");
    for t in &a1.traces {
        if t.layer != PcbLayer::BCu { continue; }
        let x0 = t.start.x.min(t.end.x); let x1 = t.start.x.max(t.end.x);
        let y0 = t.start.y.min(t.end.y); let y1 = t.start.y.max(t.end.y);
        if x1 >= 46.0 && x0 <= 54.0 && y1 >= 7.6 && y0 <= 10.5 {
            println!("  {} w={:.2} ({:.2},{:.2})->({:.2},{:.2})", t.net, t.width, t.start.x, t.start.y, t.end.x, t.end.y);
        }
    }
    println!("Vias in x=46..54, y=7.6..10.5:");
    for v in &a1.vias {
        if v.position.x >= 46.0 && v.position.x <= 54.0 && v.position.y >= 7.6 && v.position.y <= 10.5 {
            println!("  {} ({:.2},{:.2})", v.net, v.position.x, v.position.y);
        }
    }
    // Also check clean all-layer vias in x=45..54, y=3.5..9.5 KEEPING INA_VBUS!
    println!("Clean all-layer vias (KEEPING INA_VBUS) in x=45..54, y=3.5..9.5:");
    let mut slots = Vec::new();
    for ix in 450..=540 {
        for iy in 35..=95 {
            let x = ix as f64 * 0.1; let y = iy as f64 * 0.1;
            let mut m = 999.0_f64;
            for t in &a1.traces {
                if matches!(t.net.as_str(), "HS_INP" | "HS_INP_G" | "NRST" | "STOP_Q" | "STOP_QN" | "STOP_PRE" | "STOP_CLR" | "BUS_CUT" | "PANEL_INT") { continue; }
                let req = if is_hv(&t.net) { 0.205 } else { 0.105 };
                m = m.min(dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) - t.width*0.5 - 0.175 - req);
            }
            for v in &a1.vias {
                if matches!(v.net.as_str(), "HS_INP" | "HS_INP_G" | "NRST" | "STOP_Q" | "STOP_QN" | "STOP_PRE" | "STOP_CLR" | "BUS_CUT" | "PANEL_INT") { continue; }
                let req = if is_hv(&v.net) { 0.205 } else { 0.105 };
                m = m.min((x-v.position.x).hypot(y-v.position.y) - v.diameter*0.5 - 0.175 - req);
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
                    m = m.min(((x-px).abs()-hx).max(0.0).hypot(((y-py).abs()-hy).max(0.0)) - needed);
                }
            }
            if m >= 0.005 { slots.push((m, x, y)); }
        }
    }
    slots.sort_by(|a,b| b.0.partial_cmp(&a.0).unwrap());
    let mut kept: Vec<(f64,f64,f64)> = Vec::new();
    for s in slots {
        if kept.iter().all(|k| (k.1-s.1).hypot(k.2-s.2) >= 0.55) {
            kept.push(s);
            if kept.len() >= 12 { break; }
        }
    }
    for s in &kept { println!("  ({:5.2},{:5.2}) m=+{:.3}", s.1, s.2, s.0); }
}
