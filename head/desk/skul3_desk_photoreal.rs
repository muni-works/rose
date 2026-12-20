// Photoreal irys path-traced studio render: Desk (1.0x) + Full-Size (1.45x) Skul v3 on a walnut desk, banana for scale.
// Reads the actual exported binary STLs from /tmp/skul-opt03-cad and /tmp/skul-full-cad.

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
fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: P, s: f64) -> P { [a[0] * s, a[1] * s, a[2] * s] }
fn cross(a: P, b: P) -> P {
    [a[1]*b[2] - a[2]*b[1], a[2]*b[0] - a[0]*b[2], a[0]*b[1] - a[1]*b[0]]
}
fn norm(a: P) -> f64 { (a[0]*a[0] + a[1]*a[1] + a[2]*a[2]).sqrt() }
fn unit(a: P) -> P { let l = norm(a).max(1e-12); [a[0]/l, a[1]/l, a[2]/l] }

fn rot_z(p: P, ang: f64) -> P {
    let (c, s) = (ang.cos(), ang.sin());
    [p[0]*c - p[1]*s, p[0]*s + p[1]*c, p[2]]
}

fn xform_mesh(m: &Mesh, yaw_deg: f64, shift: P) -> Mesh {
    let ang = yaw_deg.to_radians();
    m.iter()
        .map(|&[a, b, c]| [add(rot_z(a, ang), shift), add(rot_z(b, ang), shift), add(rot_z(c, ang), shift)])
        .collect()
}



fn unified_collar_mesh(cx: f64, cy: f64, z0: f64, z1: f64, r_end: f64, pinch: f64, nr: usize, ns: usize) -> Mesh {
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

fn frustum_z_mesh(cx: f64, cy: f64, r0: f64, r1: f64, z0: f64, z1: f64, n: usize) -> Mesh {
    let mut out = Vec::new();
    let c0 = [cx, cy, z0];
    let c1 = [cx, cy, z1];
    for i in 0..n {
        let a0 = 2.0 * PI * (i as f64) / (n as f64);
        let a1 = 2.0 * PI * ((i + 1) as f64) / (n as f64);
        let b0 = [cx + r0 * a0.cos(), cy + r0 * a0.sin(), z0];
        let b1 = [cx + r0 * a1.cos(), cy + r0 * a1.sin(), z0];
        let u0 = [cx + r1 * a0.cos(), cy + r1 * a0.sin(), z1];
        let u1 = [cx + r1 * a1.cos(), cy + r1 * a1.sin(), z1];
        out.push([b0, b1, u1]);
        out.push([b0, u1, u0]);
        out.push([c0, b1, b0]);
        out.push([c1, u0, u1]);
    }
    out
}

fn cap_cut_plane(mesh: &Mesh, plane: impl Fn(P) -> f64, center_xy: [f64; 2]) -> Mesh {
    // Collect boundary points on the tilted cut plane (|plane(p)| < 0.35) and fan-cap cleanly
    let mut pts: Vec<P> = Vec::new();
    for &[a, b, c] in mesh {
        for q in [a, b, c] {
            if plane(q).abs() < 0.35 {
                pts.push(q);
            }
        }
    }
    if pts.len() < 3 { return Vec::new(); }
    // Bin by angle around center_xy, keeping outermost point per angular bin for a crisp flush rim
    let n_bins = 96usize;
    let mut best: Vec<Option<(f64, P)>> = vec![None; n_bins];
    for q in pts {
        let ang = (q[1] - center_xy[1]).atan2(q[0] - center_xy[0]);
        let u = (ang + PI) / (2.0 * PI);
        let bi = ((u * n_bins as f64).floor() as isize).rem_euclid(n_bins as isize) as usize;
        let r2 = (q[0] - center_xy[0]).powi(2) + (q[1] - center_xy[1]).powi(2);
        if best[bi].map_or(true, |(br2, _)| r2 > br2) {
            best[bi] = Some((r2, q));
        }
    }
    let ring: Vec<P> = best.into_iter().filter_map(|x| x.map(|(_, q)| q)).collect();
    if ring.len() < 3 { return Vec::new(); }
    let mut cz = 0.0;
    for q in &ring { cz += q[2]; }
    cz /= ring.len() as f64;
    // Project center onto exact cut plane
    let c = [center_xy[0], center_xy[1], cz - plane([center_xy[0], center_xy[1], cz])];
    let mut out = Vec::with_capacity(ring.len() * 2);
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        out.push([c, b, a]);
        out.push([c, a, b]);
    }
    out
}

