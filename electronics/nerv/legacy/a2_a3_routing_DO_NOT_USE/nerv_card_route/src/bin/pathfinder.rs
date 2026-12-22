use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::env;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

const GRID: f64 = 0.10;
const W: usize = 851; // 0.0 .. 85.0 mm
const H: usize = 561; // 0.0 .. 56.0 mm
const NLAYERS: usize = 5;
const LAYERS: [&str; NLAYERS] = ["F.Cu", "In2.Cu", "In5.Cu", "In6.Cu", "B.Cu"];

const TRACE_W: f64 = 0.15;
const TRACE_HW: f64 = 0.075;
const VIA_D: f64 = 0.45;
const VIA_R: f64 = 0.225;
const VIA_DRILL: f64 = 0.20;
const VIA_DRILL_R: f64 = 0.10;
const CLR_NORM: f64 = 0.158;
const CLR_HV: f64 = 0.208;
const HOLE_CLR: f64 = 0.160;
const EDGE_CLR: f64 = 0.315;

fn layer_idx(s: &str) -> Option<usize> {
    LAYERS.iter().position(|&l| l == s)
}

fn is_hv_net(net: &str) -> bool {
    net.starts_with("VIN")
        || net.starts_with("VBUS")
        || net.ends_with("_OUT")
        || net.ends_with("_SRC")
        || net.ends_with("_SH")
        || net.ends_with("_BST")
        || net.ends_with("_GB")
        || net.ends_with("_SNP")
        || net.ends_with("_SNN")
        || net.ends_with("_SNSP")
        || net.ends_with("_SNSN")
        || net.ends_with("_DIODE")
        || net == "HS_G"
        || net == "HS_PCG"
        || net == "Q3_G"
}

fn is_plane_net(net: &str) -> bool {
    net == "GND" || net == "+3V3" || net == "VBUS48"
}

#[derive(Clone, Debug)]
struct PadObs {
    x: f64,
    y: f64,
    hx: f64,
    hy: f64,
    drill_r: f64,
    layer_mask: u8, // bit 0..4 for F.Cu..B.Cu
    net: String,
}

#[derive(Clone, Debug)]
struct Seg {
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    hw: f64,
    layer: usize,
    net: String,
    uuid: String,
}

#[derive(Clone, Debug)]
struct Via {
    x: f64,
    y: f64,
    r: f64,
    drill_r: f64,
    net: String,
    uuid: String,
}

fn parse_kicad_board(src: &str) -> (HashMap<String, usize>, Vec<PadObs>, Vec<Seg>, Vec<Via>) {
    let mut net_num: HashMap<String, usize> = HashMap::new();
    let mut num_to_net: HashMap<usize, String> = HashMap::new();
    let mut pads: Vec<PadObs> = Vec::new();
    let mut segs: Vec<Seg> = Vec::new();
    let mut vias: Vec<Via> = Vec::new();

    let lines: Vec<&str> = src.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim();
        if t.starts_with("(net ") && t.ends_with(')') && lines[i].starts_with('\t') && !lines[i].starts_with("\t\t") {
            let inner = &t[5..t.len() - 1];
            if let Some(sp) = inner.find(' ') {
                if let Ok(n) = inner[..sp].parse::<usize>() {
                    let name = inner[sp + 1..].trim().trim_matches('"').to_string();
                    net_num.insert(name.clone(), n);
                    num_to_net.insert(n, name);
                }
            }
            i += 1;
            continue;
        }
        if t.starts_with("(footprint ") {
            let mut fp_x = 0.0f64;
            let mut fp_y = 0.0f64;
            let mut fp_rot = 0.0f64;
            let mut depth = 0i32;
            for ch in lines[i].chars() {
                if ch == '(' { depth += 1; } else if ch == ')' { depth -= 1; }
            }
            i += 1;
            while i < lines.len() && depth > 0 {
                let lt = lines[i].trim();
                let cur_depth = depth;
                for ch in lines[i].chars() {
                    if ch == '(' { depth += 1; } else if ch == ')' { depth -= 1; }
                }
                if cur_depth == 1 && lt.starts_with("(at ") && lt.ends_with(')') {
                    let parts: Vec<&str> = lt[4..lt.len() - 1].split_whitespace().collect();
                    if parts.len() >= 2 {
                        fp_x = parts[0].parse().unwrap_or(0.0);
                        fp_y = parts[1].parse().unwrap_or(0.0);
                        fp_rot = if parts.len() >= 3 { parts[2].parse().unwrap_or(0.0) } else { 0.0 };
                    }
                } else if cur_depth == 1 && lt.starts_with("(pad ") {
                    let mut pad_text = String::from(lt);
                    let mut p_depth = 0i32;
                    for ch in lt.chars() {
                        if ch == '(' { p_depth += 1; } else if ch == ')' { p_depth -= 1; }
                    }
                    while p_depth > 0 && i + 1 < lines.len() {
                        i += 1;
                        let pl = lines[i].trim();
                        for ch in lines[i].chars() {
                            if ch == '(' { depth += 1; p_depth += 1; }
                            else if ch == ')' { depth -= 1; p_depth -= 1; }
                        }
                        pad_text.push(' ');
                        pad_text.push_str(pl);
                    }
                    if let Some(p) = parse_pad_sexp(&pad_text, fp_x, fp_y, fp_rot) {
                        pads.push(p);
                    }
                }
                i += 1;
            }
            continue;
        }
        if t == "(segment" && lines[i].starts_with("\t(segment") {
            let mut x1 = 0.0; let mut y1 = 0.0; let mut x2 = 0.0; let mut y2 = 0.0;
            let mut w = 0.15; let mut lyr = None; let mut nn = 0usize; let mut uuid = String::new();
            i += 1;
            while i < lines.len() {
                let lt = lines[i].trim();
                if lt.starts_with("(start ") {
                    let p: Vec<&str> = lt[7..lt.len()-1].split_whitespace().collect();
                    if p.len() >= 2 { x1 = p[0].parse().unwrap_or(0.0); y1 = p[1].parse().unwrap_or(0.0); }
                } else if lt.starts_with("(end ") {
                    let p: Vec<&str> = lt[5..lt.len()-1].split_whitespace().collect();
                    if p.len() >= 2 { x2 = p[0].parse().unwrap_or(0.0); y2 = p[1].parse().unwrap_or(0.0); }
                } else if lt.starts_with("(width ") {
                    w = lt[7..lt.len()-1].trim().parse().unwrap_or(0.15);
                } else if lt.starts_with("(layer ") {
                    let l = lt[7..lt.len()-1].trim().trim_matches('"');
                    lyr = layer_idx(l);
                } else if lt.starts_with("(net ") {
                    nn = lt[5..lt.len()-1].trim().parse().unwrap_or(0);
                } else if lt.starts_with("(uuid ") {
                    uuid = lt[6..lt.len()-1].trim().trim_matches('"').to_string();
                } else if lt == ")" {
                    break;
                }
                i += 1;
            }
            if let Some(l) = lyr {
                let net = num_to_net.get(&nn).cloned().unwrap_or_default();
                segs.push(Seg { x1, y1, x2, y2, hw: w * 0.5, layer: l, net, uuid });
            }
            i += 1;
            continue;
        }
        if t == "(via" && lines[i].starts_with("\t(via") {
            let mut x = 0.0; let mut y = 0.0; let mut sz = VIA_D; let mut dr = VIA_DRILL;
            let mut nn = 0usize; let mut uuid = String::new();
            i += 1;
            while i < lines.len() {
                let lt = lines[i].trim();
                if lt.starts_with("(at ") {
                    let p: Vec<&str> = lt[4..lt.len()-1].split_whitespace().collect();
                    if p.len() >= 2 { x = p[0].parse().unwrap_or(0.0); y = p[1].parse().unwrap_or(0.0); }
                } else if lt.starts_with("(size ") {
                    sz = lt[6..lt.len()-1].trim().parse().unwrap_or(VIA_D);
                } else if lt.starts_with("(drill ") {
                    dr = lt[7..lt.len()-1].trim().parse().unwrap_or(VIA_DRILL);
                } else if lt.starts_with("(net ") {
                    nn = lt[5..lt.len()-1].trim().parse().unwrap_or(0);
                } else if lt.starts_with("(uuid ") {
                    uuid = lt[6..lt.len()-1].trim().trim_matches('"').to_string();
                } else if lt == ")" {
                    break;
                }
                i += 1;
            }
            let net = num_to_net.get(&nn).cloned().unwrap_or_default();
            vias.push(Via { x, y, r: sz * 0.5, drill_r: dr * 0.5, net, uuid });
            i += 1;
            continue;
        }
        i += 1;
    }

    (net_num, pads, segs, vias)
}

