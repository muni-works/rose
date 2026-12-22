use std::fs;
use vcad_ir::ecad::{Pcb, PcbLayer};
fn main() -> anyhow::Result<()> {
    let pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_eco_routed.pcb.json")?)?;
    println!("=== B.Cu traces under U3 (x=47.0..50.5, y=4.0..8.5) ===");
    for t in &pcb.traces {
        if t.layer == PcbLayer::BCu
            && t.start.x.max(t.end.x) >= 47.0 && t.start.x.min(t.end.x) <= 50.5
            && t.start.y.max(t.end.y) >= 4.0 && t.start.y.min(t.end.y) <= 8.5 {
            println!("  {} ({:.2},{:.2})->({:.2},{:.2}) w={:.2}", t.net, t.start.x, t.start.y, t.end.x, t.end.y, t.width);
        }
    }
    println!("=== B.Cu traces near x=51.5..52.5, y=3.5..7.5 ===");
    for t in &pcb.traces {
        if t.layer == PcbLayer::BCu
            && t.start.x.max(t.end.x) >= 51.5 && t.start.x.min(t.end.x) <= 52.5
            && t.start.y.max(t.end.y) >= 3.5 && t.start.y.min(t.end.y) <= 7.5 {
            println!("  {} ({:.2},{:.2})->({:.2},{:.2}) w={:.2}", t.net, t.start.x, t.start.y, t.end.x, t.end.y, t.width);
        }
    }
    println!("=== R84 & C704 pads ===");
    for f in &pcb.footprints {
        if f.reference == "R84" || f.reference == "C704" {
            println!("{} at ({:.2},{:.2}) front={} name={}", f.reference, f.position.x, f.position.y, f.front, f.footprint_name);
            for p in &f.pads {
                let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                println!("  pad {} {:?} at ({:.3},{:.3}) net={:?}", p.number, p.shape, pos.x, pos.y, p.net);
            }
        }
    }
    Ok(())
}
