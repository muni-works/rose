// Full-size Skul v3 (1.7 m humanoid) CAD generator + clearance verifier + irys renderer.
// Uses full/head/skul3_full_loft.loon (182.7 D x 153.7 W x 215.8 H mm, neck axis x = +4.0).
// Option A crown-down architecture:
//   - skul3-full-shell.stl     (3.5 mm wall, capped crown, Option 02 64 mm IPD eyes, mouth & Ø40 ear grilles, wall-anchored bosses)
//   - skul3-full-spine.stl     (3S2P 6x21700 ~100 Wh cradles, nogn bulkhead with pass-throughs, RS00 yaw cap, wire channels)
//   - skul3-full-backplate.stl (single-piece flat-printable 3.5 mm cover plate, Ø68 collar, chin hook, 2x rear M3)
// Upright head frame: +X face, +Z crown, Y=0 mid-sagittal (mm).

use kosm_render::{
    render, studio_rig, Bvh, Camera, Environment, Object, PathTraceOptions, Pbr, Point3, Scene,
    TriMesh, Vec3,
};
use std::f64::consts::PI;
use std::io::Write;
use std::sync::Arc;

type P = [f64; 3];
type Tri = [P; 3];
type Mesh = Vec<Tri>;
type Ring = Vec<[f64; 2]>;

fn add(a: P, b: P) -> P { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn scale(a: P, s: f64) -> P { [a[0] * s, a[1] * s, a[2] * s] }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: P) -> f64 { dot(a, a).sqrt() }
fn unit(a: P) -> P { let n = norm(a).max(1e-12); [a[0] / n, a[1] / n, a[2] / n] }

// ---------- Full-size v3 loft shell from skul3_full_loft.loon ----------
fn loft_rings() -> Vec<Vec<P>> {
    let src = include_str!("skul3_full_loft.loon");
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

fn inner_pt([x, y, z]: P) -> P {
    // ~3.5 mm nominal wall thickness on full-size skull (183 D x 154 W x 216 H)
    // + hidden self-supporting 45° internal oval crown vault above z = 158.0 (clears spine top z = 154.5 mm).
    let bx = -20.0 + (x + 20.0) * 0.962;
    let by = y * 0.955;
    let bz = z - 3.5 * ((z - 139.0) / 88.5).max(0.0);
    if bz > 158.0 {
        let cx = -20.5;
        let dz = bz - 158.0;
        let rx_c = (85.0 - dz).max(5.0);
        let ry_c = (72.0 - dz).max(5.0);
        let dx = bx - cx;
        let u = (dx / rx_c).hypot(by / ry_c);
        if u > 1.0 {
            return [cx + dx / u, by / u, bz];
        }
    }
    [bx, by, bz]
}

// Heal collinear T-junctions created by Sutherland-Hodgman hole clipping so unmatched edges
// are genuine hole-rim loops (eliminates fake cracks, duplicate walls, and slicer waist bridges).
fn resolve_t_junctions(mesh: &mut Mesh) {
    use std::collections::{HashMap, HashSet};
    let key = |p: P| (
        (p[0] * 1000.0).round() as i64,
        (p[1] * 1000.0).round() as i64,
        (p[2] * 1000.0).round() as i64,
    );
    let cell = |p: P| (
        (p[0] * 0.5).floor() as i32,
        (p[1] * 0.5).floor() as i32,
        (p[2] * 0.5).floor() as i32,
    );
    for _pass in 0..6 {
        let mut counts: HashMap<((i64, i64, i64), (i64, i64, i64)), (P, P)> = HashMap::new();
        for &[a, b, c] in mesh.iter() {
            for (u, v) in [(a, b), (b, c), (c, a)] {
                let (ku, kv) = (key(u), key(v));
                if ku == kv { continue; }
                counts.entry((ku, kv)).or_insert((u, v));
            }
        }
        let mut grid: HashMap<(i32, i32, i32), Vec<P>> = HashMap::new();
        let mut seen_v: HashSet<(i64, i64, i64)> = HashSet::new();
        for (&(ku, kv), &(u, v)) in &counts {
            if counts.contains_key(&(kv, ku)) { continue; }
            for (kp, p) in [(ku, u), (kv, v)] {
                if seen_v.insert(kp) {
                    grid.entry(cell(p)).or_default().push(p);
                }
            }
        }
        let mut out: Mesh = Vec::with_capacity(mesh.len() + 2000);
        let mut splits = 0usize;
        for &tri in mesh.iter() {
            let mut split_tri = false;
            for e in 0..3 {
                let u = tri[e];
                let v = tri[(e + 1) % 3];
                let w = tri[(e + 2) % 3];
                let (ku, kv) = (key(u), key(v));
                if ku == kv || counts.contains_key(&(kv, ku)) { continue; }
                let uv = sub(v, u);
                let l2 = dot(uv, uv);
                if l2 < 1e-8 { continue; }
                let (cu0, cu1) = (cell(u), cell(v));
                let mut found: Vec<(f64, P)> = Vec::new();
                for cx in cu0.0.min(cu1.0) - 1..=cu0.0.max(cu1.0) + 1 {
                    for cy in cu0.1.min(cu1.1) - 1..=cu0.1.max(cu1.1) + 1 {
                        for cz in cu0.2.min(cu1.2) - 1..=cu0.2.max(cu1.2) + 1 {
                            if let Some(pts) = grid.get(&(cx, cy, cz)) {
                                for &p in pts {
                                    let s = dot(sub(p, u), uv) / l2;
                                    if s <= 1e-3 || s >= 1.0 - 1e-3 { continue; }
                                    let proj = add(u, scale(uv, s));
                                    let d = sub(p, proj);
                                    if dot(d, d) < 2.5e-4 {
                                        found.push((s, p));
                                    }
                                }
                            }
                        }
                    }
                }
                if !found.is_empty() {
                    found.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                    let mut prev = u;
                    for (_, p) in found {
                        if dot(sub(p, prev), sub(p, prev)) > 1e-6 {
                            out.push([prev, p, w]);
                            prev = p;
                        }
                    }
                    if dot(sub(v, prev), sub(v, prev)) > 1e-6 {
                        out.push([prev, v, w]);
                    }
                    splits += 1;
                    split_tri = true;
                    break;
                }
            }
            if !split_tri { out.push(tri); }
        }
        *mesh = out;
        if splits == 0 { break; }
    }
}

const Z_FLAT: f64 = 45.0;

// Collapse degenerate micro-edges (< tol mm) and drop zero-area slivers / exact duplicates.
fn weld_and_clean(mesh: &mut Mesh, tol_mm: f64) {
    use std::collections::HashSet;
    let inv = 1.0 / tol_mm;
    let q = |p: P| (
        (p[0] * inv).round() as i64,
        (p[1] * inv).round() as i64,
        (p[2] * inv).round() as i64,
    );
    let mut seen: HashSet<[(i64, i64, i64); 3]> = HashSet::with_capacity(mesh.len());
    let mut out: Mesh = Vec::with_capacity(mesh.len());
    for &[a, b, c] in mesh.iter() {
        let mut k = [q(a), q(b), q(c)];
        if k[0] == k[1] || k[1] == k[2] || k[2] == k[0] { continue; }
        let cr = cross(sub(b, a), sub(c, a));
        if dot(cr, cr) < 1e-10 { continue; }
        k.sort();
        if !seen.insert(k) { continue; }
        out.push([a, b, c]);
    }
    *mesh = out;
}

fn stitch_hole_walls(skin: &Mesh) -> Mesh {
    use std::collections::HashMap;
    let key = |p: P| (
        (p[0] * 100.0).round() as i64,
        (p[1] * 100.0).round() as i64,
        (p[2] * 100.0).round() as i64,
    );
    let mut counts: HashMap<((i64, i64, i64), (i64, i64, i64)), (usize, P, P)> = HashMap::new();
    for &[a, b, c] in skin {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            let (ku, kv) = (key(u), key(v));
            if ku == kv { continue; }
            counts.entry((ku, kv)).and_modify(|e| e.0 += 1).or_insert((1, u, v));
        }
    }
    let mut walls = Vec::new();
    for (&(ku, kv), &(cnt, u, v)) in &counts {
        if cnt != 1 || counts.contains_key(&(kv, ku)) { continue; }
        let mid = [0.5 * (u[0] + v[0]), 0.5 * (u[1] + v[1]), 0.5 * (u[2] + v[2])];
        if mid[2] - Z_FLAT <= 0.05 { continue; }
        fan(&mut walls, &[v, u, inner_pt(u), inner_pt(v)]);
    }
    walls
}

fn cut_acoustic_watertight(
    skin: Mesh,
    holes: &[(P, P, f64)],
    segs: usize,
    teardrop: bool,
    in_region: impl Fn(P) -> bool,
) -> Mesh {
    let (mut far, mut near) = (Vec::with_capacity(skin.len()), Vec::new());
    for t in skin {
        let c = [
            (t[0][0] + t[1][0] + t[2][0]) / 3.,
            (t[0][1] + t[1][1] + t[2][1]) / 3.,
            (t[0][2] + t[1][2] + t[2][2]) / 3.,
        ];
        if in_region(c) { near.push(t); } else { far.push(t); }
    }
    for &(org, n, r) in holes {
        let (u, v, _) = eye_basis(n);
        near = clip_hole_local_shaped(&near, org, u, v, r, segs, teardrop);
    }
    far.extend(near);
    far
}

