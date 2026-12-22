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
    let mut best = Vec::new();
    // Search strictly outside Q3 Pad 2 (x: 49.6..58.2, y: 7.05..10.45) and U3.10 (50.83, 7.50)
    for ix in 450..=560 {
        for iy in 35..=120 {
            let x = ix as f64 * 0.1;
            let y = iy as f64 * 0.1;
            // Exclude Q3 full footprint F.Cu copper (at 54.5, 14, rot 270 -> x in 49.4..59.6, y in 7.0..19.5)
            if x >= 49.3 && x <= 59.7 && y >= 7.00 && y <= 19.6 { continue; }
            let mut min_t = 999.0_f64;
            for t in &pcb.traces {
                if t.net == "HS_INP_G" { continue; }
                let d = dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) - t.width * 0.5 - 0.175;
                if d < min_t { min_t = d; }
            }
            let mut min_v = 999.0_f64;
            for v in &pcb.vias {
                if v.net == "HS_INP_G" { continue; }
                let d = (x - v.position.x).hypot(y - v.position.y) - v.diameter * 0.5 - 0.175;
                if d < min_v { min_v = d; }
            }
            let mut min_p = 999.0_f64;
            for f in &pcb.footprints {
                for p in &f.pads {
                    if p.net.as_deref() == Some("HS_INP_G") { continue; }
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
            if clr >= 0.105 {
                let d_u2 = (x - 53.30).hypot(y - 9.75);
                best.push((d_u2, clr, x, y, min_t, min_v, min_p));
            }
        }
    }
    best.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    println!("Found {} clean via slots (clr >= 0.15 mm) outside Q3:", best.len());
    for (du, clr, x, y, mt, mv, mp) in best.iter().take(15) {
        println!("  ({:.2}, {:.2}) d_u2={:.2} clr={:.3} (t={:.3} v={:.3} p={:.3})", x, y, du, clr, mt, mv, mp);
    }
    // Also inspect P3_EN and PMUX_PR1 traces
    for net in ["PMUX_PR1", "P3_EN"] {
        println!("=== {} traces ===", net);
        for t in &pcb.traces {
            if t.net == net {
                let near = (net == "PMUX_PR1") || (t.start.x > 58.0 && t.start.x < 62.0 && t.start.y < 7.0);
                if near {
                    println!("  {:?} ({:.3},{:.3})->({:.3},{:.3}) w={:.2}", t.layer, t.start.x, t.start.y, t.end.x, t.end.y, t.width);
                }
            }
        }
    }
    Ok(())
}
