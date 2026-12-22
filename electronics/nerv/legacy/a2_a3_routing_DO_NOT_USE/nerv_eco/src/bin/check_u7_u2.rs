use std::fs;
use vcad_ir::ecad::{Pcb, PcbLayer};
fn main() -> anyhow::Result<()> {
    let a1_text = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?;
    let a1 = vcad_ecad_symbols::parse_kicad_pcb(&a1_text).map_err(|e| anyhow::anyhow!("{e:?}"))?;
    println!("=== B.Cu traces & ALL vias under U7.68/69 (x=43.5..46.0, y=8.5..13.0) ===");
    for t in &a1.traces {
        if t.layer == PcbLayer::BCu
            && t.start.x.max(t.end.x) >= 43.5 && t.start.x.min(t.end.x) <= 46.0
            && t.start.y.max(t.end.y) >= 8.5 && t.start.y.min(t.end.y) <= 13.0 {
            println!("  T {} ({:.2},{:.2})->({:.2},{:.2}) w={:.2}", t.net, t.start.x, t.start.y, t.end.x, t.end.y, t.width);
        }
    }
    for v in &a1.vias {
        if v.position.x >= 43.5 && v.position.x <= 46.0 && v.position.y >= 8.5 && v.position.y <= 13.0 {
            println!("  V {} ({:.2},{:.2}) d={:.2}", v.net, v.position.x, v.position.y, v.diameter);
        }
    }
    println!("=== ALL vias near U2/Q3/U3 (x=50.0..54.0, y=3.5..11.0) ===");
    for v in &a1.vias {
        if v.position.x >= 50.0 && v.position.x <= 54.0 && v.position.y >= 3.5 && v.position.y <= 11.0 {
            println!("  V {} ({:.2},{:.2}) d={:.2}", v.net, v.position.x, v.position.y, v.diameter);
        }
    }
    // Check clean via slots under U7.68/69 (x=43.8..45.6, y=10.8..12.8)
    println!("=== Clean via slots under U7.68/69 (x=43.8..45.6, y=10.8..12.8) ===");
    for ix in 438..=456 {
        for iy in 108..=128 {
            if ix % 2 != 0 || iy % 2 != 0 { continue; }
            let x = ix as f64 * 0.1; let y = iy as f64 * 0.1;
            let mut clr = 999.0_f64;
            for t in &a1.traces {
                let dx = t.end.x - t.start.x; let dy = t.end.y - t.start.y;
                let l2 = dx*dx + dy*dy;
                let tt = if l2 < 1e-12 { 0.0 } else { (((x-t.start.x)*dx + (y-t.start.y)*dy)/l2).clamp(0.0,1.0) };
                let d = (x-(t.start.x+tt*dx)).hypot(y-(t.start.y+tt*dy)) - t.width*0.5 - 0.175;
                clr = clr.min(d);
            }
            for v in &a1.vias {
                clr = clr.min((x-v.position.x).hypot(y-v.position.y) - v.diameter*0.5 - 0.175);
            }
            if clr >= 0.12 {
                println!("  ({:.2}, {:.2}) clr={:.3}", x, y, clr);
            }
        }
    }
    Ok(())
}
