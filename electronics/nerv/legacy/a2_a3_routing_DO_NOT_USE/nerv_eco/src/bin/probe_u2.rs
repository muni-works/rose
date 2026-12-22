use std::fs;
use vcad_ir::ecad::Pcb;

fn main() -> anyhow::Result<()> {
    let pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_eco_routed.pcb.json")?)?;
    println!("=== ALL BCu traces within 1.5mm of U2.2 (53.30, 9.75) ===");
    for t in &pcb.traces {
        let d1 = (t.start.x - 53.30).hypot(t.start.y - 9.75);
        let d2 = (t.end.x - 53.30).hypot(t.end.y - 9.75);
        if d1 < 1.5 || d2 < 1.5 {
            println!("  T {:?} {} w={:.2} ({:.2},{:.2})->({:.2},{:.2}) src={:?}",
                t.layer, t.net, t.width, t.start.x, t.start.y, t.end.x, t.end.y, t.source);
        }
    }
    println!("=== ALL pads of U2 ===");
    for f in &pcb.footprints {
        if f.reference == "U2" {
            for p in &f.pads {
                let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                println!("  U2.{} net={:?} pos=({:.2},{:.2}) shape={:?} layers={:?}",
                    p.number, p.net, pos.x, pos.y, p.shape, p.layers);
            }
        }
    }
    println!("=== ALL traces of Q3_G in A1 near D2 (54.90, 2.35) ===");
    let a1 = vcad_ecad_symbols::parse_kicad_pcb(&fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?).unwrap();
    for t in &a1.traces {
        if t.net == "Q3_G" && ((t.start.x - 54.9).hypot(t.start.y - 2.5) < 4.0 || (t.end.x - 54.9).hypot(t.end.y - 2.5) < 4.0) {
            println!("  A1 Q3_G {:?} ({:.2},{:.2})->({:.2},{:.2})", t.layer, t.start.x, t.start.y, t.end.x, t.end.y);
        }
    }
    for v in &a1.vias {
        if v.net == "Q3_G" && (v.position.x - 54.9).hypot(v.position.y - 2.5) < 4.0 {
            println!("  A1 Q3_G VIA ({:.2},{:.2}) d={:.2}", v.position.x, v.position.y, v.diameter);
        }
    }
    Ok(())
}
