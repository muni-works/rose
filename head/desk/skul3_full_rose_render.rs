// Photoreal irys path-traced render: Full-size Skul v3 (1.45x) + Rose Ø92 mm concave-flared neck fairing
// Renders straight front and front-3/4 studio views.

use kosm_render::{
    render, AreaLight, Bvh, Camera, EnvMap, Environment, Object, PathTraceOptions, Pbr, Point3,
    Scene, TriMesh, Vec3,
};
use std::fs::{self, File};
use std::io::Read;
use std::sync::Arc;

fn read_binary_stl(path: &str) -> Vec<[Point3; 3]> {
    let mut f = File::open(path).unwrap_or_else(|e| panic!("open {path}: {e}"));
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).unwrap();
    let count = u32::from_le_bytes(buf[80..84].try_into().unwrap()) as usize;
    let mut tris = Vec::with_capacity(count);
    for i in 0..count {
        let off = 84 + i * 50;
        let read_v = |o: usize| -> Point3 {
            let x = f32::from_le_bytes(buf[o..o + 4].try_into().unwrap()) as f64;
            let y = f32::from_le_bytes(buf[o + 4..o + 8].try_into().unwrap()) as f64;
            let z = f32::from_le_bytes(buf[o + 8..o + 12].try_into().unwrap()) as f64;
            Point3::new(x, y, z)
        };
        tris.push([read_v(off + 12), read_v(off + 24), read_v(off + 36)]);
    }
    tris
}

fn push_obj(objs: &mut Vec<Object<TriMesh>>, tris: Vec<[Point3; 3]>, mat: Pbr) {
    let mut verts = Vec::with_capacity(tris.len() * 3);
    let mut norms = Vec::with_capacity(tris.len() * 3);
    let mut idx = Vec::with_capacity(tris.len() * 3);
    for [a, b, c] in tris {
        let n = (b - a).cross(c - a);
        let len = n.norm();
        if len < 1e-12 { continue; }
        let n = n / len;
        let base = verts.len() as u32;
        verts.push(a); verts.push(b); verts.push(c);
        norms.push(n); norms.push(n); norms.push(n);
        idx.push(base); idx.push(base + 1); idx.push(base + 2);
    }
    if idx.is_empty() { return; }
    let mesh = TriMesh::new(verts, norms, &idx);
    objs.push(Object::new(Arc::new(Bvh::build(mesh)), mat));
}

fn sphere_mesh(c: [f64; 3], r: f64, nu: usize, nv: usize) -> Vec<[Point3; 3]> {
    let mut tris = Vec::new();
    let pt = |u: usize, v: usize| {
        let phi = std::f64::consts::PI * (v as f64) / (nv as f64);
        let th = 2.0 * std::f64::consts::PI * (u as f64) / (nu as f64);
        Point3::new(
            c[0] + r * phi.sin() * th.cos(),
            c[1] + r * phi.sin() * th.sin(),
            c[2] + r * phi.cos(),
        )
    };
    for v in 0..nv {
        for u in 0..nu {
            let a = pt(u, v);
            let b = pt(u + 1, v);
            let d = pt(u, v + 1);
            let e = pt(u + 1, v + 1);
            if v > 0 { tris.push([a, d, b]); }
            if v + 1 < nv { tris.push([b, d, e]); }
        }
    }
    tris
}

fn cylinder_z(cx: f64, cy: f64, z0: f64, z1: f64, r0: f64, r1: f64, n: usize) -> Vec<[Point3; 3]> {
    let mut tris = Vec::new();
    let c0 = Point3::new(cx, cy, z0);
    let c1 = Point3::new(cx, cy, z1);
    for i in 0..n {
        let t0 = 2.0 * std::f64::consts::PI * (i as f64) / (n as f64);
        let t1 = 2.0 * std::f64::consts::PI * ((i + 1) as f64) / (n as f64);
        let b0 = Point3::new(cx + r0 * t0.cos(), cy + r0 * t0.sin(), z0);
        let b1 = Point3::new(cx + r0 * t1.cos(), cy + r0 * t1.sin(), z0);
        let u0 = Point3::new(cx + r1 * t0.cos(), cy + r1 * t0.sin(), z1);
        let u1 = Point3::new(cx + r1 * t1.cos(), cy + r1 * t1.sin(), z1);
        tris.push([b0, b1, u1]);
        tris.push([b0, u1, u0]);
        tris.push([c0, b1, b0]);
        tris.push([c1, u0, u1]);
    }
    tris
}

