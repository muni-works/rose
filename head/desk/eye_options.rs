// Front + 3/4 irys comparison of 4 eye treatments on the actual Skul v3 loft shell.
// Upright head coordinates: +X face, +Y left, +Z crown (mm).

use kosm_render::{
    render, studio_rig, Bvh, Camera, Environment, Object, PathTraceOptions, Pbr, Point3, Scene,
    TriMesh, Vec3,
};
use std::f64::consts::PI;
use std::sync::Arc;

type P = [f64; 3];
type Tri = [P; 3];
type Mesh = Vec<Tri>;

fn add(a: P, b: P) -> P { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: P, s: f64) -> P { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: P) -> f64 { dot(a, a).sqrt() }
fn unit(a: P) -> P {
    let n = norm(a).max(1e-12);
    [a[0] / n, a[1] / n, a[2] / n]
}

fn rings() -> Vec<Vec<P>> {
    let src = include_str!("skul3_loft.loon");
    src.split("[sketch 0 0 ")
        .skip(1)
        .map(|s| {
            let z: f64 = s.split_whitespace().next().unwrap().parse().unwrap();
            let xy: Vec<f64> = s
                .split("polygon #[")
                .nth(1)
                .unwrap()
                .split(']')
                .next()
                .unwrap()
                .split_whitespace()
                .map(|v| v.parse().unwrap())
                .collect();
            assert_eq!(xy.len(), 192);
            xy.chunks(2).map(|p| [p[0], p[1], z]).collect()
        })
        .collect()
}

fn clip_poly(poly: &[P], f: impl Fn(P) -> f64) -> Vec<P> {
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        let fa = f(a);
        let fb = f(b);
        if fa >= 0. { out.push(a); }
        if (fa >= 0.) != (fb >= 0.) {
            let s = fa / (fa - fb);
            out.push([a[0] + s * (b[0] - a[0]), a[1] + s * (b[1] - a[1]), a[2] + s * (b[2] - a[2])]);
        }
    }
    out
}

fn fan(dst: &mut Mesh, poly: &[P]) {
    for i in 1..poly.len().saturating_sub(1) {
        dst.push([poly[0], poly[i], poly[i + 1]]);
    }
}

fn base_shell() -> Mesh {
    let r = rings();
    let mut skin = Vec::new();
    let plane = |p: P| p[2] + 0.404026 * p[0] - 15.353;
    for pair in r.windows(2) {
        for i in 0..96 {
            let j = (i + 1) % 96;
            for t in [
                [pair[0][i], pair[0][j], pair[1][j]],
                [pair[0][i], pair[1][j], pair[1][i]],
            ] {
                let q = clip_poly(&t, plane);
                fan(&mut skin, &q);
            }
        }
    }
    skin
}

// Find exact surface point and outward normal on the front face (x > 20) at given (y, z)
fn sample_face(mesh: &Mesh, ty: f64, tz: f64) -> (P, P) {
    let mut best_x = -1e9;
    let mut best_p = [45., ty, tz];
    let mut best_n = [1., 0., 0.];
    for &[a, b, c] in mesh {
        if a[0] < 15. && b[0] < 15. && c[0] < 15. { continue; }
        // Project onto YZ plane and check barycentric coords for (ty, tz)
        let v0 = [b[1] - a[1], b[2] - a[2]];
        let v1 = [c[1] - a[1], c[2] - a[2]];
        let v2 = [ty - a[1], tz - a[2]];
        let det = v0[0] * v1[1] - v1[0] * v0[1];
        if det.abs() < 1e-9 { continue; }
        let u = (v2[0] * v1[1] - v1[0] * v2[1]) / det;
        let v = (v0[0] * v2[1] - v2[0] * v0[1]) / det;
        let w = 1. - u - v;
        if u >= -1e-4 && v >= -1e-4 && w >= -1e-4 {
            let x = w * a[0] + u * b[0] + v * c[0];
            if x > best_x {
                best_x = x;
                best_p = [x, ty, tz];
                let mut n = unit(cross(sub(b, a), sub(c, a)));
                if n[0] < 0. { n = scale(n, -1.); }
                best_n = n;
            }
        }
    }
    (best_p, best_n)
}

