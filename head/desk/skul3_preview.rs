//! Access study only. Clip the 96-point vcad loft rings instead of evaluating
//! the BRep booleans. Neck, holes, eye inserts and fasteners are visual proxies.
//! The rear pull is exaggerated to 85 mm to expose the bayonet in projection.
use kosm_render::*;
use std::{f64::consts::TAU, sync::Arc};
type P = [f64; 3];
type Mesh = Vec<P>;
fn clip(p: &[P], d: impl Fn(P) -> f64) -> Mesh {
    let mut r = vec![];
    for i in 0..p.len() {
        let a = p[i];
        let b = p[(i + 1) % p.len()];
        let (u, v) = (d(a), d(b));
        if u >= 0. {
            r.push(a)
        }
        if (u >= 0.) != (v >= 0.) {
            r.push(std::array::from_fn(|k| a[k] + (b[k] - a[k]) * u / (u - v)))
        }
    }
    r
}
fn face(m: &mut Mesh, p: &[P]) {
    for i in 2..p.len() {
        m.extend([p[0], p[i - 1], p[i]])
    }
}
fn tube(m: &mut Mesh, c: P, k: usize, r: f64, h: f64, inner: f64) {
    let pt = |i: usize, a: f64, z: f64| {
        let mut p = c;
        let t = i as f64 * TAU / 96.;
        p[k] += z;
        p[(k + 1) % 3] += a * t.cos();
        p[(k + 2) % 3] += a * t.sin();
        p
    };
    for i in 0..96 {
        let j = i + 1;
        for ((a, b), (x, y)) in [
            ((r, 0.), (r, h)),
            ((r, h), (inner, h)),
            ((inner, h), (inner, 0.)),
            ((inner, 0.), (r, 0.)),
        ] {
            face(m, &[pt(i, a, b), pt(j, a, b), pt(j, x, y), pt(i, x, y)])
        }
    }
}
fn pose(mut p: P, twist: bool, open: bool) -> P {
    if !open {
        return p;
    }
    if twist {
        let (s, c) = 15f64.to_radians().sin_cos();
        let [x, y, z] = p;
        p = [x - 85., c * y - s * (z - 92.), 92. + s * y + c * (z - 92.)]
    } else {
        let (s, c) = 80f64.to_radians().sin_cos();
        let [x, y, z] = p;
        p = [
            -73.736 + c * (x + 73.736) - s * (z - 106.),
            y,
            106. + s * (x + 73.736) + c * (z - 106.),
        ]
    }
    p
}
fn main() {
    let src = std::fs::read_to_string("head.loon").unwrap();
    let rings: Vec<Mesh> = src
        .lines()
        .find(|l| l.starts_with("[let s3-plain "))
        .unwrap()
        .split("[sketch 0 0 ")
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
            xy.chunks(2).map(|p| [p[0], p[1], z]).collect()
        })
        .collect();
    assert!(rings.len() > 30);
    let args: Vec<_> = std::env::args().collect();
    let size = args[1].parse().unwrap();
    let spp = args[2].parse().unwrap();
    let orbit = args.get(3).is_some_and(|a| a == "orbit");
    for (idx, tag) in ["a", "b", "c", "d"].iter().enumerate() {
        let twist = idx < 2;
        let open = idx % 2 == 1;
        let mut body = vec![];
        let mut metal = vec![];
        let mut orange = vec![];
        let mut dark = vec![];
        let cut = |p: P| if twist { p[0] + 6. } else { 106. - p[2] };
        let cap: Mesh = rings
            .last()
            .unwrap()
            .iter()
            .map(|&p| pose(p, twist, open))
            .collect();
        face(&mut body, &cap);
        for pair in rings.windows(2) {
            for i in 0..96 {
                let j = (i + 1) % 96;
                let q = clip(&[pair[0][i], pair[0][j], pair[1][j], pair[1][i]], |p| {
                    p[2] + (p[0] - 38.) * 0.404026
                });
                for sign in [1., -1.] {
                    let p = clip(&q, |p| sign * cut(p) - 0.3);
                    let tr = |x| pose(x, twist, sign < 0. && open);
                    let inside = |[x, y, z]: P| {
                        tr([-14. + (x + 14.) * 0.964, y * 0.964, 82. + (z - 82.) * 0.968])
                    };
                    face(&mut body, &p.iter().copied().map(tr).collect::<Vec<_>>());
                    face(
                        &mut body,
                        &p.iter().rev().copied().map(inside).collect::<Vec<_>>(),
                    );
                    for n in 0..p.len() {
                        let a = p[n];
                        let b = p[(n + 1) % p.len()];
                        if [a, b].iter().all(|&x| (sign * cut(x) - 0.3).abs() < 1e-5) {
                            face(&mut body, &[tr(b), tr(a), inside(a), inside(b)])
                        }
                    }
                }
            }
        }
        tube(&mut body, [4., 0., -50.], 2, 52., 10., 0.);
        tube(&mut body, [4., 0., -40.], 2, 29., 30., 0.);
        tube(&mut metal, [4., 0., -10.], 2, 28., 1., 0.);
        tube(&mut body, [4., 0., -9.], 2, 29., 34., 0.);
        if twist {
            tube(&mut orange, [-13., 0., 92.], 0, 40., 7.3, 36.5);
            for i in 0..3 {
                let a = i as f64 * TAU / 3.;
                tube(
                    &mut orange,
                    [-12., 39. * a.sin(), 92. + 39. * a.cos()],
                    0,
                    3.5,
                    4.,
                    0.,
                )
            }
        } else {
            tube(&mut metal, [-73.736, -14., 106.], 1, 3., 28., 0.);
        }
        for s in [-1., 1.] {
            tube(&mut metal, [43., s * 22., 88.], 0, 7., 5.1, 4.5);
            tube(&mut dark, [43., s * 22., 88.], 0, 4.5, 5.25, 0.);
        }
        for (z, n) in [(51., 7), (48.4, 6)] {
            for i in 0..n {
                let y = 3. * (i as f64 - (n - 1) as f64 / 2.);
                tube(&mut dark, [45., y, z], 0, 0.7, 2.2, 0.);
            }
        }
        for j in -6..=6 {
            for i in -6..=6 {
                let u = i as f64 * 3.2 + (j & 1) as f64 * 1.6;
                let v = j as f64 * 2.77;
                if u * u + v * v > 324. {
                    continue;
                }
                let x = u - 10.;
                let z = v + 84.;
                let y_at = |r: &Mesh| {
                    let w = r.windows(2).find(|w| w[0][0] >= x && w[1][0] <= x).unwrap();
                    w[0][1] + (w[1][1] - w[0][1]) * (x - w[0][0]) / (w[1][0] - w[0][0])
                };
                let w = rings
                    .windows(2)
                    .find(|w| w[0][0][2] <= z && w[1][0][2] >= z)
                    .unwrap();
                let y = y_at(&w[0])
                    + (y_at(&w[1]) - y_at(&w[0])) * (z - w[0][0][2]) / (w[1][0][2] - w[0][0][2]);
                let mut dots = vec![];
                tube(&mut dots, [x, y - 0.45, z], 1, 0.71, 0.65, 0.);
                dark.extend(
                    dots.iter()
                        .map(|&[x, y, z]| pose([x, -y, z], twist, twist && open && x < -6.)),
                );
                dark.extend(
                    dots.into_iter()
                        .map(|p| pose(p, twist, twist && open && x < -6.)),
                );
            }
        }
        let mut objects = Vec::new();
        for (m, col, rough) in [
            (body, [0.065, 0.069, 0.076], 0.49),
            (metal, [0.16, 0.17, 0.18], 0.29),
            (orange, [1., 0.195, 0.012], 0.4),
            (dark, [0.005; 3], 0.1),
        ] {
            if m.is_empty() {
                continue;
            }
            let inds: Vec<_> = (0..m.len() as u32).collect();
            let mesh = TriMesh::new(
                m.into_iter()
                    .map(|p| Point3::new(p[0], p[1], p[2]))
                    .collect(),
                vec![],
                &inds,
            );
            objects.push(Object::new(
                Arc::new(Bvh::build(mesh)),
                Pbr {
                    base_color: col,
                    roughness: rough,
                    ..Default::default()
                },
            ))
        }
        let at = Point3::new(
            match idx {
                1 => -56.,
                3 => -42.,
                _ => -12.,
            },
            0.,
            if idx == 3 { 88. } else { 53. },
        );
        let at = if orbit && open {
            Point3::new(-43., 0., 86.)
        } else {
            at
        };
        let scene = Scene {
            objects,
            lights: studio_rig(at, 145.),
            env: Environment::constant([0.58, 0.61, 0.65]),
            sun: None,
            ground: (!orbit).then_some(Ground {
                z: -50.1,
                material: Pbr {
                    base_color: [0.54, 0.56, 0.59],
                    ..Default::default()
                },
                shadow_catcher: true,
            }),
            splats: None,
        };
        let views = if orbit {
            (0..90)
                .map(|i| (i, i as f64 * 4., 12.))
                .chain((0..31).map(|i| (90 + i, 120., (90. - 4. * i as f64).min(89.99))))
                .collect::<Vec<_>>()
        } else {
            [90, if open { 120 } else { 150 }]
                .map(|a| (a, a as f64, 13.77))
                .to_vec()
        };
        for (frame, angle, elev) in views {
            let a = angle.to_radians();
            let (s, c) = elev.to_radians().sin_cos();
            let name = if orbit {
                format!("orbit/{tag}-{frame:03}.rgba")
            } else {
                format!("{tag}-{frame}.rgba")
            };
            if orbit && std::path::Path::new(&name).exists() {
                continue;
            }
            let cam = Camera::look_at(
                at + Vec3::new(c * a.cos(), c * a.sin(), s) * 1009.,
                at,
                Vec3::new(0., 0., 1.),
                if orbit && open {
                    21.
                } else if idx == 3 {
                    19.
                } else {
                    16.
                },
            );
            let film = render(
                &scene,
                &cam,
                size,
                size,
                &PathTraceOptions {
                    spp,
                    max_depth: if orbit { 3 } else { 4 },
                    ..Default::default()
                },
            );
            std::fs::write(&name, film.to_srgb8(0.82, false)).unwrap();
            eprintln!("{name}");
        }
    }
}
