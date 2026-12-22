use std::fs;
use vcad_ir::ecad::{Pcb, PcbLayer};
fn main() -> anyhow::Result<()> {
    let vcad_val: serde_json::Value = serde_json::from_str(&fs::read_to_string("/tmp/nerv_a2.vcad")?)?;
    let a2: Pcb = serde_json::from_value(vcad_val["pcb"].clone())?;
    for f in &a2.footprints {
        if f.reference == "U7" {
            for p in &f.pads {
                let n: i32 = p.number.parse().unwrap_or(0);
                if (62..=75).contains(&n) {
                    let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                    println!("U7.{} ({:.2},{:.2}) net={:?}", p.number, pos.x, pos.y, p.net);
                }
            }
        }
    }
    let a1_text = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?;
    let a1 = vcad_ecad_symbols::parse_kicad_pcb(&a1_text).map_err(|e| anyhow::anyhow!("{e:?}"))?;
    println!("=== B.Cu traces in x=40.0..47.5, y=7.6..9.1 ===");
    for t in &a1.traces {
        if t.layer == PcbLayer::BCu
            && t.start.x.max(t.end.x) >= 40.0 && t.start.x.min(t.end.x) <= 47.5
            && t.start.y.max(t.end.y) >= 7.6 && t.start.y.min(t.end.y) <= 9.1 {
            println!("  {} ({:.2},{:.2})->({:.2},{:.2}) w={:.2}", t.net, t.start.x, t.start.y, t.end.x, t.end.y, t.width);
        }
    }
    println!("=== B.Cu vias in x=40.0..47.5, y=7.6..9.1 ===");
    for v in &a1.vias {
        if v.position.x >= 40.0 && v.position.x <= 47.5 && v.position.y >= 7.6 && v.position.y <= 9.1 {
            println!("  {} ({:.2},{:.2}) d={:.2}", v.net, v.position.x, v.position.y, v.diameter);
        }
    }
    Ok(())
}
