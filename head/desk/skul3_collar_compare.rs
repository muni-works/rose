// Side-by-side irys studio comparison of 3 neck collar thicknesses on Full-Size Skul v3 (1.45x):
//   Left:   Old slim collar (Ø68 mm sculpted white shroud + dark chuk reveal)
//   Center: Mid-slim unified PA12 collar (Ø78 -> Ø72 -> Ø78 mm + orange seam)
//   Right:  Rose Ø92 mm unified PA12 collar (Ø92 -> Ø86 -> Ø92 mm + orange seam)

use kosm_render::{
    render, AreaLight, Bvh, Camera, EnvMap, Environment, Object, PathTraceOptions, Pbr, Point3,
    Scene, TriMesh, Vec3,
};
use std::f64::consts::PI;
use std::fs::{self, File};
use std::io::Read;
use std::sync::Arc;

type P = [f64; 3];
type Tri = [P; 3];
type Mesh = Vec<Tri>;

fn add(a: P, b: P) -> P { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn rot_z(p: P, ang: f64) -> P {
    let (c, s) = (ang.cos(), ang.sin());
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]]
}
fn xform(m: &Mesh, yaw_deg: f64, shift: P) -> Mesh {
    let a = yaw_deg.to_radians();
    m.iter().map(|&[p0, p1, p2]| [add(rot_z(p0, a), shift), add(rot_z(p1, a), shift), add(rot_z(p2, a), shift)]).collect()
}

fn read_binary_stl(path: &str) -> Mesh {
    let mut f = File::open(path).unwrap_or_else(|e| panic!("open {path}: {e}"));
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).unwrap();
    let count = u32::from_le_bytes(buf[80..84].try_into().unwrap()) as usize;
    let mut tris = Vec::with_capacity(count);
    for i in 0..count {
        let off = 84 + i * 50;
        let rv = |o: usize| -> P {
            [
                f32::from_le_bytes(buf[o..o + 4].try_into().unwrap()) as f64,
                f32::from_le_bytes(buf[o + 4..o + 8].try_into().unwrap()) as f64,
                f32::from_le_bytes(buf[o + 8..o + 12].try_into().unwrap()) as f64,
            ]
        };
        tris.push([rv(off + 12), rv(off + 24), rv(off + 36)]);
    }
    tris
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

