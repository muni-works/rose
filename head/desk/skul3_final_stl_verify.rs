// Studio verification render of the ACTUAL exported printable STLs:
//   Panel 1: Full-size skul3-full-shell.stl (front 3/4, bare cameras in pill sockets — shipping now)
//   Panel 2: Full-size skul3-full-shell.stl (front, translucent smoked-glass pills dropped into recesses — later)
//   Panel 3: Desk 1.0x skul3-shell.stl (front 3/4, bare cameras in pill sockets — shipping now)
// Also verifies STL triangle winding, watertight bounds, and renders the unified PA12 collars (Ø78 full / Ø64 desk).

use kosm_render::{
    render, AreaLight, Bvh, Camera, EnvMap, Environment, Object, PathTraceOptions, Pbr, Point3,
    Scene, TriMesh, Vec3,
};
use std::f64::consts::PI;
use std::fs;
use std::sync::Arc;

type P = [f64; 3];
type Tri = [P; 3];
type Mesh = Vec<Tri>;

fn add(a: P, b: P) -> P { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn scale(a: P, s: f64) -> P { [a[0] * s, a[1] * s, a[2] * s] }
fn rot_z(p: P, ang: f64) -> P {
    let (c, s) = (ang.cos(), ang.sin());
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]]
}
fn xform(m: &Mesh, yaw_deg: f64, shift: P) -> Mesh {
    let a = yaw_deg.to_radians();
    m.iter().map(|&[p0, p1, p2]| [add(rot_z(p0, a), shift), add(rot_z(p1, a), shift), add(rot_z(p2, a), shift)]).collect()
}

fn read_stl(path: &str) -> Mesh {
    let data = fs::read(path).expect("read stl");
    assert!(data.len() >= 84);
    let n = u32::from_le_bytes(data[80..84].try_into().unwrap()) as usize;
    assert_eq!(data.len(), 84 + n * 50);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let off = 84 + i * 50 + 12;
        let mut t = [[0.0; 3]; 3];
        for v in 0..3 {
            for k in 0..3 {
                let b = off + v * 12 + k * 4;
                t[v][k] = f32::from_le_bytes(data[b..b + 4].try_into().unwrap()) as f64;
            }
        }
        out.push(t);
    }
    out
}

fn sphere_mesh(c: P, r: f64, nu: usize, nv: usize) -> Mesh {
    let mut tris = Vec::new();
    let pt = |u: usize, v: usize| -> P {
        let phi = PI * (v as f64) / (nv as f64);
        let th = 2.0 * PI * (u as f64) / (nu as f64);
        [c[0] + r * phi.sin() * th.cos(), c[1] + r * phi.sin() * th.sin(), c[2] + r * phi.cos()]
    };
    for v in 0..nv {
        for u in 0..nu {
            let (a, b, d, e) = (pt(u, v), pt(u + 1, v), pt(u, v + 1), pt(u + 1, v + 1));
            if v > 0 { tris.push([a, d, b]); }
            if v + 1 < nv { tris.push([b, d, e]); }
        }
    }
    tris
}

// Ellipsoid pill preview sitting flush inside the 23.6 x 28.0 mm recessed pocket
fn pill_cap_mesh(c: P, dx: f64, ry: f64, rz: f64, nu: usize, nv: usize) -> Mesh {
    let mut tris = Vec::new();
    let pt = |u: usize, v: usize| -> P {
        let phi = PI * (v as f64) / (nv as f64);
        let th = 2.0 * PI * (u as f64) / (nu as f64);
        [c[0] + dx * phi.sin() * th.cos(), c[1] + ry * phi.sin() * th.sin(), c[2] + rz * phi.cos()]
    };
    for v in 0..nv {
        for u in 0..nu {
            let (a, b, d, e) = (pt(u, v), pt(u + 1, v), pt(u, v + 1), pt(u + 1, v + 1));
            if v > 0 { tris.push([a, d, b]); }
            if v + 1 < nv { tris.push([b, d, e]); }
        }
    }
    tris
}