fn extract_sub<'a>(s: &'a str, key: &str) -> Option<&'a str> {
    let start = s.find(key)?;
    let bytes = s.as_bytes();
    let mut depth = 0i32;
    let mut end = start;
    for (idx, &b) in bytes[start..].iter().enumerate() {
        if b == b'(' { depth += 1; }
        else if b == b')' {
            depth -= 1;
            if depth == 0 {
                end = start + idx + 1;
                break;
            }
        }
    }
    if end > start { Some(&s[start + key.len()..end - 1]) } else { None }
}

fn parse_pad_sexp(s: &str, fp_x: f64, fp_y: f64, fp_rot: f64) -> Option<PadObs> {
    let is_np = s.contains(" np_thru_hole ");
    let is_thru = s.contains(" thru_hole ");
    let at_str = extract_sub(s, "(at ")?;
    let at_p: Vec<&str> = at_str.split_whitespace().collect();
    let lx: f64 = at_p.get(0)?.parse().ok()?;
    let ly: f64 = at_p.get(1)?.parse().ok()?;
    let pad_rot: f64 = at_p.get(2).and_then(|v| v.parse().ok()).unwrap_or(0.0);

    let sz_str = extract_sub(s, "(size ")?;
    let sz_p: Vec<&str> = sz_str.split_whitespace().collect();
    let mut sx: f64 = sz_p.get(0)?.parse().ok()?;
    let mut sy: f64 = sz_p.get(1)?.parse().ok()?;

    let mut drill_r = 0.0f64;
    if let Some(dr_str) = extract_sub(s, "(drill ") {
        for tok in dr_str.split_whitespace() {
            if let Ok(v) = tok.parse::<f64>() {
                drill_r = drill_r.max(v * 0.5);
            }
        }
    }

    // Custom polygon primitive bbox (e.g. MOSFET drain pad)
    let mut min_px = -sx * 0.5;
    let mut max_px = sx * 0.5;
    let mut min_py = -sy * 0.5;
    let mut max_py = sy * 0.5;
    let mut has_custom = false;
    if s.contains("(primitives") {
        let mut search = s;
        while let Some(pos) = search.find("(xy ") {
            let rest = &search[pos + 4..];
            if let Some(end) = rest.find(')') {
                let p: Vec<&str> = rest[..end].split_whitespace().collect();
                if p.len() >= 2 {
                    if let (Ok(px), Ok(py)) = (p[0].parse::<f64>(), p[1].parse::<f64>()) {
                        if !has_custom {
                            min_px = px; max_px = px; min_py = py; max_py = py;
                            has_custom = true;
                        } else {
                            min_px = min_px.min(px); max_px = max_px.max(px);
                            min_py = min_py.min(py); max_py = max_py.max(py);
                        }
                    }
                }
                search = &rest[end + 1..];
            } else {
                break;
            }
        }
    }

    let rad = (-fp_rot).to_radians();
    let c = rad.cos();
    let sn = rad.sin();
    let cx_local = if has_custom { lx + (min_px + max_px) * 0.5 } else { lx };
    let cy_local = if has_custom { ly + (min_py + max_py) * 0.5 } else { ly };
    let wx = fp_x + cx_local * c - cy_local * sn;
    let wy = fp_y + cx_local * sn + cy_local * c;

    if has_custom {
        sx = (max_px - min_px).max(sx);
        sy = (max_py - min_py).max(sy);
    }
    let total_rot = ((pad_rot + fp_rot) % 180.0 + 180.0) % 180.0;
    let (hx, hy) = if (total_rot - 90.0).abs() < 45.0 {
        (sy * 0.5, sx * 0.5)
    } else {
        (sx * 0.5, sy * 0.5)
    };

    let mut layer_mask = 0u8;
    if is_thru {
        layer_mask = 0b11111;
    } else if !is_np {
        if let Some(ls) = extract_sub(s, "(layers ") {
            if ls.contains("*.Cu") { layer_mask = 0b11111; }
            else {
                if ls.contains("F.Cu") { layer_mask |= 1 << 0; }
                if ls.contains("B.Cu") { layer_mask |= 1 << 4; }
            }
        }
    }

    let mut net = String::new();
    if let Some(ns) = extract_sub(s, "(net ") {
        if let Some(sp) = ns.find(' ') {
            net = ns[sp + 1..].trim().trim_matches('"').to_string();
        }
    }

    if layer_mask == 0 && drill_r == 0.0 {
        return None;
    }
    Some(PadObs { x: wx, y: wy, hx, hy, drill_r, layer_mask, net })
}

#[inline]
fn dist_pt_aabb(px: f64, py: f64, cx: f64, cy: f64, hx: f64, hy: f64) -> f64 {
    let dx = ((px - cx).abs() - hx).max(0.0);
    let dy = ((py - cy).abs() - hy).max(0.0);
    dx.hypot(dy)
}

#[inline]
fn dist_pt_seg_sq(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let vx = x2 - x1;
    let vy = y2 - y1;
    let len2 = vx * vx + vy * vy;
    if len2 < 1e-12 {
        return (px - x1).powi(2) + (py - y1).powi(2);
    }
    let t = (((px - x1) * vx + (py - y1) * vy) / len2).clamp(0.0, 1.0);
    let qx = x1 + t * vx;
    let qy = y1 + t * vy;
    (px - qx).powi(2) + (py - qy).powi(2)
}

