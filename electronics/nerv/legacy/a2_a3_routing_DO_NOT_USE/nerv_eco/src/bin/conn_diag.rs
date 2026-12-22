use anyhow::Result;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use vcad_ir::ecad::{PadType, Pcb, PcbLayer, Trace};
use vcad_ir::Vec2;

fn pad_rad(pad: &vcad_ir::ecad::Pad) -> f64 {
    match pad.shape {
        vcad_ir::ecad::PadShape::Circle { diameter } => diameter * 0.5,
        vcad_ir::ecad::PadShape::Rect { width, height }
        | vcad_ir::ecad::PadShape::Oval { width, height }
        | vcad_ir::ecad::PadShape::RoundRect { width, height, .. } => width.max(height) * 0.5,
        _ => 0.5,
    }
}
fn fp_pad_world(fp: &vcad_ir::ecad::Footprint, pad: &vcad_ir::ecad::Pad) -> Vec2 {
    let th = fp.rotation.to_radians(); let (c, s) = (th.cos(), th.sin());
    Vec2::new(fp.position.x + pad.position.x*c - pad.position.y*s, fp.position.y + pad.position.x*s + pad.position.y*c)
}

fn add_pad_center_taps(pcb: &mut Pcb) -> usize {
    let mut added = Vec::new();
    for fp in &pcb.footprints {
        for p in &fp.pads {
            let net = match &p.net { Some(n) if !n.is_empty() => n.as_str(), _ => continue };
            let wp = fp_pad_world(fp, p);
            let r = pad_rad(p) + 0.10;
            let is_tht = matches!(p.pad_type, PadType::THT);
            let f_layer = if fp.front { PcbLayer::FCu } else { PcbLayer::BCu };
            for tr in &pcb.traces {
                if tr.net != net { continue; }
                if !is_tht && tr.layer != f_layer { continue; }
                for ep in [tr.start, tr.end] {
                    let d = (ep.x - wp.x).hypot(ep.y - wp.y);
                    if d > 0.04 && d <= r {
                        added.push(Trace { start: ep, end: wp, width: tr.width.min(0.15), layer: tr.layer, net: tr.net.clone(), source: tr.source });
                    }
                }
            }
        }
    }
    let n = added.len();
    pcb.traces.extend(added);
    n
}

fn main() -> Result<()> {
    let mut pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_a2_assembled.pcb.json")?)?;
    let taps = add_pad_center_taps(&mut pcb);
    let nl0 = vcad_ecad_pcb::ratsnest::Netlist {
        nets: {
            let mut m: BTreeMap<String, Vec<(String, String)>> = Default::default();
            for fp in &pcb.footprints {
                for p in &fp.pads {
                    if let Some(n) = &p.net {
                        if !n.is_empty() { m.entry(n.clone()).or_default().push((fp.reference.clone(), p.number.clone())); }
                    }
                }
            }
            m.into_iter().map(|(name, pads)| vcad_ecad_pcb::ratsnest::NetlistNet {
                name,
                connections: pads.into_iter().map(|(component_ref, pin_number)| vcad_ecad_pcb::ratsnest::NetConnection { component_ref, pin_number }).collect()
            }).collect()
        }
    };
    let rats0 = vcad_ecad_pcb::ratsnest::compute_ratsnest(&pcb, &nl0);
    let mut sig_un = 0;
    for r in &rats0 {
        if !["GND","VBUS48","+3V3","+5V","VIN_RAW","VIN_F","VIN","VIN_S","P1_OUT","P2_OUT","P3_OUT","P4_OUT","P5_OUT"].contains(&r.net.as_str()) {
            sig_un += 1;
            println!("  still baseline unrouted: {}", r.net);
        }
    }
    println!("After {} pad-center taps: baseline signal ratsnest = {}", taps, sig_un);

    // Check pad collisions with updated C504=(66.00,20.50) and C603=(77.20,38.20)
    let moves: Vec<(&str, f64, f64)> = vec![
        ("J13", 73.27, 26.25), ("J14", 73.27, 44.25), ("J6",  71.50,  2.75),
        ("C25", 78.50, 31.00), ("C69", 80.90, 31.00), ("C70", 72.50, 31.00), ("C87", 76.00, 31.00),
        ("C504", 66.00, 20.50), ("C603", 77.20, 38.20),
        ("U13", 68.75, 13.24), ("R506", 64.85, 12.50), ("R37", 63.70, 12.50),
        ("C500", 70.85, 8.20), ("C2",  22.55,  1.85), ("C404", 7.75, 46.25), ("R86", 14.50, 42.00),
        ("Q35", 75.50, 50.20), ("R82", 70.50, 47.75), ("R80", 73.85, 52.95),
        ("R63", 68.50,  5.75), ("C42", 70.90,  5.65), ("C29", 76.35,  3.15),
        ("Q34", 73.60, 30.20), ("D25", 75.00, 48.25), ("C702", 77.05, 45.00),
        ("C46", 75.90, 14.70), ("C48", 76.70, 27.10), ("CY5A", 77.35, 25.00),
        ("R35", 66.75, 22.75), ("R505", 77.55, 19.45), ("R601", 75.90, 32.85),
        ("R40", 68.90,  4.50), ("C83", 76.35,  1.60), ("R500", 76.35, 4.00),
        ("R501", 76.10, 5.10), ("R3",  68.30,  5.50),
    ];
    let move_map: HashMap<&str, (f64, f64)> = moves.iter().copied().map(|(r, x, y)| (r, (x, y))).collect();
    for fp in &mut pcb.footprints {
        if let Some(&(nx, ny)) = move_map.get(fp.reference.as_str()) { fp.position = Vec2::new(nx, ny); }
    }
    let mut cols = 0;
    for i in 0..pcb.footprints.len() {
        for j in (i+1)..pcb.footprints.len() {
            let (fi, fj) = (&pcb.footprints[i], &pcb.footprints[j]);
            if !move_map.contains_key(fi.reference.as_str()) && !move_map.contains_key(fj.reference.as_str()) { continue; }
            for pi in &fi.pads {
                let wi = fp_pad_world(fi, pi);
                let ti = matches!(pi.pad_type, PadType::THT | PadType::NPTH);
                for pj in &fj.pads {
                    let tj = matches!(pj.pad_type, PadType::THT | PadType::NPTH);
                    if !ti && !tj && fi.front != fj.front { continue; }
                    let wj = fp_pad_world(fj, pj);
                    let d = (wi.x - wj.x).hypot(wi.y - wj.y);
                    let need = pad_rad(pi) + pad_rad(pj) + 0.12;
                    if d < need {
                        println!("  PAD COLLISION: {}.{} vs {}.{}: dist={:.3} < need={:.3}", fi.reference, pi.number, fj.reference, pj.number, d, need);
                        cols += 1;
                    }
                }
            }
        }
    }
    println!("Total pad collisions after updated moves: {}", cols);
    Ok(())
}
