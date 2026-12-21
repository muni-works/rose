use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs;

const BOARD_W: f64 = 66.0;
const BOARD_H: f64 = 20.0;
const GRID_MM: f64 = 0.05;
const GX: usize = 1321;
const GY: usize = 401;
const NLAYERS: usize = 4; // 0=F.Cu, 1=In1.Cu, 2=In2.Cu, 3=B.Cu
const LAYER_NAMES: [&str; 4] = ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"];

#[derive(Clone, Debug)]
enum Sexp {
    Atom(String),
    List(Vec<Sexp>),
}

impl Sexp {
    fn as_atom(&self) -> Option<&str> {
        match self {
            Sexp::Atom(s) => Some(s),
            _ => None,
        }
    }
    fn as_list(&self) -> Option<&[Sexp]> {
        match self {
            Sexp::List(v) => Some(v),
            _ => None,
        }
    }
    fn tag(&self) -> Option<&str> {
        self.as_list()?.first()?.as_atom()
    }
    fn find(&self, name: &str) -> Option<&[Sexp]> {
        for item in self.as_list()? {
            if item.tag() == Some(name) {
                return item.as_list();
            }
        }
        None
    }
}

fn parse_sexp(input: &str) -> Sexp {
    let bytes = input.as_bytes();
    let mut i = 0;
    let n = bytes.len();
    fn skip_ws(bytes: &[u8], i: &mut usize) {
        while *i < bytes.len() && bytes[*i].is_ascii_whitespace() {
            *i += 1;
        }
    }
    fn parse_one(bytes: &[u8], i: &mut usize) -> Sexp {
        skip_ws(bytes, i);
        if *i >= bytes.len() {
            return Sexp::Atom(String::new());
        }
        if bytes[*i] == b'(' {
            *i += 1;
            let mut list = Vec::new();
            loop {
                skip_ws(bytes, i);
                if *i >= bytes.len() || bytes[*i] == b')' {
                    if *i < bytes.len() {
                        *i += 1;
                    }
                    break;
                }
                list.push(parse_one(bytes, i));
            }
            Sexp::List(list)
        } else if bytes[*i] == b'"' {
            *i += 1;
            let mut s = String::new();
            while *i < bytes.len() && bytes[*i] != b'"' {
                if bytes[*i] == b'\\' && *i + 1 < bytes.len() {
                    *i += 1;
                }
                s.push(bytes[*i] as char);
                *i += 1;
            }
            if *i < bytes.len() {
                *i += 1;
            }
            Sexp::Atom(s)
        } else {
            let start = *i;
            while *i < bytes.len() && !bytes[*i].is_ascii_whitespace() && bytes[*i] != b'(' && bytes[*i] != b')' {
                *i += 1;
            }
            Sexp::Atom(String::from_utf8_lossy(&bytes[start..*i]).into_owned())
        }
    }
    let _ = n;
    parse_one(bytes, &mut i)
}

fn f64_at(list: &[Sexp], idx: usize) -> f64 {
    list.get(idx).and_then(|e| e.as_atom()).and_then(|s| s.parse().ok()).unwrap_or(0.0)
}
fn usize_at(list: &[Sexp], idx: usize) -> usize {
    list.get(idx).and_then(|e| e.as_atom()).and_then(|s| s.parse().ok()).unwrap_or(0)
}

#[derive(Clone)]
struct Pad {
    x: f64,
    y: f64,
    hx: f64,
    hy: f64,
    net: usize,
    layers: [bool; 4],
    drill: f64,
}

#[derive(Clone)]
struct Seg {
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    width: f64,
    layer: usize,
    net: usize,
}

#[derive(Clone)]
struct Via {
    x: f64,
    y: f64,
    size: f64,
    drill: f64,
    net: usize,
}

fn dist_pt_seg_sq(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len2 = dx * dx + dy * dy;
    if len2 < 1e-12 {
        return (px - x1).powi(2) + (py - y1).powi(2);
    }
    let t = (((px - x1) * dx + (py - y1) * dy) / len2).clamp(0.0, 1.0);
    let qx = x1 + t * dx;
    let qy = y1 + t * dy;
    (px - qx).powi(2) + (py - qy).powi(2)
}

fn dist_pt_rect(px: f64, py: f64, rx: f64, ry: f64, hx: f64, hy: f64) -> f64 {
    let dx = (px - rx).abs() - hx;
    let dy = (py - ry).abs() - hy;
    dx.max(0.0).hypot(dy.max(0.0))
}

fn encode(l: usize, gx: usize, gy: usize) -> u32 {
    ((l * GY + gy) * GX + gx) as u32
}
fn decode(n: u32) -> (usize, usize, usize) {
    let n = n as usize;
    let gx = n % GX;
    let rem = n / GX;
    let gy = rem % GY;
    let l = rem / GY;
    (l, gx, gy)
}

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

struct Board {
    pads: Vec<Pad>,
    segs: Vec<Seg>,
    vias: Vec<Via>,
}

impl Board {
    fn point_ok(&self, x: f64, y: f64, l: usize, net: usize, half_w: f64, clr: f64) -> bool {
        let edge_clr = 0.25;
        if x < edge_clr + half_w || x > BOARD_W - edge_clr - half_w || y < edge_clr + half_w || y > BOARD_H - edge_clr - half_w {
            return false;
        }
        // Check pads
        for p in &self.pads {
            if p.net == net {
                continue;
            }
            if p.layers[l] {
                if dist_pt_rect(x, y, p.x, p.y, p.hx, p.hy) < half_w + clr {
                    return false;
                }
            }
            if p.drill > 0.0 {
                let d = (x - p.x).hypot(y - p.y);
                if d < p.drill * 0.5 + half_w + 0.095 {
                    return false;
                }
            }
        }
        // Check segs on same layer
        for s in &self.segs {
            if s.net == net || s.layer != l {
                continue;
            }
            let min_d = half_w + s.width * 0.5 + clr;
            if dist_pt_seg_sq(x, y, s.x1, s.y1, s.x2, s.y2) < min_d * min_d {
                return false;
            }
        }
        // Check vias (all layers)
        for v in &self.vias {
            if v.net == net {
                continue;
            }
            let d = (x - v.x).hypot(y - v.y);
            let min_d = (half_w + v.size * 0.5 + clr).max(half_w + v.drill * 0.5 + 0.095);
            if d < min_d {
                return false;
            }
        }
        true
    }

