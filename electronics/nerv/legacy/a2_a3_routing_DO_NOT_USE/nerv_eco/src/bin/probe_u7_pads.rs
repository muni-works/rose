use std::fs;
use vcad_ir::ecad::Pcb;

fn main() -> anyhow::Result<()> {
    let pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_eco_routed.pcb.json")?)?;
    for (name, cx, cy) in [("U7.42", 44.50, 9.82), ("U2.2", 53.30, 9.75), ("R76.1", 59.99, 3.00)] {
        println!("=== Pads within 2.5mm of {name} ({cx},{cy}) ===");
        for f in &pcb.footprints {
            for p in &f.pads {
                let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                if (pos.x - cx).hypot(pos.y - cy) < 2.5 {
                    println!("  {}.{} net={:?} ({:.2},{:.2}) layers={:?}", f.reference, p.number, p.net, pos.x, pos.y, p.layers);
                }
            }
        }
    }
    Ok(())
}
