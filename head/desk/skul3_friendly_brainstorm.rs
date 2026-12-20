// 4-way "Uncanny-Valley Cure" brainstorm on Full-Size Skul v3 (true 64 mm IPD, halftone ears, Ø78 mm PA12 collar)
//   01. Calm Sculpted   (relaxed hooded oval eyes, softer unified brow + nose, flatter calm acoustic mouth)
//   02. Minimal Iconic  (friendly oversized dark pill eyes, clean single brow shelf, subtle mouth line — no literal nose)
//   03. Smoked Visor    (flush smoked-glass horizontal eye visor under brow ridge + subtle nose + gentle smile grille)
//   04. Orbital Mask    (recessed satin-graphite eye band framing 64 mm lenses + sculpted brow & nose + calm mouth)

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
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: P) -> f64 { dot(a, a).sqrt() }
fn unit(a: P) -> P { let l = norm(a).max(1e-12); scale(a, 1.0 / l) }
fn rot_z(p: P, ang: f64) -> P {
    let (c, s) = (ang.cos(), ang.sin());
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]]
}
fn xform(m: &Mesh, yaw_deg: f64, shift: P) -> Mesh {
    let a = yaw_deg.to_radians();
    m.iter().map(|&[p0, p1, p2]| [add(rot_z(p0, a), shift), add(rot_z(p1, a), shift), add(rot_z(p2, a), shift)]).collect()
}

fn parse_loft(path: &str) -> Vec<Vec<P>> {
    let s = fs::read_to_string(path).unwrap();
    let mut rings = Vec::new();
    let mut i = 0;
    while let Some(pos) = s[i..].find("[sketch 0 0 ") {
        let start = i + pos + 12;
        let z_end = s[start..].find(' ').unwrap() + start;
        let z: f64 = s[start..z_end].parse().unwrap();
        let ps = s[z_end..].find("[polygon #[").unwrap() + z_end + 11;
        let pe = s[ps..].find("]]").unwrap() + ps;
        let nums: Vec<f64> = s[ps..pe].split_whitespace().map(|t| t.parse().unwrap()).collect();
        let mut ring = Vec::with_capacity(nums.len() / 2);
        for c in nums.chunks_exact(2) { ring.push([c[0], c[1], z]); }
        rings.push(ring);
        i = pe;
    }
    rings
}

fn build_skin(rings: &[Vec<P>]) -> Mesh {
    let mut m = Vec::new();
    let n = rings[0].len();
    for pair in rings.windows(2) {
        for i in 0..n {
            let j = (i + 1) % n;
            m.push([pair[0][i], pair[0][j], pair[1][j]]);
            m.push([pair[0][i], pair[1][j], pair[1][i]]);
        }
    }
    let top = rings.last().unwrap();
    let mut c = [0.0; 3];
    for p in top { c = add(c, *p); }
    c = scale(c, 1.0 / top.len() as f64);
    for i in 0..n { m.push([c, top[i], top[(i + 1) % n]]); }
    m
}