struct GridState {
    // Hard-blocked by pads/drills/edges? Checked dynamically via spatial hash for pads/drills
    // Fixed non-active copper occupancy (can be promoted if crossed)
    fixed_seg_owner: Vec<Vec<i32>>, // [NLAYERS][H*W] -> -1 if free, else fixed net_id (or -2 if multiple)
    fixed_via_owner: Vec<i32>,      // [H*W]
    // Active-net occupancy & PathFinder history
    seg_occ: Vec<Vec<u16>>,         // [NLAYERS][H*W]
    via_occ: Vec<u16>,              // [H*W]
    seg_hist: Vec<Vec<f32>>,        // [NLAYERS][H*W]
    via_hist: Vec<f32>,             // [H*W]
    // Pad spatial hash (1 mm cells)
    pad_grid: Vec<Vec<usize>>,      // [57 * 86]
    pads: Vec<PadObs>,
}

impl GridState {
    fn new(pads: Vec<PadObs>) -> Self {
        let mut pad_grid = vec![Vec::new(); 86 * 57];
        for (pi, p) in pads.iter().enumerate() {
            let x0 = ((p.x - p.hx - 1.0).floor() as isize).clamp(0, 85) as usize;
            let x1 = ((p.x + p.hx + 1.0).ceil() as isize).clamp(0, 85) as usize;
            let y0 = ((p.y - p.hy - 1.0).floor() as isize).clamp(0, 56) as usize;
            let y1 = ((p.y + p.hy + 1.0).ceil() as isize).clamp(0, 56) as usize;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    pad_grid[yy * 86 + xx].push(pi);
                }
            }
        }
        Self {
            fixed_seg_owner: vec![vec![-1i32; W * H]; NLAYERS],
            fixed_via_owner: vec![-1i32; W * H],
            seg_occ: vec![vec![0u16; W * H]; NLAYERS],
            via_occ: vec![0u16; W * H],
            seg_hist: vec![vec![0.0f32; W * H]; NLAYERS],
            via_hist: vec![0.0f32; W * H],
            pad_grid,
            pads,
        }
    }

    #[inline]
    fn idx(gx: usize, gy: usize) -> usize {
        gy * W + gx
    }

    fn pad_clear_pt(&self, x: f64, y: f64, layer: usize, r: f64, is_via: bool, net: &str) -> bool {
        let hv = is_hv_net(net);
        let edge_req = EDGE_CLR + r;
        if x < edge_req || x > 85.0 - edge_req || y < edge_req || y > 56.0 - edge_req {
            return false;
        }
        let cx = (x.floor() as isize).clamp(0, 85) as usize;
        let cy = (y.floor() as isize).clamp(0, 56) as usize;
        for &pi in &self.pad_grid[cy * 86 + cx] {
            let p = &self.pads[pi];
            if p.net == net {
                continue;
            }
            if p.drill_r > 0.0 {
                let d_drill = (x - p.x).hypot(y - p.y);
                let req = p.drill_r + r + HOLE_CLR;
                if d_drill < req {
                    return false;
                }
                if is_via && d_drill < p.drill_r + VIA_DRILL_R + 0.26 {
                    return false;
                }
            }
            let hits_layer = if is_via {
                p.layer_mask != 0
            } else {
                (p.layer_mask & (1 << layer)) != 0
            };
            if hits_layer {
                let clr = if hv || is_hv_net(&p.net) { CLR_HV } else { CLR_NORM };
                let d = dist_pt_aabb(x, y, p.x, p.y, p.hx, p.hy);
                if d < r + clr {
                    return false;
                }
            }
        }
        true
    }

    fn stamp_fixed_seg(&mut self, s: &Seg, net_id: i32) {
        let hv = is_hv_net(&s.net);
        let sep_seg = s.hw + TRACE_HW + if hv { CLR_HV } else { CLR_NORM };
        let sep_via = s.hw + VIA_R + if hv { CLR_HV } else { CLR_NORM };
        let x0 = (((s.x1.min(s.x2) - sep_via) / GRID).floor() as isize).clamp(0, W as isize - 1) as usize;
        let x1 = (((s.x1.max(s.x2) + sep_via) / GRID).ceil() as isize).clamp(0, W as isize - 1) as usize;
        let y0 = (((s.y1.min(s.y2) - sep_via) / GRID).floor() as isize).clamp(0, H as isize - 1) as usize;
        let y1 = (((s.y1.max(s.y2) + sep_via) / GRID).ceil() as isize).clamp(0, H as isize - 1) as usize;
        let sep_seg2 = sep_seg * sep_seg;
        let sep_via2 = sep_via * sep_via;
        for gy in y0..=y1 {
            let py = gy as f64 * GRID;
            for gx in x0..=x1 {
                let px = gx as f64 * GRID;
                let d2 = dist_pt_seg_sq(px, py, s.x1, s.y1, s.x2, s.y2);
                let id = Self::idx(gx, gy);
                if d2 < sep_seg2 {
                    let cur = self.fixed_seg_owner[s.layer][id];
                    self.fixed_seg_owner[s.layer][id] = if cur == -1 || cur == net_id { net_id } else { -2 };
                }
                if d2 < sep_via2 {
                    let cur = self.fixed_via_owner[id];
                    self.fixed_via_owner[id] = if cur == -1 || cur == net_id { net_id } else { -2 };
                }
            }
        }
    }

    fn stamp_fixed_via(&mut self, v: &Via, net_id: i32) {
        let hv = is_hv_net(&v.net);
        let clr = if hv { CLR_HV } else { CLR_NORM };
        let sep_seg = (v.r + TRACE_HW + clr).max(v.drill_r + TRACE_HW + HOLE_CLR);
        let sep_via = (v.r + VIA_R + clr).max(v.drill_r + VIA_DRILL_R + 0.26);
        let x0 = (((v.x - sep_via) / GRID).floor() as isize).clamp(0, W as isize - 1) as usize;
        let x1 = (((v.x + sep_via) / GRID).ceil() as isize).clamp(0, W as isize - 1) as usize;
        let y0 = (((v.y - sep_via) / GRID).floor() as isize).clamp(0, H as isize - 1) as usize;
        let y1 = (((v.y + sep_via) / GRID).ceil() as isize).clamp(0, H as isize - 1) as usize;
        let sep_seg2 = sep_seg * sep_seg;
        let sep_via2 = sep_via * sep_via;
        for gy in y0..=y1 {
            let py = gy as f64 * GRID;
            for gx in x0..=x1 {
                let px = gx as f64 * GRID;
                let d2 = (px - v.x).powi(2) + (py - v.y).powi(2);
                let id = Self::idx(gx, gy);
                if d2 < sep_seg2 {
                    for l in 0..NLAYERS {
                        let cur = self.fixed_seg_owner[l][id];
                        self.fixed_seg_owner[l][id] = if cur == -1 || cur == net_id { net_id } else { -2 };
                    }
                }
                if d2 < sep_via2 {
                    let cur = self.fixed_via_owner[id];
                    self.fixed_via_owner[id] = if cur == -1 || cur == net_id { net_id } else { -2 };
                }
            }
        }
    }

    fn stamp_active_routes(&mut self, routes: &[Vec<(u16, u16, u8)>], hv: bool, delta: i32) {
        // Compute unique grid cells touched by segments and vias of ALL routes of this net
        let r_seg2: i32 = if hv { 14 } else { 10 }; // sqrt(10)=3.16 (>0.308mm), sqrt(14)=3.74 (>0.358mm)
        let r_seg_rad: i32 = if hv { 4 } else { 3 };
        let r_sv2: i32 = if hv { 27 } else { 21 }; // sqrt(21)=4.58 (>0.458mm), sqrt(27)=5.20 (>0.508mm)
        let r_sv_rad: i32 = 5;
        let r_vv2: i32 = if hv { 45 } else { 38 }; // sqrt(38)=6.16 (>0.608mm), sqrt(45)=6.71 (>0.658mm)
        let r_vv_rad: i32 = if hv { 7 } else { 6 };

        let mut seg_cells: Vec<(usize, usize)> = Vec::new();
        let mut via_cells: Vec<usize> = Vec::new();

        for pts in routes {
            for i in 0..pts.len() {
                let (gx, gy, gl) = pts[i];
                let gxi = gx as i32;
                let gyi = gy as i32;
                let l = gl as usize;
                let is_via = (i > 0 && pts[i - 1].2 != gl) || (i + 1 < pts.len() && pts[i + 1].2 != gl);
                if is_via {
                    for dy in -r_sv_rad..=r_sv_rad {
                        let ny = gyi + dy;
                        if ny < 0 || ny >= H as i32 { continue; }
                        for dx in -r_sv_rad..=r_sv_rad {
                            if dx * dx + dy * dy > r_sv2 { continue; }
                            let nx = gxi + dx;
                            if nx < 0 || nx >= W as i32 { continue; }
                            let id = Self::idx(nx as usize, ny as usize);
                            for ll in 0..NLAYERS {
                                seg_cells.push((ll, id));
                            }
                        }
                    }
                    for dy in -r_vv_rad..=r_vv_rad {
                        let ny = gyi + dy;
                        if ny < 0 || ny >= H as i32 { continue; }
                        for dx in -r_vv_rad..=r_vv_rad {
                            if dx * dx + dy * dy > r_vv2 { continue; }
                            let nx = gxi + dx;
                            if nx < 0 || nx >= W as i32 { continue; }
                            via_cells.push(Self::idx(nx as usize, ny as usize));
                        }
                    }
                } else {
                    for dy in -r_seg_rad..=r_seg_rad {
                        let ny = gyi + dy;
                        if ny < 0 || ny >= H as i32 { continue; }
                        for dx in -r_seg_rad..=r_seg_rad {
                            if dx * dx + dy * dy > r_seg2 { continue; }
                            let nx = gxi + dx;
                            if nx < 0 || nx >= W as i32 { continue; }
                            seg_cells.push((l, Self::idx(nx as usize, ny as usize)));
                        }
                    }
                    for dy in -r_sv_rad..=r_sv_rad {
                        let ny = gyi + dy;
                        if ny < 0 || ny >= H as i32 { continue; }
                        for dx in -r_sv_rad..=r_sv_rad {
                            if dx * dx + dy * dy > r_sv2 { continue; }
                            let nx = gxi + dx;
                            if nx < 0 || nx >= W as i32 { continue; }
                            via_cells.push(Self::idx(nx as usize, ny as usize));
                        }
                    }
                }
            }
        }
        seg_cells.sort_unstable();
        seg_cells.dedup();
        via_cells.sort_unstable();
        via_cells.dedup();

        for (l, id) in seg_cells {
            let v = self.seg_occ[l][id] as i32 + delta;
            self.seg_occ[l][id] = v.max(0) as u16;
        }
        for id in via_cells {
            let v = self.via_occ[id] as i32 + delta;
            self.via_occ[id] = v.max(0) as u16;
        }
    }

    fn routes_have_conflict(&self, routes: &[Vec<(u16, u16, u8)>]) -> bool {
        for pts in routes {
            for i in 0..pts.len() {
                let (gx, gy, gl) = pts[i];
                let id = Self::idx(gx as usize, gy as usize);
                let is_via = (i > 0 && pts[i - 1].2 != gl) || (i + 1 < pts.len() && pts[i + 1].2 != gl);
                if is_via {
                    if self.via_occ[id] > 1 { return true; }
                    for l in 0..NLAYERS {
                        if self.seg_occ[l][id] > 1 { return true; }
                    }
                } else {
                    if self.seg_occ[gl as usize][id] > 1 { return true; }
                }
            }
        }
        false
    }

    fn update_history_from_routes(&mut self, all_routes: &[&[Vec<(u16, u16, u8)>]], h_inc: f32) -> usize {
        let mut conflicts = 0usize;
        for routes in all_routes {
            for pts in *routes {
                for i in 0..pts.len() {
                    let (gx, gy, gl) = pts[i];
                    let id = Self::idx(gx as usize, gy as usize);
                    let is_via = (i > 0 && pts[i - 1].2 != gl) || (i + 1 < pts.len() && pts[i + 1].2 != gl);
                    if is_via {
                        if self.via_occ[id] > 1 {
                            self.via_hist[id] += h_inc;
                            conflicts += 1;
                        }
                        for l in 0..NLAYERS {
                            if self.seg_occ[l][id] > 1 {
                                self.seg_hist[l][id] += h_inc;
                                conflicts += 1;
                            }
                        }
                    } else if self.seg_occ[gl as usize][id] > 1 {
                        self.seg_hist[gl as usize][id] += h_inc;
                        conflicts += 1;
                    }
                }
            }
        }
        conflicts
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct AStarNode {
    f: i32,
    g: i32,
    x: u16,
    y: u16,
    l: u8,
}
impl Ord for AStarNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f.cmp(&self.f).then_with(|| other.g.cmp(&self.g))
    }
}
impl PartialOrd for AStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn pad_entries(grid: &GridState, pad: &PadObs, net: &str) -> Vec<(u16, u16, u8, f64, f64)> {
    let mut out = Vec::new();
    let x0 = (((pad.x - pad.hx - 0.15) / GRID).floor() as isize).clamp(4, W as isize - 5) as usize;
    let x1 = (((pad.x + pad.hx + 0.15) / GRID).ceil() as isize).clamp(4, W as isize - 5) as usize;
    let y0 = (((pad.y - pad.hy - 0.15) / GRID).floor() as isize).clamp(4, H as isize - 5) as usize;
    let y1 = (((pad.y + pad.hy + 0.15) / GRID).ceil() as isize).clamp(4, H as isize - 5) as usize;
    for l in 0..NLAYERS {
        if (pad.layer_mask & (1 << l)) == 0 { continue; }
        for gy in y0..=y1 {
            let py = gy as f64 * GRID;
            for gx in x0..=x1 {
                let px = gx as f64 * GRID;
                if dist_pt_aabb(px, py, pad.x, pad.y, pad.hx, pad.hy) <= 0.15 {
                    if grid.pad_clear_pt(px, py, l, TRACE_HW, false, net) {
                        out.push((gx as u16, gy as u16, l as u8, pad.x, pad.y));
                    }
                }
            }
        }
    }
    // Fallback: closest grid cell to pad center
    if out.is_empty() {
        let gx = ((pad.x / GRID).round() as isize).clamp(4, W as isize - 5) as u16;
        let gy = ((pad.y / GRID).round() as isize).clamp(4, H as isize - 5) as u16;
        for l in 0..NLAYERS {
            if (pad.layer_mask & (1 << l)) != 0 {
                out.push((gx, gy, l as u8, pad.x, pad.y));
            }
        }
    }
    out
}

