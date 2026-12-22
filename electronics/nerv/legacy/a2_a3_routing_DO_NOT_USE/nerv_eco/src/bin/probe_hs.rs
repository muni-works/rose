use std::fs;
use vcad_ir::ecad::Pcb;

fn main() -> anyhow::Result<()> {
    let pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_eco_routed.pcb.json")?)?;
    println!("=== HS_INP_G traces & vias ===");
    for t in &pcb.traces {
        if t.net == "HS_INP_G" {
            println!("  T {:?} w={:.2} ({:.2},{:.2})->({:.2},{:.2})", t.layer, t.width, t.start.x, t.start.y, t.end.x, t.end.y);
        }
    }
    for v in &pcb.vias {
        if v.net == "HS_INP_G" {
            println!("  V ({:.2},{:.2}) d={:.2}", v.position.x, v.position.y, v.diameter);
        }
    }
    println!("=== HS_INP traces ===");
    for t in &pcb.traces {
        if t.net == "HS_INP" {
            println!("  T {:?} w={:.2} ({:.2},{:.2})->({:.2},{:.2})", t.layer, t.width, t.start.x, t.start.y, t.end.x, t.end.y);
        }
    }
    println!("=== ALL BCu traces near (51.90, 8.85) r=1.2 ===");
    for t in &pcb.traces {
        if t.layer == vcad_ir::ecad::PcbLayer::BCu
            && ((t.start.x - 51.90).hypot(t.start.y - 8.85) < 1.2 || (t.end.x - 51.90).hypot(t.end.y - 8.85) < 1.2)
        {
            println!("  BCu {} ({:.2},{:.2})->({:.2},{:.2})", t.net, t.start.x, t.start.y, t.end.x, t.end.y);
        }
    }
    Ok(())
}
