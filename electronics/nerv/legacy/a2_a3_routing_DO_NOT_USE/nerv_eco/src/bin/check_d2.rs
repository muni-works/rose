use vcad_ir::ecad::PcbLayer;
fn main() {
    let pcb: vcad_ir::ecad::Pcb = serde_json::from_str(&std::fs::read_to_string("/tmp/nerv_eco_routed.pcb.json").unwrap()).unwrap();
    println!("Traces near x=52..55, y=1.5..4.2:");
    for t in &pcb.traces {
        let x0 = t.start.x.min(t.end.x); let x1 = t.start.x.max(t.end.x);
        let y0 = t.start.y.min(t.end.y); let y1 = t.start.y.max(t.end.y);
        if x1 >= 52.0 && x0 <= 55.0 && y1 >= 1.5 && y0 <= 4.2 {
            println!("  {} {:?} w={:.2} ({:.2},{:.2})->({:.2},{:.2})", t.net, t.layer, t.width, t.start.x, t.start.y, t.end.x, t.end.y);
        }
    }
    println!("Vias near x=52..55, y=1.5..4.2:");
    for v in &pcb.vias {
        if v.position.x >= 52.0 && v.position.x <= 55.0 && v.position.y >= 1.5 && v.position.y <= 4.2 {
            println!("  {} ({:.2},{:.2}) d={:.2}", v.net, v.position.x, v.position.y, v.diameter);
        }
    }
}