fn route_pathfinder_astar(
    grid: &GridState,
    starts: &[(u16, u16, u8, f64, f64)],
    goals: &[(u16, u16, u8, f64, f64)],
    net: &str,
    my_fixed_id: i32,
    p_occ: f32,
    allow_fixed_cross: bool,
    max_exp: usize,
) -> Option<(Vec<(u16, u16, u8)>, (f64, f64), (f64, f64))> {
    if starts.is_empty() || goals.is_empty() {
        return None;
    }
    let mut goal_map: HashMap<(u16, u16, u8), (f64, f64)> = HashMap::new();
    let mut start_map: HashMap<(u16, u16, u8), (f64, f64)> = HashMap::new();
    for &(gx, gy, gl, ox, oy) in goals {
        goal_map.insert((gx, gy, gl), (ox, oy));
    }

    let mut min_gx = W; let mut max_gx = 0; let mut min_gy = H; let mut max_gy = 0;
    for &(gx, gy, ..) in starts.iter().chain(goals.iter()) {
        min_gx = min_gx.min(gx as usize); max_gx = max_gx.max(gx as usize);
        min_gy = min_gy.min(gy as usize); max_gy = max_gy.max(gy as usize);
    }
    let margin = 180usize; // 18 mm
    let bx0 = min_gx.saturating_sub(margin).max(4);
    let bx1 = (max_gx + margin).min(W - 5);
    let by0 = min_gy.saturating_sub(margin).max(4);
    let by1 = (max_gy + margin).min(H - 5);

    let gpts: Vec<(i32, i32, u8)> = goals.iter().take(16).map(|g| (g.0 as i32, g.1 as i32, g.2)).collect();
    let heur = |x: u16, y: u16, l: u8| -> i32 {
        let mut best = i32::MAX;
        for &(gx, gy, gl) in &gpts {
            let dx = (x as i32 - gx).abs();
            let dy = (y as i32 - gy).abs();
            let d = dx.min(dy) * 14 + (dx.max(dy) - dx.min(dy)) * 10 + if l == gl { 0 } else { 55 };
            if d < best { best = d; }
        }
        best
    };

    let mut dist: HashMap<(u16, u16, u8), i32> = HashMap::with_capacity(8192);
    let mut parent: HashMap<(u16, u16, u8), (u16, u16, u8)> = HashMap::with_capacity(8192);
    let mut heap = BinaryHeap::new();

    for &(gx, gy, gl, ox, oy) in starts {
        let k = (gx, gy, gl);
        start_map.insert(k, (ox, oy));
        if dist.insert(k, 0).is_none() {
            heap.push(AStarNode { f: heur(gx, gy, gl), g: 0, x: gx, y: gy, l: gl });
        }
    }

    let dirs: [(i32, i32, i32); 8] = [(1,0,10),(-1,0,10),(0,1,10),(0,-1,10),(1,1,14),(1,-1,14),(-1,1,14),(-1,-1,14)];
    let h_mult = 2;
    let mut exp = 0usize;
    let mut hit = None;

    while let Some(cur) = heap.pop() {
        let k = (cur.x, cur.y, cur.l);
        if dist.get(&k).copied().unwrap_or(i32::MAX) < cur.g { continue; }
        if goal_map.contains_key(&k) { hit = Some(k); break; }
        exp += 1;
        if exp > max_exp { break; }

        let l = cur.l as usize;
        for &(dx, dy, step) in &dirs {
            let nx = cur.x as i32 + dx;
            let ny = cur.y as i32 + dy;
            if nx < bx0 as i32 || nx > bx1 as i32 || ny < by0 as i32 || ny > by1 as i32 { continue; }
            let nxu = nx as usize;
            let nyu = ny as usize;
            let id = GridState::idx(nxu, nyu);

            let mut penalty = 0i32;
            let fown = grid.fixed_seg_owner[l][id];
            if fown != -1 && fown != my_fixed_id {
                if !allow_fixed_cross { continue; }
                penalty += 2500;
            }
            if !grid.pad_clear_pt(nxu as f64 * GRID, nyu as f64 * GRID, l, TRACE_HW, false, net) {
                continue;
            }
            let occ = grid.seg_occ[l][id];
            if occ > 0 {
                if p_occ < 0.0 { continue; }
                penalty += ((occ as f32) * p_occ * (1.0 + grid.seg_hist[l][id])) as i32;
            }
            let ng = cur.g + step + penalty;
            let nk = (nx as u16, ny as u16, cur.l);
            if dist.get(&nk).copied().unwrap_or(i32::MAX) <= ng { continue; }
            dist.insert(nk, ng);
            parent.insert(nk, k);
            heap.push(AStarNode { f: ng + h_mult * heur(nk.0, nk.1, nk.2), g: ng, x: nk.0, y: nk.1, l: nk.2 });
        }

        // Via transitions
        let id = GridState::idx(cur.x as usize, cur.y as usize);
        let fv = grid.fixed_via_owner[id];
        if fv == -1 || fv == my_fixed_id || allow_fixed_cross {
            if grid.pad_clear_pt(cur.x as f64 * GRID, cur.y as f64 * GRID, 0, VIA_R, true, net) {
                let mut vpen = if fv != -1 && fv != my_fixed_id { 3500 } else { 0 };
                let vocc = grid.via_occ[id];
                if vocc > 0 {
                    if p_occ < 0.0 { continue; }
                    vpen += ((vocc as f32) * p_occ * 1.5 * (1.0 + grid.via_hist[id])) as i32;
                }
                for nl in 0..NLAYERS as u8 {
                    if nl == cur.l { continue; }
                    let s_occ = grid.seg_occ[nl as usize][id];
                    if s_occ > 0 && p_occ < 0.0 { continue; }
                    let spen = if s_occ > 0 {
                        ((s_occ as f32) * p_occ * (1.0 + grid.seg_hist[nl as usize][id])) as i32
                    } else { 0 };
                    let ng = cur.g + 55 + vpen + spen;
                    let nk = (cur.x, cur.y, nl);
                    if dist.get(&nk).copied().unwrap_or(i32::MAX) <= ng { continue; }
                    dist.insert(nk, ng);
                    parent.insert(nk, k);
                    heap.push(AStarNode { f: ng + h_mult * heur(nk.0, nk.1, nl), g: ng, x: nk.0, y: nk.1, l: nl });
                }
            }
        }
    }

    let end_k = hit?;
    let mut path = vec![end_k];
    let mut k = end_k;
    while let Some(&p) = parent.get(&k) {
        path.push(p);
        k = p;
    }
    path.reverse();
    let s_xy = start_map[&path[0]];
    let e_xy = goal_map[&end_k];
    Some((path, s_xy, e_xy))
}