    fn via_ok(&self, x: f64, y: f64, net: usize, via_d: f64, via_drill: f64, clr: f64) -> bool {
        let vr = via_d * 0.5;
        let hr = via_drill * 0.5;
        let edge_clr = 0.25;
        if x < edge_clr + vr || x > BOARD_W - edge_clr - vr || y < edge_clr + vr || y > BOARD_H - edge_clr - vr {
            return false;
        }
        for p in &self.pads {
            if p.net == net {
                continue;
            }
            if dist_pt_rect(x, y, p.x, p.y, p.hx, p.hy) < vr + clr {
                return false;
            }
            if p.drill > 0.0 && (x - p.x).hypot(y - p.y) < hr + p.drill * 0.5 + 0.155 {
                return false;
            }
        }
        for s in &self.segs {
            if s.net == net {
                continue;
            }
            let min_d = (vr + s.width * 0.5 + clr).max(hr + s.width * 0.5 + 0.095);
            if dist_pt_seg_sq(x, y, s.x1, s.y1, s.x2, s.y2) < min_d * min_d {
                return false;
            }
        }
        for v in &self.vias {
            if v.net == net {
                continue;
            }
            let d = (x - v.x).hypot(y - v.y);
            let min_d = (vr + v.size * 0.5 + clr).max(hr + v.drill * 0.5 + 0.155);
            if d < min_d {
                return false;
            }
        }
        true
    }
}

fn dist_seg_rect(s: &Seg, p: &Pad) -> f64 {
    let mut best = f64::MAX;
    for k in 0..=8 {
        let t = k as f64 / 8.0;
        let x = s.x1 + (s.x2 - s.x1) * t;
        let y = s.y1 + (s.y2 - s.y1) * t;
        best = best.min(dist_pt_rect(x, y, p.x, p.y, p.hx, p.hy));
    }
    best
}

