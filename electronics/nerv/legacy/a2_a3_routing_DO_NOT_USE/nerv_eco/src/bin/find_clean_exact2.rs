use std::collections::HashSet;
use vcad_ir::ecad::{PadShape, PcbLayer};

fn dist_pt_seg(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = bx - ax; let dy = by - ay;
    let l2 = dx * dx + dy * dy;
    if l2 < 1e-12 { return (px - ax).hypot(py - ay); }
    let t = (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0);
    (px - (ax + t * dx)).hypot(py - (ay + t * dy))
}
fn pad_hx_hy(f: &vcad_ir::ecad::Footprint, p: &vcad_ir::ecad::Pad) -> (f64, f64) {
    let (w, h) = match p.shape {
        PadShape::Circle { diameter } => (diameter, diameter),
        PadShape::Rect { width, height } | PadShape::Oval { width, height } | PadShape::RoundRect { width, height, .. } => (width, height),
        PadShape::Custom { .. } => (1.0, 1.0),
    };
    let ang = (f.rotation + p.rotation).to_radians();
    let (s, c) = (ang.sin().abs(), ang.cos().abs());
    (0.5 * (w * c + h * s), 0.5 * (w * s + h * c))
}
fn is_hv(net: &str) -> bool {
    matches!(net, "VBUS48" | "VIN" | "VIN_F" | "VIN_S" | "VIN_RAW" | "BK1_SW" | "P1_OUT" | "P2_OUT" | "P3_OUT" | "P4_OUT" | "P5_OUT")
}

