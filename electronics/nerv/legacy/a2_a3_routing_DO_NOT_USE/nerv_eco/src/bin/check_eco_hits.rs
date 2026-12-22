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
fn pad_half_extents(f: &vcad_ir::ecad::Footprint, p: &vcad_ir::ecad::Pad) -> (f64, f64) {
    let (w, h) = match p.shape {
        PadShape::Circle { diameter } => (diameter, diameter),
        PadShape::Rect { width, height } | PadShape::Oval { width, height } | PadShape::RoundRect { width, height, .. } => (width, height),
        PadShape::Custom { .. } => (2.0, 2.0),
    };
    let ang = (f.rotation + p.rotation).to_radians();
    let c = ang.cos().abs(); let s = ang.sin().abs();
    ((w * c + h * s) * 0.5, (w * s + h * c) * 0.5)
}

fn main() -> anyhow::Result<()> {
    let a1 = vcad_ecad_symbols::parse_kicad_pcb(&fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?)
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let vcad_val: serde_json::Value = serde_json::from_str(&fs::read_to_string("/tmp/nerv_a2.vcad")?)?;
    let a2: Pcb = serde_json::from_value(vcad_val["pcb"].clone())?;

    let new_refs: BTreeSet<&str> = ["C304","C404","C504","C604","C704","C89","C90","R76","R77","R84","R85","R86","U28","D2"].into();
    for f in &a2.footprints {
        if !new_refs.contains(f.reference.as_str()) { continue; }
        let mut hit_t = BTreeSet::new();
        let mut hit_v = BTreeSet::new();
        for p in &f.pads {
            let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
            let (hx, hy) = pad_half_extents(f, p);
            for t in &a1.traces {
                if p.layers.contains(&t.layer) && p.net.as_deref() != Some(t.net.as_str()) {
                    if seg_hits_pad_box(pos.x, pos.y, hx, hy, t.start.x, t.start.y, t.end.x, t.end.y, t.width*0.5 + 0.11) {
                        hit_t.insert(t.net.clone());
                    }
                }
            }
            for v in &a1.vias {
                if p.net.as_deref() != Some(v.net.as_str()) {
                    let dx = ((v.position.x - pos.x).abs() - hx).max(0.0);
                    let dy = ((v.position.y - pos.y).abs() - hy).max(0.0);
                    if dx.hypot(dy) < v.diameter*0.5 + 0.11 {
                        hit_v.insert(v.net.clone());
                    }
                }
            }
        }
        println!("{:5} ({} @ {:.2},{:.2}): hit_traces={:?} hit_vias={:?}",
            f.reference, if f.front { "F.Cu" } else { "B.Cu" }, f.position.x, f.position.y, hit_t, hit_v);
    }
    Ok(())
}