// Subdivide triangles near the eyes so socket rims are smooth and crisp
fn subdivide_near(mesh: &Mesh, ey: f64, ez: f64, rad: f64, passes: usize) -> Mesh {
    let mut cur = mesh.clone();
    for _ in 0..passes {
        let mut next = Vec::with_capacity(cur.len());
        for &t in &cur {
            let cx = (t[0][0] + t[1][0] + t[2][0]) / 3.;
            let cy = (t[0][1] + t[1][1] + t[2][1]) / 3.;
            let cz = (t[0][2] + t[1][2] + t[2][2]) / 3.;
            let near = cx > 18.
                && ((cy - ey).hypot(cz - ez) < rad || (cy + ey).hypot(cz - ez) < rad);
            if near {
                let m01 = scale(add(t[0], t[1]), 0.5);
                let m12 = scale(add(t[1], t[2]), 0.5);
                let m20 = scale(add(t[2], t[0]), 0.5);
                next.push([t[0], m01, m20]);
                next.push([m01, t[1], m12]);
                next.push([m20, m12, t[2]]);
                next.push([m01, m12, m20]);
            } else {
                next.push(t);
            }
        }
        cur = next;
    }
    cur
}

// Build an orthonormal basis (u, v, axis) around an axis
fn basis(axis: P) -> (P, P, P) {
    let n = unit(axis);
    let up = if n[2].abs() < 0.9 { [0., 0., 1.] } else { [0., 1., 0.] };
    let u = unit(cross(up, n));
    let v = unit(cross(n, u));
    (u, v, n)
}

// Oriented cylinder/cone/frustum along axis from t0 to t1
fn oriented_frustum(org: P, axis: P, r0: f64, r1: f64, t0: f64, t1: f64, segs: usize, caps: bool) -> Mesh {
    let (u, v, n) = basis(axis);
    let pt = |r: f64, t: f64, a: f64| {
        add(
            add(org, scale(n, t)),
            add(scale(u, r * a.cos()), scale(v, r * a.sin())),
        )
    };
    let c0 = add(org, scale(n, t0));
    let c1 = add(org, scale(n, t1));
    let mut m = Vec::new();
    for i in 0..segs {
        let a0 = 2. * PI * i as f64 / segs as f64;
        let a1 = 2. * PI * (i + 1) as f64 / segs as f64;
        let p0 = pt(r0, t0, a0);
        let p1 = pt(r0, t0, a1);
        let q0 = pt(r1, t1, a0);
        let q1 = pt(r1, t1, a1);
        m.push([p0, p1, q1]);
        m.push([p0, q1, q0]);
        if caps {
            m.push([c0, p1, p0]);
            m.push([c1, q0, q1]);
        }
    }
    m
}

// Oriented hollow ring / bezel along axis
fn oriented_ring(org: P, axis: P, r_in: f64, r_out: f64, t0: f64, t1: f64, segs: usize) -> Mesh {
    let (u, v, n) = basis(axis);
    let pt = |r: f64, t: f64, a: f64| {
        add(
            add(org, scale(n, t)),
            add(scale(u, r * a.cos()), scale(v, r * a.sin())),
        )
    };
    let mut m = Vec::new();
    for i in 0..segs {
        let a0 = 2. * PI * i as f64 / segs as f64;
        let a1 = 2. * PI * (i + 1) as f64 / segs as f64;
        let ob0 = pt(r_out, t0, a0);
        let ob1 = pt(r_out, t0, a1);
        let ot0 = pt(r_out, t1, a0);
        let ot1 = pt(r_out, t1, a1);
        let ib0 = pt(r_in, t0, a0);
        let ib1 = pt(r_in, t0, a1);
        let it0 = pt(r_in, t1, a0);
        let it1 = pt(r_in, t1, a1);
        m.push([ob0, ob1, ot1]); m.push([ob0, ot1, ot0]);
        m.push([ib0, it1, ib1]); m.push([ib0, it0, it1]);
        m.push([it0, ot0, ot1]); m.push([it0, ot1, it1]);
        m.push([ib0, ob1, ob0]); m.push([ib0, ib1, ob1]);
    }
    m
}