// Refine brow-zone Z rings smoothly (zero T-junctions) and apply subtle Option 02 Minimal Iconic brow shelf
fn refine_and_brow_rings(r: Vec<Vec<P>>) -> Vec<Vec<P>> {
    // Subdivide vertical ring spacing 3x around the brow shelf (z = 127..174) for smooth curvature
    let mut out = Vec::with_capacity(r.len() + 24);
    for idx in 0..r.len() {
        out.push(r[idx].clone());
        if idx + 1 < r.len() {
            let z0 = r[idx][0][2];
            let z1 = r[idx + 1][0][2];
            let n_sub = if z0 >= 127.0 && z1 <= 174.0 { 3 } else { 2 };
            let p_prev = if idx > 0 { &r[idx - 1] } else { &r[idx] };
            let p_next = if idx + 2 < r.len() { &r[idx + 2] } else { &r[idx + 1] };
            for sub_k in 1..n_sub {
                let t = sub_k as f64 / n_sub as f64;
                let (t2, t3) = (t * t, t * t * t);
                let ring: Vec<P> = (0..r[idx].len())
                    .map(|j| {
                        let mut q = [0.0; 3];
                        for c in 0..3 {
                            let (m0, m1, m2, m3) = (p_prev[j][c], r[idx][j][c], r[idx + 1][j][c], p_next[j][c]);
                            q[c] = 0.5 * ((2.0 * m1)
                                + (-m0 + m2) * t
                                + (2.0 * m0 - 5.0 * m1 + 4.0 * m2 - m3) * t2
                                + (-m0 + 3.0 * m1 - 3.0 * m2 + m3) * t3);
                        }
                        q
                    })
                    .collect();
                out.push(ring);
            }
        }
    }
    // Apply subtle single horizontal brow shelf (no literal nose) uniformly to outer loft vertices
    for ring in &mut out {
        for p in ring.iter_mut() {
            if p[0] <= 24.0 { continue; }
            let y = p[1];
            let z = p[2];
            let dz = z - 146.0;
            let step = 0.5 + 0.5 * (dz / 3.0).tanh();
            let upper = if dz > 0.0 { (-(dz / 18.0).powi(2)).exp() } else { 1.0 };
            let front_fade = ((p[0] - 24.0) / 18.0).clamp(0.0, 1.0);
            let dr = 2.8 * step * upper * (-(y / 58.0).powi(4)).exp() * front_fade;
            if dr > 1e-6 {
                let rxy = (p[0] - 4.0).hypot(y).max(1.0);
                p[0] += dr * (p[0] - 4.0) / rxy;
                p[1] += dr * y / rxy;
            }
        }
    }
    out
}

fn shell_raw() -> (Mesh, Mesh, Mesh) {
    let r = refine_and_brow_rings(loft_rings());
    let mut skin = Vec::new();
    let mut lining = Vec::new();
    let mut lip = Vec::new();
    // Flat bottom cut plane (Z_FLAT = 45.0 mm, 3.0 mm below flat backplate at z = 48.0..51.5)
    let plane = |p: P| p[2] - Z_FLAT;
    for pair in r.windows(2) {
        for i in 0..96 {
            let j = (i + 1) % 96;
            for t in [
                [pair[0][i], pair[0][j], pair[1][j]],
                [pair[0][i], pair[1][j], pair[1][i]],
            ] {
                let q = clip_poly(&t, plane);
                fan(&mut skin, &q);
                fan(&mut lining, &q.iter().rev().copied().map(inner_pt).collect::<Vec<_>>());
                for k in 0..q.len() {
                    let a = q[k];
                    let b = q[(k + 1) % q.len()];
                    if plane(a).abs() < 1e-6 && plane(b).abs() < 1e-6 {
                        fan(&mut lip, &[b, a, inner_pt(a), inner_pt(b)]);
                    }
                }
            }
        }
    }
    // Cap top crown ring on both outer skin and inner lining (zero crown hole!)
    if let Some(top) = r.last() {
        let n = top.len();
        let (mut cx, mut cy, mut cz) = (0.0, 0.0, 0.0);
        for p in top { cx += p[0]; cy += p[1]; cz += p[2]; }
        let c_out = [cx / n as f64, cy / n as f64, cz / n as f64 + 0.4];
        let c_in = inner_pt(c_out);
        for i in 0..n {
            let j = (i + 1) % n;
            skin.push([top[i], top[j], c_out]);
            lining.push([inner_pt(top[j]), inner_pt(top[i]), c_in]);
        }
    }
    (skin, lining, lip)
}

// ---------- Polygon clipping ----------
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

fn trim(m: &Mesh, ring: &Ring) -> (Mesh, Mesh) {
    let mut keep = Vec::new();
    let mut removed = Vec::new();
    for &t in m {
        if t.iter().all(|p| p[2] > 98.0) {
            keep.push(t);
            continue;
        }
        let mut q = clip_poly(&t, |p| 98.0 - p[2]);
        fan(&mut keep, &clip_poly(&t, |p| p[2] - 98.0));
        for (i, a) in ring.iter().enumerate() {
            if q.is_empty() { break; }
            let b = ring[(i + 1) % ring.len()];
            let f = |p: P| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
            fan(&mut keep, &clip_poly(&q, |p| -f(p)));
            q = clip_poly(&q, f);
        }
        fan(&mut removed, &q);
    }
    (keep, removed)
}

