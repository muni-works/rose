use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use vcad_ir::ecad::{PadShape, Pcb, PcbLayer};

fn seg_hits_pad_box(cx: f64, cy: f64, hx: f64, hy: f64, ax: f64, ay: f64, bx: f64, by: f64, margin: f64) -> bool {
    let ex = hx + margin; let ey = hy + margin;
    if ax.max(bx) < cx - ex || ax.min(bx) > cx + ex || ay.max(by) < cy - ey || ay.min(by) > cy + ey { return false; }
    for i in 0..=8 {
        let t = i as f64 / 8.0;
        let x = ax + (bx - ax) * t; let y = ay + (by - ay) * t;
        let dx = ((x - cx).abs() - hx).max(0.0);
        let dy = ((y - cy).abs() - hy).max(0.0);
        if dx.hypot(dy) < margin { return true; }
    }
    false
}
fn pad_half_extents_rot(p: &vcad_ir::ecad::Pad, rot_deg: f64) -> (f64, f64) {
    let (w, h) = match p.shape {
        PadShape::Circle { diameter } => (diameter, diameter),
        PadShape::Rect { width, height } | PadShape::Oval { width, height } | PadShape::RoundRect { width, height, .. } => (width, height),
        PadShape::Custom { .. } => (2.0, 2.0),
    };
    let ang = (rot_deg + p.rotation).to_radians();
    let c = ang.cos().abs(); let s = ang.sin().abs();
    ((w * c + h * s) * 0.5, (w * s + h * c) * 0.5)
}
fn fp_bbox(f: &vcad_ir::ecad::Footprint) -> (f64, f64, f64, f64) {
    let mut x0 = f64::INFINITY; let mut y0 = f64::INFINITY;
    let mut x1 = f64::NEG_INFINITY; let mut y1 = f64::NEG_INFINITY;
    for p in &f.pads {
        let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
        let (hx, hy) = pad_half_extents_rot(p, f.rotation);
        x0 = x0.min(pos.x - hx - 0.05); y0 = y0.min(pos.y - hy - 0.05);
        x1 = x1.max(pos.x + hx + 0.05); y1 = y1.max(pos.y + hy + 0.05);
    }
    (x0, y0, x1, y1)
}
fn main() -> anyhow::Result<()> {
    let a1 = vcad_ecad_symbols::parse_kicad_pcb(&fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?)
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let vcad_val: serde_json::Value = serde_json::from_str(&fs::read_to_string("/tmp/nerv_a2.vcad")?)?;
    let a2: Pcb = serde_json::from_value(vcad_val["pcb"].clone())?;

    let targets: Vec<(&str, f64, f64)> = vec![
        ("D2",   48.00,  8.00),
        ("R77",  50.00,  7.00),
        ("C704", 54.40, 48.00),
    ];
    let target_set: BTreeSet<&str> = targets.iter().map(|t| t.0).collect();
    let mut fixed_front = Vec::new();
    let mut fixed_back = Vec::new();
    for f in &a2.footprints {
        if target_set.contains(f.reference.as_str()) { continue; }
        let b = fp_bbox(f);
        let is_th = f.pads.iter().any(|p| p.pad_type != vcad_ir::ecad::PadType::SMD);
        if f.front || is_th { fixed_front.push(b); }
        if !f.front || is_th { fixed_back.push(b); }
    }
    let fp_map: BTreeMap<String, &vcad_ir::ecad::Footprint> =
        a2.footprints.iter().map(|f| (f.reference.clone(), f)).collect();
    for (refdes, tx, ty) in &targets {
        let orig = fp_map[*refdes];
        let mut cands: Vec<(f64, usize, bool, f64, f64, f64)> = Vec::new();
        for &front in &[true, false] {
            let layer = if front { PcbLayer::FCu } else { PcbLayer::BCu };
            for &rot in &[0.0f64, 90.0, 180.0, 270.0] {
                let mut cand = orig.clone();
                cand.front = front; cand.rotation = rot;
                for p in &mut cand.pads { p.layers = vec![layer]; }
                for ix in -50..=50 {
                    let cx = (tx + ix as f64 * 0.5).clamp(2.5, 82.5);
                    for iy in -16..=30 {
                        let cy = (ty + iy as f64 * 0.5).clamp(2.5, 53.5);
                        cand.position.x = cx; cand.position.y = cy;
                        let mut bx0 = f64::INFINITY; let mut by0 = f64::INFINITY;
                        let mut bx1 = f64::NEG_INFINITY; let mut by1 = f64::NEG_INFINITY;
                        let mut pad_boxes = Vec::new();
                        for p in &cand.pads {
                            let pos = vcad_ecad_pcb::geometry::pad_world_position(&cand, p);
                            let (hx, hy) = pad_half_extents_rot(p, rot);
                            bx0 = bx0.min(pos.x - hx - 0.05); by0 = by0.min(pos.y - hy - 0.05);
                            bx1 = bx1.max(pos.x + hx + 0.05); by1 = by1.max(pos.y + hy + 0.05);
                            pad_boxes.push((pos.x, pos.y, hx, hy, p.net.as_deref()));
                        }
                        if bx0 < 0.8 || by0 < 0.8 || bx1 > 84.2 || by1 > 55.2 { continue; }
                        let list = if front { &fixed_front } else { &fixed_back };
                        if list.iter().any(|&(fx0, fy0, fx1, fy1)| bx0 < fx1 && bx1 > fx0 && by0 < fy1 && by1 > fy0) { continue; }
                        let mut hits = BTreeSet::new();
                        for &(px, py, hx, hy, pnet) in &pad_boxes {
                            for t in &a1.traces {
                                if t.layer == layer && pnet != Some(t.net.as_str()) && seg_hits_pad_box(px, py, hx, hy, t.start.x, t.start.y, t.end.x, t.end.y, t.width*0.5 + 0.13) {
                                    hits.insert(t.net.clone());
                                }
                            }
                            for v in &a1.vias {
                                if pnet != Some(v.net.as_str()) {
                                    let dx = ((v.position.x - px).abs() - hx).max(0.0);
                                    let dy = ((v.position.y - py).abs() - hy).max(0.0);
                                    if dx.hypot(dy) < v.diameter*0.5 + 0.13 { hits.insert(v.net.clone()); }
                                }
                            }
                        }
                        if hits.len() <= 2 {
                            cands.push(((cx - tx).hypot(cy - ty), hits.len(), front, cx, cy, rot));
                        }
                    }
                }
            }
        }
        cands.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.partial_cmp(&b.0).unwrap()));
        println!("=== {} ===", refdes);
        for (dist, nh, front, cx, cy, rot) in cands.iter().take(5) {
            println!("  [{} \"{}\" {:.2} {:.2} {:.1}] dist={:.2}mm hits={}",
                if *front { "EcadPlace" } else { "EcadPlaceBack" }, refdes, cx, cy, rot, dist, nh);
        }
    }
    Ok(())
}
