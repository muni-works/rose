use std::f64::consts::PI;
use std::fs;
use std::io::Write;
use std::sync::Arc;

const BOARD_W: f64 = 66.0;
const BOARD_H: f64 = 20.0;
const BOARD_T: f64 = 1.6;
const CORNER_R: f64 = 1.0;

// Texture resolution for PCB top/bottom faces (40 px/mm -> 2640 x 800)
const TEX_PPM: f64 = 40.0;
const TEX_W: usize = 2640;
const TEX_H: usize = 800;

// ---------- Minimal S-Expression Parser ----------
#[derive(Debug, Clone)]
enum Sexp {
    Atom(String),
    List(Vec<Sexp>),
}
impl Sexp {
    fn as_atom(&self) -> Option<&str> {
        match self { Sexp::Atom(s) => Some(s.as_str()), _ => None }
    }
    fn as_list(&self) -> Option<&[Sexp]> {
        match self { Sexp::List(v) => Some(v.as_slice()), _ => None }
    }
    fn tag(&self) -> Option<&str> {
        self.as_list()?.first()?.as_atom()
    }
    fn find(&self, key: &str) -> Option<&[Sexp]> {
        for c in self.as_list()? {
            if c.tag() == Some(key) { return c.as_list(); }
        }
        None
    }
}
fn parse_sexp(input: &str) -> Sexp {
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut stack: Vec<Vec<Sexp>> = vec![Vec::new()];
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() { i += 1; continue; }
        if b == b'(' {
            stack.push(Vec::new());
            i += 1;
        } else if b == b')' {
            let list = stack.pop().expect("unmatched )");
            stack.last_mut().unwrap().push(Sexp::List(list));
            i += 1;
        } else if b == b'"' {
            i += 1;
            let mut s = String::new();
            while i < bytes.len() && bytes[i] != b'"' {
                if bytes[i] == b'\\' && i + 1 < bytes.len() { i += 1; }
                s.push(bytes[i] as char);
                i += 1;
            }
            i += 1;
            stack.last_mut().unwrap().push(Sexp::Atom(s));
        } else {
            let start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'(' && bytes[i] != b')' {
                i += 1;
            }
            stack.last_mut().unwrap().push(Sexp::Atom(input[start..i].to_string()));
        }
    }
    stack.pop().unwrap().into_iter().next().unwrap()
}
fn f64_at(list: &[Sexp], idx: usize) -> f64 {
    list[idx].as_atom().unwrap().parse().unwrap()
}

// ---------- 3D Vector Math ----------
#[derive(Clone, Copy, Debug, Default)]
struct Vec3 { x: f64, y: f64, z: f64 }
impl Vec3 {
    const fn new(x: f64, y: f64, z: f64) -> Self { Self { x, y, z } }
    fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
    fn sub(self, o: Self) -> Self { Self::new(self.x - o.x, self.y - o.y, self.z - o.z) }
    fn mul(self, s: f64) -> Self { Self::new(self.x * s, self.y * s, self.z * s) }
    fn cmul(self, o: Self) -> Self { Self::new(self.x * o.x, self.y * o.y, self.z * o.z) }
    fn dot(self, o: Self) -> f64 { self.x * o.x + self.y * o.y + self.z * o.z }
    fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    fn len2(self) -> f64 { self.dot(self) }
    fn len(self) -> f64 { self.len2().sqrt() }
    fn norm(self) -> Self {
        let l = self.len();
        if l > 1e-12 { self.mul(1.0 / l) } else { Self::new(0.0, 0.0, 1.0) }
    }
    fn min(self, o: Self) -> Self { Self::new(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z)) }
    fn max(self, o: Self) -> Self { Self::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z)) }
    fn lerp(self, o: Self, t: f64) -> Self { self.mul(1.0 - t).add(o.mul(t)) }
    fn clamp01(self) -> Self { Self::new(self.x.clamp(0.0, 1.0), self.y.clamp(0.0, 1.0), self.z.clamp(0.0, 1.0)) }
}

// Fast Xoshiro-style PRNG
struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self { Self(seed.wrapping_add(0x9E3779B97F4A7C15)) }
    fn next_u64(&mut self) -> u64 {
        let mut z = self.0.wrapping_add(0x9E3779B97F4A7C15);
        self.0 = z;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn f(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64))
    }
}

// ---------- PBR Materials ----------
#[derive(Clone, Copy)]
struct Material {
    albedo: Vec3,
    metallic: f64,
    roughness: f64,
    emission: Vec3,
}

