use std::fs;
use vcad_ir::ecad::Pcb;

fn main() -> anyhow::Result<()> {
    let pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_eco_routed.pcb.json")?)?;
    println!("=== ALL traces within 2.5mm of U7.42 (44.50, 9.82) ===");
    for t in &pcb.traces {
        let d1 = (t.start.x - 44.50).hypot(t.start.y - 9.82);
        let d2 = (t.end.x - 44.50).hypot(t.end.y - 9.82);
        if (d1 < 2.5 || d2 < 2.5) && matches!(t.layer, vcad_ir::ecad::PcbLayer::BCu) {
            println!("  T {:?} {} w={:.2} ({:.2},{:.2})->({:.2},{:.2}) src={:?}",
                t.layer, t.net, t.width, t.start.x, t.start.y, t.end.x, t.end.y, t.source);
        }
    }
    println!("=== ALL vias within 2.5mm of U7.42 (44.50, 9.82) ===");
    for v in &pcb.vias {
        if (v.position.x - 44.50).hypot(v.position.y - 9.82) < 2.5 {
            println!("  V {} d={:.2} ({:.2},{:.2}) src={:?}", v.net, v.diameter, v.position.x, v.position.y, v.source);
        }
    }
    println!("=== U7 pins 39..47 ===");
    for f in &pcb.footprints {
        if f.reference == "U7" {
            for p in &f.pads {
                if let Ok(n) = p.number.parse::<u32>() {
                    if (39..=47).contains(&n) {
                        let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                        println!("  U7.{} net={:?} pos=({:.2},{:.2}) shape={:?}", p.number, p.net, pos.x, pos.y, p.shape);
                    }
                }
            }
        }
    }
    Ok(())
}
