// Full-size Skul v3 (1.45x) recessed mouth & ear bezel study (Option 02 chamfer language)
// Cuts normal-aligned conforming stadium recesses into the curved skull skin for:
//   - Eyes  (existing Option 02 circular chamfered bevels)
//   - Mouth (horizontal stadium chamfered recess + recessed dark acoustic grille)
//   - Ears  (vertical stadium chamfered recesses on both temples + recessed dark mic ports)
// Renders Front | Front-3/4 | Side-3/4 with the Ø78 -> Ø72 -> Ø78 mm mid-slim PA12 collar.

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
        for c in nums.chunks_exact(2) {
            ring.push([c[0], c[1], z]);
        }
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
    // Cap crown cleanly
    let top = rings.last().unwrap();
    let mut c = [0.0; 3];
    for p in top { c = add(c, *p); }
    c = scale(c, 1.0 / top.len() as f64);
    for i in 0..n {
        m.push([c, top[i], top[(i + 1) % n]]);
    }
    m
}

// Ray-triangle intersection (Möller–Trumbore), returns t along ray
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

// Sample exact surface point + outward normal along ray from interior point `origin` along `dir`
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
    assert!(best_t > 0.0, "ray missed skull skin");
    (add(origin, scale(rd, best_t)), best_n)
}

// Stadium (capsule) 2D signed distance: half-segment length `hl` along u, radius `r`
fn stadium_sdf(u: f64, v: f64, hl: f64, r: f64) -> f64 {
    let uc = u.clamp(-hl, hl);
    (u - uc).hypot(v) - r
}

// Sample boundary point of stadium at parameter s in [0, 1)
fn stadium_pt(s: f64, hl: f64, r: f64) -> (f64, f64) {
    let perim = 4.0 * hl + 2.0 * PI * r;
    let d = s * perim;
    let l1 = 2.0 * hl;
    let c1 = PI * r;
    if d < l1 {
        (-hl + d, r)
    } else if d < l1 + c1 {
        let a = PI * 0.5 - (d - l1) / r;
        (hl + r * a.cos(), r * a.sin())
    } else if d < 2.0 * l1 + c1 {
        (hl - (d - l1 - c1), -r)
    } else {
        let a = -PI * 0.5 - (d - 2.0 * l1 - c1) / r;
        (-hl + r * a.cos(), r * a.sin())
    }
}

// Clip triangles outside a stadium in local (u, v, n) frame (only affecting front-facing side where dot(p - p0, n) > -15)
fn clip_stadium_hole(skin: &Mesh, p0: P, u: P, v: P, n: P, hl: f64, r: f64) -> Mesh {
    let mut out = Vec::with_capacity(skin.len());
    for &tri in skin {
        let c = scale(add(add(tri[0], tri[1]), tri[2]), 1.0 / 3.0);
        let rel = sub(c, p0);
        if dot(rel, n) < -20.0 {
            out.push(tri);
            continue;
        }
        // Check if all 3 vertices are well outside
        let sdf = |q: P| {
            let d = sub(q, p0);
            stadium_sdf(dot(d, u), dot(d, v), hl, r)
        };
        let d0 = sdf(tri[0]);
        let d1 = sdf(tri[1]);
        let d2 = sdf(tri[2]);
        if d0 > 0.0 && d1 > 0.0 && d2 > 0.0 {
            out.push(tri);
            continue;
        }
        if d0 < 0.0 && d1 < 0.0 && d2 < 0.0 {
            continue; // fully inside cutout
        }
        // Subdivide boundary triangles 3 levels for crisp stadium edge
        let mut stack = vec![(tri, 0u8)];
        while let Some((t, lvl)) = stack.pop() {
            let s0 = sdf(t[0]);
            let s1 = sdf(t[1]);
            let s2 = sdf(t[2]);
            if s0 >= 0.0 && s1 >= 0.0 && s2 >= 0.0 {
                out.push(t);
            } else if s0 < 0.0 && s1 < 0.0 && s2 < 0.0 {
                // drop
            } else if lvl >= 4 {
                let tc = scale(add(add(t[0], t[1]), t[2]), 1.0 / 3.0);
                if sdf(tc) >= 0.0 { out.push(t); }
            } else {
                let m01 = scale(add(t[0], t[1]), 0.5);
                let m12 = scale(add(t[1], t[2]), 0.5);
                let m20 = scale(add(t[2], t[0]), 0.5);
                stack.push(([t[0], m01, m20], lvl + 1));
                stack.push(([m01, t[1], m12], lvl + 1));
                stack.push(([m20, m12, t[2]], lvl + 1));
                stack.push(([m01, m12, m20], lvl + 1));
            }
        }
    }
    out
}