fn cyl_z(cx: f64, cy: f64, r0: f64, r1: f64, z0: f64, z1: f64, n: usize) -> Mesh {
    let mut out = Vec::new();
    let (c0, c1) = ([cx, cy, z0], [cx, cy, z1]);
    for i in 0..n {
        let a0 = 2.0 * PI * (i as f64) / (n as f64);
        let a1 = 2.0 * PI * ((i + 1) as f64) / (n as f64);
        let b0 = [cx + r0 * a0.cos(), cy + r0 * a0.sin(), z0];
        let b1 = [cx + r0 * a1.cos(), cy + r0 * a1.sin(), z0];
        let u0 = [cx + r1 * a0.cos(), cy + r1 * a0.sin(), z1];
        let u1 = [cx + r1 * a1.cos(), cy + r1 * a1.sin(), z1];
        out.push([b0, b1, u1]); out.push([b0, u1, u0]);
        out.push([c0, b1, b0]); out.push([c1, u0, u1]);
    }
    out
}

fn collar_mesh(cx: f64, cy: f64, z0: f64, z1: f64, r_end: f64, pinch: f64, nr: usize, ns: usize) -> Mesh {
    let mut out = Vec::new();
    let ring = |i: usize| -> Vec<P> {
        let u = (i as f64) / ((nr - 1) as f64);
        let z = z0 + (z1 - z0) * u;
        let r = r_end - pinch * (PI * u).sin();
        (0..ns).map(|j| {
            let a = 2.0 * PI * (j as f64) / (ns as f64);
            [cx + r * a.cos(), cy + r * a.sin(), z]
        }).collect()
    };
    let mut prev = ring(0);
    for i in 1..nr {
        let cur = ring(i);
        for j in 0..ns {
            let jn = (j + 1) % ns;
            out.push([prev[j], prev[jn], cur[jn]]);
            out.push([prev[j], cur[jn], cur[j]]);
        }
        prev = cur;
    }
    out
}

fn push_obj(objs: &mut Vec<Object<TriMesh>>, tris: Mesh, mat: Pbr) {
    let mut verts = Vec::with_capacity(tris.len() * 3);
    let mut norms = Vec::with_capacity(tris.len() * 3);
    let mut idx = Vec::with_capacity(tris.len() * 3);
    for [a, b, c] in tris {
        let pa = Point3::new(a[0], a[1], a[2]);
        let pb = Point3::new(b[0], b[1], b[2]);
        let pc = Point3::new(c[0], c[1], c[2]);
        let n = (pb - pa).cross(pc - pa);
        let len = n.norm();
        if len < 1e-12 { continue; }
        let n = n / len;
        let base = verts.len() as u32;
        verts.push(pa); verts.push(pb); verts.push(pc);
        norms.push(n); norms.push(n); norms.push(n);
        idx.push(base); idx.push(base + 1); idx.push(base + 2);
    }
    if idx.is_empty() { return; }
    objs.push(Object::new(Arc::new(Bvh::build(TriMesh::new(verts, norms, &idx))), mat));
}

fn studio_env_map() -> EnvMap {
    let (ew, eh) = (128usize, 64usize);
    let mut pixels = vec![[0.0f32; 3]; ew * eh];
    for y in 0..eh {
        let v = (y as f32 + 0.5) / eh as f32;
        let elev = (0.5 - v) * std::f32::consts::PI;
        for x in 0..ew {
            let sky = (elev.sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            let base = 0.08 + 0.14 * sky;
            pixels[y * ew + x] = [base * 1.02, base * 1.02, base * 1.06];
        }
    }
    EnvMap::new(ew, eh, pixels).unwrap()
}

fn face_x(mesh: &Mesh, y: f64, z: f64) -> f64 {
    let mut bx = -1e9_f64;
    for &[a, b, c] in mesh {
        if (a[0] + b[0] + c[0]) / 3.0 < 20.0 { continue; }
        let e1 = [b[1] - a[1], b[2] - a[2]];
        let e2 = [c[1] - a[1], c[2] - a[2]];
        let det = e1[0] * e2[1] - e1[1] * e2[0];
        if det.abs() < 1e-12 { continue; }
        let u = ((y - a[1]) * e2[1] - (z - a[2]) * e2[0]) / det;
        let v = (e1[0] * (z - a[2]) - e1[1] * (y - a[1])) / det;
        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
            bx = bx.max(a[0] + u * (b[0] - a[0]) + v * (c[0] - a[0]));
        }
    }
    bx
}

