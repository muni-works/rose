// Renders 3 internal electronics arrangements inside the unchanged skul v3 skull
// with the original short ~40 mm neck and centered internal RobStride yaw actuator.
// Top row: mid-sagittal side cutaway. Bottom row: horizontal crown-down cutaway looking into the skull.

use kosm_render::{
    render, studio_rig, Bvh, Camera, Environment, Object, PathTraceOptions, Pbr, Point3, Scene,
    TriMesh, Vec3,
};
use std::f64::consts::TAU;
use std::sync::Arc;

type P = [f64; 3];
type Tri = [P; 3];
type Mesh = Vec<Tri>;

const Z0: f64 = 8.0;
const TAN22: f64 = 0.4040262258351568;

fn fan(m: &mut Mesh, q: &[P]) {
    for i in 2..q.len() {
        m.push([q[0], q[i - 1], q[i]]);
    }
}

fn clip(t: &Tri, f: impl Fn(P) -> f64) -> Vec<P> {
    let mut o = vec![];
    for i in 0..3 {
        let (a, b) = (t[i], t[(i + 1) % 3]);
        let (u, v) = (f(a), f(b));
        if u <= 0. {
            o.push(a);
        }
        if (u <= 0.) != (v <= 0.) {
            let s = u / (u - v);
            o.push(std::array::from_fn(|k| a[k] + s * (b[k] - a[k])));
        }
    }
    o
}

fn load_rings() -> Vec<Vec<P>> {
    let text = include_str!("skul3_loft.loon");
    let mut out = vec![];
    let mut rest = text;
    while let Some(i) = rest.find("sketch 0 0 ") {
        rest = &rest[i + 11..];
        let z: f64 = rest[..rest.find(' ').unwrap()].parse().unwrap();
        let j = rest.find("polygon #[").unwrap() + 10;
        let k = rest[j..].find(']').unwrap();
        let nums: Vec<f64> = rest[j..j + k]
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        let ring = nums.chunks_exact(2).map(|c| [c[0], c[1], z]).collect();
        out.push(ring);
        rest = &rest[j + k..];
    }
    out
}

fn build_shell(rings: &[Vec<P>]) -> Mesh {
    let n = rings[0].len();
    let shrink = |p: P| {
        let t = ((p[2] - Z0) / 148.6).clamp(0., 1.);
        [
            -14. + (p[0] + 14.) * 0.96,
            p[1] * 0.955,
            p[2] - 2.4 * t * t,
        ]
    };
    let jaw = |p: P| -(p[2] + TAN22 * p[0] - 15.353);
    let mut skin = vec![];
    let mut lining = vec![];
    for w in rings.windows(2) {
        for i in 0..n {
            let j = (i + 1) % n;
            let (a, b, c, d) = (w[0][i], w[0][j], w[1][j], w[1][i]);
            for tri in [[a, b, c], [a, c, d]] {
                fan(&mut skin, &clip(&tri, jaw));
                let it = [shrink(tri[0]), shrink(tri[2]), shrink(tri[1])];
                fan(&mut lining, &clip(&it, jaw));
            }
        }
    }
    let top = rings.last().unwrap();
    let apex = [
        top.iter().map(|p| p[0]).sum::<f64>() / n as f64,
        0.,
        top[0][2] + 0.4,
    ];
    let iapex = shrink(apex);
    for i in 0..n {
        let j = (i + 1) % n;
        skin.push([top[i], top[j], apex]);
        lining.push([shrink(top[j]), shrink(top[i]), iapex]);
    }
    let bore = |m: &Mesh| -> Mesh {
        let mut out = vec![];
        for t in m {
            let cx = (t[0][0] + t[1][0] + t[2][0]) / 3.;
            let cy = (t[0][1] + t[1][1] + t[2][1]) / 3.;
            let cz = (t[0][2] + t[1][2] + t[2][2]) / 3.;
            if cz < 62. && (cx - 4.).hypot(cy) < 31.5 {
                continue;
            }
            out.push(*t);
        }
        out
    };
    let mut all = bore(&skin);
    all.extend(bore(&lining));
    all
}

fn section_y(m: &Mesh) -> Mesh {
    let mut out = vec![];
    for t in m {
        fan(&mut out, &clip(t, |p| -p[1]));
    }
    out
}

fn section_crown(m: &Mesh, z_cut: f64) -> Mesh {
    let mut out = vec![];
    for t in m {
        fan(&mut out, &clip(t, |p| p[2] - z_cut));
    }
    out
}