// Build conforming normal-aligned chamfered stadium bezel + recessed dark floor plate
fn stadium_recess(
    skin_orig: &Mesh,
    p0: P,
    u: P,
    v: P,
    n: P,
    hl: f64,
    r_out: f64,
    r_in: f64,
    depth: f64,
    segs: usize,
) -> (Mesh, Mesh) {
    // Sample exact curved outer skin at every rim angle so bezel conforms flush (0 mm lip)
    let mut rim_pts = Vec::with_capacity(segs);
    let mut rim_t = Vec::with_capacity(segs);
    for i in 0..segs {
        let s = (i as f64) / (segs as f64);
        let (su, sv) = stadium_pt(s, hl, r_out);
        let base = add(p0, add(scale(u, su), scale(v, sv)));
        // Raycast along -n from outside (+25 mm along n) to hit exact outer skin
        let ro = add(base, scale(n, 25.0));
        let rd = scale(n, -1.0);
        let mut best = 25.0_f64;
        for &tri in skin_orig {
            if let Some(t) = ray_tri(ro, rd, tri) {
                if (t - 25.0).abs() < 12.0 && t < best + 6.0 {
                    best = t;
                    break;
                }
            }
        }
        let t_off = 25.0 - best; // local normal offset of outer skin at (su, sv)
        rim_t.push(t_off);
        rim_pts.push(add(base, scale(n, t_off)));
    }

    // Smooth chamfer profile (outer skin -> soft radiused lip -> steep chamfer -> recessed floor)
    let stations: [(f64, f64); 5] = [
        (r_out, 0.0),
        (r_out - 0.15 * (r_out - r_in), -0.18 * depth),
        (r_out - 0.50 * (r_out - r_in), -0.58 * depth),
        (r_in + 0.15 * (r_out - r_in), -0.88 * depth),
        (r_in, -depth),
    ];

    let mut rings: Vec<Vec<P>> = Vec::with_capacity(stations.len());
    for &(rad, dn) in &stations {
        let mut ring = Vec::with_capacity(segs);
        for i in 0..segs {
            let s = (i as f64) / (segs as f64);
            let (su, sv) = stadium_pt(s, hl, rad);
            let base = add(p0, add(scale(u, su), scale(v, sv)));
            // Blend surface curvature smoothly into flat recessed floor
            let w_surf = (1.0 + dn / depth).clamp(0.0, 1.0);
            ring.push(add(base, scale(n, rim_t[i] * w_surf + dn)));
        }
        rings.push(ring);
    }

    let mut bezel = Vec::new();
    for k in 0..rings.len() - 1 {
        for i in 0..segs {
            let j = (i + 1) % segs;
            bezel.push([rings[k][i], rings[k][j], rings[k + 1][j]]);
            bezel.push([rings[k][i], rings[k + 1][j], rings[k + 1][i]]);
        }
    }

    // Recessed floor plate
    let floor_ring = rings.last().unwrap();
    let fc = add(p0, scale(n, -depth));
    let mut floor = Vec::new();
    for i in 0..segs {
        let j = (i + 1) % segs;
        floor.push([fc, floor_ring[i], floor_ring[j]]);
    }
    (bezel, floor)
}


