use std::fs;
use vcad_ir::ecad::{PadShape, PcbLayer};
fn dist_pt_seg(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = bx - ax; let dy = by - ay;
    let l2 = dx*dx + dy*dy;
    let t = if l2 < 1e-12 { 0.0 } else { (((px-ax)*dx + (py-ay)*dy)/l2).clamp(0.0,1.0) };
    (px-(ax+t*dx)).hypot(py-(ay+t*dy))
}
fn main() -> anyhow::Result<()> {
    let a1_text = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?;
    let a1 = vcad_ecad_symbols::parse_kicad_pcb(&a1_text).map_err(|e| anyhow::anyhow!("{e:?}"))?;
    // Check Option B: clean via positions along U7.42 (x=44.50, y=9.15..10.50) and U7.43 (x=45.00, y=9.15..10.50)
    // checking all non-B.Cu layers + F.Cu pads + all vias!
    for (label, x) in [("U7.42 (HS_INP_G)", 44.50_f64), ("U7.43 (HS_INP)", 45.00_f64)] {
        println!("=== Option B via-on-pad-tail along {} (x={:.2}) ===", label, x);
        for iy in 915..=1050 {
            if iy % 5 != 0 { continue; }
            let y = iy as f64 * 0.01;
            let mut clr = 999.0_f64;
            for t in &a1.traces {
                let d = dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) - t.width*0.5 - 0.175;
                clr = clr.min(d);
            }
            for v in &a1.vias {
                clr = clr.min((x-v.position.x).hypot(y-v.position.y) - v.diameter*0.5 - 0.175);
            }
            for f in &a1.footprints {
                if f.reference == "U7" { continue; } // neighbor pads already 0.175mm clear at 0.50mm pitch
                for p in &f.pads {
                    let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                    let (w, h) = match p.shape {
                        PadShape::Circle { diameter } => (diameter, diameter),
                        PadShape::Rect { width, height } | PadShape::Oval { width, height } | PadShape::RoundRect { width, height, .. } => (width, height),
                        PadShape::Custom { .. } => (0.1, 0.1),
                    };
                    let ang = (f.rotation + p.rotation).to_radians();
                    let hx = (w*ang.cos().abs() + h*ang.sin().abs())*0.5;
                    let hy = (w*ang.sin().abs() + h*ang.cos().abs())*0.5;
                    let d = ((x-pos.x).abs()-hx).max(0.0).hypot(((y-pos.y).abs()-hy).max(0.0)) - 0.175;
                    clr = clr.min(d);
                }
            }
            if clr >= 0.11 {
                println!("  ({:.2}, {:.2}) clr={:.3}", x, y, clr);
            }
        }
    }
    // Also check U2.2 (HS_INP_G) at (53.30, 9.75) and U2.3 (HS_INP) at (53.30, 9.25) — what if we check slots on F.Cu..BCu around U2.2/3 (x=51.0..56.5, y=4.0..10.5) ignoring ONLY INA_VBUS/NRST?
    println!("=== Clean via slots near U2 (x=51.0..54.5, y=4.2..7.0) against ALL a1 copper ===");
    for ix in 510..=545 {
        for iy in 42..=70 {
            let x = ix as f64 * 0.1; let y = iy as f64 * 0.1;
            let mut clr = 999.0_f64;
            for t in &a1.traces {
                if matches!(t.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
                let d = dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) - t.width*0.5 - 0.175;
                clr = clr.min(d);
            }
            for v in &a1.vias {
                if matches!(v.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
                clr = clr.min((x-v.position.x).hypot(y-v.position.y) - v.diameter*0.5 - 0.175);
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
                    let hx = (w*ang.cos().abs() + h*ang.sin().abs())*0.5;
                    let hy = (w*ang.sin().abs() + h*ang.cos().abs())*0.5;
                    let d = ((x-pos.x).abs()-hx).max(0.0).hypot(((y-pos.y).abs()-hy).max(0.0)) - 0.175;
                    clr = clr.min(d);
                }
            }
            if clr >= 0.11 {
                println!("  ({:.2}, {:.2}) clr={:.3}", x, y, clr);
            }
        }
    }
    Ok(())
}