#[derive(Clone)]
struct Connection {
    net: String,
    hv: bool,
    starts: Vec<(u16, u16, u8, f64, f64)>,
    goals: Vec<(u16, u16, u8, f64, f64)>,
    path: Vec<(u16, u16, u8)>,
    s_xy: (f64, f64),
    e_xy: (f64, f64),
}

fn build_net_mst_connections(grid: &GridState, net: &str) -> Vec<Connection> {
    let npads: Vec<&PadObs> = grid.pads.iter().filter(|p| p.net == net).collect();
    if npads.len() < 2 { return Vec::new(); }
    // Prim's MST over pads
    let n = npads.len();
    let mut in_tree = vec![false; n];
    in_tree[0] = true;
    let mut conns = Vec::new();
    for _ in 1..n {
        let mut best_d = f64::MAX;
        let mut best_u = 0;
        let mut best_v = 0;
        for u in 0..n {
            if !in_tree[u] { continue; }
            for v in 0..n {
                if in_tree[v] { continue; }
                let d = (npads[u].x - npads[v].x).hypot(npads[u].y - npads[v].y);
                if d < best_d { best_d = d; best_u = u; best_v = v; }
            }
        }
        in_tree[best_v] = true;
        conns.push(Connection {
            net: net.to_string(),
            hv: is_hv_net(net),
            starts: pad_entries(grid, npads[best_u], net),
            goals: pad_entries(grid, npads[best_v], net),
            path: Vec::new(),
            s_xy: (npads[best_u].x, npads[best_u].y),
            e_xy: (npads[best_v].x, npads[best_v].y),
        });
    }
    conns
}