fn read_binary_stl(path: &str) -> Mesh {
    let data = fs::read(path).unwrap_or_else(|e| panic!("failed to read {path}: {e}"));
    assert!(data.len() >= 84);
    let n = u32::from_le_bytes(data[80..84].try_into().unwrap()) as usize;
    let mut tris = Vec::with_capacity(n);
    for i in 0..n {
        let base = 84 + i * 50 + 12;
        let mut tri = [[0.0_f64; 3]; 3];
        for v in 0..3 {
            for k in 0..3 {
                let off = base + v * 12 + k * 4;
                tri[v][k] = f32::from_le_bytes(data[off..off + 4].try_into().unwrap()) as f64;
            }
        }
        tris.push(tri);
    }
    tris
}

fn box_mesh(lo: P, hi: P) -> Mesh {
    let [x0, y0, z0] = lo;
    let [x1, y1, z1] = hi;
    let p = [
        [x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0],
        [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1],
    ];
    let q = |a: usize, b: usize, c: usize, d: usize| [[p[a], p[b], p[c]], [p[a], p[c], p[d]]];
    [q(0,3,2,1), q(4,5,6,7), q(0,1,5,4), q(2,3,7,6), q(0,4,7,3), q(1,2,6,5)]
        .into_iter().flatten().collect()
}

fn cyl_z_mesh(cx: f64, cy: f64, r: f64, z0: f64, z1: f64, n: usize) -> Mesh {
    let mut m = Vec::with_capacity(n * 4);
    for i in 0..n {
        let a0 = 2.0 * PI * i as f64 / n as f64;
        let a1 = 2.0 * PI * (i + 1) as f64 / n as f64;
        let b0 = [cx + r * a0.cos(), cy + r * a0.sin(), z0];
        let b1 = [cx + r * a1.cos(), cy + r * a1.sin(), z0];
        let t0 = [b0[0], b0[1], z1];
        let t1 = [b1[0], b1[1], z1];
        m.push([b0, b1, t1]);
        m.push([b0, t1, t0]);
        m.push([[cx, cy, z0], b1, b0]);
        m.push([[cx, cy, z1], t0, t1]);
    }
    m
}

fn cyl_y_mesh(cx: f64, cz: f64, r: f64, y0: f64, y1: f64, n: usize) -> Mesh {
    let mut m = Vec::with_capacity(n * 4);
    for i in 0..n {
        let a0 = 2.0 * PI * i as f64 / n as f64;
        let a1 = 2.0 * PI * (i + 1) as f64 / n as f64;
        let p0 = [cx + r * a0.cos(), y0, cz + r * a0.sin()];
        let p1 = [cx + r * a1.cos(), y0, cz + r * a1.sin()];
        let q0 = [p0[0], y1, p0[2]];
        let q1 = [p1[0], y1, p1[2]];
        m.push([p0, q1, p1]);
        m.push([p0, q0, q1]);
        m.push([[cx, y0, cz], p0, p1]);
        m.push([[cx, y1, cz], q1, q0]);
    }
    m
}

fn chamfered_puck(r: f64, h: f64, ch: f64, n: usize) -> Mesh {
    let mut m = Vec::new();
    let prof = [(r, 0.0), (r, h - ch), (r - ch, h)];
    for k in 0..prof.len() - 1 {
        let (r0, z0) = prof[k];
        let (r1, z1) = prof[k + 1];
        for i in 0..n {
            let a0 = 2.0 * PI * i as f64 / n as f64;
            let a1 = 2.0 * PI * (i + 1) as f64 / n as f64;
            let b0 = [r0 * a0.cos(), r0 * a0.sin(), z0];
            let b1 = [r0 * a1.cos(), r0 * a1.sin(), z0];
            let t0 = [r1 * a0.cos(), r1 * a0.sin(), z1];
            let t1 = [r1 * a1.cos(), r1 * a1.sin(), z1];
            m.push([b0, b1, t1]);
            m.push([b0, t1, t0]);
        }
    }
    let (rt, zt) = prof[prof.len() - 1];
    for i in 0..n {
        let a0 = 2.0 * PI * i as f64 / n as f64;
        let a1 = 2.0 * PI * (i + 1) as f64 / n as f64;
        m.push([[0., 0., zt], [rt * a0.cos(), rt * a0.sin(), zt], [rt * a1.cos(), rt * a1.sin(), zt]]);
        m.push([[0., 0., 0.], [r * a1.cos(), r * a1.sin(), 0.], [r * a0.cos(), r * a0.sin(), 0.]]);
    }
    m
}