fn grille_dots_on_dish(p0: P, u: P, v: P, n: P, depth: f64, coords: &[(f64, f64)], rad: f64) -> Mesh {
    // Dark acoustic port barrels slightly proud (0.15 mm) of the ceramic dish floor -> crisp dark perforations
    let mut out = Vec::new();
    let ns = 14usize;
    for &(du, dv) in coords {
        let c = add(p0, add(add(scale(u, du), scale(v, dv)), scale(n, -depth + 0.12)));
        let c_back = add(c, scale(n, -1.2));
        for i in 0..ns {
            let a0 = 2.0 * PI * (i as f64) / (ns as f64);
            let a1 = 2.0 * PI * ((i + 1) as f64) / (ns as f64);
            let o0 = add(scale(u, rad * a0.cos()), scale(v, rad * a0.sin()));
            let o1 = add(scale(u, rad * a1.cos()), scale(v, rad * a1.sin()));
            let f0 = add(c, o0);
            let f1 = add(c, o1);
            let b0 = add(c_back, o0);
            let b1 = add(c_back, o1);
            out.push([c, f0, f1]);
            out.push([f0, b0, b1]);
            out.push([f0, b1, f1]);
        }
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
    let rings = parse_loft("/home/cam/code/workers/skul/head/desk/skul3_full_loft.loon");
    let skin_orig = build_skin(&rings);
    let mut skin = skin_orig.clone();
    let mut ceramic_bezels = Vec::new();
    let mut dark_inserts = Vec::new();
    let mut lenses = Vec::new();

    // 1. Eyes: Option 02 circular chamfered bevels (64 mm IPD, z = 127.6)
    for sy in [-1.0_f64, 1.0] {
        let (p0, n) = sample_surface(&skin_orig, [4.0, sy * 32.0, 127.6], [1.0, sy * 0.20, 0.0]);
        let u = unit(cross([0.0, 0.0, 1.0], n));
        let v = unit(cross(n, u));
        skin = clip_stadium_hole(&skin, p0, u, v, n, 0.0, 12.5);
        let (bez, flr) = stadium_recess(&skin_orig, p0, u, v, n, 0.0, 12.5, 9.2, 4.2, 48);
        ceramic_bezels.extend(bez);
        dark_inserts.extend(flr);
        lenses.extend(sphere_mesh(add(p0, scale(n, -5.8)), 7.6, 20, 14));
    }

    // 2. Mouth: Shallow 1.9 mm ceramic stadium dish + 19-hole staggered acoustic grille (z = 74.0, y = 0)
    {
        let (p0, n) = sample_surface(&skin_orig, [4.0, 0.0, 74.0], [1.0, 0.0, -0.05]);
        let u = unit(cross([0.0, 0.0, 1.0], n)); // horizontal tangent
        let v = unit(cross(n, u));               // vertical tangent
        let hl = 13.0;
        let r_out = 7.2;
        let r_in = 5.0;
        let depth = 1.9;
        skin = clip_stadium_hole(&skin, p0, u, v, n, hl, r_out);
        let (bez, flr) = stadium_recess(&skin_orig, p0, u, v, n, hl, r_out, r_in, depth, 64);
        ceramic_bezels.extend(bez);
        ceramic_bezels.extend(flr); // ceramic dish floor!
        let mut dots = Vec::new();
        for &row_v in &[-2.8, 0.0, 2.8] {
            let count = if row_v == 0.0 { 7 } else { 6 };
            for k in 0..count {
                let du = (k as f64 - (count - 1) as f64 * 0.5) * 4.0;
                dots.push((du, row_v));
            }
        }
        dark_inserts.extend(grille_dots_on_dish(p0, u, v, n, depth, &dots, 0.95));
    }

    // 3. Ears: Shallow 1.9 mm vertical ceramic stadium dish + staggered mic grille on BOTH temples (x = -4.0, z = 122.0)
    for sy in [-1.0_f64, 1.0] {
        let (p0, n) = sample_surface(&skin_orig, [-4.0, 0.0, 122.0], [0.0, sy, 0.0]);
        let u = unit([0.0, 0.0, 1.0]);          // vertical stadium axis
        let v = unit(cross(n, u));              // fore-aft tangent
        let u = unit(cross(v, n));
        let hl = 10.5;
        let r_out = 7.6;
        let r_in = 5.2;
        let depth = 1.9;
        skin = clip_stadium_hole(&skin, p0, u, v, n, hl, r_out);
        let (bez, flr) = stadium_recess(&skin_orig, p0, u, v, n, hl, r_out, r_in, depth, 64);
        ceramic_bezels.extend(bez);
        ceramic_bezels.extend(flr); // ceramic dish floor!
        let mut dots = Vec::new();
        for &col_v in &[-2.0, 2.0] {
            for k in 0..5 {
                let du = (k as f64 - 2.0) * 4.2 + if col_v > 0.0 { 1.0 } else { -1.0 };
                dots.push((du, col_v));
            }
        }
        dark_inserts.extend(grille_dots_on_dish(p0, u, v, n, depth, &dots, 0.95));
    }

    let ceramic = Pbr::plastic([0.84, 0.84, 0.82], 0.42, 0.30);
    let pa12 = Pbr::plastic([0.071, 0.071, 0.075], 0.52, 0.22);
    let grille = Pbr::plastic([0.055, 0.058, 0.062], 0.65, 0.12);
    let orange = Pbr::plastic([0.88, 0.28, 0.06], 0.38, 0.35);
    let dark = Pbr::plastic([0.11, 0.115, 0.125], 0.60, 0.14);
    let lens_mat = Pbr::plastic([0.015, 0.018, 0.022], 0.04, 0.95);
    let floor_mat = Pbr::plastic([0.17, 0.175, 0.185], 0.78, 0.08);
    let wall_mat = Pbr::plastic([0.20, 0.205, 0.22], 0.88, 0.04);

    let mut objects = Vec::new();
    push_obj(&mut objects, skin, ceramic.clone());
    push_obj(&mut objects, ceramic_bezels, ceramic.clone());
    push_obj(&mut objects, dark_inserts, grille);
    push_obj(&mut objects, lenses, lens_mat);

    // Mid-slim Ø78 -> Ø72 -> Ø78 mm PA12 collar + orange chuk seam ring
    push_obj(&mut objects, collar_mesh(4.0, 0.0, -27.0, 34.0, 39.0, 3.0, 25, 72), pa12);
    push_obj(&mut objects, cyl_z(4.0, 0.0, 39.8, 39.8, -29.0, -25.8, 72), orange);
    push_obj(&mut objects, cyl_z(4.0, 0.0, 48.0, 39.6, -38.0, -29.0, 72), dark);

    // Studio cyclorama
    let fz = -38.0;
    push_obj(&mut objects, vec![
        [[-900.0, -900.0, fz], [900.0, -900.0, fz], [900.0, 900.0, fz]],
        [[-900.0, -900.0, fz], [900.0, 900.0, fz], [-900.0, 900.0, fz]],
    ], floor_mat);
    push_obj(&mut objects, vec![
        [[-360.0, -900.0, fz], [-360.0, 900.0, fz], [-360.0, 900.0, 900.0]],
        [[-360.0, -900.0, fz], [-360.0, 900.0, 900.0], [-360.0, -900.0, 900.0]],
    ], wall_mat);

    let area_rect = |center: Point3, aim: Point3, hw: f64, hh: f64, emission: [f32; 3]| -> AreaLight {
        let n = (aim - center).normalize();
        let up = if n.z.abs() < 0.95 { Vec3::new(0., 0., 1.) } else { Vec3::new(1., 0., 0.) };
        let u = up.cross(n).normalize() * hw;
        let v = n.cross(u).normalize() * hh;
        let (u, v) = if u.cross(v).dot(n) > 0.0 { (u, v) } else { (-u, v) };
        AreaLight { center, u, v, emission }
    };
    let target = Point3::new(10.0, 0.0, 102.0);
    let lights = vec![
        area_rect(Point3::new(420.0, -360.0, 440.0), target, 150.0, 110.0, [11.5, 11.0, 10.2]),
        area_rect(Point3::new(340.0, 440.0, 310.0), target, 150.0, 120.0, [4.2, 4.6, 5.2]),
        area_rect(Point3::new(-180.0, -240.0, 560.0), target, 160.0, 110.0, [8.0, 8.3, 8.8]),
        area_rect(Point3::new(-160.0, 260.0, 520.0), target, 140.0, 100.0, [5.0, 5.2, 5.6]),
    ];

    let scene = Scene { objects, lights, env: Environment::image(studio_env_map()), sun: None, ground: None, splats: None };
    let opts = PathTraceOptions { spp: 96, max_depth: 5, ..Default::default() };
    let (pw, ph) = (500u32, 680u32);
    let views = [
        ("front", Point3::new(620.0, 0.0, 116.0), Point3::new(8.0, 0.0, 98.0)),
        ("three_quarter", Point3::new(460.0, -400.0, 134.0), Point3::new(8.0, 0.0, 98.0)),
        ("side", Point3::new(150.0, -595.0, 124.0), Point3::new(0.0, 0.0, 98.0)),
    ];
    for (name, eye, look) in views {
        let cam = Camera::look_at(eye, look, Vec3::new(0.0, 0.0, 1.0), 33.0);
        let film = render(&scene, &cam, pw, ph, &opts);
        fs::write(format!("recess-{name}.rgba"), film.to_srgb8(1.0, true)).unwrap();
        eprintln!("rendered recess-{name}");
    }
}