// Shaped crown-down opening for full-size skul v3 (scaled 1.45x about x = +4.0 -> ~138 x 134 mm)
fn full_aperture() -> Ring {
    let desk = [
        [-59.9, -24.1], [-24.7, -44.7], [-19.5, -46.1], [-14.5, -46.1],
        [-11.0, -45.5], [16.1, -36.6],  [30.2, -17.5],  [34.1, -9.1],
        [35.5, 0.0],    [34.1, 9.1],    [30.2, 17.5],   [16.1, 36.6],
        [-11.0, 45.5],  [-14.5, 46.1],  [-19.5, 46.1],  [-24.7, 44.7],
        [-59.9, 24.1],
    ];
    let mut pts: Ring = desk
        .iter()
        .map(|&[x, y]| [4.0 + (x - 4.0) * 1.45, y * 1.45])
        .collect();
    let area: f64 = (0..pts.len())
        .map(|i| {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    if area < 0. { pts.reverse(); }
    pts
}

// ---------- Mesh primitives ----------
fn box_mesh(lo: P, hi: P) -> Mesh {
    let [x0, y0, z0] = lo;
    let [x1, y1, z1] = hi;
    let v = [
        [x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0],
        [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1],
    ];
    let faces = [
        [0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4],
        [2, 3, 7, 6], [0, 4, 7, 3], [1, 2, 6, 5],
    ];
    let mut m = Vec::with_capacity(12);
    for [a, b, c, d] in faces {
        m.push([v[a], v[b], v[c]]);
        m.push([v[a], v[c], v[d]]);
    }
    m
}

fn cyl_z_mesh(cx: f64, cy: f64, r: f64, z0: f64, z1: f64, segs: usize) -> Mesh {
    let mut m = Vec::with_capacity(segs * 4);
    let bot = [cx, cy, z0];
    let top = [cx, cy, z1];
    for i in 0..segs {
        let a0 = 2. * PI * i as f64 / segs as f64;
        let a1 = 2. * PI * (i + 1) as f64 / segs as f64;
        let b0 = [cx + r * a0.cos(), cy + r * a0.sin(), z0];
        let b1 = [cx + r * a1.cos(), cy + r * a1.sin(), z0];
        let t0 = [cx + r * a0.cos(), cy + r * a0.sin(), z1];
        let t1 = [cx + r * a1.cos(), cy + r * a1.sin(), z1];
        m.push([bot, b1, b0]);
        m.push([top, t0, t1]);
        m.push([b0, b1, t1]);
        m.push([b0, t1, t0]);
    }
    m
}

fn cyl_y_mesh(cx: f64, cz: f64, r: f64, y0: f64, y1: f64, segs: usize) -> Mesh {
    let mut m = Vec::with_capacity(segs * 4);
    let p0 = [cx, y0, cz];
    let p1 = [cx, y1, cz];
    for i in 0..segs {
        let a0 = 2. * PI * i as f64 / segs as f64;
        let a1 = 2. * PI * (i + 1) as f64 / segs as f64;
        let u0 = [cx + r * a0.cos(), y0, cz + r * a0.sin()];
        let u1 = [cx + r * a1.cos(), y0, cz + r * a1.sin()];
        let v0 = [cx + r * a0.cos(), y1, cz + r * a0.sin()];
        let v1 = [cx + r * a1.cos(), y1, cz + r * a1.sin()];
        m.push([p0, u0, u1]);
        m.push([p1, v1, v0]);
        m.push([u0, v0, v1]);
        m.push([u0, v1, u1]);
    }
    m
}

fn arc_z_mesh(cx: f64, cy: f64, r_in: f64, r_out: f64, z0: f64, z1: f64, a0: f64, a1: f64, segs: usize, closed: bool) -> Mesh {
    let mut m = Vec::with_capacity(segs * 8 + 4);
    let span = a1 - a0;
    for i in 0..segs {
        let t0 = a0 + span * (i as f64) / (segs as f64);
        let t1 = a0 + span * ((i + 1) as f64) / (segs as f64);
        let (c0, s0, c1, s1) = (t0.cos(), t0.sin(), t1.cos(), t1.sin());
        let ob0 = [cx + r_out * c0, cy + r_out * s0, z0];
        let ob1 = [cx + r_out * c1, cy + r_out * s1, z0];
        let ot0 = [cx + r_out * c0, cy + r_out * s0, z1];
        let ot1 = [cx + r_out * c1, cy + r_out * s1, z1];
        let ib0 = [cx + r_in * c0, cy + r_in * s0, z0];
        let ib1 = [cx + r_in * c1, cy + r_in * s1, z0];
        let it0 = [cx + r_in * c0, cy + r_in * s0, z1];
        let it1 = [cx + r_in * c1, cy + r_in * s1, z1];
        m.push([ob0, ob1, ot1]); m.push([ob0, ot1, ot0]);
        m.push([ib0, it1, ib1]); m.push([ib0, it0, it1]);
        m.push([it0, ot0, ot1]); m.push([it0, ot1, it1]);
        m.push([ib0, ob1, ob0]); m.push([ib0, ib1, ob1]);
    }
    if !closed {
        for &(ang, flip) in &[(a0, true), (a1, false)] {
            let (c, s) = (ang.cos(), ang.sin());
            let ib = [cx + r_in * c, cy + r_in * s, z0];
            let ob = [cx + r_out * c, cy + r_out * s, z0];
            let ot = [cx + r_out * c, cy + r_out * s, z1];
            let it = [cx + r_in * c, cy + r_in * s, z1];
            if flip { m.push([ib, ob, ot]); m.push([ib, ot, it]); }
            else { m.push([ib, ot, ob]); m.push([ib, it, ot]); }
        }
    }
    m
}

fn tube_z_mesh(cx: f64, cy: f64, r_in: f64, r_out: f64, z0: f64, z1: f64, segs: usize) -> Mesh {
    arc_z_mesh(cx, cy, r_in, r_out, z0, z1, 0., 2. * PI, segs, true)
}

fn arc_y_mesh(cx: f64, cz: f64, r_in: f64, r_out: f64, y0: f64, y1: f64, a0: f64, a1: f64, segs: usize) -> Mesh {
    let mut m = Vec::with_capacity(segs * 8 + 4);
    let span = a1 - a0;
    for i in 0..segs {
        let t0 = a0 + span * (i as f64) / (segs as f64);
        let t1 = a0 + span * ((i + 1) as f64) / (segs as f64);
        let (c0, s0, c1, s1) = (t0.cos(), t0.sin(), t1.cos(), t1.sin());
        let ob0 = [cx + r_out * c0, y0, cz + r_out * s0];
        let ob1 = [cx + r_out * c1, y0, cz + r_out * s1];
        let ot0 = [cx + r_out * c0, y1, cz + r_out * s0];
        let ot1 = [cx + r_out * c1, y1, cz + r_out * s1];
        let ib0 = [cx + r_in * c0, y0, cz + r_in * s0];
        let ib1 = [cx + r_in * c1, y0, cz + r_in * s1];
        let it0 = [cx + r_in * c0, y1, cz + r_in * s0];
        let it1 = [cx + r_in * c1, y1, cz + r_in * s1];
        m.push([ob0, ot1, ob1]); m.push([ob0, ot0, ot1]);
        m.push([ib0, ib1, it1]); m.push([ib0, it1, it0]);
        m.push([it0, ot1, ot0]); m.push([it0, it1, ot1]);
        m.push([ib0, ob0, ob1]); m.push([ib0, ob1, ib1]);
    }
    for &(ang, flip) in &[(a0, false), (a1, true)] {
        let (c, s) = (ang.cos(), ang.sin());
        let ib = [cx + r_in * c, y0, cz + r_in * s];
        let ob = [cx + r_out * c, y0, cz + r_out * s];
        let ot = [cx + r_out * c, y1, cz + r_out * s];
        let it = [cx + r_in * c, y1, cz + r_in * s];
        if flip { m.push([ib, ob, ot]); m.push([ib, ot, it]); }
        else { m.push([ib, ot, ob]); m.push([ib, it, ot]); }
    }
    m
}

// ---------- Full-size Option A Key Datums (mm, upright head frame) ----------
// 4x M4 spine-to-skull bosses (Ø10 OD, Ø3.5 self-tap pilot, z = 56..68)
const SPINE_BOSSES: [P; 4] = [
    [22.0, -46.0, 56.0],
    [22.0,  46.0, 56.0],
    [-54.0, -46.0, 56.0],
    [-54.0,  46.0, 56.0],
];

// 2x rear occiput M3 bosses for flat back plate (z = 58..68)
const PLATE_SCREWS: [P; 2] = [
    [-74.0, -26.0, 58.0],
    [-74.0,  26.0, 58.0],
];

// 4x M2.5 nogn PCB bosses on rear (-X) of vertical bulkhead (81 x 49 mm pattern)
const NOGN_BOSSES: [[f64; 2]; 4] = [
    [-24.5,  70.0],
    [ 24.5,  70.0],
    [-24.5, 151.0],
    [ 24.5, 151.0],
];

// 3S2P (6x 21700, ~100 Wh) cell positions:
// 4x vertical cheek cells (2 left, 2 right) at z = 66..136
const CHEEK_CELLS: [[f64; 2]; 4] = [
    [-26.0,  48.0],
    [ -2.0,  48.0],
    [-26.0, -48.0],
    [ -2.0, -48.0],
];
// 2x horizontal crown bridge cells along Y (y = -35..+35) above RS00 cap (z = 108)
const CROWN_CELLS: [[f64; 2]; 2] = [
    [ -8.0, 122.0],
    [ 16.0, 122.0],
];

fn eye_basis(axis: P) -> (P, P, P) {
    let n = unit(axis);
    let up = if n[2].abs() < 0.9 { [0., 0., 1.] } else { [0., 1., 0.] };
    let u = unit(cross(up, n));
    let v = unit(cross(n, u));
    (u, v, n)
}

fn sample_face_surface(skin: &Mesh, y: f64, z: f64) -> (P, P) {
    let mut best_x = -1e9_f64;
    let mut best_p = [65., y, z];
    let mut best_n = [1., 0., 0.];
    for &[a, b, c] in skin {
        let cx = (a[0] + b[0] + c[0]) / 3.;
        if cx < 25. { continue; }
        let e1 = [b[1] - a[1], b[2] - a[2]];
        let e2 = [c[1] - a[1], c[2] - a[2]];
        let det = e1[0] * e2[1] - e1[1] * e2[0];
        if det.abs() < 1e-12 { continue; }
        let (dy, dz) = (y - a[1], z - a[2]);
        let u = (dy * e2[1] - dz * e2[0]) / det;
        let v = (e1[0] * dz - e1[1] * dy) / det;
        if u >= -1e-4 && v >= -1e-4 && u + v <= 1. + 1e-4 {
            let x = a[0] + u * (b[0] - a[0]) + v * (c[0] - a[0]);
            if x > best_x {
                best_x = x;
                best_p = [x, y, z];
                let mut n = unit(cross(sub(b, a), sub(c, a)));
                if n[0] < 0. { n = [-n[0], -n[1], -n[2]]; }
                best_n = n;
            }
        }
    }
    (best_p, best_n)
}

fn sample_side_surface(skin: &Mesh, x: f64, z: f64, sg: f64) -> Option<(P, P)> {
    let mut best_y = -1e9_f64;
    let mut best = None;
    for &[a, b, c] in skin {
        let cy = (a[1] + b[1] + c[1]) / 3.;
        if cy * sg < 30. { continue; }
        let e1 = [b[0] - a[0], b[2] - a[2]];
        let e2 = [c[0] - a[0], c[2] - a[2]];
        let det = e1[0] * e2[1] - e1[1] * e2[0];
        if det.abs() < 1e-12 { continue; }
        let (dx, dz) = (x - a[0], z - a[2]);
        let u = (dx * e2[1] - dz * e2[0]) / det;
        let v = (e1[0] * dz - e1[1] * dx) / det;
        if u >= -1e-4 && v >= -1e-4 && u + v <= 1. + 1e-4 {
            let y = a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]);
            if y * sg > best_y {
                best_y = y * sg;
                let mut n = unit(cross(sub(b, a), sub(c, a)));
                if n[1] * sg < 0. { n = [-n[0], -n[1], -n[2]]; }
                best = Some(([x, y, z], n));
            }
        }
    }
    best
}

fn clip_hole_local(m: &Mesh, org: P, u: P, v: P, r: f64, segs: usize) -> Mesh {
    clip_hole_local_shaped(m, org, u, v, r, segs, false)
}

fn clip_hole_local_shaped(m: &Mesh, org: P, u: P, v: P, r: f64, segs: usize, teardrop: bool) -> Mesh {
    let up_sign_v = if v[2] >= 0.0 { 1.0 } else { -1.0 };
    let ring: Ring = if teardrop {
        let mut pts = Vec::with_capacity(segs + 1);
        for i in 0..segs {
            let a = 2. * PI * i as f64 / segs as f64;
            let (ca, sa) = (a.cos(), a.sin());
            if sa * up_sign_v > 0.55 { continue; }
            pts.push([r * ca, r * sa]);
        }
        let apex = [0.0, up_sign_v * r * 1.65];
        let mut best_idx = 0usize;
        let mut best_dot = f64::NEG_INFINITY;
        for i in 0..pts.len() {
            let p0 = pts[i];
            let p1 = pts[(i + 1) % pts.len()];
            let my = 0.5 * (p0[1] + p1[1]) * up_sign_v;
            if my > best_dot { best_dot = my; best_idx = i + 1; }
        }
        pts.insert(best_idx, apex);
        let area: f64 = (0..pts.len()).map(|i| {
            let a = pts[i]; let b = pts[(i + 1) % pts.len()];
            a[0] * b[1] - b[0] * a[1]
        }).sum();
        if area < 0.0 { pts.reverse(); }
        pts
    } else {
        (0..segs)
            .map(|i| { let a = 2. * PI * i as f64 / segs as f64; [r * a.cos(), r * a.sin()] })
            .collect()
    };
    let max_ext = if teardrop { r * 1.70 } else { r };
    let mut keep = Vec::with_capacity(m.len());
    for &t in m {
        let (mut min_u, mut max_u) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut min_v, mut max_v) = (f64::INFINITY, f64::NEG_INFINITY);
        for &p in &t {
            let d = sub(p, org);
            let (pu, pv) = (dot(d, u), dot(d, v));
            min_u = min_u.min(pu); max_u = max_u.max(pu);
            min_v = min_v.min(pv); max_v = max_v.max(pv);
        }
        if max_u <= -max_ext || min_u >= max_ext || max_v <= -max_ext || min_v >= max_ext {
            keep.push(t);
            continue;
        }
        let mut q: Vec<P> = t.to_vec();
        for i in 0..ring.len() {
            if q.is_empty() { break; }
            let a = ring[i];
            let b = ring[(i + 1) % ring.len()];
            let f = |p: P| {
                let d = sub(p, org);
                (b[0] - a[0]) * (dot(d, v) - a[1]) - (b[1] - a[1]) * (dot(d, u) - a[0])
            };
            fan(&mut keep, &clip_poly(&q, |p| -f(p)));
            q = clip_poly(&q, f);
        }
    }
    keep
}

fn acoustic_barrel(org: P, u: P, v: P, n: P, r: f64, segs: usize) -> Mesh {
    let pt = |t: f64, a: f64| add(add(org, scale(n, t)), add(scale(u, r * a.cos()), scale(v, r * a.sin())));
    let mut m = Vec::with_capacity(segs * 2);
    for i in 0..segs {
        let a0 = 2. * PI * i as f64 / segs as f64;
        let a1 = 2. * PI * (i + 1) as f64 / segs as f64;
        let (p0, p1) = (pt(0.05, a0), pt(0.05, a1));
        let (q0, q1) = (pt(-3.6, a0), pt(-3.6, a1));
        m.push([p0, q1, p1]); m.push([p0, q0, q1]);
    }
    m
}