fn sphere_mesh(c: P, r: f64, nu: usize, nv: usize) -> Mesh {
    let mut m = Vec::new();
    let pt = |iu: usize, iv: usize| -> P {
        let th = PI * iv as f64 / nv as f64;
        let ph = 2.0 * PI * iu as f64 / nu as f64;
        [c[0] + r * th.sin() * ph.cos(), c[1] + r * th.sin() * ph.sin(), c[2] + r * th.cos()]
    };
    for iv in 0..nv {
        for iu in 0..nu {
            let p00 = pt(iu, iv);
            let p10 = pt((iu + 1) % nu, iv);
            let p01 = pt(iu, iv + 1);
            let p11 = pt((iu + 1) % nu, iv + 1);
            if iv > 0 { m.push([p00, p01, p10]); }
            if iv + 1 < nv { m.push([p10, p01, p11]); }
        }
    }
    m
}

// Realistic Cavendish banana resting naturally on its side on Z = 0:
// ~185 mm arc length, Ø36 mm mid-body, 5 longitudinal ridges, curved woody stem + dark blossom tip.
fn build_banana(center_xy: [f64; 2], yaw_deg: f64) -> (Mesh, Mesh, Mesh) {
    let n_s = 56_usize;
    let n_t = 32_usize;

    // Spine curve in local XY plane (resting on its side, Z height = radius(s) so bottom touches Z = 0!)
    let spine = |s: f64| -> P {
        // s in [0, 1]: 0 = blossom tip, 1 = stem end
        // Arc sweeping ~68 degrees along Y with gentle bow toward +X
        let u = s - 0.5; // [-0.5, 0.5]
        let y = u * 168.0;
        let bow = 30.0 * (1.0 - 4.0 * u * u); // +30 mm curve at middle
        // Stem bends slightly more up & back at s > 0.84
        let stem_z = if s > 0.82 { let k = (s - 0.82) / 0.18; 14.0 * k * k } else { 0.0 };
        let tip_z = if s < 0.12 { let k = (0.12 - s) / 0.12; 5.0 * k * k } else { 0.0 };
        [bow, y, 18.2 + stem_z + tip_z]
    };

    let radius = |s: f64| -> f64 {
        if s < 0.03 {
            // Black blossom tip
            2.2 + 2.8 * (s / 0.03)
        } else if s < 0.16 {
            let k = (s - 0.03) / 0.13;
            5.0 + 13.2 * (k * PI * 0.5).sin()
        } else if s < 0.78 {
            // Plump mid-body (Ø36.4 mm)
            let k = (s - 0.16) / 0.62;
            18.2 - 1.2 * (2.0 * k - 1.0).powi(2)
        } else if s < 0.88 {
            // Taper into neck
            let k = (s - 0.78) / 0.10;
            17.0 * (1.0 - k) + 5.6 * k
        } else {
            // Woody stem with slight cut flare
            let k = (s - 0.88) / 0.12;
            5.6 - 0.8 * (k * PI).sin() + 1.0 * k * k
        }
    };

    let mut rings: Vec<Vec<P>> = Vec::with_capacity(n_s + 1);
    for is in 0..=n_s {
        let s = is as f64 / n_s as f64;
        let p = spine(s);
        let p_prev = spine((s - 0.005).max(0.0));
        let p_next = spine((s + 0.005).min(1.0));
        let t_dir = unit(sub(p_next, p_prev));
        let up = [0.0, 0.0, 1.0];
        let b_dir = unit(cross(up, t_dir));
        let n_dir = unit(cross(t_dir, b_dir));

        let r0 = radius(s);
        // 5 longitudinal banana ridges (strongest on mid-body, subtle on stem)
        let ridge_amp = if s > 0.08 && s < 0.86 { 0.055 } else { 0.025 };
        let mut ring = Vec::with_capacity(n_t);
        for it in 0..n_t {
            let th = 2.0 * PI * it as f64 / n_t as f64;
            let r = r0 * (1.0 + ridge_amp * (5.0 * th + 0.35).cos());
            // Slightly flattened bottom contact where banana rests on desk
            let vx = b_dir[0] * th.cos() + n_dir[0] * th.sin();
            let vy = b_dir[1] * th.cos() + n_dir[1] * th.sin();
            let vz = b_dir[2] * th.cos() + n_dir[2] * th.sin();
            let q = add(p, scale([vx, vy, vz], r));
            ring.push([q[0], q[1], q[2].max(0.1)]);
        }
        rings.push(ring);
    }

    // Shift Z so the absolute lowest point rests cleanly on Z = 0.0
    let min_z = rings.iter().flatten().map(|p| p[2]).fold(f64::INFINITY, f64::min);
    for r in &mut rings {
        for p in r { p[2] -= min_z; }
    }

    let mut tip = Vec::new();
    let mut peel = Vec::new();
    let mut stem = Vec::new();

    for is in 0..n_s {
        let s_mid = (is as f64 + 0.5) / n_s as f64;
        let dst = if s_mid < 0.035 { &mut tip } else if s_mid > 0.865 { &mut stem } else { &mut peel };
        for it in 0..n_t {
            let j = (it + 1) % n_t;
            let p00 = rings[is][it];
            let p01 = rings[is][j];
            let p10 = rings[is + 1][it];
            let p11 = rings[is + 1][j];
            dst.push([p00, p01, p11]);
            dst.push([p00, p11, p10]);
        }
    }
    // End caps
    let c0 = rings[0].iter().fold([0.; 3], |acc, &p| add(acc, scale(p, 1.0 / n_t as f64)));
    let c1 = rings[n_s].iter().fold([0.; 3], |acc, &p| add(acc, scale(p, 1.0 / n_t as f64)));
    for it in 0..n_t {
        let j = (it + 1) % n_t;
        tip.push([c0, rings[0][j], rings[0][it]]);
        stem.push([c1, rings[n_s][it], rings[n_s][j]]);
    }

    let shift = [center_xy[0], center_xy[1], 0.0];
    (xform_mesh(&peel, yaw_deg, shift), xform_mesh(&stem, yaw_deg, shift), xform_mesh(&tip, yaw_deg, shift))
}