fn plane_quad(p0: Point3, p1: Point3, p2: Point3, p3: Point3) -> Vec<[Point3; 3]> {
    vec![[p0, p1, p2], [p0, p2, p3]]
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
    let args: Vec<String> = std::env::args().collect();
    let w: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(680);
    let h: usize = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(760);
    let spp: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(96);

    let mut objects = Vec::new();

    // Materials matching Rose + Skul v3 palette
    let ceramic = Pbr::plastic([0.84, 0.84, 0.82], 0.42, 0.30);
    let pa12_graphite = Pbr::plastic([0.071, 0.071, 0.075], 0.52, 0.22);
    let orange_seam = Pbr::plastic([0.88, 0.28, 0.06], 0.38, 0.35);
    let lens_mat = Pbr::plastic([0.015, 0.018, 0.022], 0.04, 0.95);
    let dark_plinth = Pbr::plastic([0.11, 0.115, 0.125], 0.62, 0.14);
    let floor_mat = Pbr::plastic([0.17, 0.175, 0.185], 0.78, 0.08);
    let wall_mat = Pbr::plastic([0.21, 0.215, 0.23], 0.88, 0.04);

    // Full-size Skul v3 shell + contoured occipital cap + backplate + optical lenses
    push_obj(&mut objects, read_binary_stl("/tmp/skul-full-cad/skul3-full-shell.stl"), ceramic.clone());
    push_obj(&mut objects, read_binary_stl("/tmp/skul-full-cad/skul3-full-occipital-cap.stl"), ceramic.clone());
    push_obj(&mut objects, read_binary_stl("/tmp/skul-full-cad/skul3-full-backplate.stl"), ceramic.clone());
    let mut lenses = sphere_mesh([54.5, -31.0, 127.6], 7.4, 20, 14);
    lenses.extend(sphere_mesh([54.5, 31.0, 127.6], 7.4, 20, 14));
    push_obj(&mut objects, lenses, lens_mat);

    // Sculpted Ø92 mm concave-flared PA12 graphite upper neck fairing (z = -27..+34 mm, x = 4.0)
    push_obj(&mut objects, read_binary_stl("/tmp/skul3_full_neck_fairing.stl"), pa12_graphite.clone());

    // Orange chuk seam ring at rose CHEST_NECK_Z (R = 47.0 mm, z_local = -29.0..-25.8 mm)
    push_obj(&mut objects, cylinder_z(4.0, 0.0, -29.0, -25.8, 47.0, 47.0, 72), orange_seam);

    // Subtle dark torso-collar hint beneath seam (z = -38..-29 mm, flaring to R = 56 mm)
    push_obj(&mut objects, cylinder_z(4.0, 0.0, -38.0, -29.0, 56.0, 46.8, 72), dark_plinth);

    // Clean studio floor & backdrop
    let fz = -38.0;
    push_obj(
        &mut objects,
        plane_quad(
            Point3::new(-900.0, -900.0, fz),
            Point3::new(900.0, -900.0, fz),
            Point3::new(900.0, 900.0, fz),
            Point3::new(-900.0, 900.0, fz),
        ),
        floor_mat,
    );
    push_obj(
        &mut objects,
        plane_quad(
            Point3::new(-320.0, -900.0, fz),
            Point3::new(-320.0, 900.0, fz),
            Point3::new(-320.0, 900.0, 900.0),
            Point3::new(-320.0, -900.0, 900.0),
        ),
        wall_mat,
    );

    // Studio softbox lighting
    let area_rect = |center: Point3, aim: Point3, hw: f64, hh: f64, emission: [f32; 3]| -> AreaLight {
        let n = (aim - center).normalize();
        let up = if n.z.abs() < 0.95 { Vec3::new(0., 0., 1.) } else { Vec3::new(1., 0., 0.) };
        let u = up.cross(n).normalize() * hw;
        let v = n.cross(u).normalize() * hh;
        let (u, v) = if u.cross(v).dot(n) > 0.0 { (u, v) } else { (-u, v) };
        AreaLight { center, u, v, emission }
    };
    let target = Point3::new(12.0, 0.0, 102.0);
    let lights = vec![
        area_rect(Point3::new(380.0, -320.0, 420.0), target, 140.0, 110.0, [11.5, 11.0, 10.2]),
        area_rect(Point3::new(320.0, 420.0, 290.0), target, 150.0, 120.0, [4.2, 4.6, 5.2]),
        // High overhead back-rim lights (well above camera FOV — zero light boxes in frame)
        area_rect(Point3::new(-180.0, -160.0, 560.0), target, 160.0, 110.0, [8.5, 8.8, 9.5]),
        area_rect(Point3::new(-160.0, 260.0, 520.0), target, 140.0, 100.0, [5.5, 5.8, 6.2]),
    ];

    let scene = Scene {
        objects,
        lights,
        env: Environment::image(studio_env_map()),
        sun: None,
        ground: None,
        splats: None,
    };

    let opts = PathTraceOptions {
        spp,
        max_depth: 5,
        ..Default::default()
    };

    let views = [
        ("front", Point3::new(640.0, 0.0, 118.0), Point3::new(8.0, 0.0, 98.0)),
        ("three_quarter", Point3::new(505.0, -375.0, 142.0), Point3::new(12.0, 0.0, 98.0)),
    ];

    for (name, eye, look) in views {
        let cam = Camera::look_at(eye, look, Vec3::new(0.0, 0.0, 1.0), 33.0);
        let film = render(&scene, &cam, w as u32, h as u32, &opts);
        let rgba = film.to_srgb8(1.0, true);
        let out = format!("skul3-full-rose-{name}.rgba");
        fs::write(&out, rgba).unwrap();
        eprintln!("rendered {name} {w}x{h} @ {spp} spp -> {out}");
    }
}
