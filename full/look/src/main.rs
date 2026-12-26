// rook-look MESHES OUT [samples]   checks that motors and battery fit, then draws the pictures. MESHES holds head, head-dark, neck, foot (.stl), full size
mod mesh; mod motors; mod render; mod shape;
use mesh::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let (dir, out) = (&a[1], &a[2]); let sm: usize = a.get(3).map_or(6, |s| s.parse().unwrap()); let th = 8; let white = [0.93, 0.93, 0.925];
    let one = |i: usize, h: f64| { let (lo, hi) = shape::bounds(i); surf(&|p| shape::part(i, p), lo, hi, h, if i == 10 { [0.66, 0.72, 0.82] } else { white }) };
    let h = |i: usize| if sm > 4 { if i == 6 || i == 7 { 1.0 } else { 1.4 } } else { 2.0 };
    let parts: Vec<Vec<T>> = std::thread::scope(|s| { let v: Vec<_> = (0..shape::PARTS.len()).map(|i| s.spawn(move || one(i, h(i)))).collect(); v.into_iter().map(|x| x.join().unwrap()).collect() });
    // fit: smallest distance from each motor to the uncut skin
    let ms = motors::list(); println!("room between motor and outside, mm");
    for m in &ms { let (lo, hi) = motors::bounds(m); let (lo, hi) = (lo.map(|x| x - 20.0), hi.map(|x| x + 20.0)); let s = surf(&shape::skin, lo, hi, 3.0, white);
        let (d, p) = s.iter().flat_map(|t| t.p).map(|p| (motors::dist(m, p), p)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((99.0, [0.0; 3])); println!("  {} {:<26} {:6.1}  nearest at {:.0} {:.0} {:.0}", if d < motors::need(m) { "!!" } else { "ok" }, m.n, d, p[0], p[1], p[2]); }
    for (i, m) in ms.iter().enumerate() { for n in &ms[i + 1..] { let (lo, hi) = motors::bounds(m); let s = surf(&|p| motors::dist(m, p), lo, hi, 3.0, white); let d = s.iter().flat_map(|t| t.p).map(|p| motors::dist(n, p)).fold(1e9, f64::min); if d < 1.0 { println!("  touching: {} / {} {:.1}", m.n, n.n, d); } } }
    // widths and depths
    let ext = |i: usize, k: usize| parts[i].iter().flat_map(|t| t.p).fold((1e9, -1e9), |a: (f64, f64), p| (a.0.min(p[k]), a.1.max(p[k])));
    for (i, n) in shape::PARTS.iter().enumerate() { println!("  {:<10} x {:.0}..{:.0}  y {:.0}..{:.0}  z {:.0}..{:.0}", n, ext(i, 0).0, ext(i, 0).1, ext(i, 1).0, ext(i, 1).1, ext(i, 2).0, ext(i, 2).1); }
    for (n, z) in [("mid thigh", 613.5), ("above the knee", 550.0), ("knee", shape::KNEE_Z), ("calf", 314.0), ("ankle", 110.0)] { let (w, d) = shape::leg(z); println!("  leg {n:<15} z {z:.0}  width {w:.0}  depth {d:.0}"); }
    { let e = parts[3].iter().flat_map(|t| t.p).map(|p| shape::part(2, p)).fold(1e9, f64::min); println!("  upper arm to forearm {e:.1}"); }
    // hip: how far each joint turns before covers touch, everything else standing. The other leg counts for turning and inward
    let pick = |v: &[usize]| -> Vec<shape::V> { v.iter().flat_map(|&i| parts[i].iter().step_by(23).map(|t| t.p[0])).collect() };
    let sweep = |mv: &[usize], st: &[usize], other: bool, c: shape::V, k: usize, sgn: f64| -> f64 { let pts: Vec<_> = pick(mv).into_iter().filter(|p| st.iter().all(|&s| shape::part(s, *p) > -1.0)).collect(); for d in (4..=150).step_by(2) { let (sn, cs) = (sgn * d as f64).to_radians().sin_cos(); let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        for p in &pts { let mut r = *p; let (a, b) = (p[i] - c[i], p[j] - c[j]); r[i] = c[i] + a * cs - b * sn; r[j] = c[j] + a * sn + b * cs;
            if st.iter().any(|&s| shape::part(s, r) < -1.5) || (other && r[1] < 1.0) { return d as f64 - 2.0; } } } 150.0 };
    let (pc, rc, leg) = ([0.0, 0.0, shape::PITCH_Z], shape::HIP, vec![6, 7]);
    println!("  hip range from covers alone: forward {:.0}, back {:.0}", sweep(&leg, &[5, 4, 0], false, pc, 1, -1.0), sweep(&leg, &[5, 4, 0], false, pc, 1, 1.0));
    let fix = [5, 6]; println!("  outward {:.0}, inward {:.0} (to the middle)", sweep(&[7, 8, 9], &fix, false, rc, 0, 1.0), sweep(&[7, 8, 9], &fix, true, rc, 0, -1.0));
    println!("  turn {:.0} / {:.0}", sweep(&[7, 8], &[5, 6], true, rc, 2, 1.0), sweep(&[7, 8], &[5, 6], true, rc, 2, -1.0));
    // arms swinging around the first shoulder axis, everything else standing
    { let pts: Vec<_> = [2, 3, 10].iter().flat_map(|&i| parts[i].iter().step_by(17).map(move |t| (i, t.p[0]))).filter(|(_, p)| p[2] < shape::SH[2] - 130.0).collect(); let (c, s) = (shape::TILT.to_radians().cos(), shape::TILT.to_radians().sin()); let ax = [0.0, c, -s];
      for deg in [-90.0f64, -60.0, -45.0, -30.0, -20.0, -10.0, 0.0, 10.0, 20.0, 30.0, 45.0, 60.0] { let (cs, sn) = (deg.to_radians().cos(), deg.to_radians().sin()); let mut b = (1e9, 0, 0); for (i, p) in &pts { let d = sub(*p, shape::SH); let (x, k) = (cross(ax, d), dot(ax, d)); let r = [0, 1, 2].map(|j| shape::SH[j] + d[j] * cs + x[j] * sn + ax[j] * k * (1.0 - cs)); for st in [0, 4, 5, 6, 7] { let v = shape::part(st, r); if v < b.0 { b = (v, *i, st); } } } println!("  arm swung {deg:4.0}: {:.0} between {} and {}", b.0, shape::PARTS[b.1], shape::PARTS[b.2]); } }
    // knee bent: does the shin run into the thigh?
    for deg in [60.0f64, 90.0, 100.0, 108.0] { let (c, s) = (deg.to_radians().cos(), deg.to_radians().sin()); let w = parts[8].iter().flat_map(|t| t.p).map(|p| { let z = p[2] - shape::KNEE_Z; shape::part(7, [p[0] * c + z * s, p[1], shape::KNEE_Z - p[0] * s + z * c]) }).fold(1e9, f64::min); println!("  knee at {deg}: thigh to shin {w:.1}"); }
    if let Some(d) = std::env::var_os("STL") { let d = d.to_string_lossy().into_owned(); for (p, n) in parts.iter().zip(shape::PARTS) { let both: Vec<T> = p.iter().cloned().chain(mirror(p)).collect(); write(&format!("{d}/{}.stl", n.replace(' ', "-")), &both); } }
    if sm == 0 { return; }
    let mut new: Vec<T> = parts.iter().flat_map(|p| p.iter().cloned().chain(mirror(p))).collect(); 
    for (f, c) in [("head", white), ("head-dark", [0.04; 3]), ("neck", white), ("foot", white)] { new.extend(read(&format!("{dir}/{f}.stl"), c)); }
    let ghost: Vec<T> = ms.iter().flat_map(|m| { let (lo, hi) = motors::bounds(m); let s = surf(&|p| motors::dist(m, p) - 0.0, lo, hi, 2.0, m.col); if m.c[1] < 1.0 { s } else { let r = mirror(&s); s.into_iter().chain(r).collect() } }).collect();
    let s = 0.72; let hh = 1400;
    for (n, sc) in [("new", render::Scene::new(new)), ("mot", render::Scene::new(ghost))] { for (v, az, el, w) in [("front", 0.0, 0.0, 560), ("side", 90.0, 0.0, 330), ("quarter", 38.0, 8.0, 560)] {
        let im = sc.shot(az, el, w, hh, s, 925.0, sm, th); let mut b = format!("P6 {w} {hh} 255\n").into_bytes(); b.extend(im); std::fs::write(format!("{out}/{n}-{v}.ppm"), b).unwrap(); } }
}
