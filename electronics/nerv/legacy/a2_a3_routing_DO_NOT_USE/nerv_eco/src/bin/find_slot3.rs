use std::fs;
use vcad_ir::ecad::Pcb;

fn main() -> anyhow::Result<()> {
    let pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_eco_routed.pcb.json")?)?;
    let mut best = Vec::new();
    let mut x = 50.8_f64;
    while x <= 53.0 {
        let mut y = 5.0_f64;
        while y <= 8.8 {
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
            if min_t >= 0.11 && min_v >= 0.11 {
                best.push((min_t.min(min_v), x, y, min_t, min_v));
            }
            y += 0.05;
        }
        x += 0.05;
    }
    best.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    println!("Clean via slots in x=50.8..53.0, y=5.0..8.8 ({} total):", best.len());
    for (_, x, y, mt, mv) in best.iter().take(12) {
        println!("  ({:.2}, {:.2}) clr_t={:.3} clr_v={:.3}", x, y, mt, mv);
    }
    Ok(())
}