fn path_to_kicad(path: &[(u16, u16, u8)], s_xy: (f64, f64), e_xy: (f64, f64), net_id: usize, ts_hex: u32, uid: &mut u64) -> String {
    let mut out = String::new();
    if path.is_empty() { return out; }
    // Start stub
    let sx0 = path[0].0 as f64 * GRID;
    let sy0 = path[0].1 as f64 * GRID;
    if (sx0 - s_xy.0).hypot(sy0 - s_xy.1) > 0.005 {
        out.push_str(&format!(
            "\t(segment\n\t\t(start {:.6} {:.6})\n\t\t(end {:.6} {:.6})\n\t\t(width {:.4})\n\t\t(layer \"{}\")\n\t\t(net {})\n\t\t(uuid \"{:08x}-pf01-4000-8000-{:012x}\")\n\t)\n",
            s_xy.0, s_xy.1, sx0, sy0, TRACE_W, LAYERS[path[0].2 as usize], net_id, ts_hex, *uid
        ));
        *uid += 1;
    }
    // Compress collinear runs
    let mut i = 0;
    while i + 1 < path.len() {
        let a = path[i];
        let b = path[i + 1];
        if a.2 != b.2 {
            out.push_str(&format!(
                "\t(via\n\t\t(at {:.6} {:.6})\n\t\t(size {:.4})\n\t\t(drill {:.4})\n\t\t(layers \"F.Cu\" \"B.Cu\")\n\t\t(net {})\n\t\t(uuid \"{:08x}-pf02-4000-8000-{:012x}\")\n\t)\n",
                a.0 as f64 * GRID, a.1 as f64 * GRID, VIA_D, VIA_DRILL, net_id, ts_hex, *uid
            ));
            *uid += 1;
            i += 1;
            continue;
        }
        let dx = b.0 as i32 - a.0 as i32;
        let dy = b.1 as i32 - a.1 as i32;
        let mut j = i + 1;
        while j + 1 < path.len()
            && path[j + 1].2 == a.2
            && (path[j + 1].0 as i32 - path[j].0 as i32) == dx
            && (path[j + 1].1 as i32 - path[j].1 as i32) == dy
        {
            j += 1;
        }
        let p1 = path[i];
        let p2 = path[j];
        out.push_str(&format!(
            "\t(segment\n\t\t(start {:.6} {:.6})\n\t\t(end {:.6} {:.6})\n\t\t(width {:.4})\n\t\t(layer \"{}\")\n\t\t(net {})\n\t\t(uuid \"{:08x}-pf01-4000-8000-{:012x}\")\n\t)\n",
            p1.0 as f64 * GRID, p1.1 as f64 * GRID, p2.0 as f64 * GRID, p2.1 as f64 * GRID,
            TRACE_W, LAYERS[a.2 as usize], net_id, ts_hex, *uid
        ));
        *uid += 1;
        i = j;
    }
    // End stub
    let last = *path.last().unwrap();
    let ex0 = last.0 as f64 * GRID;
    let ey0 = last.1 as f64 * GRID;
    if (ex0 - e_xy.0).hypot(ey0 - e_xy.1) > 0.005 {
        out.push_str(&format!(
            "\t(segment\n\t\t(start {:.6} {:.6})\n\t\t(end {:.6} {:.6})\n\t\t(width {:.4})\n\t\t(layer \"{}\")\n\t\t(net {})\n\t\t(uuid \"{:08x}-pf01-4000-8000-{:012x}\")\n\t)\n",
            ex0, ey0, e_xy.0, e_xy.1, TRACE_W, LAYERS[last.2 as usize], net_id, ts_hex, *uid
        ));
        *uid += 1;
    }
    out
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let drc_json_path = &args[1];
    let kicad_in = &args[2];
    let kicad_out = &args[3];

    let kicad_src = fs::read_to_string(kicad_in).expect("read kicad_in");
    let drc_val: serde_json::Value = serde_json::from_str(&fs::read_to_string(drc_json_path).expect("read drc")).expect("parse drc");

    let (net_num, pads, segs, vias) = parse_kicad_board(&kicad_src);
    println!("Parsed {} pads, {} segs, {} vias", pads.len(), segs.len(), vias.len());

    // Extract open nets from DRC
    let mut open_nets: HashSet<String> = HashSet::new();
    let mut open_pairs: Vec<(String, f64, f64, f64, f64)> = Vec::new();
    if let Some(arr) = drc_val["unconnected_items"].as_array() {
        for item in arr {
            let desc = item["items"][0]["description"].as_str().unwrap_or("");
            if let (Some(lb), Some(rb)) = (desc.find('['), desc.find(']')) {
                let net = desc[lb + 1..rb].to_string();
                let x1 = item["items"][0]["pos"]["x"].as_f64().unwrap_or(0.0);
                let y1 = item["items"][0]["pos"]["y"].as_f64().unwrap_or(0.0);
                let x2 = item["items"][1]["pos"]["x"].as_f64().unwrap_or(0.0);
                let y2 = item["items"][1]["pos"]["y"].as_f64().unwrap_or(0.0);
                open_nets.insert(net.clone());
                open_pairs.push((net, x1, y1, x2, y2));
            }
        }
    }
    println!("Open nets ({}): {:?}", open_nets.len(), open_nets);

    // Active nets to fully reroute via PathFinder (all open signal nets with <= 8 pads)
    let mut pad_counts: HashMap<String, usize> = HashMap::new();
    for p in &pads {
        if !p.net.is_empty() {
            *pad_counts.entry(p.net.clone()).or_insert(0) += 1;
        }
    }

    let mut active_nets: HashSet<String> = HashSet::new();
    for net in &open_nets {
        let cnt = pad_counts.get(net).copied().unwrap_or(0);
        if !is_plane_net(net) && net != "+5V" && net != "P1_SH" && net != "P4_SH" && cnt <= 10 {
            active_nets.insert(net.clone());
        }
    }
    // Only seed the 40 open nets; Iter 0 will auto-promote any fixed net strictly walling off a pad!
    let seed_blockers: [&str; 0] = [];
    for b in seed_blockers {
        if pad_counts.get(b).copied().unwrap_or(0) >= 2 {
            active_nets.insert(b.to_string());
        }
    }

    let mut grid = GridState::new(pads);

    // Map net names to i32 ids for fixed obstacle owner lookup
    let mut name_to_fid: HashMap<String, i32> = HashMap::new();
    let mut fid_to_name: Vec<String> = Vec::new();
    for s in &segs {
        if !name_to_fid.contains_key(&s.net) {
            let id = fid_to_name.len() as i32;
            name_to_fid.insert(s.net.clone(), id);
            fid_to_name.push(s.net.clone());
        }
    }

    // Stamp all NON-active segments & vias as fixed obstacles
    let mut ripped_uuids: HashSet<String> = HashSet::new();
    for s in &segs {
        if active_nets.contains(&s.net) {
            ripped_uuids.insert(s.uuid.clone());
        } else {
            let fid = *name_to_fid.get(&s.net).unwrap_or(&-2);
            grid.stamp_fixed_seg(s, fid);
        }
    }
    for v in &vias {
        if active_nets.contains(&v.net) {
            ripped_uuids.insert(v.uuid.clone());
        } else {
            let fid = *name_to_fid.get(&v.net).unwrap_or(&-2);
            grid.stamp_fixed_via(v, fid);
        }
    }
    println!("Active nets: {}, ripped {} original segs/vias", active_nets.len(), ripped_uuids.len());

    // Build NetGroups (so multi-pin nets never self-conflict!)
    struct NetGroup {
        net: String,
        hv: bool,
        conns: Vec<Connection>,
    }
    let mut groups: Vec<NetGroup> = Vec::new();
    let mut sorted_active: Vec<String> = active_nets.iter().cloned().collect();
    sorted_active.sort();
    for net in &sorted_active {
        let cs = build_net_mst_connections(&grid, net);
        if !cs.is_empty() {
            groups.push(NetGroup { net: net.clone(), hv: is_hv_net(net), conns: cs });
        }
    }

    // Also add the 3 special single-bridge connections (+5V, P1_SH, P4_SH) if open!
    for (net, x1, y1, x2, y2) in &open_pairs {
        if net == "+5V" || net == "P1_SH" || net == "P4_SH" {
            let npads: Vec<&PadObs> = grid.pads.iter().filter(|p| p.net == *net).collect();
            if npads.len() >= 2 {
                let p1 = npads.iter().min_by(|a, b| {
                    (a.x - x1).hypot(a.y - y1).partial_cmp(&(b.x - x1).hypot(b.y - y1)).unwrap()
                }).unwrap();
                let p2 = npads.iter().filter(|p| (p.x - p1.x).hypot(p.y - p1.y) > 0.5).min_by(|a, b| {
                    (a.x - x2).hypot(a.y - y2).partial_cmp(&(b.x - x2).hypot(b.y - y2)).unwrap()
                }).unwrap();
                groups.push(NetGroup {
                    net: net.clone(),
                    hv: is_hv_net(net),
                    conns: vec![Connection {
                        net: net.clone(),
                        hv: is_hv_net(net),
                        starts: pad_entries(&grid, p1, net),
                        goals: pad_entries(&grid, p2, net),
                        path: Vec::new(),
                        s_xy: (p1.x, p1.y),
                        e_xy: (p2.x, p2.y),
                    }],
                });
            }
        }
    }

    // Iter 0: check if any connection is walled off by fixed non-plane nets, and auto-promote them!
    let mut newly_promoted: HashSet<String> = HashSet::new();
    for g in &groups {
        let fid = *name_to_fid.get(&g.net).unwrap_or(&-99);
        for c in &g.conns {
            if route_pathfinder_astar(&grid, &c.starts, &c.goals, &c.net, fid, 10.0, false, 100_000).is_none() {
                if let Some((path, _, _)) = route_pathfinder_astar(&grid, &c.starts, &c.goals, &c.net, fid, 10.0, true, 150_000) {
                    for &(gx, gy, gl) in &path {
                        let id = GridState::idx(gx as usize, gy as usize);
                        let f1 = grid.fixed_seg_owner[gl as usize][id];
                        let f2 = grid.fixed_via_owner[id];
                        for f in [f1, f2] {
                            if f >= 0 {
                                let nm = &fid_to_name[f as usize];
                                if !is_plane_net(nm) && nm != "+5V" && !active_nets.contains(nm) && pad_counts.get(nm).copied().unwrap_or(0) <= 10 {
                                    newly_promoted.insert(nm.clone());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if !newly_promoted.is_empty() {
        println!("Auto-promoting {} blocking fixed nets: {:?}", newly_promoted.len(), newly_promoted);
        for nm in &newly_promoted {
            active_nets.insert(nm.clone());
        }
        // Rebuild grid fixed obstacles cleanly
        grid.fixed_seg_owner.iter_mut().for_each(|v| v.fill(-1));
        grid.fixed_via_owner.fill(-1);
        ripped_uuids.clear();
        for s in &segs {
            if active_nets.contains(&s.net) {
                ripped_uuids.insert(s.uuid.clone());
            } else {
                let fid = *name_to_fid.get(&s.net).unwrap_or(&-2);
                grid.stamp_fixed_seg(s, fid);
            }
        }
        for v in &vias {
            if active_nets.contains(&v.net) {
                ripped_uuids.insert(v.uuid.clone());
            } else {
                let fid = *name_to_fid.get(&v.net).unwrap_or(&-2);
                grid.stamp_fixed_via(v, fid);
            }
        }
        let mut sorted_new: Vec<String> = newly_promoted.into_iter().collect();
        sorted_new.sort();
        for net in &sorted_new {
            let cs = build_net_mst_connections(&grid, net);
            if !cs.is_empty() {
                groups.push(NetGroup { net: net.clone(), hv: is_hv_net(net), conns: cs });
            }
        }
    }

    let total_conns: usize = groups.iter().map(|g| g.conns.len()).sum();
    println!("Total PathFinder NetGroups: {} ({} connections)", groups.len(), total_conns);

    // Run PathFinder negotiated congestion loop (by NetGroup!)
    let mut p_occ = 20.0f32;
    let h_inc = 1.5f32;
    for iter in 1..=25 {
        let mut routed_cnt = 0usize;
        let mut failed_cnt = 0usize;
        let mut rerouted_nets = 0usize;

        for gi in 0..groups.len() {
            let cur_paths: Vec<Vec<(u16, u16, u8)>> = groups[gi].conns.iter().map(|c| c.path.clone()).collect();
            let any_empty = cur_paths.iter().any(|p| p.is_empty());
            let need = iter == 1 || any_empty || grid.routes_have_conflict(&cur_paths);
            if !need {
                routed_cnt += groups[gi].conns.len();
                continue;
            }
            // Unstamp ALL existing paths of this net
            let non_empty: Vec<Vec<(u16, u16, u8)>> = cur_paths.into_iter().filter(|p| !p.is_empty()).collect();
            if !non_empty.is_empty() {
                grid.stamp_active_routes(&non_empty, groups[gi].hv, -1);
            }
            rerouted_nets += 1;
            let fid = *name_to_fid.get(&groups[gi].net).unwrap_or(&-99);
            let mut new_paths: Vec<Vec<(u16, u16, u8)>> = Vec::new();
            for ci in 0..groups[gi].conns.len() {
                let c = &mut groups[gi].conns[ci];
                if let Some((path, s_xy, e_xy)) = route_pathfinder_astar(
                    &grid,
                    &c.starts,
                    &c.goals,
                    &c.net,
                    fid,
                    p_occ,
                    false,
                    250_000,
                ) {
                    c.s_xy = s_xy;
                    c.e_xy = e_xy;
                    new_paths.push(path.clone());
                    c.path = path;
                    routed_cnt += 1;
                } else {
                    c.path.clear();
                    failed_cnt += 1;
                }
            }
            if !new_paths.is_empty() {
                grid.stamp_active_routes(&new_paths, groups[gi].hv, 1);
            }
        }

        let all_group_paths: Vec<Vec<Vec<(u16, u16, u8)>>> = groups
            .iter()
            .map(|g| g.conns.iter().filter(|c| !c.path.is_empty()).map(|c| c.path.clone()).collect())
            .collect();
        let refs: Vec<&[Vec<(u16, u16, u8)>]> = all_group_paths.iter().map(|v| v.as_slice()).collect();
        let conflicts = grid.update_history_from_routes(&refs, h_inc);
        let conflicted_nets = all_group_paths.iter().filter(|ps| !ps.is_empty() && grid.routes_have_conflict(ps)).count();
        println!(
            "Iter {:2}: routed={}/{} failed={} rerouted_nets={} conflicted_nets={} conflict_pts={} p_occ={:.0}",
            iter, routed_cnt, total_conns, failed_cnt, rerouted_nets, conflicted_nets, conflicts, p_occ
        );
        if failed_cnt == 0 && conflicted_nets == 0 {
            println!("CONVERGED TO 0 CONFLICTS / 0 UNCONNECTED AT ITER {}!", iter);
            break;
        }
        p_occ = (p_occ * 1.18).min(180.0);
    }

    // Final strict 0-conflict polish pass: rip any still-conflicted net and reroute strictly (occ==0 only)
    for gi in 0..groups.len() {
        let cur_paths: Vec<Vec<(u16, u16, u8)>> = groups[gi].conns.iter().map(|c| c.path.clone()).collect();
        let non_empty: Vec<Vec<(u16, u16, u8)>> = cur_paths.iter().filter(|p| !p.is_empty()).cloned().collect();
        if !non_empty.is_empty() && grid.routes_have_conflict(&non_empty) {
            grid.stamp_active_routes(&non_empty, groups[gi].hv, -1);
            let fid = *name_to_fid.get(&groups[gi].net).unwrap_or(&-99);
            let mut new_paths: Vec<Vec<(u16, u16, u8)>> = Vec::new();
            for ci in 0..groups[gi].conns.len() {
                let c = &mut groups[gi].conns[ci];
                if let Some((path, s_xy, e_xy)) = route_pathfinder_astar(&grid, &c.starts, &c.goals, &c.net, fid, -1.0, false, 300_000) {
                    c.s_xy = s_xy; c.e_xy = e_xy;
                    new_paths.push(path.clone());
                    c.path = path;
                } else {
                    c.path.clear();
                }
            }
            if !new_paths.is_empty() {
                grid.stamp_active_routes(&new_paths, groups[gi].hv, 1);
            }
        }
    }

    // Print any remaining failed or conflicted connections
    for g in &groups {
        let ps: Vec<Vec<(u16, u16, u8)>> = g.conns.iter().filter(|c| !c.path.is_empty()).map(|c| c.path.clone()).collect();
        let has_c = !ps.is_empty() && grid.routes_have_conflict(&ps);
        for c in &g.conns {
            if c.path.is_empty() {
                println!("  UNROUTED: {} ({:.2},{:.2})->({:.2},{:.2})", c.net, c.s_xy.0, c.s_xy.1, c.e_xy.0, c.e_xy.1);
            } else if has_c {
                println!("  CONFLICT: {} ({:.2},{:.2})->({:.2},{:.2})", c.net, c.s_xy.0, c.s_xy.1, c.e_xy.0, c.e_xy.1);
            }
        }
    }

    // Write output kicad_pcb (filter out ripped_uuids, append all routed paths)
    let lines: Vec<&str> = kicad_src.lines().collect();
    let mut filtered = String::with_capacity(kicad_src.len() + 65536);
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim();
        if (t == "(segment" && lines[i].starts_with("\t(segment")) || (t == "(via" && lines[i].starts_with("\t(via")) {
            let mut j = i + 1;
            let mut block_uuid = String::new();
            while j < lines.len() {
                let lt = lines[j].trim();
                if lt.starts_with("(uuid ") {
                    block_uuid = lt[6..lt.len() - 1].trim().trim_matches('"').to_string();
                }
                if lt == ")" { break; }
                j += 1;
            }
            if !ripped_uuids.contains(&block_uuid) {
                for k in i..=j {
                    filtered.push_str(lines[k]);
                    filtered.push('\n');
                }
            }
            i = j + 1;
            continue;
        }
        filtered.push_str(lines[i]);
        filtered.push('\n');
        i += 1;
    }

    let ts_hex = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as u32;
    let mut uid = 1u64;
    let mut extra = String::new();
    for g in &groups {
        let nn = net_num.get(&g.net).copied().unwrap_or(0);
        for c in &g.conns {
            if c.path.is_empty() { continue; }
            extra.push_str(&path_to_kicad(&c.path, c.s_xy, c.e_xy, nn, ts_hex, &mut uid));
        }
    }

    let last_paren = filtered.rfind(')').unwrap();
    let mut out = String::with_capacity(filtered.len() + extra.len());
    out.push_str(&filtered[..last_paren]);
    out.push_str(&extra);
    out.push_str(&filtered[last_paren..]);
    fs::write(kicad_out, out).expect("write kicad_out");
    println!("Wrote {}", kicad_out);
}
