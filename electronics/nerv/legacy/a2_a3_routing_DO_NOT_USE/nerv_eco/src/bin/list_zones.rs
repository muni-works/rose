use std::fs;
fn main() {
    let s = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap();
    let mut rest = s.as_str();
    let mut i = 0;
    while let Some(pos) = rest.find("\t(zone\n") {
        i += 1;
        rest = &rest[pos + 7..];
        let end = rest.find("\n\t)").unwrap();
        let z = &rest[..end];
        let net = z.lines().find(|l| l.contains("(net_name ")).unwrap_or("").trim();
        let lay = z.lines().find(|l| l.contains("(layer ")).unwrap_or("").trim();
        let mut x0 = 1e9_f64; let mut x1 = -1e9_f64; let mut y0 = 1e9_f64; let mut y1 = -1e9_f64;
        if let Some(pp) = z.find("(polygon") {
            let pe = z[pp..].find("(filled_polygon").or(Some(z.len()-pp)).unwrap() + pp;
            for tok in z[pp..pe].split("(xy ").skip(1) {
                let p: Vec<f64> = tok.split(|c: char| c == ')' || c.is_whitespace()).filter_map(|t| t.parse().ok()).collect();
                if p.len() >= 2 { x0 = x0.min(p[0]); x1 = x1.max(p[0]); y0 = y0.min(p[1]); y1 = y1.max(p[1]); }
            }
        }
        println!("{:2}: {:28} {:16} X=[{:5.1}..{:5.1}] Y=[{:5.1}..{:5.1}]", i, net, lay, x0, x1, y0, y1);
    }
}
