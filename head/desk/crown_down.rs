// Dimensions and poses in the upright v3 head frame, mm. +X face, +Z crown.
type P = [f64; 3];
type Tri = [P; 3];
type Mesh = Vec<Tri>;
#[derive(Clone, Copy, Debug)]
struct B(P, P);
impl B {
    fn grow(self, g: f64) -> Self {
        Self(add(self.0, [-g; 3]), add(self.1, [g; 3]))
    }
    fn sweep(self, p: P, q: P) -> Self {
        Self(
            add(self.0, std::array::from_fn(|i| p[i].min(q[i]))),
            add(self.1, std::array::from_fn(|i| p[i].max(q[i]))),
        )
    }
    fn overlaps(self, b: B) -> bool {
        (0..3).all(|i| self.0[i] <= b.1[i] && self.1[i] >= b.0[i])
    }
    fn hits(self, t: &Tri) -> bool {
        for i in 0..3 {
            if t.iter().all(|p| p[i] < self.0[i]) || t.iter().all(|p| p[i] > self.1[i]) {
                return false;
            }
        }
        let mut v = t.to_vec();
        for i in 0..3 {
            v = clip(&v, |p| p[i] - self.0[i]);
            v = clip(&v, |p| self.1[i] - p[i]);
            if v.is_empty() {
                return false;
            }
        }
        true
    }
}
fn add(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] + b[i])
}
fn clip(v: &[P], f: impl Fn(P) -> f64) -> Vec<P> {
    let mut out = vec![];
    for i in 0..v.len() {
        let a = v[i];
        let b = v[(i + 1) % v.len()];
        let (u, w) = (f(a), f(b));
        if u >= 0. {
            out.push(a)
        }
        if (u >= 0.) != (w >= 0.) {
            out.push(std::array::from_fn(|k| a[k] + (b[k] - a[k]) * u / (u - w)))
        }
    }
    out
}
fn fan(m: &mut Mesh, v: &[P]) {
    for i in 2..v.len() {
        m.push([v[0], v[i - 1], v[i]])
    }
}
fn rings() -> Vec<Vec<P>> {
    let src = include_str!("skul3_loft.loon");
    src.split("[sketch 0 0 ")
        .skip(1)
        .map(|s| {
            let z = s.split_whitespace().next().unwrap().parse().unwrap();
            let xy: Vec<f64> = s
                .split("polygon #[")
                .nth(1)
                .unwrap()
                .split(']')
                .next()
                .unwrap()
                .split_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();
            assert_eq!(xy.len(), 192);
            xy.chunks(2).map(|p| [p[0], p[1], z]).collect()
        })
        .collect()
}
fn shell(h: f64) -> (Mesh, Mesh, Mesh) {
    let r = rings();
    let mut skin = vec![];
    let mut lining = vec![];
    let mut lip = vec![];
    let plane = |p: P| p[2] + 0.404026 * p[0] - h;
    let inner = |[x, y, z]: P| {
        [
            -14. + (x + 14.) * 0.96,
            y * 0.955,
            z - 2.4 * ((z - 96.) / 61.).max(0.),
        ]
    };
    for pair in r.windows(2) {
        for i in 0..96 {
            let j = (i + 1) % 96;
            for t in [
                [pair[0][i], pair[0][j], pair[1][j]],
                [pair[0][i], pair[1][j], pair[1][i]],
            ] {
                let q = clip(&t, plane);
                fan(&mut skin, &q);
                fan(
                    &mut lining,
                    &q.iter().rev().copied().map(inner).collect::<Vec<_>>(),
                );
                for k in 0..q.len() {
                    let a = q[k];
                    let b = q[(k + 1) % q.len()];
                    if plane(a).abs() < 1e-6 && plane(b).abs() < 1e-6 {
                        fan(&mut lip, &[b, a, inner(a), inner(b)])
                    }
                }
            }
        }
    }
    let cap = r.last().unwrap();
    fan(&mut skin, cap);
    fan(
        &mut lining,
        &cap.iter().rev().copied().map(inner).collect::<Vec<_>>(),
    );
    // Close the clipped jaw with a fan, including the flat at z=8.
    let mut ends = vec![];
    for edge in lip.chunks(2) {
        ends.push((edge[0][0], edge[0][1]))
    }
    for i in 0..96 {
        let v = clip(&[r[0][i], r[0][(i + 1) % 96]], plane);
        if v.len() > 1 {
            let a = v[0];
            let b = if v[1] == a { v[2] } else { v[1] };
            if a != b {
                ends.push((a, b))
            }
        }
    }
    lip.clear();
    for (a, b) in ends {
        skin.push([a, b, [0., 0., h]]);
        lining.push([add(b, [0., 0., 2.]), add(a, [0., 0., 2.]), [0., 0., h + 2.]]);
        fan(&mut lip, &[a, b, inner(b), inner(a)]);
        fan(
            &mut lip,
            &[a, b, add(b, [0., 0., 2.]), add(a, [0., 0., 2.])],
        );
    }
    (skin, lining, lip)
}
use std::f64::consts::TAU;
type Ring = Vec<[f64; 2]>;
fn circle(r: f64) -> Ring {
    (0..64)
        .map(|i| {
            let a = TAU * i as f64 / 64.;
            [4. + r * a.cos(), r * a.sin()]
        })
        .collect()
}
fn hull(mut pts: Ring) -> Ring {
    pts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut out = vec![];
    for _ in 0..2 {
        let mut side: Ring = vec![];
        for &p in &pts {
            while side.len() > 1 {
                let n = side.len();
                let a = side[n - 2];
                let b = side[n - 1];
                if (b[0] - a[0]) * (p[1] - a[1]) > (b[1] - a[1]) * (p[0] - a[0]) {
                    break;
                }
                side.pop();
            }
            side.push(p)
        }
        side.pop();
        out.extend(side);
        pts.reverse()
    }
    out
}
fn trim(m: &Mesh, ring: &Ring) -> (Mesh, Mesh) {
    let mut keep = vec![];
    let mut removed = vec![];
    for t in m {
        if t.iter().all(|p| p[2] > 68.) {
            keep.push(*t);
            continue;
        }
        let mut q = clip(t, |p| 68. - p[2]);
        fan(&mut keep, &clip(t, |p| p[2] - 68.));
        for (i, a) in ring.iter().enumerate() {
            if q.is_empty() {
                break;
            }
            let b = ring[(i + 1) % ring.len()];
            let f = |p: P| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
            fan(&mut keep, &clip(&q, |p| -f(p)));
            q = clip(&q, f);
        }
        fan(&mut removed, &q);
    }
    (keep, removed)
}
fn cyl_z(cx: f64, cy: f64, r: f64, z: f64, h: f64, n: usize) -> Vec<B> {
    (0..n)
        .map(|i| {
            let a = r * (2. * i as f64 / n as f64 - 1.);
            let b = a + 2. * r / n as f64;
            let d = (r * r - a.abs().min(b.abs()).powi(2)).sqrt();
            B([cx + a, cy - d, z], [cx + b, cy + d, z + h])
        })
        .collect()
}
fn cyl_y(cx: f64, cz: f64, r: f64, y: f64, h: f64, n: usize) -> Vec<B> {
    (0..n)
        .map(|i| {
            let a = r * (2. * i as f64 / n as f64 - 1.);
            let b = a + 2. * r / n as f64;
            let d = (r * r - a.abs().min(b.abs()).powi(2)).sqrt();
            B([cx + a, y, cz - d], [cx + b, y + h, cz + d])
        })
        .collect()
}
fn disk(r: f64, z: f64, h: f64) -> Vec<B> {
    cyl_z(4., 0., r, z, h, 64)
}
fn parts() -> Vec<Vec<B>> {
    // Option 03: internal RS00 yaw (z=39..90) + vertical occiput nogn + split 3x21700 arc + short EduLite 05 tilt neck
    let mut pack = cyl_z(-17., -34., 10.5, 48., 70., 24);
    pack.extend(cyl_z(-17., 34., 10.5, 48., 70., 24));
    pack.extend(cyl_y(4., 104., 10.5, -35., 70., 24));
    pack.push(B([-12., -22., 116.], [10., 22., 122.]));

    let nogn = vec![
        B([-43.5, -28., 46.], [-28.3, 28., 131.]),
        B([-58.3, -22.5, 53.5], [-43.5, 22.5, 123.5]),
    ];

    let mut yaw_dock = disk(29.3, 35., 4.);
    yaw_dock.extend(disk(28.5, 39., 51.));

    let mut neck = disk(28., -18., 53.);
    for i in 0..64 {
        let a = 0.75 * i as f64 - 24.;
        let b = a + 0.75;
        let x = (576. - a.abs().min(b.abs()).powi(2)).sqrt();
        neck.push(B([4. - x, -23., a - 8.5], [4. + x, 23., b - 8.5]))
    }
    neck.extend(disk(28., -36.5, 4.));

    vec![
        vec![B([29.5, -30., 80.], [39.5, -14., 96.])],
        vec![B([29.5, 14., 80.], [39.5, 30., 96.])],
        pack,
        nogn,
        yaw_dock,
        neck,
    ]
}
fn path(i: usize) -> Vec<P> {
    match i {
        0 | 1 => vec![[-30.5, 0., -126.], [-30.5, 0., 0.], [0.; 3]],
        2..=4 => vec![[0., 0., -134.], [0.; 3]],
        _ => vec![[0., 0., -44.], [0.; 3]],
    }
}
fn aperture(ps: &[Vec<B>]) -> Ring {
    let mut pts = circle(31.5);
    for b in ps[2..4].iter().flatten() {
        let g = b.grow(1.6);
        for x in [g.0[0], g.1[0]] {
            for y in [g.0[1], g.1[1]] {
                pts.push([x, y])
            }
        }
    }
    hull(pts)
}
fn gap(ps: &[Vec<B>], wall: &Mesh, i: usize, which: usize) -> f64 {
    let path = path(i);
    let sw: Vec<_> = path
        .windows(2)
        .flat_map(|w| ps[i].iter().map(move |b| b.sweep(w[0], w[1])))
        .collect();
    let hit = |g: f64| {
        sw.iter().any(|b| {
            let e = b.grow(g);
            if which == 0 {
                wall.iter().any(|t| e.hits(t))
            } else {
                ps[..if i == 5 {
                    4
                } else if i >= 2 {
                    2
                } else {
                    i
                }]
                    .iter()
                    .flatten()
                    .any(|&v| e.overlaps(v))
            }
        })
    };
    if hit(0.) {
        return -1.;
    }
    let (mut lo, mut hi) = (0., 10.);
    for _ in 0..12 {
        let g = (lo + hi) / 2.;
        if hit(g) {
            hi = g
        } else {
            lo = g
        }
    }
    lo
}
fn main() {
    let (skin, lining, lip) = shell(15.353);
    let all = [skin, lining, lip].concat();
    let ps = parts();
    let ring = aperture(&ps);
    let reference = trim(&all, &circle(31.5)).0;
    let (wall, patch) = trim(&all, &ring);
    println!(
        "outline {:?}, max cut z {:.2}",
        ring,
        patch.iter().flatten().map(|p| p[2]).fold(0., f64::max)
    );
    for (i, n) in ["eye -", "eye +", "3x21700", "nogn", "rs00 yaw", "dock"]
        .iter()
        .enumerate()
    {
        println!(
            "{n}: ref {:.3}, shaped {:.3}, prior {:.3}",
            gap(&ps, &reference, i, 0),
            gap(&ps, &wall, i, 0),
            gap(&ps, &wall, i, 1)
        )
    }
    let inset: Ring = ring
        .iter()
        .map(|[x, y]| [-10. + (x + 10.) * 0.980, y * 0.980])
        .collect();
    let saddle = trim(&trim(&patch, &inset).1, &circle(31.5)).0;
    let edge_gap = ring
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let b = ring[(i + 1) % ring.len()];
            let u = b[0] - a[0];
            let v = b[1] - a[1];
            inset
                .iter()
                .map(|p| (u * (p[1] - a[1]) - v * (p[0] - a[0])) / u.hypot(v))
                .fold(f64::INFINITY, f64::min)
        })
        .fold(f64::INFINITY, f64::min);
    println!(
        "saddle projection gap {edge_gap:.4}, dock to saddle {:.4}",
        gap(&ps, &saddle, 5, 0)
    );
    let motor = disk(28.5, 39., 51.);
    for i in 2..5 {
        println!(
            "yaw v {i}: {}",
            motor
                .iter()
                .any(|b| ps[i].iter().any(|c| b.grow(-0.001).overlaps(*c)))
        )
    }
    for i in 0..ps.len() {
        println!(
            "saddle {i}: {} hits",
            ps[i]
                .iter()
                .filter(|b| saddle.iter().any(|t| b.hits(t)))
                .count()
        );
        for j in 0..i {
            if ps[i]
                .iter()
                .any(|b| ps[j].iter().any(|c| b.grow(-0.0001).overlaps(*c)))
            {
                println!("overlap {i} {j}")
            }
        }
    }
    if std::env::args().nth(1).as_deref() == Some("study") {
        record(&ps, &ring, &wall);
    } else if std::env::args().len() > 1 {
        draw(&wall, &saddle, &ps)
    }
}
// Top views and side elevation use the same cutter, shell, and component extents as the collision pass.
fn record(ps: &[Vec<B>], ring: &Ring, wall: &Mesh) {
    use std::fmt::Write;
    let mut csv = String::from("step,part,reference,waypoint,x_mm,y_mm,z_mm,dx_mm,dy_mm,dz_mm\n");
    for (i, (label, origin)) in [
        ("eye_minus", [34.5, -22., 88.]),
        ("eye_plus", [34.5, 22., 88.]),
        ("pack", [-11., -23., 85.]),
        ("nogn", [-12., 6., 86.]),
        ("keel", [4., 0., 35.]),
        ("neck", [4., 0., 35.]),
    ]
    .iter()
    .enumerate()
    {
        for (j, &d) in path(i).iter().enumerate() {
            let [x, y, z] = add(*origin, d);
            writeln!(
                csv,
                "{},{label},{},{j},{x:.3},{y:.3},{z:.3},{:.3},{:.3},{:.3}",
                [1, 2, 3, 3, 3, 4][i],
                [
                    "box_center",
                    "box_center",
                    "box_center",
                    "board_back_center",
                    "plate_mating_center",
                    "dock_top_center"
                ][i],
                d[0],
                d[1],
                d[2]
            )
            .unwrap();
        }
    }
    std::fs::write("skul-crown-down-paths.csv", csv).unwrap();
    let mut xy = String::from("x_mm,y_mm\n");
    for [x, y] in ring {
        writeln!(xy, "{x:.6},{y:.6}").unwrap()
    }
    std::fs::write("aperture.csv", xy).unwrap();
    for mode in 0..2 {
        let mut img = Vec::new();
        for iy in 0..520 {
            for ix in 0..600 {
                let x = (ix as f64 - 300.) / 5. - 10.;
                let y = (260. - iy as f64) / 5.;
                let radius = (x - 4.).hypot(y);
                let edge = ring
                    .iter()
                    .enumerate()
                    .map(|(i, a)| {
                        let b = ring[(i + 1) % ring.len()];
                        let u = b[0] - a[0];
                        let v = b[1] - a[1];
                        (u * (y - a[1]) - v * (x - a[0])) / u.hypot(v)
                    })
                    .fold(f64::INFINITY, f64::min);
                let grid = ix % 50 == 0 || iy % 50 == 10;
                let mut c = if grid {
                    [207, 216, 220]
                } else {
                    [234, 239, 241]
                };
                let mut solid = false;
                // Draw RS00 yaw (blue), vertical nogn (teal), and 3x21700 + BMS (amber)
                if radius <= 28.5 {
                    solid = true;
                    c = [52, 92, 148];
                }
                for b in &ps[3] {
                    if x >= b.0[0] && x <= b.1[0] && y >= b.0[1] && y <= b.1[1] {
                        solid = true;
                        c = if x < -43.5 {
                            [38, 151, 140]
                        } else {
                            [20, 106, 104]
                        };
                        if (x - b.0[0]).abs() < 0.3 || (y - b.0[1]).abs() < 0.3 {
                            c = [44, 61, 72]
                        }
                    }
                }
                for b in &ps[2] {
                    if x >= b.0[0] && x <= b.1[0] && y >= b.0[1] && y <= b.1[1] {
                        solid = true;
                        c = [242, 162, 52];
                    }
                }
                if mode == 0 && solid && radius > 31.5 {
                    c = if (ix + iy) % 14 < 4 {
                        [184, 52, 43]
                    } else {
                        [222, 101, 84]
                    }
                }
                if [31.5 - radius, edge][mode].abs() < 0.39 {
                    c = [18, 34, 49]
                }
                if mode == 1 && (radius - 29.3).abs() < 0.24 && (iy + ix) % 14 < 8 {
                    c = [255, 255, 255]
                }
                if ((x - 4.).abs() < 0.2 && y.abs() < 2.) || (y.abs() < 0.2 && (x - 4.).abs() < 2.)
                {
                    c = [250, 250, 250]
                }
                img.extend(c.map(|v| v as u8));
            }
        }
        std::fs::write(format!("plan-{mode}.rgb"), img).unwrap()
    }
    // Mode 2: side elevation (X-Z mid-sagittal section, +X right, +Z up) showing Option 03 internals + short neck.
    let mut segs: Vec<([f64; 2], [f64; 2])> = Vec::new();
    for t in wall {
        let mut pts = Vec::new();
        for k in 0..3 {
            let a = t[k];
            let b = t[(k + 1) % 3];
            if (a[1] <= 0. && b[1] > 0.) || (b[1] <= 0. && a[1] > 0.) {
                let s = -a[1] / (b[1] - a[1]);
                pts.push([a[0] + s * (b[0] - a[0]), a[2] + s * (b[2] - a[2])]);
            }
        }
        if pts.len() == 2 {
            segs.push((pts[0], pts[1]));
        }
    }
    let mut img = Vec::with_capacity(600 * 520 * 3);
    let scale = 2.25;
    for iy in 0..520 {
        for ix in 0..600 {
            let x = (ix as f64 - 300.) / scale - 10.;
            let z = (380. - iy as f64) / scale;
            let gx = ((x / 10.).round() * 10. - x).abs();
            let gz = ((z / 10.).round() * 10. - z).abs();
            let mut c = if gx < 0.24 || gz < 0.24 {
                [207, 216, 220]
            } else {
                [234, 239, 241]
            };
            let in_box = |x0: f64, x1: f64, z0: f64, z1: f64| x >= x0 && x <= x1 && z >= z0 && z <= z1;
            // Cheek 21700 cells (projected behind RS00)
            if in_box(-27.5, -6.5, 48., 118.) {
                c = [242, 162, 52];
                if (x + 27.5).abs() < 0.6 || (x + 6.5).abs() < 0.6 || (z - 48.).abs() < 0.6 || (z - 118.).abs() < 0.6 {
                    c = [150, 88, 22];
                }
            }
            // Internal RS00 yaw actuator (Ø57 x 51, z=39..90)
            if in_box(-24.5, 32.5, 39., 90.) {
                c = [52, 92, 148];
                if (x + 24.5).abs() < 0.6 || (x - 32.5).abs() < 0.6 || (z - 39.).abs() < 0.6 || (z - 90.).abs() < 0.6 {
                    c = [24, 44, 72];
                }
            }
            // Top horizontal 21700 bridge cell (circle at x=4, z=104, r=10.5) + BMS strip
            let rb = (x - 4.).hypot(z - 104.);
            if rb <= 10.5 {
                c = [242, 162, 52];
                if (rb - 10.5).abs() < 0.65 {
                    c = [150, 88, 22];
                }
            }
            if in_box(-12., 10., 116., 122.) {
                c = [184, 92, 24];
            }
            // Vertical occiput nogn + cooler (facing back)
            if in_box(-43.5, -28.3, 46., 131.) {
                c = [20, 106, 104];
            }
            if in_box(-58.3, -43.5, 53.5, 123.5) {
                c = [38, 151, 140];
            }
            // Eyes
            if in_box(29.5, 39.5, 80., 96.) {
                c = [58, 132, 206];
            }
            // Chuk tool plate (z=35..39)
            if in_box(-25.3, 33.3, 35., 39.) {
                c = [235, 76, 22];
            }
            // Original short neck: top chuk, yoke/post, EduLite 05 tilt drum, bottom chuk
            if in_box(-23., 31., -18., 31.) {
                c = [88, 112, 132];
            }
            if in_box(-24., 32., 31., 35.) {
                c = [28, 36, 44];
            }
            if in_box(-24., 32., -36.5, -32.5) {
                c = [28, 36, 44];
            }
            let rt = (x - 4.).hypot(z + 8.5);
            if rt <= 24. {
                c = if rt <= 14.5 {
                    [116, 132, 146]
                } else {
                    [44, 52, 60]
                };
                if (rt - 24.).abs() < 0.7 || (rt - 14.5).abs() < 0.6 {
                    c = [18, 26, 34];
                }
            }
            // Yaw axis centerline (dashed) and pitch axis crosshair
            if (x - 4.).abs() < 0.4 && z >= -42. && z <= 94. && (iy / 6) % 2 == 0 {
                c = [250, 250, 250];
            }
            if ((x - 4.).abs() < 0.45 && (z + 8.5).abs() < 3.2) || ((z + 8.5).abs() < 0.45 && (x - 4.).abs() < 3.2) {
                c = [250, 250, 250];
            }
            // Mid-sagittal skull wall outline
            for &(a, b) in &segs {
                let ux = b[0] - a[0];
                let uz = b[1] - a[1];
                let len2 = ux * ux + uz * uz;
                if len2 > 1e-6 {
                    let t = (((x - a[0]) * ux + (z - a[1]) * uz) / len2).clamp(0., 1.);
                    let dx = x - (a[0] + t * ux);
                    let dz = z - (a[1] + t * uz);
                    if dx * dx + dz * dz < 1.05 {
                        c = [24, 34, 44];
                        break;
                    }
                }
            }
            img.extend(c.map(|v| v as u8));
        }
    }
    std::fs::write("plan-2.rgb", img).unwrap();
}
#[test]
fn check_insertion() {
    let (a, b, c) = shell(15.353);
    let all = [a, b, c].concat();
    let ps = parts();
    let ring = aperture(&ps);
    let (wall, patch) = trim(&all, &ring);
    let old = trim(&all, &circle(31.5)).0;
    let inset: Ring = ring
        .iter()
        .map(|[x, y]| [-10. + (x + 10.) * 0.98, y * 0.98])
        .collect();
    let saddle = trim(&trim(&patch, &inset).1, &circle(31.5)).0;
    assert!(!saddle.is_empty());
    for i in 0..6 {
        assert!(gap(&ps, &wall, i, 0) > 0.95, "part {i} wall gap too small");
        assert!(gap(&ps, &wall, i, 1) > 0.19, "part {i} prior gap too small");
        assert!(ps[i].iter().all(|b| !saddle.iter().any(|t| b.hits(t))), "part {i} hits saddle");
        for j in 0..i {
            assert!(
                !ps[i]
                    .iter()
                    .any(|b| ps[j].iter().any(|c| b.grow(-0.0001).overlaps(*c))),
                "parts {i} and {j} overlap"
            )
        }
    }
    for i in 2..4 {
        assert!(gap(&ps, &old, i, 0) < 0.);
    }
    assert!(gap(&ps, &saddle, 5, 0) > 1.9);
}
use kosm_render::{
    render, studio_rig, Bvh, Camera, Environment, Object, PathTraceOptions, Pbr, Point3, Scene,
    TriMesh, Vec3,
};
use std::sync::Arc;
fn block(b: B) -> Mesh {
    let mut m = vec![];
    for k in 0..3 {
        for s in [false, true] {
            let mut p = b.0;
            if s {
                p[k] = b.1[k]
            }
            let mut q = p;
            let u = (k + 1) % 3;
            let v = (k + 2) % 3;
            q[u] = b.1[u];
            let mut r = q;
            r[v] = b.1[v];
            let mut t = r;
            t[u] = b.0[u];
            if s {
                fan(&mut m, &[p, q, r, t])
            } else {
                fan(&mut m, &[p, t, r, q])
            }
        }
    }
    m
}
fn drum(c: P, k: usize, r: f64, h: f64) -> Mesh {
    let mut m = vec![];
    let pt = |i: usize, z: f64| {
        let mut p = c;
        let a = i as f64 * TAU / 64.;
        p[k] += z;
        p[(k + 1) % 3] += r * a.cos();
        p[(k + 2) % 3] += r * a.sin();
        p
    };
    for i in 0..64 {
        let j = i + 1;
        fan(&mut m, &[pt(i, 0.), pt(j, 0.), pt(j, h), pt(i, h)]);
        m.push([pt(j, 0.), pt(i, 0.), c]);
        let mut d = c;
        d[k] += h;
        m.push([pt(i, h), pt(j, h), d])
    }
    m
}
fn section(m: &Mesh, side: f64) -> Mesh {
    let mut out = vec![];
    for t in m {
        fan(&mut out, &clip(t, |p| -side * p[1]))
    }
    out
}
fn progress(n: usize, start: usize, dur: usize) -> f64 {
    let t = (n.saturating_sub(start) as f64 / dur as f64).min(1.);
    t * t * (3. - 2. * t)
}
fn offset(i: usize, n: usize) -> P {
    let p = path(i);
    let mut d = p[0];
    let times = match i {
        0 => [(5, 16), (21, 7)],
        1 => [(30, 16), (46, 7)],
        2..=4 => [(60, 32), (0, 1)],
        _ => [(102, 19), (0, 1)],
    };
    for (seg, w) in p.windows(2).enumerate() {
        let t = progress(n, times[seg].0, times[seg].1);
        d = std::array::from_fn(|j| d[j] + t * (w[1][j] - w[0][j]))
    }
    d
}
fn draw(wall: &Mesh, saddle: &Mesh, ps: &[Vec<B>]) {
    let args: Vec<_> = std::env::args().collect();
    let size = args[1].parse::<u32>().unwrap();
    let spp = args[2].parse().unwrap();
    let frames: Vec<usize> = if args.len() > 3 {
        args[3..].iter().map(|v| v.parse().unwrap()).collect()
    } else {
        (0..132).collect()
    };
    let graphite = [0.095, 0.11, 0.13];
    let teal = [0.013, 0.38, 0.31];
    let gold = [0.98, 0.37, 0.045];
    let steel = [0.32, 0.42, 0.5];
    let ink = [0.015, 0.022, 0.033];
    for n in frames {
        for view in 0..2 {
            let mut objects = vec![];
            let mut put = |mesh: Mesh, shift: P, color: [f32; 3]| {
                if mesh.is_empty() {
                    return;
                }
                let pos: Vec<_> = mesh
                    .into_iter()
                    .flatten()
                    .map(|p| {
                        let [x, y, z] = add(p, shift);
                        Point3::new(x, -y, -z)
                    })
                    .collect();
                let indices: Vec<u32> = (0..pos.len() as u32).collect();
                objects.push(Object::new(
                    Arc::new(Bvh::build(TriMesh::new(pos, vec![], &indices))),
                    Pbr {
                        base_color: color,
                        roughness: 0.48,
                        ..Default::default()
                    },
                ))
            };
            let side = if view == 0 { 1. } else { -1. };
            let cut = |m: &Mesh| {
                if view == 0 || n >= 55 && n < 99 {
                    section(m, side)
                } else {
                    m.clone()
                }
            };
            put(cut(wall), [0.; 3], graphite);
            for i in 0..2 {
                if n >= [4, 29][i] {
                    let d = offset(i, n);
                    put(block(ps[i][0]), d, [0.18, 0.49, 0.84]);
                    let y = if i == 0 { -22. } else { 22. };
                    put(drum([36., y, 88.], 0, 5., 3.6), d, ink);
                }
            }
            if n >= 55 {
                let d = offset(2, n);
                put(cut(saddle), d, [0.24, 0.31, 0.37]);
                // Split 3x21700 arc (left cheek, right cheek, top bridge) + BMS strip
                put(drum([-17., -34., 48.], 2, 10.5, 70.), d, gold);
                put(drum([-17., 34., 48.], 2, 10.5, 70.), d, gold);
                put(drum([4., -35., 104.], 1, 10.5, 70.), d, gold);
                put(
                    block(B([-12., -22., 116.], [10., 22., 122.])),
                    d,
                    [0.65, 0.28, 0.04],
                );
                // Vertical occiput nogn + cooler with back-facing fins
                put(block(ps[3][0]), d, [0.015, 0.20, 0.17]);
                put(block(ps[3][1]), d, teal);
                for k in 0..8 {
                    let y = -19. + k as f64 * 5.2;
                    put(
                        block(B([-58.55, y, 56.], [-58.3, y + 2.2, 121.])),
                        d,
                        [0.015, 0.23, 0.20],
                    )
                }
                // Internal RS00 yaw actuator (Ø57 x 51, z=39..90) + chuk tool plate (z=35..39)
                put(drum([4., 0., 39.], 2, 28.5, 51.), d, [0.16, 0.29, 0.50]);
                put(drum([4., 0., 35.], 2, 29.3, 4.), d, [0.94, 0.19, 0.02]);
            }
            if n >= 99 && n < 132 {
                let d = offset(5, n);
                put(drum([4., 0., -18.], 2, 27., 49.), d, steel);
                put(drum([4., 0., 31.], 2, 28., 4.), d, ink);
                put(drum([4., -23., -8.5], 1, 24., 46.), d, graphite);
                put(drum([4., -23.5, -8.5], 1, 14.5, 47.), d, [0.45, 0.51, 0.58]);
                put(drum([4., 0., -36.5], 2, 28., 4.), d, ink);
            }
            let target = Point3::new(-10., 0., -32.);
            let scene = Scene {
                objects,
                lights: studio_rig(target, 165.),
                env: Environment::constant([0.67, 0.72, 0.8]),
                sun: None,
                ground: None,
                splats: None,
            };
            let dir = if view == 0 {
                Vec3::new(0.23, -1., 0.21)
            } else if n >= 55 && n < 99 {
                Vec3::new(-0.36, 1., 0.28)
            } else {
                Vec3::new(-0.44, 0.41, 0.95)
            };
            let cam = Camera::look_at(
                target + dir.normalize() * 1100.,
                target,
                Vec3::new(0., 0., 1.),
                15.2,
            );
            let film = render(
                &scene,
                &cam,
                size,
                size,
                &PathTraceOptions {
                    spp,
                    max_depth: 3,
                    ..Default::default()
                },
            );
            let mut rgba = film.to_srgb8(0.84, false);
            for (i, p) in rgba.chunks_exact_mut(4).enumerate() {
                if film.depth[i] == 0. || film.depth[i] > 1370. || film.depth[i] < 830. {
                    p.copy_from_slice(&[226, 231, 234, 255])
                }
            }
            std::fs::write(format!("v{view}-{n:03}.rgba"), rgba).unwrap();
        }
        eprintln!("frame {n}");
    }
}