fn push_obj_smooth(objects: &mut Vec<Object<TriMesh>>, mesh: Mesh, mat: Pbr, crease_deg: f64) {
    if mesh.is_empty() { return; }
    use std::collections::HashMap;
    let key = |p: P| -> (i64, i64, i64) {
        ((p[0] * 1000.0).round() as i64, (p[1] * 1000.0).round() as i64, (p[2] * 1000.0).round() as i64)
    };
    let mut face_n: Vec<P> = Vec::with_capacity(mesh.len());
    let mut v_faces: HashMap<(i64, i64, i64), Vec<P>> = HashMap::new();
    for &[a, b, c] in &mesh {
        let n = unit(cross(sub(b, a), sub(c, a)));
        face_n.push(n);
        for &p in &[a, b, c] {
            v_faces.entry(key(p)).or_default().push(n);
        }
    }
    let cos_thr = crease_deg.to_radians().cos();
    let mut pos: Vec<Point3> = Vec::with_capacity(mesh.len() * 3);
    let mut nrm: Vec<Vec3> = Vec::with_capacity(mesh.len() * 3);
    for (ti, &[a, b, c]) in mesh.iter().enumerate() {
        let fn0 = face_n[ti];
        for &p in &[a, b, c] {
            let mut acc = [0.0_f64; 3];
            for &fn1 in &v_faces[&key(p)] {
                if fn0[0]*fn1[0] + fn0[1]*fn1[1] + fn0[2]*fn1[2] >= cos_thr {
                    acc[0] += fn1[0]; acc[1] += fn1[1]; acc[2] += fn1[2];
                }
            }
            let sn = unit(acc);
            pos.push(Point3::new(p[0], p[1], p[2]));
            nrm.push(Vec3::new(sn[0], sn[1], sn[2]));
        }
    }
    let idx: Vec<u32> = (0..pos.len() as u32).collect();
    objects.push(Object::new(Arc::new(Bvh::build(TriMesh::new(pos, nrm, &idx))), mat));
}