fn route_4layer(
    board: &Board,
    net: usize,
    sources: &[(usize, f64, f64)],
    targets: &[(usize, f64, f64)],
    trace_w: f64,
    clr: f64,
    avoid_pads: &[(f64, f64)],
) -> Result<(Vec<Seg>, Vec<Via>), (f64, f64, f64, f64)> {
    let half_w = trace_w * 0.5;
    let via_d = 0.40;
    let via_drill = 0.20;
    let vr = via_d * 0.5;
    let hr = via_drill * 0.5;

    // Pre-rasterize obstacle masks for O(1) A* neighbor & via lookups
    let plane = GX * GY;
    let mut blk_pt = vec![0u8; NLAYERS * plane];
    let mut blk_via = vec![0u8; plane];
    let edge_pt = 0.25 + half_w;
    let edge_via = 0.25 + vr;
    let gx_min_p = (edge_pt / GRID_MM).ceil() as usize;
    let gx_max_p = ((BOARD_W - edge_pt) / GRID_MM).floor() as usize;
    let gy_min_p = (edge_pt / GRID_MM).ceil() as usize;
    let gy_max_p = ((BOARD_H - edge_pt) / GRID_MM).floor() as usize;
    let gx_min_v = (edge_via / GRID_MM).ceil() as usize;
    let gx_max_v = ((BOARD_W - edge_via) / GRID_MM).floor() as usize;
    let gy_min_v = (edge_via / GRID_MM).ceil() as usize;
    let gy_max_v = ((BOARD_H - edge_via) / GRID_MM).floor() as usize;

    for gy in 0..GY {
        for gx in 0..GX {
            let p_oob = gx < gx_min_p || gx > gx_max_p || gy < gy_min_p || gy > gy_max_p;
            let v_oob = gx < gx_min_v || gx > gx_max_v || gy < gy_min_v || gy > gy_max_v;
            if p_oob {
                for l in 0..NLAYERS { blk_pt[l * plane + gy * GX + gx] = 1; }
            }
            if v_oob { blk_via[gy * GX + gx] = 1; }
        }
    }
    let mark_box = |x0: f64, x1: f64, y0: f64, y1: f64| -> (usize, usize, usize, usize) {
        let ix0 = (x0 / GRID_MM).floor().max(0.0) as usize;
        let ix1 = ((x1 / GRID_MM).ceil() as usize).min(GX - 1);
        let iy0 = (y0 / GRID_MM).floor().max(0.0) as usize;
        let iy1 = ((y1 / GRID_MM).ceil() as usize).min(GY - 1);
        (ix0, ix1, iy0, iy1)
    };
    for p in &board.pads {
        if p.net == net { continue; }
        let m_pt = half_w + clr;
        let m_h = if p.drill > 0.0 { p.drill * 0.5 + half_w + 0.095 } else { 0.0 };
        let m_v = vr + clr;
        let m_vh = if p.drill > 0.0 { hr + p.drill * 0.5 + 0.155 } else { 0.0 };
        let rmax = (p.hx.max(p.hy) + m_v).max(m_vh).max(m_h);
        let (ix0, ix1, iy0, iy1) = mark_box(p.x - rmax, p.x + rmax, p.y - rmax, p.y + rmax);
        for gy in iy0..=iy1 {
            let wy = gy as f64 * GRID_MM;
            for gx in ix0..=ix1 {
                let wx = gx as f64 * GRID_MM;
                let dr = dist_pt_rect(wx, wy, p.x, p.y, p.hx, p.hy);
                let dc = if p.drill > 0.0 { (wx - p.x).hypot(wy - p.y) } else { f64::MAX };
                if dr < m_pt {
                    for l in 0..NLAYERS {
                        if p.layers[l] { blk_pt[l * plane + gy * GX + gx] = 1; }
                    }
                }
                if dc < m_h {
                    for l in 0..NLAYERS { blk_pt[l * plane + gy * GX + gx] = 1; }
                }
                if dr < m_v || dc < m_vh {
                    blk_via[gy * GX + gx] = 1;
                }
            }
        }
    }
    for s in &board.segs {
        if s.net == net { continue; }
        let m_pt = half_w + s.width * 0.5 + clr;
        let m_v = (vr + s.width * 0.5 + clr).max(hr + s.width * 0.5 + 0.095);
        let m_pt2 = m_pt * m_pt;
        let m_v2 = m_v * m_v;
        let rmax = m_pt.max(m_v);
        let (ix0, ix1, iy0, iy1) = mark_box(
            s.x1.min(s.x2) - rmax, s.x1.max(s.x2) + rmax,
            s.y1.min(s.y2) - rmax, s.y1.max(s.y2) + rmax,
        );
        for gy in iy0..=iy1 {
            let wy = gy as f64 * GRID_MM;
            for gx in ix0..=ix1 {
                let wx = gx as f64 * GRID_MM;
                let d2 = dist_pt_seg_sq(wx, wy, s.x1, s.y1, s.x2, s.y2);
                if d2 < m_pt2 { blk_pt[s.layer * plane + gy * GX + gx] = 1; }
                if d2 < m_v2 { blk_via[gy * GX + gx] = 1; }
            }
        }
    }
    for v in &board.vias {
        if v.net == net { continue; }
        let m_pt = (half_w + v.size * 0.5 + clr).max(half_w + v.drill * 0.5 + 0.095);
        let m_v = (vr + v.size * 0.5 + clr).max(hr + v.drill * 0.5 + 0.155);
        let rmax = m_pt.max(m_v);
        let (ix0, ix1, iy0, iy1) = mark_box(v.x - rmax, v.x + rmax, v.y - rmax, v.y + rmax);
        for gy in iy0..=iy1 {
            let wy = gy as f64 * GRID_MM;
            for gx in ix0..=ix1 {
                let wx = gx as f64 * GRID_MM;
                let d = (wx - v.x).hypot(wy - v.y);
                if d < m_pt {
                    for l in 0..NLAYERS { blk_pt[l * plane + gy * GX + gx] = 1; }
                }
                if d < m_v { blk_via[gy * GX + gx] = 1; }
            }
        }
    }
    // Same-net vias allow free layer transition
    for v in &board.vias {
        if v.net != net { continue; }
        let gx = (v.x / GRID_MM).round() as usize;
        let gy = (v.y / GRID_MM).round() as usize;
        if gx < GX && gy < GY { blk_via[gy * GX + gx] = 0; }
    }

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
                if (wx - sx).hypot(wy - sy) <= 0.16 && board.point_ok(wx, wy, l, net, half_w, clr) {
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
                if (wx - tx).hypot(wy - ty) <= 0.16 && board.point_ok(wx, wy, l, net, half_w, clr) {
                    tgt_set.insert(encode(l, nx as usize, ny as usize), (tx, ty, l));
                }
            }
        }
    }

    if src_nodes.is_empty() || tgt_set.is_empty() {
        println!("  empty endpoints: src={} tgt={}", src_nodes.len(), tgt_set.len());
        return Err((0.0, 0.0, 0.0, 0.0));
    }

    let tgt_pts: Vec<(usize, usize)> = tgt_set.keys().map(|&n| {
        let (_, x, y) = decode(n);
        (x, y)
    }).collect();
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

    let total = NLAYERS * GX * GY;
    let mut g_score = vec![u32::MAX; total];
    let mut parent = vec![u32::MAX; total];
    let mut heap = BinaryHeap::new();
    let mut src_anchor: HashMap<u32, (f64, f64, usize)> = HashMap::new();

    for &(node, sx, sy, l) in &src_nodes {
        let (_, gx, gy) = decode(node);
        if g_score[node as usize] == u32::MAX {
            g_score[node as usize] = 0;
            src_anchor.insert(node, (sx, sy, l));
            heap.push(State { f: heuristic(gx, gy), g: 0, node });
        }
    }

    const DIRS: [(isize, isize, u32); 8] = [
        (1, 0, 10), (-1, 0, 10), (0, 1, 10), (0, -1, 10),
        (1, 1, 14), (1, -1, 14), (-1, 1, 14), (-1, -1, 14),
    ];

    let mut goal: Option<u32> = None;
    let mut exp = 0usize;
    while let Some(State { g, node, .. }) = heap.pop() {
        if g > g_score[node as usize] {
            continue;
        }
        if tgt_set.contains_key(&node) {
            goal = Some(node);
            break;
        }
        exp += 1;
        if exp > 3_000_000 {
            break;
        }
        let (l, gx, gy) = decode(node);
        let wx = gx as f64 * GRID_MM;
        let wy = gy as f64 * GRID_MM;
        let layer_mult = if l == 1 { 18u32 } else { 10u32 };

        for &(dx, dy, sc) in &DIRS {
            let nx = gx as isize + dx;
            let ny = gy as isize + dy;
            if nx < 1 || nx >= (GX - 1) as isize || ny < 1 || ny >= (GY - 1) as isize {
                continue;
            }
            let nnode = encode(l, nx as usize, ny as usize);
            if blk_pt[nnode as usize] != 0 {
                continue;
            }
            let nwx = nx as f64 * GRID_MM;
            let nwy = ny as f64 * GRID_MM;
            if dx != 0 && dy != 0 {
                let c1 = encode(l, nx as usize, gy) as usize;
                let c2 = encode(l, gx, ny as usize) as usize;
                if (blk_pt[c1] != 0 || blk_pt[c2] != 0) && !board.point_ok((wx + nwx) * 0.5, (wy + nwy) * 0.5, l, net, half_w, clr) {
                    continue;
                }
            }
            let mut extra = 0u32;
            if l == 0 && !avoid_pads.is_empty() {
                for &(ax, ay) in avoid_pads {
                    if (nwx - ax).hypot(nwy - ay) < 0.78 {
                        extra = extra.saturating_add(4000);
                    }
                }
            }
            let ng = g.saturating_add((sc * layer_mult) / 10).saturating_add(extra);
            if ng < g_score[nnode as usize] {
                g_score[nnode as usize] = ng;
                parent[nnode as usize] = node;
                heap.push(State { f: ng.saturating_add((heuristic(nx as usize, ny as usize) * 30) / 10), g: ng, node: nnode });
            }
        }

        if blk_via[gy * GX + gx] == 0 {
            for nl in 0..NLAYERS {
                if nl == l {
                    continue;
                }
                let mut vcost = if nl == 1 { 260u32 } else { 100u32 };
                for &(ax, ay) in avoid_pads {
                    if (wx - ax).hypot(wy - ay) < 0.85 {
                        vcost = vcost.saturating_add(4000);
                    }
                }
                let ng = g.saturating_add(vcost);
                let nnode = encode(nl, gx, gy);
                if ng < g_score[nnode as usize] {
                    g_score[nnode as usize] = ng;
                    parent[nnode as usize] = node;
                    heap.push(State { f: ng.saturating_add((heuristic(gx, gy) * 30) / 10), g: ng, node: nnode });
                }
            }
        }
    }

    let gnode = match goal {
        Some(g) => g,
        None => {
            let mut bx = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
            let mut layers_hit = [0usize; 4];
            for (idx, &gs) in g_score.iter().enumerate() {
                if gs < u32::MAX {
                    let (l, gx, gy) = decode(idx as u32);
                    layers_hit[l] += 1;
                    let wx = gx as f64 * GRID_MM;
                    let wy = gy as f64 * GRID_MM;
                    bx.0 = bx.0.min(wx); bx.1 = bx.1.max(wx);
                    bx.2 = bx.2.min(wy); bx.3 = bx.3.max(wy);
                }
            }
            println!("  [dbg] net={} exp={} (src={} tgt={}) box=({:.2}..{:.2},{:.2}..{:.2}) L={:?}", net, exp, src_nodes.len(), tgt_set.len(), bx.0, bx.1, bx.2, bx.3, layers_hit);
            return Err(bx);
        }
    };
    let mut path = Vec::new();
    let mut cur = gnode;
    while cur != u32::MAX {
        path.push(cur);
        cur = parent[cur as usize];
    }
    path.reverse();

    let mut segs = Vec::new();
    let mut vias = Vec::new();

    if let Some(&(ax, ay, al)) = src_anchor.get(&path[0]) {
        let (_, gx, gy) = decode(path[0]);
        let wx = gx as f64 * GRID_MM;
        let wy = gy as f64 * GRID_MM;
        if (wx - ax).hypot(wy - ay) > 1e-4 {
            segs.push(Seg { x1: ax, y1: ay, x2: wx, y2: wy, width: trace_w, layer: al, net });
        }
    }

    let mut run_start = path[0];
    let mut prev_dir: Option<(isize, isize)> = None;
    for i in 1..path.len() {
        let (l1, x1, y1) = decode(path[i - 1]);
        let (l2, x2, y2) = decode(path[i]);
        if l1 != l2 {
            let (sl, sx, sy) = decode(run_start);
            if sx != x1 || sy != y1 {
                segs.push(Seg {
                    x1: sx as f64 * GRID_MM, y1: sy as f64 * GRID_MM,
                    x2: x1 as f64 * GRID_MM, y2: y1 as f64 * GRID_MM,
                    width: trace_w, layer: sl, net,
                });
            }
            let vx = x1 as f64 * GRID_MM;
            let vy = y1 as f64 * GRID_MM;
            if !board.vias.iter().any(|v| v.net == net && (v.x - vx).hypot(v.y - vy) < 0.06) {
                vias.push(Via { x: vx, y: vy, size: via_d, drill: via_drill, net });
            }
            run_start = path[i];
            prev_dir = None;
        } else {
            let dir = (x2 as isize - x1 as isize, y2 as isize - y1 as isize);
            if let Some(pd) = prev_dir {
                if pd != dir {
                    let (sl, sx, sy) = decode(run_start);
                    segs.push(Seg {
                        x1: sx as f64 * GRID_MM, y1: sy as f64 * GRID_MM,
                        x2: x1 as f64 * GRID_MM, y2: y1 as f64 * GRID_MM,
                        width: trace_w, layer: sl, net,
                    });
                    run_start = path[i - 1];
                }
            }
            prev_dir = Some(dir);
        }
    }
    let (sl, sx, sy) = decode(run_start);
    let (_, ex, ey) = decode(*path.last().unwrap());
    if sx != ex || sy != ey {
        segs.push(Seg {
            x1: sx as f64 * GRID_MM, y1: sy as f64 * GRID_MM,
            x2: ex as f64 * GRID_MM, y2: ey as f64 * GRID_MM,
            width: trace_w, layer: sl, net,
        });
    }
    if let Some(&(ax, ay, al)) = tgt_set.get(&gnode) {
        let wx = ex as f64 * GRID_MM;
        let wy = ey as f64 * GRID_MM;
        if (wx - ax).hypot(wy - ay) > 1e-4 {
            segs.push(Seg { x1: wx, y1: wy, x2: ax, y2: ay, width: trace_w, layer: al, net });
        }
    }
    Ok((segs, vias))
}

