use std::fs;
use vcad_ir::ecad::{PadShape, Pcb, PcbLayer};

fn seg_hits(cx: f64, cy: f64, hx: f64, hy: f64, ax: f64, ay: f64, bx: f64, by: f64, m: f64) -> bool {
    if ax.max(bx) < cx - hx - m || ax.min(bx) > cx + hx + m || ay.max(by) < cy - hy - m || ay.min(by) > cy + hy + m { return false; }
    for i in 0..=8 {
        let t = i as f64 / 8.0;
        let dx = ((ax + (bx - ax) * t - cx).abs() - hx).max(0.0);
        let dy = ((ay + (by - ay) * t - cy).abs() - hy).max(0.0);
        if dx.hypot(dy) < m { return true; }
    }
    false
}

fn main() -> anyhow::Result<()> {
    let a1 = vcad_ecad_symbols::parse_kicad_pcb(&fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?).unwrap();
    let a2: Pcb = serde_json::from_value(serde_json::from_str::<serde_json::Value>(&fs::read_to_string("/tmp/nerv_a2.vcad")?)?["pcb"].clone())?;
    let fp = a2.footprints.iter().find(|f| f.reference == "R76").unwrap();
    let mut cands = Vec::new();
    for &back in &[true, false] {
        let layer = if back { PcbLayer::BCu } else { PcbLayer::FCu };
        let others: Vec<(f64, f64, f64, f64)> = a2.footprints.iter()
            .filter(|f| f.reference != "R76")
            .filter(|f| (!f.front) == back || f.pads.iter().any(|p| p.layers.contains(&layer)))
            .map(|f| {
                let (mut x0, mut y0, mut x1, mut y1) = (1e9_f64, 1e9_f64, -1e9_f64, -1e9_f64);
                for p in &f.pads {
                    if !p.layers.contains(&layer) { continue; }
                    let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                    let (w, h) = match p.shape {
                        PadShape::Circle { diameter } => (diameter, diameter),
                        PadShape::Rect { width, height } | PadShape::Oval { width, height } | PadShape::RoundRect { width, height, .. } => (width, height),
                        PadShape::Custom { .. } => (9.5, 9.5),
                    };
                    let r = w.max(h) * 0.5 + 0.55;
                    x0 = x0.min(pos.x - r); x1 = x1.max(pos.x + r);
                    y0 = y0.min(pos.y - r); y1 = y1.max(pos.y + r);
                }
                (x0, y0, x1, y1)
            })
            .filter(|b| b.0 < b.2)
            .collect();

        let mut x = 32.0_f64;
        while x <= 52.0 {
            let mut y = 1.5_f64;
            while y <= 14.0 {
                for &rot in &[0.0_f64, 90.0_f64] {
                    let rad = rot.to_radians();
                    let pads: Vec<_> = fp.pads.iter().map(|p| {
                        let px = if back { -p.position.x } else { p.position.x };
                        let py = p.position.y;
                        let wx = x + px * rad.cos() - py * rad.sin();
                        let wy = y + px * rad.sin() + py * rad.cos();
                        let (hx, hy) = if rot == 0.0 { (0.28, 0.32) } else { (0.32, 0.28) };
                        (wx, wy, hx, hy, p.net.as_deref())
                    }).collect();
                    let (mut bx0, mut by0, mut bx1, mut by1) = (1e9_f64, 1e9_f64, -1e9_f64, -1e9_f64);
                    for (px, py, hx, hy, _) in &pads {
                        bx0 = bx0.min(px - hx - 0.3); bx1 = bx1.max(px + hx + 0.3);
                        by0 = by0.min(py - hy - 0.3); by1 = by1.max(py + hy + 0.3);
                    }
                    if others.iter().any(|o| !(bx1 < o.0 || bx0 > o.2 || by1 < o.1 || by0 > o.3)) { continue; }
                    let mut hit = false;
                    for (px, py, hx, hy, pnet) in &pads {
                        for t in &a1.traces {
                            if t.layer == layer && pnet != &Some(t.net.as_str()) && seg_hits(*px, *py, *hx, *hy, t.start.x, t.start.y, t.end.x, t.end.y, t.width * 0.5 + 0.12) {
                                hit = true; break;
                            }
                        }
                        if hit { break; }
                        for v in &a1.vias {
                            if pnet != &Some(v.net.as_str()) {
                                let dx = ((v.position.x - px).abs() - hx).max(0.0);
                                let dy = ((v.position.y - py).abs() - hy).max(0.0);
                                if dx.hypot(dy) < v.diameter * 0.5 + 0.12 { hit = true; break; }
                            }
                        }
                        if hit { break; }
                    }
                    if !hit {
                        cands.push(((x - 44.5).hypot(y - 9.82), back, x, y, rot));
                    }
                }
                y += 0.25;
            }
            x += 0.25;
        }
    }
    cands.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    println!("R76 zero-hit spots near U7.42 ({} total):", cands.len());
    for (d, back, x, y, rot) in cands.iter().take(10) {
        println!("  [{} \"R76\" {:.2} {:.2} {:.1}] dist={:.2}mm", if *back { "EcadPlaceBack" } else { "EcadPlace" }, x, y, rot, d);
    }
    Ok(())
}