fn main() {
    let a1_text = std::fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap();
    let a1 = vcad_ecad_symbols::kicad_pcb::parse_kicad_pcb(&a1_text).unwrap();
    let a2_doc: vcad_ir::Document = serde_json::from_str(&std::fs::read_to_string("/tmp/nerv_a2.vcad").unwrap()).unwrap();
    let a2 = a2_doc.pcb.unwrap();

    let via_margin = |x: f64, y: f64| -> f64 {
        let mut m = 999.0_f64;
        for t in &a1.traces {
            if matches!(t.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
            let req = if is_hv(&t.net) { 0.205 } else { 0.105 };
            m = m.min(dist_pt_seg(x, y, t.start.x, t.start.y, t.end.x, t.end.y) - t.width * 0.5 - 0.175 - req);
        }
        for v in &a1.vias {
            if matches!(v.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
            let req = if is_hv(&v.net) { 0.205 } else { 0.105 };
            m = m.min((x - v.position.x).hypot(y - v.position.y) - v.diameter * 0.5 - 0.175 - req);
        }
        for f in &a1.footprints {
            for p in &f.pads {
                if !p.layers.iter().any(|l| l.is_copper()) { continue; }
                let net = p.net.as_deref().unwrap_or("");
                if matches!(net, "HS_INP" | "HS_INP_G") { continue; }
                let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                let (hx, hy) = pad_hx_hy(f, p);
                let (hx, hy) = if f.reference == "Q3" && p.number == "2" { (4.05, 1.45) }
                    else if f.reference == "Q3" && p.number == "3" { (4.55, 4.10) }
                    else { (hx, hy) };
                let (px, py) = if f.reference == "Q3" && p.number == "2" { (53.90, 8.75) }
                    else if f.reference == "Q3" && p.number == "3" { (54.50, 16.65) }
                    else { (pos.x, pos.y) };
                let copper_req: f64 = if is_hv(net) { 0.205 } else { 0.105 };
                let needed = (0.175_f64 + copper_req).max(0.075 + 0.195);
                m = m.min(((x - px).abs() - hx).max(0.0).hypot(((y - py).abs() - hy).max(0.0)) - needed);
            }
        }
        m
    };

    let bcu_seg_margin = |x0: f64, y0: f64, x1: f64, y1: f64, skip_pad: Option<(&str, &str)>| -> f64 {
        let mut sm = 999.0_f64;
        for t in &a1.traces {
            if t.layer != PcbLayer::BCu || matches!(t.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
            for k in 0..=16 {
                let u = k as f64 / 16.0;
                let sx = x0 + u * (x1 - x0); let sy = y0 + u * (y1 - y0);
                let req = if is_hv(&t.net) { 0.205 } else { 0.105 };
                sm = sm.min(dist_pt_seg(sx, sy, t.start.x, t.start.y, t.end.x, t.end.y) - t.width*0.5 - 0.05 - req);
            }
        }
        for v in &a1.vias {
            if matches!(v.net.as_str(), "HS_INP" | "HS_INP_G") { continue; }
            for k in 0..=16 {
                let u = k as f64 / 16.0;
                let sx = x0 + u * (x1 - x0); let sy = y0 + u * (y1 - y0);
                let req = if is_hv(&v.net) { 0.205 } else { 0.105 };
                sm = sm.min((sx-v.position.x).hypot(sy-v.position.y) - v.diameter*0.5 - 0.05 - req);
            }
        }
        for f in &a1.footprints {
            for p in &f.pads {
                if !p.layers.contains(&PcbLayer::BCu) { continue; }
                if skip_pad == Some((f.reference.as_str(), p.number.as_str())) { continue; }
                let net = p.net.as_deref().unwrap_or("");
                if matches!(net, "HS_INP" | "HS_INP_G") { continue; }
                let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                let (hx, hy) = pad_hx_hy(f, p);
                let req = if is_hv(net) { 0.205 } else { 0.105 };
                for k in 0..=16 {
                    let u = k as f64 / 16.0;
                    let sx = x0 + u * (x1 - x0); let sy = y0 + u * (y1 - y0);
                    let d = ((sx - pos.x).abs() - hx).max(0.0).hypot(((sy - pos.y).abs() - hy).max(0.0)) - 0.05 - req;
                    sm = sm.min(d);
                }
            }
        }
        sm
    };

    // Check ALL unused U7 pins with BOTH outward AND inward escape into U7!
    println!("=== Clean unused U7 pins (outward OR inward) ===");
    let u7 = a1.footprints.iter().find(|f| f.reference == "U7").unwrap();
    let used: HashSet<String> = a2.footprints.iter().find(|f| f.reference == "U7").unwrap()
        .pads.iter().filter(|p| p.net.as_deref().map_or(false, |n| !n.is_empty() && !n.starts_with("~nc~") && n != "HS_INP" && n != "HS_INP_G"))
        .map(|p| p.number.clone()).collect();
    let mut hits = Vec::new();
    for p in &u7.pads {
        if used.contains(&p.number) { continue; }
        let pos = vcad_ecad_pcb::geometry::pad_world_position(u7, p);
        let (dx, dy) = (pos.x - u7.position.x, pos.y - u7.position.y);
        let (ux, uy) = if dx.abs() > dy.abs() { (dx.signum(), 0.0) } else { (0.0, dy.signum()) };
        for &dir in &[1.0_f64, -1.0_f64] {
            for step in 12..=34 {
                let d = step as f64 * 0.1;
                let vx = pos.x + dir * ux * d; let vy = pos.y + dir * uy * d;
                let vm = via_margin(vx, vy);
                if vm < 0.02 { continue; }
                let sm = bcu_seg_margin(pos.x, pos.y, vx, vy, Some(("U7", p.number.as_str())));
                if sm >= 0.02 {
                    hits.push((vm.min(sm), p.number.clone(), if dir > 0.0 { "OUT" } else { "IN " }, pos.x, pos.y, vx, vy, vm, sm));
                    break;
                }
            }
        }
    }
    hits.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    for h in hits.iter().take(15) {
        println!("  U7.{:<3} {} pad=({:5.2},{:5.2}) -> via=({:5.2},{:5.2}) vm=+{:.3} sm=+{:.3}", h.1, h.2, h.3, h.4, h.5, h.6, h.7, h.8);
    }

    // Check U2.2 (53.30, 9.75) clean B.Cu escape to ANY clean all-layer via in x=50.5..58.0, y=3.5..12.6!
    println!("\n=== Clean U2.2 (HS_INP_G) L/dogleg B.Cu escape to clean all-layer via ===");
    let mut u22_hits = Vec::new();
    for ix in 505..=575 {
        for iy in 35..=126 {
            let vx = ix as f64 * 0.1; let vy = iy as f64 * 0.1;
            if (vx - 52.20).hypot(vy - 4.80) < 0.55 { continue; }
            let vm = via_margin(vx, vy);
            if vm < 0.01 { continue; }
            // Try 2-segment B.Cu path: (53.30,9.75) -> (51.75,9.75) -> (51.75,vy) -> (vx,vy)
            // OR direct south: (53.30,9.75) -> (51.75,9.75) -> (51.75,11.20) -> (vx,vy)
            // OR direct straight if vx>=52.5, vy>=10.5: (53.30,9.75) -> (52.50,10.55) -> (vx,vy)
            let p1 = bcu_seg_margin(53.30, 9.75, 51.75, 9.75, Some(("U2", "2")))
                .min(bcu_seg_margin(51.75, 9.75, 51.75, vy, Some(("U2", "2"))))
                .min(bcu_seg_margin(51.75, vy, vx, vy, Some(("U2", "2"))));
            let p2 = bcu_seg_margin(53.30, 9.75, 52.35, 9.75, Some(("U2", "2")))
                .min(bcu_seg_margin(52.35, 9.75, 52.35, vy, Some(("U2", "2"))))
                .min(bcu_seg_margin(52.35, vy, vx, vy, Some(("U2", "2"))));
            let sm = p1.max(p2);
            let mode = if p1 >= p2 { "x=51.75" } else { "x=52.35" };
            if sm >= 0.01 {
                u22_hits.push((vm.min(sm), mode, vx, vy, vm, sm));
            }
        }
    }
    u22_hits.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let mut kept: Vec<_> = Vec::new();
    for h in u22_hits {
        if kept.iter().all(|k: &(f64, &str, f64, f64, f64, f64)| (k.2 - h.2).hypot(k.3 - h.3) >= 0.55) {
            kept.push(h);
            if kept.len() >= 10 { break; }
        }
    }
    for h in &kept {
        println!("  {} via=({:5.2},{:5.2}) vm=+{:.3} sm=+{:.3}", h.1, h.2, h.3, h.4, h.5);
    }
    println!("Check (52.20, 4.80) exact vm = {:+.3}", via_margin(52.20, 4.80));
}