fn block(a: P, b: P) -> Mesh {
    let mut m = vec![];
    for k in 0..3 {
        for s in [false, true] {
            let mut p = a;
            if s {
                p[k] = b[k];
            }
            let mut q = p;
            let u = (k + 1) % 3;
            let v = (k + 2) % 3;
            q[u] = b[u];
            let mut r = q;
            r[v] = b[v];
            let mut t = r;
            t[u] = a[u];
            if s {
                fan(&mut m, &[p, q, r, t]);
            } else {
                fan(&mut m, &[p, t, r, q]);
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
        m.push([pt(i, h), pt(j, h), d]);
    }
    m
}

fn add_obj(objects: &mut Vec<Object<TriMesh>>, mesh: Mesh, color: [f32; 3], rough: f32) {
    if mesh.is_empty() {
        return;
    }
    let pos: Vec<_> = mesh
        .into_iter()
        .flatten()
        .map(|p| Point3::new(p[0], p[1], p[2]))
        .collect();
    let indices: Vec<u32> = (0..pos.len() as u32).collect();
    objects.push(Object::new(
        Arc::new(Bvh::build(TriMesh::new(pos, vec![], &indices))),
        Pbr {
            base_color: color,
            roughness: rough,
            ..Default::default()
        },
    ));
}

fn build_scene(layout: usize, top_view: bool, shell_side: &Mesh, shell_top: &Mesh) -> Scene<TriMesh> {
    let mut objects = vec![];

    let shell_c = [0.13, 0.145, 0.165];
    let desk_c = [0.24, 0.27, 0.30];
    let steel = [0.42, 0.48, 0.54];
    let graphite = [0.095, 0.11, 0.13];
    let pan_blue = [0.16, 0.33, 0.58];
    let teal = [0.015, 0.38, 0.31];
    let teal_dk = [0.015, 0.21, 0.18];
    let amber = [0.95, 0.38, 0.05];
    let chuk_org = [0.94, 0.19, 0.02];
    let ink = [0.02, 0.025, 0.035];
    let eye_blue = [0.16, 0.48, 0.84];

    add_obj(
        &mut objects,
        if top_view {
            shell_top.clone()
        } else {
            shell_side.clone()
        },
        shell_c,
        0.46,
    );

    // Eyes
    for sy in [-1., 1.] {
        if !top_view && sy < 0. {
            continue;
        }
        let y = 22. * sy;
        add_obj(
            &mut objects,
            block([29.5, y - 8., 80.], [39.5, y + 8., 96.]),
            eye_blue,
            0.4,
        );
    }

    // Original short v3 neck (unchanged across all 3 layouts):
    // EduLite 05 tilt drum (z = -32.5..15.5) + post + chuk at z = 35 + thin 10 mm foot
    add_obj(&mut objects, drum([4., 0., -4.], 2, 26., 35.), steel, 0.38);
    add_obj(&mut objects, drum([4., 0., 31.], 2, 28., 4.), ink, 0.4);
    add_obj(&mut objects, drum([4., 0., 35.], 2, 29.3, 4.), chuk_org, 0.35);
    add_obj(
        &mut objects,
        drum([4., -23., -8.5], 1, 24., 46.),
        graphite,
        0.42,
    );
    add_obj(
        &mut objects,
        drum([4., -23.6, -8.5], 1, 14.5, 47.2),
        steel,
        0.35,
    );
    add_obj(&mut objects, drum([4., 0., -36.5], 2, 28., 4.), ink, 0.4);
    add_obj(&mut objects, drum([4., 0., -46.5], 2, 55., 10.), desk_c, 0.52);

    match layout {
        0 => {
            // Layout 01: Horizontal Pancake Stack (EduLite 05 yaw z=35..79, rigid pack + nogn flat above)
            add_obj(&mut objects, drum([4., 0., 35.], 2, 24., 44.), pan_blue, 0.38);
            // Smart pack flat (72 x 66 x 26) at z = 81..107 (+2.70 mm wall margin)
            add_obj(&mut objects, block([-56., -33., 81.], [16., 33., 107.]), amber, 0.45);
            // nogn PCB (85 x 56 x 15.2) at z = 108..123.2 (+1.07 mm)
            add_obj(&mut objects, block([-56., -28., 108.], [29., 28., 123.2]), teal_dk, 0.45);
            // nogn cooler (70 x 45 x 14.8) at z = 123.2..138 (+0.27 mm)
            add_obj(&mut objects, block([-48.5, -22.5, 123.2], [21.5, 22.5, 138.]), teal, 0.42);
        }
        1 => {
            // Layout 02: Occiput L-Stack (RS00 yaw z=39..90 OR EduLite 05; vertical pack behind + flat nogn above)
            add_obj(&mut objects, drum([4., 0., 39.], 2, 28.5, 51.), pan_blue, 0.38);
            // Smart pack vertical in occiput (26 x 72 x 66) at x=-54..-28, z=37..103
            add_obj(&mut objects, block([-54., -36., 37.], [-28., 36., 103.]), amber, 0.45);
            // nogn PCB (85 x 56 x 15.2) flat above both at z=105..120.2
            add_obj(&mut objects, block([-59., -28., 105.], [26., 28., 120.2]), teal_dk, 0.45);
            // nogn cooler (70 x 45 x 14.8) at z=120.2..135
            add_obj(&mut objects, block([-51.5, -22.5, 120.2], [18.5, 22.5, 135.]), teal, 0.42);
        }
        _ => {
            // Layout 03: Split 3x 21700 Arc + Vertical Occiput nogn (works with full RS00 z=39..90, +4..+7 mm margin!)
            add_obj(&mut objects, drum([4., 0., 39.], 2, 28.5, 51.), pan_blue, 0.38);
            // nogn vertical in occiput behind RS00 (+4.10 mm margin with RS00, +7.42 mm with EduLite 05)
            add_obj(&mut objects, block([-42., -28., 46.], [-26.8, 28., 131.]), teal_dk, 0.45);
            add_obj(&mut objects, block([-56.8, -22.5, 53.5], [-42., 22.5, 123.5]), teal, 0.42);
            // 3x 21700 cells (Ø21 x 70 mm): two flanking cheeks + one horizontal above RS00!
            // Left & right cheek cells (vertical at x=-12, y=±36, z=50..120 — clears RS00 r=28.5 by >5 mm!)
            if top_view {
                add_obj(&mut objects, drum([-12., -35., 50.], 2, 10.5, 70.), amber, 0.42);
            }
            add_obj(&mut objects, drum([-12., 35., 50.], 2, 10.5, 70.), amber, 0.42);
            // Third 21700 cell horizontal across top of RS00 (y = -35..+35, x = 4, z = 104)
            add_obj(&mut objects, drum([4., -35., 104.], 1, 10.5, 70.), amber, 0.42);
            // Compact BMS strip above 3rd cell (45 x 22 x 6 mm)
            add_obj(&mut objects, block([-12., -22., 116.], [10., 22., 122.]), [0.68, 0.24, 0.04], 0.45);
        }
    }

    let target = if top_view {
        Point3::new(-10., 0., 86.)
    } else {
        Point3::new(-8., 0., 56.)
    };
    Scene {
        objects,
        lights: studio_rig(target, 210.),
        env: Environment::constant([0.67, 0.72, 0.80]),
        sun: None,
        ground: None,
        splats: None,
    }
}

fn main() {
    let rings = load_rings();
    let shell_full = build_shell(&rings);
    let shell_side = section_y(&shell_full);
    let shell_top = section_crown(&shell_full, 126.);

    let size: u32 = 560;
    let spp: u32 = 12;

    for layout in 0..3 {
        for row in 0..2 {
            let top_view = row == 1;
            let scene = build_scene(layout, top_view, &shell_side, &shell_top);
            let target = if top_view {
                Point3::new(-10., 0., 86.)
            } else {
                Point3::new(-8., 0., 56.)
            };
            let dir = if top_view {
                Vec3::new(0.20, -0.35, 1.0)
            } else {
                Vec3::new(0.18, -1.0, 0.14)
            };
            let fov = if top_view { 10.5 } else { 13.6 };
            let cam = Camera::look_at(
                target + dir.normalize() * 1150.,
                target,
                if top_view {
                    Vec3::new(1., 0., 0.)
                } else {
                    Vec3::new(0., 0., 1.)
                },
                fov,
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
                if film.depth[i] == 0. || film.depth[i] > 1450. || film.depth[i] < 850. {
                    p.copy_from_slice(&[226, 231, 234, 255]);
                }
            }
            std::fs::write(format!("lay{layout}-r{row}.rgba"), rgba).unwrap();
            eprintln!("rendered lay{layout}-r{row}");
        }
    }
}
