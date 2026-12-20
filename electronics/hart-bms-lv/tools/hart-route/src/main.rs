use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs;

// ============================================================================
// Minimal S-expression parser for KiCad 9 .kicad_pcb
// ============================================================================
#[derive(Debug, Clone)]
enum SExp {
    Atom(String),
    List(Vec<SExp>),
}

impl SExp {
    fn as_atom(&self) -> Option<&str> {
        match self {
            SExp::Atom(s) => Some(s.as_str()),
            _ => None,
        }
    }
    fn as_list(&self) -> Option<&[SExp]> {
        match self {
            SExp::List(v) => Some(v.as_slice()),
            _ => None,
        }
    }
    fn tag(&self) -> Option<&str> {
        self.as_list()?.first()?.as_atom()
    }
    fn find(&self, key: &str) -> Option<&[SExp]> {
        for item in self.as_list()? {
            if item.tag() == Some(key) {
                return item.as_list();
            }
        }
        None
    }
}

fn parse_sexp(input: &str) -> SExp {
    let bytes = input.as_bytes();
    let mut i = 0;
    let n = bytes.len();

    fn skip_ws(b: &[u8], i: &mut usize) {
        while *i < b.len() && b[*i].is_ascii_whitespace() {
            *i += 1;
        }
    }

    fn parse_one(b: &[u8], i: &mut usize) -> SExp {
        skip_ws(b, i);
        if b[*i] == b'(' {
            *i += 1;
            let mut items = Vec::new();
            loop {
                skip_ws(b, i);
                if *i >= b.len() || b[*i] == b')' {
                    if *i < b.len() {
                        *i += 1;
                    }
                    break;
                }
                items.push(parse_one(b, i));
            }
            SExp::List(items)
        } else if b[*i] == b'"' {
            *i += 1;
            let mut s = String::new();
            while *i < b.len() && b[*i] != b'"' {
                if b[*i] == b'\\' && *i + 1 < b.len() {
                    *i += 1;
                    s.push(b[*i] as char);
                } else {
                    s.push(b[*i] as char);
                }
                *i += 1;
            }
            if *i < b.len() {
                *i += 1;
            }
            SExp::Atom(s)
        } else {
            let start = *i;
            while *i < b.len() && !b[*i].is_ascii_whitespace() && b[*i] != b'(' && b[*i] != b')' {
                *i += 1;
            }
            SExp::Atom(String::from_utf8_lossy(&b[start..*i]).into_owned())
        }
    }

    skip_ws(bytes, &mut i);
    if i < n {
        parse_one(bytes, &mut i)
    } else {
        SExp::List(vec![])
    }
}

fn f64_at(list: &[SExp], idx: usize) -> f64 {
    list.get(idx)
        .and_then(|e| e.as_atom())
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0)
}

fn usize_at(list: &[SExp], idx: usize) -> usize {
    list.get(idx)
        .and_then(|e| e.as_atom())
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0)
}

// ============================================================================
// Board geometry
// ============================================================================
const LAYER_NAMES: [&str; 3] = ["F.Cu", "In2.Cu", "B.Cu"];

fn layer_idx(name: &str) -> Option<usize> {
    match name {
        "F.Cu" => Some(0),
        "In2.Cu" => Some(1),
        "B.Cu" => Some(2),
        _ => None,
    }
}

#[derive(Clone, Debug)]
struct Pad {
    x: f64,
    y: f64,
    hx: f64,
    hy: f64,
    layers: [bool; 3],
    is_tht: bool,
    drill: f64,
    net: usize,
}

#[derive(Clone, Debug)]
struct Seg {
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    width: f64,
    layer: usize,
    net: usize,
    alive: bool,
}

#[derive(Clone, Debug)]
struct Via {
    x: f64,
    y: f64,
    size: f64,
    drill: f64,
    net: usize,
    alive: bool,
}

fn dist_pt_seg_sq(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len_sq = dx * dx + dy * dy;
    if len_sq < 1e-12 {
        return (px - x1) * (px - x1) + (py - y1) * (py - y1);
    }
    let t = (((px - x1) * dx + (py - y1) * dy) / len_sq).clamp(0.0, 1.0);
    let cx = x1 + t * dx;
    let cy = y1 + t * dy;
    (px - cx) * (px - cx) + (py - cy) * (py - cy)
}

fn dist_pt_box_sq(px: f64, py: f64, bx: f64, by: f64, hx: f64, hy: f64) -> f64 {
    let dx = ((px - bx).abs() - hx).max(0.0);
    let dy = ((py - by).abs() - hy).max(0.0);
    dx * dx + dy * dy
}

fn pt_seg_dist(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    dist_pt_seg_sq(px, py, x1, y1, x2, y2).sqrt()
}

fn seg_seg_dist(ax1: f64, ay1: f64, ax2: f64, ay2: f64, bx1: f64, by1: f64, bx2: f64, by2: f64) -> f64 {
    let orient = |px: f64, py: f64, qx: f64, qy: f64, rx: f64, ry: f64| -> f64 {
        (qx - px) * (ry - py) - (qy - py) * (rx - px)
    };
    let o1 = orient(ax1, ay1, ax2, ay2, bx1, by1);
    let o2 = orient(ax1, ay1, ax2, ay2, bx2, by2);
    let o3 = orient(bx1, by1, bx2, by2, ax1, ay1);
    let o4 = orient(bx1, by1, bx2, by2, ax2, ay2);
    if o1 * o2 < 0.0 && o3 * o4 < 0.0 {
        return 0.0;
    }
    dist_pt_seg_sq(ax1, ay1, bx1, by1, bx2, by2)
        .min(dist_pt_seg_sq(ax2, ay2, bx1, by1, bx2, by2))
        .min(dist_pt_seg_sq(bx1, by1, ax1, ay1, ax2, ay2))
        .min(dist_pt_seg_sq(bx2, by2, ax1, ay1, ax2, ay2))
        .sqrt()
}

fn seg_touches_pad(s: &Seg, p: &Pad) -> bool {
    if !p.layers[s.layer] {
        return false;
    }
    let tol = s.width * 0.5 + 0.03;
    let d1 = dist_pt_box_sq(s.x1, s.y1, p.x, p.y, p.hx, p.hy);
    let d2 = dist_pt_box_sq(s.x2, s.y2, p.x, p.y, p.hx, p.hy);
    d1 <= tol * tol || d2 <= tol * tol
}

fn seg_touches_seg(a: &Seg, b: &Seg) -> bool {
    if a.layer != b.layer {
        return false;
    }
    let tol = (a.width + b.width) * 0.5 + 0.02;
    let t2 = tol * tol;
    dist_pt_seg_sq(a.x1, a.y1, b.x1, b.y1, b.x2, b.y2) <= t2
        || dist_pt_seg_sq(a.x2, a.y2, b.x1, b.y1, b.x2, b.y2) <= t2
        || dist_pt_seg_sq(b.x1, b.y1, a.x1, a.y1, a.x2, a.y2) <= t2
        || dist_pt_seg_sq(b.x2, b.y2, a.x1, a.y1, a.x2, a.y2) <= t2
}

// ============================================================================
// Spatial hash with soft-delete (`alive`) for instant rip-up & rollback
// ============================================================================
const BOARD_W: f64 = 66.0;
const BOARD_H: f64 = 20.0;
const BUCKET_MM: f64 = 1.0;
const BW: usize = 68;
const BH: usize = 22;

struct SpatialIndex {
    pads: Vec<Pad>,
    segs: Vec<Seg>,
    vias: Vec<Via>,
    pad_buckets: Vec<Vec<usize>>,
    seg_buckets: Vec<Vec<usize>>,
    via_buckets: Vec<Vec<usize>>,
}

impl SpatialIndex {
    fn new(pads: Vec<Pad>, segs: Vec<Seg>, vias: Vec<Via>) -> Self {
        let mut idx = Self {
            pads: Vec::new(),
            segs: Vec::new(),
            vias: Vec::new(),
            pad_buckets: vec![Vec::new(); BW * BH],
            seg_buckets: vec![Vec::new(); BW * BH],
            via_buckets: vec![Vec::new(); BW * BH],
        };
        for p in pads {
            idx.add_pad(p);
        }
        for s in segs {
            idx.add_seg(s);
        }
        for v in vias {
            idx.add_via(v);
        }
        idx
    }

    fn bucket_range(min_x: f64, max_x: f64, min_y: f64, max_y: f64) -> (usize, usize, usize, usize) {
        let x0 = ((min_x / BUCKET_MM).floor() as isize).clamp(0, (BW - 1) as isize) as usize;
        let x1 = ((max_x / BUCKET_MM).ceil() as isize).clamp(0, (BW - 1) as isize) as usize;
        let y0 = ((min_y / BUCKET_MM).floor() as isize).clamp(0, (BH - 1) as isize) as usize;
        let y1 = ((max_y / BUCKET_MM).ceil() as isize).clamp(0, (BH - 1) as isize) as usize;
        (x0, x1, y0, y1)
    }

