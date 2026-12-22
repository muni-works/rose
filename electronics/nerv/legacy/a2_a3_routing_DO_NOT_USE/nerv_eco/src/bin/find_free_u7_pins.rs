use std::fs;
use vcad_ir::ecad::{Pcb, PcbLayer};
fn dist_pt_seg(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = bx - ax; let dy = by - ay;
    let l2 = dx*dx + dy*dy;
    let t = if l2 < 1e-12 { 0.0 } else { (((px-ax)*dx + (py-ay)*dy)/l2).clamp(0.0,1.0) };
    (px-(ax+t*dx)).hypot(py-(ay+t*dy))
}
fn main() -> anyhow::Result<()> {
    let a1_text = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?;
    let a1 = vcad_ecad_symbols::parse_kicad_pcb(&a1_text).map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let vcad_val: serde_json::Value = serde_json::from_str(&fs::read_to_string("/tmp/nerv_a2.vcad")?)?;
    let a2: Pcb = serde_json::from_value(vcad_val["pcb"].clone())?;
    let u7 = a2.footprints.iter().find(|f| f.reference == "U7").unwrap();
    println!("U7 center ({:.2},{:.2}), free pins with outward clearance:", u7.position.x, u7.position.y);
    for p in &u7.pads {
        let is_free = p.net.is_none() || matches!(p.net.as_deref(), Some("HS_INP") | Some("HS_INP_G"));
        if !is_free { continue; }
        let pos = vcad_ecad_pcb::geometry::pad_world_position(u7, p);
        // Outward normal direction from U7 center
        let (dx, dy) = if (pos.x - u7.position.x).abs() > (pos.y - u7.position.y).abs() {
            ((pos.x - u7.position.x).signum(), 0.0)
        } else {
            (0.0, (pos.y - u7.position.y).signum())
        };
        // Check B.Cu clearance along outward stub from 0.85mm to 1.60mm from pad center
        let sx = pos.x + dx * 0.85; let sy = pos.y + dy * 0.85;
        let ex = pos.x + dx * 1.60; let ey = pos.y + dy * 1.60;
        let mut min_clr = 999.0_f64;
        for t in &a1.traces {
            if t.layer != PcbLayer::BCu { continue; }
            for i in 0..=8 {
                let f = i as f64 / 8.0;
                let px = sx + (ex - sx) * f;
                let py = sy + (ey - sy) * f;
                let d = dist_pt_seg(px, py, t.start.x, t.start.y, t.end.x, t.end.y) - t.width * 0.5 - 0.05;
                min_clr = min_clr.min(d);
            }
        }
        // Check via clearance at 1.40mm outward across ALL layers
        let vx = pos.x + dx * 1.40; let vy = pos.y + dy * 1.40;
        let mut v_clr = 999.0_f64;
        for t in &a1.traces {
            let d = dist_pt_seg(vx, vy, t.start.x, t.start.y, t.end.x, t.end.y) - t.width * 0.5 - 0.175;
            v_clr = v_clr.min(d);
        }
        for v in &a1.vias {
            v_clr = v_clr.min((vx - v.position.x).hypot(vy - v.position.y) - v.diameter * 0.5 - 0.175);
        }
        if min_clr > 0.15 {
            println!("  U7.{:<3} ({:.2},{:.2}) out=({:.0},{:.0}) stub_clr={:.3} via@{:.2},{:.2} v_clr={:.3} cur={:?}",
                p.number, pos.x, pos.y, dx, dy, min_clr, vx, vy, v_clr, p.net);
        }
    }
    Ok(())
}