fn main() {
    let w = 1440u32;
    let h = 680u32;
    let spp = 96u32;

    let ceramic = Pbr::plastic([0.84, 0.84, 0.82], 0.42, 0.30);
    let pa12 = Pbr::plastic([0.071, 0.071, 0.075], 0.52, 0.22);
    let orange = Pbr::plastic([0.88, 0.28, 0.06], 0.38, 0.35);
    let dark = Pbr::plastic([0.10, 0.105, 0.115], 0.55, 0.18);
    let lens_mat = Pbr::plastic([0.015, 0.018, 0.022], 0.04, 0.95);
    let floor_mat = Pbr::plastic([0.17, 0.175, 0.185], 0.78, 0.08);
    let wall_mat = Pbr::plastic([0.20, 0.205, 0.22], 0.88, 0.04);

    let shell = read_binary_stl("/tmp/skul-full-cad/skul3-full-shell.stl");
    let occ = read_binary_stl("/tmp/skul-full-cad/skul3-full-occipital-cap.stl");
    let foot = xform(&read_binary_stl("/tmp/full_neck_tm-foot.stl"), 0.0, [4.0, 0.0, 0.0]);
    let old_lo = xform(&read_binary_stl("/tmp/full_neck_tm-neck-lo.stl"), 0.0, [4.0, 0.0, 0.0]);
    let old_hi = xform(&read_binary_stl("/tmp/full_neck_tm-neck-hi.stl"), 0.0, [4.0, 0.0, 0.0]);
    let mut lenses = sphere_mesh([54.5, -31.0, 127.6], 7.4, 20, 14);
    lenses.extend(sphere_mesh([54.5, 31.0, 127.6], 7.4, 20, 14));

    let mut objects = Vec::new();
    let ys = [-250.0, 0.0, 250.0];

    for (idx, &dy) in ys.iter().enumerate() {
        let yaw = if idx == 0 { 8.0 } else if idx == 2 { -8.0 } else { 0.0 };
        let z_shift = if idx == 0 { 92.0 } else { 82.0 };
        push_obj(&mut objects, xform(&shell, yaw, [0.0, dy, z_shift]), ceramic.clone());
        push_obj(&mut objects, xform(&occ, yaw, [0.0, dy, z_shift]), ceramic.clone());
        push_obj(&mut objects, xform(&lenses, yaw, [0.0, dy, z_shift]), lens_mat.clone());
        push_obj(&mut objects, xform(&foot, yaw, [0.0, dy, 0.0]), ceramic.clone());

        if idx == 0 {
            // Left: Old slim collar (sculpted white shroud ~Ø68 + dark chuk reveal)
            push_obj(&mut objects, xform(&old_lo, yaw, [0.0, dy, 0.0]), ceramic.clone());
            push_obj(&mut objects, xform(&old_hi, yaw, [0.0, dy, 0.0]), ceramic.clone());
            push_obj(&mut objects, xform(&cyl_z(4.0, 0.0, 33.5, 33.5, 103.0, 124.0, 48), yaw, [0.0, dy, 0.0]), dark.clone());
        } else if idx == 1 {
            // Center: Mid-slim unified PA12 collar (Ø78 -> Ø72 -> Ø78 + orange seam)
            push_obj(&mut objects, xform(&collar_mesh(4.0, 0.0, 21.5, 114.0, 39.0, 3.0, 25, 72), yaw, [0.0, dy, 0.0]), pa12.clone());
            push_obj(&mut objects, xform(&cyl_z(4.0, 0.0, 39.8, 39.8, 18.5, 21.7, 72), yaw, [0.0, dy, 0.0]), orange.clone());
            push_obj(&mut objects, xform(&cyl_z(4.0, 0.0, 44.0, 39.6, 15.8, 18.6, 72), yaw, [0.0, dy, 0.0]), dark.clone());
        } else {
            // Right: Rose Ø92 mm unified PA12 collar (Ø92 -> Ø86 -> Ø92 + orange seam)
            push_obj(&mut objects, xform(&collar_mesh(4.0, 0.0, 21.5, 114.0, 46.0, 3.0, 25, 72), yaw, [0.0, dy, 0.0]), pa12.clone());
            push_obj(&mut objects, xform(&cyl_z(4.0, 0.0, 47.0, 47.0, 18.5, 21.7, 72), yaw, [0.0, dy, 0.0]), orange.clone());
            push_obj(&mut objects, xform(&cyl_z(4.0, 0.0, 52.0, 46.8, 15.8, 18.6, 72), yaw, [0.0, dy, 0.0]), dark.clone());
        }
    }

    // Studio floor & wall
    push_obj(&mut objects, vec![
        [[-600.0, -1000.0, 0.0], [900.0, -1000.0, 0.0], [900.0, 1000.0, 0.0]],
        [[-600.0, -1000.0, 0.0], [900.0, 1000.0, 0.0], [-600.0, 1000.0, 0.0]],
    ], floor_mat);
    push_obj(&mut objects, vec![
        [[-340.0, -1000.0, 0.0], [-340.0, 1000.0, 0.0], [-340.0, 1000.0, 900.0]],
        [[-340.0, -1000.0, 0.0], [-340.0, 1000.0, 900.0], [-340.0, -1000.0, 900.0]],
    ], wall_mat);

    let area_rect = |center: Point3, aim: Point3, hw: f64, hh: f64, emission: [f32; 3]| -> AreaLight {
        let n = (aim - center).normalize();
        let up = if n.z.abs() < 0.95 { Vec3::new(0., 0., 1.) } else { Vec3::new(1., 0., 0.) };
        let u = up.cross(n).normalize() * hw;
        let v = n.cross(u).normalize() * hh;
        let (u, v) = if u.cross(v).dot(n) > 0.0 { (u, v) } else { (-u, v) };
        AreaLight { center, u, v, emission }
    };
    let target = Point3::new(0.0, 0.0, 155.0);
    let lights = vec![
        area_rect(Point3::new(500.0, -340.0, 480.0), target, 180.0, 130.0, [13.0, 12.4, 11.6]),
        area_rect(Point3::new(460.0, 420.0, 320.0), target, 180.0, 120.0, [4.5, 5.0, 5.8]),
        area_rect(Point3::new(-180.0, 0.0, 620.0), target, 280.0, 110.0, [8.5, 8.8, 9.4]),
    ];

    let scene = Scene { objects, lights, env: Environment::image(studio_env_map()), sun: None, ground: None, splats: None };
    let cam = Camera::look_at(Point3::new(1080.0, 0.0, 215.0), Point3::new(0.0, 0.0, 152.0), Vec3::new(0.0, 0.0, 1.0), 29.0);
    let film = render(&scene, &cam, w, h, &PathTraceOptions { spp, max_depth: 5, ..Default::default() });
    fs::write("skul3-collar-compare.rgba", film.to_srgb8(0.98, true)).unwrap();
    eprintln!("rendered collar comparison {w}x{h} @ {spp} spp");
}