// Sphere mesh
fn sphere_mesh(c: P, r: f64, stacks: usize, slices: usize) -> Mesh {
    let mut m = Vec::new();
    for i in 0..stacks {
        let phi0 = -PI * 0.5 + PI * i as f64 / stacks as f64;
        let phi1 = -PI * 0.5 + PI * (i + 1) as f64 / stacks as f64;
        for j in 0..slices {
            let th0 = 2. * PI * j as f64 / slices as f64;
            let th1 = 2. * PI * (j + 1) as f64 / slices as f64;
            let sp = |phi: f64, th: f64| {
                [c[0] + r * phi.cos() * th.cos(), c[1] + r * phi.cos() * th.sin(), c[2] + r * phi.sin()]
            };
            let p00 = sp(phi0, th0);
            let p01 = sp(phi0, th1);
            let p11 = sp(phi1, th1);
            let p10 = sp(phi1, th0);
            m.push([p00, p01, p11]);
            m.push([p00, p11, p10]);
        }
    }
    m
}

// Carve recessed socket directly into subdivided face mesh
fn carve_socket(mesh: &Mesh, org: P, axis: P, r_inner: f64, r_outer: f64, depth: f64, oblique_x: bool) -> Mesh {
    let ax = if oblique_x { [1., 0., 0.] } else { unit(axis) };
    let mut out = mesh.clone();
    for t in &mut out {
        for p in t.iter_mut() {
            if p[0] < 18. { continue; }
            let d = sub(*p, org);
            let along = dot(d, ax);
            let perp = sub(d, scale(ax, along));
            let r = norm(perp);
            if r < r_outer && along > -8. && along < 8. {
                let target_d = if r <= r_inner {
                    -depth
                } else {
                    let frac = (r - r_inner) / (r_outer - r_inner);
                    -depth * (1. - frac)
                };
                if oblique_x {
                    // Fixed X plane cut (causes asymmetric depth on curved skin — the v3 bug!)
                    let target_x = org[0] + target_d;
                    if p[0] > target_x {
                        p[0] = target_x;
                    }
                } else {
                    // Surface-normal aligned recess (uniform circular chamfer around curved skin!)
                    *p = add(*p, scale(ax, target_d));
                }
            }
        }
    }
    out
}

fn add_mouth_and_neck(items: &mut Vec<(Mesh, [f32; 3], f32, f32)>, base: &Mesh) {
    // Subtle two-row mouth dots (matching v2/v3 plain)
    let dot_col = [0.02, 0.025, 0.03];
    let mut dots = Vec::new();
    for &(z, ref ys) in &[
        (51.0, vec![-9., -6., -3., 0., 3., 6., 9.]),
        (48.4, vec![-7.5, -4.5, -1.5, 1.5, 4.5, 7.5]),
    ] {
        for &y in ys {
            let (p, n) = sample_face(base, y, z);
            dots.extend(oriented_frustum(p, n, 0.8, 0.8, -0.4, 0.35, 12, true));
        }
    }
    items.push((dots, dot_col, 0.8, 0.0));

    // Short EduLite 05 neck stub below skull so proportions read accurately
    let neck_col = [0.16, 0.19, 0.22];
    let mut neck = oriented_frustum([4., 0., -28.], [0., 0., 1.], 24., 24., 0., 48., 32, true);
    neck.extend(oriented_frustum([4., 0., -32.], [0., 0., 1.], 28., 28., 0., 4., 32, true));
    items.push((neck, neck_col, 0.45, 0.15));
}

