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
        x0 = x0.min(pos.x - hx - 0.35);
        y0 = y0.min(pos.y - hy - 0.35);
        x1 = x1.max(pos.x + hx + 0.35);
        y1 = y1.max(pos.y + hy + 0.35);
    }
    // Also include courtyard lines if any
    for g in &f.graphics {
        let layer = match g {
            vcad_ir::ecad::FootprintGraphic::Line { layer, .. }
            | vcad_ir::ecad::FootprintGraphic::Rect { layer, .. }
            | vcad_ir::ecad::FootprintGraphic::Circle { layer, .. }
            | vcad_ir::ecad::FootprintGraphic::Arc { layer, .. }
            | vcad_ir::ecad::FootprintGraphic::Polygon { layer, .. }
            | vcad_ir::ecad::FootprintGraphic::Text { layer, .. } => *layer,
        };
        if !matches!(layer, PcbLayer::FCrtYd | PcbLayer::BCrtYd) { continue; }
        let rad = f.rotation.to_radians();
        let (sr, cr) = rad.sin_cos();
        let xform = |lx: f64, ly: f64| -> (f64, f64) {
            let lx2 = if f.front { lx } else { -lx };
            // KiCad B.Cu flip is around Y or X? Let's just use conservative pad+courtyard check
            (f.position.x + lx2 * cr - ly * sr, f.position.y + lx2 * sr + ly * cr)
        };
        match g {
            vcad_ir::ecad::FootprintGraphic::Line { start, end, .. } => {
                for (px, py) in [xform(start.x, start.y), xform(end.x, end.y)] {
                    x0 = x0.min(px); y0 = y0.min(py); x1 = x1.max(px); y1 = y1.max(py);
                }
            }
            vcad_ir::ecad::FootprintGraphic::Rect { start, end, .. } => {
                for (px, py) in [xform(start.x, start.y), xform(end.x, end.y), xform(start.x, end.y), xform(end.x, start.y)] {
                    x0 = x0.min(px); y0 = y0.min(py); x1 = x1.max(px); y1 = y1.max(py);
                }
            }
            _ => {}
        }
    }
    (x0, y0, x1, y1)
}

