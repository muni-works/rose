use std::fs;
use vcad_ir::ecad::Pcb;

fn main() -> anyhow::Result<()> {
    let pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_eco_routed.pcb.json")?)?;
    // Fill all 25 zones with vcad copper_pour and check KiCad-equivalent connectivity!
    let mut pcb_filled = pcb.clone();
    let filled = vcad_ecad_pcb::copper_pour::fill_zones(&pcb_filled);
    println!("Filled {} zones (out of {})", filled.len(), pcb_filled.zones.len());
    // Check free via slots in x=51.0..53.5, y=5.5..8.8 (true F.Cu pad check for Q3)
    for (x, y) in [(51.50, 7.80), (51.50, 7.50), (51.60, 8.00), (51.50, 8.20), (51.40, 7.30), (52.00, 7.60), (52.00, 8.00)] {
        let mut min_t = 99.0_f64;
        let mut min_v = 99.0_f64;
        for t in &pcb.traces {
            if t.net == "HS_INP_G" { continue; }
            let (dx, dy) = (t.end.x - t.start.x, t.end.y - t.start.y);
            let l2 = dx * dx + dy * dy;
            let tt = if l2 < 1e-12 { 0.0 } else { (((x - t.start.x) * dx + (y - t.start.y) * dy) / l2).clamp(0.0, 1.0) };
            let d = (x - (t.start.x + tt * dx)).hypot(y - (t.start.y + tt * dy)) - t.width * 0.5 - 0.175;
            min_t = min_t.min(d);
        }
        for v in &pcb.vias {
            min_v = min_v.min((v.position.x - x).hypot(v.position.y - y) - v.diameter * 0.5 - 0.175);
        }
        println!("  slot ({:.2},{:.2}): clr_trace={:.3} clr_via={:.3}", x, y, min_t, min_v);
    }
    Ok(())
}
