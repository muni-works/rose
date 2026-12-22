use std::fs;
use vcad_ir::ecad::Pcb;

fn main() -> anyhow::Result<()> {
    let pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_eco_routed.pcb.json")?)?;
    for (label, cx, cy, rad) in [
        ("U2.2 (HS_INP_G)", 53.30, 9.75, 1.5),
        ("D2 (Q3_G)", 54.90, 2.90, 2.5),
        ("R77 (ETH_TXD1)", 52.50, 12.00, 1.8),
    ] {
        println!("=== {label} within {rad} mm ===");
        for t in &pcb.traces {
            let d1 = (t.start.x - cx).hypot(t.start.y - cy);
            let d2 = (t.end.x - cx).hypot(t.end.y - cy);
            if d1 < rad || d2 < rad {
                if matches!(t.net.as_str(), "+3V3" | "HS_INP" | "HS_INP_G" | "Q3_G" | "ETH_TXD1" | "INA_VBUS") {
                    println!("  T {:?} {} w={:.2} ({:.2},{:.2})->({:.2},{:.2}) src={:?}",
                        t.layer, t.net, t.width, t.start.x, t.start.y, t.end.x, t.end.y, t.source);
                }
            }
        }
        for v in &pcb.vias {
            if (v.position.x - cx).hypot(v.position.y - cy) < rad {
                println!("  V {} d={:.2} ({:.2},{:.2}) src={:?}", v.net, v.diameter, v.position.x, v.position.y, v.source);
            }
        }
    }
    // Also check all split nets' island coordinates
    let all_nets: Vec<String> = pcb.nets.iter().map(|n| n.name.clone()).collect();
    let islands = vcad_ecad_pcb::drc::net_islands(&pcb, &all_nets);
    println!("=== Split nets detailed ===");
    for n in ["+3V3", "+5V", "+5V_BK", "GND", "ETH_TXD1", "HS_INP_G", "Q3_G"] {
        println!("  {} -> {} islands", n, islands.get(n).copied().unwrap_or(0));
    }
    Ok(())
}