fn main() -> anyhow::Result<()> {
    let a1 = vcad_ecad_symbols::parse_kicad_pcb(&fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?)
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let vcad_val: serde_json::Value = serde_json::from_str(&fs::read_to_string("/tmp/nerv_a2.vcad")?)?;
    let a2: Pcb = serde_json::from_value(vcad_val["pcb"].clone())?;

    let targets: Vec<(&str, f64, f64)> = vec![
        ("D2",   42.50, 28.00),
        ("C404", 21.00, 37.00),
        ("C504", 69.75, 13.24),
        ("C604", 65.00, 37.00),
        ("C704", 62.50, 44.50),
        ("R76",  55.50,  8.00),
        ("R77",  55.50,  8.00),
        ("R84",  18.50, 43.50),
        ("C89",  18.50, 43.50),
    ];
    let target_set: BTreeSet<&str> = targets.iter().map(|t| t.0).collect();

    // Existing bboxes by side (exclude targets being relocated)
    let mut fixed_front = Vec::new();
    let mut fixed_back = Vec::new();
    for f in &a2.footprints {
        if target_set.contains(f.reference.as_str()) { continue; }
        let b = fp_bbox(f);
        // Through-hole components block both sides
        let is_th = f.pads.iter().any(|p| p.pad_type != vcad_ir::ecad::PadType::SMD);
        if f.front || is_th { fixed_front.push(b); }
        if !f.front || is_th { fixed_back.push(b); }
    }

    let fp_map: BTreeMap<String, &vcad_ir::ecad::Footprint> =
        a2.footprints.iter().map(|f| (f.reference.clone(), f)).collect();

    // Placed new spots so they don't collide with each other
    let mut chosen_front: Vec<(f64, f64, f64, f64)> = Vec::new();
    let mut chosen_back: Vec<(f64, f64, f64, f64)> = Vec::new();

    for (refdes, tx, ty) in &targets {
        let orig = fp_map[*refdes];
        let mut best: Option<(f64, bool, f64, f64, f64)> = None;
        for &front in &[true, false] {
            let layer = if front { PcbLayer::FCu } else { PcbLayer::BCu };
            for &rot in &[0.0f64, 90.0, 180.0, 270.0] {
                let mut cand = orig.clone();
                cand.front = front;
                cand.rotation = rot;
                for p in &mut cand.pads {
                    p.layers = vec![layer];
                }
                for ix in -80..=80 {
                    let cx = (tx + ix as f64 * 0.5).clamp(2.5, 82.5);
                    for iy in -52..=52 {
                        let cy = (ty + iy as f64 * 0.5).clamp(2.5, 53.5);
                        let dist = (cx - tx).hypot(cy - ty);
                        if let Some((bd, _, _, _, _)) = best {
                            if dist >= bd { continue; }
                        }
                        cand.position.x = cx;
                        cand.position.y = cy;
                        // Estimate footprint bbox from pads + 0.25 mm courtyard margin
                        let mut bx0 = f64::INFINITY; let mut by0 = f64::INFINITY;
                        let mut bx1 = f64::NEG_INFINITY; let mut by1 = f64::NEG_INFINITY;
                        let mut pad_boxes = Vec::new();
                        for p in &cand.pads {
                            let pos = vcad_ecad_pcb::geometry::pad_world_position(&cand, p);
                            let (hx, hy) = pad_half_extents_rot(p, rot);
                            bx0 = bx0.min(pos.x - hx - 0.25);
                            by0 = by0.min(pos.y - hy - 0.25);
                            bx1 = bx1.max(pos.x + hx + 0.25);
                            by1 = by1.max(pos.y + hy + 0.25);
                            pad_boxes.push((pos.x, pos.y, hx, hy, p.net.as_deref()));
                        }
                        // Check board edge margin
                        if bx0 < 1.2 || by0 < 1.2 || bx1 > 83.8 || by1 > 54.8 { continue; }
                        // Check fixed footprints on this side
                        let list = if front { &fixed_front } else { &fixed_back };
                        let clist = if front { &chosen_front } else { &chosen_back };
                        let mut ok = true;
                        for &(fx0, fy0, fx1, fy1) in list.iter().chain(clist.iter()) {
                            if bx0 < fx1 && bx1 > fx0 && by0 < fy1 && by1 > fy0 { ok = false; break; }
                        }
                        if !ok { continue; }
                        // Check ALL A1 traces on this layer and ALL A1 vias!
                        for &(px, py, hx, hy, pnet) in &pad_boxes {
                            for t in &a1.traces {
                                if t.layer == layer && pnet != Some(t.net.as_str()) {
                                    if seg_hits_pad_box(px, py, hx, hy, t.start.x, t.start.y, t.end.x, t.end.y, t.width * 0.5 + 0.14) {
                                        ok = false; break;
                                    }
                                }
                            }
                            if !ok { break; }
                            for v in &a1.vias {
                                if pnet != Some(v.net.as_str()) {
                                    let dx = ((v.position.x - px).abs() - hx).max(0.0);
                                    let dy = ((v.position.y - py).abs() - hy).max(0.0);
                                    if dx.hypot(dy) < v.diameter * 0.5 + 0.14 {
                                        ok = false; break;
                                    }
                                }
                            }
                            if !ok { break; }
                        }
                        if ok {
                            best = Some((dist, front, cx, cy, rot));
                        }
                    }
                }
            }
        }
        if let Some((dist, front, cx, cy, rot)) = best {
            let side = if front { "EcadPlace" } else { "EcadPlaceBack" };
            println!("[{} \"{}\" {:.2} {:.2} {:.1}]  ;; dist={:.2}mm from ({:.1},{:.1})", side, refdes, cx, cy, rot, dist, tx, ty);
            let b = (cx - 1.8, cy - 1.8, cx + 1.8, cy + 1.8);
            if front { chosen_front.push(b); } else { chosen_back.push(b); }
        } else {
            println!("NO CLEAN SPOT FOUND FOR {}", refdes);
        }
    }
    Ok(())
}