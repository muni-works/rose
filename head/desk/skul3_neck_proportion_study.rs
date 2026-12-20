// 5-slot full-scale neck proportion study in irys (1.72 m human/humanoid bust scale, aligned at clavicle):
//   Slot 1: Adult Human (50th %ile) — head 154 W, neck Ø112 mm (73%), shoulders 445 mm
//   Slot 2: Full-Size Humanoid Ref (Figure 02 / Optimus class) — head 156 W, neck Ø96 mm (62%), shoulders 440 mm
//   Slot 3: Skul v3 + Rose Bust — Ø68 mm slim neck (44%)
//   Slot 4: Skul v3 + Rose Bust — Ø78 -> Ø72 -> Ø78 mm mid-slim PA12 collar (51%)
//   Slot 5: Skul v3 + Rose Bust — Ø92 -> Ø86 -> Ø92 mm Rose PA12 collar (60%)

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
fn xform(m: &Mesh, shift: P) -> Mesh {
    m.iter().map(|&[a, b, c]| [add(a, shift), add(b, shift), add(c, shift)]).collect()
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

fn ellipsoid(c: P, rx: f64, ry: f64, rz: f64, nu: usize, nv: usize) -> Mesh {
    let mut tris = Vec::new();
    let pt = |u: usize, v: usize| -> P {
        let phi = PI * (v as f64) / (nv as f64);
        let th = 2.0 * PI * (u as f64) / (nu as f64);
        [c[0] + rx * phi.sin() * th.cos(), c[1] + ry * phi.sin() * th.sin(), c[2] + rz * phi.cos()]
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

fn loft_ellipses(slices: &[(f64, f64, f64, f64)], ns: usize) -> Mesh {
    // slices: (z, cx, rx, ry)
    let mut out = Vec::new();
    let ring = |(z, cx, rx, ry): (f64, f64, f64, f64)| -> Vec<P> {
        (0..ns).map(|j| {
            let a = 2.0 * PI * (j as f64) / (ns as f64);
            [cx + rx * a.cos(), ry * a.sin(), z]
        }).collect()
    };
    let mut prev = ring(slices[0]);
    for &sl in &slices[1..] {
        let cur = ring(sl);
        for j in 0..ns {
            let jn = (j + 1) % ns;
            out.push([prev[j], prev[jn], cur[jn]]);
            out.push([prev[j], cur[jn], cur[j]]);
        }
        prev = cur;
    }
    // Cap bottom & top
    let b0 = [slices[0].1, 0.0, slices[0].0];
    let r0 = ring(slices[0]);
    let last = *slices.last().unwrap();
    let t0 = [last.1, 0.0, last.0];
    let rn = ring(last);
    for j in 0..ns {
        let jn = (j + 1) % ns;
        out.push([b0, r0[jn], r0[j]]);
        out.push([t0, rn[j], rn[jn]]);
    }
    out
}

fn collar_mesh(cx: f64, z0: f64, z1: f64, r_end: f64, pinch: f64, nr: usize, ns: usize) -> Mesh {
    let slices: Vec<(f64, f64, f64, f64)> = (0..nr).map(|i| {
        let u = (i as f64) / ((nr - 1) as f64);
        let z = z0 + (z1 - z0) * u;
        let r = r_end - pinch * (PI * u).sin();
        (z, cx, r, r)
    }).collect();
    loft_ellipses(&slices, ns)
}

fn cyl_z(cx: f64, r0: f64, r1: f64, z0: f64, z1: f64, n: usize) -> Mesh {
    loft_ellipses(&[(z0, cx, r0, r0), (z1, cx, r1, r1)], n)
}

// Sculpted Rose-proportioned upper torso + deltoid shoulders (CLAVICLE_Z=520, CHEST_NECK_Z=536, SHOULDER_Z=438, span 420 mm)
fn rose_torso_bust(collar_r: f64) -> (Mesh, Mesh) {
    // Main chest loft (Z = 280..536 mm, centered around world Rose Z shifted by -280 -> local Z = 0..256)
    let chest = loft_ellipses(&[
        (0.0,   4.0, 96.0, 128.0),   // mid-ribcage (Z_rose=280)
        (60.0,  6.0, 106.0, 144.0),  // lower pec (Z_rose=340)
        (135.0, 8.0, 112.0, 152.0),  // chest / J1 flank (Z_rose=415)
        (195.0, 8.0, 104.0, 146.0),  // upper pec (Z_rose=475)
        (232.0, 8.0, 84.0,  112.0),  // clavicle shelf (Z_rose=512)
        (244.0, 8.0, collar_r + 14.0, collar_r + 18.0), // trapezius flare (Z_rose=524)
        (256.0, 8.0, collar_r + 2.0,  collar_r + 2.0),  // CHEST_NECK_Z=536
    ], 56);

    // Shoulder deltoids + upper arm stubs (span ~420 mm, SHOULDER_Z=438 -> local Z=158)
    let mut arms = Vec::new();
    for sy in [-1.0_f64, 1.0] {
        arms.extend(ellipsoid([4.0, sy * 172.0, 162.0], 54.0, 44.0, 56.0, 28, 18)); // deltoid cap (outer ~216 -> 432 span)
        arms.extend(xform(&cyl_z(4.0, 42.0, 38.0, 15.0, 150.0, 32), [0.0, sy * 176.0, 0.0])); // upper arm stub
    }
    (chest, arms)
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
    let w = 1600u32;
    let h = 640u32;
    let spp = 96u32;

    let ceramic = Pbr::plastic([0.84, 0.84, 0.82], 0.42, 0.30);
    let pa12 = Pbr::plastic([0.071, 0.071, 0.075], 0.52, 0.22);
    let orange = Pbr::plastic([0.88, 0.28, 0.06], 0.38, 0.35);
    let lens_mat = Pbr::plastic([0.015, 0.018, 0.022], 0.04, 0.95);
    let human_mat = Pbr::plastic([0.46, 0.43, 0.40], 0.62, 0.12);
    let ref_bot_mat = Pbr::plastic([0.28, 0.30, 0.34], 0.48, 0.22);
    let ref_visor = Pbr::plastic([0.03, 0.035, 0.04], 0.06, 0.90);
    let rose_torso = Pbr::plastic([0.78, 0.78, 0.76], 0.46, 0.24);
    let rose_arm = Pbr::plastic([0.16, 0.165, 0.175], 0.52, 0.20);
    let floor_mat = Pbr::plastic([0.17, 0.175, 0.185], 0.78, 0.08);
    let wall_mat = Pbr::plastic([0.20, 0.205, 0.22], 0.88, 0.04);

    let shell = read_binary_stl("/tmp/skul-full-cad/skul3-full-shell.stl");
    let occ = read_binary_stl("/tmp/skul-full-cad/skul3-full-occipital-cap.stl");
    let mut lenses = ellipsoid([54.5, -31.0, 127.6], 7.4, 7.4, 7.4, 18, 12);
    lenses.extend(ellipsoid([54.5, 31.0, 127.6], 7.4, 7.4, 7.4, 18, 12));

    let mut objects = Vec::new();
    let slots = [-960.0, -480.0, 0.0, 480.0, 960.0];

    // --- Slot 1: Adult Human (50th %ile, 1.72 m) — Head 154 W x 222 H, Neck Ø112 mm (73%), Shoulders 445 mm ---
    {
        let dy = slots[0];
        let torso = loft_ellipses(&[
            (0.0,   4.0, 102.0, 134.0),
            (80.0,  6.0, 114.0, 152.0),
            (155.0, 6.0, 118.0, 165.0),
            (205.0, 6.0, 98.0,  148.0),
            (240.0, 6.0, 74.0,  94.0), // trapezius slope
            (262.0, 8.0, 56.0,  56.0), // neck base Ø112 mm
        ], 48);
        push_obj(&mut objects, xform(&torso, [0.0, dy, 0.0]), human_mat.clone());
        for sy in [-1.0_f64, 1.0] {
            push_obj(&mut objects, ellipsoid([4.0, dy + sy * 178.0, 168.0], 54.0, 46.0, 54.0, 24, 16), human_mat.clone());
            push_obj(&mut objects, xform(&cyl_z(4.0, 44.0, 40.0, 10.0, 155.0, 28), [0.0, dy + sy * 182.0, 0.0]), human_mat.clone());
        }
        // Human neck Ø112 mm (R=56 -> slight taper to R=54)
        push_obj(&mut objects, xform(&collar_mesh(8.0, 255.0, 345.0, 56.0, 2.0, 16, 48), [0.0, dy, 0.0]), human_mat.clone());
        // Human head (154 W x 222 H x 195 D, chin Z=295 -> crown Z=517)
        push_obj(&mut objects, ellipsoid([10.0, dy, 412.0], 96.0, 77.0, 108.0, 36, 24), human_mat.clone());
        push_obj(&mut objects, ellipsoid([24.0, dy, 338.0], 68.0, 56.0, 52.0, 28, 18), human_mat.clone()); // jaw
    }

    // --- Slot 2: Full-Size Humanoid Ref (Figure 02 / Optimus class) — Head 156 W, Neck Ø96 mm (62%), Shoulders 440 mm ---
    {
        let dy = slots[1];
        let (chest, arms) = rose_torso_bust(48.0);
        push_obj(&mut objects, xform(&chest, [0.0, dy, 0.0]), ref_bot_mat.clone());
        push_obj(&mut objects, xform(&arms, [0.0, dy, 0.0]), pa12.clone());
        // Neck Ø96 mm (R=48 -> 45 waist -> 48)
        push_obj(&mut objects, xform(&collar_mesh(8.0, 254.0, 326.0, 48.0, 3.0, 18, 48), [0.0, dy, 0.0]), pa12.clone());
        // Humanoid helmet head + glossy visor
        push_obj(&mut objects, ellipsoid([10.0, dy, 408.0], 94.0, 78.0, 106.0, 36, 24), ref_bot_mat.clone());
        push_obj(&mut objects, ellipsoid([38.0, dy, 406.0], 72.0, 66.0, 64.0, 32, 20), ref_visor);
    }

    // --- Slots 3, 4, 5: Real Full-Size Skul v3 on Rose Torso Bust with Ø68, Ø78, Ø92 mm collars ---
    let rose_specs = [
        (slots[2], 34.0_f64, 2.0_f64, false), // Ø68 mm slim (44%)
        (slots[3], 39.0_f64, 3.0_f64, true),  // Ø78 -> Ø72 -> Ø78 mm mid-slim (51%)
        (slots[4], 46.0_f64, 3.0_f64, true),  // Ø92 -> Ø86 -> Ø92 mm Rose spec (60%)
    ];
    // World Z mapping: local Z = Z_rose - 280.0
    // Skul local -> Rose world is (+4.0, 0.0, +562.0) -> local Z shift = 562 - 280 = +282.0!
    for (dy, r_end, pinch, orange_ring) in rose_specs {
        let (chest, arms) = rose_torso_bust(r_end);
        push_obj(&mut objects, xform(&chest, [0.0, dy, 0.0]), rose_torso.clone());
        push_obj(&mut objects, xform(&arms, [0.0, dy, 0.0]), rose_arm.clone());
        push_obj(&mut objects, xform(&collar_mesh(8.0, 255.0, 316.0, r_end, pinch, 24, 64), [0.0, dy, 0.0]), pa12.clone());
        if orange_ring {
            push_obj(&mut objects, xform(&cyl_z(8.0, r_end + 1.0, r_end + 1.0, 253.0, 256.4, 64), [0.0, dy, 0.0]), orange.clone());
        }
        push_obj(&mut objects, xform(&shell, [4.0, dy, 282.0]), ceramic.clone());
        push_obj(&mut objects, xform(&occ, [4.0, dy, 282.0]), ceramic.clone());
        push_obj(&mut objects, xform(&lenses, [4.0, dy, 282.0]), lens_mat.clone());
    }

    // Studio floor & backdrop
    push_obj(&mut objects, vec![
        [[-800.0, -2200.0, 0.0], [1600.0, -2200.0, 0.0], [1600.0, 2200.0, 0.0]],
        [[-800.0, -2200.0, 0.0], [1600.0, 2200.0, 0.0], [-800.0, 2200.0, 0.0]],
    ], floor_mat);
    push_obj(&mut objects, vec![
        [[-360.0, -2200.0, 0.0], [-360.0, 2200.0, 0.0], [-360.0, 2200.0, 1400.0]],
        [[-360.0, -2200.0, 0.0], [-360.0, 2200.0, 1400.0], [-360.0, -2200.0, 1400.0]],
    ], wall_mat);

    let area_rect = |center: Point3, aim: Point3, hw: f64, hh: f64, emission: [f32; 3]| -> AreaLight {
        let n = (aim - center).normalize();
        let up = if n.z.abs() < 0.95 { Vec3::new(0., 0., 1.) } else { Vec3::new(1., 0., 0.) };
        let u = up.cross(n).normalize() * hw;
        let v = n.cross(u).normalize() * hh;
        let (u, v) = if u.cross(v).dot(n) > 0.0 { (u, v) } else { (-u, v) };
        AreaLight { center, u, v, emission }
    };
    let target = Point3::new(0.0, 0.0, 285.0);
    let lights = vec![
        area_rect(Point3::new(1200.0, -600.0, 900.0), target, 600.0, 220.0, [11.5, 11.0, 10.2]),
        area_rect(Point3::new(1100.0, 700.0, 600.0), target, 600.0, 220.0, [4.5, 4.9, 5.5]),
        area_rect(Point3::new(-200.0, 0.0, 1050.0), target, 900.0, 180.0, [8.5, 8.8, 9.4]),
    ];

    let scene = Scene { objects, lights, env: Environment::image(studio_env_map()), sun: None, ground: None, splats: None };
    let cam = Camera::look_at(Point3::new(2650.0, 0.0, 315.0), Point3::new(0.0, 0.0, 275.0), Vec3::new(0.0, 0.0, 1.0), 21.5);
    let film = render(&scene, &cam, w, h, &PathTraceOptions { spp, max_depth: 5, ..Default::default() });
    fs::write("skul3-neck-proportion-study.rgba", film.to_srgb8(0.98, true)).unwrap();
    eprintln!("rendered 5-slot proportion study {w}x{h} @ {spp} spp");
}