fn push_obj(objects: &mut Vec<Object<TriMesh>>, mesh: Mesh, mat: Pbr) {
    push_obj_smooth(objects, mesh, mat, 42.0);
}

fn studio_env_map() -> EnvMap {
    let (w, h) = (128_usize, 64_usize);
    let mut px = Vec::with_capacity(w * h);
    for j in 0..h {
        let v = (j as f32 + 0.5) / h as f32; // 0 = zenith, 1 = nadir
        let elev = (0.5 - v) * std::f32::consts::PI; // +pi/2.. -pi/2
        for i in 0..w {
            let u = (i as f32 + 0.5) / w as f32;
            let az = u * 2.0 * std::f32::consts::TAU * 0.5;
            // Warm studio ceiling bounce + soft north-window gradient + darker warm floor bounce
            let sky = (elev.sin() * 0.5 + 0.5).clamp(0.0, 1.0);
            let win = ((az - 0.8).cos().max(0.0).powi(3)) * (elev.cos().max(0.0));
            let r = 0.08 + 0.14 * sky + 0.22 * win;
            let g = 0.075 + 0.145 * sky + 0.20 * win;
            let b = 0.07 + 0.165 * sky + 0.18 * win;
            px.push([r, g, b]);
        }
    }
    EnvMap::new(w, h, px).unwrap()
}

