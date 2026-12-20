// 4-way flush mouth & ear industrial-design brainstorm on Full-Size Skul v3 (1.45x, Ø78 mm unified PA12 collar)
// All 4 heads angled at front-3/4 (~30 deg) so eyes, mouth, and lateral temple ears are visible together:
//   01. Halftone Dot Gradient   (Braun / Rams tapered elliptical dot field + circular temple dot cluster)
//   02. Waveform Micro-Slits    (Graduated vertical hairline acoustic slits for mouth & temple ears)
//   03. PA12 Ear Coin + Slot    (Flush Ø28 mm PA12 ear medallion w/ orange accent + clean horizontal hairline mouth)
//   04. Curved Contour Pinholes (Minimalist jaw-curved micro-dot arc + subtle cheek-ridge ear arc)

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

// Project a point along local ray from interior origin to outer skin -> (surface_pt, outward_normal)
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

// Project (du, dv) in local (p0, u, v, n) frame directly onto the exact curved outer skin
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

// Flush surface-conforming circular dot / acoustic pinhole (sits 0.18 mm proud so it renders crisply on flush skin)
fn flush_dot(skin: &Mesh, p0: P, u: P, v: P, n: P, du: f64, dv: f64, rad: f64, proud: f64) -> Mesh {
    let (sp, sn) = project_to_skin(skin, p0, u, v, n, du, dv);
    let tu = unit(cross(v, sn));
    let tv = unit(cross(sn, tu));
    let ns = 14usize;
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

// Flush surface-conforming capsule/slit (along direction `dir_uv` of half-length `hl`, half-width `hw`)
fn flush_slit(skin: &Mesh, p0: P, u: P, v: P, n: P, du: f64, dv: f64, hl_u: f64, hl_v: f64, rad: f64) -> Mesh {
    // Sample 7 overlapping dots along the slit spine so it curves perfectly with the skull skin!
    let steps = 9usize;
    let mut out = Vec::new();
    for k in 0..steps {
        let t = -1.0 + 2.0 * (k as f64) / ((steps - 1) as f64);
        out.extend(flush_dot(skin, p0, u, v, n, du + t * hl_u, dv + t * hl_v, rad, 0.16));
    }
    out
}

// Flush surface-conforming circular medallion disc + thin rim ring (for Option 03 ear coin)
fn flush_coin(skin: &Mesh, p0: P, u: P, v: P, n: P, r_disc: f64, r_ring: f64) -> (Mesh, Mesh) {
    let mut disc = Vec::new();
    let mut ring = Vec::new();
    let ns = 48usize;
    let (sc, sn) = project_to_skin(skin, p0, u, v, n, 0.0, 0.0);
    let c_top = add(sc, scale(sn, 0.35));
    let mut pts_in = Vec::with_capacity(ns);
    let mut pts_out = Vec::with_capacity(ns);
    let mut pts_bot = Vec::with_capacity(ns);
    for i in 0..ns {
        let a = 2.0 * PI * (i as f64) / (ns as f64);
        let (p_in, n_in) = project_to_skin(skin, p0, u, v, n, r_disc * a.cos(), r_disc * a.sin());
        let (p_out, n_out) = project_to_skin(skin, p0, u, v, n, r_ring * a.cos(), r_ring * a.sin());
        pts_in.push(add(p_in, scale(n_in, 0.35)));
        pts_out.push(add(p_out, scale(n_out, 0.25)));
        pts_bot.push(add(p_out, scale(n_out, -0.8)));
    }
    for i in 0..ns {
        let j = (i + 1) % ns;
        disc.push([c_top, pts_in[i], pts_in[j]]);
        ring.push([pts_in[i], pts_out[i], pts_out[j]]);
        ring.push([pts_in[i], pts_out[j], pts_in[j]]);
        ring.push([pts_out[i], pts_bot[i], pts_bot[j]]);
        ring.push([pts_out[i], pts_bot[j], pts_out[j]]);
    }
    (disc, ring)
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

// Clip circular eye holes & add Option 02 bevels cleanly
fn build_head_with_eyes(skin_orig: &Mesh) -> (Mesh, Mesh) {
    let mut skin = skin_orig.clone();
    let mut lenses = Vec::new();
    for sy in [-1.0_f64, 1.0] {
        let (p0, n) = sample_surface(skin_orig, [4.0, sy * 32.0, 127.6], [1.0, sy * 0.20, 0.0]);
        let u = unit(cross([0.0, 0.0, 1.0], n));
        let v = unit(cross(n, u));
        // Simple clean circular hole + chamfered ring (Option 02)
        let r_out = 12.2;
        let r_in = 9.0;
        let mut kept = Vec::with_capacity(skin.len());
        for &tri in &skin {
            let c = scale(add(add(tri[0], tri[1]), tri[2]), 1.0 / 3.0);
            if dot(sub(c, p0), n) < -18.0 { kept.push(tri); continue; }
            let dist = |q: P| { let d = sub(q, p0); dot(d, u).hypot(dot(d, v)) - r_out };
            let (d0, d1, d2) = (dist(tri[0]), dist(tri[1]), dist(tri[2]));
            if d0 > 0.0 && d1 > 0.0 && d2 > 0.0 { kept.push(tri); continue; }
            if d0 < 0.0 && d1 < 0.0 && d2 < 0.0 { continue; }
            let mut st = vec![(tri, 0u8)];
            while let Some((t, lvl)) = st.pop() {
                let (s0, s1, s2) = (dist(t[0]), dist(t[1]), dist(t[2]));
                if s0 >= 0.0 && s1 >= 0.0 && s2 >= 0.0 { kept.push(t); }
                else if s0 < 0.0 && s1 < 0.0 && s2 < 0.0 {}
                else if lvl >= 4 {
                    let tc = scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0);
                    if dist(tc) >= 0.0 { kept.push(t); }
                } else {
                    let m01 = scale(add(t[0], t[1]), 0.5);
                    let m12 = scale(add(t[1], t[2]), 0.5);
                    let m20 = scale(add(t[2], t[0]), 0.5);
                    st.push(([t[0], m01, m20], lvl + 1));
                    st.push(([m01, t[1], m12], lvl + 1));
                    st.push(([m20, m12, t[2]], lvl + 1));
                    st.push(([m01, m12, m20], lvl + 1));
                }
            }
        }
        skin = kept;
        // Build conforming Option 02 bevel
        let segs = 40usize;
        let stations = [(r_out, 0.0), (r_out - 0.8, -1.2), (r_in, -4.0)];
        let mut rings = Vec::new();
        for &(rad, dn) in &stations {
            let mut rg = Vec::with_capacity(segs);
            for i in 0..segs {
                let a = 2.0 * PI * (i as f64) / (segs as f64);
                let (sp, _) = project_to_skin(skin_orig, p0, u, v, n, rad * a.cos(), rad * a.sin());
                rg.push(add(sp, scale(n, dn)));
            }
            rings.push(rg);
        }
        for k in 0..rings.len() - 1 {
            for i in 0..segs {
                let j = (i + 1) % segs;
                skin.push([rings[k][i], rings[k][j], rings[k + 1][j]]);
                skin.push([rings[k][i], rings[k + 1][j], rings[k + 1][i]]);
            }
        }
        lenses.extend(sphere_mesh(add(p0, scale(n, -5.6)), 7.6, 20, 14));
    }
    (skin, lenses)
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
    let (head_skin, lenses) = build_head_with_eyes(&skin_orig);

    // Local frames for mouth (z=74, y=0) and left ear (facing camera when yawed +32 deg -> -Y side!)
    let (mp0, mn) = sample_surface(&skin_orig, [4.0, 0.0, 74.0], [1.0, 0.0, -0.05]);
    let mu = unit(cross([0.0, 0.0, 1.0], mn));
    let mv = unit(cross(mn, mu));

    let (ep0, en) = sample_surface(&skin_orig, [-4.0, 0.0, 122.0], [0.0, -1.0, 0.0]);
    let ev = unit([0.0, 0.0, 1.0]);
    let eu = unit(cross(ev, en)); // fore-aft tangent
    let ev = unit(cross(en, eu)); // vertical tangent

    let ceramic = Pbr::plastic([0.84, 0.84, 0.82], 0.42, 0.30);
    let pa12 = Pbr::plastic([0.071, 0.071, 0.075], 0.52, 0.22);
    let dark_hole = Pbr::plastic([0.04, 0.042, 0.046], 0.72, 0.08);
    let orange = Pbr::plastic([0.88, 0.28, 0.06], 0.38, 0.35);
    let plinth = Pbr::plastic([0.11, 0.115, 0.125], 0.60, 0.14);
    let lens_mat = Pbr::plastic([0.015, 0.018, 0.022], 0.04, 0.95);
    let floor_mat = Pbr::plastic([0.17, 0.175, 0.185], 0.78, 0.08);
    let wall_mat = Pbr::plastic([0.20, 0.205, 0.22], 0.88, 0.04);

    let collar = collar_mesh(4.0, 0.0, -27.0, 34.0, 39.0, 3.0, 24, 64);
    let seam = cyl_z(4.0, 0.0, 39.8, 39.8, -29.0, -25.8, 64);
    let base = cyl_z(4.0, 0.0, 48.0, 39.6, -38.0, -29.0, 64);

    let mut objects = Vec::new();
    let ys = [-360.0, -120.0, 120.0, 360.0];
    let yaw = 30.0; // Front-3/4 angle so mouth + left temple ear are BOTH clearly visible!

    for (idx, &dy) in ys.iter().enumerate() {
        let sh = [0.0, dy, 0.0];
        push_obj(&mut objects, xform(&head_skin, yaw, sh), ceramic.clone());
        push_obj(&mut objects, xform(&lenses, yaw, sh), lens_mat.clone());
        push_obj(&mut objects, xform(&collar, yaw, sh), pa12.clone());
        push_obj(&mut objects, xform(&seam, yaw, sh), orange.clone());
        push_obj(&mut objects, xform(&base, yaw, sh), plinth.clone());

        let mut marks = Vec::new();
        let mut orange_acc = Vec::new();

        match idx {
            0 => {
                // 01. Halftone Dot Gradient (Braun / Rams)
                for row in -2i32..=2 {
                    for col in -5i32..=5 {
                        let du = col as f64 * 3.8 + if row.abs() % 2 == 1 { 1.9 } else { 0.0 };
                        let dv = row as f64 * 3.2;
                        let e = (du / 21.0).hypot(dv / 7.5);
                        if e < 1.0 {
                            let rad = 1.25 * (1.0 - 0.55 * e * e);
                            marks.extend(flush_dot(&skin_orig, mp0, mu, mv, mn, du, dv, rad, 0.16));
                        }
                    }
                }
                // Ear: radial halftone dot cluster (R=13 mm)
                for row in -3i32..=3 {
                    for col in -3i32..=3 {
                        let du = col as f64 * 3.8 + if row.abs() % 2 == 1 { 1.9 } else { 0.0 };
                        let dv = row as f64 * 3.4;
                        let e = du.hypot(dv) / 13.0;
                        if e < 1.0 {
                            let rad = 1.25 * (1.0 - 0.55 * e * e);
                            marks.extend(flush_dot(&skin_orig, ep0, eu, ev, en, du, dv, rad, 0.16));
                        }
                    }
                }
            }
            1 => {
                // 02. Waveform Vertical Micro-Slits (HomePod / Teenage Engineering)
                for col in -4i32..=4 {
                    let du = col as f64 * 4.4;
                    let frac = 1.0 - (col.abs() as f64 / 4.8).powi(2);
                    let hl = 5.2 * frac.max(0.25);
                    marks.extend(flush_slit(&skin_orig, mp0, mu, mv, mn, du, 0.0, 0.0, hl, 0.85));
                }
                // Ear: 5 graduated vertical hairline slits
                for col in -2i32..=2 {
                    let du = col as f64 * 4.2;
                    let frac = 1.0 - (col.abs() as f64 / 2.6).powi(2);
                    let hl = 10.5 * frac.max(0.35);
                    marks.extend(flush_slit(&skin_orig, ep0, eu, ev, en, du, 0.0, 0.0, hl, 0.85));
                }
            }
            2 => {
                // 03. Flush PA12 Ear Coin (w/ subtle orange ring) + Single Horizontal Hairline Mouth Slot
                marks.extend(flush_slit(&skin_orig, mp0, mu, mv, mn, 0.0, 0.0, 14.5, 0.0, 1.35));
                let (disc, ring) = flush_coin(&skin_orig, ep0, eu, ev, en, 13.0, 14.2);
                push_obj(&mut objects, xform(&disc, yaw, sh), pa12.clone());
                orange_acc.extend(ring);
            }
            _ => {
                // 04. Curved Contour Pinholes (Minimalist jaw-curve smile arc + subtle cheek-ridge ear arc)
                for k in -5i32..=5 {
                    let t = k as f64 / 5.0;
                    let du = t * 18.0;
                    let dv = 2.8 * (t * t - 0.35); // gentle upward-curving smile arc!
                    let rad = 0.85 * (1.0 - 0.35 * t * t);
                    marks.extend(flush_dot(&skin_orig, mp0, mu, mv, mn, du, dv, rad, 0.14));
                }
                // Ear: subtle vertical curved arc of 7 micro-pinholes
                for k in -3i32..=3 {
                    let t = k as f64 / 3.0;
                    let dv = t * 13.0;
                    let du = -2.5 * (t * t);
                    let rad = 0.85 * (1.0 - 0.30 * t * t);
                    marks.extend(flush_dot(&skin_orig, ep0, eu, ev, en, du, dv, rad, 0.14));
                }
            }
        }
        push_obj(&mut objects, xform(&marks, yaw, sh), dark_hole.clone());
        if !orange_acc.is_empty() {
            push_obj(&mut objects, xform(&orange_acc, yaw, sh), orange.clone());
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
        area_rect(Point3::new(650.0, -450.0, 520.0), target, 280.0, 150.0, [11.5, 11.0, 10.2]),
        area_rect(Point3::new(600.0, 500.0, 360.0), target, 280.0, 140.0, [4.5, 4.9, 5.5]),
        area_rect(Point3::new(-180.0, 0.0, 650.0), target, 420.0, 120.0, [8.5, 8.8, 9.4]),
    ];

    let scene = Scene { objects, lights, env: Environment::image(studio_env_map()), sun: None, ground: None, splats: None };
    let cam = Camera::look_at(Point3::new(1240.0, 0.0, 155.0), Point3::new(0.0, 0.0, 102.0), Vec3::new(0.0, 0.0, 1.0), 25.0);
    let film = render(&scene, &cam, 1600, 620, &PathTraceOptions { spp: 96, max_depth: 5, ..Default::default() });
    fs::write("skul3-mouth-ear-brainstorm.rgba", film.to_srgb8(0.98, true)).unwrap();
    eprintln!("rendered 4-way mouth/ear brainstorm");
}
