use std::fs;
fn check(path: &str) {
    let s = fs::read_to_string(path).unwrap();
    let (mut minx, mut maxx) = (1e9_f64, -1e9_f64);
    let (mut miny, mut maxy) = (1e9_f64, -1e9_f64);
    let (mut minz, mut maxz) = (1e9_f64, -1e9_f64);
    let mut rest = s.as_str();
    while let Some(i) = rest.find("point [") {
        rest = &rest[i + 7..];
        let end = rest.find(']').unwrap();
        for trip in rest[..end].split(',') {
            let p: Vec<f64> = trip.split_whitespace().filter_map(|t| t.parse().ok()).collect();
            if p.len() == 3 {
                // KiCad VRML: x_kicad = x*2.54, y_kicad = -y*2.54, z_kicad = z*2.54
                let (x, y, z) = (p[0]*2.54, -p[1]*2.54, p[2]*2.54);
                minx = minx.min(x); maxx = maxx.max(x);
                miny = miny.min(y); maxy = maxy.max(y);
                minz = minz.min(z); maxz = maxz.max(z);
            }
        }
        rest = &rest[end + 1..];
    }
    println!("{}: X=[{:.2}..{:.2}] (W={:.2})  Y_pcb=[{:.2}..{:.2}] (H={:.2})  Z=[{:.2}..{:.2}]",
        path, minx, maxx, maxx-minx, miny, maxy, maxy-miny, minz, maxz);
}
fn main() {
    check("electronics/nerv/nerv.3dshapes/AMASS_XT30PW22_M_easyeda.wrl");
    check("electronics/nerv/nerv.3dshapes/AMASS_XT90PW22_M_easyeda.wrl");
}