fn build_option(opt: usize, base: &Mesh) -> Vec<(Mesh, [f32; 3], f32, f32)> {
    let shell_col = [0.10, 0.115, 0.135]; // satin charcoal graphite
    let bezel_col = [0.46, 0.50, 0.55];   // brushed aluminum anodized ring
    let dark_bore = [0.012, 0.014, 0.018];
    let lens_col = [0.008, 0.012, 0.022]; // deep glossy dark glass

    let (ey, ez) = match opt {
        3 => (24.0, 92.0), // Option 04: wider & slightly higher (closer to v2 EY=25, EZ=90)
        _ => (22.0, 88.0), // Options 01-03: current v3 eye coords
    };

    let mut shell = subdivide_near(base, ey, ez, 15.0, 3);
    let mut items: Vec<(Mesh, [f32; 3], f32, f32)> = Vec::new();
    let mut bezels = Vec::new();
    let mut bores = Vec::new();
    let mut lenses = Vec::new();

    for s in [-1.0_f64, 1.0] {
        let (p, n) = sample_face(base, s * ey, ez);
        match opt {
            0 => {
                // Option 01: Current v3 oblique straight-X cone (Ø13 -> Ø21.8, depth 3.2)
                shell = carve_socket(&shell, p, n, 6.5, 10.9, 3.2, true);
                bezels.extend(oriented_ring(p, [1., 0., 0.], 4.6, 6.5, -3.5, -2.3, 36));
                bores.extend(oriented_frustum(p, [1., 0., 0.], 4.5, 4.5, -6.0, -3.2, 28, true));
                lenses.extend(sphere_mesh(add(p, [-9.5, 0., 0.]), 8.5, 18, 28));
            }
            1 | 3 => {
                // Options 02 & 04: Surface-normal aligned v2 socket (crisp circular Ø13 -> Ø17 chamfer, 2.4 deep)
                // + flush anodized bezel ring + dark glossy lens dome, inner bore stays +X
                shell = carve_socket(&shell, p, n, 6.5, 8.6, 2.4, false);
                bezels.extend(oriented_ring(p, n, 4.7, 6.5, -2.5, -1.5, 40));
                bores.extend(oriented_frustum(p, n, 4.7, 4.7, -4.5, -2.2, 32, true));
                lenses.extend(sphere_mesh(add(p, scale(n, -8.4)), 7.2, 20, 32));
            }
            2 => {
                // Option 03: Glossy NEO / K1 dark eye domes emerging cleanly from curved skin (Ø18, ~3 mm proud)
                // Thin dark socket collar ring at skin + glossy spherical dome
                bezels.extend(oriented_ring(p, n, 8.3, 9.2, -1.2, 0.35, 40));
                lenses.extend(sphere_mesh(add(p, scale(n, -7.2)), 10.5, 24, 36));
            }
            _ => unreachable!(),
        }
    }

    items.push((shell, shell_col, 0.44, 0.05));
    if !bezels.is_empty() {
        let (bc, br, bm) = if opt == 2 { ([0.03, 0.035, 0.04], 0.35, 0.2) } else { (bezel_col, 0.22, 0.85) };
        items.push((bezels, bc, br, bm));
    }
    if !bores.is_empty() {
        items.push((bores, dark_bore, 0.85, 0.0));
    }
    if !lenses.is_empty() {
        items.push((lenses, lens_col, 0.04, 0.12));
    }
    add_mouth_and_neck(&mut items, base);
    items
}

fn render_view(path: &str, size: u32, spp: u32, dir: Vec3, items: Vec<(Mesh, [f32; 3], f32, f32)>) {
    let mut objects = Vec::new();
    for (mesh, color, rough, metal) in items {
        if mesh.is_empty() { continue; }
        let pos: Vec<_> = mesh.into_iter().flatten().map(|p| Point3::new(p[0], p[1], p[2])).collect();
        let indices: Vec<u32> = (0..pos.len() as u32).collect();
        objects.push(Object::new(
            Arc::new(Bvh::build(TriMesh::new(pos, vec![], &indices))),
            Pbr { base_color: color, roughness: rough, metallic: metal, ..Default::default() },
        ));
    }
    let target = Point3::new(-6., 0., 80.);
    let scene = Scene {
        objects,
        lights: studio_rig(target, 210.),
        env: Environment::constant([0.72, 0.76, 0.82]),
        sun: None,
        ground: None,
        splats: None,
    };
    let cam = Camera::look_at(target + dir.normalize() * 980., target, Vec3::new(0., 0., 1.), 12.8);
    let film = render(&scene, &cam, size, size, &PathTraceOptions { spp, max_depth: 3, ..Default::default() });
    let mut rgba = film.to_srgb8(0.86, false);
    for (i, p) in rgba.chunks_exact_mut(4).enumerate() {
        if film.depth[i] == 0. || film.depth[i] > 1300. || film.depth[i] < 650. {
            p.copy_from_slice(&[232, 236, 239, 255]);
        }
    }
    std::fs::write(path, rgba).unwrap();
}

fn main() {
    let size: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(520);
    let spp: u32 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(20);
    let base = base_shell();
    for opt in 0..4 {
        let items_f = build_option(opt, &base);
        let items_q = build_option(opt, &base);
        // Front view (+X)
        render_view(&format!("f{opt}.rgba"), size, spp, Vec3::new(1.0, 0.02, 0.06), items_f);
        // 3/4 view (front-right, slightly above)
        render_view(&format!("q{opt}.rgba"), size, spp, Vec3::new(0.82, -0.56, 0.14), items_q);
        eprintln!("rendered option {opt}");
    }
}
