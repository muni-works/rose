//! Nod angle sensor: magnet 6 x 2.5 mm, magnetised across, chip opposite. How much does being off-centre cost, and the steel axle behind it?
//! rustc -O -o /tmp/angle tools/nod_angle_model.rs && /tmp/angle        By hand model, nothing measured. Br 1.3 T assumed.
//! Field from the charge on the magnet's side wall. Steel behind: a mirror image of the magnet, turned round (endless flat steel, the worst case).
const R: f64 = 3.0; const H: f64 = 2.5; const PI: f64 = std::f64::consts::PI;
/// Field across (mT) at x, y and `z` mm in front of the magnet's face, magnetised along x.
fn b(x: f64, y: f64, z: f64) -> (f64, f64) {
    let (n, m) = (180, 20); let (mut bx, mut by) = (0.0, 0.0);
    for i in 0..n { let p = 2.0 * PI * (i as f64 + 0.5) / n as f64; for j in 0..m { let d = H * (j as f64 + 0.5) / m as f64;
        let (dx, dy, dz) = (x - R * p.cos(), y - R * p.sin(), z + d); let q = p.cos() * R * 2.0 * PI / n as f64 * H / m as f64 / (dx * dx + dy * dy + dz * dz).powf(1.5); bx += q * dx; by += q * dy; } }
    (-bx * 1300.0 / 4.0 / PI, -by * 1300.0 / 4.0 / PI)
}
fn total(x: f64, y: f64, z: f64, behind: f64) -> (f64, f64) { let a = b(x, y, z); if behind > 50.0 { return a; } let c = b(x, y, z + H + 2.0 * behind); (a.0 - c.0, a.1 - c.1) }
/// Angle error (deg) at nod `t`: chip off by `c` along `u`, magnet off by `m` along `v` in the turning axle.
fn err(t: f64, c: f64, u: f64, m: f64, v: f64, z: f64, behind: f64) -> f64 {
    let (cx, cy) = (c * u.cos(), c * u.sin()); let (x, y) = (cx * t.cos() + cy * t.sin() - m * v.cos(), -cx * t.sin() + cy * t.cos() - m * v.sin());
    let f = total(x, y, z, behind); let s = if f.0 < 0.0 { -1.0 } else { 1.0 }; (s * f.1).atan2(s * f.0) * 180.0 / PI
}
fn main() {
    println!("field on the axis, mT, 0.5 / 1 / 1.7 / 2.3 mm from the face to the sensing point:"); for h in [99.0, 3.0, 1.5, 0.5] { print!("  steel {h} mm behind:"); for z in [0.5, 1.0, 1.7, 2.3] { print!(" {:.0}", total(0.0, 0.0, z, h).0.abs()); } println!(); }
    println!("worst angle error, deg, over 25 deg of nod both ways: as it is / after setting zero once in the middle:");
    for (c, m) in [(0.30, 0.05), (0.20, 0.05), (0.55, 0.05)] { for z in [1.0, 1.7, 2.3] { let (mut raw, mut set) = (0.0f64, 0.0f64);
        for i in 0..12 { for k in 0..12 { let (u, v) = (i as f64 * PI / 6.0, k as f64 * PI / 6.0); let zero = err(0.0, c, u, m, v, z, 1.5); for a in [-25.0, -12.0, 0.0, 12.0, 25.0f64] { let e = err(a * PI / 180.0, c, u, m, v, z, 1.5); raw = raw.max(e.abs()); set = set.max((e - zero).abs()); } } }
        println!("  off by {:.2} mm, {z} mm: {raw:.2} / {set:.2}", c + m); } }
}