fn refine_face_zone(m: &Mesh, levels: u8) -> Mesh {
    let mut cur = m.clone();
    for _ in 0..levels {
        let mut next = Vec::with_capacity(cur.len());
        for &t in &cur {
            let c = scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0);
            if c[0] > 28.0 && c[1].abs() < 68.0 && c[2] > 84.0 && c[2] < 170.0 {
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

fn displace_face(m: &Mesh, mode: usize) -> Mesh {
    let bump = |p: P| -> P {
        if p[0] < 24.0 { return p; }
        let y = p[1];
        let z = p[2];
        let rxy = (p[0] - 4.0).hypot(y).max(1.0);
        let dir_x = (p[0] - 4.0) / rxy;
        let dir_y = y / rxy;
        let front_fade = ((p[0] - 24.0) / 18.0).clamp(0.0, 1.0);

        let (dx_nose, dr_brow) = match mode {
            0 => {
                // 01. Calm Sculpted: gentler nose (+4.0 mm) + soft unified architectural brow (no doll eyebrows)
                let nose = if p[0] > 40.0 {
                    let wz = if z >= 102.0 { (-((z - 102.0) / 16.0).powi(2)).exp() }
                             else { (-((z - 102.0) / 5.5).powi(2)).exp() };
                    let wy = (-(y / 6.5).powi(2)).exp();
                    4.0 * wz * wy
                } else { 0.0 };
                let dz = z - 144.5;
                let step = 0.5 + 0.5 * (dz / 3.2).tanh();
                let upper = if dz > 0.0 { (-(dz / 18.0).powi(2)).exp() } else { 1.0 };
                let brow = 3.2 * step * upper * (-(y / 58.0).powi(4)).exp() * front_fade;
                (nose, brow)
            }
            1 => {
                // 02. Minimal Iconic: no literal nose, just one super clean subtle forehead brow step
                let dz = z - 146.0;
                let step = 0.5 + 0.5 * (dz / 3.0).tanh();
                let upper = if dz > 0.0 { (-(dz / 18.0).powi(2)).exp() } else { 1.0 };
                let brow = 2.8 * step * upper * (-(y / 58.0).powi(4)).exp() * front_fade;
                (0.0, brow)
            }
            2 => {
                // 03. Smoked Visor: crisp brow overhang above visor + subtle soft ceramic nose below
                let nose = if p[0] > 40.0 {
                    let wz = if z >= 99.0 { (-((z - 99.0) / 11.0).powi(2)).exp() }
                             else { (-((z - 99.0) / 4.8).powi(2)).exp() };
                    let wy = (-(y / 6.0).powi(2)).exp();
                    3.8 * wz * wy
                } else { 0.0 };
                let dz = z - 145.0;
                let step = 0.5 + 0.5 * (dz / 2.2).tanh();
                let upper = if dz > 0.0 { (-(dz / 18.0).powi(2)).exp() } else { 1.0 };
                let brow = 3.8 * step * upper * (-(y / 62.0).powi(4)).exp() * front_fade;
                (nose, brow)
            }
            _ => {
                // 04. Orbital Mask: sculpted brow hood + soft ceramic nose below dark orbital mask
                let nose = if p[0] > 40.0 {
                    let wz = if z >= 99.0 { (-((z - 99.0) / 11.5).powi(2)).exp() }
                             else { (-((z - 99.0) / 4.8).powi(2)).exp() };
                    let wy = (-(y / 6.2).powi(2)).exp();
                    4.5 * wz * wy
                } else { 0.0 };
                let dz = z - 145.5;
                let step = 0.5 + 0.5 * (dz / 2.5).tanh();
                let upper = if dz > 0.0 { (-(dz / 18.0).powi(2)).exp() } else { 1.0 };
                let brow = 3.6 * step * upper * (-(y / 60.0).powi(4)).exp() * front_fade;
                (nose, brow)
            }
        };

        [p[0] + dx_nose + dr_brow * dir_x, p[1] + dr_brow * dir_y, p[2]]
    };
    m.iter().map(|&[a, b, c]| [bump(a), bump(b), bump(c)]).collect()
}

fn ray_tri(ro: P, rd: P, t: Tri) -> Option<f64> {
    let e1 = sub(t[1], t[0]);
    let e2 = sub(t[2], t[0]);
    let h = cross(rd, e2);
    let a = dot(e1, h);
    if a.abs() < 1e-10 { return None; }
    let f = 1.0 / a;
    let s = sub(ro, t[0]);
    let u = f * dot(s, h);
    if !(0.0..=1.0).contains(&u) { return None; }
    let q = cross(s, e1);
    let v = f * dot(rd, q);
    if v < 0.0 || u + v > 1.0 { return None; }
    let dist = f * dot(e2, q);
    if dist > 1e-6 { Some(dist) } else { None }
}

fn sample_surface(skin: &Mesh, origin: P, dir: P) -> (P, P) {
    let rd = unit(dir);
    let mut best_t = -1.0_f64;
    let mut best_n = rd;
    for &tri in skin {
        if let Some(t) = ray_tri(origin, rd, tri) {
            if t > best_t {
                best_t = t;
                let mut n = unit(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
                if dot(n, rd) < 0.0 { n = scale(n, -1.0); }
                best_n = n;
            }
        }
    }
    (add(origin, scale(rd, best_t)), best_n)
}

fn project_to_skin(skin: &Mesh, p0: P, u: P, v: P, n: P, du: f64, dv: f64) -> (P, P) {
    let base = add(p0, add(scale(u, du), scale(v, dv)));
    let ro = add(base, scale(n, 30.0));
    let rd = scale(n, -1.0);
    let mut best = 1e9_f64;
    let mut best_n = n;
    for &tri in skin {
        if let Some(t) = ray_tri(ro, rd, tri) {
            if t < best {
                best = t;
                let mut tn = unit(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
                if dot(tn, n) < 0.0 { tn = scale(tn, -1.0); }
                best_n = tn;
            }
        }
    }
    if best < 1e8 { (add(ro, scale(rd, best)), best_n) } else { (base, n) }
}

fn flush_dot(skin: &Mesh, p0: P, u: P, v: P, n: P, du: f64, dv: f64, rad: f64, proud: f64) -> Mesh {
    let (sp, sn) = project_to_skin(skin, p0, u, v, n, du, dv);
    let tu = unit(cross(v, sn));
    let tv = unit(cross(sn, tu));
    let ns = 16usize;
    let c_top = add(sp, scale(sn, proud));
    let c_bot = add(sp, scale(sn, -1.0));
    let mut out = Vec::new();
    for i in 0..ns {
        let a0 = 2.0 * PI * (i as f64) / (ns as f64);
        let a1 = 2.0 * PI * ((i + 1) as f64) / (ns as f64);
        let o0 = add(scale(tu, rad * a0.cos()), scale(tv, rad * a0.sin()));
        let o1 = add(scale(tu, rad * a1.cos()), scale(tv, rad * a1.sin()));
        let t0 = add(c_top, o0); let t1 = add(c_top, o1);
        let b0 = add(c_bot, o0); let b1 = add(c_bot, o1);
        out.push([c_top, t0, t1]);
        out.push([t0, b0, b1]); out.push([t0, b1, t1]);
    }
    out
}

// Build a curved, flush-mounted stadium/pill patch conforming directly to the skull surface
fn surface_stadium_patch(skin: &Mesh, y_half: f64, z_c: f64, z_half: f64, proud: f64, nu: usize, nv: usize) -> Mesh {
    let mut grid = vec![vec![[0.0; 3]; nu + 1]; nv + 1];
    for iv in 0..=nv {
        let tv = -1.0 + 2.0 * (iv as f64) / (nv as f64);
        let z = z_c + tv * z_half;
        // Rounded stadium ends: narrow y range near top/bottom
        let corner = (1.0 - tv * tv).max(0.0).sqrt();
        let y_max = (y_half - z_half).max(0.0) + z_half * corner;
        for iu in 0..=nu {
            let tu = -1.0 + 2.0 * (iu as f64) / (nu as f64);
            let y = tu * y_max;
            let (sp, sn) = sample_surface(skin, [4.0, y, z], [1.0, y / 120.0, 0.0]);
            grid[iv][iu] = add(sp, scale(sn, proud));
        }
    }
    let mut out = Vec::new();
    for iv in 0..nv {
        for iu in 0..nu {
            let (a, b, c, d) = (grid[iv][iu], grid[iv][iu + 1], grid[iv + 1][iu + 1], grid[iv + 1][iu]);
            out.push([a, b, c]);
            out.push([a, c, d]);
        }
    }
    out
}

// Build a single flush curved oval/pill eye lens at y_c, z_c
fn surface_eye_pill(skin: &Mesh, y_c: f64, z_c: f64, rx: f64, rz: f64, hood_top: f64, proud: f64) -> Mesh {
    let (p0, n) = sample_surface(skin, [4.0, y_c, z_c], [1.0, 0.0, 0.0]);
    let u = unit(cross([0.0, 0.0, 1.0], n));
    let v = unit(cross(n, u));
    let nr = 10usize;
    let nt = 36usize;
    let mut rings = Vec::new();
    for ir in 0..=nr {
        let f = (ir as f64) / (nr as f64);
        let dome = proud * (1.0 - f * f).max(0.0).sqrt();
        let mut ring = Vec::with_capacity(nt);
        for it in 0..nt {
            let a = 2.0 * PI * (it as f64) / (nt as f64);
            let du = f * rx * a.cos();
            let mut dv = f * rz * a.sin();
            // Optional calm relaxed upper eyelid hooding (flattens upper curve gently)
            if dv > 0.0 && hood_top > 0.0 {
                dv *= 1.0 - hood_top;
            }
            let (sp, sn) = project_to_skin(skin, p0, u, v, n, du, dv);
            ring.push(add(sp, scale(sn, dome + 0.35)));
        }
        rings.push(ring);
    }
    let mut out = Vec::new();
    for ir in 0..nr {
        for it in 0..nt {
            let itn = (it + 1) % nt;
            out.push([rings[ir][it], rings[ir][itn], rings[ir + 1][itn]]);
            out.push([rings[ir][it], rings[ir + 1][itn], rings[ir + 1][it]]);
        }
    }
    out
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

fn main() {
    let rings = parse_loft("/home/cam/code/workers/skul/head/desk/skul3_full_loft.loon");
    let skin_orig = build_skin(&rings);
    let skin_ref = refine_face_zone(&skin_orig, 2);

    // Locked halftone ears (shared across all 4)
    let mut ears = Vec::new();
    for sy in [-1.0_f64, 1.0] {
        let (ep0, en) = sample_surface(&skin_orig, [-4.0, 0.0, 122.0], [0.0, sy, 0.0]);
        let ev = unit([0.0, 0.0, 1.0]);
        let eu = unit(cross(ev, en));
        let ev = unit(cross(en, eu));
        for row in -3i32..=3 {
            for col in -3i32..=3 {
                let du = col as f64 * 4.0 + if row.abs() % 2 == 1 { 2.0 } else { 0.0 };
                let dv = row as f64 * 3.5;
                let e = du.hypot(dv) / 14.0;
                if e < 1.0 {
                    let rad = 1.30 * (1.0 - 0.56 * e * e);
                    ears.extend(flush_dot(&skin_orig, ep0, eu, ev, en, du, dv, rad, 0.16));
                }
            }
        }
    }

    // Two mouth styles: gentle calm horizontal arc vs soft subtle smile
    let make_mouth = |curve: f64, width: f64| -> Mesh {
        let mut m = Vec::new();
        let (mp0, mn) = sample_surface(&skin_orig, [4.0, 0.0, 73.0], [1.0, 0.0, -0.05]);
        let mu = unit(cross([0.0, 0.0, 1.0], mn));
        let mv = unit(cross(mn, mu));
        for k in -4i32..=4 {
            let t = k as f64 / 4.0;
            let du = t * width;
            let dv = curve * (t * t - 0.35);
            let rad = 1.15 * (1.0 - 0.35 * t * t);
            m.extend(flush_dot(&skin_orig, mp0, mu, mv, mn, du, dv, rad, 0.16));
        }
        m
    };
    let mouth_calm = make_mouth(1.6, 17.0);
    let mouth_soft = make_mouth(2.6, 19.0);

    let ceramic = Pbr::plastic([0.84, 0.84, 0.82], 0.42, 0.30);
    let pa12 = Pbr::plastic([0.071, 0.071, 0.075], 0.52, 0.22);
    let dark_hole = Pbr::plastic([0.04, 0.042, 0.046], 0.72, 0.08);
    let orange = Pbr::plastic([0.88, 0.28, 0.06], 0.38, 0.35);
    let plinth = Pbr::plastic([0.11, 0.115, 0.125], 0.60, 0.14);
    let lens_mat = Pbr::plastic([0.015, 0.018, 0.024], 0.04, 0.96);
    let visor_mat = Pbr::plastic([0.012, 0.015, 0.020], 0.06, 0.94);
    let mask_mat = Pbr::plastic([0.065, 0.068, 0.074], 0.48, 0.26);
    let floor_mat = Pbr::plastic([0.17, 0.175, 0.185], 0.78, 0.08);
    let wall_mat = Pbr::plastic([0.20, 0.205, 0.22], 0.88, 0.04);

    let collar = collar_mesh(4.0, 0.0, -27.0, 34.0, 39.0, 3.0, 24, 64);
    let seam = cyl_z(4.0, 0.0, 39.8, 39.8, -29.0, -25.8, 64);
    let base = cyl_z(4.0, 0.0, 48.0, 39.6, -38.0, -29.0, 64);

    let mut objects = Vec::new();
    let ys = [-360.0, -120.0, 120.0, 360.0];
    let yaw = 22.0;

    for (idx, &dy) in ys.iter().enumerate() {
        let sh = [0.0, dy, 0.0];
        let head = displace_face(&skin_ref, idx);
        push_obj(&mut objects, xform(&head, yaw, sh), ceramic.clone());
        push_obj(&mut objects, xform(&ears, yaw, sh), dark_hole.clone());
        push_obj(&mut objects, xform(&collar, yaw, sh), pa12.clone());
        push_obj(&mut objects, xform(&seam, yaw, sh), orange.clone());
        push_obj(&mut objects, xform(&base, yaw, sh), plinth.clone());

        match idx {
            0 => {
                // 01. Calm Sculpted: relaxed hooded oval eyes (not staring round pupils) + calm mouth
                let mut eyes = Vec::new();
                for sy in [-1.0_f64, 1.0] {
                    eyes.extend(surface_eye_pill(&head, sy * 32.0, 127.6, 10.5, 7.6, 0.32, 1.8));
                }
                push_obj(&mut objects, xform(&eyes, yaw, sh), lens_mat.clone());
                push_obj(&mut objects, xform(&mouth_calm, yaw, sh), dark_hole.clone());
            }
            1 => {
                // 02. Minimal Iconic: friendly oversized dark-glass pill eyes (Baymax / Rams) + subtle mouth
                let mut eyes = Vec::new();
                for sy in [-1.0_f64, 1.0] {
                    eyes.extend(surface_eye_pill(&head, sy * 32.0, 127.6, 11.8, 14.0, 0.0, 2.2));
                }
                push_obj(&mut objects, xform(&eyes, yaw, sh), lens_mat.clone());
                push_obj(&mut objects, xform(&mouth_calm, yaw, sh), dark_hole.clone());
            }
            2 => {
                // 03. Smoked Visor: flush curved smoked-glass horizontal eye band under brow shelf + soft nose + gentle smile
                let visor = surface_stadium_patch(&head, 50.0, 127.6, 12.8, 1.2, 40, 14);
                push_obj(&mut objects, xform(&visor, yaw, sh), visor_mat.clone());
                push_obj(&mut objects, xform(&mouth_soft, yaw, sh), dark_hole.clone());
            }
            _ => {
                // 04. Orbital Mask: satin-graphite PA12 eye mask framing glossy 64 mm lenses + sculpted brow & nose
                let mask = surface_stadium_patch(&head, 52.0, 127.6, 14.2, 0.9, 40, 14);
                push_obj(&mut objects, xform(&mask, yaw, sh), mask_mat.clone());
                let mut eyes = Vec::new();
                for sy in [-1.0_f64, 1.0] {
                    eyes.extend(surface_eye_pill(&head, sy * 32.0, 127.6, 9.2, 9.2, 0.0, 2.0));
                }
                push_obj(&mut objects, xform(&eyes, yaw, sh), lens_mat.clone());
                push_obj(&mut objects, xform(&mouth_calm, yaw, sh), dark_hole.clone());
            }
        }
    }

    let fz = -38.0;
    push_obj(&mut objects, vec![
        [[-800.0, -1400.0, fz], [1400.0, -1400.0, fz], [1400.0, 1400.0, fz]],
        [[-800.0, -1400.0, fz], [1400.0, 1400.0, fz], [-800.0, 1400.0, fz]],
    ], floor_mat);
    push_obj(&mut objects, vec![
        [[-340.0, -1400.0, fz], [-340.0, 1400.0, fz], [-340.0, 1400.0, 1000.0]],
        [[-340.0, -1400.0, fz], [-340.0, 1400.0, 1000.0], [-340.0, -1400.0, 1000.0]],
    ], wall_mat);

    let area_rect = |center: Point3, aim: Point3, hw: f64, hh: f64, emission: [f32; 3]| -> AreaLight {
        let n = (aim - center).normalize();
        let up = if n.z.abs() < 0.95 { Vec3::new(0., 0., 1.) } else { Vec3::new(1., 0., 0.) };
        let u = up.cross(n).normalize() * hw;
        let v = n.cross(u).normalize() * hh;
        let (u, v) = if u.cross(v).dot(n) > 0.0 { (u, v) } else { (-u, v) };
        AreaLight { center, u, v, emission }
    };
    let target = Point3::new(0.0, 0.0, 100.0);
    let lights = vec![
        area_rect(Point3::new(420.0, -680.0, 500.0), target, 220.0, 130.0, [13.5, 12.9, 11.8]),
        area_rect(Point3::new(620.0, 560.0, 260.0), target, 260.0, 140.0, [3.2, 3.6, 4.2]),
        area_rect(Point3::new(-180.0, 0.0, 650.0), target, 420.0, 120.0, [8.5, 8.8, 9.4]),
    ];

    let scene = Scene { objects, lights, env: Environment::image(studio_env_map()), sun: None, ground: None, splats: None };
    let cam = Camera::look_at(Point3::new(1240.0, 0.0, 155.0), Point3::new(0.0, 0.0, 102.0), Vec3::new(0.0, 0.0, 1.0), 25.0);
    let film = render(&scene, &cam, 1600, 620, &PathTraceOptions { spp: 96, max_depth: 5, ..Default::default() });
    fs::write("skul3-friendly-brainstorm.rgba", film.to_srgb8(0.98, true)).unwrap();
    eprintln!("rendered 4-way non-creepy brainstorm");
}
