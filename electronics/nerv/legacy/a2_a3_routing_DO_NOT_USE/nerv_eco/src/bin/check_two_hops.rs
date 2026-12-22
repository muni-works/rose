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
    let check_region = |name: &str, skip_net: &str, x0: i32, x1: i32, y0: i32, y1: i32| {
        println!("=== {} ===", name);
        let mut best = Vec::new();
        for ix in x0..=x1 {
            for iy in y0..=y1 {
                let x = ix as f64 * 0.1; let y = iy as f64 * 0.1;
                let mut clr = 999.0_f64;
                for t in &a1.traces {
                    if t.net == skip_net { continue; }
                    let d = dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) - t.width*0.5 - 0.175;
                    clr = clr.min(d);
                }
                for v in &a1.vias {
                    if v.net == skip_net { continue; }
                    clr = clr.min((x-v.position.x).hypot(y-v.position.y) - v.diameter*0.5 - 0.175);
                }
                for f in &a1.footprints {
                    for p in &f.pads {
                        if p.net.as_deref() == Some(skip_net) { continue; }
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
                if clr >= 0.11 { best.push((clr, x, y)); }
            }
        }
        best.sort_by(|a,b| b.0.partial_cmp(&a.0).unwrap());
        for (c, x, y) in best.iter().take(6) {
            println!("  ({:.2}, {:.2}) clr={:.3}", x, y, c);
        }
    };
    check_region("INA_VBUS via under U3 (x=48.0..50.2, y=6.1..6.9)", "INA_VBUS", 480, 502, 61, 69);
    check_region("ETH_RXD1 left hop via (x=40.3..43.8, y=8.5..9.0)", "ETH_RXD1", 395, 442, 76, 89);
    check_region("ETH_RXD1 right hop via (x=45.6..47.4, y=8.5..9.0)", "ETH_RXD1", 454, 480, 76, 89);
    // Also check which inner layers are clear along y=8.85, x=41.0..47.0!
    for layer in [PcbLayer::FCu, PcbLayer::In2Cu, PcbLayer::In4Cu, PcbLayer::In5Cu, PcbLayer::In6Cu] {
        let hits: Vec<_> = a1.traces.iter().filter(|t| t.layer == layer && t.start.x.max(t.end.x) >= 43.0 && t.start.x.min(t.end.x) <= 46.5 && t.start.y.max(t.end.y) >= 8.3 && t.start.y.min(t.end.y) <= 9.3).collect();
        println!("Layer {:?} traces in x=43.0..46.5, y=8.3..9.3: {}", layer, hits.len());
    }
    Ok(())
}