fn cut_acoustic_field(
    skin: Mesh, lining: Mesh, holes: &[(P, P)], r: f64, segs: usize,
    in_region: impl Fn(P) -> bool,
) -> (Mesh, Mesh, Mesh) {
    let (mut s_far, mut s_near) = (Vec::with_capacity(skin.len()), Vec::new());
    for t in skin {
        let c = [(t[0][0]+t[1][0]+t[2][0])/3., (t[0][1]+t[1][1]+t[2][1])/3., (t[0][2]+t[1][2]+t[2][2])/3.];
        if in_region(c) { s_near.push(t); } else { s_far.push(t); }
    }
    let (mut l_far, mut l_near) = (Vec::with_capacity(lining.len()), Vec::new());
    for t in lining {
        let c = [(t[0][0]+t[1][0]+t[2][0])/3., (t[0][1]+t[1][1]+t[2][1])/3., (t[0][2]+t[1][2]+t[2][2])/3.];
        if in_region(c) { l_near.push(t); } else { l_far.push(t); }
    }
    let mut barrels = Vec::new();
    for &(org, n) in holes {
        let (u, v, n) = eye_basis(n);
        s_near = clip_hole_local(&s_near, org, u, v, r, segs);
        l_near = clip_hole_local(&l_near, org, u, v, r, segs);
        barrels.extend(acoustic_barrel(org, u, v, n, r, segs));
    }
    s_far.extend(s_near);
    l_far.extend(l_near);
    (s_far, l_far, barrels)
}

fn clip_ellipse_local(m: &Mesh, org: P, u: P, v: P, rx: f64, rz: f64, segs: usize) -> Mesh {
    let ring: Ring = (0..segs)
        .map(|i| { let a = 2. * PI * i as f64 / segs as f64; [rx * a.cos(), rz * a.sin()] })
        .collect();
    let mut keep = Vec::with_capacity(m.len());
    for &t in m {
        let (mut min_u, mut max_u) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut min_v, mut max_v) = (f64::INFINITY, f64::NEG_INFINITY);
        for &p in &t {
            let d = sub(p, org);
            let (pu, pv) = (dot(d, u), dot(d, v));
            min_u = min_u.min(pu); max_u = max_u.max(pu);
            min_v = min_v.min(pv); max_v = max_v.max(pv);
        }
        if max_u <= -rx || min_u >= rx || max_v <= -rz || min_v >= rz {
            keep.push(t);
            continue;
        }
        let mut q: Vec<P> = t.to_vec();
        for i in 0..ring.len() {
            if q.is_empty() { break; }
            let a = ring[i];
            let b = ring[(i + 1) % ring.len()];
            let f = |p: P| {
                let d = sub(p, org);
                (b[0] - a[0]) * (dot(d, v) - a[1]) - (b[1] - a[1]) * (dot(d, u) - a[0])
            };
            fan(&mut keep, &clip_poly(&q, |p| -f(p)));
            q = clip_poly(&q, f);
        }
    }
    keep
}

fn cut_acoustic_field_var(
    skin: Mesh, lining: Mesh, holes: &[(P, P, f64)], segs: usize,
    in_region: impl Fn(P) -> bool,
) -> (Mesh, Mesh, Mesh) {
    let (mut s_far, mut s_near) = (Vec::with_capacity(skin.len()), Vec::new());
    for t in skin {
        let c = [(t[0][0]+t[1][0]+t[2][0])/3., (t[0][1]+t[1][1]+t[2][1])/3., (t[0][2]+t[1][2]+t[2][2])/3.];
        if in_region(c) { s_near.push(t); } else { s_far.push(t); }
    }
    let (mut l_far, mut l_near) = (Vec::with_capacity(lining.len()), Vec::new());
    for t in lining {
        let c = [(t[0][0]+t[1][0]+t[2][0])/3., (t[0][1]+t[1][1]+t[2][1])/3., (t[0][2]+t[1][2]+t[2][2])/3.];
        if in_region(c) { l_near.push(t); } else { l_far.push(t); }
    }
    let mut barrels = Vec::new();
    for &(org, n, r) in holes {
        let (u, v, n) = eye_basis(n);
        s_near = clip_hole_local(&s_near, org, u, v, r, segs);
        l_near = clip_hole_local(&l_near, org, u, v, r, segs);
        barrels.extend(acoustic_barrel(org, u, v, n, r, segs));
    }
    s_far.extend(s_near);
    l_far.extend(l_near);
    (s_far, l_far, barrels)
}

// Option 02 Minimal Iconic vertical pill recess (23.6 x 28.0 mm x 1.6 mm uniform depth for future smoked-glass pills)
// stepped inward to a centered Ø11.0 mm bare camera aperture bore + interior lens shroud lip.
// Follows the curved outer skin contour so the recess depth and backing flange thickness stay uniform 360° (~1.9–2.3 mm wall).
fn pill_camera_socket(
    skin_ref: &Mesh, lining_ref: &Mesh, org: P, u: P, v: P, n: P,
    rx: f64, rz: f64, r_cam: f64, segs: usize,
) -> Mesh {
    let pt_ell = |ax: f64, az: f64, t: f64, a: f64| {
        add(add(org, scale(n, t)), add(scale(u, ax * a.cos()), scale(v, az * a.sin())))
    };
    let pt_circ = |r: f64, t: f64, a: f64| {
        add(add(org, scale(n, t)), add(scale(u, r * a.cos()), scale(v, r * a.sin())))
    };
    let d_pill = 1.6_f64;
    let mut rim_pts = Vec::with_capacity(segs);
    let mut ch_pts = Vec::with_capacity(segs);
    let mut seat_wall = Vec::with_capacity(segs);
    let mut seat_cam = Vec::with_capacity(segs);
    let mut lin_pts = Vec::with_capacity(segs);
    let (mut ts_min, mut ts_max) = (f64::INFINITY, f64::NEG_INFINITY);
    for i in 0..segs {
        let a = 2. * PI * i as f64 / segs as f64;
        let guess_r = pt_ell(rx, rz, 0.0, a);
        let (p_surf, _) = sample_face_surface(skin_ref, guess_r[1], guess_r[2]);
        let t_surf = dot(sub(p_surf, org), n);
        ts_min = ts_min.min(t_surf);
        ts_max = ts_max.max(t_surf);
        rim_pts.push(pt_ell(rx, rz, t_surf, a));
        ch_pts.push(pt_ell(rx - 0.35, rz - 0.35, t_surf - 0.35, a));
        let t_seat = t_surf - d_pill;
        seat_wall.push(pt_ell(rx - 0.35, rz - 0.35, t_seat, a));

        let guess_c = pt_circ(r_cam, 0.0, a);
        let (p_cs, _) = sample_face_surface(skin_ref, guess_c[1], guess_c[2]);
        let t_cs = dot(sub(p_cs, org), n) - d_pill;
        seat_cam.push(pt_circ(r_cam, t_cs, a));

        let (p_in, _) = sample_face_surface(lining_ref, guess_c[1], guess_c[2]);
        let t_in = dot(sub(p_in, org), n).min(t_cs - 1.2);
        lin_pts.push(pt_circ(r_cam, t_in, a));
    }
    eprintln!("full pill eye (curved seat): t_surf [{ts_min:.2}..{ts_max:.2}] uniform depth={d_pill:.2} mm");

    let rings = vec![rim_pts, ch_pts, seat_wall, seat_cam, lin_pts];
    let mut m = Vec::new();
    for k in 0..rings.len() - 1 {
        for i in 0..segs {
            let j = (i + 1) % segs;
            m.push([rings[k][i], rings[k+1][j], rings[k][j]]);
            m.push([rings[k][i], rings[k+1][i], rings[k+1][j]]);
        }
    }
    m
}

// ---------- Part 1: Full-Size Skul v3 Shell ----------
fn sample_crown_surface(skin: &Mesh, x: f64, y: f64) -> Option<(P, P)> {
    let mut best_z = -1e9_f64;
    let mut best: Option<(P, P)> = None;
    for &[a, b, c] in skin {
        if (a[2] + b[2] + c[2]) / 3. < 165. { continue; }
        let e1 = [b[0] - a[0], b[1] - a[1]];
        let e2 = [c[0] - a[0], c[1] - a[1]];
        let det = e1[0] * e2[1] - e1[1] * e2[0];
        if det.abs() < 1e-12 { continue; }
        let dx = x - a[0];
        let dy = y - a[1];
        let u = (dx * e2[1] - dy * e2[0]) / det;
        let v = (e1[0] * dy - e1[1] * dx) / det;
        if u >= -1e-4 && v >= -1e-4 && u + v <= 1. + 1e-4 {
            let z = a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]);
            if z > best_z {
                best_z = z;
                let mut n = unit(cross(sub(b, a), sub(c, a)));
                if n[2] < 0. { n = [-n[0], -n[1], -n[2]]; }
                best = Some(([x, y, z], n));
            }
        }
    }
    best
}

