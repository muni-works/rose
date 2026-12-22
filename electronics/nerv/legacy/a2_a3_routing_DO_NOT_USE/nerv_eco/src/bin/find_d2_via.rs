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
fn main() {
    let pcb: vcad_ir::ecad::Pcb = serde_json::from_str(&std::fs::read_to_string("/tmp/nerv_eco_routed.pcb.json").unwrap()).unwrap();
    let mut best = Vec::new();
    for ix in 518..=555 {
        for iy in 7..=27 {
            let x = ix as f64 * 0.1; let y = iy as f64 * 0.1;
            let mut m = (y - 0.30 - 0.175).min(999.0);
            for t in &pcb.traces {
                if t.net == "INA_VBUS" { continue; }
                let d = dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) - t.width*0.5 - 0.175 - 0.11;
                m = m.min(d);
            }
            for v in &pcb.vias {
                if v.net == "INA_VBUS" { continue; }
                m = m.min((x-v.position.x).hypot(y-v.position.y) - v.diameter*0.5 - 0.175 - 0.11);
            }
            for f in &pcb.footprints {
                for p in &f.pads {
                    if !p.layers.iter().any(|l| l.is_copper()) { continue; }
                    if p.net.as_deref() == Some("INA_VBUS") { continue; }
                    let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                    let (hx, hy) = pad_hx_hy(f, p);
                    m = m.min(((x-pos.x).abs()-hx).max(0.0).hypot(((y-pos.y).abs()-hy).max(0.0)) - 0.285);
                }
            }
            // Also check In6.Cu straight line to (53.591789, 3.479289)
            let mut m6 = 999.0_f64;
            for t in &pcb.traces {
                if t.layer != PcbLayer::In6Cu || t.net == "INA_VBUS" { continue; }
                for k in 0..=12 {
                    let u = k as f64 / 12.0;
                    let sx = x + u*(53.591789 - x); let sy = y + u*(3.479289 - y);
                    m6 = m6.min(dist_pt_seg(sx, sy, t.start.x, t.start.y, t.end.x, t.end.y) - t.width*0.5 - 0.05 - 0.11);
                }
            }
            for v in &pcb.vias {
                if v.net == "INA_VBUS" { continue; }
                for k in 0..=12 {
                    let u = k as f64 / 12.0;
                    let sx = x + u*(53.591789 - x); let sy = y + u*(3.479289 - y);
                    m6 = m6.min((sx-v.position.x).hypot(sy-v.position.y) - v.diameter*0.5 - 0.05 - 0.11);
                }
            }
            // Also check B.Cu straight line from D2.1 (53.35, 2.15) to (x, y)
            let mut mb = 999.0_f64;
            for t in &pcb.traces {
                if t.layer != PcbLayer::BCu || t.net == "INA_VBUS" { continue; }
                for k in 0..=12 {
                    let u = k as f64 / 12.0;
                    let sx = 53.35 + u*(x - 53.35); let sy = 2.15 + u*(y - 2.15);
                    mb = mb.min(dist_pt_seg(sx, sy, t.start.x, t.start.y, t.end.x, t.end.y) - t.width*0.5 - 0.05 - 0.11);
                }
            }
            let sc = m.min(m6).min(mb);
            if sc >= 0.01 { best.push((sc, x, y, m, m6, mb)); }
        }
    }
    best.sort_by(|a,b| b.0.partial_cmp(&a.0).unwrap());
    for b in best.iter().take(8) {
        println!("  ({:5.2},{:5.2}) vm=+{:.3} in6=+{:.3} bcu=+{:.3}", b.1, b.2, b.3, b.4, b.5);
    }
}