    fn add_pad(&mut self, p: Pad) {
        let id = self.pads.len();
        let (x0, x1, y0, y1) = Self::bucket_range(p.x - p.hx - 0.5, p.x + p.hx + 0.5, p.y - p.hy - 0.5, p.y + p.hy + 0.5);
        for by in y0..=y1 {
            for bx in x0..=x1 {
                self.pad_buckets[by * BW + bx].push(id);
            }
        }
        self.pads.push(p);
    }

    fn add_seg(&mut self, s: Seg) -> usize {
        let id = self.segs.len();
        let m = s.width * 0.5 + 0.3;
        let (x0, x1, y0, y1) = Self::bucket_range(
            s.x1.min(s.x2) - m,
            s.x1.max(s.x2) + m,
            s.y1.min(s.y2) - m,
            s.y1.max(s.y2) + m,
        );
        for by in y0..=y1 {
            for bx in x0..=x1 {
                self.seg_buckets[by * BW + bx].push(id);
            }
        }
        self.segs.push(s);
        id
    }

    fn add_via(&mut self, v: Via) -> usize {
        let id = self.vias.len();
        let m = v.size * 0.5 + 0.5;
        let (x0, x1, y0, y1) = Self::bucket_range(v.x - m, v.x + m, v.y - m, v.y + m);
        for by in y0..=y1 {
            for bx in x0..=x1 {
                self.via_buckets[by * BW + bx].push(id);
            }
        }
        self.vias.push(v);
        id
    }

    // Returns None if blocked by immutable obstacle (board edge, pad, THT hole);
    // returns Some(0) if completely free;
    // returns Some(conflict_count) if only crossing movable segments/vias (for rip-up discovery).
    fn point_check(
        &self,
        x: f64,
        y: f64,
        layer: usize,
        net: usize,
        half_w: f64,
        clr: f64,
        edge_clr: f64,
        allow_ripup: bool,
        gnd_net: usize,
        protected: &HashSet<usize>,
    ) -> Option<u32> {
        if x < edge_clr || x > BOARD_W - edge_clr || y < edge_clr || y > BOARD_H - edge_clr {
            return None;
        }
        let bx = ((x / BUCKET_MM).floor() as isize).clamp(0, (BW - 1) as isize) as usize;
        let by = ((y / BUCKET_MM).floor() as isize).clamp(0, (BH - 1) as isize) as usize;
        let bidx = by * BW + bx;

        for &pid in &self.pad_buckets[bidx] {
            let p = &self.pads[pid];
            if p.net == net {
                continue;
            }
            if p.layers[layer] {
                let req = half_w + clr;
                if dist_pt_box_sq(x, y, p.x, p.y, p.hx, p.hy) < req * req {
                    return None;
                }
            } else if p.is_tht {
                let req = p.drill * 0.5 + half_w + 0.16;
                let dx = x - p.x;
                let dy = y - p.y;
                if dx * dx + dy * dy < req * req {
                    return None;
                }
            }
        }

        let mut conflicts = 0u32;
        for &sid in &self.seg_buckets[bidx] {
            let s = &self.segs[sid];
            if !s.alive || s.layer != layer || s.net == net {
                continue;
            }
            let req = half_w + s.width * 0.5 + clr;
            if dist_pt_seg_sq(x, y, s.x1, s.y1, s.x2, s.y2) < req * req {
                if !allow_ripup || s.net == gnd_net || protected.contains(&s.net) {
                    return None;
                }
                conflicts += 1;
            }
        }

        for &vid in &self.via_buckets[bidx] {
            let v = &self.vias[vid];
            if !v.alive || v.net == net {
                continue;
            }
            let req = (v.size * 0.5 + half_w + clr).max(v.drill * 0.5 + half_w + 0.16);
            let dx = x - v.x;
            let dy = y - v.y;
            if dx * dx + dy * dy < req * req {
                if !allow_ripup || v.net == gnd_net || protected.contains(&v.net) {
                    return None;
                }
                conflicts += 2;
            }
        }

        Some(conflicts)
    }

    fn blocking_segs_at(
        &self,
        x: f64,
        y: f64,
        layer: usize,
        net: usize,
        half_w: f64,
        clr: f64,
        out_segs: &mut HashSet<usize>,
        out_vias: &mut HashSet<usize>,
    ) {
        let bx = ((x / BUCKET_MM).floor() as isize).clamp(0, (BW - 1) as isize) as usize;
        let by = ((y / BUCKET_MM).floor() as isize).clamp(0, (BH - 1) as isize) as usize;
        let bidx = by * BW + bx;

        for &sid in &self.seg_buckets[bidx] {
            let s = &self.segs[sid];
            if !s.alive || s.layer != layer || s.net == net {
                continue;
            }
            let req = half_w + s.width * 0.5 + clr;
            if dist_pt_seg_sq(x, y, s.x1, s.y1, s.x2, s.y2) < req * req {
                out_segs.insert(sid);
            }
        }
        for &vid in &self.via_buckets[bidx] {
            let v = &self.vias[vid];
            if !v.alive || v.net == net {
                continue;
            }
            let req = (v.size * 0.5 + half_w + clr).max(v.drill * 0.5 + half_w + 0.16);
            let dx = x - v.x;
            let dy = y - v.y;
            if dx * dx + dy * dy < req * req {
                out_vias.insert(vid);
            }
        }
    }

    fn via_check(
        &self,
        x: f64,
        y: f64,
        net: usize,
        via_d: f64,
        via_drill: f64,
        clr: f64,
        edge_clr: f64,
        allow_ripup: bool,
        gnd_net: usize,
        protected: &HashSet<usize>,
    ) -> Option<u32> {
        let vr = via_d * 0.5;
        if x < edge_clr + vr || x > BOARD_W - edge_clr - vr || y < edge_clr + vr || y > BOARD_H - edge_clr - vr {
            return None;
        }
        let bx = ((x / BUCKET_MM).floor() as isize).clamp(0, (BW - 1) as isize) as usize;
        let by = ((y / BUCKET_MM).floor() as isize).clamp(0, (BH - 1) as isize) as usize;
        let bidx = by * BW + bx;

        for &pid in &self.pad_buckets[bidx] {
            let p = &self.pads[pid];
            if p.net == net {
                if p.is_tht {
                    let dx = x - p.x;
                    let dy = y - p.y;
                    let min_h2h = (p.drill + via_drill) * 0.5 + 0.26;
                    if dx * dx + dy * dy < min_h2h * min_h2h {
                        return None;
                    }
                }
                continue;
            }
            let req = vr + clr;
            if dist_pt_box_sq(x, y, p.x, p.y, p.hx, p.hy) < req * req {
                return None;
            }
            if p.is_tht {
                let dx = x - p.x;
                let dy = y - p.y;
                let min_h2h = (p.drill + via_drill) * 0.5 + 0.26;
                if dx * dx + dy * dy < min_h2h * min_h2h {
                    return None;
                }
            }
        }

        let mut conflicts = 0u32;
        for &sid in &self.seg_buckets[bidx] {
            let s = &self.segs[sid];
            if !s.alive || s.net == net {
                continue;
            }
            let req = (vr + s.width * 0.5 + clr).max(via_drill * 0.5 + s.width * 0.5 + 0.16);
            if dist_pt_seg_sq(x, y, s.x1, s.y1, s.x2, s.y2) < req * req {
                if !allow_ripup || s.net == gnd_net || protected.contains(&s.net) {
                    return None;
                }
                conflicts += 2;
            }
        }

        for &vid in &self.via_buckets[bidx] {
            let v = &self.vias[vid];
            if !v.alive {
                continue;
            }
            let dx = x - v.x;
            let dy = y - v.y;
            let min_h2h = (v.drill + via_drill) * 0.5 + 0.26;
            if dx * dx + dy * dy < min_h2h * min_h2h {
                return None;
            }
            if v.net != net {
                let req = vr + v.size * 0.5 + clr;
                if dx * dx + dy * dy < req * req {
                    return None;
                }
            }
        }

        Some(conflicts)
    }

    fn blocking_segs_for_via(
        &self,
        x: f64,
        y: f64,
        net: usize,
        via_d: f64,
        via_drill: f64,
        clr: f64,
        out_segs: &mut HashSet<usize>,
    ) {
        let vr = via_d * 0.5;
        let bx = ((x / BUCKET_MM).floor() as isize).clamp(0, (BW - 1) as isize) as usize;
        let by = ((y / BUCKET_MM).floor() as isize).clamp(0, (BH - 1) as isize) as usize;
        let bidx = by * BW + bx;
        for &sid in &self.seg_buckets[bidx] {
            let s = &self.segs[sid];
            if !s.alive || s.net == net {
                continue;
            }
            let req = (vr + s.width * 0.5 + clr).max(via_drill * 0.5 + s.width * 0.5 + 0.16);
            if dist_pt_seg_sq(x, y, s.x1, s.y1, s.x2, s.y2) < req * req {
                out_segs.insert(sid);
            }
        }
    }
}

