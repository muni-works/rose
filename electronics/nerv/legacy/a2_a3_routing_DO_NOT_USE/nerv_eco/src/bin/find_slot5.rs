use std::fs;
use vcad_ir::ecad::{PadShape, Pcb, PcbLayer};

fn dist_pt_seg(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = bx - ax; let dy = by - ay;
    let l2 = dx*dx + dy*dy;
    let t = if l2 < 1e-12 { 0.0 } else { (((px-ax)*dx + (py-ay)*dy)/l2).clamp(0.0, 1.0) };
    (px - (ax + t*dx)).hypot(py - (ay + t*dy))
}

fn main() -> anyhow::Result<()> {
    let pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_eco_routed.pcb.json")?)?;
    // Check clean via slots ignoring HS_INP & HS_INP_G (so we can pick TWO slots near U2, both strictly outside Q3 Pad 2 y>=7.05)
    let mut slots = Vec::new();
    for ix in 495..=560 {
        for iy in 50..=72 {
            let x = ix as f64 * 0.1;
            let y = iy as f64 * 0.1;
            if y > 7.05 && x >= 49.5 && x <= 58.3 { continue; } // Q3 Pad 2 on F.Cu starts at y=7.35 -> keep 0.30 mm margin -> y<=7.05
            let mut min_t = 999.0_f64;
            for t in &pcb.traces {
                if matches!(t.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
                let d = dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) - t.width * 0.5 - 0.175;
                if d < min_t { min_t = d; }
            }
            let mut min_v = 999.0_f64;
            for v in &pcb.vias {
                if matches!(v.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
                let d = (x - v.position.x).hypot(y - v.position.y) - v.diameter * 0.5 - 0.175;
                if d < min_v { min_v = d; }
            }
            let mut min_p = 999.0_f64;
            for f in &pcb.footprints {
                for p in &f.pads {
                    if matches!(p.net.as_deref(), Some("HS_INP") | Some("HS_INP_G")) { continue; }
                    let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                    let (w, h) = match p.shape {
                        PadShape::Circle { diameter } => (diameter, diameter),
                        PadShape::Rect { width, height } | PadShape::Oval { width, height } | PadShape::RoundRect { width, height, .. } => (width, height),
                        PadShape::Custom { .. } => (0.1, 0.1),
                    };
                    let ang = (f.rotation + p.rotation).to_radians();
                    let hx = (w * ang.cos().abs() + h * ang.sin().abs()) * 0.5;
                    let hy = (w * ang.sin().abs() + h * ang.cos().abs()) * 0.5;
                    let dx = ((x - pos.x).abs() - hx).max(0.0);
                    let dy = ((y - pos.y).abs() - hy).max(0.0);
                    let d = dx.hypot(dy) - 0.175;
                    if d < min_p { min_p = d; }
                }
            }
            let clr = min_t.min(min_v).min(min_p);
            if clr >= 0.11 {
                slots.push((clr, x, y, min_t, min_v, min_p));
            }
        }
    }
    slots.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    println!("Clean via slots north of Q3 (y<=7.05) ignoring HS_INP/HS_INP_G: {}", slots.len());
    for (clr, x, y, mt, mv, mp) in slots.iter().take(20) {
        println!("  ({:.2}, {:.2}) clr={:.3} (t={:.3} v={:.3} p={:.3})", x, y, clr, mt, mv, mp);
    }
    // Also check B.Cu obstacles along x=51.1..52.5, y=6.0..9.8
    println!("=== B.Cu traces/pads in x=50.5..53.0, y=6.0..10.0 ===");
    for t in &pcb.traces {
        if t.layer == PcbLayer::BCu && !matches!(t.net.as_str(), "HS_INP" | "HS_INP_G") {
            if t.start.x.max(t.end.x) >= 50.5 && t.start.x.min(t.end.x) <= 53.0
                && t.start.y.max(t.end.y) >= 6.0 && t.start.y.min(t.end.y) <= 10.0 {
                println!("  T {} ({:.2},{:.2})->({:.2},{:.2}) w={:.2}", t.net, t.start.x, t.start.y, t.end.x, t.end.y, t.width);
            }
        }
    }
    Ok(())
}