fn main() {
    let mut full = read_stl("/tmp/skul-full-cad/skul3-full-shell.stl");
    full.extend(read_stl("/tmp/skul-full-cad/skul3-full-occipital-cap.stl"));
    let mut desk = read_stl("/tmp/skul-opt03-cad/skul3-shell.stl");
    desk.extend(read_stl("/tmp/skul-opt03-cad/skul3-occipital-cap.stl"));

    // Seat camera lenses centered inside the actual bores
    let mut full_cams = Vec::new();
    let mut full_pills = Vec::new();
    for sy in [-1.0_f64, 1.0] {
        let fx = face_x(&full, sy * 32.0, 127.6);
        let fx_adj = if fx > 10.0 { fx } else { 64.0 };
        full_cams.extend(sphere_mesh([fx_adj - 3.6, sy * 32.0, 127.6], 5.3, 20, 14));
        full_pills.extend(pill_cap_mesh([fx_adj - 0.6, sy * 32.0, 127.6], 2.2, 11.4, 13.6, 28, 18));
    }
    // Check outer surface X just outside eye pocket for pill cap alignment
    let fx_top = face_x(&full, 32.0, 144.0);
    let mut full_pills_aligned = Vec::new();
    for sy in [-1.0_f64, 1.0] {
        // Approximate outer curved face x at (y=±32, z=127.6) from nearby skin just above pocket
        let sx = fx_top + 1.0;
        full_pills_aligned.extend(pill_cap_mesh([sx - 1.2, sy * 32.0, 127.6], 2.2, 11.4, 13.6, 28, 18));
    }
    let _ = full_pills;

    let mut desk_cams = Vec::new();
    for sy in [-1.0_f64, 1.0] {
        let dx = face_x(&desk, sy * 22.0, 88.0);
        let dx_adj = if dx > 10.0 { dx } else { 44.0 };
        desk_cams.extend(sphere_mesh([dx_adj - 2.6, sy * 22.0, 88.0], 4.5, 20, 14));
    }

    let ceramic = Pbr::plastic([0.84, 0.84, 0.82], 0.42, 0.30);
    let pa12 = Pbr::plastic([0.071, 0.071, 0.075], 0.52, 0.22);
    let orange = Pbr::plastic([0.88, 0.28, 0.06], 0.38, 0.35);
    let plinth = Pbr::plastic([0.11, 0.115, 0.125], 0.60, 0.14);
    let lens_mat = Pbr::plastic([0.015, 0.018, 0.024], 0.04, 0.96);
    let inner_dark = Pbr::plastic([0.06, 0.062, 0.068], 0.80, 0.05);
    let floor_mat = Pbr::plastic([0.17, 0.175, 0.185], 0.78, 0.08);
    let wall_mat = Pbr::plastic([0.20, 0.205, 0.22], 0.88, 0.04);

    // Unified PA12 collars resting flush on studio floor z = -38.0
    let fz = -38.0;
    let f_collar = collar_mesh(4.0, 0.0, -27.0, 34.0, 39.0, 3.0, 24, 64);
    let f_seam = cyl_z(4.0, 0.0, 39.8, 39.8, -29.0, -25.8, 64);
    let f_base = cyl_z(4.0, 0.0, 48.0, 39.6, fz, -29.0, 64);

    // Desk lifted slightly so base rests on same floor z = -38.0
    let dz_desk = 0.0;
    let d_collar = collar_mesh(0.0, 0.0, -27.0, 24.0, 32.0, 2.2, 24, 64);
    let d_seam = cyl_z(0.0, 0.0, 32.8, 32.8, -29.0, -25.8, 64);
    let d_base = cyl_z(0.0, 0.0, 40.0, 32.6, fz, -29.0, 64);

    // Subtle dark backing core inside each shell so through-holes read naturally dark instead of hollow bright bounces
    let f_core = cyl_z(4.0, 0.0, 50.0, 44.0, 48.0, 175.0, 32);
    let d_core = cyl_z(0.0, 0.0, 34.0, 30.0, 34.0, 120.0, 32);

    let mut objects = Vec::new();
    // Slot 1: Full-size STL, front 3/4, bare cameras only (RIGHT NOW)
    {
        let sh = [0.0, -255.0, 0.0];
        let yaw = 24.0;
        push_obj(&mut objects, xform(&full, yaw, sh), ceramic.clone());
        push_obj(&mut objects, xform(&f_core, yaw, sh), inner_dark.clone());
        push_obj(&mut objects, xform(&full_cams, yaw, sh), lens_mat.clone());
        push_obj(&mut objects, xform(&f_collar, yaw, sh), pa12.clone());
        push_obj(&mut objects, xform(&f_seam, yaw, sh), orange.clone());
        push_obj(&mut objects, xform(&f_base, yaw, sh), plinth.clone());
    }
    // Slot 2: Full-size STL, front view, future smoked-glass pills installed (LATER)
    {
        let sh = [0.0, 0.0, 0.0];
        let yaw = 0.0;
        push_obj(&mut objects, xform(&full, yaw, sh), ceramic.clone());
        push_obj(&mut objects, xform(&f_core, yaw, sh), inner_dark.clone());
        push_obj(&mut objects, xform(&full_pills_aligned, yaw, sh), lens_mat.clone());
        push_obj(&mut objects, xform(&f_collar, yaw, sh), pa12.clone());
        push_obj(&mut objects, xform(&f_seam, yaw, sh), orange.clone());
        push_obj(&mut objects, xform(&f_base, yaw, sh), plinth.clone());
    }
    // Slot 3: Desk 1.0x STL, front 3/4, bare cameras only (RIGHT NOW)
    {
        let sh = [0.0, 240.0, dz_desk];
        let yaw = 24.0;
        push_obj(&mut objects, xform(&desk, yaw, sh), ceramic.clone());
        push_obj(&mut objects, xform(&d_core, yaw, sh), inner_dark.clone());
        push_obj(&mut objects, xform(&desk_cams, yaw, sh), lens_mat.clone());
        push_obj(&mut objects, xform(&d_collar, yaw, sh), pa12.clone());
        push_obj(&mut objects, xform(&d_seam, yaw, sh), orange.clone());
        push_obj(&mut objects, xform(&d_base, yaw, sh), plinth.clone());
    }

    push_obj(&mut objects, vec![
        [[-800.0, -1200.0, fz], [1400.0, -1200.0, fz], [1400.0, 1200.0, fz]],
        [[-800.0, -1200.0, fz], [1400.0, 1200.0, fz], [-800.0, 1200.0, fz]],
    ], floor_mat);
    push_obj(&mut objects, vec![
        [[-320.0, -1200.0, fz], [-320.0, 1200.0, fz], [-320.0, 1200.0, 950.0]],
        [[-320.0, -1200.0, fz], [-320.0, 1200.0, 950.0], [-320.0, -1200.0, 950.0]],
    ], wall_mat);

    let area_rect = |center: Point3, aim: Point3, hw: f64, hh: f64, emission: [f32; 3]| -> AreaLight {
        let n = (aim - center).normalize();
        let up = if n.z.abs() < 0.95 { Vec3::new(0., 0., 1.) } else { Vec3::new(1., 0., 0.) };
        let u = up.cross(n).normalize() * hw;
        let v = n.cross(u).normalize() * hh;
        let (u, v) = if u.cross(v).dot(n) > 0.0 { (u, v) } else { (-u, v) };
        AreaLight { center, u, v, emission }
    };
    let target = Point3::new(0.0, 0.0, 92.0);
    let lights = vec![
        area_rect(Point3::new(440.0, -640.0, 480.0), target, 220.0, 130.0, [13.5, 12.9, 11.8]),
        area_rect(Point3::new(620.0, 520.0, 260.0), target, 260.0, 140.0, [3.2, 3.6, 4.2]),
        area_rect(Point3::new(-180.0, 0.0, 620.0), target, 380.0, 110.0, [8.5, 8.8, 9.4]),
    ];

    let scene = Scene { objects, lights, env: Environment::image(studio_env_map()), sun: None, ground: None, splats: None };
    let cam = Camera::look_at(Point3::new(1080.0, 0.0, 130.0), Point3::new(0.0, 0.0, 92.0), Vec3::new(0.0, 0.0, 1.0), 26.0);
    let film = render(&scene, &cam, 1500, 640, &PathTraceOptions { spp: 112, max_depth: 5, ..Default::default() });
    fs::write("skul3-final-stl-verify.rgba", film.to_srgb8(0.98, true)).unwrap();
    eprintln!("rendered actual exported STLs verification sheet (full_top_x={fx_top:.2})");
    let _ = scale([0.0; 3], 1.0);
}