// ============================================================================
// Union-Find for net connectivity
// ============================================================================
struct UF(Vec<usize>);
impl UF {
    fn new(n: usize) -> Self {
        Self((0..n).collect())
    }
    fn find(&mut self, mut x: usize) -> usize {
        while self.0[x] != x {
            self.0[x] = self.0[self.0[x]];
            x = self.0[x];
        }
        x
    }
    fn union(&mut self, a: usize, b: usize) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra != rb {
            self.0[ra] = rb;
        }
    }
}

// ============================================================================
// Fine-grid (0.05 mm) 3-layer A* router with optional rip-up discovery
// ============================================================================
const GRID_MM: f64 = 0.05;
const GX: usize = 1321;
const GY: usize = 401;

#[derive(Copy, Clone, Eq, PartialEq)]
struct State {
    f: u32,
    g: u32,
    node: u32,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f.cmp(&self.f).then_with(|| other.g.cmp(&self.g))
    }
}
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn encode(l: usize, gx: usize, gy: usize) -> u32 {
    ((l * GY + gy) * GX + gx) as u32
}
fn decode(node: u32) -> (usize, usize, usize) {
    let n = node as usize;
    let gx = n % GX;
    let rem = n / GX;
    let gy = rem % GY;
    let l = rem / GY;
    (l, gx, gy)
}

fn route_pair(
    idx: &SpatialIndex,
    net: usize,
    sources: &[(usize, f64, f64)],
    targets: &[(usize, f64, f64)],
    trace_w: f64,
    clr: f64,
    allow_ripup: bool,
    gnd_net: usize,
    protected: &HashSet<usize>,
    conflict_pen: u32,
) -> Option<(Vec<Seg>, Vec<Via>, HashSet<usize>, HashSet<usize>)> {
    let half_w = trace_w * 0.5;
    let via_d = 0.40;
    let via_drill = 0.20;
    let edge_clr = 0.25;

    let mut src_nodes: Vec<(u32, f64, f64, usize)> = Vec::new();
    let mut tgt_set: HashMap<u32, (f64, f64, usize)> = HashMap::new();

    for &(l, sx, sy) in sources {
        let gx = (sx / GRID_MM).round() as isize;
        let gy = (sy / GRID_MM).round() as isize;
        for dy in -3..=3 {
            for dx in -3..=3 {
                let nx = gx + dx;
                let ny = gy + dy;
                if nx < 1 || nx >= (GX - 1) as isize || ny < 1 || ny >= (GY - 1) as isize {
                    continue;
                }
                let wx = nx as f64 * GRID_MM;
                let wy = ny as f64 * GRID_MM;
                if (wx - sx).hypot(wy - sy) <= 0.16
                    && idx.point_check(wx, wy, l, net, half_w, clr, edge_clr, allow_ripup, gnd_net, protected).is_some()
                    && (allow_ripup || idx.point_check((wx + sx) * 0.5, (wy + sy) * 0.5, l, net, half_w, clr, edge_clr, false, gnd_net, protected).is_some())
                {
                    src_nodes.push((encode(l, nx as usize, ny as usize), sx, sy, l));
                }
            }
        }
    }

    for &(l, tx, ty) in targets {
        let gx = (tx / GRID_MM).round() as isize;
        let gy = (ty / GRID_MM).round() as isize;
        for dy in -3..=3 {
            for dx in -3..=3 {
                let nx = gx + dx;
                let ny = gy + dy;
                if nx < 1 || nx >= (GX - 1) as isize || ny < 1 || ny >= (GY - 1) as isize {
                    continue;
                }
                let wx = nx as f64 * GRID_MM;
                let wy = ny as f64 * GRID_MM;
                if (wx - tx).hypot(wy - ty) <= 0.16
                    && idx.point_check(wx, wy, l, net, half_w, clr, edge_clr, allow_ripup, gnd_net, protected).is_some()
                    && (allow_ripup || idx.point_check((wx + tx) * 0.5, (wy + ty) * 0.5, l, net, half_w, clr, edge_clr, false, gnd_net, protected).is_some())
                {
                    tgt_set.insert(encode(l, nx as usize, ny as usize), (tx, ty, l));
                }
            }
        }
    }

    if src_nodes.is_empty() || tgt_set.is_empty() {
        if allow_ripup {
            println!(
                "    [dbg] net={} empty endpoints: src={} tgt={}",
                net,
                src_nodes.len(),
                tgt_set.len()
            );
        }
        return None;
    }

    let tgt_pts: Vec<(usize, usize)> = tgt_set
        .keys()
        .map(|&n| {
            let (_, x, y) = decode(n);
            (x, y)
        })
        .collect();
    let heuristic = |gx: usize, gy: usize| -> u32 {
        let mut best = u32::MAX;
        for &(tx, ty) in &tgt_pts {
            let dx = gx.abs_diff(tx) as u32;
            let dy = gy.abs_diff(ty) as u32;
            let d = dx.min(dy) * 14 + dx.abs_diff(dy) * 10;
            if d < best {
                best = d;
            }
        }
        best
    };

    let total_nodes = 3 * GX * GY;
    let mut g_score = vec![u32::MAX; total_nodes];
    let mut parent = vec![u32::MAX; total_nodes];
    let mut heap = BinaryHeap::new();
    let mut src_anchor: HashMap<u32, (f64, f64, usize)> = HashMap::new();

    for &(node, sx, sy, l) in &src_nodes {
        let (_, gx, gy) = decode(node);
        if g_score[node as usize] == u32::MAX {
            g_score[node as usize] = 0;
            src_anchor.insert(node, (sx, sy, l));
            heap.push(State {
                f: heuristic(gx, gy),
                g: 0,
                node,
            });
        }
    }

    const DIRS: [(isize, isize, u32); 8] = [
        (1, 0, 10),
        (-1, 0, 10),
        (0, 1, 10),
        (0, -1, 10),
        (1, 1, 14),
        (1, -1, 14),
        (-1, 1, 14),
        (-1, -1, 14),
    ];

    let mut goal_node: Option<u32> = None;
    let mut expansions = 0usize;
    let max_expansions = 1_200_000usize;
    let h_num = if allow_ripup { 13u32 } else { 11u32 };

    while let Some(State { g, node, .. }) = heap.pop() {
        if g > g_score[node as usize] {
            continue;
        }
        if tgt_set.contains_key(&node) {
            goal_node = Some(node);
            break;
        }
        expansions += 1;
        if expansions > max_expansions {
            break;
        }

        let (l, gx, gy) = decode(node);
        let wx = gx as f64 * GRID_MM;
        let wy = gy as f64 * GRID_MM;

        for &(dx, dy, step_cost) in &DIRS {
            let nx = gx as isize + dx;
            let ny = gy as isize + dy;
            if nx < 1 || nx >= (GX - 1) as isize || ny < 1 || ny >= (GY - 1) as isize {
                continue;
            }
            let nnode = encode(l, nx as usize, ny as usize);
            let nwx = nx as f64 * GRID_MM;
            let nwy = ny as f64 * GRID_MM;
            let Some(mut conf) = idx.point_check(nwx, nwy, l, net, half_w, clr, edge_clr, allow_ripup, gnd_net, protected) else {
                continue;
            };
            if dx != 0 && dy != 0 {
                let Some(mc) = idx.point_check(
                    (wx + nwx) * 0.5,
                    (wy + nwy) * 0.5,
                    l,
                    net,
                    half_w,
                    clr,
                    edge_clr,
                    allow_ripup,
                    gnd_net,
                    protected,
                ) else {
                    continue;
                };
                conf += mc;
            }
            let ng = g.saturating_add(step_cost).saturating_add(conf * conflict_pen);
            if ng >= g_score[nnode as usize] {
                continue;
            }
            g_score[nnode as usize] = ng;
            parent[nnode as usize] = node;
            heap.push(State {
                f: ng.saturating_add((heuristic(nx as usize, ny as usize) * h_num) / 10),
                g: ng,
                node: nnode,
            });
        }

        let via_cost = 160u32;
        if let Some(vconf) = idx.via_check(wx, wy, net, via_d, via_drill, clr, edge_clr, allow_ripup, gnd_net, protected) {
            let ng = g.saturating_add(via_cost).saturating_add(vconf * conflict_pen);
            if ng < u32::MAX {
                for nl in 0..3 {
                    if nl == l {
                        continue;
                    }
                    let nnode = encode(nl, gx, gy);
                    if ng < g_score[nnode as usize] {
                        g_score[nnode as usize] = ng;
                        parent[nnode as usize] = node;
                        heap.push(State {
                            f: ng.saturating_add((heuristic(gx, gy) * h_num) / 10),
                            g: ng,
                            node: nnode,
                        });
                    }
                }
            }
        }
    }

    let gnode = goal_node?;

    let mut path = Vec::new();
    let mut cur = gnode;
    while cur != u32::MAX {
        path.push(cur);
        cur = parent[cur as usize];
    }
    path.reverse();

    let mut crossed_segs = HashSet::new();
    let mut crossed_vias = HashSet::new();
    if allow_ripup {
        for &n in &path {
            let (l, gx, gy) = decode(n);
            idx.blocking_segs_at(
                gx as f64 * GRID_MM,
                gy as f64 * GRID_MM,
                l,
                net,
                half_w,
                clr,
                &mut crossed_segs,
                &mut crossed_vias,
            );
        }
        for w in path.windows(2) {
            let (l1, x1, y1) = decode(w[0]);
            let (l2, x2, y2) = decode(w[1]);
            if l1 != l2 {
                idx.blocking_segs_for_via(
                    x1 as f64 * GRID_MM,
                    y1 as f64 * GRID_MM,
                    net,
                    via_d,
                    via_drill,
                    clr,
                    &mut crossed_segs,
                );
            } else {
                // Check midpoint of every step (especially 45-degree diagonals!) so X-crossings are always collected
                idx.blocking_segs_at(
                    (x1 + x2) as f64 * 0.5 * GRID_MM,
                    (y1 + y2) as f64 * 0.5 * GRID_MM,
                    l1,
                    net,
                    half_w,
                    clr,
                    &mut crossed_segs,
                    &mut crossed_vias,
                );
            }
        }
        // Also check src_anchor and tgt_set stubs
        if let Some(&(ax, ay, al)) = src_anchor.get(&path[0]) {
            let (_, gx, gy) = decode(path[0]);
            let wx = gx as f64 * GRID_MM;
            let wy = gy as f64 * GRID_MM;
            for k in 1..4 {
                let t = k as f64 / 4.0;
                idx.blocking_segs_at(
                    ax + (wx - ax) * t,
                    ay + (wy - ay) * t,
                    al,
                    net,
                    half_w,
                    clr,
                    &mut crossed_segs,
                    &mut crossed_vias,
                );
            }
        }
        if let Some(&(ax, ay, al)) = tgt_set.get(&gnode) {
            let (_, gx, gy) = decode(gnode);
            let wx = gx as f64 * GRID_MM;
            let wy = gy as f64 * GRID_MM;
            for k in 1..4 {
                let t = k as f64 / 4.0;
                idx.blocking_segs_at(
                    wx + (ax - wx) * t,
                    wy + (ay - wy) * t,
                    al,
                    net,
                    half_w,
                    clr,
                    &mut crossed_segs,
                    &mut crossed_vias,
                );
            }
        }
    }

    let mut segs = Vec::new();
    let mut vias = Vec::new();

    let first = path[0];
    let (fl, fgx, fgy) = decode(first);
    if let Some(&(sx, sy, _)) = src_anchor.get(&first) {
        let fx = fgx as f64 * GRID_MM;
        let fy = fgy as f64 * GRID_MM;
        if (sx - fx).hypot(sy - fy) > 1e-4 {
            segs.push(Seg {
                x1: sx,
                y1: sy,
                x2: fx,
                y2: fy,
                width: trace_w,
                layer: fl,
                net,
                alive: true,
            });
        }
    }

    let mut run_start = path[0];
    let mut run_dir: Option<(isize, isize)> = None;
    for w in path.windows(2) {
        let (l1, x1, y1) = decode(w[0]);
        let (l2, x2, y2) = decode(w[1]);
        if l1 != l2 {
            let (rl, rx, ry) = decode(run_start);
            if rx != x1 || ry != y1 {
                segs.push(Seg {
                    x1: rx as f64 * GRID_MM,
                    y1: ry as f64 * GRID_MM,
                    x2: x1 as f64 * GRID_MM,
                    y2: y1 as f64 * GRID_MM,
                    width: trace_w,
                    layer: rl,
                    net,
                    alive: true,
                });
            }
            vias.push(Via {
                x: x1 as f64 * GRID_MM,
                y: y1 as f64 * GRID_MM,
                size: via_d,
                drill: via_drill,
                net,
                alive: true,
            });
            run_start = w[1];
            run_dir = None;
        } else {
            let d = (x2 as isize - x1 as isize, y2 as isize - y1 as isize);
            if let Some(prev_d) = run_dir {
                if prev_d != d {
                    let (rl, rx, ry) = decode(run_start);
                    segs.push(Seg {
                        x1: rx as f64 * GRID_MM,
                        y1: ry as f64 * GRID_MM,
                        x2: x1 as f64 * GRID_MM,
                        y2: y1 as f64 * GRID_MM,
                        width: trace_w,
                        layer: rl,
                        net,
                        alive: true,
                    });
                    run_start = w[0];
                }
            }
            run_dir = Some(d);
        }
    }
    let last = *path.last().unwrap();
    let (rl, rx, ry) = decode(run_start);
    let (ll, lx, ly) = decode(last);
    if rl == ll && (rx != lx || ry != ly) {
        segs.push(Seg {
            x1: rx as f64 * GRID_MM,
            y1: ry as f64 * GRID_MM,
            x2: lx as f64 * GRID_MM,
            y2: ly as f64 * GRID_MM,
            width: trace_w,
            layer: rl,
            net,
            alive: true,
        });
    }

    if let Some(&(tx, ty, _)) = tgt_set.get(&last) {
        let fx = lx as f64 * GRID_MM;
        let fy = ly as f64 * GRID_MM;
        if (tx - fx).hypot(ty - fy) > 1e-4 {
            segs.push(Seg {
                x1: fx,
                y1: fy,
                x2: tx,
                y2: ty,
                width: trace_w,
                layer: ll,
                net,
                alive: true,
            });
        }
    }

    Some((segs, vias, crossed_segs, crossed_vias))
}