const MAT_IC_EPOXY: Material = Material { albedo: Vec3::new(0.032, 0.034, 0.038), metallic: 0.0, roughness: 0.38, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_IC_MARK: Material = Material { albedo: Vec3::new(0.22, 0.23, 0.24), metallic: 0.0, roughness: 0.62, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_TIN_LEAD: Material = Material { albedo: Vec3::new(0.84, 0.85, 0.87), metallic: 0.96, roughness: 0.20, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_GOLD: Material = Material { albedo: Vec3::new(0.94, 0.74, 0.30), metallic: 0.98, roughness: 0.16, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_NICKEL: Material = Material { albedo: Vec3::new(0.78, 0.76, 0.72), metallic: 0.94, roughness: 0.26, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_SHUNT_ALLOY: Material = Material { albedo: Vec3::new(0.72, 0.54, 0.42), metallic: 0.92, roughness: 0.28, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_MLCC_TAN: Material = Material { albedo: Vec3::new(0.56, 0.36, 0.18), metallic: 0.0, roughness: 0.24, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_MLCC_DARK: Material = Material { albedo: Vec3::new(0.42, 0.25, 0.12), metallic: 0.0, roughness: 0.22, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_RES_BODY: Material = Material { albedo: Vec3::new(0.025, 0.028, 0.035), metallic: 0.0, roughness: 0.18, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_CERAMIC_WHITE: Material = Material { albedo: Vec3::new(0.88, 0.86, 0.82), metallic: 0.0, roughness: 0.28, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_FERRITE: Material = Material { albedo: Vec3::new(0.11, 0.115, 0.125), metallic: 0.15, roughness: 0.48, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_XT30_YELLOW: Material = Material { albedo: Vec3::new(0.95, 0.68, 0.04), metallic: 0.0, roughness: 0.32, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_JST_CREAM: Material = Material { albedo: Vec3::new(0.90, 0.86, 0.76), metallic: 0.0, roughness: 0.36, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_HEADER_BLACK: Material = Material { albedo: Vec3::new(0.04, 0.042, 0.046), metallic: 0.0, roughness: 0.42, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_STEEL: Material = Material { albedo: Vec3::new(0.76, 0.78, 0.80), metallic: 0.94, roughness: 0.25, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_FUSE_GREEN: Material = Material { albedo: Vec3::new(0.08, 0.38, 0.18), metallic: 0.0, roughness: 0.30, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_LED_ON_GREEN: Material = Material { albedo: Vec3::new(0.15, 0.95, 0.45), metallic: 0.0, roughness: 0.12, emission: Vec3::new(0.45, 3.8, 1.35) };
const MAT_LED_OFF: Material = Material { albedo: Vec3::new(0.65, 0.72, 0.68), metallic: 0.0, roughness: 0.18, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_FR4_EDGE: Material = Material { albedo: Vec3::new(0.20, 0.21, 0.16), metallic: 0.0, roughness: 0.68, emission: Vec3::new(0.0, 0.0, 0.0) };
const MAT_XTAL_LID: Material = Material { albedo: Vec3::new(0.84, 0.76, 0.56), metallic: 0.95, roughness: 0.22, emission: Vec3::new(0.0, 0.0, 0.0) };

// ---------- 3D Primitives & BVH ----------
#[derive(Clone)]
enum Prim {
    // Oriented Box: center, half-extents, local axes u, v, w (orthonormal)
    Obb {
        c: Vec3,
        h: Vec3,
        u: Vec3,
        v: Vec3,
        w: Vec3,
        mat: Material,
    },
    // Cylinder along arbitrary axis (or Z) from p0 to p1 with radius r
    Cyl {
        p0: Vec3,
        p1: Vec3,
        r: f64,
        mat: Material,
    },
}

#[derive(Clone, Copy)]
struct Aabb {
    min: Vec3,
    max: Vec3,
}
impl Aabb {
    fn empty() -> Self {
        Self { min: Vec3::new(1e30, 1e30, 1e30), max: Vec3::new(-1e30, -1e30, -1e30) }
    }
    fn union(self, o: Self) -> Self {
        Self { min: self.min.min(o.min), max: self.max.max(o.max) }
    }
    fn hit(&self, ro: Vec3, inv_d: Vec3, t_max: f64) -> bool {
        let tx1 = (self.min.x - ro.x) * inv_d.x;
        let tx2 = (self.max.x - ro.x) * inv_d.x;
        let mut tmin = tx1.min(tx2);
        let mut tmax = tx1.max(tx2);
        let ty1 = (self.min.y - ro.y) * inv_d.y;
        let ty2 = (self.max.y - ro.y) * inv_d.y;
        tmin = tmin.max(ty1.min(ty2));
        tmax = tmax.min(ty1.max(ty2));
        let tz1 = (self.min.z - ro.z) * inv_d.z;
        let tz2 = (self.max.z - ro.z) * inv_d.z;
        tmin = tmin.max(tz1.min(tz2));
        tmax = tmax.min(tz1.max(tz2));
        tmax >= tmin.max(1e-5) && tmin < t_max
    }
}

impl Prim {
    fn bounds(&self) -> Aabb {
        match *self {
            Prim::Obb { c, h, u, v, w, .. } => {
                let ex = u.x.abs() * h.x + v.x.abs() * h.y + w.x.abs() * h.z;
                let ey = u.y.abs() * h.x + v.y.abs() * h.y + w.y.abs() * h.z;
                let ez = u.z.abs() * h.x + v.z.abs() * h.y + w.z.abs() * h.z;
                let e = Vec3::new(ex, ey, ez);
                Aabb { min: c.sub(e), max: c.add(e) }
            }
            Prim::Cyl { p0, p1, r, .. } => {
                let pad = Vec3::new(r, r, r);
                Aabb { min: p0.min(p1).sub(pad), max: p0.max(p1).add(pad) }
            }
        }
    }
    fn hit(&self, ro: Vec3, rd: Vec3, t_max: f64) -> Option<(f64, Vec3, Material)> {
        match *self {
            Prim::Obb { c, h, u, v, w, mat } => {
                let d = ro.sub(c);
                let lro = Vec3::new(d.dot(u), d.dot(v), d.dot(w));
                let lrd = Vec3::new(rd.dot(u), rd.dot(v), rd.dot(w));
                let mut tmin = 1e-5f64;
                let mut tmax = t_max;
                let mut hit_axis = 0i32;
                let mut hit_sign = 1.0f64;
                let ro_a = [lro.x, lro.y, lro.z];
                let rd_a = [lrd.x, lrd.y, lrd.z];
                let h_a = [h.x, h.y, h.z];
                for axis in 0..3 {
                    if rd_a[axis].abs() < 1e-12 {
                        if ro_a[axis] < -h_a[axis] || ro_a[axis] > h_a[axis] { return None; }
                    } else {
                        let inv = 1.0 / rd_a[axis];
                        let mut t1 = (-h_a[axis] - ro_a[axis]) * inv;
                        let mut t2 = (h_a[axis] - ro_a[axis]) * inv;
                        let mut s = -1.0;
                        if t1 > t2 { std::mem::swap(&mut t1, &mut t2); s = 1.0; }
                        if t1 > tmin {
                            tmin = t1;
                            hit_axis = axis as i32;
                            hit_sign = s;
                        }
                        if t2 < tmax { tmax = t2; }
                        if tmin > tmax { return None; }
                    }
                }
                if tmin <= 1e-5 || tmin >= t_max { return None; }
                let n = match hit_axis {
                    0 => u.mul(hit_sign),
                    1 => v.mul(hit_sign),
                    _ => w.mul(hit_sign),
                };
                Some((tmin, n, mat))
            }
            Prim::Cyl { p0, p1, r, mat } => {
                let ba = p1.sub(p0);
                let baba = ba.dot(ba);
                if baba < 1e-12 { return None; }
                let oc = ro.sub(p0);
                let bard = ba.dot(rd);
                let baoc = ba.dot(oc);
                let k2 = baba - bard * bard;
                let k1 = baba * oc.dot(rd) - baoc * bard;
                let k0 = baba * oc.dot(oc) - baoc * baoc - r * r * baba;
                let mut best_t = t_max;
                let mut best_n = Vec3::new(0.0, 0.0, 1.0);
                let mut hit = false;

                let h = k1 * k1 - k2 * k0;
                if h >= 0.0 && k2.abs() > 1e-12 {
                    let sh = h.sqrt();
                    let t = (-k1 - sh) / k2;
                    if t > 1e-5 && t < best_t {
                        let y = baoc + t * bard;
                        if y > 0.0 && y < baba {
                            best_t = t;
                            best_n = oc.add(rd.mul(t)).sub(ba.mul(y / baba)).norm();
                            hit = true;
                        }
                    }
                }
                // Caps
                if bard.abs() > 1e-12 {
                    for &(cap_y, sign) in &[(0.0f64, -1.0f64), (baba, 1.0f64)] {
                        let t = (cap_y - baoc) / bard;
                        if t > 1e-5 && t < best_t {
                            let p = ro.add(rd.mul(t));
                            let cap_c = if sign < 0.0 { p0 } else { p1 };
                            if p.sub(cap_c).len2() <= r * r {
                                best_t = t;
                                best_n = ba.norm().mul(sign);
                                hit = true;
                            }
                        }
                    }
                }
                if hit { Some((best_t, best_n, mat)) } else { None }
            }
        }
    }
}

struct BvhNode {
    aabb: Aabb,
    left: usize,
    right: usize,
    start: usize,
    count: usize,
}
struct Bvh {
    nodes: Vec<BvhNode>,
    prims: Vec<Prim>,
}
impl Bvh {
    fn build(mut prims: Vec<Prim>) -> Self {
        let mut nodes = Vec::with_capacity(prims.len() * 2);
        let n = prims.len();
        if n > 0 {
            Self::build_rec(&mut nodes, &mut prims, 0, n);
        }
        Self { nodes, prims }
    }
    fn build_rec(nodes: &mut Vec<BvhNode>, prims: &mut [Prim], start: usize, end: usize) -> usize {
        let mut aabb = Aabb::empty();
        for p in &prims[start..end] {
            aabb = aabb.union(p.bounds());
        }
        let idx = nodes.len();
        let count = end - start;
        nodes.push(BvhNode { aabb, left: 0, right: 0, start, count });
        if count <= 4 {
            return idx;
        }
        let ext = aabb.max.sub(aabb.min);
        let axis = if ext.x >= ext.y && ext.x >= ext.z { 0 } else if ext.y >= ext.z { 1 } else { 2 };
        let mid = (start + end) / 2;
        prims[start..end].select_nth_unstable_by(mid - start, |a, b| {
            let ba = a.bounds();
            let bb = b.bounds();
            let ca = match axis { 0 => ba.min.x + ba.max.x, 1 => ba.min.y + ba.max.y, _ => ba.min.z + ba.max.z };
            let cb = match axis { 0 => bb.min.x + bb.max.x, 1 => bb.min.y + bb.max.y, _ => bb.min.z + bb.max.z };
            ca.partial_cmp(&cb).unwrap()
        });
        let left = Self::build_rec(nodes, prims, start, mid);
        let right = Self::build_rec(nodes, prims, mid, end);
        nodes[idx].left = left;
        nodes[idx].right = right;
        nodes[idx].count = 0;
        idx
    }
    fn hit(&self, ro: Vec3, rd: Vec3, mut t_max: f64) -> Option<(f64, Vec3, Material)> {
        if self.nodes.is_empty() { return None; }
        let inv_d = Vec3::new(1.0 / rd.x, 1.0 / rd.y, 1.0 / rd.z);
        let mut stack = [0usize; 64];
        let mut sp = 0usize;
        stack[sp] = 0;
        sp += 1;
        let mut best: Option<(f64, Vec3, Material)> = None;
        while sp > 0 {
            sp -= 1;
            let node = &self.nodes[stack[sp]];
            if !node.aabb.hit(ro, inv_d, t_max) { continue; }
            if node.count > 0 {
                for p in &self.prims[node.start..(node.start + node.count)] {
                    if let Some((t, n, m)) = p.hit(ro, rd, t_max) {
                        t_max = t;
                        best = Some((t, n, m));
                    }
                }
            } else {
                stack[sp] = node.left;
                sp += 1;
                stack[sp] = node.right;
                sp += 1;
            }
        }
        best
    }
}

// ---------- PCB Surface Maps (Front & Back) ----------
// Encoded per pixel:
// bit 0: copper present (trace or zone)
// bit 1: exposed gold pad / via annular ring
// bit 2: silkscreen white
// bit 3: drilled through-hole
struct PcbMaps {
    top: Vec<u8>,
    bot: Vec<u8>,
    holes: Vec<(f64, f64, f64)>, // (x, y, radius)
}

fn dist_pt_seg(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let l2 = dx * dx + dy * dy;
    if l2 < 1e-12 { return (px - x1).hypot(py - y1); }
    let t = (((px - x1) * dx + (py - y1) * dy) / l2).clamp(0.0, 1.0);
    (px - (x1 + t * dx)).hypot(py - (y1 + t * dy))
}

fn raster_rect(buf: &mut [u8], x0: f64, y0: f64, x1: f64, y1: f64, bit: u8) {
    let ix0 = (x0 * TEX_PPM).floor().max(0.0) as usize;
    let ix1 = ((x1 * TEX_PPM).ceil() as usize).min(TEX_W - 1);
    let iy0 = (y0 * TEX_PPM).floor().max(0.0) as usize;
    let iy1 = ((y1 * TEX_PPM).ceil() as usize).min(TEX_H - 1);
    for y in iy0..=iy1 {
        let row = y * TEX_W;
        for x in ix0..=ix1 {
            buf[row + x] |= bit;
        }
    }
}

fn raster_seg(buf: &mut [u8], x1: f64, y1: f64, x2: f64, y2: f64, w: f64, bit: u8) {
    let r = w * 0.5;
    let ix0 = ((x1.min(x2) - r) * TEX_PPM).floor().max(0.0) as usize;
    let ix1 = (((x1.max(x2) + r) * TEX_PPM).ceil() as usize).min(TEX_W - 1);
    let iy0 = ((y1.min(y2) - r) * TEX_PPM).floor().max(0.0) as usize;
    let iy1 = (((y1.max(y2) + r) * TEX_PPM).ceil() as usize).min(TEX_H - 1);
    for y in iy0..=iy1 {
        let wy = (y as f64 + 0.5) / TEX_PPM;
        let row = y * TEX_W;
        for x in ix0..=ix1 {
            let wx = (x as f64 + 0.5) / TEX_PPM;
            if dist_pt_seg(wx, wy, x1, y1, x2, y2) <= r {
                buf[row + x] |= bit;
            }
        }
    }
}

fn raster_circ(buf: &mut [u8], cx: f64, cy: f64, r: f64, bit: u8) {
    let ix0 = ((cx - r) * TEX_PPM).floor().max(0.0) as usize;
    let ix1 = (((cx + r) * TEX_PPM).ceil() as usize).min(TEX_W - 1);
    let iy0 = ((cy - r) * TEX_PPM).floor().max(0.0) as usize;
    let iy1 = (((cy + r) * TEX_PPM).ceil() as usize).min(TEX_H - 1);
    for y in iy0..=iy1 {
        let wy = (y as f64 + 0.5) / TEX_PPM;
        let row = y * TEX_W;
        for x in ix0..=ix1 {
            let wx = (x as f64 + 0.5) / TEX_PPM;
            if (wx - cx).hypot(wy - cy) <= r {
                buf[row + x] |= bit;
            }
        }
    }
}

// Local-to-world transform for a footprint at (fx, fy, frot) on front (is_back=false) or back (is_back=true)
// World coordinate convention:
// X in [0, 66] mm, Y in [0, 20] mm (KiCad Y flipped to Y_world = BOARD_H - y_kicad so right-handed +Z is UP = F.Cu!)
// PCB substrate spans Z in [-BOARD_T/2, +BOARD_T/2] = [-0.8, +0.8] mm.
struct FpXform {
    fx: f64,
    fy: f64,
    cs: f64,
    sn: f64,
    is_back: bool,
}
impl FpXform {
    fn new(fx: f64, fy: f64, frot_deg: f64, is_back: bool) -> Self {
        let rad = -frot_deg.to_radians();
        Self { fx, fy, cs: rad.cos(), sn: rad.sin(), is_back }
    }
    fn pt(&self, lx: f64, ly: f64, lz: f64) -> Vec3 {
        let ly_m = if self.is_back { -ly } else { ly };
        let kx = self.fx + lx * self.cs - ly_m * self.sn;
        let ky = self.fy + lx * self.sn + ly_m * self.cs;
        let z = if self.is_back { -BOARD_T * 0.5 - lz } else { BOARD_T * 0.5 + lz };
        Vec3::new(kx, BOARD_H - ky, z)
    }
    fn add_box(&self, prims: &mut Vec<Prim>, cx: f64, cy: f64, cz: f64, sx: f64, sy: f64, sz: f64, mat: Material) {
        let c = self.pt(cx, cy, cz);
        // Local +X in world: (cs, -sn, 0) because ky -> BOARD_H - ky flips Y
        let u = Vec3::new(self.cs, -self.sn, 0.0).norm();
        // Local +Y in world (mirrored on B.Cu to match KiCad back-side footprint mirror)
        let v_sign = if self.is_back { -1.0 } else { 1.0 };
        let v = Vec3::new(-self.sn * v_sign, -self.cs * v_sign, 0.0).norm();
        let w = if self.is_back { Vec3::new(0.0, 0.0, -1.0) } else { Vec3::new(0.0, 0.0, 1.0) };
        prims.push(Prim::Obb {
            c,
            h: Vec3::new(sx * 0.5, sy * 0.5, sz * 0.5),
            u,
            v,
            w,
            mat,
        });
    }
    fn add_cyl(&self, prims: &mut Vec<Prim>, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, r: f64, mat: Material) {
        prims.push(Prim::Cyl {
            p0: self.pt(x0, y0, z0),
            p1: self.pt(x1, y1, z1),
            r,
            mat,
        });
    }
}

// ---------- Procedural 3D Component Modeling for All 31 Footprints ----------
fn add_smd_chip(xf: &FpXform, prims: &mut Vec<Prim>, l: f64, w: f64, h: f64, body_mat: Material, is_res: bool) {
    let cap_l = (l * 0.24).clamp(0.22, 0.85);
    let mid_l = (l - 1.6 * cap_l).max(l * 0.35);
    if is_res {
        // White ceramic substrate + dark resistor film on top + shiny tin endcaps
        xf.add_box(prims, 0.0, 0.0, h * 0.42, mid_l, w * 0.96, h * 0.78, MAT_CERAMIC_WHITE);
        xf.add_box(prims, 0.0, 0.0, h * 0.86, mid_l * 0.96, w * 0.94, h * 0.22, body_mat);
    } else {
        xf.add_box(prims, 0.0, 0.0, h * 0.50, mid_l, w * 0.96, h * 0.96, body_mat);
    }
    // Endcaps
    let ex = (l - cap_l) * 0.5;
    xf.add_box(prims, -ex, 0.0, h * 0.50, cap_l, w, h, MAT_TIN_LEAD);
    xf.add_box(prims, ex, 0.0, h * 0.50, cap_l, w, h, MAT_TIN_LEAD);
    // Subtle solder fillet toe
    xf.add_box(prims, -ex - cap_l * 0.45, 0.0, 0.08, 0.14, w * 0.88, 0.16, MAT_TIN_LEAD);
    xf.add_box(prims, ex + cap_l * 0.45, 0.0, 0.08, 0.14, w * 0.88, 0.16, MAT_TIN_LEAD);
}

fn add_gull_wing_lead(xf: &FpXform, prims: &mut Vec<Prim>, px: f64, py: f64, dir_x: f64, dir_y: f64, lead_w: f64, body_z: f64, reach: f64) {
    // Foot on pad
    let fx = px + dir_x * (reach * 0.72);
    let fy = py + dir_y * (reach * 0.72);
    let sx = if dir_x.abs() > 0.5 { reach * 0.55 } else { lead_w };
    let sy = if dir_y.abs() > 0.5 { reach * 0.55 } else { lead_w };
    xf.add_box(prims, fx, fy, 0.08, sx, sy, 0.14, MAT_TIN_LEAD);
    // Shoulder out of package
    let shx = px + dir_x * (reach * 0.18);
    let shy = py + dir_y * (reach * 0.18);
    let ssx = if dir_x.abs() > 0.5 { reach * 0.36 } else { lead_w };
    let ssy = if dir_y.abs() > 0.5 { reach * 0.36 } else { lead_w };
    xf.add_box(prims, shx, shy, body_z, ssx, ssy, 0.14, MAT_TIN_LEAD);
    // Sloped leg connecting shoulder to foot
    let leg_x = px + dir_x * (reach * 0.42);
    let leg_y = py + dir_y * (reach * 0.42);
    let lsx = if dir_x.abs() > 0.5 { 0.15 } else { lead_w };
    let lsy = if dir_y.abs() > 0.5 { 0.15 } else { lead_w };
    xf.add_box(prims, leg_x, leg_y, body_z * 0.52, lsx, lsy, body_z, MAT_TIN_LEAD);
}

fn build_component(fp_name: &str, refdes: &str, xf: &FpXform, prims: &mut Vec<Prim>) {
    if fp_name.contains("AMASS_XT30PW_2+2_M") {
        // Right-angle AMASS XT30PW(2+2)-M: low-profile 5.0 mm tall, yellow shroud exits sideways (+ly -> +X board edge)
        let cx = 4.35;
        // Solid rear base block over THT pins (ly in [-2.6, 2.6], z in [0, 5.0])
        xf.add_box(prims, cx, 0.0, 2.5, 14.0, 5.2, 5.0, MAT_XT30_YELLOW);
        // Horizontal mating shroud extending outward along +ly (ly in [2.6, 9.0], open mouth at ly=9.0!)
        xf.add_box(prims, cx, 5.8, 0.45, 14.0, 6.4, 0.9, MAT_XT30_YELLOW); // bottom wall
        xf.add_box(prims, cx, 5.8, 4.55, 14.0, 6.4, 0.9, MAT_XT30_YELLOW); // top wall
        xf.add_box(prims, -2.15, 5.8, 2.5, 1.0, 6.4, 5.0, MAT_XT30_YELLOW); // left side wall
        xf.add_box(prims, 10.85, 5.8, 2.5, 1.0, 6.4, 5.0, MAT_XT30_YELLOW); // right side wall
        xf.add_box(prims, 6.95, 5.5, 2.5, 0.85, 5.8, 4.2, MAT_XT30_YELLOW); // power/signal divider
        // 2x 2.0 mm machined gold bullet pins exiting horizontally along +ly
        xf.add_cyl(prims, 0.0, 1.8, 2.5, 0.0, 8.3, 2.5, 0.98, MAT_GOLD);
        xf.add_cyl(prims, 5.0, 1.8, 2.5, 5.0, 8.3, 2.5, 0.98, MAT_GOLD);
        // Vertical THT legs + bottom solder fillets
        xf.add_cyl(prims, 0.0, 0.0, -2.2, 0.0, 0.0, 2.5, 0.80, MAT_GOLD);
        xf.add_cyl(prims, 5.0, 0.0, -2.2, 5.0, 0.0, 2.5, 0.80, MAT_GOLD);
        xf.add_cyl(prims, 0.0, 0.0, -1.65, 0.0, 0.0, -2.25, 1.25, MAT_TIN_LEAD);
        xf.add_cyl(prims, 5.0, 0.0, -1.65, 5.0, 0.0, -2.25, 1.25, MAT_TIN_LEAD);
        // 2x horizontal gold signal pins inside right cavity + THT tails
        xf.add_cyl(prims, 8.75, 1.8, 1.6, 8.75, 7.6, 1.6, 0.38, MAT_GOLD);
        xf.add_cyl(prims, 8.75, 1.8, 3.4, 8.75, 7.6, 3.4, 0.38, MAT_GOLD);
        xf.add_cyl(prims, 8.75, -1.0, -2.0, 8.75, -1.0, 1.6, 0.38, MAT_GOLD);
        xf.add_cyl(prims, 8.75, 1.0, -2.0, 8.75, 1.0, 3.4, 0.38, MAT_GOLD);
    } else if fp_name.contains("AMASS_XT30PB_2+2_M") {
        // Yellow PA66 housing: x in [-2.65, 11.35], y in [-2.6, 2.6], height 9.2 mm
        let cx = 4.35;
        // Solid base
        xf.add_box(prims, cx, 0.0, 1.3, 14.0, 5.2, 2.6, MAT_XT30_YELLOW);
        // Outer shroud walls (open top cavity so gold bullet pins shine inside!)
        xf.add_box(prims, cx, -2.15, 5.6, 14.0, 0.9, 6.2, MAT_XT30_YELLOW);
        xf.add_box(prims, cx, 2.15, 5.6, 14.0, 0.9, 6.2, MAT_XT30_YELLOW);
        xf.add_box(prims, -2.15, 0.0, 5.6, 1.0, 5.2, 6.2, MAT_XT30_YELLOW);
        xf.add_box(prims, 10.85, 0.0, 5.6, 1.0, 5.2, 6.2, MAT_XT30_YELLOW);
        // Internal divider between power bullets and signal pins
        xf.add_box(prims, 6.95, 0.0, 5.2, 0.85, 3.8, 5.4, MAT_XT30_YELLOW);
        // 2x 2.0 mm machined gold bullet pins at (0, 0) and (5, 0)
        xf.add_cyl(prims, 0.0, 0.0, -2.4, 0.0, 0.0, 7.6, 0.98, MAT_GOLD);
        xf.add_cyl(prims, 5.0, 0.0, -2.4, 5.0, 0.0, 7.6, 0.98, MAT_GOLD);
        // 2x signal gold pins at (8.75, -1) and (8.75, 1)
        xf.add_cyl(prims, 8.75, -1.0, -2.2, 8.75, -1.0, 7.0, 0.42, MAT_GOLD);
        xf.add_cyl(prims, 8.75, 1.0, -2.2, 8.75, 1.0, 7.0, 0.42, MAT_GOLD);
        // Solder fillets on bottom side
        xf.add_cyl(prims, 0.0, 0.0, -1.65, 0.0, 0.0, -2.25, 1.25, MAT_TIN_LEAD);
        xf.add_cyl(prims, 5.0, 0.0, -1.65, 5.0, 0.0, -2.25, 1.25, MAT_TIN_LEAD);
    } else if fp_name.contains("QFN-60") {
        // RP2350A 7x7x0.85 mm QFN-60
        xf.add_box(prims, 0.0, 0.0, 0.40, 7.0, 7.0, 0.78, MAT_IC_EPOXY);
        xf.add_box(prims, 0.0, 0.0, 0.82, 6.72, 6.72, 0.08, MAT_IC_EPOXY);
        // Laser-etched marking + pin 1 dot
        xf.add_cyl(prims, -2.6, -2.6, 0.85, -2.6, -2.6, 0.88, 0.30, MAT_IC_MARK);
        xf.add_box(prims, 0.0, -0.8, 0.865, 3.6, 0.45, 0.02, MAT_IC_MARK);
        xf.add_box(prims, 0.0, 0.4, 0.865, 2.8, 0.35, 0.02, MAT_IC_MARK);
        xf.add_box(prims, 0.0, 1.3, 0.865, 2.0, 0.25, 0.02, MAT_IC_MARK);
        // 15 tin perimeter leads per side (pitch 0.4 mm)
        for k in 0..15 {
            let p = (k as f64 - 7.0) * 0.4;
            xf.add_box(prims, -3.52, p, 0.14, 0.24, 0.20, 0.24, MAT_TIN_LEAD);
            xf.add_box(prims, 3.52, p, 0.14, 0.24, 0.20, 0.24, MAT_TIN_LEAD);
            xf.add_box(prims, p, -3.52, 0.14, 0.20, 0.24, 0.24, MAT_TIN_LEAD);
            xf.add_box(prims, p, 3.52, 0.14, 0.20, 0.24, 0.24, MAT_TIN_LEAD);
        }
    } else if fp_name.contains("TQFP-48") {
        // BQ76942 7x7x1.0 mm TQFP-48 with 48 gull-wing leads!
        xf.add_box(prims, 0.0, 0.0, 0.56, 7.0, 7.0, 0.92, MAT_IC_EPOXY);
        xf.add_box(prims, 0.0, 0.0, 1.05, 6.6, 6.6, 0.10, MAT_IC_EPOXY);
        xf.add_cyl(prims, -2.5, -2.5, 1.09, -2.5, -2.5, 1.12, 0.32, MAT_IC_MARK);
        xf.add_box(prims, 0.0, -0.6, 1.105, 3.8, 0.42, 0.02, MAT_IC_MARK);
        xf.add_box(prims, 0.0, 0.6, 1.105, 3.0, 0.32, 0.02, MAT_IC_MARK);
        // 12 gull-wing leads per side (pitch 0.5 mm)
        for k in 0..12 {
            let p = (k as f64 - 5.5) * 0.5;
            add_gull_wing_lead(xf, prims, -3.5, p, -1.0, 0.0, 0.22, 0.50, 0.95);
            add_gull_wing_lead(xf, prims, 3.5, p, 1.0, 0.0, 0.22, 0.50, 0.95);
            add_gull_wing_lead(xf, prims, p, -3.5, 0.0, -1.0, 0.22, 0.50, 0.95);
            add_gull_wing_lead(xf, prims, p, 3.5, 0.0, 1.0, 0.22, 0.50, 0.95);
        }
    } else if fp_name.contains("WQFN-32") {
        // BQ25798 4x4x0.75 mm WQFN-32
        xf.add_box(prims, 0.0, 0.0, 0.37, 4.0, 4.0, 0.72, MAT_IC_EPOXY);
        xf.add_cyl(prims, -1.4, -1.4, 0.72, -1.4, -1.4, 0.75, 0.22, MAT_IC_MARK);
        xf.add_box(prims, 0.0, 0.1, 0.735, 2.2, 0.35, 0.02, MAT_IC_MARK);
        for k in 0..8 {
            let p = (k as f64 - 3.5) * 0.4;
            xf.add_box(prims, -2.02, p, 0.12, 0.22, 0.20, 0.22, MAT_TIN_LEAD);
            xf.add_box(prims, 2.02, p, 0.12, 0.22, 0.20, 0.22, MAT_TIN_LEAD);
            xf.add_box(prims, p, -2.02, 0.12, 0.20, 0.22, 0.22, MAT_TIN_LEAD);
            xf.add_box(prims, p, 2.02, 0.12, 0.20, 0.22, 0.22, MAT_TIN_LEAD);
        }
    } else if fp_name.contains("SOIC-8") {
        xf.add_box(prims, 0.0, 0.0, 0.90, 5.2, 5.2, 1.55, MAT_IC_EPOXY);
        xf.add_cyl(prims, -1.7, -1.7, 1.67, -1.7, -1.7, 1.70, 0.28, MAT_IC_MARK);
        xf.add_box(prims, 0.0, 0.2, 1.68, 3.0, 0.4, 0.02, MAT_IC_MARK);
        for k in 0..4 {
            let p = (k as f64 - 1.5) * 1.27;
            add_gull_wing_lead(xf, prims, -2.6, p, -1.0, 0.0, 0.42, 0.78, 1.15);
            add_gull_wing_lead(xf, prims, 2.6, p, 1.0, 0.0, 0.42, 0.78, 1.15);
        }
    } else if fp_name.contains("WSON-8") {
        xf.add_box(prims, 0.0, 0.0, 0.36, 2.0, 2.0, 0.72, MAT_IC_EPOXY);
        xf.add_cyl(prims, -0.65, -0.65, 0.71, -0.65, -0.65, 0.74, 0.15, MAT_IC_MARK);
        for k in 0..4 {
            let p = (k as f64 - 1.5) * 0.5;
            xf.add_box(prims, -1.02, p, 0.12, 0.18, 0.24, 0.22, MAT_TIN_LEAD);
            xf.add_box(prims, 1.02, p, 0.12, 0.18, 0.24, 0.22, MAT_TIN_LEAD);
        }
    } else if fp_name.contains("TDSON-8") {
        // 5x6x1.0 mm PowerPAK / TDSON-8 MOSFET
        xf.add_box(prims, 0.0, 0.0, 0.50, 5.1, 5.8, 0.96, MAT_IC_EPOXY);
        xf.add_box(prims, 0.0, 0.0, 0.99, 2.6, 0.38, 0.02, MAT_IC_MARK);
        // Exposed drain tab on +X side
        xf.add_box(prims, 2.75, 0.0, 0.18, 0.60, 4.4, 0.32, MAT_TIN_LEAD);
        // 4 source/gate leads on -X side
        for k in 0..4 {
            let p = (k as f64 - 1.5) * 1.27;
            xf.add_box(prims, -2.75, p, 0.16, 0.55, 0.52, 0.28, MAT_TIN_LEAD);
        }
    } else if fp_name.contains("L_Coilcraft_XAL5020") {
        // 5.3 x 5.5 x 2.0 mm low-profile molded composite power inductor
        xf.add_box(prims, 0.0, 0.0, 0.92, 5.28, 5.48, 1.84, MAT_FERRITE);
        xf.add_box(prims, 0.0, 0.0, 1.92, 4.92, 5.12, 0.16, MAT_FERRITE);
        xf.add_box(prims, 0.0, 0.0, 2.01, 2.6, 0.42, 0.02, MAT_IC_MARK);
        xf.add_box(prims, -2.50, 0.0, 0.28, 0.65, 2.8, 0.56, MAT_TIN_LEAD);
        xf.add_box(prims, 2.50, 0.0, 0.28, 0.65, 2.8, 0.56, MAT_TIN_LEAD);
    } else if fp_name.contains("L_Bourns_SRN6045TA") {
        // 6.0x6.0x4.5 mm shielded power inductor
        xf.add_box(prims, 0.0, 0.0, 2.10, 6.0, 6.0, 4.0, MAT_FERRITE);
        xf.add_box(prims, 0.0, 0.0, 4.22, 5.5, 5.5, 0.35, MAT_FERRITE);
        xf.add_cyl(prims, 0.0, 0.0, 4.35, 0.0, 0.0, 4.44, 2.1, MAT_FERRITE);
        xf.add_box(prims, 0.0, 0.0, 4.45, 2.8, 0.45, 0.03, MAT_IC_MARK);
        // Silver wrap-around terminals
        xf.add_box(prims, -2.75, 0.0, 0.35, 0.75, 4.4, 0.68, MAT_TIN_LEAD);
        xf.add_box(prims, 2.75, 0.0, 0.35, 0.75, 4.4, 0.68, MAT_TIN_LEAD);
    } else if fp_name.contains("Fuse_Littelfuse-NANO2") {
        // 6.1 x 2.7 x 2.7 mm white ceramic fuse with bright gold endcaps
        xf.add_box(prims, 0.0, 0.0, 1.35, 3.6, 2.68, 2.68, MAT_CERAMIC_WHITE);
        xf.add_box(prims, -2.45, 0.0, 1.36, 1.35, 2.74, 2.72, MAT_GOLD);
        xf.add_box(prims, 2.45, 0.0, 1.36, 1.35, 2.74, 2.72, MAT_GOLD);
        xf.add_box(prims, 0.0, 0.0, 2.70, 2.0, 0.45, 0.02, MAT_IC_MARK);
    } else if fp_name.contains("SFH_1212A") {
        // 3-terminal chemical protector fuse (white ceramic + silver/gold endcaps + center heater pad)
        xf.add_box(prims, 0.0, 0.0, 0.72, 4.2, 3.1, 1.40, MAT_CERAMIC_WHITE);
        xf.add_box(prims, -2.45, 0.0, 0.72, 0.90, 3.16, 1.44, MAT_GOLD);
        xf.add_box(prims, 2.45, 0.0, 0.72, 0.90, 3.16, 1.44, MAT_GOLD);
        xf.add_box(prims, 0.0, -1.62, 0.30, 1.20, 0.25, 0.56, MAT_TIN_LEAD);
        xf.add_box(prims, 0.0, 1.62, 0.30, 1.20, 0.25, 0.56, MAT_TIN_LEAD);
    } else if fp_name.contains("R_2512") {
        // 6.3 x 3.2 x 0.65 mm brushed manganin metal-strip current shunt
        xf.add_box(prims, 0.0, 0.0, 0.34, 4.0, 3.15, 0.62, MAT_SHUNT_ALLOY);
        xf.add_box(prims, -2.6, 0.0, 0.34, 1.25, 3.20, 0.66, MAT_TIN_LEAD);
        xf.add_box(prims, 2.6, 0.0, 0.34, 1.25, 3.20, 0.66, MAT_TIN_LEAD);
    } else if fp_name.contains("JST_GH_SM06B") {
        // 6-pin 1.25 mm pitch cream horizontal shrouded JST-GH
        let w = 9.75;
        xf.add_box(prims, 0.0, 0.0, 0.45, w, 4.2, 0.9, MAT_JST_CREAM);
        xf.add_box(prims, 0.0, -1.65, 2.15, w, 0.9, 4.2, MAT_JST_CREAM);
        xf.add_box(prims, -w * 0.5 + 0.45, 0.0, 2.15, 0.9, 4.2, 4.2, MAT_JST_CREAM);
        xf.add_box(prims, w * 0.5 - 0.45, 0.0, 2.15, 0.9, 4.2, 4.2, MAT_JST_CREAM);
        xf.add_box(prims, 0.0, 0.0, 3.9, w, 4.2, 0.7, MAT_JST_CREAM);
        // Side hold-down tabs
        xf.add_box(prims, -w * 0.5 - 0.35, 0.0, 0.45, 0.7, 1.8, 0.85, MAT_STEEL);
        xf.add_box(prims, w * 0.5 + 0.35, 0.0, 0.45, 0.7, 1.8, 0.85, MAT_STEEL);
        // 6 internal brass/gold pins
        for k in 0..6 {
            let px = (k as f64 - 2.5) * 1.25;
            xf.add_box(prims, px, 0.2, 1.9, 0.32, 2.8, 0.32, MAT_GOLD);
            xf.add_box(prims, px, -2.3, 0.14, 0.35, 0.7, 0.24, MAT_TIN_LEAD);
        }
    } else if fp_name.contains("JST_SH_SM06B") {
        let w = 8.0;
        xf.add_box(prims, 0.0, 0.0, 0.35, w, 3.8, 0.7, MAT_JST_CREAM);
        xf.add_box(prims, 0.0, -1.5, 1.45, w, 0.8, 2.9, MAT_JST_CREAM);
        xf.add_box(prims, -w * 0.5 + 0.4, 0.0, 1.45, 0.8, 3.8, 2.9, MAT_JST_CREAM);
        xf.add_box(prims, w * 0.5 - 0.4, 0.0, 1.45, 0.8, 3.8, 2.9, MAT_JST_CREAM);
        xf.add_box(prims, 0.0, 0.0, 2.65, w, 3.8, 0.55, MAT_JST_CREAM);
        xf.add_box(prims, -w * 0.5 - 0.3, 0.0, 0.35, 0.6, 1.5, 0.65, MAT_STEEL);
        xf.add_box(prims, w * 0.5 + 0.3, 0.0, 0.35, 0.6, 1.5, 0.65, MAT_STEEL);
        for k in 0..6 {
            let px = (k as f64 - 2.5) * 1.0;
            xf.add_box(prims, px, 0.2, 1.35, 0.26, 2.4, 0.26, MAT_GOLD);
        }
    } else if fp_name.contains("JST_GH_SM02B") {
        let w = 4.75;
        xf.add_box(prims, 0.0, 0.0, 0.45, w, 4.2, 0.9, MAT_JST_CREAM);
        xf.add_box(prims, 0.0, -1.65, 2.15, w, 0.9, 4.2, MAT_JST_CREAM);
        xf.add_box(prims, -w * 0.5 + 0.45, 0.0, 2.15, 0.9, 4.2, 4.2, MAT_JST_CREAM);
        xf.add_box(prims, w * 0.5 - 0.45, 0.0, 2.15, 0.9, 4.2, 4.2, MAT_JST_CREAM);
        xf.add_box(prims, 0.0, 0.0, 3.9, w, 4.2, 0.7, MAT_JST_CREAM);
        xf.add_box(prims, -w * 0.5 - 0.35, 0.0, 0.45, 0.7, 1.8, 0.85, MAT_STEEL);
        xf.add_box(prims, w * 0.5 + 0.35, 0.0, 0.45, 0.7, 1.8, 0.85, MAT_STEEL);
        for k in 0..2 {
            let px = (k as f64 - 0.5) * 1.25;
            xf.add_box(prims, px, 0.2, 1.9, 0.32, 2.8, 0.32, MAT_GOLD);
        }
    } else if fp_name.contains("PowerPad_1x02") {
        // Flat high-current SMD nickel-strip weld pads (0.12 mm raised nickel/gold pad, zero overhang)
        xf.add_box(prims, 0.0, 0.0, 0.06, 2.4, 2.0, 0.12, MAT_NICKEL);
        xf.add_box(prims, 0.0, 3.0, 0.06, 2.4, 2.0, 0.12, MAT_NICKEL);
    } else if fp_name.contains("SWD_Pogo_1x06") || fp_name.contains("PinHeader_1x02_P1.27mm") {
        // Flat ENIG pogo pads / DNP 1.27 mm SMD pads — already drawn cleanly on the PCB copper/gold map!
    } else if fp_name.contains("PinHeader_1x02") {
        xf.add_box(prims, 0.0, 1.27, 1.27, 2.54, 5.08, 2.54, MAT_HEADER_BLACK);
        xf.add_box(prims, 0.0, 0.0, 3.2, 0.64, 0.64, 10.4, MAT_GOLD);
        xf.add_box(prims, 0.0, 2.54, 3.2, 0.64, 0.64, 10.4, MAT_GOLD);
    } else if fp_name.contains("SW_SPST_B3U-1000P") {
        // Omron B3U-1000P ultra-miniature 3.0 x 2.5 x 1.6 mm top-actuated tactile switch
        xf.add_box(prims, 0.0, 0.0, 0.55, 3.0, 2.5, 1.10, MAT_HEADER_BLACK);
        xf.add_box(prims, 0.0, 0.0, 1.14, 2.8, 2.3, 0.10, MAT_STEEL);
        xf.add_cyl(prims, 0.0, 0.0, 1.18, 0.0, 0.0, 1.60, 0.72, MAT_CERAMIC_WHITE);
        xf.add_box(prims, -1.75, 0.0, 0.14, 0.55, 1.10, 0.26, MAT_TIN_LEAD);
        xf.add_box(prims, 1.75, 0.0, 0.14, 0.55, 1.10, 0.26, MAT_TIN_LEAD);
    } else if fp_name.contains("SW_SPST_TL3342") {
        // Low-profile tactile switch
        xf.add_box(prims, 0.0, 0.0, 0.55, 5.2, 5.2, 1.0, MAT_HEADER_BLACK);
        xf.add_box(prims, 0.0, 0.0, 1.12, 5.0, 5.0, 0.16, MAT_STEEL);
        xf.add_cyl(prims, 0.0, 0.0, 1.18, 0.0, 0.0, 1.65, 1.35, MAT_CERAMIC_WHITE);
        for &(sx, sy) in &[(-2.8, -1.8), (2.8, -1.8), (-2.8, 1.8), (2.8, 1.8)] {
            xf.add_box(prims, sx, sy, 0.15, 0.65, 0.70, 0.28, MAT_TIN_LEAD);
        }
    } else if fp_name.contains("Crystal_SMD_3225") {
        xf.add_box(prims, 0.0, 0.0, 0.22, 3.2, 2.5, 0.44, MAT_HEADER_BLACK);
        xf.add_box(prims, 0.0, 0.0, 0.58, 3.05, 2.35, 0.30, MAT_XTAL_LID);
    } else if fp_name.contains("D_SMB") {
        xf.add_box(prims, 0.0, 0.0, 1.10, 4.3, 3.6, 2.15, MAT_IC_EPOXY);
        xf.add_box(prims, -1.45, 0.0, 2.18, 0.55, 3.4, 0.03, MAT_IC_MARK); // cathode band
        xf.add_box(prims, -2.35, 0.0, 0.45, 0.85, 2.0, 0.85, MAT_TIN_LEAD);
        xf.add_box(prims, 2.35, 0.0, 0.45, 0.85, 2.0, 0.85, MAT_TIN_LEAD);
    } else if fp_name.contains("D_SOD-323") {
        xf.add_box(prims, 0.0, 0.0, 0.50, 1.7, 1.25, 0.92, MAT_IC_EPOXY);
        xf.add_box(prims, -0.55, 0.0, 0.97, 0.25, 1.18, 0.02, MAT_IC_MARK);
        xf.add_box(prims, -1.05, 0.0, 0.14, 0.50, 0.35, 0.24, MAT_TIN_LEAD);
        xf.add_box(prims, 1.05, 0.0, 0.14, 0.50, 0.35, 0.24, MAT_TIN_LEAD);
    } else if fp_name.contains("D_SOD-882") {
        xf.add_box(prims, 0.0, 0.0, 0.25, 1.0, 0.6, 0.48, MAT_IC_EPOXY);
        xf.add_box(prims, -0.35, 0.0, 0.12, 0.25, 0.55, 0.22, MAT_TIN_LEAD);
        xf.add_box(prims, 0.35, 0.0, 0.12, 0.25, 0.55, 0.22, MAT_TIN_LEAD);
    } else if fp_name.contains("SOT-23") {
        xf.add_box(prims, 0.0, 0.0, 0.52, 1.3, 2.9, 0.95, MAT_IC_EPOXY);
        add_gull_wing_lead(xf, prims, -0.65, -0.95, -1.0, 0.0, 0.40, 0.38, 0.65);
        add_gull_wing_lead(xf, prims, -0.65, 0.95, -1.0, 0.0, 0.40, 0.38, 0.65);
        add_gull_wing_lead(xf, prims, 0.65, 0.0, 1.0, 0.0, 0.40, 0.38, 0.65);
    } else if fp_name.contains("LED_0603") {
        // 4-LED SoC fuel gauge: light up 3 of 4 LEDs emerald-green for powered-on hero shot!
        let lit = !refdes.ends_with('4');
        xf.add_box(prims, 0.0, 0.0, 0.16, 1.6, 0.85, 0.30, MAT_CERAMIC_WHITE);
        xf.add_box(prims, -0.68, 0.0, 0.20, 0.30, 0.86, 0.36, MAT_TIN_LEAD);
        xf.add_box(prims, 0.68, 0.0, 0.20, 0.30, 0.86, 0.36, MAT_TIN_LEAD);
        xf.add_box(prims, 0.0, 0.0, 0.48, 1.05, 0.72, 0.42, if lit { MAT_LED_ON_GREEN } else { MAT_LED_OFF });
    } else if fp_name.contains("WeldTab_21700") {
        // Raised brushed nickel-plated weld tab pad
        xf.add_box(prims, 0.0, 0.0, 0.09, 3.0, 1.5, 0.18, MAT_NICKEL);
    } else if fp_name.contains("Fuse_0805") {
        add_smd_chip(xf, prims, 2.0, 1.25, 0.75, MAT_FUSE_GREEN, false);
    } else if fp_name.contains("L_0805") {
        add_smd_chip(xf, prims, 2.0, 1.25, 0.90, MAT_FERRITE, false);
    } else if fp_name.contains("C_0805") {
        add_smd_chip(xf, prims, 2.0, 1.25, 1.10, MAT_MLCC_DARK, false);
    } else if fp_name.contains("C_0603") {
        add_smd_chip(xf, prims, 1.6, 0.82, 0.82, MAT_MLCC_TAN, false);
    } else if fp_name.contains("C_0402") {
        add_smd_chip(xf, prims, 1.0, 0.52, 0.52, MAT_MLCC_TAN, false);
    } else if fp_name.contains("R_1206") {
        add_smd_chip(xf, prims, 3.2, 1.6, 0.60, MAT_RES_BODY, true);
    } else if fp_name.contains("R_0603") {
        add_smd_chip(xf, prims, 1.6, 0.82, 0.45, MAT_RES_BODY, true);
    } else if fp_name.contains("R_0402") {
        add_smd_chip(xf, prims, 1.0, 0.52, 0.36, MAT_RES_BODY, true);
    }
}

// ---------- Scene Intersection (PCB + Holes + BVH Components + Studio Floor) ----------
struct Scene {
    bvh: Bvh,
    maps: PcbMaps,
    floor_z: f64,
    flip_board: bool, // true when rendering back side facing up!
}

fn inside_rounded_board(x: f64, y: f64) -> bool {
    if x < 0.0 || x > BOARD_W || y < 0.0 || y > BOARD_H { return false; }
    let r = CORNER_R;
    let dx = if x < r { r - x } else if x > BOARD_W - r { x - (BOARD_W - r) } else { 0.0 };
    let dy = if y < r { r - y } else if y > BOARD_H - r { y - (BOARD_H - r) } else { 0.0 };
    dx * dx + dy * dy <= r * r
}

fn sample_pcb_surface(maps: &PcbMaps, is_top: bool, x: f64, y_world: f64) -> (Vec3, Material) {
    let ky = (BOARD_H - y_world).clamp(0.0, BOARD_H - 1e-4);
    let ix = ((x * TEX_PPM) as usize).min(TEX_W - 1);
    let iy = ((ky * TEX_PPM) as usize).min(TEX_H - 1);
    let buf = if is_top { &maps.top } else { &maps.bot };
    let flags = buf[iy * TEX_W + ix];

    let base_n = if is_top { Vec3::new(0.0, 0.0, 1.0) } else { Vec3::new(0.0, 0.0, -1.0) };

    if (flags & 2) != 0 {
        // Exposed ENIG gold pad / via ring
        return (base_n, MAT_GOLD);
    }
    if (flags & 4) != 0 {
        // Crisp white silkscreen
        return (base_n, Material {
            albedo: Vec3::new(0.88, 0.87, 0.83),
            metallic: 0.0,
            roughness: 0.52,
            emission: Vec3::new(0.0, 0.0, 0.0),
        });
    }

    // Matte black Muni solder mask with raised copper micro-relief bump!
    let h_at = |ox: isize, oy: isize| -> f64 {
        let sx = (ix as isize + ox).clamp(0, TEX_W as isize - 1) as usize;
        let sy = (iy as isize + oy).clamp(0, TEX_H as isize - 1) as usize;
        if (buf[sy * TEX_W + sx] & 1) != 0 { 1.0 } else { 0.0 }
    };
    let gx = h_at(1, 0) - h_at(-1, 0);
    let gy = h_at(0, 1) - h_at(0, -1);
    let bump = 0.22;
    let mut n = Vec3::new(-gx * bump, gy * bump, if is_top { 1.0 } else { -1.0 }).norm();
    if !is_top {
        n = Vec3::new(-gx * bump, gy * bump, -1.0).norm();
    }

    let has_cu = (flags & 1) != 0;
    let mat = if has_cu {
        // Subtle copper-under-matte-black sheen
        Material {
            albedo: Vec3::new(0.036, 0.042, 0.044),
            metallic: 0.08,
            roughness: 0.24,
            emission: Vec3::new(0.0, 0.0, 0.0),
        }
    } else {
        Material {
            albedo: Vec3::new(0.018, 0.021, 0.023),
            metallic: 0.0,
            roughness: 0.36,
            emission: Vec3::new(0.0, 0.0, 0.0),
        }
    };
    (n, mat)
}

impl Scene {
    fn hit(&self, ro: Vec3, rd: Vec3) -> Option<(f64, Vec3, Material)> {
        let mut best_t = 1e9f64;
        let mut best: Option<(f64, Vec3, Material)> = None;

        // 1. Components BVH
        if let Some((t, n, m)) = self.bvh.hit(ro, rd, best_t) {
            best_t = t;
            best = Some((t, n, m));
        }

        // 2. PCB substrate slab (rounded 66 x 20 x 1.6 mm with real drilled holes)
        let z0 = -BOARD_T * 0.5;
        let z1 = BOARD_T * 0.5;
        // Top & bottom planes
        if rd.z.abs() > 1e-10 {
            for &(zp, is_top) in &[(z1, true), (z0, false)] {
                let t = (zp - ro.z) / rd.z;
                if t > 1e-5 && t < best_t {
                    let p = ro.add(rd.mul(t));
                    if inside_rounded_board(p.x, p.y) {
                        let ky = BOARD_H - p.y;
                        let ix = ((p.x * TEX_PPM) as usize).min(TEX_W - 1);
                        let iy = ((ky * TEX_PPM) as usize).min(TEX_H - 1);
                        let is_hole = (self.maps.top[iy * TEX_W + ix] & 8) != 0;
                        if !is_hole {
                            let (n, m) = sample_pcb_surface(&self.maps, is_top, p.x, p.y);
                            best_t = t;
                            best = Some((t, n, m));
                        }
                    }
                }
            }
        }
        // PCB 4 edges (x=0, x=66, y=0, y=20)
        if rd.x.abs() > 1e-10 {
            for &(xp, nx) in &[(0.0, -1.0), (BOARD_W, 1.0)] {
                let t = (xp - ro.x) / rd.x;
                if t > 1e-5 && t < best_t {
                    let p = ro.add(rd.mul(t));
                    if p.z >= z0 && p.z <= z1 && p.y >= CORNER_R && p.y <= BOARD_H - CORNER_R {
                        best_t = t;
                        best = Some((t, Vec3::new(nx, 0.0, 0.0), MAT_FR4_EDGE));
                    }
                }
            }
        }
        if rd.y.abs() > 1e-10 {
            for &(yp, ny) in &[(0.0, -1.0), (BOARD_H, 1.0)] {
                let t = (yp - ro.y) / rd.y;
                if t > 1e-5 && t < best_t {
                    let p = ro.add(rd.mul(t));
                    if p.z >= z0 && p.z <= z1 && p.x >= CORNER_R && p.x <= BOARD_W - CORNER_R {
                        best_t = t;
                        best = Some((t, Vec3::new(0.0, ny, 0.0), MAT_FR4_EDGE));
                    }
                }
            }
        }

        // 3. Studio cyclorama floor plane
        if rd.z.abs() > 1e-10 {
            let t = (self.floor_z - ro.z) / rd.z;
            if t > 1e-5 && t < best_t {
                let p = ro.add(rd.mul(t));
                // Smooth radial vignette on dark matte architectural slate studio floor
                let d2 = (p.x - BOARD_W * 0.5).powi(2) + (p.y - BOARD_H * 0.5).powi(2);
                let fade = (1.0 / (1.0 + d2 * 0.00028)).clamp(0.14, 1.0);
                let floor_mat = Material {
                    albedo: Vec3::new(0.032 * fade, 0.035 * fade, 0.041 * fade),
                    metallic: 0.03,
                    roughness: 0.52,
                    emission: Vec3::new(0.0, 0.0, 0.0),
                };
                let n = if self.flip_board { Vec3::new(0.0, 0.0, -1.0) } else { Vec3::new(0.0, 0.0, 1.0) };
                best_t = t;
                best = Some((t, n, floor_mat));
            }
        }

        best
    }
}

// ---------- Studio Softbox Environment Lighting ----------
fn env_radiance(d: Vec3, flip: bool) -> Vec3 {
    let dir = if flip { Vec3::new(d.x, -d.y, -d.z) } else { d };
    let mut col = Vec3::new(0.09, 0.105, 0.125).mul((dir.z * 0.5 + 0.5).max(0.05));

    // Main overhead softbox key light (clean warm-white studio diffuser)
    let key_dir = Vec3::new(-0.35, 0.45, 0.82).norm();
    let kd = dir.dot(key_dir);
    if kd > 0.82 {
        let s = ((kd - 0.82) / 0.18).powf(0.6);
        col = col.add(Vec3::new(5.8, 5.6, 5.3).mul(s));
    }

    // Cool rim softbox from back-right (catches gold pads, gull-wing leads, and black mask edges!)
    let rim_dir = Vec3::new(0.68, -0.52, 0.52).norm();
    let rd = dir.dot(rim_dir);
    if rd > 0.84 {
        let s = ((rd - 0.84) / 0.16).powf(0.7);
        col = col.add(Vec3::new(3.2, 4.0, 5.2).mul(s));
    }

    // Warm low fill strip from front-left
    let fill_dir = Vec3::new(-0.72, -0.45, 0.52).norm();
    let fd = dir.dot(fill_dir);
    if fd > 0.80 {
        let s = ((fd - 0.80) / 0.20).powf(0.8);
        col = col.add(Vec3::new(2.4, 2.0, 1.6).mul(s));
    }

    // Crisp overhead strip specular highlight (makes metallic pins & black PCB gleam)
    if dir.z > 0.92 && dir.y.abs() < 0.25 {
        col = col.add(Vec3::new(3.5, 3.6, 3.8));
    }

    col
}

// ---------- GGX Microfacet PBR Path Tracer ----------
fn onb(n: Vec3) -> (Vec3, Vec3) {
    let up = if n.z.abs() < 0.99 { Vec3::new(0.0, 0.0, 1.0) } else { Vec3::new(1.0, 0.0, 0.0) };
    let t = up.cross(n).norm();
    let b = n.cross(t);
    (t, b)
}

fn sample_cosine(n: Vec3, rng: &mut Rng) -> Vec3 {
    let r1 = rng.f();
    let r2 = rng.f();
    let phi = 2.0 * PI * r1;
    let sr = r2.sqrt();
    let (t, b) = onb(n);
    t.mul(phi.cos() * sr).add(b.mul(phi.sin() * sr)).add(n.mul((1.0 - r2).sqrt())).norm()
}

fn sample_ggx(n: Vec3, rough: f64, rng: &mut Rng) -> Vec3 {
    let a = (rough * rough).max(0.008);
    let r1 = rng.f();
    let r2 = rng.f();
    let phi = 2.0 * PI * r1;
    let cos_theta = ((1.0 - r2) / (1.0 + (a * a - 1.0) * r2)).sqrt();
    let sin_theta = (1.0 - cos_theta * cos_theta).max(0.0).sqrt();
    let (t, b) = onb(n);
    t.mul(phi.cos() * sin_theta).add(b.mul(phi.sin() * sin_theta)).add(n.mul(cos_theta)).norm()
}

fn fresnel_schlick(cos_t: f64, f0: Vec3) -> Vec3 {
    let m = (1.0 - cos_t.clamp(0.0, 1.0)).powi(5);
    f0.add(Vec3::new(1.0 - f0.x, 1.0 - f0.y, 1.0 - f0.z).mul(m))
}

fn trace(scene: &Scene, mut ro: Vec3, mut rd: Vec3, rng: &mut Rng) -> Vec3 {
    let mut throughput = Vec3::new(1.0, 1.0, 1.0);
    let mut radiance = Vec3::new(0.0, 0.0, 0.0);

    for bounce in 0..5 {
        let Some((t, mut n, mat)) = scene.hit(ro, rd) else {
            radiance = radiance.add(throughput.cmul(env_radiance(rd, scene.flip_board)));
            break;
        };
        if n.dot(rd) > 0.0 { n = n.mul(-1.0); }
        let p = ro.add(rd.mul(t)).add(n.mul(1e-4));

        // Direct emission (e.g. glowing SoC fuel-gauge LEDs)
        radiance = radiance.add(throughput.cmul(mat.emission));

        let v = rd.mul(-1.0);
        let ndv = n.dot(v).max(1e-4);
        let f0 = Vec3::new(0.04, 0.04, 0.04).lerp(mat.albedo, mat.metallic);
        let f = fresnel_schlick(ndv, f0);
        let spec_prob = ((f.x + f.y + f.z) / 3.0).clamp(0.06, 0.96);

        if rng.f() < spec_prob {
            let h = sample_ggx(n, mat.roughness, rng);
            let l = v.mul(-1.0).add(h.mul(2.0 * v.dot(h))).norm();
            if l.dot(n) <= 1e-4 { break; }
            let fh = fresnel_schlick(v.dot(h).max(0.0), f0);
            throughput = throughput.cmul(fh).mul(1.0 / spec_prob);
            ro = p;
            rd = l;
        } else {
            let l = sample_cosine(n, rng);
            let kd = Vec3::new(1.0 - f.x, 1.0 - f.y, 1.0 - f.z).mul(1.0 - mat.metallic);
            throughput = throughput.cmul(mat.albedo.cmul(kd)).mul(1.0 / (1.0 - spec_prob));
            ro = p;
            rd = l;
        }

        if bounce >= 2 {
            let max_c = throughput.x.max(throughput.y).max(throughput.z).clamp(0.05, 0.95);
            if rng.f() > max_c { break; }
            throughput = throughput.mul(1.0 / max_c);
        }
    }
    radiance
}

fn aces_tonemap(x: Vec3) -> Vec3 {
    let f = |v: f64| -> f64 {
        let a = 2.51; let b = 0.03; let c = 2.43; let d = 0.59; let e = 0.14;
        ((v * (a * v + b)) / (v * (c * v + d) + e)).clamp(0.0, 1.0)
    };
    Vec3::new(f(x.x), f(x.y), f(x.z))
}

struct Camera {
    pos: Vec3,
    target: Vec3,
    up: Vec3,
    fov_deg: f64,
    aperture: f64,
}

fn render_view(scene: &Arc<Scene>, cam: &Camera, w: usize, h: usize, spp: usize, out_ppm: &str) {
    let fwd = cam.target.sub(cam.pos).norm();
    let right = fwd.cross(cam.up).norm();
    let up = right.cross(fwd).norm();
    let focus_dist = cam.target.sub(cam.pos).len();
    let half_h = (cam.fov_deg.to_radians() * 0.5).tan();
    let aspect = w as f64 / h as f64;
    let half_w = half_h * aspect;

    let nthreads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(16);
    let mut hdr = vec![Vec3::default(); w * h];
    let rows_per_chunk = (h + nthreads - 1) / nthreads;

    std::thread::scope(|s| {
        let mut rest = hdr.as_mut_slice();
        for tid in 0..nthreads {
            let y0 = tid * rows_per_chunk;
            if y0 >= h { break; }
            let y1 = (y0 + rows_per_chunk).min(h);
            let chunk_len = (y1 - y0) * w;
            let (chunk, next) = rest.split_at_mut(chunk_len);
            rest = next;
            let scene_ref = Arc::clone(scene);
            s.spawn(move || {
                for y in y0..y1 {
                    let mut rng = Rng::new((y as u64).wrapping_mul(192837465) ^ (tid as u64).wrapping_mul(918273));
                    for x in 0..w {
                        let mut acc = Vec3::default();
                        for _ in 0..spp {
                            let u = ((x as f64 + rng.f()) / w as f64) * 2.0 - 1.0;
                            let v = 1.0 - ((y as f64 + rng.f()) / h as f64) * 2.0;
                            let dir = fwd.add(right.mul(u * half_w)).add(up.mul(v * half_h)).norm();
                            let focus_pt = cam.pos.add(dir.mul(focus_dist / dir.dot(fwd)));
                            let r = cam.aperture * rng.f().sqrt();
                            let th = 2.0 * PI * rng.f();
                            let ro = cam.pos.add(right.mul(r * th.cos())).add(up.mul(r * th.sin()));
                            let rd = focus_pt.sub(ro).norm();
                            let c = trace(&scene_ref, ro, rd, &mut rng);
                            acc = acc.add(Vec3::new(c.x.min(14.0), c.y.min(14.0), c.z.min(14.0)));
                        }
                        chunk[(y - y0) * w + x] = acc.mul(1.0 / spp as f64);
                    }
                }
            });
        }
    });

    // Edge-preserving 3x3 bilateral denoise in linear HDR space (removes Monte Carlo grain while preserving crisp edges!)
    let mut pixels = vec![0u8; w * h * 3];
    for y in 0..h {
        for x in 0..w {
            let c0 = hdr[y * w + x];
            let mut sum = Vec3::default();
            let mut wsum = 0.0f64;
            for dy in -1isize..=1 {
                let ny = (y as isize + dy).clamp(0, h as isize - 1) as usize;
                for dx in -1isize..=1 {
                    let nx = (x as isize + dx).clamp(0, w as isize - 1) as usize;
                    let c = hdr[ny * w + nx];
                    let diff2 = (c.x - c0.x).powi(2) + (c.y - c0.y).powi(2) + (c.z - c0.z).powi(2);
                    let spatial = if dx == 0 && dy == 0 { 1.0 } else if dx == 0 || dy == 0 { 0.65 } else { 0.35 };
                    let wt = spatial * (-diff2 / 0.018).exp();
                    sum = sum.add(c.mul(wt));
                    wsum += wt;
                }
            }
            let avg = sum.mul(1.0 / wsum);
            let tm = aces_tonemap(avg.mul(0.92));
            let idx = (y * w + x) * 3;
            pixels[idx] = (tm.x.powf(1.0 / 2.2) * 255.0).round().clamp(0.0, 255.0) as u8;
            pixels[idx + 1] = (tm.y.powf(1.0 / 2.2) * 255.0).round().clamp(0.0, 255.0) as u8;
            pixels[idx + 2] = (tm.z.powf(1.0 / 2.2) * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }

    let mut f = fs::File::create(out_ppm).expect("create ppm");
    write!(f, "P6\n{} {}\n255\n", w, h).unwrap();
    f.write_all(&pixels).unwrap();
    println!("Rendered {} ({}x{}, {} spp)", out_ppm, w, h, spp);
}

fn main() {
    let pcb_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "electronics/hart-bms-lv/hart_bms_lv.kicad_pcb".to_string());
    let raw = fs::read_to_string(&pcb_path).expect("read pcb");
    let root = parse_sexp(&raw);
    let top_list = root.as_list().expect("top");

    let mut top_map = vec![0u8; TEX_W * TEX_H];
    let mut bot_map = vec![0u8; TEX_W * TEX_H];
    let mut holes: Vec<(f64, f64, f64)> = Vec::new();
    let mut prims: Vec<Prim> = Vec::new();
    let mut fp_count = 0usize;

    for item in top_list {
        match item.tag() {
            Some("segment") => {
                let st = item.find("start").unwrap();
                let en = item.find("end").unwrap();
                let w = f64_at(item.find("width").unwrap(), 1);
                let lyr = item.find("layer").unwrap()[1].as_atom().unwrap();
                if lyr == "F.Cu" {
                    raster_seg(&mut top_map, f64_at(st, 1), f64_at(st, 2), f64_at(en, 1), f64_at(en, 2), w, 1);
                } else if lyr == "B.Cu" {
                    raster_seg(&mut bot_map, f64_at(st, 1), f64_at(st, 2), f64_at(en, 1), f64_at(en, 2), w, 1);
                }
            }
            Some("via") => {
                let at = item.find("at").unwrap();
                let vx = f64_at(at, 1);
                let vy = f64_at(at, 2);
                let size = f64_at(item.find("size").unwrap(), 1);
                let drill = f64_at(item.find("drill").unwrap(), 1);
                raster_circ(&mut top_map, vx, vy, size * 0.5, 2);
                raster_circ(&mut bot_map, vx, vy, size * 0.5, 2);
                raster_circ(&mut top_map, vx, vy, drill * 0.5, 8);
                raster_circ(&mut bot_map, vx, vy, drill * 0.5, 8);
                holes.push((vx, vy, drill * 0.5));
            }
            Some("zone") => {
                let lyr = item.find("layer").and_then(|l| l.get(1)).and_then(|e| e.as_atom()).unwrap_or("");
                let target_map = if lyr == "F.Cu" { Some(&mut top_map) } else if lyr == "B.Cu" { Some(&mut bot_map) } else { None };
                if let Some(m) = target_map {
                    for sub in item.as_list().unwrap() {
                        if sub.tag() == Some("filled_polygon") {
                            if let Some(pts) = sub.find("pts") {
                                let mut x0 = f64::MAX; let mut x1 = f64::MIN;
                                let mut y0 = f64::MAX; let mut y1 = f64::MIN;
                                for pt in pts {
                                    if pt.tag() == Some("xy") {
                                        let pl = pt.as_list().unwrap();
                                        x0 = x0.min(f64_at(pl, 1)); x1 = x1.max(f64_at(pl, 1));
                                        y0 = y0.min(f64_at(pl, 2)); y1 = y1.max(f64_at(pl, 2));
                                    }
                                }
                                if x0 < x1 && y0 < y1 { raster_rect(m, x0, y0, x1, y1, 1); }
                            }
                        }
                    }
                }
            }
            Some("footprint") => {
                fp_count += 1;
                let fp_name = item.as_list().unwrap()[1].as_atom().unwrap_or("");
                let lyr = item.find("layer").and_then(|l| l.get(1)).and_then(|e| e.as_atom()).unwrap_or("F.Cu");
                let is_back = lyr == "B.Cu";
                let at = item.find("at").unwrap();
                let fx = f64_at(at, 1);
                let fy = f64_at(at, 2);
                let frot = if at.len() >= 4 { f64_at(at, 3) } else { 0.0 };
                let rad = -frot.to_radians();
                let (cs, sn) = (rad.cos(), rad.sin());
                let mut refdes = String::new();
                for sub in item.as_list().unwrap() {
                    if sub.tag() == Some("property") {
                        let sl = sub.as_list().unwrap();
                        if sl.get(1).and_then(|e| e.as_atom()) == Some("Reference") {
                            refdes = sl.get(2).and_then(|e| e.as_atom()).unwrap_or("").to_string();
                        }
                    } else if sub.tag() == Some("pad") {
                        let pat = sub.find("at").unwrap();
                        let px = f64_at(pat, 1);
                        let py = f64_at(pat, 2);
                        let prot = if pat.len() >= 4 { f64_at(pat, 3) } else { frot };
                        let bx = fx + px * cs - py * sn;
                        let by = fy + px * sn + py * cs;
                        let psize = sub.find("size").unwrap();
                        let sw = f64_at(psize, 1);
                        let sh = f64_at(psize, 2);
                        let eff_rot = prot.rem_euclid(180.0);
                        let (hx, hy) = if (eff_rot - 90.0).abs() < 45.0 { (sh * 0.5, sw * 0.5) } else { (sw * 0.5, sh * 0.5) };
                        let drill = sub.find("drill").map(|d| f64_at(d, 1)).unwrap_or(0.0);
                        if let Some(ll) = sub.find("layers") {
                            let mut f_cu = false;
                            let mut b_cu = false;
                            for tok in &ll[1..] {
                                match tok.as_atom() {
                                    Some("F.Cu") => f_cu = true,
                                    Some("B.Cu") => b_cu = true,
                                    Some("*.Cu") => { f_cu = true; b_cu = true; }
                                    _ => {}
                                }
                            }
                            if f_cu { raster_rect(&mut top_map, bx - hx, by - hy, bx + hx, by + hy, 2); }
                            if b_cu { raster_rect(&mut bot_map, bx - hx, by - hy, bx + hx, by + hy, 2); }
                        }
                        if drill > 0.0 {
                            raster_circ(&mut top_map, bx, by, drill * 0.5, 8);
                            raster_circ(&mut bot_map, bx, by, drill * 0.5, 8);
                            holes.push((bx, by, drill * 0.5));
                        }
                    } else if sub.tag() == Some("fp_line") {
                        let slyr = sub.find("layer").and_then(|l| l.get(1)).and_then(|e| e.as_atom()).unwrap_or("");
                        if slyr == "F.SilkS" || slyr == "B.SilkS" {
                            let st = sub.find("start").unwrap();
                            let en = sub.find("end").unwrap();
                            let x1 = fx + f64_at(st, 1) * cs - f64_at(st, 2) * sn;
                            let y1 = fy + f64_at(st, 1) * sn + f64_at(st, 2) * cs;
                            let x2 = fx + f64_at(en, 1) * cs - f64_at(en, 2) * sn;
                            let y2 = fy + f64_at(en, 1) * sn + f64_at(en, 2) * cs;
                            let m = if slyr == "F.SilkS" { &mut top_map } else { &mut bot_map };
                            raster_seg(m, x1, y1, x2, y2, 0.14, 4);
                        }
                    } else if sub.tag() == Some("fp_rect") {
                        let slyr = sub.find("layer").and_then(|l| l.get(1)).and_then(|e| e.as_atom()).unwrap_or("");
                        if slyr == "F.SilkS" || slyr == "B.SilkS" {
                            let st = sub.find("start").unwrap();
                            let en = sub.find("end").unwrap();
                            let (ax, ay) = (f64_at(st, 1), f64_at(st, 2));
                            let (bx, by) = (f64_at(en, 1), f64_at(en, 2));
                            let corners = [(ax, ay), (bx, ay), (bx, by), (ax, by)];
                            let m = if slyr == "F.SilkS" { &mut top_map } else { &mut bot_map };
                            for k in 0..4 {
                                let (p1x, p1y) = corners[k];
                                let (p2x, p2y) = corners[(k + 1) % 4];
                                let x1 = fx + p1x * cs - p1y * sn;
                                let y1 = fy + p1x * sn + p1y * cs;
                                let x2 = fx + p2x * cs - p2y * sn;
                                let y2 = fy + p2x * sn + p2y * cs;
                                raster_seg(m, x1, y1, x2, y2, 0.14, 4);
                            }
                        }
                    }
                }
                let xf = FpXform::new(fx, fy, frot, is_back);
                build_component(fp_name, &refdes, &xf, &mut prims);
            }
            _ => {}
        }
    }

    println!("Built 3D scene: {} footprints -> {} 3D primitives, {} drilled holes", fp_count, prims.len(), holes.len());
    let bvh = Bvh::build(prims);

    // View 1: Front 3/4 Full-Board Studio Hero Shot (2048 x 1152, 160 spp)
    let scene_front = Arc::new(Scene {
        bvh,
        maps: PcbMaps { top: top_map, bot: bot_map, holes },
        floor_z: -3.2,
        flip_board: false,
    });
    let cam_front = Camera {
        pos: Vec3::new(34.5, -40.0, 48.0),
        target: Vec3::new(33.5, 9.5, 1.2),
        up: Vec3::new(0.0, 0.0, 1.0),
        fov_deg: 38.0,
        aperture: 0.22,
    };
    render_view(&scene_front, &cam_front, 2048, 1152, 160, "/tmp/hart_bms_lv_3d_front.ppm");

    // View 2: Macro Close-Up Hero Shot (BQ76942 TQFP-48 + RP2350A + Crystal + Bourns Inductor + XT30)
    let cam_macro = Camera {
        pos: Vec3::new(56.0, -11.5, 20.0),
        target: Vec3::new(38.0, 10.5, 1.0),
        up: Vec3::new(0.0, 0.0, 1.0),
        fov_deg: 32.0,
        aperture: 0.34,
    };
    render_view(&scene_front, &cam_macro, 2048, 1152, 160, "/tmp/hart_bms_lv_3d_macro.ppm");

    // View 3: Back 3/4 Full-Board Studio Shot (flipped camera looking at B.Cu PowerPAK MOSFET stage!)
    let mut scene_back_inner = Arc::try_unwrap(scene_front).ok().unwrap();
    scene_back_inner.floor_z = 9.8; // floor behind the front components when viewed from -Z
    scene_back_inner.flip_board = true;
    let scene_back = Arc::new(scene_back_inner);
    let cam_back = Camera {
        pos: Vec3::new(32.5, -40.0, -48.0),
        target: Vec3::new(33.0, 10.0, -0.8),
        up: Vec3::new(0.0, 0.0, -1.0),
        fov_deg: 38.0,
        aperture: 0.22,
    };
    render_view(&scene_back, &cam_back, 2048, 1152, 160, "/tmp/hart_bms_lv_3d_back.ppm");
}
