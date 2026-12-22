use std::fs;
use vcad_ir::ecad::{PadShape, Pcb};
fn dist_pt_seg(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = bx - ax; let dy = by - ay;
    let l2 = dx*dx + dy*dy;
    let t = if l2 < 1e-12 { 0.0 } else { (((px-ax)*dx + (py-ay)*dy)/l2).clamp(0.0,1.0) };
    (px-(ax+t*dx)).hypot(py-(ay+t*dy))
}
fn main() -> anyhow::Result<()> {
    let pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_eco_routed.pcb.json")?)?;
    // Check clean via slots in x=47.0..60.0, y=2.5..10.5 OUTSIDE Q3 Pad 2 (x:49.5..58.3, y:7.0..10.5)
    // ignoring HS_INP_G and HS_INP
    let mut slots = Vec::new();
    for ix in 470..=600 {
        for iy in 25..=105 {
            if ix % 2 != 0 || iy % 2 != 0 { continue; }
            let x = ix as f64 * 0.1; let y = iy as f64 * 0.1;
            if x >= 49.5 && x <= 58.3 && y >= 7.00 { continue; }
            let mut clr = 999.0_f64;
            for t in &pcb.traces {
                if matches!(t.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
                let d = dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) - t.width*0.5 - 0.175;
                clr = clr.min(d);
            }
            for v in &pcb.vias {
                if matches!(v.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
                clr = clr.min((x-v.position.x).hypot(y-v.position.y) - v.diameter*0.5 - 0.175);
            }
            for f in &pcb.footprints {
                if f.reference == "Q3" { continue; }
                for p in &f.pads {
                    if matches!(p.net.as_deref(), Some("HS_INP") | Some("HS_INP_G")) { continue; }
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
            if clr >= 0.12 {
                let du = (x - 53.30).hypot(y - 9.75);
                slots.push((du, clr, x, y));
            }
        }
    }
    slots.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    println!("Found {} clean via slots outside Q3:", slots.len());
    for (du, clr, x, y) in slots.iter().take(20) {
        println!("  ({:.2}, {:.2}) d_u2={:.2} clr={:.3}", x, y, du, clr);
    }
    Ok(())
}