fn main() {
    let pcb_path = "electronics/hart-bms-lv/hart_bms_lv.kicad_pcb";
    let raw = fs::read_to_string(pcb_path).expect("read pcb");
    let root = parse_sexp(&raw);
    let top = root.as_list().expect("top");

    let mut name_to_net: HashMap<String, usize> = HashMap::new();
    let mut pads = Vec::new();
    let mut segs = Vec::new();
    let mut vias = Vec::new();

    for item in top {
        match item.tag() {
            Some("net") => {
                let l = item.as_list().unwrap();
                let id = usize_at(l, 1);
                let name = l.get(2).and_then(|e| e.as_atom()).unwrap_or("").to_string();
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
                    let pat = match sub.find("at") { Some(v) => v, None => continue };
                    let lx = f64_at(pat, 1);
                    let ly = f64_at(pat, 2);
                    let prot = f64_at(pat, 3);
                    let bx = fx + lx * cos_r - ly * sin_r;
                    let by = fy + lx * sin_r + ly * cos_r;
                    let psize = match sub.find("size") { Some(v) => v, None => continue };
                    let sw = f64_at(psize, 1);
                    let sh = f64_at(psize, 2);
                    let eff_rot = prot.rem_euclid(180.0);
                    let (hx, hy) = if (eff_rot - 90.0).abs() < 45.0 { (sh * 0.5, sw * 0.5) } else { (sw * 0.5, sh * 0.5) };
                    let mut layers = [false; 4];
                    if let Some(ll) = sub.find("layers") {
                        for tok in &ll[1..] {
                            match tok.as_atom() {
                                Some("F.Cu") => layers[0] = true,
                                Some("In1.Cu") => layers[1] = true,
                                Some("In2.Cu") => layers[2] = true,
                                Some("B.Cu") => layers[3] = true,
                                Some("*.Cu") => layers = [true; 4],
                                _ => {}
                            }
                        }
                    }
                    if !layers.iter().any(|&b| b) {
                        continue;
                    }
                    let drill = sub.find("drill").map(|d| f64_at(d, 1)).unwrap_or(0.0);
                    let net = sub.find("net").map(|n| usize_at(n, 1)).unwrap_or(0);
                    pads.push(Pad { x: bx, y: by, hx, hy, net, layers, drill });
                }
            }
            Some("segment") => {
                let st = item.find("start").unwrap();
                let en = item.find("end").unwrap();
                let w = f64_at(item.find("width").unwrap(), 1);
                let lyr = item.find("layer").unwrap()[1].as_atom().unwrap();
                let layer = match lyr {
                    "F.Cu" => 0, "In1.Cu" => 1, "In2.Cu" => 2, "B.Cu" => 3, _ => continue,
                };
                let net = usize_at(item.find("net").unwrap(), 1);
                segs.push(Seg {
                    x1: f64_at(st, 1), y1: f64_at(st, 2),
                    x2: f64_at(en, 1), y2: f64_at(en, 2),
                    width: w, layer, net,
                });
            }
            Some("via") => {
                let at = item.find("at").unwrap();
                let size = f64_at(item.find("size").unwrap(), 1);
                let drill = f64_at(item.find("drill").unwrap(), 1);
                let net = usize_at(item.find("net").unwrap(), 1);
                vias.push(Via { x: f64_at(at, 1), y: f64_at(at, 2), size, drill, net });
            }
            _ => {}
        }
    }

    let mut board = Board { pads, segs, vias };
    let gnd_net = name_to_net["GND"];

    // Step 1: Strip any shorting segments (seg-seg or seg-pad with gap <= 0.0) so we start from 0 seg shorts
    let mut bad_seg_idx: HashSet<usize> = HashSet::new();
    for i in 0..board.segs.len() {
        let a = &board.segs[i];
        for j in (i + 1)..board.segs.len() {
            let b = &board.segs[j];
            if a.layer != b.layer || a.net == b.net { continue; }
            let cross = |o: (f64, f64), p: (f64, f64), q: (f64, f64)| (p.0 - o.0) * (q.1 - o.1) - (p.1 - o.1) * (q.0 - o.0);
            let a1 = (a.x1, a.y1); let a2 = (a.x2, a.y2);
            let b1 = (b.x1, b.y1); let b2 = (b.x2, b.y2);
            let d1 = cross(b1, b2, a1); let d2 = cross(b1, b2, a2);
            let d3 = cross(a1, a2, b1); let d4 = cross(a1, a2, b2);
            let inter = ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0)) && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0));
            let d = if inter { 0.0 } else {
                dist_pt_seg_sq(a.x1, a.y1, b.x1, b.y1, b.x2, b.y2).sqrt()
                    .min(dist_pt_seg_sq(a.x2, a.y2, b.x1, b.y1, b.x2, b.y2).sqrt())
                    .min(dist_pt_seg_sq(b.x1, b.y1, a.x1, a.y1, a.x2, a.y2).sqrt())
                    .min(dist_pt_seg_sq(b.x2, b.y2, a.x1, a.y1, a.x2, a.y2).sqrt())
            };
            if d - (a.width + b.width) * 0.5 < 0.089 {
                if a.net != gnd_net { bad_seg_idx.insert(i); } else { bad_seg_idx.insert(j); }
            }
        }
        if a.net != gnd_net {
            for p in &board.pads {
                if p.net == a.net || !p.layers[a.layer] { continue; }
                if dist_seg_rect(a, p) - a.width * 0.5 < 0.089 {
                    bad_seg_idx.insert(i);
                }
            }
        }
    }
    if !bad_seg_idx.is_empty() {
        println!("Stripped {} shorting/clearance segments before 4-layer finish", bad_seg_idx.len());
        let mut kept = Vec::with_capacity(board.segs.len());
        for (i, s) in board.segs.into_iter().enumerate() {
            if !bad_seg_idx.contains(&i) { kept.push(s); }
        }
        board.segs = kept;
    }

    // Step 1b: Strip any conflicting GND vias (e.g. from vcad blind-pad stitch) that violate clearance
    let mut bad_via_idx: HashSet<usize> = HashSet::new();
    for (vi, v) in board.vias.iter().enumerate() {
        if v.net != gnd_net { continue; }
        let vr = v.size * 0.5;
        let mut bad = false;
        for p in &board.pads {
            if p.net == gnd_net { continue; }
            let dx = (v.x - p.x).abs() - p.hx;
            let dy = (v.y - p.y).abs() - p.hy;
            if dx.max(0.0).hypot(dy.max(0.0)) - vr < 0.090 { bad = true; break; }
        }
        if !bad {
            for s in &board.segs {
                if s.net == gnd_net { continue; }
                if dist_pt_seg_sq(v.x, v.y, s.x1, s.y1, s.x2, s.y2).sqrt() - vr - s.width * 0.5 < 0.090 {
                    bad = true; break;
                }
            }
        }
        if !bad {
            for (vj, v2) in board.vias.iter().enumerate() {
                if vj == vi || v2.net == gnd_net { continue; }
                if (v.x - v2.x).hypot(v.y - v2.y) - vr - v2.size * 0.5 < 0.090 {
                    bad = true; break;
                }
            }
        }
        if bad { bad_via_idx.insert(vi); }
    }
    if !bad_via_idx.is_empty() {
        println!("Stripped {} conflicting GND vias before 4-layer finish", bad_via_idx.len());
        let mut kept = Vec::with_capacity(board.vias.len());
        for (i, v) in board.vias.into_iter().enumerate() {
            if !bad_via_idx.contains(&i) { kept.push(v); }
        }
        board.vias = kept;
    }

    let mk_pts_fn = |p: &Pad| -> Vec<(usize, f64, f64)> {
        let mut v = Vec::new();
        for l in 0..NLAYERS {
            if p.layers[l] {
                v.push((l, p.x, p.y));
                v.push((l, p.x + p.hx, p.y));
                v.push((l, p.x - p.hx, p.y));
                v.push((l, p.x, p.y + p.hy));
                v.push((l, p.x, p.y - p.hy));
            }
        }
        v
    };

    let get_islands = |board: &Board, net: usize| -> Vec<(Vec<Pad>, Vec<(usize, f64, f64)>)> {
        let npads: Vec<usize> = board.pads.iter().enumerate().filter(|(_, p)| p.net == net).map(|(i, _)| i).collect();
        let nsegs: Vec<usize> = board.segs.iter().enumerate().filter(|(_, s)| s.net == net).map(|(i, _)| i).collect();
        let nvias: Vec<usize> = board.vias.iter().enumerate().filter(|(_, v)| v.net == net).map(|(i, _)| i).collect();
        let (np, ns, nv) = (npads.len(), nsegs.len(), nvias.len());
        let mut uf: Vec<usize> = (0..(np + ns + nv)).collect();
        fn find_r(uf: &mut [usize], mut x: usize) -> usize {
            while uf[x] != x { uf[x] = uf[uf[x]]; x = uf[x]; }
            x
        }
        let uni = |uf: &mut [usize], a: usize, b: usize| {
            let ra = find_r(uf, a);
            let rb = find_r(uf, b);
            if ra != rb { uf[ra] = rb; }
        };
        for i in 0..ns {
            let s = &board.segs[nsegs[i]];
            for j in (i + 1)..ns {
                let s2 = &board.segs[nsegs[j]];
                if s.layer == s2.layer && (
                    dist_pt_seg_sq(s.x1, s.y1, s2.x1, s2.y1, s2.x2, s2.y2) < 0.04 * 0.04 ||
                    dist_pt_seg_sq(s.x2, s.y2, s2.x1, s2.y1, s2.x2, s2.y2) < 0.04 * 0.04 ||
                    dist_pt_seg_sq(s2.x1, s2.y1, s.x1, s.y1, s.x2, s.y2) < 0.04 * 0.04 ||
                    dist_pt_seg_sq(s2.x2, s2.y2, s.x1, s.y1, s.x2, s.y2) < 0.04 * 0.04
                ) { uni(&mut uf, np + i, np + j); }
            }
            for p in 0..np {
                let pad = &board.pads[npads[p]];
                if pad.layers[s.layer] && (
                    dist_pt_rect(s.x1, s.y1, pad.x, pad.y, pad.hx, pad.hy) < 0.05 ||
                    dist_pt_rect(s.x2, s.y2, pad.x, pad.y, pad.hx, pad.hy) < 0.05
                ) { uni(&mut uf, p, np + i); }
            }
            for v in 0..nv {
                let via = &board.vias[nvias[v]];
                if dist_pt_seg_sq(via.x, via.y, s.x1, s.y1, s.x2, s.y2) < 0.12 * 0.12 {
                    uni(&mut uf, np + i, np + ns + v);
                }
            }
        }
        for v in 0..nv {
            let via = &board.vias[nvias[v]];
            for p in 0..np {
                let pad = &board.pads[npads[p]];
                if dist_pt_rect(via.x, via.y, pad.x, pad.y, pad.hx, pad.hy) < 0.12 {
                    uni(&mut uf, p, np + ns + v);
                }
            }
        }
        let mut comp_pads: HashMap<usize, Vec<Pad>> = HashMap::new();
        let mut comp_pts: HashMap<usize, Vec<(usize, f64, f64)>> = HashMap::new();
        for p in 0..np {
            let r = find_r(&mut uf, p);
            let pad = &board.pads[npads[p]];
            comp_pads.entry(r).or_default().push(pad.clone());
            comp_pts.entry(r).or_default().extend(mk_pts_fn(pad));
        }
        for i in 0..ns {
            let r = find_r(&mut uf, np + i);
            let s = &board.segs[nsegs[i]];
            comp_pts.entry(r).or_default().push((s.layer, s.x1, s.y1));
            comp_pts.entry(r).or_default().push((s.layer, s.x2, s.y2));
        }
        for v in 0..nv {
            let r = find_r(&mut uf, np + ns + v);
            let via = &board.vias[nvias[v]];
            for l in 0..NLAYERS {
                comp_pts.entry(r).or_default().push((l, via.x, via.y));
            }
        }
        let mut roots: Vec<usize> = comp_pads.keys().copied().collect();
        roots.sort();
        roots.into_iter().map(|r| (comp_pads.remove(&r).unwrap(), comp_pts.remove(&r).unwrap_or_default())).collect()
    };

    // Collect all non-GND nets with >1 island and close them across 2 passes
    let mut all_nets: Vec<(usize, String)> = name_to_net.iter()
        .filter(|(_, &id)| id != 0 && id != gnd_net)
        .map(|(n, &id)| (id, n.clone()))
        .collect();
    all_nets.sort_by(|a, b| a.1.cmp(&b.1));

    for pass in 1..=1 {
        let mut remaining = 0usize;
        for (net, target_name) in &all_nets {
            let net = *net;
            let target_name = target_name.as_str();
            let mk_pts = &mk_pts_fn;
            loop {
                let islands = get_islands(&board, net);
                if islands.len() <= 1 { break; }
                // Pick the closest pair of pads across two distinct islands
                let mut best_pair = (0usize, 1usize, 0usize, 0usize, f64::MAX);
                for i in 0..islands.len() {
                    for j in (i + 1)..islands.len() {
                        for (pi, pa) in islands[i].0.iter().enumerate() {
                            for (pj, pb) in islands[j].0.iter().enumerate() {
                                let d = (pa.x - pb.x).hypot(pa.y - pb.y);
                                if d < best_pair.4 { best_pair = (i, j, pi, pj, d); }
                            }
                        }
                    }
                }
                let (ia, ib, pi, pj, _) = best_pair;
                let (mut src, mut tgt) = (islands[ia].1.clone(), islands[ib].1.clone());
                let (mut pad_a, mut pad_b) = (islands[ia].0[pi].clone(), islands[ib].0[pj].clone());
                if src.len() > tgt.len() {
                    std::mem::swap(&mut src, &mut tgt);
                    std::mem::swap(&mut pad_a, &mut pad_b);
                }
                println!("[Pass {}] Routing {} ({} islands, d={:.2} mm)...", pass, target_name, islands.len(), best_pair.4);
                let mut pocket = match route_4layer(&board, net, &src, &tgt, 0.090, 0.090, &[]) {
                    Ok((rs, rv)) => {
                        let in1_cnt = rs.iter().filter(|s| s.layer == 1).count();
                        println!("[OK DIRECT] {} (+{} segs [{} on In1.Cu], +{} vias)", target_name, rs.len(), in1_cnt, rv.len());
                        board.segs.extend(rs);
                        board.vias.extend(rv);
                        continue;
                    }
                    Err(bx) => bx,
                };
                // Also inspect reverse pocket from tgt -> src so we know if BOTH ends are boxed in!
                let mut rev_pocket: Option<(f64, f64, f64, f64)> = None;
                if let Err(rbx) = route_4layer(&board, net, &tgt, &src, 0.090, 0.090, &[]) {
                    if (rbx.1 - rbx.0) < 8.0 {
                        rev_pocket = Some(rbx);
                    }
                    if (pocket.1 - pocket.0) > 8.0 && (rbx.1 - rbx.0) < (pocket.1 - pocket.0) {
                        pocket = rbx;
                        std::mem::swap(&mut src, &mut tgt);
                        std::mem::swap(&mut pad_a, &mut pad_b);
                        rev_pocket = None;
                    }
                }
                let npads = [&pad_a, &pad_b];
                let (bx0, bx1, by0, by1) = if pocket.0.is_finite() && (pocket.1 - pocket.0) < 8.0 {
                    (pocket.0 - 0.85, pocket.1 + 0.85, pocket.2 - 0.85, pocket.3 + 0.85)
                } else {
                    (pad_a.x.min(pad_b.x) - 1.8, pad_a.x.max(pad_b.x) + 1.8, pad_a.y.min(pad_b.y) - 1.8, pad_a.y.max(pad_b.y) + 1.8)
                };

        // Find all non-GND segments and vias bordering the boxed-in pocket(s)
        let in_pockets = |x0: f64, x1: f64, y0: f64, y1: f64| -> bool {
            let hit1 = x1 >= bx0 && x0 <= bx1 && y1 >= by0 && y0 <= by1;
            let hit2 = if let Some(rp) = rev_pocket {
                x1 >= rp.0 - 0.85 && x0 <= rp.1 + 0.85 && y1 >= rp.2 - 0.85 && y0 <= rp.3 + 0.85
            } else { false };
            hit1 || hit2
        };
        let mut net_score: HashMap<usize, usize> = HashMap::new();
        for s in &board.segs {
            if s.net == net || s.net == gnd_net { continue; }
            let sx0 = s.x1.min(s.x2); let sx1 = s.x1.max(s.x2);
            let sy0 = s.y1.min(s.y2); let sy1 = s.y1.max(s.y2);
            if in_pockets(sx0, sx1, sy0, sy1) {
                *net_score.entry(s.net).or_default() += 2;
            }
        }
        for v in &board.vias {
            if v.net == net || v.net == gnd_net { continue; }
            if in_pockets(v.x, v.x, v.y, v.y) {
                *net_score.entry(v.net).or_default() += 3;
            }
        }
        let mut ranked: Vec<(usize, usize)> = net_score.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        let mut solved = false;
        let victim_nets: Vec<usize> = ranked.into_iter().map(|(n, _)| n).collect();

        let mut subsets: Vec<Vec<usize>> = Vec::new();
        for &v in victim_nets.iter().take(12) {
            subsets.push(vec![v]);
        }
        for i in 0..victim_nets.len().min(8) {
            for j in (i + 1)..victim_nets.len().min(8) {
                subsets.push(vec![victim_nets[i], victim_nets[j]]);
            }
        }
        for i in 0..victim_nets.len().min(5) {
            for j in (i + 1)..victim_nets.len().min(5) {
                for k in (j + 1)..victim_nets.len().min(5) {
                    subsets.push(vec![victim_nets[i], victim_nets[j], victim_nets[k]]);
                }
            }
        }
        subsets.truncate(45);
        // Full-pocket wall-breaker: lift all 4..8 parallel traces blocking a QFN edge at once
        for k in [4usize, 6, 8] {
            if victim_nets.len() >= k {
                subsets.push(victim_nets[..k].to_vec());
            }
        }
        println!("  pocket=({:.2}..{:.2},{:.2}..{:.2}) victims={:?}", bx0, bx1, by0, by1, &victim_nets[..victim_nets.len().min(10)]);

        for &(rip_vias, rip_pad) in &[(false, 0.5_f64), (true, 0.5), (true, 2.8)] {
        if solved { break; }
        for sub in &subsets {
            let orig_segs = board.segs.clone();
            let orig_vias = board.vias.clone();
            let mut ripped: Vec<(usize, Seg)> = Vec::new();
            let mut kept_segs: Vec<Seg> = Vec::new();
            let (rx0, rx1, ry0, ry1) = (bx0 - rip_pad, bx1 + rip_pad, by0 - rip_pad, by1 + rip_pad);
            let in_rip = |x0: f64, x1: f64, y0: f64, y1: f64| -> bool {
                let h1 = x1 >= rx0 && x0 <= rx1 && y1 >= ry0 && y0 <= ry1;
                let h2 = if let Some(rp) = rev_pocket {
                    x1 >= rp.0 - 0.85 - rip_pad && x0 <= rp.1 + 0.85 + rip_pad
                        && y1 >= rp.2 - 0.85 - rip_pad && y0 <= rp.3 + 0.85 + rip_pad
                } else { false };
                h1 || h2
            };
            for (si, s) in board.segs.iter().enumerate() {
                if sub.contains(&s.net) {
                    let sx0 = s.x1.min(s.x2); let sx1 = s.x1.max(s.x2);
                    let sy0 = s.y1.min(s.y2); let sy1 = s.y1.max(s.y2);
                    let d0 = dist_pt_seg_sq(npads[0].x, npads[0].y, s.x1, s.y1, s.x2, s.y2).sqrt();
                    let d1 = dist_pt_seg_sq(npads[1].x, npads[1].y, s.x1, s.y1, s.x2, s.y2).sqrt();
                    if in_rip(sx0, sx1, sy0, sy1) || d0.min(d1) < 1.5 {
                        ripped.push((si, s.clone()));
                        continue;
                    }
                }
                kept_segs.push(s.clone());
            }
            let mut kept_vias: Vec<Via> = Vec::new();
            for v in &board.vias {
                if rip_vias && sub.contains(&v.net) {
                    let d0 = (v.x - npads[0].x).hypot(v.y - npads[0].y);
                    let d1 = (v.x - npads[1].x).hypot(v.y - npads[1].y);
                    if in_rip(v.x, v.x, v.y, v.y) || d0.min(d1) < 1.6 {
                        continue;
                    }
                }
                kept_vias.push(v.clone());
            }
            if ripped.is_empty() && kept_vias.len() == orig_vias.len() {
                continue;
            }
            board.segs = kept_segs;
            board.vias = kept_vias;
            let avoid_pads: Vec<(f64, f64)> = board
                .pads
                .iter()
                .filter(|p| sub.contains(&p.net))
                .map(|p| (p.x, p.y))
                .collect();
            if let Ok((rs, rv)) = route_4layer(&board, net, &src, &tgt, 0.090, 0.090, &avoid_pads) {
                for s in &rs {
                    board.segs.push(s.clone());
                }
                for v in &rv {
                    board.vias.push(v.clone());
                }
                // Re-route every victim net by connecting its connected components (pads+segs+vias)
                let mut all_victims_ok = true;
                let mut v_added_s = Vec::new();
                let mut v_added_v = Vec::new();
                for &vn in sub {
                    let vpads: Vec<usize> = board.pads.iter().enumerate().filter(|(_, p)| p.net == vn).map(|(i, _)| i).collect();
                    let vsegs: Vec<usize> = board.segs.iter().enumerate().filter(|(_, s)| s.net == vn).map(|(i, _)| i).collect();
                    let vvias: Vec<usize> = board.vias.iter().enumerate().filter(|(_, v)| v.net == vn).map(|(i, _)| i).collect();
                    let np = vpads.len();
                    let ns = vsegs.len();
                    let nv = vvias.len();
                    let total = np + ns + nv;
                    let mut uf: Vec<usize> = (0..total).collect();
                    fn find(uf: &mut [usize], mut x: usize) -> usize {
                        while uf[x] != x { uf[x] = uf[uf[x]]; x = uf[x]; }
                        x
                    }
                    let union = |uf: &mut [usize], a: usize, b: usize| {
                        let ra = find(uf, a);
                        let rb = find(uf, b);
                        if ra != rb { uf[ra] = rb; }
                    };
                    for i in 0..ns {
                        let s = &board.segs[vsegs[i]];
                        for j in (i + 1)..ns {
                            let s2 = &board.segs[vsegs[j]];
                            if s.layer == s2.layer && (
                                dist_pt_seg_sq(s.x1, s.y1, s2.x1, s2.y1, s2.x2, s2.y2) < 0.04 * 0.04 ||
                                dist_pt_seg_sq(s.x2, s.y2, s2.x1, s2.y1, s2.x2, s2.y2) < 0.04 * 0.04 ||
                                dist_pt_seg_sq(s2.x1, s2.y1, s.x1, s.y1, s.x2, s.y2) < 0.04 * 0.04 ||
                                dist_pt_seg_sq(s2.x2, s2.y2, s.x1, s.y1, s.x2, s.y2) < 0.04 * 0.04
                            ) {
                                union(&mut uf, np + i, np + j);
                            }
                        }
                        for p in 0..np {
                            let pad = &board.pads[vpads[p]];
                            if pad.layers[s.layer] && (
                                dist_pt_rect(s.x1, s.y1, pad.x, pad.y, pad.hx, pad.hy) < 0.05 ||
                                dist_pt_rect(s.x2, s.y2, pad.x, pad.y, pad.hx, pad.hy) < 0.05
                            ) {
                                union(&mut uf, p, np + i);
                            }
                        }
                        for v in 0..nv {
                            let via = &board.vias[vvias[v]];
                            if dist_pt_seg_sq(via.x, via.y, s.x1, s.y1, s.x2, s.y2) < 0.12 * 0.12 {
                                union(&mut uf, np + i, np + ns + v);
                            }
                        }
                    }
                    for v in 0..nv {
                        let via = &board.vias[vvias[v]];
                        for p in 0..np {
                            let pad = &board.pads[vpads[p]];
                            if dist_pt_rect(via.x, via.y, pad.x, pad.y, pad.hx, pad.hy) < 0.12 {
                                union(&mut uf, p, np + ns + v);
                            }
                        }
                    }
                    let mut comps: HashMap<usize, Vec<(usize, f64, f64)>> = HashMap::new();
                    for p in 0..np {
                        let r = find(&mut uf, p);
                        comps.entry(r).or_default().extend(mk_pts(&board.pads[vpads[p]]));
                    }
                    for i in 0..ns {
                        let r = find(&mut uf, np + i);
                        let s = &board.segs[vsegs[i]];
                        comps.entry(r).or_default().push((s.layer, s.x1, s.y1));
                        comps.entry(r).or_default().push((s.layer, s.x2, s.y2));
                    }
                    for v in 0..nv {
                        let r = find(&mut uf, np + ns + v);
                        let via = &board.vias[vvias[v]];
                        for l in 0..NLAYERS {
                            comps.entry(r).or_default().push((l, via.x, via.y));
                        }
                    }
                    // Keep only components that contain at least one pad
                    let mut pad_roots: HashSet<usize> = HashSet::new();
                    for p in 0..np {
                        pad_roots.insert(find(&mut uf, p));
                    }
                    let mut isl_list: Vec<Vec<(usize, f64, f64)>> = pad_roots.into_iter().map(|r| comps.remove(&r).unwrap_or_default()).collect();
                    while isl_list.len() > 1 {
                        let mut b = isl_list.pop().unwrap();
                        let mut a = isl_list.last().unwrap().clone();
                        if a.len() > b.len() {
                            std::mem::swap(&mut a, &mut b);
                        }
                        if let Ok((vs, vv)) = route_4layer(&board, vn, &a, &b, 0.090, 0.090, &[]) {
                            for s in &vs {
                                board.segs.push(s.clone());
                                v_added_s.push(s.clone());
                            }
                            for v in &vv {
                                board.vias.push(v.clone());
                                v_added_v.push(v.clone());
                            }
                            isl_list.last_mut().unwrap().extend(b);
                        } else {
                            println!("    victim {} fail: isl={} a0={:?} b0={:?}", vn, isl_list.len(), a.first(), b.first());
                            all_victims_ok = false;
                            break;
                        }
                    }
                    if !all_victims_ok {
                        break;
                    }
                }
                if all_victims_ok {
                    let in1_cnt = rs.iter().filter(|s| s.layer == 1).count() + v_added_s.iter().filter(|s| s.layer == 1).count();
                    println!(
                        "[OK] {:14} (nudged {} victim nets [{} segs], +{} segs [{} on In1.Cu], +{} vias)",
                        target_name,
                        sub.len(),
                        ripped.len(),
                        rs.len() + v_added_s.len(),
                        in1_cnt,
                        rv.len() + v_added_v.len()
                    );
                    solved = true;
                    break;
                }
            }
            board.segs = orig_segs;
            board.vias = orig_vias;
        }
        }
        if !solved {
            println!("[FAIL] {} (islands remain)", target_name);
            remaining += 1;
            break;
        }
            }
        }
        println!("=== Pass {} complete: {} nets still have >1 island ===", pass, remaining);
        if remaining == 0 { break; }
    }

    // Rewrite file with updated board.segs and board.vias (strip old segs/vias cleanly)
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
                    '"' => { in_str = true; prev_esc = false; }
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
    let mut add = String::new();
    let mut seq = 0xB000_0000u32;
    for s in &board.segs {
        seq += 1;
        add.push_str(&format!(
            "\t(segment (start {:.4} {:.4}) (end {:.4} {:.4}) (width {:.4}) (layer \"{}\") (net {}) (uuid \"00000000-0000-0000-0000-0000{:08x}\"))\n",
            s.x1, s.y1, s.x2, s.y2, s.width, LAYER_NAMES[s.layer], s.net, seq
        ));
    }
    for v in &board.vias {
        seq += 1;
        add.push_str(&format!(
            "\t(via (at {:.4} {:.4}) (size {:.4}) (drill {:.4}) (layers \"F.Cu\" \"B.Cu\") (net {}) (uuid \"00000000-0000-0000-0000-0000{:08x}\"))\n",
            v.x, v.y, v.size, v.drill, v.net, seq
        ));
    }
    let pos = out.rfind(')').expect("closing paren");
    let mut final_out = String::with_capacity(out.len() + add.len());
    final_out.push_str(&out[..pos]);
    final_out.push_str(&add);
    final_out.push_str(&out[pos..]);
    fs::write(pcb_path, final_out).expect("write pcb");
    println!("Wrote {} ({} segs, {} vias)", pcb_path, board.segs.len(), board.vias.len());
}
