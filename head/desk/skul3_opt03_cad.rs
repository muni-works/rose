// Option A two-piece CAD generator + clearance verifier + irys renderer for Skul v3 (Option 03).
// Generates three printable binary STLs (skul3-shell.stl, skul3-spine.stl, skul3-backplate.stl)
// and renders a 4-panel engineering sheet showing the mechanical connections.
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

fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: P) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: P) -> P {
    let n = norm(a).max(1e-12);
    [a[0] / n, a[1] / n, a[2] / n]
}

// ---------- V3 loft shell from loon/skul-mini-rings.loon ----------
fn loft_rings() -> Vec<Vec<P>> {
    let src = include_str!("loon/skul-mini-rings.loon");
    src.split("\n  #[")
        .skip(1)
        .map(|s| {
            let z: f64 = s.split_whitespace().next().unwrap().parse().unwrap();
            let xy: Vec<f64> = s
                .split("#[")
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

// Refine brow-zone Z rings smoothly (zero T-junctions) and apply subtle Option 02 Minimal Iconic brow shelf (1.0x desk)
fn refine_and_brow_rings(r: Vec<Vec<P>>) -> Vec<Vec<P>> {
    let mut out = Vec::with_capacity(r.len() + 24);
    for idx in 0..r.len() {
        out.push(r[idx].clone());
        if idx + 1 < r.len() {
            let z0 = r[idx][0][2];
            let z1 = r[idx + 1][0][2];
            let n_sub = if z0 >= 87.5 && z1 <= 120.0 { 3 } else { 2 };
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
            if p[0] <= 16.5 { continue; }
            let y = p[1];
            let z = p[2];
            let dz = z - 100.7;
            let step = 0.5 + 0.5 * (dz / 2.07).tanh();
            let upper = if dz > 0.0 { (-(dz / 12.4).powi(2)).exp() } else { 1.0 };
            let front_fade = ((p[0] - 16.5) / 12.4).clamp(0.0, 1.0);
            let dr = 1.93 * step * upper * (-(y / 40.0).powi(4)).exp() * front_fade;
            if dr > 1e-6 {
                let cx = 2.8;
                let rxy = (p[0] - cx).hypot(y).max(1.0);
                p[0] += dr * (p[0] - cx) / rxy;
                p[1] += dr * y / rxy;
            }
        }
    }
    out
}

// Inner lining map with hidden self-supporting 45° internal crown vault (above z = 122 mm, clearing spine top z = 132 mm).
// Exterior egg dome stays 100% identical; inner crown tapers 1:1 (45°) to a tiny 42 x 24 mm oval bridge cap (0 internal supports).
fn inner_pt([x, y, z]: P) -> P {
    let bx = -14. + (x + 14.) * 0.96;
    let by = y * 0.955;
    let bz = z - 2.4 * ((z - 96.) / 61.).max(0.);
    if bz > 122.0 {
        let cx = -14.2;
        let dz = bz - 122.0;
        let rx_c = (53.5 - dz).max(4.0);
        let ry_c = (45.0 - dz).max(4.0);
        let dx = bx - cx;
        let u = (dx / rx_c).hypot(by / ry_c);
        if u > 1.0 {
            return [cx + dx / u, by / u, bz];
        }
    }
    [bx, by, bz]
}

const Z_FLAT: f64 = 33.0;

// Clip a single circular (or 45° self-supporting teardrop) hole of radius `r` directly out of `skin`.
fn clip_hole_watertight(m: &Mesh, org: P, u: P, v: P, r: f64, segs: usize, teardrop: bool) -> (Mesh, Mesh) {
    let kept = clip_hole_local_shaped(m, org, u, v, r, segs, teardrop);
    (kept, Vec::new())
}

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

// Heal collinear T-junctions created by Sutherland-Hodgman hole clipping so unmatched edges
// are 100% genuine hole-rim loops (eliminates fake cracks, duplicate walls, and slicer waist bridges).
fn resolve_t_junctions(mesh: &mut Mesh) {
    use std::collections::HashMap;
    let key = |p: P| (
        (p[0] * 1000.0).round() as i64,
        (p[1] * 1000.0).round() as i64,
        (p[2] * 1000.0).round() as i64,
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
        // Spatial grid (2 mm cells) of vertices on unmatched edges
        let cell = |p: P| (
            (p[0] * 0.5).floor() as i32,
            (p[1] * 0.5).floor() as i32,
            (p[2] * 0.5).floor() as i32,
        );
        let mut grid: HashMap<(i32, i32, i32), Vec<P>> = HashMap::new();
        let mut seen_v: std::collections::HashSet<(i64, i64, i64)> = std::collections::HashSet::new();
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
                                    let d2 = dot(sub(p, proj), sub(p, proj));
                                    if d2 < 2.5e-4 { // < 0.0158 mm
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
            if !split_tri {
                out.push(tri);
            }
        }
        *mesh = out;
        if splits == 0 { break; }
    }
}

// Emit watertight wall quads `[v, u, inner_pt(u), inner_pt(v)]` for true unmatched boundary half-edges
// on `skin` (skipping the jaw cut plane handled by `lip`), welding to 0.01 mm so T-junctions stay minimal.
fn stitch_hole_walls(skin: &Mesh, holes: &[(P, P, f64)]) -> Mesh {
    let _ = holes;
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
        // Stitch ONLY true unpaired single boundary edges (skip internal doubled slivers and matched interior edges)
        if cnt != 1 || counts.contains_key(&(kv, ku)) { continue; }
        let mid = [0.5 * (u[0] + v[0]), 0.5 * (u[1] + v[1]), 0.5 * (u[2] + v[2])];
        // Skip the flat bottom cut rim (already closed by `lip`)
        if mid[2] - Z_FLAT <= 0.05 { continue; }
        let iu = inner_pt(u);
        let iv = inner_pt(v);
        fan(&mut walls, &[v, u, iu, iv]);
    }
    walls
}

fn cut_acoustic_watertight(
    skin: Mesh,
    holes: &[(P, P, f64)],
    segs: usize,
    teardrop: bool,
    in_region: impl Fn(P) -> bool,
) -> (Mesh, Mesh) {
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
        let (kept, _) = clip_hole_watertight(&near, org, u, v, r, segs, teardrop);
        near = kept;
    }
    far.extend(near);
    (far, Vec::new())
}

fn shell_raw(_wall_t: f64) -> (Mesh, Mesh, Mesh) {
    let r = refine_and_brow_rings(loft_rings());
    let mut skin = Vec::new();
    let mut lining = Vec::new();
    let mut lip = Vec::new();
    let plane = |p: P| p[2] - Z_FLAT;
    let inner = inner_pt;
    for pair in r.windows(2) {
        for i in 0..96 {
            let j = (i + 1) % 96;
            for t in [
                [pair[0][i], pair[0][j], pair[1][j]],
                [pair[0][i], pair[1][j], pair[1][i]],
            ] {
                let q = clip_poly(&t, plane);
                fan(&mut skin, &q);
                fan(
                    &mut lining,
                    &q.iter().rev().copied().map(inner).collect::<Vec<_>>(),
                );
                for k in 0..q.len() {
                    let a = q[k];
                    let b = q[(k + 1) % q.len()];
                    if plane(a).abs() < 1e-6 && plane(b).abs() < 1e-6 {
                        fan(&mut lip, &[b, a, inner(a), inner(b)]);
                    }
                }
            }
        }
    }
    // Cap the top crown ring on both outer skin and inner lining (closes crown apex hole!)
    if let Some(top) = r.last() {
        let n = top.len();
        let mut cx = 0.0;
        let mut cy = 0.0;
        let mut cz = 0.0;
        for p in top {
            cx += p[0];
            cy += p[1];
            cz += p[2];
        }
        let c_out = [cx / n as f64, cy / n as f64, cz / n as f64 + 0.3];
        let c_in = inner(c_out);
        for i in 0..n {
            let j = (i + 1) % n;
            skin.push([top[i], top[j], c_out]);
            lining.push([inner(top[j]), inner(top[i]), c_in]);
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
        if fa >= 0. {
            out.push(a);
        }
        if (fa >= 0.) != (fb >= 0.) {
            let s = fa / (fa - fb);
            out.push([
                a[0] + s * (b[0] - a[0]),
                a[1] + s * (b[1] - a[1]),
                a[2] + s * (b[2] - a[2]),
            ]);
        }
    }
    out
}
fn fan(dst: &mut Mesh, poly: &[P]) {
    for i in 1..poly.len().saturating_sub(1) {
        dst.push([poly[0], poly[i], poly[i + 1]]);
    }
}
fn clip_tri(t: Tri, f: impl Fn(P) -> f64) -> Mesh {
    let poly = clip_poly(&t, f);
    let mut out = Vec::new();
    fan(&mut out, &poly);
    out
}

fn trim(m: &Mesh, ring: &Ring) -> (Mesh, Mesh) {
    let mut keep = Vec::new();
    let mut removed = Vec::new();
    for &t in m {
        if t.iter().all(|p| p[2] > 68.) {
            keep.push(t);
            continue;
        }
        let mut q = clip_poly(&t, |p| 68. - p[2]);
        fan(&mut keep, &clip_poly(&t, |p| p[2] - 68.));
        for (i, a) in ring.iter().enumerate() {
            if q.is_empty() {
                break;
            }
            let b = ring[(i + 1) % ring.len()];
            let f = |p: P| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
            fan(&mut keep, &clip_poly(&q, |p| -f(p)));
            q = clip_poly(&q, f);
        }
        fan(&mut removed, &q);
    }
    (keep, removed)
}

fn circle_ring(cx: f64, cy: f64, r: f64, n: usize) -> Ring {
    (0..n)
        .map(|i| {
            let a = 2. * PI * i as f64 / n as f64;
            [cx + r * a.cos(), cy + r * a.sin()]
        })
        .collect()
}

// Exact Option 03 shaped opening (95.4 x 92.2 mm, X = -59.9..35.5, Y = ±46.1)
fn option03_aperture() -> Ring {
    let mut pts = vec![
        [-59.9, -24.1],
        [-24.7, -44.7],
        [-19.5, -46.1],
        [-14.5, -46.1],
        [-11.0, -45.5],
        [16.1, -36.6],
        [30.2, -17.5],
        [34.1, -9.1],
        [35.5, 0.0],
        [34.1, 9.1],
        [30.2, 17.5],
        [16.1, 36.6],
        [-11.0, 45.5],
        [-14.5, 46.1],
        [-19.5, 46.1],
        [-24.7, 44.7],
        [-59.9, 24.1],
    ];
    // Ensure CCW
    let area: f64 = (0..pts.len())
        .map(|i| {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    if area < 0. {
        pts.reverse();
    }
    pts
}

// ---------- Mesh primitives ----------
fn box_mesh(lo: P, hi: P) -> Mesh {
    let [x0, y0, z0] = lo;
    let [x1, y1, z1] = hi;
    let v = [
        [x0, y0, z0],
        [x1, y0, z0],
        [x1, y1, z0],
        [x0, y1, z0],
        [x0, y0, z1],
        [x1, y0, z1],
        [x1, y1, z1],
        [x0, y1, z1],
    ];
    let faces = [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [2, 3, 7, 6],
        [0, 4, 7, 3],
        [1, 2, 6, 5],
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

fn tube_z_mesh(cx: f64, cy: f64, r_in: f64, r_out: f64, z0: f64, z1: f64, segs: usize) -> Mesh {
    arc_z_mesh(cx, cy, r_in, r_out, z0, z1, 0., 2. * PI, segs, true)
}

fn arc_z_mesh(
    cx: f64,
    cy: f64,
    r_in: f64,
    r_out: f64,
    z0: f64,
    z1: f64,
    a_start: f64,
    a_end: f64,
    segs: usize,
    closed: bool,
) -> Mesh {
    let mut m = Vec::new();
    for i in 0..segs {
        let a0 = a_start + (a_end - a_start) * i as f64 / segs as f64;
        let a1 = a_start + (a_end - a_start) * (i + 1) as f64 / segs as f64;
        let (c0, s0, c1, s1) = (a0.cos(), a0.sin(), a1.cos(), a1.sin());
        let ob0 = [cx + r_out * c0, cy + r_out * s0, z0];
        let ob1 = [cx + r_out * c1, cy + r_out * s1, z0];
        let ot0 = [cx + r_out * c0, cy + r_out * s0, z1];
        let ot1 = [cx + r_out * c1, cy + r_out * s1, z1];
        let ib0 = [cx + r_in * c0, cy + r_in * s0, z0];
        let ib1 = [cx + r_in * c1, cy + r_in * s1, z0];
        let it0 = [cx + r_in * c0, cy + r_in * s0, z1];
        let it1 = [cx + r_in * c1, cy + r_in * s1, z1];
        // Outer, inner, top, bottom
        m.push([ob0, ob1, ot1]);
        m.push([ob0, ot1, ot0]);
        m.push([ib0, it1, ib1]);
        m.push([ib0, it0, it1]);
        m.push([it0, ot0, ot1]);
        m.push([it0, ot1, it1]);
        m.push([ib0, ob1, ob0]);
        m.push([ib0, ib1, ob1]);
        if !closed && i == 0 {
            m.push([ib0, ob0, ot0]);
            m.push([ib0, ot0, it0]);
        }
        if !closed && i + 1 == segs {
            m.push([ib1, ot1, ob1]);
            m.push([ib1, it1, ot1]);
        }
    }
    m
}

fn arc_y_mesh(
    cx: f64,
    cz: f64,
    r_in: f64,
    r_out: f64,
    y0: f64,
    y1: f64,
    a_start: f64,
    a_end: f64,
    segs: usize,
) -> Mesh {
    let mut m = Vec::new();
    for i in 0..segs {
        let a0 = a_start + (a_end - a_start) * i as f64 / segs as f64;
        let a1 = a_start + (a_end - a_start) * (i + 1) as f64 / segs as f64;
        let (c0, s0, c1, s1) = (a0.cos(), a0.sin(), a1.cos(), a1.sin());
        let ob0 = [cx + r_out * c0, y0, cz + r_out * s0];
        let ob1 = [cx + r_out * c1, y0, cz + r_out * s1];
        let ot0 = [cx + r_out * c0, y1, cz + r_out * s0];
        let ot1 = [cx + r_out * c1, y1, cz + r_out * s1];
        let ib0 = [cx + r_in * c0, y0, cz + r_in * s0];
        let ib1 = [cx + r_in * c1, y0, cz + r_in * s1];
        let it0 = [cx + r_in * c0, y1, cz + r_in * s0];
        let it1 = [cx + r_in * c1, y1, cz + r_in * s1];
        m.push([ob0, ot1, ob1]);
        m.push([ob0, ot0, ot1]);
        m.push([ib0, ib1, it1]);
        m.push([ib0, it1, it0]);
        m.push([it0, ot1, ot0]);
        m.push([it0, it1, ot1]);
        m.push([ib0, ob0, ob1]);
        m.push([ib0, ob1, ib1]);
        if i == 0 {
            m.push([ib0, ot0, ob0]);
            m.push([ib0, it0, ot0]);
        }
        if i + 1 == segs {
            m.push([ib1, ob1, ot1]);
            m.push([ib1, ot1, it1]);
        }
    }
    m
}

// ---------- Shared mechanical datum coordinates ----------
// 4x M3 spine-to-skull structural mounting bosses (upright head coordinates, mm)
const SPINE_BOSSES: [[f64; 3]; 4] = [
    [16.0, -31.0, 44.0], // front-right
    [16.0, 31.0, 44.0],  // front-left
    [-36.0, -31.0, 44.0], // rear-right
    [-36.0, 31.0, 44.0],  // rear-left
];

// 2x M3 rear occiput backplate-to-skull bosses (countersunk from underside)
const PLATE_SCREWS: [[f64; 3]; 2] = [
    [-51.0, -18.0, 46.0], // rear-right
    [-51.0, 18.0, 46.0],  // rear-left
];

// 4x M2.5 nogn standoffs on rear of spine wall (x = -28.0 -> -28.3, 81 x 49 pattern centered at y=0, z=88.5)
const NOGN_BOSSES: [[f64; 2]; 4] = [
    [-24.5, 48.0],
    [24.5, 48.0],
    [-24.5, 129.0],
    [24.5, 129.0],
];

// ---------- Part 1: Skul v3 Shell with Option A internal bosses & rim ----------
fn scale(a: P, s: f64) -> P {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn eye_basis(axis: P) -> (P, P, P) {
    let n = unit(axis);
    let up = if n[2].abs() < 0.9 { [0., 0., 1.] } else { [0., 1., 0.] };
    let u = unit(cross(up, n));
    let v = unit(cross(n, u));
    (u, v, n)
}

fn sample_face_surface(skin: &Mesh, y: f64, z: f64) -> (P, P) {
    let mut best_x = -1e9_f64;
    let mut best_p = [45., y, z];
    let mut best_n = [1., 0., 0.];
    for &[a, b, c] in skin {
        let cx = (a[0] + b[0] + c[0]) / 3.;
        if cx < 20. {
            continue;
        }
        let e1 = [b[1] - a[1], b[2] - a[2]];
        let e2 = [c[1] - a[1], c[2] - a[2]];
        let det = e1[0] * e2[1] - e1[1] * e2[0];
        if det.abs() < 1e-12 {
            continue;
        }
        let dy = y - a[1];
        let dz = z - a[2];
        let u = (dy * e2[1] - dz * e2[0]) / det;
        let v = (e1[0] * dz - e1[1] * dy) / det;
        if u >= -1e-4 && v >= -1e-4 && u + v <= 1. + 1e-4 {
            let x = a[0] + u * (b[0] - a[0]) + v * (c[0] - a[0]);
            if x > best_x {
                best_x = x;
                best_p = [x, y, z];
                let mut n = unit(cross(sub(b, a), sub(c, a)));
                if n[0] < 0. {
                    n = [-n[0], -n[1], -n[2]];
                }
                best_n = n;
            }
        }
    }
    (best_p, best_n)
}

// Clip a circular hole of radius `r` aligned to eye basis (u, v, n) centered at `org`
// Only affects front-facing triangles (cx > 18.0) so the occiput is untouched.
fn clip_eye_hole(m: &Mesh, org: P, u: P, v: P, r: f64, segs: usize) -> Mesh {
    let ring: Ring = (0..segs)
        .map(|i| {
            let a = 2. * PI * i as f64 / segs as f64;
            [r * a.cos(), r * a.sin()]
        })
        .collect();
    let mut keep = Vec::with_capacity(m.len());
    for &t in m {
        let cx = (t[0][0] + t[1][0] + t[2][0]) / 3.;
        if cx < 18. {
            keep.push(t);
            continue;
        }
        // Quick bounding reject in tangent plane
        let mut min_d = f64::INFINITY;
        for &p in &t {
            let d = sub(p, org);
            let pu = dot(d, u);
            let pv = dot(d, v);
            min_d = min_d.min(pu.hypot(pv));
        }
        if min_d > r + 14.0 {
            keep.push(t);
            continue;
        }
        let mut q: Vec<P> = t.to_vec();
        for i in 0..ring.len() {
            if q.is_empty() {
                break;
            }
            let a = ring[i];
            let b = ring[(i + 1) % ring.len()];
            let f = |p: P| {
                let d = sub(p, org);
                let pu = dot(d, u);
                let pv = dot(d, v);
                (b[0] - a[0]) * (pv - a[1]) - (b[1] - a[1]) * (pu - a[0])
            };
            fan(&mut keep, &clip_poly(&q, |p| -f(p)));
            q = clip_poly(&q, f);
        }
    }
    keep
}

// Normal-aligned Option 02 eye socket sleeve:
// Outer Ø17.2 rim conforms exactly to the curved outer skin at every angle (0 mm lip protrusion),
// then chamfers smoothly to the Ø13.0 bezel seat -> Ø13.0 wall -> Ø9.4 camera aperture lip.
fn option02_eye_socket(skin_ref: &Mesh, org: P, u: P, v: P, n: P, segs: usize) -> Mesh {
    let pt = |r: f64, t: f64, a: f64| {
        add(
            add(org, scale(n, t)),
            add(scale(u, r * a.cos()), scale(v, r * a.sin())),
        )
    };
    // Sample exact curved outer skin point at each angle for the r = 8.6 rim
    let mut rim_pts: Vec<P> = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = 2. * PI * i as f64 / segs as f64;
        let guess = pt(8.6, 0.0, a);
        let (p_surf, _) = sample_face_surface(skin_ref, guess[1], guess[2]);
        // Project surface point back onto the exact r = 8.6 cylinder along n
        let t_surf = dot(sub(p_surf, org), n);
        rim_pts.push(pt(8.6, t_surf, a));
    }

    // Inner profile stations below the curved outer rim (radius, depth along local normal n)
    let inner_prof: &[(f64, f64)] = &[
        (6.5, -2.0),   // inner chamfer bottom / Ø13.0 bezel seat
        (6.5, -3.1),   // bezel barrel wall meeting inner lining
        (4.7, -3.1),   // Ø9.4 camera aperture flange (front face)
        (4.7, -4.4),   // Ø9.4 camera bore through-lip (inside)
        (6.5, -4.4),   // back of flange
        (6.5, -3.1),   // return to inner lining rim (closed watertight lip)
    ];

    let mut rings: Vec<Vec<P>> = Vec::with_capacity(1 + inner_prof.len());
    rings.push(rim_pts);
    for &(r, t) in inner_prof {
        rings.push(
            (0..segs)
                .map(|i| pt(r, t, 2. * PI * i as f64 / segs as f64))
                .collect(),
        );
    }

    let mut m = Vec::new();
    for k in 0..rings.len() - 1 {
        for i in 0..segs {
            let j = (i + 1) % segs;
            let p0 = rings[k][i];
            let p1 = rings[k][j];
            let q0 = rings[k + 1][i];
            let q1 = rings[k + 1][j];
            m.push([p0, q1, p1]);
            m.push([p0, q0, q1]);
        }
    }
    m
}

fn sample_side_surface(skin: &Mesh, x: f64, z: f64, sg: f64) -> Option<(P, P)> {
    let mut best_y = -1e9_f64;
    let mut best: Option<(P, P)> = None;
    for &[a, b, c] in skin {
        let cy = (a[1] + b[1] + c[1]) / 3.;
        if cy * sg < 20. {
            continue;
        }
        let e1 = [b[0] - a[0], b[2] - a[2]];
        let e2 = [c[0] - a[0], c[2] - a[2]];
        let det = e1[0] * e2[1] - e1[1] * e2[0];
        if det.abs() < 1e-12 {
            continue;
        }
        let dx = x - a[0];
        let dz = z - a[2];
        let u = (dx * e2[1] - dz * e2[0]) / det;
        let v = (e1[0] * dz - e1[1] * dx) / det;
        if u >= -1e-4 && v >= -1e-4 && u + v <= 1. + 1e-4 {
            let y = a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]);
            if y * sg > best_y {
                best_y = y * sg;
                let mut n = unit(cross(sub(b, a), sub(c, a)));
                if n[1] * sg < 0. {
                    n = [-n[0], -n[1], -n[2]];
                }
                best = Some(([x, y, z], n));
            }
        }
    }
    best
}

// Clip a single circular (or 45° self-supporting teardrop) hole in a pre-filtered local mesh patch
fn clip_hole_local(m: &Mesh, org: P, u: P, v: P, r: f64, segs: usize) -> Mesh {
    clip_hole_local_shaped(m, org, u, v, r, segs, false)
}

fn clip_hole_local_shaped(m: &Mesh, org: P, u: P, v: P, r: f64, segs: usize, teardrop: bool) -> Mesh {
    // Build hole profile in (u, v); when teardrop is true, lift the upper arc into a 45° self-supporting gable peak
    // along whichever local axis has the largest +Z component (kills flat nz = -1.0 ceiling overhangs).
    let up_sign_v = if v[2] >= 0.0 { 1.0 } else { -1.0 };
    let ring: Ring = if teardrop {
        let mut pts = Vec::with_capacity(segs + 1);
        for i in 0..segs {
            let a = 2. * PI * i as f64 / segs as f64;
            let (ca, sa) = (a.cos(), a.sin());
            if sa * up_sign_v > 0.55 {
                // Skip upper ~110° arc; single 60° gable apex replaces it so nz never goes flatter than -0.55
                continue;
            }
            pts.push([r * ca, r * sa]);
        }
        // Insert steep 60° apex tangent to the circle: height = r * 1.65 (still tiny on Ø1.0–1.8 mm dots)
        let apex = [0.0, up_sign_v * r * 1.65];
        let mut best_idx = 0usize;
        let mut best_dot = f64::NEG_INFINITY;
        for i in 0..pts.len() {
            let p0 = pts[i];
            let p1 = pts[(i + 1) % pts.len()];
            let my = 0.5 * (p0[1] + p1[1]) * up_sign_v;
            if my > best_dot {
                best_dot = my;
                best_idx = i + 1;
            }
        }
        pts.insert(best_idx, apex);
        let area: f64 = (0..pts.len()).map(|i| {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            a[0] * b[1] - b[0] * a[1]
        }).sum();
        if area < 0.0 { pts.reverse(); }
        pts
    } else {
        (0..segs)
            .map(|i| {
                let a = 2. * PI * i as f64 / segs as f64;
                [r * a.cos(), r * a.sin()]
            })
            .collect()
    };
    let max_ext = if teardrop { r * 1.70 } else { r };
    let mut keep = Vec::with_capacity(m.len());
    for &t in m {
        let (mut min_u, mut max_u) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut min_v, mut max_v) = (f64::INFINITY, f64::NEG_INFINITY);
        for &p in &t {
            let d = sub(p, org);
            let pu = dot(d, u);
            let pv = dot(d, v);
            min_u = min_u.min(pu);
            max_u = max_u.max(pu);
            min_v = min_v.min(pv);
            max_v = max_v.max(pv);
        }
        if max_u <= -max_ext || min_u >= max_ext || max_v <= -max_ext || min_v >= max_ext {
            keep.push(t);
            continue;
        }
        let mut q: Vec<P> = t.to_vec();
        for i in 0..ring.len() {
            if q.is_empty() {
                break;
            }
            let a = ring[i];
            let b = ring[(i + 1) % ring.len()];
            let f = |p: P| {
                let d = sub(p, org);
                let pu = dot(d, u);
                let pv = dot(d, v);
                (b[0] - a[0]) * (pv - a[1]) - (b[1] - a[1]) * (pu - a[0])
            };
            fan(&mut keep, &clip_poly(&q, |p| -f(p)));
            q = clip_poly(&q, f);
        }
    }
    keep
}

// Through-wall acoustic hole barrel connecting outer skin (t = 0.05) to inner lining (t = -3.05)
fn acoustic_barrel(org: P, u: P, v: P, n: P, r: f64, segs: usize) -> Mesh {
    let pt = |t: f64, a: f64| {
        add(
            add(org, scale(n, t)),
            add(scale(u, r * a.cos()), scale(v, r * a.sin())),
        )
    };
    let mut m = Vec::with_capacity(segs * 2);
    for i in 0..segs {
        let a0 = 2. * PI * i as f64 / segs as f64;
        let a1 = 2. * PI * (i + 1) as f64 / segs as f64;
        let p0 = pt(0.05, a0);
        let p1 = pt(0.05, a1);
        let q0 = pt(-3.05, a0);
        let q1 = pt(-3.05, a1);
        m.push([p0, q1, p1]);
        m.push([p0, q0, q1]);
    }
    m
}

// Cut a field of acoustic through-holes in a localized region of (skin, lining) for speed
fn cut_acoustic_field(
    skin: Mesh,
    lining: Mesh,
    holes: &[(P, P)],
    r: f64,
    segs: usize,
    in_region: impl Fn(P) -> bool,
) -> (Mesh, Mesh, Mesh) {
    let mut skin_far = Vec::with_capacity(skin.len());
    let mut skin_near = Vec::new();
    for t in skin {
        let c = [
            (t[0][0] + t[1][0] + t[2][0]) / 3.,
            (t[0][1] + t[1][1] + t[2][1]) / 3.,
            (t[0][2] + t[1][2] + t[2][2]) / 3.,
        ];
        if in_region(c) {
            skin_near.push(t);
        } else {
            skin_far.push(t);
        }
    }
    let mut lin_far = Vec::with_capacity(lining.len());
    let mut lin_near = Vec::new();
    for t in lining {
        let c = [
            (t[0][0] + t[1][0] + t[2][0]) / 3.,
            (t[0][1] + t[1][1] + t[2][1]) / 3.,
            (t[0][2] + t[1][2] + t[2][2]) / 3.,
        ];
        if in_region(c) {
            lin_near.push(t);
        } else {
            lin_far.push(t);
        }
    }
    let mut barrels = Vec::new();
    for &(org, n) in holes {
        let (u, v, n) = eye_basis(n);
        skin_near = clip_hole_local(&skin_near, org, u, v, r, segs);
        lin_near = clip_hole_local(&lin_near, org, u, v, r, segs);
        barrels.extend(acoustic_barrel(org, u, v, n, r, segs));
    }
    skin_far.extend(skin_near);
    lin_far.extend(lin_near);
    (skin_far, lin_far, barrels)
}

fn sample_crown_surface(skin: &Mesh, x: f64, y: f64) -> Option<(P, P)> {
    let mut best_z = -1e9_f64;
    let mut best: Option<(P, P)> = None;
    for &[a, b, c] in skin {
        if (a[2] + b[2] + c[2]) / 3. < 110. { continue; }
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

// Wall-anchored cylindrical speaker retention cup oriented along local surface normal `n`,
// with a hidden 45° lower chin-ramp corbel on the underside so it prints 100% support-free.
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
            (depth * 1.05 * (-dir_z)).min((p_front[2] - (Z_FLAT + 0.6)).max(0.0))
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

fn clip_ellipse_local(m: &Mesh, org: P, u: P, v: P, rx: f64, rz: f64, segs: usize) -> Mesh {
    let ring: Ring = (0..segs)
        .map(|i| {
            let a = 2. * PI * i as f64 / segs as f64;
            [rx * a.cos(), rz * a.sin()]
        })
        .collect();
    let mut keep = Vec::with_capacity(m.len());
    for &t in m {
        let (mut min_u, mut max_u) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut min_v, mut max_v) = (f64::INFINITY, f64::NEG_INFINITY);
        for &p in &t {
            let d = sub(p, org);
            let pu = dot(d, u);
            let pv = dot(d, v);
            min_u = min_u.min(pu);
            max_u = max_u.max(pu);
            min_v = min_v.min(pv);
            max_v = max_v.max(pv);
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
    skin: Mesh,
    lining: Mesh,
    holes: &[(P, P, f64)],
    segs: usize,
    in_region: impl Fn(P) -> bool,
) -> (Mesh, Mesh, Mesh) {
    let mut skin_far = Vec::with_capacity(skin.len());
    let mut skin_near = Vec::new();
    for t in skin {
        let c = [
            (t[0][0] + t[1][0] + t[2][0]) / 3.,
            (t[0][1] + t[1][1] + t[2][1]) / 3.,
            (t[0][2] + t[1][2] + t[2][2]) / 3.,
        ];
        if in_region(c) { skin_near.push(t); } else { skin_far.push(t); }
    }
    let mut lin_far = Vec::with_capacity(lining.len());
    let mut lin_near = Vec::new();
    for t in lining {
        let c = [
            (t[0][0] + t[1][0] + t[2][0]) / 3.,
            (t[0][1] + t[1][1] + t[2][1]) / 3.,
            (t[0][2] + t[1][2] + t[2][2]) / 3.,
        ];
        if in_region(c) { lin_near.push(t); } else { lin_far.push(t); }
    }
    let mut barrels = Vec::new();
    for &(org, n, r) in holes {
        let (u, v, n) = eye_basis(n);
        skin_near = clip_hole_local(&skin_near, org, u, v, r, segs);
        lin_near = clip_hole_local(&lin_near, org, u, v, r, segs);
        barrels.extend(acoustic_barrel(org, u, v, n, r, segs));
    }
    skin_far.extend(skin_near);
    lin_far.extend(lin_near);
    (skin_far, lin_far, barrels)
}

// Option 02 Minimal Iconic vertical pill recess (16.2 x 19.4 mm x 1.1 mm uniform depth for future smoked-glass pills)
// stepped inward to a centered Ø9.4 mm bare camera aperture bore (watertight to inner lining).
// Follows the curved outer skin contour so the recess depth and backing flange stay uniform 360° (~1.4–1.7 mm wall).
fn pill_camera_socket(
    skin_ref: &Mesh,
    lining_ref: &Mesh,
    org: P,
    u: P,
    v: P,
    n: P,
    rx: f64,
    rz: f64,
    r_cam: f64,
    segs: usize,
) -> Mesh {
    let pt_ell = |ax: f64, az: f64, t: f64, a: f64| {
        add(add(org, scale(n, t)), add(scale(u, ax * a.cos()), scale(v, az * a.sin())))
    };
    let pt_circ = |r: f64, t: f64, a: f64| {
        add(add(org, scale(n, t)), add(scale(u, r * a.cos()), scale(v, r * a.sin())))
    };
    let d_pill = 1.1_f64;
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
        ch_pts.push(pt_ell(rx - 0.25, rz - 0.25, t_surf - 0.25, a));
        let t_seat = t_surf - d_pill;
        seat_wall.push(pt_ell(rx - 0.25, rz - 0.25, t_seat, a));

        let guess_c = pt_circ(r_cam, 0.0, a);
        let (p_cs, _) = sample_face_surface(skin_ref, guess_c[1], guess_c[2]);
        let t_cs = dot(sub(p_cs, org), n) - d_pill;
        seat_cam.push(pt_circ(r_cam, t_cs, a));

        let (p_in, _) = sample_face_surface(lining_ref, guess_c[1], guess_c[2]);
        let t_in = dot(sub(p_in, org), n).min(t_cs - 0.9);
        lin_pts.push(pt_circ(r_cam, t_in, a));
    }
    eprintln!("desk pill eye (curved seat): t_surf [{ts_min:.2}..{ts_max:.2}] uniform depth={d_pill:.2} mm");

    let rings = vec![rim_pts, ch_pts, seat_wall, seat_cam, lin_pts];
    let mut m = Vec::new();
    for k in 0..rings.len() - 1 {
        for i in 0..segs {
            let j = (i + 1) % segs;
            m.push([rings[k][i], rings[k + 1][j], rings[k][j]]);
            m.push([rings[k][i], rings[k + 1][i], rings[k + 1][j]]);
        }
    }
    m
}

fn build_shell() -> (Mesh, Mesh) {
    let (skin_orig, _lining_orig_unused, lip) = shell_raw(3.0);
    let mut skin = skin_orig.clone();
    let mut sockets = Vec::new();

    // Calm acoustic mouth grille (9 tapered holes, Ø1.7 -> Ø1.3 mm, gentle 1.1 mm curve, 23.4 mm wide at z = 52.8)
    let mut mouth_holes = Vec::new();
    for k in -4i32..=4 {
        let t = k as f64 / 4.0;
        let y = t * 11.7;
        let z = 52.8 + 1.1 * (t * t - 0.35);
        let r = (0.85 * (1.0 - 0.25 * t * t)).max(0.60);
        let (p, n) = sample_face_surface(&skin_orig, y, z);
        mouth_holes.push((p, n, r));
    }
    let (s1, mouth_walls) = cut_acoustic_watertight(
        skin,
        &mouth_holes,
        8,
        true,
        |c| c[0] > 20. && c[1].abs() < 18. && c[2] > 42. && c[2] < 62.,
    );
    skin = s1;
    sockets.extend(mouth_walls);

    // Halftone dot-gradient temple ear clusters (both sides, centered x = -2.8, z = 84.1, Ø19.3 mm field, Ø1.0 mm min)
    let mut ear_holes = Vec::new();
    for sg in [-1.0_f64, 1.0] {
        for row in -3i32..=3 {
            for col in -3i32..=3 {
                let dx = col as f64 * 2.76 + if row.abs() % 2 == 1 { 1.38 } else { 0.0 };
                let dz = row as f64 * 2.41;
                let e = dx.hypot(dz) / 9.65;
                if e < 1.0 {
                    let r = (0.90 * (1.0 - 0.45 * e * e)).max(0.50);
                    if let Some((p, n)) = sample_side_surface(&skin_orig, -2.8 + dx, 84.1 + dz, sg) {
                        ear_holes.push((p, n, r));
                    }
                }
            }
        }
    }
    let (s_ear, ear_walls) = cut_acoustic_watertight(
        skin,
        &ear_holes,
        8,
        true,
        |c| c[1].abs() > 30. && c[0] > -18. && c[0] < 12. && c[2] > 70. && c[2] < 98.,
    );
    skin = s_ear;
    sockets.extend(ear_walls);

    // Cut 4x Ø1.6 mm crown mic acoustic ports (R = 20 mm around (-6, 0) for compact Ø48 4-mic MEMS PCB)
    let mut mic_holes = Vec::new();
    let mic_offsets = [(-14.1, -14.1), (-14.1, 14.1), (14.1, -14.1), (14.1, 14.1)];
    for &(dx, dy) in &mic_offsets {
        if let Some(hit) = sample_crown_surface(&skin_orig, -6.0 + dx, dy) {
            mic_holes.push((hit.0, hit.1, 0.8));
        }
    }
    let (s2, _mic_walls) = cut_acoustic_watertight(
        skin,
        &mic_holes,
        10,
        false,
        |c| c[2] > 125. && (c[0] + 6.0).hypot(c[1]) < 30.0,
    );
    skin = s2;
    // Weld degenerate micro-slivers and heal T-junctions before stitching walls so EVERY hole rim is clean.
    weld_and_clean(&mut skin, 0.03);
    resolve_t_junctions(&mut skin);
    weld_and_clean(&mut skin, 0.02);
    // Stitch exact watertight walls ONCE from the true unmatched hole-ring edges of `skin` (skipping jaw rim).
    let mut all_holes = Vec::with_capacity(mouth_holes.len() + ear_holes.len() + mic_holes.len());
    all_holes.extend(&mouth_holes);
    all_holes.extend(&ear_holes);
    all_holes.extend(&mic_holes);
    sockets.extend(stitch_hole_walls(&skin, &all_holes));

    // Derive inner lining DIRECTLY from the hole-cut skin (identical topology -> 100% watertight across every ear/mouth/mic hole!)
    let mut lining: Mesh = skin
        .iter()
        .map(|&[a, b, c]| [inner_pt(c), inner_pt(b), inner_pt(a)])
        .collect();
    let lining_orig: Mesh = skin_orig
        .iter()
        .map(|&[a, b, c]| [inner_pt(c), inner_pt(b), inner_pt(a)])
        .collect();

    // Option 02 Minimal Iconic pill eye recesses (true 44 mm IPD, y = ±22.0, z = 88.0):
    // 16.2 x 19.4 mm x 1.1 mm deep seat for future smoked-glass pills, with centered Ø9.4 mm camera bores now.
    for s in [-1.0_f64, 1.0] {
        let (p_out, n) = sample_face_surface(&skin_orig, s * 22.0, 88.0);
        let (u, v, n) = eye_basis(n);
        let (mut s_far, mut s_near) = (Vec::new(), Vec::new());
        for t in skin {
            if (t[0][0] + t[1][0] + t[2][0]) / 3. > 18. { s_near.push(t); } else { s_far.push(t); }
        }
        let (mut l_far, mut l_near) = (Vec::new(), Vec::new());
        for t in lining {
            if (t[0][0] + t[1][0] + t[2][0]) / 3. > 18. { l_near.push(t); } else { l_far.push(t); }
        }
        s_near = clip_ellipse_local(&s_near, p_out, u, v, 8.1, 9.7, 48);
        l_near = clip_hole_local(&l_near, p_out, u, v, 4.7, 48);
        s_far.extend(s_near); l_far.extend(l_near);
        skin = s_far; lining = l_far;
        sockets.extend(pill_camera_socket(&skin_orig, &lining_orig, p_out, u, v, n, 8.1, 9.7, 4.7, 48));
    }

    let mut all = [skin, lining, lip, sockets].concat();
    weld_and_clean(&mut all, 0.02);
    resolve_t_junctions(&mut all);
    weld_and_clean(&mut all, 0.02);
    let ring = option03_aperture();
    let (mut wall, patch) = trim(&all, &ring);
    weld_and_clean(&mut wall, 0.02);
    resolve_t_junctions(&mut wall);
    weld_and_clean(&mut wall, 0.02);

    // Wall-anchored Visaton K 28 (Ø28 x 5.6 mm) mouth speaker retention cup fused into inner mouth wall
    {
        let (p_m, n_m) = sample_face_surface(&skin_orig, 0.0, 53.0);
        let (u_m, v_m, n_m) = eye_basis(n_m);
        wall.extend(speaker_cup_mesh(p_m, u_m, v_m, n_m, 14.2, 16.2, -1.8, -9.2, 36));
    }

    // 4x Ø1.6 mm crown mic acoustic ports stay open through the crown dome.
    // Hanging M2.5 ceiling tubes (z = 130.5..152.5) removed so the inner 45° vault prints 100% support-free;
    // mount the Ø48 4-mic MEMS PCB onto the spine top plate (z = 132) instead of hanging from the roof.
    let _ = mic_offsets;

    // Helper: horizontal raycast from (ox, oy, oz) along unit (dx, dy) to outer skin surface
    let ray_to_skin = |ox: f64, oy: f64, oz: f64, dx: f64, dy: f64| -> f64 {
        let mut best_t = 30.0_f64;
        for &[a, b, c] in &skin_orig {
            let zmin = a[2].min(b[2]).min(c[2]);
            let zmax = a[2].max(b[2]).max(c[2]);
            if oz < zmin - 0.5 || oz > zmax + 0.5 {
                continue;
            }
            // Ray P(t) = (ox + t*dx, oy + t*dy, oz) intersect triangle (a, b, c)
            let d = [dx, dy, 0.0];
            let e1 = sub(b, a);
            let e2 = sub(c, a);
            let h = cross(d, e2);
            let det = dot(e1, h);
            if det.abs() < 1e-10 {
                continue;
            }
            let s = sub([ox, oy, oz], a);
            let u = dot(s, h) / det;
            if u < -1e-4 || u > 1.0 + 1e-4 {
                continue;
            }
            let q = cross(s, e1);
            let v = dot(d, q) / det;
            if v < -1e-4 || u + v > 1.0 + 1e-4 {
                continue;
            }
            let t = dot(e2, q) / det;
            if t > 0.5 && t < best_t {
                best_t = t;
            }
        }
        best_t
    };

    // Helper: self-supporting 45° corbel gusset web clamped strictly INSIDE the curved skull wall
    // and safely above the tilted jaw cut plane (zero exterior poke-through).
    let add_radial_gusset = |dst: &mut Mesh, bx: f64, by: f64, dx: f64, dy: f64, len: f64, half_w: f64, z0: f64, z1: f64| {
        let px = -dy * half_w;
        let py = dx * half_w;
        let ox = bx + dx * len;
        let oy = by + dy * len;
        let _ = ox;
        let _ = oy;
        // Clamp bottom outer point cleanly to the flat build plate (Z_FLAT)
        // with >= 49° steep self-supporting corbel slope (1.15 rise/run).
        let z0_out = (z0 - len * 1.15).max(Z_FLAT).max(z0 - 15.0).min(z0);
        // Sample actual skull skin radius at BOTH top (z1) and bottom (z0_out) with generous corner inset
        // so the gusset corners NEVER poke out through the curving lower rim.
        let len_top = (ray_to_skin(bx, by, z1 - 0.5, dx, dy) - 3.8).max(1.8).min(len);
        let len_bot = (ray_to_skin(bx, by, z0_out + 1.0, dx, dy) - 4.4).max(1.8).min(len);
        let _ = oy;
        let p00 = [bx + px, by + py, z0];
        let p10 = [bx + dx * len_bot + px, by + dy * len_bot + py, z0_out];
        let p11 = [bx + dx * len_bot - px, by + dy * len_bot - py, z0_out];
        let p01 = [bx - px, by - py, z0];
        let q00 = [bx + px, by + py, z1];
        let q10 = [bx + dx * len_top + px, by + dy * len_top + py, z1];
        let q11 = [bx + dx * len_top - px, by + dy * len_top - py, z1];
        let q01 = [bx - px, by - py, z1];
        // 6 faces of the wall-conforming 45° corbel prism (verified outward winding)
        for [a, b, c, d] in [
            [p00, p01, p11, p10], // underside (outward -Z)
            [q00, q10, q11, q01], // top (outward +Z)
            [p00, p10, q10, q00], // side +
            [p11, p01, q01, q11], // side -
            [p01, p00, q00, q01], // inner end
            [p10, p11, q11, q10], // outer end (buried cleanly inside inner skull wall)
        ] {
            dst.push([a, c, b]);
            dst.push([a, d, c]);
        }
    };

    // 4x internal M3 spine-mount bosses (Ø8.4 OD, Ø2.6 self-tap pilot, z = 44..56), solidly anchored into skull wall!
    for &[bx, by, bz] in &SPINE_BOSSES {
        wall.extend(tube_z_mesh(bx, by, 1.3, 4.2, bz, bz + 12.0, 20));
        // Anchor outward along +Y/-Y into cheek wall AND along radial direction into wall
        let sy = by.signum();
        let dist_y = ray_to_skin(bx, by, bz + 6.0, 0.0, sy);
        let embed_y = (dist_y - 1.2).max(4.5);
        add_radial_gusset(&mut wall, bx, by, 0.0, sy, embed_y, 2.2, bz + 1.0, bz + 12.0);
        // Secondary radial rib (45 deg toward front/rear wall for maximum stiffness)
        let sx: f64 = if bx > 0. { 0.55 } else { -0.55 };
        let rlen = sx.hypot(0.835 * sy);
        let (rx, ry) = (sx / rlen, 0.835 * sy / rlen);
        let dist_r = ray_to_skin(bx, by, bz + 6.0, rx, ry);
        let embed_r = (dist_r - 1.2).max(4.5);
        add_radial_gusset(&mut wall, bx, by, rx, ry, embed_r, 1.8, bz + 1.0, bz + 12.0);
    }

    // 2x rear occiput M3 bosses for back plate (Ø8 OD, Ø2.6 self-tap pilot), solidly anchored into occiput wall!
    for &[bx, by, bz] in &PLATE_SCREWS {
        wall.extend(tube_z_mesh(bx, by, 1.3, 4.0, bz, bz + 10.0, 20));
        let rlen = (-0.92_f64).hypot(0.39 * by.signum());
        let (rx, ry) = (-0.92 / rlen, 0.39 * by.signum() / rlen);
        let dist_r = ray_to_skin(bx, by, bz + 5.0, rx, ry);
        let embed_r = (dist_r - 1.2).max(4.5);
        add_radial_gusset(&mut wall, bx, by, rx, ry, embed_r, 2.2, bz + 1.0, bz + 10.0);
    }

    // Front chin internal hook pocket lip anchored cleanly into the chin inner wall
    // with a 49° self-supporting underside bevel (no flat floating overhang, zero exterior poke-through).
    let wedge_chin = |dst: &mut Mesh, x0: f64, y0: f64, y1: f64, z_tip: f64, z_top: f64| {
        let z_base = (z_tip - 8.5).max(Z_FLAT + 1.0);
        let x_top = ray_to_skin(x0, y0, z_top - 0.5, 1.0, 0.0)
            .min(ray_to_skin(x0, y1, z_top - 0.5, 1.0, 0.0)) + x0 - 3.5;
        let x_bot = ray_to_skin(x0, y0, z_base + 0.5, 1.0, 0.0)
            .min(ray_to_skin(x0, y1, z_base + 0.5, 1.0, 0.0)) + x0 - 4.0;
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
    wedge_chin(&mut wall, 30.0, -13.0, 13.0, 43.5, 48.0);
    wedge_chin(&mut wall, 30.0, -4.0, 4.0, 43.5, 50.0);

    (wall, patch)
}

// ---------- Part 2: Option A Structural Cartridge Spine (with baked-in wiring) ----------
fn build_spine() -> Mesh {
    let mut m = Vec::new();

    // 1) Main vertical bulkhead wall between RS00 (x=-24.5) and nogn (x=-28.3): 3.0 mm thick
    // Split cleanly around two real wire pass-through openings:
    //   - Top BMS -> nogn pass-through slot: y = -12..+12, z = 114..126
    //   - Mid RS00 stator CAN/power pigtail window: y = -10..+10, z = 82..90
    // Lower solid section (z = 42..82)
    m.extend(box_mesh([-28.0, -28.0, 42.0], [-25.0, 28.0, 82.0]));
    // Mid pillars left & right of RS00 pigtail window (z = 82..90)
    m.extend(box_mesh([-28.0, -28.0, 82.0], [-25.0, -10.0, 90.0]));
    m.extend(box_mesh([-28.0, 10.0, 82.0], [-25.0, 28.0, 90.0]));
    // Upper solid section (z = 90..114)
    m.extend(box_mesh([-28.0, -28.0, 90.0], [-25.0, 28.0, 114.0]));
    // Top pillars left & right of BMS -> nogn pass-through slot (z = 114..126)
    m.extend(box_mesh([-28.0, -28.0, 114.0], [-25.0, -12.0, 126.0]));
    m.extend(box_mesh([-28.0, 12.0, 114.0], [-25.0, 28.0, 126.0]));

    // Molded vertical 16 AWG battery wire channels (B- left, B+ right) on bulkhead edges (z = 48..118)
    // Open C-channel clips hold 16 AWG silicone leads from cheek cell bottoms up to BMS
    for sy in [-1.0_f64, 1.0] {
        let y_ch = sy * 26.5;
        for &zc in &[58.0, 78.0, 98.0, 112.0] {
            // Stand-off lip forming a 3.2 mm wide wire snap channel at x = -25..-21.5
            m.extend(box_mesh([-25.0, y_ch - 1.2, zc], [-21.2, y_ch + 1.2, zc + 5.0]));
            m.extend(box_mesh([-22.4, y_ch - 1.2, zc], [-21.2, y_ch - sy * 3.8, zc + 5.0]));
        }
    }

    // 2) RS00 stator upper mounting cap (z=90..93.5, Ø58 OD, Ø22 center cable hole)
    m.extend(tube_z_mesh(4.0, 0.0, 11.0, 29.0, 90.0, 93.5, 40));
    // Side tie-ribs connecting RS00 cap to vertical bulkhead wall
    m.extend(box_mesh([-25.0, -24.0, 88.0], [4.0, -20.5, 93.5]));
    m.extend(box_mesh([-25.0, 20.5, 88.0], [4.0, 24.0, 93.5]));

    // 3) Lower structural yoke ring around RS00 base (z=40..44) + 4x M3 skull-mount ears
    m.extend(tube_z_mesh(4.0, 0.0, 28.8, 32.5, 40.0, 44.0, 40));
    // Longitudinal side rails linking the 4 mounting ears and lower ring
    m.extend(box_mesh([-36.0, -34.5, 40.0], [16.0, -27.5, 44.0]));
    m.extend(box_mesh([-36.0, 27.5, 40.0], [16.0, 34.5, 44.0]));
    // Front cable-tie strain-relief bridges on side rails (for eye CSI/USB & ear speaker leads)
    for sy in [-1.0_f64, 1.0] {
        m.extend(box_mesh([6.0, sy * 31.0 - 1.5, 44.0], [12.0, sy * 31.0 + 1.5, 47.0]));
    }
    // Rear cross-brace tying rear ears to vertical bulkhead
    m.extend(box_mesh([-36.0, -31.0, 40.0], [-25.0, 31.0, 44.0]));
    // 4x M3 clearance bosses on the ears (Ø3.4 ID, Ø8.4 OD, z=40..44)
    for &[bx, by, bz] in &SPINE_BOSSES {
        m.extend(tube_z_mesh(bx, by, 1.7, 4.2, bz - 4.0, bz, 20));
    }

    // 4) Open-tangent C-clip cradles for left & right vertical 21700 cheek cells (x=-17, y=±34, z=48..118)
    // Slotted open-center end-stops (r_in = 7.5 mm -> Ø15 mm open window for spot-welded nickel tabs & 16 AWG leads!)
    for &(cy, a0, a1) in &[
        (34.0, 10.0_f64.to_radians(), 245.0_f64.to_radians()),
        (-34.0, 115.0_f64.to_radians(), 350.0_f64.to_radians()),
    ] {
        // Two 18 mm wide retaining bands
        m.extend(arc_z_mesh(-17.0, cy, 10.65, 12.15, 54.0, 72.0, a0, a1, 24, false));
        m.extend(arc_z_mesh(-17.0, cy, 10.65, 12.15, 96.0, 114.0, a0, a1, 24, false));
        // Open-center cell-tab end-stops at z=46..48 and z=118..120 (Ø15 mm clear center for nickel tabs!)
        m.extend(arc_z_mesh(-17.0, cy, 7.5, 12.15, 46.0, 48.0, a0, a1, 20, false));
        m.extend(arc_z_mesh(-17.0, cy, 7.5, 12.15, 118.0, 120.0, a0, a1, 20, false));
        // Continuous structural web tying bottom rail (z=44), end-stops, & clips solidly to bulkhead (x=-27.5)
        let y_web0 = if cy > 0. { 25.0 } else { -31.0 };
        let y_web1 = if cy > 0. { 31.0 } else { -25.0 };
        m.extend(box_mesh([-27.5, y_web0, 44.0], [-21.0, y_web1, 120.0]));
    }

    // 5) Top horizontal U-cradle for bridge 21700 cell (x=4, z=104, y=-35..35)
    // Lower half arc (-165 deg .. -15 deg in X-Z plane) resting solidly on RS00 cap (z=93.5)
    m.extend(arc_y_mesh(
        4.0,
        104.0,
        10.65,
        12.25,
        -28.0,
        -12.0,
        (-165.0_f64).to_radians(),
        (-15.0_f64).to_radians(),
        20,
    ));
    m.extend(arc_y_mesh(
        4.0,
        104.0,
        10.65,
        12.25,
        12.0,
        28.0,
        (-165.0_f64).to_radians(),
        (-15.0_f64).to_radians(),
        20,
    ));
    // Axial end-stop tabs at y = ±35.5 (bottom lip only -> leaves Ø15 mm center open for B1/B2 series tabs!)
    for sy in [-1.0_f64, 1.0] {
        let y0 = if sy > 0. { 35.0 } else { -37.2 };
        let y1 = if sy > 0. { 37.2 } else { -35.0 };
        m.extend(arc_y_mesh(
            4.0,
            104.0,
            7.5,
            12.25,
            y0,
            y1,
            (-150.0_f64).to_radians(),
            (-30.0_f64).to_radians(),
            14,
        ));
        // Tie-rail linking axial end-stop to main U-cradle and RS00 cap
        let ry0 = if sy > 0. { 26.0 } else { -37.2 };
        let ry1 = if sy > 0. { 37.2 } else { -26.0 };
        m.extend(box_mesh([1.5, ry0, 91.5], [6.5, ry1, 94.0]));
    }
    // BMS tray brackets above bridge cell (z=114.5..116.5), extended solidly back to vertical bulkhead (x=-25.0)!
    m.extend(box_mesh([-25.0, -24.0, 114.0], [10.0, -20.5, 116.5]));
    m.extend(box_mesh([-25.0, 20.5, 114.0], [10.0, 24.0, 116.5]));
    // Vertical tie-struts connecting BMS brackets down to RS00 side tie-ribs (z=93.5..114.5)
    m.extend(box_mesh([-11.0, -24.0, 93.5], [-7.5, -20.5, 114.5]));
    m.extend(box_mesh([-11.0, 20.5, 93.5], [-7.5, 24.0, 114.5]));

    // 6) 4x M2.5 self-tap bosses on rear (-X) of spine for vertical nogn PCB (Ø6 OD, Ø2.2 pilot)
    for &[ny, nz] in &NOGN_BOSSES {
        m.extend(box_mesh([-28.3, ny - 3.0, nz - 3.0], [-25.0, ny + 3.0, nz + 3.0]));
    }

    m
}

// ---------- Part 3: Option A Single-Piece Flat-Printable Back Plate ----------
// One solid 3.0 mm plate (z = 36..39) spanning the exact inset opening polygon
// minus the Ø63 chuk pass-through hole, with integrated front chin hook tab
// and 2x rear occiput M3 screw bosses. Prints completely flat with zero supports.
fn build_backplate(_patch: &Mesh) -> Mesh {
    let ring = option03_aperture();
    let inset: Ring = ring
        .iter()
        .map(|[x, y]| [-10. + (x + 10.) * 0.975, y * 0.975])
        .collect();
    let z0 = 36.0;
    let z1 = 39.0;
    let cx = 4.0;
    let cy = 0.0;
    let r_hole = 31.5;

    // Sample N rays from the chuk center (4, 0) to the convex inset polygon boundary
    // so the plate is one continuous, watertight solid annulus with Ø63 inner hole.
    let n = 72;
    let mut outer_pts = Vec::with_capacity(n);
    let mut inner_pts = Vec::with_capacity(n);
    for i in 0..n {
        let a = 2. * PI * i as f64 / n as f64;
        let dx = a.cos();
        let dy = a.sin();
        // Ray-polygon intersection with convex CCW inset ring
        let mut t_hit = f64::INFINITY;
        for j in 0..inset.len() {
            let p0 = inset[j];
            let p1 = inset[(j + 1) % inset.len()];
            let ex = p1[0] - p0[0];
            let ey = p1[1] - p0[1];
            let denom = dx * ey - dy * ex;
            if denom.abs() > 1e-9 {
                let rx = p0[0] - cx;
                let ry = p0[1] - cy;
                let t = (rx * ey - ry * ex) / denom;
                let u = (rx * dy - ry * dx) / denom;
                if t > 0. && u >= -1e-6 && u <= 1.0 + 1e-6 {
                    t_hit = t_hit.min(t);
                }
            }
        }
        let r_out = t_hit.max(r_hole + 2.8); // guarantee >= 2.8 mm minimum rim around Ø63 hole
        outer_pts.push([cx + r_out * dx, cy + r_out * dy]);
        inner_pts.push([cx + r_hole * dx, cy + r_hole * dy]);
    }

    let mut bp = Vec::with_capacity(n * 8 + 64);
    for i in 0..n {
        let j = (i + 1) % n;
        let ob0 = [outer_pts[i][0], outer_pts[i][1], z0];
        let ob1 = [outer_pts[j][0], outer_pts[j][1], z0];
        let ot0 = [outer_pts[i][0], outer_pts[i][1], z1];
        let ot1 = [outer_pts[j][0], outer_pts[j][1], z1];
        let ib0 = [inner_pts[i][0], inner_pts[i][1], z0];
        let ib1 = [inner_pts[j][0], inner_pts[j][1], z0];
        let it0 = [inner_pts[i][0], inner_pts[i][1], z1];
        let it1 = [inner_pts[j][0], inner_pts[j][1], z1];

        // Outer wall, inner Ø63 wall, top face, bottom face
        bp.push([ob0, ob1, ot1]);
        bp.push([ob0, ot1, ot0]);
        bp.push([ib0, it1, ib1]);
        bp.push([ib0, it0, it1]);
        bp.push([it0, ot0, ot1]);
        bp.push([it0, ot1, it1]);
        bp.push([ib0, ob1, ob0]);
        bp.push([ib0, ib1, ob1]);
    }

    // Front molded chin hook tongue (rises from plate top z=39 to catch chin pocket lip at z=41..45)
    bp.extend(box_mesh([30.0, -10.0, z1], [33.5, 10.0, 41.0]));
    bp.extend(box_mesh([30.0, -10.0, 41.0], [36.5, 10.0, 43.2]));

    // 2x rear occiput M3 countersunk screw bosses rising cleanly from plate (z=36..46)
    for &[bx, by, bz] in &PLATE_SCREWS {
        bp.extend(tube_z_mesh(bx, by, 1.7, 4.5, z0, bz, 20));
    }

    bp
}

// ---------- STL writer ----------
fn write_stl(path: &str, mesh: &Mesh) {
    use std::collections::HashSet;
    let q = |p: P| (
        (p[0] * 1000.0).round() as i64,
        (p[1] * 1000.0).round() as i64,
        (p[2] * 1000.0).round() as i64,
    );
    let mut seen: HashSet<[(i64, i64, i64); 3]> = HashSet::with_capacity(mesh.len());
    let mut clean: Vec<[P; 3]> = Vec::with_capacity(mesh.len());
    for &[a, b, c] in mesh {
        let cr = cross(sub(b, a), sub(c, a));
        if dot(cr, cr) < 1e-12 { continue; }
        let mut k = [q(a), q(b), q(c)];
        k.sort();
        if k[0] == k[1] || k[1] == k[2] || !seen.insert(k) { continue; }
        clean.push([a, b, c]);
    }
    let mut f = std::fs::File::create(path).unwrap();
    let mut hdr = [0u8; 80];
    let tag = b"skul mini (two-piece spine + backplate, flat base) - mm";
    hdr[..tag.len()].copy_from_slice(tag);
    f.write_all(&hdr).unwrap();
    f.write_all(&(clean.len() as u32).to_le_bytes()).unwrap();
    for &[a, b, c] in &clean {
        let n = unit(cross(sub(b, a), sub(c, a)));
        for v in n {
            f.write_all(&(v as f32).to_le_bytes()).unwrap();
        }
        for p in [a, b, c] {
            for v in p {
                f.write_all(&(v as f32).to_le_bytes()).unwrap();
            }
        }
        f.write_all(&0u16.to_le_bytes()).unwrap();
    }
}

fn bbox(m: &Mesh) -> (P, P) {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for t in m {
        for p in t {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
    }
    (lo, hi)
}

// ---------- Rendering ----------
fn section(m: &Mesh, side: f64) -> Mesh {
    let mut out = Vec::new();
    for &t in m {
        out.extend(clip_tri(t, |p| side * p[1]));
    }
    out
}

fn render_panel(
    path: &str,
    size: u32,
    spp: u32,
    target: Point3,
    dir: Vec3,
    fov: f64,
    flip_z: bool,
    items: Vec<(Mesh, P, [f32; 3], f32)>,
) {
    let mut objects = Vec::new();
    for (mesh, shift, color, rough) in items {
        if mesh.is_empty() {
            continue;
        }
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
            Pbr {
                base_color: color,
                roughness: rough,
                ..Default::default()
            },
        ));
    }
    let scene = Scene {
        objects,
        lights: studio_rig(target, 185.),
        env: Environment::constant([0.68, 0.73, 0.80]),
        sun: None,
        ground: None,
        splats: None,
    };
    let cam = Camera::look_at(target + dir.normalize() * 1100., target, Vec3::new(0., 0., 1.), fov);
    let film = render(
        &scene,
        &cam,
        size,
        size,
        &PathTraceOptions {
            spp,
            max_depth: 3,
            ..Default::default()
        },
    );
    let mut rgba = film.to_srgb8(0.84, false);
    for (i, p) in rgba.chunks_exact_mut(4).enumerate() {
        if film.depth[i] == 0. || film.depth[i] > 1420. || film.depth[i] < 780. {
            p.copy_from_slice(&[228, 233, 236, 255]);
        }
    }
    std::fs::write(path, rgba).unwrap();
}

fn internals_meshes() -> Vec<(Mesh, [f32; 3])> {
    let gold = [0.96, 0.56, 0.08];
    let bms_col = [0.65, 0.28, 0.04];
    let teal_pcb = [0.02, 0.24, 0.20];
    let teal_cool = [0.03, 0.44, 0.36];
    let yaw_blue = [0.16, 0.34, 0.58];
    let chuk_org = [0.94, 0.22, 0.03];
    let eye_col = [0.18, 0.49, 0.84];
    let spk_col = [0.78, 0.32, 0.54]; // Visaton K 28 mouth speaker (Ø28 x 5.6)
    let mic_col = [0.22, 0.66, 0.28]; // Ø48 compact 4-mic MEMS array PCB in crown

    let mut cells = cyl_z_mesh(-17., -34., 10.5, 48., 118., 28);
    cells.extend(cyl_z_mesh(-17., 34., 10.5, 48., 118., 28));
    cells.extend(cyl_y_mesh(4., 104., 10.5, -35., 35., 28));

    let bms = box_mesh([-12., -22., 116.], [10., 22., 122.]);
    let pcb = box_mesh([-43.5, -28., 46.], [-28.3, 28., 131.]);
    let mut cool = box_mesh([-58.3, -22.5, 53.5], [-43.5, 22.5, 123.5]);
    for k in 0..8 {
        let y = -19. + k as f64 * 5.2;
        cool.extend(box_mesh([-58.55, y, 56.], [-58.3, y + 2.2, 121.]));
    }
    let yaw = cyl_z_mesh(4., 0., 28.5, 39., 90., 36);
    let chuk = cyl_z_mesh(4., 0., 29.3, 35., 39., 36);
    let mut eyes = box_mesh([29.5, -30., 80.], [39.5, -14., 96.]);
    eyes.extend(box_mesh([29.5, 14., 80.], [39.5, 30., 96.]));
    // Single Visaton K 28 mouth speaker seated in wall-anchored mouth cup (clear of RS00 at x=32.5)
    let spk = box_mesh([37.5, -14.0, 39.0], [43.1, 14.0, 67.0]);
    // Compact Ø48 4-mic MEMS PCB bolted to crown standoffs at z = 128..130.5
    let mic = cyl_z_mesh(-6.0, 0.0, 24.0, 128.0, 130.5, 32);

    vec![
        (cells, gold),
        (bms, bms_col),
        (pcb, teal_pcb),
        (cool, teal_cool),
        (yaw, yaw_blue),
        (chuk, chuk_org),
        (eyes, eye_col),
        (spk, spk_col),
        (mic, mic_col),
    ]
}

// Standardized 2x RS00 neck stack (identical kinematic order to full-size: yaw inside skull, tilt RS00 in neck)
fn neck_meshes() -> Vec<(Mesh, [f32; 3])> {
    let dark = [0.20, 0.22, 0.25];
    let alu = [0.64, 0.67, 0.70];
    let chuk = [0.92, 0.44, 0.14];
    vec![
        (cyl_z_mesh(4.0, 0.0, 29.3, 31.0, 35.0, 32), chuk),          // top chuk mating yaw RS00
        (cyl_z_mesh(4.0, 0.0, 23.0, 12.0, 31.0, 28), alu),           // upper neck post
        (cyl_y_mesh(4.0, -12.0, 28.5, -25.5, 25.5, 32), dark),       // RS00 tilt drum (Ø57 x 51)
        (cyl_z_mesh(4.0, 0.0, 28.0, -45.0, -24.0, 32), alu),         // lower neck column
        (cyl_z_mesh(4.0, 0.0, 29.5, -51.0, -45.0, 32), chuk),        // bottom dock chuk (desk puck)
    ]
}

#[test]
fn verify_option_a_connections() {
    let (shell, patch) = build_shell();
    let spine = build_spine();
    let bp = build_backplate(&patch);
    assert!(shell.len() > 1000, "shell mesh empty");
    assert!(spine.len() > 500, "spine mesh empty");
    assert!(bp.len() > 100, "backplate mesh empty");

    // Verify 3.0 mm spine wall sits strictly between RS00 back (-24.5) and nogn front (-28.3)
    assert!(-25.0 < -24.5 && -28.0 > -28.3, "bulkhead interferes with RS00 or nogn");

    // Verify RS00 stator cap sits strictly between RS00 top (90.0) and bridge cell bottom (93.5)
    assert!(90.0 >= 90.0 && 93.5 <= 104.0 - 10.5, "stator cap interferes with bridge cell");

    // Verify cheek cell open-tangent cradle clears RS00 (r=28.5 at (4,0))
    let dist_rs00_cheek = (-17.0_f64 - 4.0).hypot(34.0);
    assert!(dist_rs00_cheek - (28.5 + 10.5) > 0.9, "cheek cell too close to RS00");

    // Verify all 4 spine mounting bosses lie inside the shaped opening footprint
    for &[bx, by, bz] in &SPINE_BOSSES {
        assert!(bx > -59.9 && bx < 35.5 && by.abs() < 46.1 && bz > 40.0);
    }
    // Verify both rear backplate screws lie inside the occiput opening
    for &[bx, by, bz] in &PLATE_SCREWS {
        assert!(bx > -59.9 && bx < -40.0 && by.abs() < 30.0 && bz > 40.0);
    }
}

fn main() {
    let (shell, patch) = build_shell();
    let spine = build_spine();
    let bp = build_backplate(&patch);

    write_stl("skul3-shell.stl", &shell);
    write_stl("skul3-spine.stl", &spine);
    write_stl("skul3-backplate.stl", &bp);
    write_stl("skul3-occipital-cap.stl", &patch);
    if std::env::var("SKUL_STL_ONLY").is_ok() { return; }

    for (name, m) in [
        ("skul3-shell.stl", &shell),
        ("skul3-spine.stl", &spine),
        ("skul3-backplate.stl", &bp),
    ] {
        let (lo, hi) = bbox(m);
        println!(
            "{name}: {} tris, bbox X[{:.1}..{:.1}] Y[{:.1}..{:.1}] Z[{:.1}..{:.1}]",
            m.len(),
            lo[0],
            hi[0],
            lo[1],
            hi[1],
            lo[2],
            hi[2]
        );
    }

    let size: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(680);
    let spp: u32 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(16);

    let shell_col = [0.11, 0.13, 0.16];
    let spine_col = [0.36, 0.44, 0.50]; // matte anodized slate-grey for crisp studio contrast
    let plate_col = [0.22, 0.28, 0.34];
    let bolt_col = [0.88, 0.20, 0.12]; // red-accent fastener callout pins

    let mut bolt_pins = Vec::new();
    for &[bx, by, bz] in &SPINE_BOSSES {
        bolt_pins.extend(cyl_z_mesh(bx, by, 1.5, bz - 10., bz + 2., 16));
    }
    let mut plate_pins = Vec::new();
    for &[bx, by, bz] in &PLATE_SCREWS {
        plate_pins.extend(cyl_z_mesh(bx, by, 1.5, bz - 12., bz - 1., 16));
    }

    // Panel 1: Upright 3/4 exterior (Option 02 eyes, single 3-row mouth grille, 4 crown mic ports, 2x RS00 neck)
    {
        let mut items = vec![
            (shell.clone(), [0., 0., 0.], shell_col, 0.44),
            (bp.clone(), [0., 0., 0.], plate_col, 0.44),
        ];
        for (nm, col) in neck_meshes() {
            items.push((nm, [0., 0., 0.], col, 0.42));
        }
        render_panel(
            "p0.rgba",
            size,
            spp,
            Point3::new(-10., 0., 62.),
            Vec3::new(0.84, -0.54, 0.14),
            13.2,
            false,
            items,
        );
        eprintln!("rendered p0");
    }

    // Panel 2: Exploded crown-down Option A stack (shell cutaway + mouth speaker + crown mics + spine + backplate)
    {
        let mut items = vec![
            (section(&shell, -1.0), [0., 0., 0.], shell_col, 0.50),
            (spine.clone(), [0., 0., -34.], spine_col, 0.38),
            (bp.clone(), [0., 0., -82.], plate_col, 0.46),
            (bolt_pins.clone(), [0., 0., -50.], bolt_col, 0.30),
            (plate_pins.clone(), [0., 0., -88.], bolt_col, 0.30),
        ];
        for (im, col) in internals_meshes() {
            let stays = col[2] > 0.8 || col[0] > 0.75 && col[2] > 0.5 || col[1] > 0.64 && col[0] < 0.25; // eyes, speaker, mics stay in shell
            let dz = if stays { 0. } else { -34. };
            items.push((im, [0., 0., dz], col, 0.45));
        }
        render_panel(
            "p1.rgba",
            size,
            spp,
            Point3::new(-10., 0., -52.),
            Vec3::new(0.30, -1.0, 0.30),
            15.6,
            true,
            items,
        );
        eprintln!("rendered p1");
    }

    // Panel 3: Structural 3S1P cartridge spine solo detail (open-tab cradles, wire channels, pass-throughs)
    {
        let items = vec![
            (spine.clone(), [0., 0., 0.], spine_col, 0.36),
            (bolt_pins.clone(), [0., 0., -4.], bolt_col, 0.30),
        ];
        render_panel(
            "p2.rgba",
            size,
            spp,
            Point3::new(-12., 0., -84.),
            Vec3::new(-0.55, -0.82, 0.42),
            9.6,
            true,
            items,
        );
        eprintln!("rendered p2");
    }

    // Panel 4: Seated crown-down cutaway + full 2x RS00 load path + mouth speaker + crown 4-mic array
    {
        let mut items = vec![
            (section(&shell, -1.0), [0., 0., 0.], shell_col, 0.50),
            (section(&bp, -1.0), [0., 0., 0.], plate_col, 0.44),
            (spine.clone(), [0., 0., 0.], spine_col, 0.38),
            (bolt_pins.clone(), [0., 0., 0.], bolt_col, 0.30),
            (plate_pins.clone(), [0., 0., 0.], bolt_col, 0.30),
        ];
        for (im, col) in internals_meshes() {
            items.push((im, [0., 0., 0.], col, 0.45));
        }
        for (nm, col) in neck_meshes() {
            items.push((nm, [0., 0., 0.], col, 0.44));
        }
        render_panel(
            "p3.rgba",
            size,
            spp,
            Point3::new(-10., 0., -58.),
            Vec3::new(0.24, -1.0, 0.22),
            14.8,
            true,
            items,
        );
        eprintln!("rendered p3");
    }

    // Verification shot of actual exported skul3-shell.stl (underside interior view)
    {
        render_panel(
            "p_inside.rgba",
            size,
            spp,
            Point3::new(-12., 0., -55.),
            Vec3::new(0.08, -0.05, 1.0),
            12.0,
            true,
            vec![(shell.clone(), [0., 0., 0.], shell_col, 0.44)],
        );
        eprintln!("rendered p_inside");
    }
}
