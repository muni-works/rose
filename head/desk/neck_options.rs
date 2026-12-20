// Renders 4 RobStride-only 2-DoF neck packaging options for skul v3 side by side
// (top row: upright 3/4 external silhouette; bottom row: upright mid-sagittal cutaway).
// Run via neck_options.sh on mew using kosm-render / irys.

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
    // Close apex cap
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
    // Cut Ø63 circular neck bore around (4, 0) below z = 68 so the neck enters cleanly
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

fn cone_frustum(c: P, r0: f64, r1: f64, h: f64) -> Mesh {
    let mut m = vec![];
    let pt = |i: usize, r: f64, z: f64| {
        let a = i as f64 * TAU / 48.;
        [c[0] + r * a.cos(), c[1] + r * a.sin(), c[2] + z]
    };
    let top = [c[0], c[1], c[2] + h];
    for i in 0..48 {
        let j = i + 1;
        fan(
            &mut m,
            &[pt(i, r0, 0.), pt(j, r0, 0.), pt(j, r1, h), pt(i, r1, h)],
        );
        m.push([pt(j, r0, 0.), pt(i, r0, 0.), c]);
        m.push([pt(i, r1, h), pt(j, r1, h), top]);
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

fn check_box_inside_rings(rings: &[Vec<P>], a: P, b: P) -> f64 {
    // Check 8 corners against inner lining radius at each corner's z
    let mut min_margin = f64::INFINITY;
    for &x in &[a[0], b[0]] {
        for &y in &[a[1], b[1]] {
            for &z in &[a[2], b[2]] {
                // Find nearest ring in z
                let ring = rings
                    .iter()
                    .min_by(|r1, r2| {
                        (r1[0][2] - z)
                            .abs()
                            .partial_cmp(&(r2[0][2] - z).abs())
                            .unwrap()
                    })
                    .unwrap();
                let t = ((z - Z0) / 148.6).clamp(0., 1.);
                let inner: Vec<[f64; 2]> = ring
                    .iter()
                    .map(|p| [-14. + (p[0] + 14.) * 0.96, p[1] * 0.955])
                    .collect();
                // Signed distance to convex-ish inner ring (positive = inside)
                let mut d_edge = f64::INFINITY;
                for i in 0..inner.len() {
                    let p0 = inner[i];
                    let p1 = inner[(i + 1) % inner.len()];
                    let ux = p1[0] - p0[0];
                    let uy = p1[1] - p0[1];
                    let len = ux.hypot(uy);
                    if len > 1e-6 {
                        let s = (ux * (y - p0[1]) - uy * (x - p0[0])) / len;
                        if s < d_edge {
                            d_edge = s;
                        }
                    }
                }
                let z_margin = (156.6 - 2.4 * t * t) - z;
                let m = d_edge.min(z_margin);
                if m < min_margin {
                    min_margin = m;
                }
            }
        }
    }
    min_margin
}

fn build_scene(opt: usize, cutaway: bool, shell_full: &Mesh, shell_cut: &Mesh) -> Scene<TriMesh> {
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
    let brass = [0.76, 0.58, 0.20];

    // Skull shell
    add_obj(
        &mut objects,
        if cutaway {
            shell_cut.clone()
        } else {
            shell_full.clone()
        },
        shell_c,
        0.46,
    );

    // Eyes (external bezel domes on full view, boxes on cutaway)
    for sy in [-1., 1.] {
        let y = 22. * sy;
        if cutaway {
            if sy > 0. {
                add_obj(
                    &mut objects,
                    block([29.5, y - 8., 80.], [39.5, y + 8., 96.]),
                    eye_blue,
                    0.4,
                );
            }
        } else {
            add_obj(&mut objects, drum([43.5, y, 86.], 0, 8.2, 4.0), ink, 0.35);
            add_obj(
                &mut objects,
                drum([46.8, y, 86.], 0, 5.2, 1.5),
                [0.05, 0.12, 0.22],
                0.15,
            );
        }
    }

    // Internal electronics (shown in cutaway)
    if cutaway {
        if opt != 2 {
            // Standard crown-down cartridge (Options 01, 02, 04)
            add_obj(
                &mut objects,
                block([-44., -36., 49.], [22., -10., 121.]),
                amber,
                0.45,
            );
            add_obj(
                &mut objects,
                block([-54.5, -7.6, 58.], [30.5, 7.6, 114.]),
                teal_dk,
                0.45,
            );
            add_obj(
                &mut objects,
                block([-47.5, 7.6, 63.5], [22.5, 36., 108.5]),
                teal,
                0.42,
            );
            add_obj(
                &mut objects,
                block([-25.3, -29.3, 39.], [33.3, 29.3, 43.]),
                steel,
                0.38,
            );
            add_obj(
                &mut objects,
                drum([4., 0., 35.], 2, 29.3, 4.),
                chuk_org,
                0.35,
            );
        } else {
            // Option 03: Pan EduLite 05 inside skull (z = 39..83), repackaged pack behind + nogn above
            add_obj(
                &mut objects,
                drum([4., 0., 35.], 2, 29.3, 4.),
                chuk_org,
                0.35,
            );
            // Internal EduLite 05 pan actuator (Ø48 x 44, flange integrated at z = 35)
            add_obj(
                &mut objects,
                drum([4., 0., 35.], 2, 24., 44.),
                pan_blue,
                0.38,
            );
            // Smart pack (72 along X, 66 along Y, 26 tall) flat above pan (z = 81..107)
            add_obj(
                &mut objects,
                block([-50., -33., 81.], [22., 33., 107.]),
                amber,
                0.45,
            );
            // nogn PCB (85 x 56 x 15) flat above pack (z = 109..124)
            add_obj(
                &mut objects,
                block([-52., -28., 109.], [33., 28., 124.]),
                teal_dk,
                0.45,
            );
            // nogn cooler (70 x 45 x 15) on top of PCB in crown dome (z = 124..139)
            add_obj(
                &mut objects,
                block([-46., -22.5, 124.], [24., 22.5, 139.]),
                teal,
                0.42,
            );
        }
    }

    // Neck & Desk Base per option
    let cut_if = |m: Mesh| if cutaway { section_y(&m) } else { m };

    match opt {
        0 => {
            // Option 01: Pan recessed in desk base / torso collar
            // Raised tilt drum (EduLite 05, pitch axis z = 1.5, z = -22.5..25.5)
            add_obj(&mut objects, drum([4., 0., 18.], 2, 26., 13.), steel, 0.38);
            add_obj(&mut objects, drum([4., 0., 31.], 2, 28., 4.), ink, 0.4);
            add_obj(
                &mut objects,
                drum([4., -23., 1.5], 1, 24., 46.),
                graphite,
                0.42,
            );
            add_obj(
                &mut objects,
                drum([4., -23.6, 1.5], 1, 14.5, 47.2),
                steel,
                0.35,
            );
            // Yaw flange exiting desk puck top at z = -26.5
            add_obj(
                &mut objects,
                drum([4., 0., -26.5], 2, 24., 4.),
                steel,
                0.38,
            );
            // Recessed EduLite 05 pan actuator inside desk puck (z = -70.5..-26.5)
            add_obj(
                &mut objects,
                drum([4., 0., -70.5], 2, 24., 44.),
                pan_blue,
                0.38,
            );
            // Weighted desk puck / torso collar housing (Ø110, z = -76.5..-26.5)
            let puck = drum([4., 0., -76.5], 2, 55., 50.);
            add_obj(&mut objects, cut_if(puck), desk_c, 0.52);
            // Floor plane indicator under base
            add_obj(
                &mut objects,
                block([-90., -90., -78.5], [90., 90., -76.5]),
                [0.72, 0.75, 0.78],
                0.7,
            );
        }
        1 => {
            // Option 02: Dual EduLite 05 serial neck (shortest exposed serial stack)
            // Pitch axis raised to z = 6.5 (drum z = -17.5..30.5)
            add_obj(&mut objects, drum([4., 0., 22.], 2, 25., 9.), steel, 0.38);
            add_obj(&mut objects, drum([4., 0., 31.], 2, 28., 4.), ink, 0.4);
            add_obj(
                &mut objects,
                drum([4., -23., 6.5], 1, 24., 46.),
                graphite,
                0.42,
            );
            add_obj(
                &mut objects,
                drum([4., -23.6, 6.5], 1, 14.5, 47.2),
                steel,
                0.35,
            );
            add_obj(
                &mut objects,
                drum([4., 0., -21.5], 2, 24., 4.),
                steel,
                0.38,
            );
            // Exposed EduLite 05 pan actuator (Ø48 x 44, z = -65.5..-21.5)
            add_obj(
                &mut objects,
                drum([4., 0., -65.5], 2, 24., 44.),
                pan_blue,
                0.38,
            );
            // Bottom chuk + thin 10 mm desk foot (z = -79.5..-69.5)
            add_obj(
                &mut objects,
                drum([4., 0., -69.5], 2, 28., 4.),
                ink,
                0.4,
            );
            let foot = drum([4., 0., -79.5], 2, 55., 10.);
            add_obj(&mut objects, cut_if(foot), desk_c, 0.52);
            add_obj(
                &mut objects,
                block([-90., -90., -81.5], [90., 90., -79.5]),
                [0.72, 0.75, 0.78],
                0.7,
            );
        }
        2 => {
            // Option 03: Pan EduLite 05 inside skull (z = 39..83), only tilt below jaw
            add_obj(&mut objects, drum([4., 0., -4.], 2, 26., 35.), steel, 0.38);
            add_obj(&mut objects, drum([4., 0., 31.], 2, 28., 4.), ink, 0.4);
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
            // Bottom chuk + thin 10 mm desk foot right below tilt drum (z = -46.5..-36.5)
            add_obj(
                &mut objects,
                drum([4., 0., -36.5], 2, 28., 4.),
                ink,
                0.4,
            );
            let foot = drum([4., 0., -46.5], 2, 55., 10.);
            add_obj(&mut objects, cut_if(foot), desk_c, 0.52);
            add_obj(
                &mut objects,
                block([-90., -90., -48.5], [90., 90., -46.5]),
                [0.72, 0.75, 0.78],
                0.7,
            );
        }
        _ => {
            // Option 04: Side-by-side 2-DoF bevel differential (2x EduLite 05 in base)
            // Slender central neck column (Ø36, z = -22..31) + top chuk
            add_obj(&mut objects, drum([4., 0., -22.], 2, 18., 53.), steel, 0.38);
            add_obj(&mut objects, drum([4., 0., 31.], 2, 28., 4.), ink, 0.4);
            // Central 3-gear bevel differential at (4, 0, -38)
            add_obj(
                &mut objects,
                cone_frustum([4., 0., -32.], 16., 11., 10.),
                brass,
                0.32,
            );
            // Left & Right EduLite 05 actuators coaxial along Y inside base housing
            add_obj(
                &mut objects,
                drum([4., 18., -40.], 1, 24., 44.),
                pan_blue,
                0.38,
            );
            if !cutaway {
                add_obj(
                    &mut objects,
                    drum([4., -62., -40.], 1, 24., 44.),
                    graphite,
                    0.42,
                );
            }
            // Side bevel pinions
            add_obj(
                &mut objects,
                drum([4., 12., -40.], 1, 14., 6.),
                brass,
                0.32,
            );
            // Low wide base / torso collar housing (z = -68..-14)
            let housing = block([-42., -72., -68.], [50., 72., -14.]);
            add_obj(&mut objects, cut_if(housing), desk_c, 0.52);
            add_obj(
                &mut objects,
                block([-90., -90., -70.], [90., 90., -68.]),
                [0.72, 0.75, 0.78],
                0.7,
            );
        }
    }

    let target = Point3::new(-6., 0., 40.);
    Scene {
        objects,
        lights: studio_rig(target, 220.),
        env: Environment::constant([0.67, 0.72, 0.80]),
        sun: None,
        ground: None,
        splats: None,
    }
}

fn main() {
    let rings = load_rings();
    let shell_full = build_shell(&rings);
    let shell_cut = section_y(&shell_full);

    // Print Option 03 repackaged clearance check against actual inner lining
    let pack_m = check_box_inside_rings(&rings, [-50., -33., 81.], [22., 33., 107.]);
    let nogn_m = check_box_inside_rings(&rings, [-52., -28., 109.], [33., 28., 124.]);
    let cool_m = check_box_inside_rings(&rings, [-46., -22.5, 124.], [24., 22.5, 139.]);
    eprintln!(
        "Option 03 inner-wall margins (mm): pack={pack_m:.2}, nogn_pcb={nogn_m:.2}, cooler={cool_m:.2}"
    );

    let size: u32 = 520;
    let spp: u32 = 12;

    for opt in 0..4 {
        for row in 0..2 {
            let cutaway = row == 1;
            let scene = build_scene(opt, cutaway, &shell_full, &shell_cut);
            let target = Point3::new(-6., 0., 40.);
            let dir = if cutaway {
                Vec3::new(0.18, -1.0, 0.14)
            } else {
                Vec3::new(0.75, -0.78, 0.28)
            };
            let cam = Camera::look_at(
                target + dir.normalize() * 1150.,
                target,
                Vec3::new(0., 0., 1.),
                15.0,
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
            std::fs::write(format!("opt{opt}-r{row}.rgba"), rgba).unwrap();
            eprintln!("rendered opt{opt}-r{row}");
        }
    }
}
