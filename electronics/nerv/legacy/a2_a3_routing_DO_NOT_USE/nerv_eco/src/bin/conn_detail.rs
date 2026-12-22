use std::fs;
use vcad_ecad_pcb::kicad_import::parse_kicad_pcb;

fn main() {
    let pcb = parse_kicad_pcb(&fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap()).unwrap();
    let targets = ["J1","J3","J4","J5","J6","J7","J11","J12","J13","J14","J15","U13","C500","R500","R501","C2","Q2","Q5"];
    for fp in &pcb.footprints {
        if !targets.contains(&fp.reference.as_str()) { continue; }
        let th = fp.rotation.to_radians();
        let (c, s) = (th.cos(), th.sin());
        let xform = |lx: f64, ly: f64| -> (f64, f64) {
            // Note: in KiCad .kicad_pcb, rotation is CCW in math coords, i.e., x' = x*cos(a) + y*sin(a), y' = -x*sin(a) + y*cos(a)
            // Let's verify sign: for 90 deg CCW in screen coords (Y down), local +X goes to -Y (up), local +Y goes to +X (right)
            (fp.position.x + lx * c + ly * s, fp.position.y - lx * s + ly * c)
        };
        let (mut minx, mut maxx, mut miny, mut maxy) = (1e9_f64, -1e9_f64, 1e9_f64, -1e9_f64);
        for p in &fp.pads {
            let (wx, wy) = xform(p.position.x, p.position.y);
            let hw = p.size.0 * 0.5;
            let hh = p.size.1 * 0.5;
            // approximate pad bbox
            let (ew, eh) = if ((fp.rotation + p.rotation).abs() % 180.0 - 90.0).abs() < 1.0 { (hh, hw) } else { (hw, hh) };
            minx = minx.min(wx - ew); maxx = maxx.max(wx + ew);
            miny = miny.min(wy - eh); maxy = maxy.max(wy + eh);
        }
        println!("{:4} ({:45}) {:?} at ({:6.2},{:6.2}, rot={:5.1}) | pads_bbox X=[{:5.2}..{:5.2}] Y=[{:5.2}..{:5.2}] ({} pads)",
            fp.reference, fp.footprint_name.chars().take(45).collect::<String>(),
            fp.front, fp.position.x, fp.position.y, fp.rotation, minx, maxx, miny, maxy, fp.pads.len());
    }
}
