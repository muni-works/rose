use std::fs;
use vcad_ir::ecad::Pcb;

fn main() -> anyhow::Result<()> {
    let a1 = vcad_ecad_symbols::parse_kicad_pcb(&fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?)
        .map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let vcad_val: serde_json::Value = serde_json::from_str(&fs::read_to_string("/tmp/nerv_a2.vcad")?)?;
    let a2: Pcb = serde_json::from_value(vcad_val["pcb"].clone())?;

    let probes = [
        ("U2.2 HS_INP_G", 53.30, 9.75),
        ("U2.3 HS_INP",   53.30, 9.25),
        ("U7.42 HS_INP_G", 44.50, 9.82),
        ("U7.43 HS_INP",   45.00, 9.82),
        ("Q15.4 P5_GB",   56.33, 46.41),
        ("Q25.4 P5_GB",   64.33, 46.41),
        ("U1.INA_VBUS",   50.83, 6.50),
    ];
    for (name, x, y) in probes {
        println!("=== {} ({:.2}, {:.2}) ===", name, x, y);
        for t in &a1.traces {
            let d1 = (t.start.x - x).hypot(t.start.y - y);
            let d2 = (t.end.x - x).hypot(t.end.y - y);
            if d1.min(d2) < 1.2 {
                println!("  T net={:12} {:?} ({:.2},{:.2})->({:.2},{:.2}) w={:.2}", t.net, t.layer, t.start.x, t.start.y, t.end.x, t.end.y, t.width);
            }
        }
        for v in &a1.vias {
            let d = (v.position.x - x).hypot(v.position.y - y);
            if d < 1.5 {
                println!("  V net={:12} ({:.2},{:.2}) d={:.2}/{:.2}", v.net, v.position.x, v.position.y, v.diameter, v.drill);
            }
        }
    }
    // Print P5_GB traces in A1 and P5_GB pads in A2
    println!("=== A1 P5_GB traces ({}) ===", a1.traces.iter().filter(|t| t.net == "P5_GB").count());
    for t in a1.traces.iter().filter(|t| t.net == "P5_GB") {
        println!("  {:?} ({:.2},{:.2})->({:.2},{:.2})", t.layer, t.start.x, t.start.y, t.end.x, t.end.y);
    }
    println!("=== A2 P5_GB pads ===");
    for f in &a2.footprints {
        for p in &f.pads {
            if p.net.as_deref() == Some("P5_GB") {
                let pos = vcad_ecad_pcb::geometry::pad_world_position(f, p);
                println!("  {}.{} {:?} ({:.2},{:.2})", f.reference, p.number, p.layers, pos.x, pos.y);
            }
        }
    }
    Ok(())
}