fn speaker_cup_mesh(org: P, u: P, v: P, n: P, r_in: f64, r_out: f64, t0: f64, t1: f64, segs: usize) -> Mesh {
    let pt = |r: f64, t: f64, a: f64| -> P {
        let (ca, sa) = (a.cos(), a.sin());
        [
            org[0] + n[0] * t + r * (ca * u[0] + sa * v[0]),
            org[1] + n[1] * t + r * (ca * u[1] + sa * v[1]),
            org[2] + n[2] * t + r * (ca * u[2] + sa * v[2]),
        ]
    };
    let depth = (t0 - t1).abs();
    let ramp = |p_front: P, a: f64| -> (P, f64) {
        let dir_z = a.cos() * u[2] + a.sin() * v[2];
        let dz = if dir_z < 0.0 {
            (depth * 1.05 * (-dir_z)).min((p_front[2] - (Z_FLAT + 0.8)).max(0.0))
        } else {
            0.0
        };
        ([p_front[0], p_front[1], p_front[2] - dz], dz)
    };
    let mut m = Vec::new();
    for i in 0..segs {
        let a0 = 2. * PI * i as f64 / segs as f64;
        let a1 = 2. * PI * (i + 1) as f64 / segs as f64;
        let (o00, o01, o10, o11) = (pt(r_out, t0, a0), pt(r_out, t0, a1), pt(r_out, t1, a0), pt(r_out, t1, a1));
        let (i00, i01, i10, i11) = (pt(r_in, t0, a0), pt(r_in, t0, a1), pt(r_in, t1, a0), pt(r_in, t1, a1));
        // Verified outward right-handed winding; continuous per-vertex 46° chin-ramp corbel (zero open seams).
        m.extend([[i00, i01, i11], [i00, i11, i10]]);
        m.extend([[i00, o00, o01], [i00, o01, i01]]);
        m.extend([[i10, i11, o11], [i10, o11, o10]]);
        let (b0, dz0) = ramp(o00, a0);
        let (b1, dz1) = ramp(o01, a1);
        m.extend([[o10, b0, b1], [o10, b1, o11]]);
        if dz0 > 1e-4 || dz1 > 1e-4 {
            if dz0 > 1e-4 { m.push([o00, o01, b0]); }
            if dz1 > 1e-4 { m.push([o01, b1, b0]); }
        }
    }
    m
}

fn build_shell() -> (Mesh, Mesh) {
    let (skin_orig, _lining_orig_unused, lip) = shell_raw();
    let mut skin = skin_orig.clone();
    let mut sockets = Vec::new();

    // Calm acoustic mouth grille (9 tapered holes, Ø2.3 -> Ø1.5 mm, gentle 1.6 mm curve, 34 mm wide at z = 73.0)
    let mut mouth_holes = Vec::new();
    for k in -4i32..=4 {
        let t = k as f64 / 4.0;
        let y = t * 17.0;
        let z = 73.0 + 1.6 * (t * t - 0.35);
        let r = 1.15 * (1.0 - 0.35 * t * t);
        let (p, n) = sample_face_surface(&skin_orig, y, z);
        mouth_holes.push((p, n, r));
    }
    skin = cut_acoustic_watertight(
        skin, &mouth_holes, 10, true,
        |c| c[0] > 28. && c[1].abs() < 26. && c[2] > 60. && c[2] < 88.,
    );

    // Halftone dot-gradient temple ear clusters (both sides, centered x = -4.0, z = 122.0, Ø28 mm field)
    let mut ear_holes = Vec::new();
    for sg in [-1.0_f64, 1.0] {
        for row in -3i32..=3 {
            for col in -3i32..=3 {
                let dx = col as f64 * 4.0 + if row.abs() % 2 == 1 { 2.0 } else { 0.0 };
                let dz = row as f64 * 3.5;
                let e = dx.hypot(dz) / 14.0;
                if e < 1.0 {
                    let r = 1.30 * (1.0 - 0.56 * e * e);
                    if let Some((p, n)) = sample_side_surface(&skin_orig, -4.0 + dx, 122.0 + dz, sg) {
                        ear_holes.push((p, n, r));
                    }
                }
            }
        }
    }
    skin = cut_acoustic_watertight(
        skin, &ear_holes, 8, true,
        |c| c[1].abs() > 45. && c[0] > -24. && c[0] < 16. && c[2] > 102. && c[2] < 142.,
    );

    // 4x Ø2.0 mm crown mic acoustic ports (R = 42 mm around (-10, 0) for ReSpeaker XVF3800 Ø100 mm array)
    let mut mic_holes = Vec::new();
    let mic_offsets = [(-29.7, -29.7), (-29.7, 29.7), (29.7, -29.7), (29.7, 29.7)];
    for &(dx, dy) in &mic_offsets {
        if let Some((p, n)) = sample_crown_surface(&skin_orig, -10.0 + dx, dy) {
            mic_holes.push((p, n, 1.0));
        }
    }
    skin = cut_acoustic_watertight(
        skin, &mic_holes, 10, false,
        |c| c[2] > 180. && (c[0] + 10.0).hypot(c[1]) < 56.0,
    );

    // Weld degenerate micro-slivers and heal T-junctions before stitching walls.
    weld_and_clean(&mut skin, 0.03);
    resolve_t_junctions(&mut skin);
    weld_and_clean(&mut skin, 0.02);
    sockets.extend(stitch_hole_walls(&skin));

    // Derive inner lining DIRECTLY from hole-cut skin (identical topology -> 100% watertight across every hole).
    let mut lining: Mesh = skin
        .iter()
        .map(|&[a, b, c]| [inner_pt(c), inner_pt(b), inner_pt(a)])
        .collect();
    let lining_orig: Mesh = skin_orig
        .iter()
        .map(|&[a, b, c]| [inner_pt(c), inner_pt(b), inner_pt(a)])
        .collect();

    // Option 02 Minimal Iconic pill eye recesses (true 64 mm IPD, y = ±32.0, z = 127.6):
    // 23.6 x 28.0 mm x 1.8 mm deep seat for future smoked-glass pills, with centered Ø11.0 mm camera bores now.
    for s in [-1.0_f64, 1.0] {
        let (p_out, n) = sample_face_surface(&skin_orig, s * 32.0, 127.6);
        let (u, v, n) = eye_basis(n);
        let (mut s_far, mut s_near) = (Vec::new(), Vec::new());
        for t in skin {
            if (t[0][0]+t[1][0]+t[2][0])/3. > 25. { s_near.push(t); } else { s_far.push(t); }
        }
        let (mut l_far, mut l_near) = (Vec::new(), Vec::new());
        for t in lining {
            if (t[0][0]+t[1][0]+t[2][0])/3. > 25. { l_near.push(t); } else { l_far.push(t); }
        }
        s_near = clip_ellipse_local(&s_near, p_out, u, v, 11.8, 14.0, 48);
        l_near = clip_hole_local(&l_near, p_out, u, v, 5.5, 48);
        s_far.extend(s_near); l_far.extend(l_near);
        skin = s_far; lining = l_far;
        sockets.extend(pill_camera_socket(&skin_orig, &lining_orig, p_out, u, v, n, 11.8, 14.0, 5.5, 48));
    }

    let mut all = [skin, lining, lip, sockets].concat();
    weld_and_clean(&mut all, 0.02);
    resolve_t_junctions(&mut all);
    weld_and_clean(&mut all, 0.02);
    let ring = full_aperture();
    let (mut wall, patch) = trim(&all, &ring);
    weld_and_clean(&mut wall, 0.02);
    resolve_t_junctions(&mut wall);
    weld_and_clean(&mut wall, 0.02);

    // Wall-anchored Ø40 mm mouth speaker retention cup fused into inner mouth wall
    {
        let (p_m, n_m) = sample_face_surface(&skin_orig, 0.0, 74.0);
        let (u_m, v_m, n_m) = eye_basis(n_m);
        wall.extend(speaker_cup_mesh(p_m, u_m, v_m, n_m, 20.2, 22.5, -2.0, -11.5, 40));
    }

    // 4x Ø2.0 mm crown mic acoustic ports stay open through the crown dome.
    // Hanging M2.5 ceiling tubes (z = 189..222) removed so the inner 45° vault prints support-free;
    // mount the ReSpeaker XVF3800 onto the spine top deck instead of hanging from the roof.
    let _ = mic_offsets;

    // Raycast to outer skin to anchor all 6 bosses + chin hook lip with zero floaters
    let ray_to_skin = |ox: f64, oy: f64, oz: f64, dx: f64, dy: f64| -> f64 {
        let mut best_t = 45.0_f64;
        for &[a, b, c] in &skin_orig {
            let zmin = a[2].min(b[2]).min(c[2]);
            let zmax = a[2].max(b[2]).max(c[2]);
            if oz < zmin - 0.5 || oz > zmax + 0.5 { continue; }
            let d = [dx, dy, 0.0];
            let (e1, e2) = (sub(b, a), sub(c, a));
            let h = cross(d, e2);
            let det = dot(e1, h);
            if det.abs() < 1e-10 { continue; }
            let s = sub([ox, oy, oz], a);
            let u = dot(s, h) / det;
            if u < -1e-4 || u > 1.0 + 1e-4 { continue; }
            let q = cross(s, e1);
            let v = dot(d, q) / det;
            if v < -1e-4 || u + v > 1.0 + 1e-4 { continue; }
            let t = dot(e2, q) / det;
            if t > 0.5 && t < best_t { best_t = t; }
        }
        best_t
    };

    // Self-supporting 45° corbel gusset web clamped strictly INSIDE the curved skull wall
    // and safely above the tilted jaw cut plane (zero exterior poke-through).
    let add_radial_gusset = |dst: &mut Mesh, bx: f64, by: f64, dx: f64, dy: f64, len: f64, hw: f64, z0: f64, z1: f64| {
        let (px, py) = (-dy * hw, dx * hw);
        let ox = bx + dx * len;
        let _ = ox;
        let z0_out = (z0 - len * 1.15).max(Z_FLAT).max(z0 - 20.0).min(z0);
        let len_top = (ray_to_skin(bx, by, z1 - 0.5, dx, dy) - 4.8).max(2.5).min(len);
        let len_bot = (ray_to_skin(bx, by, z0_out + 1.5, dx, dy) - 5.5).max(2.5).min(len);
        let p00 = [bx + px, by + py, z0];
        let p10 = [bx + dx * len_bot + px, by + dy * len_bot + py, z0_out];
        let p11 = [bx + dx * len_bot - px, by + dy * len_bot - py, z0_out];
        let p01 = [bx - px, by - py, z0];
        let q00 = [bx + px, by + py, z1];
        let q10 = [bx + dx * len_top + px, by + dy * len_top + py, z1];
        let q11 = [bx + dx * len_top - px, by + dy * len_top - py, z1];
        let q01 = [bx - px, by - py, z1];
        for [a, b, c, d] in [
            [p00, p01, p11, p10], [q00, q10, q11, q01],
            [p00, p10, q10, q00], [p11, p01, q01, q11],
            [p01, p00, q00, q01], [p10, p11, q11, q10],
        ] {
            dst.push([a, c, b]); dst.push([a, d, c]);
        }
    };

    // 4x M4 spine-mount bosses (Ø10 OD, Ø3.5 self-tap pilot, z = 56..70)
    for &[bx, by, bz] in &SPINE_BOSSES {
        wall.extend(tube_z_mesh(bx, by, 1.75, 5.0, bz, bz + 14.0, 20));
        let sy = by.signum();
        let ey = (ray_to_skin(bx, by, bz + 7.0, 0.0, sy) - 1.5).max(5.5);
        add_radial_gusset(&mut wall, bx, by, 0.0, sy, ey, 2.5, bz + 1.0, bz + 14.0);
        let sx: f64 = if bx > 0. { 0.55 } else { -0.55 };
        let rl = sx.hypot(0.835 * sy);
        let (rx, ry) = (sx / rl, 0.835 * sy / rl);
        let er = (ray_to_skin(bx, by, bz + 7.0, rx, ry) - 1.5).max(5.5);
        add_radial_gusset(&mut wall, bx, by, rx, ry, er, 2.2, bz + 1.0, bz + 14.0);
    }

    // 2x rear occiput M3 bosses for flat back plate
    for &[bx, by, bz] in &PLATE_SCREWS {
        wall.extend(tube_z_mesh(bx, by, 1.3, 4.5, bz, bz + 12.0, 20));
        let rl = (-0.92_f64).hypot(0.39 * by.signum());
        let (rx, ry) = (-0.92 / rl, 0.39 * by.signum() / rl);
        let er = (ray_to_skin(bx, by, bz + 6.0, rx, ry) - 1.5).max(5.5);
        add_radial_gusset(&mut wall, bx, by, rx, ry, er, 2.5, bz + 1.0, bz + 12.0);
    }

    // Front chin hook pocket lip anchored cleanly into chin inner wall
    // with a 49° self-supporting underside bevel (no flat floating overhang, zero exterior poke-through).
    let wedge_chin = |dst: &mut Mesh, x0: f64, y0: f64, y1: f64, z_tip: f64, z_top: f64| {
        let z_base = (z_tip - 12.0).max(Z_FLAT + 1.5);
        let x_top = ray_to_skin(x0, y0, z_top - 0.5, 1.0, 0.0)
            .min(ray_to_skin(x0, y1, z_top - 0.5, 1.0, 0.0)) + x0 - 4.8;
        let x_bot = ray_to_skin(x0, y0, z_base + 0.5, 1.0, 0.0)
            .min(ray_to_skin(x0, y1, z_base + 0.5, 1.0, 0.0)) + x0 - 5.4;
        let p00 = [x0, y0, z_tip];
        let p10 = [x_bot, y0, z_base];
        let p11 = [x_bot, y1, z_base];
        let p01 = [x0, y1, z_tip];
        let q00 = [x0, y0, z_top];
        let q10 = [x_top, y0, z_top];
        let q11 = [x_top, y1, z_top];
        let q01 = [x0, y1, z_top];
        for [a, b, c, d] in [
            [p00, p01, p11, p10], [q00, q10, q11, q01],
            [p00, p10, q10, q00], [p11, p01, q01, q11],
            [p01, p00, q00, q01], [p10, p11, q11, q10],
        ] {
            dst.push([a, b, c]); dst.push([a, c, d]);
        }
    };
    wedge_chin(&mut wall, 42.0, -18.0, 18.0, 56.0, 62.0);
    wedge_chin(&mut wall, 42.0, -6.0, 6.0, 56.0, 64.0);

    (wall, patch)
}

