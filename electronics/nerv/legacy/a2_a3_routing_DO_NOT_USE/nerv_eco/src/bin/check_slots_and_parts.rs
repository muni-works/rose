use std::fs;
use vcad_ir::ecad::{PadShape, Pcb, PcbLayer};

fn dist_pt_seg(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = bx - ax; let dy = by - ay;
    let l2 = dx*dx + dy*dy;
    let t = if l2 < 1e-12 { 0.0 } else { (((px-ax)*dx + (py-ay)*dy)/l2).clamp(0.0, 1.0) };
    (px - (ax + t*dx)).hypot(py - (ay + t*dy))
}

fn main() -> anyhow::Result<()> {
    let a1_text = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?;
    let a1 = vcad_ecad_symbols::parse_kicad_pcb(&a1_text).map_err(|e| anyhow::anyhow!("{e:?}"))?;

    // 1. Check Q3 exact pad world coordinates (footprint at (54.5, 14.0), rot 270 deg)
    // KiCad rotation 270 deg CCW (in Y-down): x' = x*cos(270) + y*sin(270)? Wait: check pad 1 & 2 from DRC!
    // DRC said: @(53.9000, 9.7500): Pad 2 of Q3 (local at (-4.25, 0.6)) ->
    // 54.5 - 0.6 = 53.90, 14.0 - 4.25 = 9.75! So world_x = 54.5 - local_y, world_y = 14.0 + local_x!
    // Pad 2 anchor: local (-4.25, 0.6), size (0.8, 8.0) -> world x in [53.9-4.0, 53.9+4.0]=[49.9, 57.9], y in [9.75-0.4, 9.75+0.4]=[9.35, 10.15]
    // Plus 7 fingers local x in [-2.4, -0.4] -> world y in [9.75-2.4, 9.75-0.4] = [7.35, 9.35]!
    // Pad 3 anchor: local (3.8, 0.0), size (2.9, 8.7) -> world y = 14.0 + 3.8 = 17.8, poly x in [-5.15, 2.85] -> world y in [17.8-5.15, 17.8+2.85] = [12.65, 20.65]!
    // SO y in [10.15, 12.65] IS COMPLETELY FREE OF Q3 COPPER ON F.Cu (2.50 mm WIDE GAP)!!
    // Check clean via slots in x=50.5..54.5, y=10.3..12.4 against ALL a1 traces, vias, and pads!
    println!("=== Clean via slots between Q3 Pad 2 (y<=10.15) and Q3 Pad 3 (y>=12.65) ===");
    let mut slots = Vec::new();
    for ix in 505..=545 {
        for iy in 103..=124 {
            let x = ix as f64 * 0.1;
            let y = iy as f64 * 0.1;
            // Keep >= 0.30 mm from Q3 Pad 2 (y<=10.15 -> y>=10.45) and Pad 3 (y>=12.65 -> y<=12.35)
            if y < 10.45 || y > 12.35 { continue; }
            let mut clr = 999.0_f64;
            for t in &a1.traces {
                let d = dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) - t.width * 0.5 - 0.175;
                clr = clr.min(d);
            }
            for v in &a1.vias {
                let d = (x - v.position.x).hypot(y - v.position.y) - v.diameter * 0.5 - 0.175;
                clr = clr.min(d);
            }
            for f in &a1.footprints {
                if f.reference == "Q3" { continue; }
                for p in &f.pads {
                    let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                    let (w, h) = match p.shape {
                        PadShape::Circle { diameter } => (diameter, diameter),
                        PadShape::Rect { width, height } | PadShape::Oval { width, height } | PadShape::RoundRect { width, height, .. } => (width, height),
                        PadShape::Custom { .. } => (0.1, 0.1),
                    };
                    let ang = (f.rotation + p.rotation).to_radians();
                    let hx = (w * ang.cos().abs() + h * ang.sin().abs()) * 0.5;
                    let hy = (w * ang.sin().abs() + h * ang.cos().abs()) * 0.5;
                    let d = ((x - pos.x).abs() - hx).max(0.0).hypot(((y - pos.y).abs() - hy).max(0.0)) - 0.175;
                    clr = clr.min(d);
                }
            }
            if clr >= 0.11 {
                slots.push((clr, x, y));
            }
        }
    }
    slots.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    for (clr, x, y) in slots.iter().take(15) {
        println!("  ({:.2}, {:.2}) clr={:.3}", x, y, clr);
    }

    // 2. Find zero-trace-hit placement for R84 near (28.0, 47.0) on B.Cu and C704 near (52.9, 48.5) on B.Cu
    for (label, cx0, cy0, dx_pad) in [("R84 (B.Cu 0603)", 28.0_f64, 47.0_f64, 0.825_f64), ("C704 (B.Cu 0603)", 52.9_f64, 48.5_f64, 0.775_f64)] {
        println!("=== Zero-hit spots for {} ===", label);
        let mut cands = Vec::new();
        for ix in -20..=20 {
            for iy in -20..=20 {
                let x = cx0 + ix as f64 * 0.25;
                let y = cy0 + iy as f64 * 0.25;
                let mut ok = true;
                let mut min_clr = 999.0_f64;
                // Check courtyard against all B.Cu footprints
                for f in &a1.footprints {
                    if f.front { continue; }
                    if (f.position.x - x).hypot(f.position.y - y) < 2.2 { ok = false; break; }
                }
                if !ok { continue; }
                // Check both pads against ALL B.Cu traces and ALL vias
                for px in [x - dx_pad, x + dx_pad] {
                    for t in &a1.traces {
                        if t.layer != PcbLayer::BCu { continue; }
                        // dense sample
                        let len = (t.end.x - t.start.x).hypot(t.end.y - t.start.y);
                        let st = (len / 0.1).ceil().max(1.0) as usize;
                        for i in 0..=st {
                            let tt = i as f64 / st as f64;
                            let tx = t.start.x + (t.end.x - t.start.x) * tt;
                            let ty = t.start.y + (t.end.y - t.start.y) * tt;
                            let d = ((tx - px).abs() - 0.45).max(0.0).hypot(((ty - y).abs() - 0.475).max(0.0)) - t.width * 0.5;
                            min_clr = min_clr.min(d);
                        }
                    }
                    for v in &a1.vias {
                        let d = ((v.position.x - px).abs() - 0.45).max(0.0).hypot(((v.position.y - y).abs() - 0.475).max(0.0)) - v.diameter * 0.5;
                        min_clr = min_clr.min(d);
                    }
                }
                if min_clr >= 0.20 {
                    cands.push(((x - cx0).hypot(y - cy0), min_clr, x, y));
                }
            }
        }
        cands.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for (dist, clr, x, y) in cands.iter().take(6) {
            println!("  ({:.2}, {:.2}) d={:.2} clr={:.3}", x, y, dist, clr);
        }
    }
    Ok(())
}
