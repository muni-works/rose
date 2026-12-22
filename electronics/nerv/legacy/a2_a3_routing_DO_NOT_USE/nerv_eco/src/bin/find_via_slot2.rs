use std::fs;
use vcad_ir::ecad::{PadShape, Pcb, PcbLayer};

fn dist_pt_seg(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let (dx, dy) = (bx - ax, by - ay);
    let l2 = dx * dx + dy * dy;
    let t = if l2 < 1e-12 { 0.0 } else { (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0) };
    (px - (ax + t * dx)).hypot(py - (ay + t * dy))
}

fn main() -> anyhow::Result<()> {
    let pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_eco_routed.pcb.json")?)?;
    // Check ALL via slots in x=50.5..55.0, y=5.0..16.0 AND check BCu around (51.5, 10.5)
    let vr = 0.175;
    let clr = 0.11;
    let mut best = Vec::new();
    let mut x = 50.8_f64;
    while x <= 55.0 {
        let mut y = 5.0_f64;
        while y <= 16.0 {
            let mut ok = true;
            for t in &pcb.traces {
                if dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) < vr + t.width * 0.5 + clr {
                    ok = false; break;
                }
            }
            if ok {
                for v in &pcb.vias {
                    if (v.position.x - x).hypot(v.position.y - y) < vr + v.diameter * 0.5 + clr {
                        ok = false; break;
                    }
                }
            }
            if ok {
                for f in &pcb.footprints {
                    for p in &f.pads {
                        if !p.layers.iter().any(|l| l.is_copper()) { continue; }
                        let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                        let (w, h) = match p.shape {
                            PadShape::Circle { diameter } => (diameter, diameter),
                            PadShape::Rect { width, height } | PadShape::Oval { width, height } | PadShape::RoundRect { width, height, .. } => (width, height),
                            PadShape::Custom { .. } => (5.0, 5.0),
                        };
                        let ang = (f.rotation + p.rotation).to_radians();
                        let (c, s) = (ang.cos().abs(), ang.sin().abs());
                        let (hx, hy) = ((w * c + h * s) * 0.5, (w * s + h * c) * 0.5);
                        let dx = ((x - pos.x).abs() - hx).max(0.0);
                        let dy = ((y - pos.y).abs() - hy).max(0.0);
                        if dx.hypot(dy) < vr + clr { ok = false; break; }
                    }
                    if !ok { break; }
                }
            }
            if ok {
                best.push(((x - 51.8).hypot(y - 9.75), x, y));
            }
            y += 0.10;
        }
        x += 0.10;
    }
    best.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    println!("Free via slots in x=50.8..55, y=5..16 ({} total):", best.len());
    for (d, x, y) in best.iter().take(12) {
        println!("  ({:.2}, {:.2}) dist={:.2}mm", x, y, d);
    }
    println!("=== BCu traces in x=50.5..53.0, y=5.5..12.0 ===");
    for t in &pcb.traces {
        if t.layer == PcbLayer::BCu
            && t.start.x.max(t.end.x) >= 50.5 && t.start.x.min(t.end.x) <= 53.0
            && t.start.y.max(t.end.y) >= 5.5 && t.start.y.min(t.end.y) <= 12.0
        {
            println!("  BCu {} ({:.2},{:.2})->({:.2},{:.2})", t.net, t.start.x, t.start.y, t.end.x, t.end.y);
        }
    }
    Ok(())
}