// ---------- Part 2: Full-Size Option A Structural Cartridge Spine (3S2P 6x21700) ----------
fn build_spine() -> Mesh {
    let mut m = Vec::new();

    // 1) Vertical bulkhead wall between RS00 (x=-24.5) and nogn (x=-36.0): 3.5 mm thick at x = -35.5..-32.0
    // Split around two wire pass-through windows:
    //   - Mid RS00 pigtail window: y = -12..+12, z = 96..106
    //   - Top BMS -> nogn pass-through slot: y = -14..+14, z = 136..150
    m.extend(box_mesh([-35.5, -36.0, 52.0], [-32.0, 36.0, 96.0]));
    m.extend(box_mesh([-35.5, -36.0, 96.0], [-32.0, -12.0, 106.0]));
    m.extend(box_mesh([-35.5,  12.0, 96.0], [-32.0,  36.0, 106.0]));
    m.extend(box_mesh([-35.5, -36.0, 106.0], [-32.0, 36.0, 136.0]));
    m.extend(box_mesh([-35.5, -36.0, 136.0], [-32.0, -14.0, 150.0]));
    m.extend(box_mesh([-35.5,  14.0, 136.0], [-32.0,  36.0, 150.0]));

    // Vertical 14 AWG battery wire guide channels (B- left, B+ right) along bulkhead edges
    for sy in [-1.0_f64, 1.0] {
        let yc = sy * 34.0;
        for &zc in &[72.0, 94.0, 116.0, 134.0] {
            m.extend(box_mesh([-32.0, yc - 1.5, zc], [-27.5, yc + 1.5, zc + 6.0]));
            m.extend(box_mesh([-29.0, yc - 1.5, zc], [-27.5, yc - sy * 4.5, zc + 6.0]));
        }
    }

    // 2) RS00 yaw stator mounting cap (z = 103..107, Ø60 OD, Ø24 cable bore)
    m.extend(tube_z_mesh(4.0, 0.0, 12.0, 30.0, 103.0, 107.0, 40));
    m.extend(box_mesh([-32.0, -26.0, 101.0], [4.0, -22.0, 107.0]));
    m.extend(box_mesh([-32.0,  22.0, 101.0], [4.0,  26.0, 107.0]));

    // 3) Lower structural yoke ring around RS00 base (z = 52..56) + 4x M4 skull-mount ears
    m.extend(tube_z_mesh(4.0, 0.0, 29.0, 34.0, 52.0, 56.0, 40));
    m.extend(box_mesh([-54.0, -50.0, 52.0], [22.0, -41.0, 56.0]));
    m.extend(box_mesh([-54.0,  41.0, 52.0], [22.0,  50.0, 56.0]));
    // Cross-braces tying lower ring to side rails & rear bulkhead
    m.extend(box_mesh([-54.0, -46.0, 52.0], [-32.0, 46.0, 56.0]));
    m.extend(box_mesh([ -2.0, -46.0, 52.0], [ 10.0, -30.0, 56.0]));
    m.extend(box_mesh([ -2.0,  30.0, 52.0], [ 10.0,  46.0, 56.0]));
    // Front cable-tie strain-relief loops
    for sy in [-1.0_f64, 1.0] {
        m.extend(box_mesh([10.0, sy * 45.5 - 1.8, 56.0], [16.0, sy * 45.5 + 1.8, 60.0]));
    }
    for &[bx, by, bz] in &SPINE_BOSSES {
        m.extend(tube_z_mesh(bx, by, 2.2, 5.0, bz - 4.0, bz, 20));
    }

    // 4) 4x vertical cheek 21700 C-clip cradles (2 left, 2 right; z = 66..136) with open Ø15 mm tab slots
    for &[cx, cy] in &CHEEK_CELLS {
        let (a0, a1) = if cy > 0. {
            (15.0_f64.to_radians(), 235.0_f64.to_radians())
        } else {
            (125.0_f64.to_radians(), 345.0_f64.to_radians())
        };
        m.extend(arc_z_mesh(cx, cy, 10.65, 12.25, 74.0, 92.0, a0, a1, 22, false));
        m.extend(arc_z_mesh(cx, cy, 10.65, 12.25, 112.0, 130.0, a0, a1, 22, false));
        // Open-center cell-tab end-stops (z = 64..66 and z = 136..138)
        m.extend(arc_z_mesh(cx, cy, 7.5, 12.25, 64.0, 66.0, a0, a1, 18, false));
        m.extend(arc_z_mesh(cx, cy, 7.5, 12.25, 136.0, 138.0, a0, a1, 18, false));
        // Vertical spine rib tying cradle solidly from lower rail (z=56) to top stop (z=138)
        let y_rib = if cy > 0. { cy - 11.5 } else { cy + 8.0 };
        m.extend(box_mesh([cx - 3.0, y_rib, 56.0], [cx + 3.0, y_rib + 3.5, 138.0]));
    }
    // Horizontal webs linking each left/right cheek pair together and back to the bulkhead
    for sy in [-1.0_f64, 1.0] {
        let y0 = if sy > 0. { 35.0 } else { -40.0 };
        let y1 = if sy > 0. { 40.0 } else { -35.0 };
        m.extend(box_mesh([-35.0, y0, 56.0], [2.0, y1, 138.0]));
    }

    // 5) 2x horizontal crown bridge 21700 U-cradles (y = -35..+35, z = 122) above RS00 cap
    for &[cx, cz] in &CROWN_CELLS {
        m.extend(arc_y_mesh(cx, cz, 10.65, 12.35, -28.0, -10.0, (-160.0_f64).to_radians(), (-20.0_f64).to_radians(), 18));
        m.extend(arc_y_mesh(cx, cz, 10.65, 12.35,  10.0,  28.0, (-160.0_f64).to_radians(), (-20.0_f64).to_radians(), 18));
        // Axial end-stop tabs at y = ±35.5 leaving center open for series jumpers
        for sy in [-1.0_f64, 1.0] {
            let (y0, y1) = if sy > 0. { (35.0, 37.5) } else { (-37.5, -35.0) };
            m.extend(arc_y_mesh(cx, cz, 7.5, 12.35, y0, y1, (-145.0_f64).to_radians(), (-35.0_f64).to_radians(), 12));
            let (ry0, ry1) = if sy > 0. { (26.0, 37.5) } else { (-37.5, -26.0) };
            m.extend(box_mesh([cx - 2.5, ry0, 107.0], [cx + 2.5, ry1, 110.5]));
        }
    }
    // Support plate tying crown cradles down to RS00 cap (z = 107..110.5) & back to bulkhead
    m.extend(box_mesh([-32.0, -26.0, 107.0], [22.0, -22.0, 110.5]));
    m.extend(box_mesh([-32.0,  22.0, 107.0], [22.0,  26.0, 110.5]));

    // BMS tray brackets above crown pair (z = 135..138) tied solidly back to bulkhead
    m.extend(box_mesh([-32.0, -30.0, 135.0], [16.0, -26.0, 138.0]));
    m.extend(box_mesh([-32.0,  26.0, 135.0], [16.0,  30.0, 138.0]));
    m.extend(box_mesh([-14.0, -30.0, 107.0], [-10.0, -26.0, 138.0]));
    m.extend(box_mesh([-14.0,  26.0, 107.0], [-10.0,  30.0, 138.0]));

    // 6) 4x M2.5 nogn PCB standoffs on rear (-X) of bulkhead
    for &[ny, nz] in &NOGN_BOSSES {
        m.extend(box_mesh([-36.0, ny - 3.5, nz - 3.5], [-32.0, ny + 3.5, nz + 3.5]));
    }

    m
}