fn compute_islands(idx: &SpatialIndex, net: usize) -> Vec<(Vec<usize>, Vec<usize>, Vec<usize>)> {
    let npads: Vec<usize> = idx
        .pads
        .iter()
        .enumerate()
        .filter(|(_, p)| p.net == net)
        .map(|(i, _)| i)
        .collect();
    if npads.len() < 2 {
        return vec![];
    }
    let nsegs: Vec<usize> = idx
        .segs
        .iter()
        .enumerate()
        .filter(|(_, s)| s.alive && s.net == net)
        .map(|(i, _)| i)
        .collect();
    let nvias: Vec<usize> = idx
        .vias
        .iter()
        .enumerate()
        .filter(|(_, v)| v.alive && v.net == net)
        .map(|(i, _)| i)
        .collect();

    let p_off = 0;
    let s_off = npads.len();
    let v_off = s_off + nsegs.len();
    let mut uf = UF::new(v_off + nvias.len());

    for (pi, &pid) in npads.iter().enumerate() {
        let p = &idx.pads[pid];
        for (si, &sid) in nsegs.iter().enumerate() {
            if seg_touches_pad(&idx.segs[sid], p) {
                uf.union(p_off + pi, s_off + si);
            }
        }
        for (vi, &vid) in nvias.iter().enumerate() {
            let v = &idx.vias[vid];
            let tol = v.size * 0.5 + 0.03;
            if dist_pt_box_sq(v.x, v.y, p.x, p.y, p.hx, p.hy) <= tol * tol {
                uf.union(p_off + pi, v_off + vi);
            }
        }
    }
    for i in 0..nsegs.len() {
        for j in (i + 1)..nsegs.len() {
            if seg_touches_seg(&idx.segs[nsegs[i]], &idx.segs[nsegs[j]]) {
                uf.union(s_off + i, s_off + j);
            }
        }
        let s = &idx.segs[nsegs[i]];
        for (vi, &vid) in nvias.iter().enumerate() {
            let v = &idx.vias[vid];
            let tol = s.width * 0.5 + v.size * 0.5 + 0.02;
            if dist_pt_seg_sq(v.x, v.y, s.x1, s.y1, s.x2, s.y2) <= tol * tol {
                uf.union(s_off + i, v_off + vi);
            }
        }
    }

    let mut groups: HashMap<usize, (Vec<usize>, Vec<usize>, Vec<usize>)> = HashMap::new();
    for (pi, &pid) in npads.iter().enumerate() {
        let r = uf.find(p_off + pi);
        groups.entry(r).or_default().0.push(pid);
    }
    for (si, &sid) in nsegs.iter().enumerate() {
        let r = uf.find(s_off + si);
        if let Some(g) = groups.get_mut(&r) {
            g.1.push(sid);
        }
    }
    for (vi, &vid) in nvias.iter().enumerate() {
        let r = uf.find(v_off + vi);
        if let Some(g) = groups.get_mut(&r) {
            g.2.push(vid);
        }
    }
    let mut islands: Vec<(Vec<usize>, Vec<usize>, Vec<usize>)> = groups.into_values().collect();
    islands.sort_by_key(|v| v.0[0]);
    islands
}