fn main() {
    let w: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(1280);
    let h: u32 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(760);
    let spp: u32 = std::env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(96);

    let mut objects: Vec<Object<TriMesh>> = Vec::new();

    // ---------- Materials ----------
    // Sleek matte-satin warm ceramic/light-titanium 3D-printed shell (shows every eye chamfer & mouth dot crisply!)
    let shell_mat = Pbr::plastic([0.78, 0.77, 0.75], 0.34, 0.14);
    let plate_mat = Pbr::plastic([0.16, 0.17, 0.19], 0.42, 0.08);
    let lens_mat  = Pbr::plastic([0.015, 0.018, 0.022], 0.04, 0.95); // deep glossy optical glass catchlights
    let rs00_mat  = Pbr::metal([0.13, 0.14, 0.16], 0.28);            // black anodized RS00 housing
    let alu_mat   = Pbr::brushed_metal([0.74, 0.76, 0.79], 0.24, 0.35); // CNC aluminum neck & puck
    let chuk_mat  = Pbr::metal([0.82, 0.36, 0.08], 0.30);            // signature anodized orange chuk ring

    // Warm American walnut desk planks (subtle alternating tone strips for photoreal wood warmth)
    let walnut_tones = [
        [0.19, 0.115, 0.068],
        [0.165, 0.098, 0.058],
        [0.21, 0.128, 0.076],
        [0.175, 0.105, 0.062],
    ];
    for i in 0..10 {
        let x0 = -340.0 + i as f64 * 68.0;
        let x1 = x0 + 67.4;
        let mat = Pbr::plastic(walnut_tones[i % walnut_tones.len()], 0.36, 0.16);
        push_obj(&mut objects, box_mesh([x0, -560.0, -28.0], [x1, 560.0, 0.0]), mat);
    }
    // Dark seam filler beneath planks
    push_obj(&mut objects, box_mesh([-345.0, -560.0, -30.0], [345.0, 560.0, -0.4]), Pbr::plastic([0.06, 0.04, 0.025], 0.7, 0.0));
    let rear_view = std::env::args().nth(4).as_deref() == Some("rear");
    // Moody warm architectural concrete/charcoal studio wall behind desk (makes matte ceramic skulls pop!)
    if rear_view {
        push_obj(&mut objects, box_mesh([340.0, -760.0, -30.0], [360.0, 760.0, 660.0]), Pbr::plastic([0.16, 0.165, 0.175], 0.90, 0.0));
    } else {
        push_obj(&mut objects, box_mesh([-360.0, -760.0, -30.0], [-340.0, 760.0, 660.0]), Pbr::plastic([0.16, 0.165, 0.175], 0.90, 0.0));
    }

    // ---------- Left: Desk Skul v3 (1.0x) ----------
    let pa12_collar = Pbr::plastic([0.071, 0.071, 0.075], 0.52, 0.22);
    let orange_seam = Pbr::plastic([0.88, 0.28, 0.06], 0.38, 0.35);
    {
        let (dx, dy, yaw) = (-18.0, -132.0, 14.0);
        let z_shift = 72.0; // foot h=14, orange seam 16..18.6, unified PA12 collar 18.4..98, chin Z=80
        let shell = read_binary_stl("/tmp/skul-opt03-cad/skul3-shell.stl");
        let occ = read_binary_stl("/tmp/skul-opt03-cad/skul3-occipital-cap.stl");
        let mut combined_shell = shell.clone();
        combined_shell.extend_from_slice(&occ);
        let floor_cap = cap_cut_plane(&combined_shell, |p| p[2] + 0.404026 * p[0] - 15.353, [4.0, 0.0]);
        push_obj(&mut objects, xform_mesh(&shell, yaw, [dx, dy, z_shift]), shell_mat.clone());
        push_obj(&mut objects, xform_mesh(&occ, yaw, [dx, dy, z_shift]), shell_mat.clone());
        push_obj(&mut objects, xform_mesh(&floor_cap, yaw, [dx, dy, z_shift]), shell_mat.clone());

        // Glossy optical eye lenses tucked cleanly behind the Option 02 eye bores
        let mut lenses = sphere_mesh([38.2, -21.2, 88.0], 5.6, 20, 14);
        lenses.extend(sphere_mesh([38.2, 21.2, 88.0], 5.6, 20, 14));
        push_obj(&mut objects, xform_mesh(&lenses, yaw, [dx, dy, z_shift]), lens_mat.clone());

        // Weighted ceramic desk foot (Ø150x14, rear USB-C cutout)
        let foot = xform_mesh(&read_binary_stl("/tmp/desk_neck_tm-foot.stl"), 0.0, [4.0, 0.0, 0.0]);
        push_obj(&mut objects, xform_mesh(&foot, yaw, [dx, dy, 0.0]), shell_mat.clone());

        // Unified skul concave-flared PA12 graphite neck collar (Ø64 -> Ø59.6 -> Ø64) + orange chuk seam ring
        let collar = unified_collar_mesh(4.0, 0.0, 18.4, 98.0, 32.0, 2.2, 25, 72);
        push_obj_smooth(&mut objects, xform_mesh(&collar, yaw, [dx, dy, 0.0]), pa12_collar.clone(), 60.0);
        let seam = cyl_z_mesh(4.0, 0.0, 32.8, 16.0, 18.6, 72);
        push_obj(&mut objects, xform_mesh(&seam, yaw, [dx, dy, 0.0]), orange_seam.clone());

        // Dark silicone grip ring at Z=0..1.2 + collar plinth seat + recessed USB-C opening
        let mut dark = cyl_z_mesh(4.0, 0.0, 73.5, 0.0, 1.25, 56);
        dark.extend(frustum_z_mesh(4.0, 0.0, 36.5, 32.6, 13.8, 16.1, 72));
        dark.extend(box_mesh([-71.1, -4.4, 5.2], [-66.0, 4.4, 8.6])); // dark USB-C cavity
        push_obj(&mut objects, xform_mesh(&dark, yaw, [dx, dy, 0.0]), rs00_mat.clone());
        // Thin brushed-metal USB-C bezel lip + center contact tongue recessed inside the dark cavity
        let mut usbc_metal = box_mesh([-71.0, -4.8, 4.7], [-69.5, 4.8, 5.2]); // bottom lip
        usbc_metal.extend(box_mesh([-71.0, -4.8, 8.6], [-69.5, 4.8, 9.1]));  // top lip
        usbc_metal.extend(box_mesh([-71.0, -4.8, 4.7], [-69.5, -4.3, 9.1])); // left lip
        usbc_metal.extend(box_mesh([-71.0, 4.3, 4.7], [-69.5, 4.8, 9.1]));   // right lip
        usbc_metal.extend(box_mesh([-71.2, -3.2, 6.65], [-68.0, 3.2, 7.15])); // center tongue
        push_obj(&mut objects, xform_mesh(&usbc_metal, yaw, [dx, dy, 0.0]), alu_mat.clone());
    }

    // ---------- Right: Full-Size Skul v3 (1.45x) ----------
    {
        let (dx, dy, yaw) = (-48.0, 118.0, -13.0);
        let z_shift = 82.0; // foot h=16, orange seam 18.5..21.7, unified PA12 collar 21.5..114, chin Z=93.6
        let shell = read_binary_stl("/tmp/skul-full-cad/skul3-full-shell.stl");
        let occ = read_binary_stl("/tmp/skul-full-cad/skul3-full-occipital-cap.stl");
        let mut combined_shell = shell.clone();
        combined_shell.extend_from_slice(&occ);
        let floor_cap = cap_cut_plane(&combined_shell, |p| p[2] + 0.404026 * (p[0] - 4.0) - 20.0, [4.0, 0.0]);
        push_obj(&mut objects, xform_mesh(&shell, yaw, [dx, dy, z_shift]), shell_mat.clone());
        push_obj(&mut objects, xform_mesh(&occ, yaw, [dx, dy, z_shift]), shell_mat.clone());
        push_obj(&mut objects, xform_mesh(&floor_cap, yaw, [dx, dy, z_shift]), shell_mat.clone());

        // Glossy optical eye lenses behind the 64 mm IPD Option 02 eye bores
        let mut lenses = sphere_mesh([54.5, -31.0, 127.6], 7.4, 20, 14);
        lenses.extend(sphere_mesh([54.5, 31.0, 127.6], 7.4, 20, 14));
        push_obj(&mut objects, xform_mesh(&lenses, yaw, [dx, dy, z_shift]), lens_mat.clone());

        // Weighted ceramic desk foot (Ø200x16, rear USB-C cutout)
        let foot = xform_mesh(&read_binary_stl("/tmp/full_neck_tm-foot.stl"), 0.0, [4.0, 0.0, 0.0]);
        push_obj(&mut objects, xform_mesh(&foot, yaw, [dx, dy, 0.0]), shell_mat.clone());

        // Unified skul concave-flared PA12 graphite neck collar (Ø92 -> Ø86 -> Ø92) + orange chuk seam ring
        let collar = unified_collar_mesh(4.0, 0.0, 21.5, 114.0, 46.0, 3.0, 25, 72);
        push_obj_smooth(&mut objects, xform_mesh(&collar, yaw, [dx, dy, 0.0]), pa12_collar.clone(), 60.0);
        let seam = cyl_z_mesh(4.0, 0.0, 47.0, 18.5, 21.7, 72);
        push_obj(&mut objects, xform_mesh(&seam, yaw, [dx, dy, 0.0]), orange_seam.clone());

        // Dark silicone grip ring at Z=0..1.2 + collar plinth seat + recessed USB-C opening
        let mut dark = cyl_z_mesh(4.0, 0.0, 98.5, 0.0, 1.25, 64);
        dark.extend(frustum_z_mesh(4.0, 0.0, 52.0, 46.8, 15.8, 18.6, 72));
        dark.extend(box_mesh([-96.1, -4.4, 6.2], [-91.0, 4.4, 9.6])); // dark USB-C cavity
        push_obj(&mut objects, xform_mesh(&dark, yaw, [dx, dy, 0.0]), rs00_mat.clone());
        // Thin brushed-metal USB-C bezel lip + center contact tongue recessed inside the dark cavity
        let mut usbc_metal = box_mesh([-96.0, -4.8, 5.7], [-94.5, 4.8, 6.2]); // bottom lip
        usbc_metal.extend(box_mesh([-96.0, -4.8, 9.6], [-94.5, 4.8, 10.1]));  // top lip
        usbc_metal.extend(box_mesh([-96.0, -4.8, 5.7], [-94.5, -4.3, 10.1])); // left lip
        usbc_metal.extend(box_mesh([-96.0, 4.3, 5.7], [-94.5, 4.8, 10.1]));   // right lip
        usbc_metal.extend(box_mesh([-96.2, -3.2, 7.65], [-93.0, 3.2, 8.15])); // center tongue
        push_obj(&mut objects, xform_mesh(&usbc_metal, yaw, [dx, dy, 0.0]), alu_mat.clone());
    }

    // ---------- Foreground: Cavendish Banana (185 mm arc, Ø36 mm) ----------
    {
        let (peel, stem, tip) = build_banana([112.0, -8.0], -10.0);
        push_obj_smooth(&mut objects, peel, Pbr::plastic([0.82, 0.59, 0.055], 0.34, 0.14), 65.0);
        push_obj_smooth(&mut objects, stem, Pbr::plastic([0.22, 0.20, 0.075], 0.72, 0.02), 65.0);
        push_obj_smooth(&mut objects, tip,  Pbr::plastic([0.045, 0.032, 0.022], 0.80, 0.0), 65.0);
    }

    // ---------- Studio Softbox Lighting ----------
    let area_rect = |center: Point3, aim: Point3, hw: f64, hh: f64, emission: [f32; 3]| -> AreaLight {
        let n = (aim - center).normalize();
        let up = if n.z.abs() < 0.95 { Vec3::new(0., 0., 1.) } else { Vec3::new(1., 0., 0.) };
        let u = up.cross(n).normalize() * hw;
        let v = n.cross(u).normalize() * hh;
        // Ensure u.cross(v) points along n (towards `aim`)
        let (u, v) = if u.cross(v).dot(n) > 0.0 { (u, v) } else { (-u, v) };
        AreaLight { center, u, v, emission }
    };
    let target = Point3::new(0.0, -6.0, 122.0);
    let lights = if rear_view {
        vec![
            area_rect(Point3::new(-380.0, -320.0, 380.0), target, 140.0, 110.0, [16.0, 14.8, 13.0]),
            area_rect(Point3::new(-340.0, 340.0, 220.0), target, 120.0, 90.0, [4.6, 5.0, 5.8]),
            area_rect(Point3::new(180.0, 0.0, 480.0), target, 180.0, 70.0, [8.0, 8.2, 8.8]),
        ]
    } else {
        vec![
            // Warm natural window softbox (front-right-above)
            area_rect(Point3::new(360.0, 340.0, 440.0), target, 140.0, 110.0, [16.0, 14.8, 13.0]),
            // Cool soft fill panel (front-left)
            area_rect(Point3::new(300.0, -390.0, 260.0), target, 120.0, 90.0, [3.6, 4.2, 5.2]),
            // Subtle top-back rim light to carve the skull silhouettes from the studio wall
            area_rect(Point3::new(-200.0, 30.0, 500.0), target, 180.0, 70.0, [8.0, 8.2, 8.8]),
        ]
    };

    let scene = Scene {
        objects,
        lights,
        env: Environment::image(studio_env_map()),
        sun: None,
        ground: None,
        splats: None,
    };

    // 55 mm portrait-lens perspective camera with breathing room under the banana and above the full-size crown
    let cam = if rear_view {
        Camera::look_at(
            Point3::new(-800.0, -140.0, 225.0),
            Point3::new(-30.0, 0.0, 128.0),
            Vec3::new(0.0, 0.0, 1.0),
            33.0,
        )
    } else {
        Camera::look_at(
            Point3::new(820.0, -46.0, 265.0),
            Point3::new(-10.0, -4.0, 134.0),
            Vec3::new(0.0, 0.0, 1.0),
            31.5,
        )
    };

    let film = render(
        &scene,
        &cam,
        w,
        h,
        &PathTraceOptions {
            spp,
            max_depth: 5,
            ..Default::default()
        },
    );

    let rgba = film.to_srgb8(0.95, true);
    fs::write("skul3-desk-photoreal.rgba", rgba).unwrap();
    eprintln!("rendered {w}x{h} @ {spp} spp -> skul3-desk-photoreal.rgba");
}