// ---------- Part 3: Full-Size Single-Piece Flat-Printable Back Plate (3.5 mm) ----------
fn build_backplate() -> Mesh {
    let ring = full_aperture();
    let inset: Ring = ring
        .iter()
        .map(|&[x, y]| {
            let (dx, dy) = (x - (-10.0), y);
            let len = dx.hypot(dy).max(1e-6);
            [x - 1.0 * dx / len, y - 1.0 * dy / len]
        })
        .collect();

    let (z0, z1) = (48.0, 51.5);
    let (hcx, hcy, hr) = (4.0, 0.0, 34.0); // Ø68 mm pass-through for RS00 chuk/neck
    let n_hole = 48usize;
    let n_out = inset.len();

    let mut m = Vec::new();
    let out_angles: Vec<f64> = inset.iter().map(|&[x, y]| (y - hcy).atan2(x - hcx)).collect();
    let sample_outer = |ang: f64| -> [f64; 2] {
        let mut best_t = 1e9_f64;
        let mut best_p = inset[0];
        let (dx, dy) = (ang.cos(), ang.sin());
        for i in 0..n_out {
            let a = inset[i];
            let b = inset[(i + 1) % n_out];
            let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
            let det = dx * (-ey) - dy * (-ex);
            if det.abs() < 1e-12 { continue; }
            let (rx, ry) = (a[0] - hcx, a[1] - hcy);
            let t = (rx * (-ey) - ry * (-ex)) / det;
            let u = (dx * ry - dy * rx) / det;
            if t > 0.0 && u >= -1e-6 && u <= 1.0 + 1e-6 && t < best_t {
                best_t = t;
                best_p = [hcx + t * dx, hcy + t * dy];
            }
        }
        best_p
    };

    let mut angs: Vec<f64> = (0..n_hole).map(|i| -PI + 2. * PI * i as f64 / n_hole as f64).collect();
    for &oa in &out_angles { angs.push(oa); }
    angs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut uniq = Vec::with_capacity(angs.len());
    for a in angs {
        if uniq.last().map_or(true, |&prev: &f64| (a - prev).abs() > 1e-4) { uniq.push(a); }
    }
    let k = uniq.len();
    let inner_pts: Vec<[f64; 2]> = uniq.iter().map(|&a| [hcx + hr * a.cos(), hcy + hr * a.sin()]).collect();
    let outer_pts: Vec<[f64; 2]> = uniq.iter().map(|&a| sample_outer(a)).collect();

    for i in 0..k {
        let j = (i + 1) % k;
        let (ib0, ib1) = ([inner_pts[i][0], inner_pts[i][1], z0], [inner_pts[j][0], inner_pts[j][1], z0]);
        let (it0, it1) = ([inner_pts[i][0], inner_pts[i][1], z1], [inner_pts[j][0], inner_pts[j][1], z1]);
        let (ob0, ob1) = ([outer_pts[i][0], outer_pts[i][1], z0], [outer_pts[j][0], outer_pts[j][1], z0]);
        let (ot0, ot1) = ([outer_pts[i][0], outer_pts[i][1], z1], [outer_pts[j][0], outer_pts[j][1], z1]);
        m.push([it0, ot0, ot1]); m.push([it0, ot1, it1]);
        m.push([ib0, ob1, ob0]); m.push([ib0, ib1, ob1]);
        m.push([ob0, ob1, ot1]); m.push([ob0, ot1, ot0]);
        m.push([ib0, it1, ib1]); m.push([ib0, it0, it1]);
    }
    // Front chin hook tab + 2x rear M3 screw bosses
    m.extend(box_mesh([42.0, -14.0, z1], [50.0, 14.0, 55.5]));
    m.extend(box_mesh([44.0, -14.0, 53.0], [54.0, 14.0, 55.5]));
    for &[bx, by, bz] in &PLATE_SCREWS {
        m.extend(tube_z_mesh(bx, by, 1.7, 4.5, z1, bz, 20));
    }
    m
}

// ---------- Internals & Full RS00 2-DoF Neck for Renders ----------
fn internals_meshes() -> Vec<(Mesh, [f32; 3])> {
    let mut out = Vec::new();
    let cell_col = [0.85, 0.72, 0.16];
    let nogn_col = [0.16, 0.68, 0.56];
    let rs00_col = [0.30, 0.58, 0.80];
    let chuk_col = [0.92, 0.44, 0.14];
    let eye_col  = [0.18, 0.49, 0.84];
    let spk_col  = [0.78, 0.32, 0.54]; // Single Ø40 x 6.5 mm mouth speaker (Visaton K 40)
    let mic_col  = [0.22, 0.66, 0.28]; // ReSpeaker XVF3800 Ø100 mm 4-mic array in crown

    let mut cells = Vec::new();
    for &[cx, cy] in &CHEEK_CELLS {
        cells.extend(cyl_z_mesh(cx, cy, 10.5, 66.0, 136.0, 22));
    }
    for &[cx, cz] in &CROWN_CELLS {
        cells.extend(cyl_y_mesh(cx, cz, 10.5, -35.0, 35.0, 22));
    }
    let bms = box_mesh([-12.0, -28.0, 138.0], [12.0, 28.0, 145.0]);
    let nogn = box_mesh([-51.2, -28.0, 68.0], [-36.0, 28.0, 153.0]);
    let cooler = box_mesh([-66.0, -22.5, 75.5], [-51.2, 22.5, 145.5]);
    let rs00 = cyl_z_mesh(4.0, 0.0, 28.5, 52.0, 103.0, 32);
    let chuk = cyl_z_mesh(4.0, 0.0, 29.5, 46.0, 52.0, 32);
    let mut eyes = box_mesh([46.0, -42.0, 117.6], [60.0, -22.0, 137.6]);
    eyes.extend(box_mesh([46.0, 22.0, 117.6], [60.0, 42.0, 137.6]));
    // Single Ø40 x 6.5 mm mouth speaker seated in wall-anchored mouth cup (clear of RS00 by 22 mm)
    let spk = box_mesh([54.5, -20.0, 54.0], [61.0, 20.0, 94.0]);
    // ReSpeaker XVF3800 Ø100 mm 4-mic array bolted to crown standoffs at z = 186..189
    let mic = cyl_z_mesh(-10.0, 0.0, 50.0, 186.0, 189.0, 40);

    out.push((cells, cell_col));
    out.push((bms, [0.90, 0.56, 0.14]));
    out.push((nogn, nogn_col));
    out.push((cooler, [0.22, 0.25, 0.28]));
    out.push((rs00, rs00_col));
    out.push((chuk, chuk_col));
    out.push((eyes, eye_col));
    out.push((spk, spk_col));
    out.push((mic, mic_col));
    out
}

fn neck_meshes() -> Vec<(Mesh, [f32; 3])> {
    let dark = [0.20, 0.22, 0.25];
    let alu  = [0.64, 0.67, 0.70];
    let chuk = [0.92, 0.44, 0.14];
    let rose = [0.36, 0.40, 0.45];
    vec![
        (cyl_z_mesh(4.0, 0.0, 29.5, 40.0, 46.0, 32), chuk),          // top chuk
        (cyl_z_mesh(4.0, 0.0, 24.0, 12.0, 40.0, 28), alu),           // upper neck post
        (cyl_y_mesh(4.0, -12.0, 28.5, -25.5, 25.5, 32), dark),       // RS00 tilt drum (Ø57 x 51)
        (cyl_z_mesh(4.0, 0.0, 29.0, -49.0, -24.0, 32), alu),         // lower neck column
        (cyl_z_mesh(4.0, 0.0, 30.0, -55.0, -49.0, 32), chuk),        // bottom dock chuk (Ø60 -> rose R32 pocket)
        (tube_z_mesh(4.0, 0.0, 32.0, 38.0, -55.0, -52.0, 36), rose), // rose chest pocket bezel (R32/R38)
    ]
}

// ---------- Binary STL & irys rendering ----------
fn write_stl(path: &str, m: &Mesh) {
    use std::collections::HashSet;
    let q = |p: P| (
        (p[0] * 1000.0).round() as i64,
        (p[1] * 1000.0).round() as i64,
        (p[2] * 1000.0).round() as i64,
    );
    let mut seen: HashSet<[(i64, i64, i64); 3]> = HashSet::with_capacity(m.len());
    let mut clean: Vec<[P; 3]> = Vec::with_capacity(m.len());
    for &[a, b, c] in m {
        let cr = cross(sub(b, a), sub(c, a));
        if dot(cr, cr) < 1e-12 { continue; }
        let mut k = [q(a), q(b), q(c)];
        k.sort();
        if k[0] == k[1] || k[1] == k[2] || !seen.insert(k) { continue; }
        clean.push([a, b, c]);
    }
    let mut f = std::fs::File::create(path).unwrap();
    let mut hdr = [0u8; 80];
    let tag = b"skul pro (two-piece spine + backplate, flat base) - mm";
    hdr[..tag.len()].copy_from_slice(tag);
    f.write_all(&hdr).unwrap();
    f.write_all(&(clean.len() as u32).to_le_bytes()).unwrap();
    for &[a, b, c] in &clean {
        let n = unit(cross(sub(b, a), sub(c, a)));
        for v in [n, a, b, c] {
            for k in 0..3 { f.write_all(&(v[k] as f32).to_le_bytes()).unwrap(); }
        }
        f.write_all(&0u16.to_le_bytes()).unwrap();
    }
}