fn gather_pts(idx: &SpatialIndex, island: &(Vec<usize>, Vec<usize>, Vec<usize>)) -> Vec<(usize, f64, f64)> {
    let mut pts = Vec::new();
    for &pid in &island.0 {
        let p = &idx.pads[pid];
        for l in 0..3 {
            if p.layers[l] {
                pts.push((l, p.x, p.y));
                pts.push((l, p.x + p.hx, p.y));
                pts.push((l, p.x - p.hx, p.y));
                pts.push((l, p.x, p.y + p.hy));
                pts.push((l, p.x, p.y - p.hy));
            }
        }
    }
    for &sid in &island.1 {
        let s = &idx.segs[sid];
        pts.push((s.layer, s.x1, s.y1));
        pts.push((s.layer, s.x2, s.y2));
        pts.push((s.layer, (s.x1 + s.x2) * 0.5, (s.y1 + s.y2) * 0.5));
    }
    for &vid in &island.2 {
        let v = &idx.vias[vid];
        for l in 0..3 {
            pts.push((l, v.x, v.y));
        }
    }
    pts
}

fn route_net_clean(idx: &mut SpatialIndex, net: usize, gnd_net: usize) -> (bool, Vec<usize>, Vec<usize>) {
    let mut added_segs = Vec::new();
    let mut added_vias = Vec::new();
    loop {
        let islands = compute_islands(idx, net);
        if islands.len() <= 1 {
            return (true, added_segs, added_vias);
        }
        let mut best_pair = (0, 1);
        let mut best_d = f64::MAX;
        for i in 0..islands.len() {
            for j in (i + 1)..islands.len() {
                for &pa in &islands[i].0 {
                    for &pb in &islands[j].0 {
                        let d = (idx.pads[pa].x - idx.pads[pb].x).hypot(idx.pads[pa].y - idx.pads[pb].y);
                        if d < best_d {
                            best_d = d;
                            best_pair = (i, j);
                        }
                    }
                }
            }
        }
        let src_pts = gather_pts(idx, &islands[best_pair.0]);
        let tgt_pts = gather_pts(idx, &islands[best_pair.1]);

        let empty = HashSet::new();
        let res = route_pair(idx, net, &src_pts, &tgt_pts, 0.095, 0.105, false, gnd_net, &empty, 400)
            .or_else(|| route_pair(idx, net, &src_pts, &tgt_pts, 0.092, 0.095, false, gnd_net, &empty, 400));
        if let Some((r_segs, r_vias, _, _)) = res {
            for s in r_segs {
                added_segs.push(idx.add_seg(s));
            }
            for v in r_vias {
                added_vias.push(idx.add_via(v));
            }
        } else {
            return (false, added_segs, added_vias);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let post_only = args.iter().any(|a| a == "--post-only");
    let pos_args: Vec<&str> = args.iter().skip(1).filter(|a| !a.starts_with("--")).map(|s| s.as_str()).collect();
    let in_path = pos_args
        .first()
        .copied()
        .unwrap_or("electronics/hart-bms-lv/hart_bms_lv_revb_base.kicad_pcb");
    let out_path = pos_args
        .get(1)
        .copied()
        .unwrap_or(in_path);
    let raw = fs::read_to_string(in_path).expect("read kicad_pcb");
    let root = parse_sexp(&raw);
    let top = root.as_list().expect("root list");

    let mut net_names: HashMap<usize, String> = HashMap::new();
    let mut name_to_net: HashMap<String, usize> = HashMap::new();
    let mut pads: Vec<Pad> = Vec::new();
    let mut segs: Vec<Seg> = Vec::new();
    let mut vias: Vec<Via> = Vec::new();

    for item in top {
        match item.tag() {
            Some("net") => {
                let l = item.as_list().unwrap();
                let id = usize_at(l, 1);
                let name = l.get(2).and_then(|e| e.as_atom()).unwrap_or("").to_string();
                net_names.insert(id, name.clone());
                name_to_net.insert(name, id);
            }
            Some("footprint") => {
                let l = item.as_list().unwrap();
                let fp_at = item.find("at").unwrap();
                let fx = f64_at(fp_at, 1);
                let fy = f64_at(fp_at, 2);
                let frot = f64_at(fp_at, 3);
                let rad = -frot.to_radians();
                let (sin_r, cos_r) = rad.sin_cos();

                for sub in l {
                    if sub.tag() != Some("pad") {
                        continue;
                    }
                    let pl = sub.as_list().unwrap();
                    let pad_type = pl.get(2).and_then(|e| e.as_atom()).unwrap_or("");
                    let pat = match sub.find("at") {
                        Some(v) => v,
                        None => continue,
                    };
                    let lx = f64_at(pat, 1);
                    let ly = f64_at(pat, 2);
                    let prot = f64_at(pat, 3);
                    let bx = fx + lx * cos_r - ly * sin_r;
                    let by = fy + lx * sin_r + ly * cos_r;

                    let psize = match sub.find("size") {
                        Some(v) => v,
                        None => continue,
                    };
                    let sw = f64_at(psize, 1);
                    let sh = f64_at(psize, 2);
                    let eff_rot = prot.rem_euclid(180.0);
                    let (hx, hy) = if (eff_rot - 90.0).abs() < 45.0 {
                        (sh * 0.5, sw * 0.5)
                    } else {
                        (sw * 0.5, sh * 0.5)
                    };

                    let mut layers = [false; 3];
                    if let Some(ll) = sub.find("layers") {
                        for tok in &ll[1..] {
                            match tok.as_atom() {
                                Some("F.Cu") => layers[0] = true,
                                Some("In2.Cu") => layers[1] = true,
                                Some("B.Cu") => layers[2] = true,
                                Some("*.Cu") => layers = [true, true, true],
                                _ => {}
                            }
                        }
                    }

                    let is_tht = pad_type == "thru_hole" || pad_type == "np_thru_hole";
                    let drill = sub.find("drill").map(|d| f64_at(d, 1)).unwrap_or(0.0);
                    let net = sub.find("net").map(|n| usize_at(n, 1)).unwrap_or(0);

                    pads.push(Pad {
                        x: bx,
                        y: by,
                        hx,
                        hy,
                        layers,
                        is_tht,
                        drill,
                        net,
                    });
                }
            }
            Some("segment") => {
                let st = item.find("start").unwrap();
                let en = item.find("end").unwrap();
                let w = item.find("width").map(|v| f64_at(v, 1)).unwrap_or(0.09);
                let lstr = item
                    .find("layer")
                    .and_then(|v| v.get(1))
                    .and_then(|e| e.as_atom())
                    .unwrap_or("");
                let net = item.find("net").map(|v| usize_at(v, 1)).unwrap_or(0);
                if let Some(l) = layer_idx(lstr) {
                    segs.push(Seg {
                        x1: f64_at(st, 1),
                        y1: f64_at(st, 2),
                        x2: f64_at(en, 1),
                        y2: f64_at(en, 2),
                        width: w,
                        layer: l,
                        net,
                        alive: true,
                    });
                }
            }
            Some("via") => {
                let at = item.find("at").unwrap();
                let sz = item.find("size").map(|v| f64_at(v, 1)).unwrap_or(0.40);
                let dr = item.find("drill").map(|v| f64_at(v, 1)).unwrap_or(0.20);
                let net = item.find("net").map(|v| usize_at(v, 1)).unwrap_or(0);
                vias.push(Via {
                    x: f64_at(at, 1),
                    y: f64_at(at, 2),
                    size: sz,
                    drill: dr,
                    net,
                    alive: true,
                });
            }
            _ => {}
        }
    }

    let gnd_net = *name_to_net.get("GND").unwrap_or(&0);
    let mut idx = SpatialIndex::new(pads, segs, vias);

    let mut nets_to_check: Vec<usize> = net_names
        .keys()
        .copied()
        .filter(|&n| n != 0 && n != gnd_net)
        .collect();
    nets_to_check.sort();

    if !post_only {
    // Pass 1: clean routing (no rip-up)
    for &net in &nets_to_check {
        let islands = compute_islands(&idx, net);
        if islands.len() > 1 {
            let (ok, s, v) = route_net_clean(&mut idx, net, gnd_net);
            if ok {
                println!("  [PASS1 OK] {:16} (+{} segs, +{} vias)", net_names[&net], s.len(), v.len());
            } else if !s.is_empty() {
                println!("  [PASS1 PARTIAL] {:16} (+{} segs, +{} vias)", net_names[&net], s.len(), v.len());
            }
        }
    }

    // Pass 2: selective rip-up & re-route on remaining disconnected nets
    for round in 1..=3 {
        let mut remaining: Vec<usize> = nets_to_check
            .iter()
            .copied()
            .filter(|&n| compute_islands(&idx, n).len() > 1)
            .collect();
        if remaining.is_empty() {
            break;
        }
        let prio = |n: usize| -> usize {
            match net_names[&n].as_str() {
                // Kelvin current-sense pairs first (routed cleanly over solid In1.Cu GND)
                "AFE_SRP" | "AFE_SRN" => 0,
                "CHG_ACP" | "CHG_ACN" => 1,
                "CHG_SRP_PIN" | "CHG_SRN_PIN" => 2,
                // Gate drives next
                "CHG_HIDRV1" | "CHG_HIDRV2" | "CHG_LODRV1" | "CHG_LODRV2" | "AFE_CHG" | "AFE_DSG" => 3,
                "CHG_PROCHOT" => 4,
                "SWDIO" | "SWCLK" => 5,
                "QSPI_SCLK" | "QSPI_SD0" => 6,
                _ => 10,
            }
        };
        remaining.sort_by_key(|&n| (prio(n), net_names[&n].clone()));
        println!("=== Rip-up round {} ({} nets remaining) ===", round, remaining.len());
        let mut progress = 0usize;

        for net in remaining.drain(..) {
            loop {
                let islands = compute_islands(&idx, net);
                if islands.len() <= 1 {
                    break;
                }
                let mut best_pair = (0, 1);
                let mut best_d = f64::MAX;
                for i in 0..islands.len() {
                    for j in (i + 1)..islands.len() {
                        for &pa in &islands[i].0 {
                            for &pb in &islands[j].0 {
                                let d = (idx.pads[pa].x - idx.pads[pb].x).hypot(idx.pads[pa].y - idx.pads[pb].y);
                                if d < best_d {
                                    best_d = d;
                                    best_pair = (i, j);
                                }
                            }
                        }
                    }
                }
                let src_pts = gather_pts(&idx, &islands[best_pair.0]);
                let tgt_pts = gather_pts(&idx, &islands[best_pair.1]);

                // Discover minimal blocking segments/vias, retrying with avoid_nets on rollback
                let cpen = match round {
                    1 => 400u32,
                    2 => 1800u32,
                    _ => 4000u32,
                };
                let mut avoid_nets: HashSet<usize> = HashSet::new();
                let mut solved_island = false;
                for _attempt in 0..6 {
                    let Some((cand_s, cand_v, crossed_segs, crossed_vias)) =
                        route_pair(&idx, net, &src_pts, &tgt_pts, 0.092, 0.095, true, gnd_net, &avoid_nets, cpen)
                    else {
                        if _attempt == 0 {
                            println!("  [RIPUP SKIP] {:16} no rip-up path found", net_names[&net]);
                        }
                        break;
                    };

                    // If 0 conflicts, commit immediately!
                    if crossed_segs.is_empty() && crossed_vias.is_empty() {
                        for s in cand_s {
                            idx.add_seg(s);
                        }
                        for v in cand_v {
                            idx.add_via(v);
                        }
                        println!("  [DIRECT OK] {:16}", net_names[&net]);
                        progress += 1;
                        solved_island = true;
                        break;
                    }

                    // Transactional cascade (up to 24 hops, full rollback if unresolved)
                    let mut tx_deleted_segs: Vec<usize> = Vec::new();
                    let mut tx_deleted_vias: Vec<usize> = Vec::new();
                    let mut tx_added_segs: Vec<usize> = Vec::new();
                    let mut tx_added_vias: Vec<usize> = Vec::new();
                    let mut protected: HashSet<usize> = avoid_nets.clone();
                    protected.insert(net);
                    let mut queue: Vec<usize> = Vec::new();
                    let mut failed_vn: Option<usize> = None;

                let collect_victims = |idx: &SpatialIndex,
                                       c_segs: &HashSet<usize>,
                                       c_vias: &HashSet<usize>,
                                       prot: &HashSet<usize>,
                                       gnd_net: usize|
                 -> Option<(Vec<usize>, Vec<usize>, Vec<usize>)> {
                    let mut del_s: Vec<usize> = Vec::new();
                    let mut del_v: Vec<usize> = Vec::new();
                    let mut vset: HashSet<usize> = HashSet::new();
                    for &sid in c_segs {
                        let s = &idx.segs[sid];
                        if !s.alive {
                            continue;
                        }
                        if s.net == gnd_net || prot.contains(&s.net) {
                            return None;
                        }
                        vset.insert(s.net);
                        del_s.push(sid);
                    }
                    for &vid in c_vias {
                        let v = &idx.vias[vid];
                        if !v.alive {
                            continue;
                        }
                        if v.net == gnd_net || prot.contains(&v.net) {
                            return None;
                        }
                        vset.insert(v.net);
                        del_v.push(vid);
                    }
                    // Include 1.5 mm local window of same-net segments & 1.0 mm vias for smooth detour
                    let mut extra: Vec<usize> = Vec::new();
                    let mut extra_v: Vec<usize> = Vec::new();
                    for &sid in &del_s {
                        let cs = &idx.segs[sid];
                        let mx = (cs.x1 + cs.x2) * 0.5;
                        let my = (cs.y1 + cs.y2) * 0.5;
                        for (osi, os) in idx.segs.iter().enumerate() {
                            if os.alive && os.net == cs.net && !del_s.contains(&osi) {
                                if dist_pt_seg_sq(mx, my, os.x1, os.y1, os.x2, os.y2) <= 0.60 * 0.60 {
                                    extra.push(osi);
                                }
                            }
                        }
                        for (ovi, ov) in idx.vias.iter().enumerate() {
                            if ov.alive && ov.net == cs.net && !del_v.contains(&ovi) {
                                if (ov.x - mx).hypot(ov.y - my) <= 0.50 {
                                    extra_v.push(ovi);
                                }
                            }
                        }
                    }
                    for osi in extra {
                        if !del_s.contains(&osi) {
                            del_s.push(osi);
                        }
                    }
                    for ovi in extra_v {
                        if !del_v.contains(&ovi) {
                            del_v.push(ovi);
                        }
                    }
                    Some((del_s, del_v, vset.into_iter().collect()))
                };

                let mut tx_ok = false;
                let mut fail_reason = String::from("init_prot_block");
                if let Some((del_s, del_v, vlist)) = collect_victims(&idx, &crossed_segs, &crossed_vias, &protected, gnd_net) {
                    for &si in &del_s {
                        idx.segs[si].alive = false;
                        tx_deleted_segs.push(si);
                    }
                    for &vi in &del_v {
                        idx.vias[vi].alive = false;
                        tx_deleted_vias.push(vi);
                    }
                    // Commit the target net's path
                    for s in cand_s {
                        tx_added_segs.push(idx.add_seg(s));
                    }
                    for v in cand_v {
                        tx_added_vias.push(idx.add_via(v));
                    }
                    for vn in vlist {
                        if !queue.contains(&vn) {
                            queue.push(vn);
                        }
                    }

                    tx_ok = true;
                    let mut hops = 0usize;
                    while let Some(vn) = queue.pop() {
                        let (ok_clean, vs, vv) = route_net_clean(&mut idx, vn, gnd_net);
                        tx_added_segs.extend(vs);
                        tx_added_vias.extend(vv);
                        if ok_clean {
                            protected.insert(vn);
                            continue;
                        }
                        hops += 1;
                        let max_hops = if round == 1 { 12 } else { 18 };
                        if hops > max_hops {
                            fail_reason = format!("max_hops on {}", net_names[&vn]);
                            failed_vn = Some(vn);
                            tx_ok = false;
                            break;
                        }
                        // Allow this victim one surgical nudge of non-protected segments
                        let vislands = compute_islands(&idx, vn);
                        if vislands.len() <= 1 {
                            protected.insert(vn);
                            continue;
                        }
                        let mut bp = (0usize, 1usize);
                        let mut bd = f64::MAX;
                        for a in 0..vislands.len() {
                            for b in (a + 1)..vislands.len() {
                                for &pa in &vislands[a].0 {
                                    for &pb in &vislands[b].0 {
                                        let d = (idx.pads[pa].x - idx.pads[pb].x).hypot(idx.pads[pa].y - idx.pads[pb].y);
                                        if d < bd {
                                            bd = d;
                                            bp = (a, b);
                                        }
                                    }
                                }
                            }
                        }
                        let spts = gather_pts(&idx, &vislands[bp.0]);
                        let tpts = gather_pts(&idx, &vislands[bp.1]);
                        let Some((vs2, vv2, cs2, cv2)) =
                            route_pair(&idx, vn, &spts, &tpts, 0.091, 0.092, true, gnd_net, &protected, cpen)
                        else {
                            fail_reason = format!("no_path on {} (prot={})", net_names[&vn], protected.len());
                            failed_vn = Some(vn);
                            tx_ok = false;
                            break;
                        };
                        let Some((ds2, dv2, vl2)) = collect_victims(&idx, &cs2, &cv2, &protected, gnd_net) else {
                            fail_reason = format!("prot_block on {}", net_names[&vn]);
                            failed_vn = Some(vn);
                            tx_ok = false;
                            break;
                        };
                        for &si in &ds2 {
                            idx.segs[si].alive = false;
                            tx_deleted_segs.push(si);
                        }
                        for &vi in &dv2 {
                            idx.vias[vi].alive = false;
                            tx_deleted_vias.push(vi);
                        }
                        for s in vs2 {
                            tx_added_segs.push(idx.add_seg(s));
                        }
                        for v in vv2 {
                            tx_added_vias.push(idx.add_via(v));
                        }
                        if compute_islands(&idx, vn).len() > 1 {
                            queue.push(vn);
                        } else {
                            protected.insert(vn);
                        }
                        for nv in vl2 {
                            if !queue.contains(&nv) && !protected.contains(&nv) {
                                queue.push(nv);
                            }
                        }
                    }
                }

                    if tx_ok {
                        println!(
                            "  [CASCADE OK] {:16} (attempt {}, touched {} nets, nudged {} segs)",
                            net_names[&net],
                            _attempt + 1,
                            protected.len(),
                            tx_deleted_segs.len()
                        );
                        progress += 1;
                        solved_island = true;
                        break;
                    } else {
                        for si in tx_added_segs {
                            idx.segs[si].alive = false;
                        }
                        for vi in tx_added_vias {
                            idx.vias[vi].alive = false;
                        }
                        for si in tx_deleted_segs {
                            idx.segs[si].alive = true;
                        }
                        for vi in tx_deleted_vias {
                            idx.vias[vi].alive = true;
                        }
                        println!(
                            "  [CASCADE ROLLBACK] {:16} (attempt {}, {})",
                            net_names[&net],
                            _attempt + 1,
                            fail_reason
                        );
                        if let Some(fvn) = failed_vn {
                            avoid_nets.insert(fvn);
                        } else {
                            break;
                        }
                    }
                }
                if !solved_island {
                    break;
                }
            }
        }
        if progress == 0 && round >= 3 {
            break;
        }
    }

    } // end if !post_only
    // Final count of remaining disconnected non-GND nets
    let mut final_unrouted = 0usize;
    for &net in &nets_to_check {
        let islands = compute_islands(&idx, net);
        if islands.len() > 1 {
            print!("  [REMAINING] {:16} ({} islands):", net_names[&net], islands.len());
            for (ii, isl) in islands.iter().enumerate() {
                if let Some(&pid) = isl.0.first() {
                    let p = &idx.pads[pid];
                    print!(" isl{}({:.2},{:.2},L{:?})", ii, p.x, p.y, p.layers);
                }
            }
            println!();
            final_unrouted += islands.len() - 1;
        }
    }
    println!("Final remaining non-GND ratsnest links: {}", final_unrouted);

    // =========================================================================
    // Rev B Post-Route Engineering Passes (all strictly DRC-checked):
    //   1. Widen gate-drive traces (CHG_HIDRV1/2, CHG_LODRV1/2, AFE_CHG, AFE_DSG)
    //      up to 0.25 mm wherever >= 0.130 mm clear of all other-net copper.
    //   2. Stitch thermal & high-current power via farms (0.20 mm drill / 0.40 mm pad)
    //      under U5 EP, U3 EP, U1 EP, and across B_NEG / B_PROT / FET_MID / VBAT_OUT /
    //      CHG_SW1 / CHG_SW2 pours.
    //   3. Add F.Cu GND guard ring + stitched GND vias around 12 MHz crystal Y1.
    //   4. Emit F.Mask solder-mask relief bars over high-current F.Cu busbars.
    // =========================================================================

    let gate_nets: HashSet<usize> = [
        "CHG_HIDRV1",
        "CHG_HIDRV2",
        "CHG_LODRV1",
        "CHG_LODRV2",
        "AFE_CHG",
        "AFE_DSG",
    ]
    .iter()
    .filter_map(|n| name_to_net.get(*n).copied())
    .collect();

    let seg_clear_at_width = |idx: &SpatialIndex, si: usize, test_w: f64, min_clr: f64| -> bool {
        let s = &idx.segs[si];
        let half = test_w * 0.5;
        // Check against other-net segments on same layer
        for (oi, os) in idx.segs.iter().enumerate() {
            if oi == si || !os.alive || os.layer != s.layer || os.net == s.net {
                continue;
            }
            let d = seg_seg_dist(s.x1, s.y1, s.x2, s.y2, os.x1, os.y1, os.x2, os.y2);
            if d - half - os.width * 0.5 < min_clr {
                return false;
            }
        }
        // Check against other-net pads on same layer
        for p in &idx.pads {
            if p.net == s.net || !p.layers[s.layer] {
                continue;
            }
            let d = pt_seg_dist(p.x, p.y, s.x1, s.y1, s.x2, s.y2);
            let pr = p.hx.max(p.hy);
            if d - half - pr < min_clr {
                return false;
            }
        }
        // Check against other-net vias
        for v in &idx.vias {
            if !v.alive || v.net == s.net {
                continue;
            }
            let d = pt_seg_dist(v.x, v.y, s.x1, s.y1, s.x2, s.y2);
            if d - half - v.size * 0.5 < min_clr {
                return false;
            }
        }
        true
    };

    let mut widened_gate_segs = 0usize;
    for si in 0..idx.segs.len() {
        if !idx.segs[si].alive || !gate_nets.contains(&idx.segs[si].net) {
            continue;
        }
        for &target_w in &[0.25_f64, 0.20, 0.16] {
            if target_w <= idx.segs[si].width + 1e-4 {
                break;
            }
            if seg_clear_at_width(&idx, si, target_w, 0.130) {
                idx.segs[si].width = target_w;
                widened_gate_segs += 1;
                break;
            }
        }
    }
    println!("Rev B gate-drive widening: {} segments widened up to 0.25 mm", widened_gate_segs);

    // Helper: check if a stitched via (size=0.40, drill=0.20) at (vx, vy) on `net` is strictly DRC-clear
    let can_place_stitch_via = |idx: &SpatialIndex, vx: f64, vy: f64, net: usize, size: f64| -> bool {
        let vr = size * 0.5;
        let clr = 0.150;
        if vx < 0.8 || vx > 65.2 || vy < 0.8 || vy > 19.2 {
            return false;
        }
        for p in &idx.pads {
            if p.net == net {
                continue;
            }
            let dx = (vx - p.x).abs() - p.hx;
            let dy = (vy - p.y).abs() - p.hy;
            let d = dx.max(0.0).hypot(dy.max(0.0));
            if d < vr + clr {
                return false;
            }
        }
        for v in &idx.vias {
            if !v.alive {
                continue;
            }
            let d = (vx - v.x).hypot(vy - v.y);
            if v.net == net {
                if d < 0.65 {
                    return false;
                }
            } else if d < vr + v.size * 0.5 + clr {
                return false;
            }
        }
        for s in &idx.segs {
            if !s.alive || s.net == net {
                continue;
            }
            let d = pt_seg_dist(vx, vy, s.x1, s.y1, s.x2, s.y2);
            if d < vr + s.width * 0.5 + clr {
                return false;
            }
        }
        true
    };

    // Thermal & power via farm regions: (net_name, x0, y0, x1, y1, pitch)
    let via_farms: &[(&str, f64, f64, f64, f64, f64)] = &[
        // Exposed thermal pads (U5 BQ25713 EP, U3 RP2350A EP)
        ("GND",      45.7, 15.4, 47.9, 17.6, 0.90),
        ("GND",      33.9,  4.3, 36.1,  6.5, 0.90),
        // High-current power pours & FET drain/source busbars
        ("B_NEG",     1.6,  1.6, 12.0, 12.8, 1.40),
        ("B_PROT",   17.2, 14.2, 24.8, 18.6, 1.30),
        ("FET_MID",  26.2, 14.2, 32.8, 18.6, 1.30),
        ("VBAT_OUT", 34.2, 14.2, 40.8, 18.6, 1.30),
        ("VBAT_OUT", 57.2, 11.2, 64.6, 18.6, 1.40),
        ("CHG_SW1",  44.2,  1.6, 49.4, 12.6, 1.40),
        ("CHG_SW2",  51.4,  1.6, 57.8, 12.6, 1.40),
    ];
    let mut stitched_vias = 0usize;
    for &(net_name, x0, y0, x1, y1, pitch) in via_farms {
        if let Some(&net_id) = name_to_net.get(net_name) {
            let mut y = y0;
            while y <= y1 + 1e-6 {
                let mut x = x0;
                while x <= x1 + 1e-6 {
                    if can_place_stitch_via(&idx, x, y, net_id, 0.40) {
                        idx.add_via(Via {
                            x,
                            y,
                            size: 0.40,
                            drill: 0.20,
                            net: net_id,
                            alive: true,
                        });
                        stitched_vias += 1;
                    }
                    x += pitch;
                }
                y += pitch;
            }
        }
    }

    // Crystal Y1 (42.0, 3.2) F.Cu GND guard ring + stitched GND vias
    let mut guard_segs = 0usize;
    let mut guard_vias = 0usize;
    if let Some(&gnd_id) = name_to_net.get("GND") {
        let ring_pts = [
            (39.85, 1.45),
            (44.15, 1.45),
            (44.15, 4.95),
            (39.85, 4.95),
        ];
        for &(gx, gy) in &ring_pts {
            if can_place_stitch_via(&idx, gx, gy, gnd_id, 0.40) {
                idx.add_via(Via {
                    x: gx,
                    y: gy,
                    size: 0.40,
                    drill: 0.20,
                    net: gnd_id,
                    alive: true,
                });
                guard_vias += 1;
            }
        }
        for e in 0..4 {
            let (ax, ay) = ring_pts[e];
            let (bx, by) = ring_pts[(e + 1) % 4];
            let steps = 8usize;
            for k in 0..steps {
                let t0 = k as f64 / steps as f64;
                let t1 = (k + 1) as f64 / steps as f64;
                let sx1 = ax + (bx - ax) * t0;
                let sy1 = ay + (by - ay) * t0;
                let sx2 = ax + (bx - ax) * t1;
                let sy2 = ay + (by - ay) * t1;
                let cand = Seg {
                    x1: sx1,
                    y1: sy1,
                    x2: sx2,
                    y2: sy2,
                    width: 0.15,
                    layer: 0, // F.Cu
                    net: gnd_id,
                    alive: true,
                };
                let mut ok = true;
                for os in &idx.segs {
                    if !os.alive || os.layer != 0 || os.net == gnd_id {
                        continue;
                    }
                    if seg_seg_dist(sx1, sy1, sx2, sy2, os.x1, os.y1, os.x2, os.y2) - 0.075 - os.width * 0.5 < 0.150 {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    for p in &idx.pads {
                        if p.net == gnd_id || !p.layers[0] {
                            continue;
                        }
                        if pt_seg_dist(p.x, p.y, sx1, sy1, sx2, sy2) - 0.075 - p.hx.max(p.hy) < 0.150 {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    for v in &idx.vias {
                        if !v.alive || v.net == gnd_id {
                            continue;
                        }
                        if pt_seg_dist(v.x, v.y, sx1, sy1, sx2, sy2) - 0.075 - v.size * 0.5 < 0.150 {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    idx.add_seg(cand);
                    guard_segs += 1;
                }
            }
        }
    }
    println!(
        "Rev B stitching & shielding: +{} thermal/power vias, Y1 GND guard ring (+{} segs, +{} vias)",
        stitched_vias, guard_segs, guard_vias
    );

    // Rewrite kicad_pcb: strip old top-level (segment ...) and (via ...) blocks (single or multi-line),
    // and write all alive segments, alive vias, and high-current F.Cu/B.Cu zones!
    let mut out = String::with_capacity(raw.len() + 65536);
    let mut depth: i32 = 0;
    let mut skipping = false;
    for line in raw.lines() {
        let t = line.trim_start();
        if !skipping && depth == 1 && (t.starts_with("(segment") || t.starts_with("(via")) {
            skipping = true;
        }
        let mut in_str = false;
        let mut prev_esc = false;
        for ch in line.chars() {
            if in_str {
                if ch == '"' && !prev_esc {
                    in_str = false;
                }
                prev_esc = ch == '\\' && !prev_esc;
            } else {
                match ch {
                    '"' => {
                        in_str = true;
                        prev_esc = false;
                    }
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
            }
        }
        if skipping {
            if depth <= 1 {
                skipping = false;
            }
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }

    let mut additions = String::new();
    let mut uuid_seq = 0x9000_0000u32;
    let mut next_uuid = || {
        uuid_seq += 1;
        format!("00000000-0000-0000-0000-0000{:08x}", uuid_seq)
    };

    let mut alive_segs = 0usize;
    for s in &idx.segs {
        if !s.alive {
            continue;
        }
        alive_segs += 1;
        additions.push_str(&format!(
            "\t(segment (start {:.4} {:.4}) (end {:.4} {:.4}) (width {:.4}) (layer \"{}\") (net {}) (uuid \"{}\"))\n",
            s.x1, s.y1, s.x2, s.y2, s.width, LAYER_NAMES[s.layer], s.net, next_uuid()
        ));
    }
    let mut alive_vias = 0usize;
    for v in &idx.vias {
        if !v.alive {
            continue;
        }
        alive_vias += 1;
        additions.push_str(&format!(
            "\t(via (at {:.4} {:.4}) (size {:.4}) (drill {:.4}) (layers \"F.Cu\" \"B.Cu\") (net {}) (uuid \"{}\"))\n",
            v.x, v.y, v.size, v.drill, v.net, next_uuid()
        ));
    }

    // High-current outer-layer copper pours (F.Cu & B.Cu)
    let pours: &[(&str, &str, f64, f64, f64, f64)] = &[
        // F.Cu high-current discharge bus (10 A) & charger output (4 A)
        ("B_NEG",    "F.Cu",  1.0,  1.0, 12.5, 13.5),
        ("B_FUSED",  "F.Cu",  6.5, 14.0, 16.5, 19.2),
        ("B_PROT",   "F.Cu", 16.6, 13.5, 25.4, 19.2),
        ("FET_MID",  "F.Cu", 25.6, 13.5, 33.4, 19.2),
        ("VBAT_OUT", "F.Cu", 33.6, 13.5, 41.5, 19.2),
        ("VBAT_OUT", "F.Cu", 56.5, 10.5, 65.2, 19.2),
        ("CHG_VSYS", "F.Cu", 50.5,  8.0, 58.5, 14.2),
        // B.Cu high-current buck-boost switch nodes (4 A) & B_NEG return (10 A)
        ("CHG_SW1",  "B.Cu", 43.5,  1.0, 50.0, 13.2),
        ("CHG_SW2",  "B.Cu", 50.8,  1.0, 58.5, 13.2),
        ("B_NEG",    "B.Cu",  1.0,  1.0, 12.5, 13.5),
    ];

    for &(net_name, layer, x0, y0, x1, y1) in pours {
        if let Some(&net_id) = name_to_net.get(net_name) {
            additions.push_str(&format!(
                "\t(zone\n\
                 \t\t(net {})\n\
                 \t\t(net_name \"{}\")\n\
                 \t\t(layer \"{}\")\n\
                 \t\t(uuid \"{}\")\n\
                 \t\t(hatch edge 0.5)\n\
                 \t\t(connect_pads yes (clearance 0.15))\n\
                 \t\t(min_thickness 0.15)\n\
                 \t\t(filled_areas_thickness no)\n\
                 \t\t(fill yes (thermal_gap 0.25) (thermal_bridge_width 0.40))\n\
                 \t\t(polygon (pts (xy {:.2} {:.2}) (xy {:.2} {:.2}) (xy {:.2} {:.2}) (xy {:.2} {:.2})))\n\
                 \t)\n",
                net_id, net_name, layer, next_uuid(), x0, y0, x1, y0, x1, y1, x0, y1
            ));
        }
    }

    // F.Mask solder-mask relief bars over high-current 2 oz F.Cu busbars
    // (exposes copper for optional reflowed 0.5 mm copper busbar or heavy solder fillet)
    let mask_reliefs: &[(&str, f64, f64, f64, f64)] = &[
        ("B_NEG",    1.8,  6.2,  4.4,  9.2),
        ("B_PROT",  18.8, 17.8, 22.0, 18.9),
        ("FET_MID", 26.2, 17.8, 30.2, 18.9),
        ("VBAT_OUT",34.8, 17.8, 38.0, 18.9),
    ];
    for &(_label, x0, y0, x1, y1) in mask_reliefs {
        additions.push_str(&format!(
            "\t(gr_poly\n\
             \t\t(pts (xy {:.2} {:.2}) (xy {:.2} {:.2}) (xy {:.2} {:.2}) (xy {:.2} {:.2}))\n\
             \t\t(stroke (width 0.05) (type solid))\n\
             \t\t(fill solid)\n\
             \t\t(layer \"F.Mask\")\n\
             \t\t(uuid \"{}\")\n\
             \t)\n",
            x0, y0, x1, y0, x1, y1, x0, y1, next_uuid()
        ));
    }

    let last_paren = out.rfind(')').expect("closing paren");
    let mut final_out = String::with_capacity(out.len() + additions.len() + 4);
    final_out.push_str(&out[..last_paren]);
    final_out.push_str(&additions);
    final_out.push_str(&out[last_paren..]);
    fs::write(out_path, final_out).expect("write updated kicad_pcb");
    println!(
        "Wrote {} ({} alive segs, {} alive vias, {} power pours, {} F.Mask relief bars)",
        out_path,
        alive_segs,
        alive_vias,
        pours.len(),
        mask_reliefs.len()
    );
}