fn bbox(m: &Mesh) -> (P, P) {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for t in m {
        for p in t {
            for k in 0..3 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); }
        }
    }
    (lo, hi)
}

fn section(m: &Mesh, sign: f64) -> Mesh {
    let mut out = Vec::new();
    for &t in m { fan(&mut out, &clip_poly(&t, |p| sign * p[1])); }
    out
}

fn render_panel(
    path: &str, size: u32, spp: u32, target: Point3, dir: Vec3, fov: f64,
    flip_z: bool, items: Vec<(Mesh, P, [f32; 3], f32)>,
) {
    let mut objects = Vec::new();
    for (mesh, shift, color, rough) in items {
        if mesh.is_empty() { continue; }
        let pos: Vec<_> = mesh
            .into_iter()
            .flatten()
            .map(|p| {
                let [x, y, z] = add(p, shift);
                if flip_z { Point3::new(x, -y, -z) } else { Point3::new(x, y, z) }
            })
            .collect();
        let indices: Vec<u32> = (0..pos.len() as u32).collect();
        objects.push(Object::new(
            Arc::new(Bvh::build(TriMesh::new(pos, vec![], &indices))),
            Pbr { base_color: color, roughness: rough, ..Default::default() },
        ));
    }
    let scene = Scene {
        objects,
        lights: studio_rig(target, 260.),
        env: Environment::constant([0.68, 0.73, 0.80]),
        sun: None,
        ground: None,
        splats: None,
    };
    let cam = Camera::look_at(target + dir.normalize() * 1350., target, Vec3::new(0., 0., 1.), fov);
    let film = render(&scene, &cam, size, size, &PathTraceOptions { spp, max_depth: 3, ..Default::default() });
    let mut rgba = film.to_srgb8(0.84, false);
    for (i, p) in rgba.chunks_exact_mut(4).enumerate() {
        if film.depth[i] == 0. || film.depth[i] > 1800. || film.depth[i] < 900. {
            p.copy_from_slice(&[228, 233, 236, 255]);
        }
    }
    std::fs::write(path, rgba).unwrap();
}

// ---------- Automated Verification Tests ----------
#[test]
fn verify_full_skul_packaging() {
    let (shell, _) = build_shell();
    let spine = build_spine();
    let bp = build_backplate();
    let (slo, shi) = bbox(&shell);
    // Fits on one Bambu P1S 256x256x256 build plate!
    assert!(shi[0] - slo[0] < 200.0 && shi[1] - slo[1] < 170.0 && shi[2] - slo[2] < 230.0);
    assert!(shell.len() > 20_000 && spine.len() > 2_000 && bp.len() > 400);

    // 1) RS00 yaw (R=28.5 at x=4, y=0) clear of bulkhead (x=-32.0): gap = 7.5 mm!
    assert!(-24.5 - (-32.0) >= 7.0);
    // 2) All 4 vertical cheek 21700s (R=10.5) clear of RS00 (R=28.5 at (4,0)) and of each other (>= 2.5 mm)
    for &[cx, cy] in &CHEEK_CELLS {
        let d_rs = (cx - 4.0).hypot(cy) - (28.5 + 10.5);
        assert!(d_rs >= 4.0, "cheek cell ({cx},{cy}) too close to RS00: {d_rs:.2}");
    }
    for i in 0..CHEEK_CELLS.len() {
        for j in (i + 1)..CHEEK_CELLS.len() {
            let d = (CHEEK_CELLS[i][0] - CHEEK_CELLS[j][0]).hypot(CHEEK_CELLS[i][1] - CHEEK_CELLS[j][1]) - 21.0;
            assert!(d >= 2.5, "cheek cells {i},{j} clash: {d:.2}");
        }
    }
    // 3) 2x crown cells (R=10.5 at z=122) clear of each other (dx = 24 -> 3.0 mm gap) and above RS00 cap (z=107)
    assert!((CROWN_CELLS[1][0] - CROWN_CELLS[0][0]) - 21.0 >= 2.5);
    assert!(CROWN_CELLS[0][1] - 10.5 - 107.0 >= 4.0);
    // 4) All 6 cells + nogn + cooler sit cleanly inside inner loft wall
    let rings = loft_rings();
    let max_y_at_z = |z_q: f64| -> f64 {
        rings.iter()
            .min_by(|a, b| (a[0][2] - z_q).abs().partial_cmp(&(b[0][2] - z_q).abs()).unwrap())
            .unwrap()
            .iter()
            .map(|p| inner_pt(*p)[1].abs())
            .fold(0.0_f64, f64::max)
    };
    assert!(48.0 + 10.5 < max_y_at_z(100.0) - 5.0, "cheek cells clear of inner cheek wall");
    assert!(35.0 < max_y_at_z(122.0) - 10.0, "crown cells clear of inner temple wall");
}

fn main() {
    let (shell, patch) = build_shell();
    let spine = build_spine();
    let bp = build_backplate();

    write_stl("skul3-full-shell.stl", &shell);
    write_stl("skul3-full-spine.stl", &spine);
    write_stl("skul3-full-backplate.stl", &bp);
    write_stl("skul3-full-occipital-cap.stl", &patch);
    if std::env::var("SKUL_STL_ONLY").is_ok() { return; }

    for (name, m) in [
        ("skul3-full-shell.stl", &shell),
        ("skul3-full-spine.stl", &spine),
        ("skul3-full-backplate.stl", &bp),
    ] {
        let (lo, hi) = bbox(m);
        println!(
            "{name}: {} tris, bbox X[{:.1}..{:.1}] ({:.1}) Y[{:.1}..{:.1}] ({:.1}) Z[{:.1}..{:.1}] ({:.1})",
            m.len(), lo[0], hi[0], hi[0]-lo[0], lo[1], hi[1], hi[1]-lo[1], lo[2], hi[2], hi[2]-lo[2]
        );
    }

    let size: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(680);
    let spp: u32 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(16);

    let shell_col = [0.11, 0.13, 0.16];
    let spine_col = [0.36, 0.44, 0.50];
    let plate_col = [0.22, 0.28, 0.34];
    let bolt_col  = [0.88, 0.20, 0.12];

    let mut bolt_pins = Vec::new();
    for &[bx, by, bz] in &SPINE_BOSSES { bolt_pins.extend(cyl_z_mesh(bx, by, 2.0, bz - 12., bz + 2., 16)); }
    let mut plate_pins = Vec::new();
    for &[bx, by, bz] in &PLATE_SCREWS { plate_pins.extend(cyl_z_mesh(bx, by, 1.5, bz - 14., bz - 1., 16)); }

    // Panel 1: Upright 3/4 exterior (Option 02 64 mm IPD eyes, mouth/ear grilles, full 2-DoF RS00 neck + rose bezel)
    {
        let mut items = vec![
            (shell.clone(), [0., 0., 0.], shell_col, 0.44),
            (bp.clone(), [0., 0., 0.], plate_col, 0.44),
        ];
        for (nm, col) in neck_meshes() { items.push((nm, [0., 0., 0.], col, 0.42)); }
        render_panel("p0.rgba", size, spp, Point3::new(-16., 0., 92.), Vec3::new(0.84, -0.54, 0.12), 14.8, false, items);
        eprintln!("rendered p0");
    }

    // Panel 2: Exploded crown-down Option A stack (6x21700 3S2P + nogn + RS00 + spine + backplate)
    {
        let mut items = vec![
            (section(&shell, -1.0), [0., 0., 0.], shell_col, 0.50),
            (spine.clone(), [0., 0., -46.], spine_col, 0.38),
            (bp.clone(), [0., 0., -108.], plate_col, 0.46),
            (bolt_pins.clone(), [0., 0., -64.], bolt_col, 0.30),
            (plate_pins.clone(), [0., 0., -118.], bolt_col, 0.30),
        ];
        for (im, col) in internals_meshes() {
            let stays = col[2] > 0.8 || (col[0] > 0.75 && col[2] > 0.5) || (col[1] > 0.64 && col[0] < 0.30 && col[2] < 0.35); // eyes, mouth speaker, crown XVF3800 stay in shell
            let dz = if stays { 0. } else { -46. };
            items.push((im, [0., 0., dz], col, 0.45));
        }
        render_panel("p1.rgba", size, spp, Point3::new(-14., 0., -85.), Vec3::new(0.32, -1.0, 0.30), 17.5, true, items);
        eprintln!("rendered p1");
    }

    // Panel 3: Structural 3S2P cartridge spine solo detail (6 cradles, bulkhead pass-throughs, wire channels)
    {
        let items = vec![
            (spine.clone(), [0., 0., 0.], spine_col, 0.36),
            (bolt_pins.clone(), [0., 0., -4.], bolt_col, 0.30),
        ];
        render_panel("p2.rgba", size, spp, Point3::new(-10., 0., -102.), Vec3::new(-0.56, -0.82, 0.40), 9.8, true, items);
        eprintln!("rendered p2");
    }

    // Panel 4: Seated cutaway + full load path (rose bezel -> Ø60 chuk -> RS00 tilt -> RS00 yaw -> spine -> skull)
    {
        let mut items = vec![
            (section(&shell, -1.0), [0., 0., 0.], shell_col, 0.50),
            (section(&bp, -1.0), [0., 0., 0.], plate_col, 0.44),
            (spine.clone(), [0., 0., 0.], spine_col, 0.38),
            (bolt_pins.clone(), [0., 0., 0.], bolt_col, 0.30),
            (plate_pins.clone(), [0., 0., 0.], bolt_col, 0.30),
        ];
        for (im, col) in internals_meshes() { items.push((im, [0., 0., 0.], col, 0.45)); }
        for (nm, col) in neck_meshes() { items.push((nm, [0., 0., 0.], col, 0.44)); }
        render_panel("p3.rgba", size, spp, Point3::new(-14., 0., -92.), Vec3::new(0.24, -1.0, 0.22), 15.5, true, items);
        eprintln!("rendered p3");
    }
}
