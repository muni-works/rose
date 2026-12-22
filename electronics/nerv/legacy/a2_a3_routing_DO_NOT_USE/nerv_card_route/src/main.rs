use serde::Deserialize;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::f64::consts::PI;
use std::fs;

const GRID: f64 = 0.05;
const GX: usize = 1701;
const GY: usize = 1121;
const KICAD_LAYERS: [&str; 7] = ["F.Cu", "In2.Cu", "In5.Cu", "In6.Cu", "B.Cu", "In4.Cu", "In3.Cu"];

const TRACE_W: f64 = 0.11;
const VIA_D: f64 = 0.35;
const VIA_DRILL: f64 = 0.15;
const DEF_CLR: f64 = 0.108;  // 0.10 + 0.008 margin (JLCPCB 8-layer standard 4 mil)
const HV_CLR: f64 = 0.208;   // 0.20 + 0.008 margin (unchanged HV clearance)
const HOLE_CLR: f64 = 0.158; // 0.15 + 0.008 margin
const EDGE_CLR: f64 = 0.31;  // 0.30 + 0.010 margin

#[derive(Deserialize, Clone, Debug)]
struct Vec2 { x: f64, y: f64 }

#[derive(Deserialize, Clone, Debug)]
struct Pcb {
    footprints: Vec<Footprint>,
}

#[derive(Deserialize, Clone, Debug)]
struct Footprint {
    #[serde(rename = "ref")]
    ref_des: String,
    position: Vec2,
    rotation: f64,
    pads: Vec<Pad>,
}

#[derive(Deserialize, Clone, Debug)]
struct Pad {
    number: String,
    #[serde(rename = "padType")]
    pad_type: String,
    shape: PadShape,
    position: Vec2,
    rotation: f64,
    #[serde(default)]
    drill: Option<Drill>,
    net: Option<String>,
    layers: Vec<String>,
}

#[derive(Deserialize, Clone, Debug)]
struct Drill { diameter: f64 }

#[derive(Deserialize, Clone, Debug)]
#[serde(tag = "type")]
enum PadShape {
    Circle { diameter: f64 },
    Rect { width: f64, height: f64 },
    Oval { width: f64, height: f64 },
    RoundRect { width: f64, height: f64 },
    #[serde(other)]
    Other,
}

#[derive(Deserialize, Clone, Debug)]
struct DrcJson {
    unconnected_items: Vec<DrcItem>,
}

#[derive(Deserialize, Clone, Debug)]
struct DrcItem {
    items: Vec<DrcSubItem>,
}

#[derive(Deserialize, Clone, Debug)]
struct DrcSubItem {
    description: String,
    pos: Vec2,
}

#[derive(Clone, Debug)]
struct WorldPad {
    x: f64,
    y: f64,
    cos_a: f64,
    sin_a: f64,
    hw: f64,
    hh: f64,
    is_circle: bool,
    radius: f64,
    drill: f64,
    layer_mask: u8,
    net: String,
}

#[derive(Clone, Debug)]
struct SegObs {
    x1: f64, y1: f64, x2: f64, y2: f64,
    hw: f64,
    layer: usize,
    net: String,
    uuid: String,
    active: bool,
}

#[derive(Clone, Debug)]
struct ViaObs {
    x: f64, y: f64,
    r: f64,
    drill_r: f64,
    net: String,
    uuid: String,
    active: bool,
}

fn is_hv_net(net: &str) -> bool {
    matches!(
        net,
        "P1_OUT" | "P1_SH" | "P1_SRC"
        | "P2_OUT" | "P2_SH" | "P2_SRC"
        | "P3_OUT" | "P3_SH" | "P3_SRC"
        | "P4_OUT" | "P4_SH" | "P4_SRC"
        | "P5_OUT" | "P5_SH" | "P5_SRC"
        | "VBUS48" | "VIN" | "VIN_F" | "VIN_RAW" | "VIN_S"
    )
}

fn is_plane_net(net: &str) -> bool {
    matches!(net, "GND" | "VBUS48" | "+3V3")
}

fn pair_clr(n1: &str, n2: &str) -> f64 {
    if is_hv_net(n1) || is_hv_net(n2) { HV_CLR } else { DEF_CLR }
}

fn layer_idx(l: &str) -> Option<usize> {
    match l {
        "FCu" | "F.Cu" => Some(0),
        "In2Cu" | "In2.Cu" => Some(1),
        "In5Cu" | "In5.Cu" => Some(2),
        "In6Cu" | "In6.Cu" => Some(3),
        "BCu" | "B.Cu" => Some(4),
        "In4Cu" | "In4.Cu" => Some(5),
        "In3Cu" | "In3.Cu" => Some(6),
        _ => None,
    }
}

fn dist_pt_seg_sq(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len2 = dx * dx + dy * dy;
    if len2 < 1e-12 {
        return (px - x1).powi(2) + (py - y1).powi(2);
    }
    let t = (((px - x1) * dx + (py - y1) * dy) / len2).clamp(0.0, 1.0);
    let cx = x1 + t * dx;
    let cy = y1 + t * dy;
    (px - cx).powi(2) + (py - cy).powi(2)
}

fn dist_seg_seg(ax1: f64, ay1: f64, ax2: f64, ay2: f64, bx1: f64, by1: f64, bx2: f64, by2: f64) -> f64 {
    let cross = |ux: f64, uy: f64, vx: f64, vy: f64| ux * vy - uy * vx;
    let r_x = ax2 - ax1; let r_y = ay2 - ay1;
    let s_x = bx2 - bx1; let s_y = by2 - by1;
    let denom = cross(r_x, r_y, s_x, s_y);
    if denom.abs() > 1e-12 {
        let t = cross(bx1 - ax1, by1 - ay1, s_x, s_y) / denom;
        let u = cross(bx1 - ax1, by1 - ay1, r_x, r_y) / denom;
        if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
            return 0.0;
        }
    }
    let d1 = dist_pt_seg_sq(ax1, ay1, bx1, by1, bx2, by2);
    let d2 = dist_pt_seg_sq(ax2, ay2, bx1, by1, bx2, by2);
    let d3 = dist_pt_seg_sq(bx1, by1, ax1, ay1, ax2, ay2);
    let d4 = dist_pt_seg_sq(bx2, by2, ax1, ay1, ax2, ay2);
    d1.min(d2).min(d3).min(d4).sqrt()
}

fn dist_pt_pad(px: f64, py: f64, pad: &WorldPad) -> f64 {
    let dx = px - pad.x;
    let dy = py - pad.y;
    if pad.is_circle {
        ((dx * dx + dy * dy).sqrt() - pad.radius).max(0.0)
    } else {
        let lx = dx * pad.cos_a + dy * pad.sin_a;
        let ly = -dx * pad.sin_a + dy * pad.cos_a;
        let ox = (lx.abs() - pad.hw).max(0.0);
        let oy = (ly.abs() - pad.hh).max(0.0);
        (ox * ox + oy * oy).sqrt()
    }
}

fn dist_seg_pad(x1: f64, y1: f64, x2: f64, y2: f64, pad: &WorldPad) -> f64 {
    if pad.is_circle {
        return (dist_pt_seg_sq(pad.x, pad.y, x1, y1, x2, y2).sqrt() - pad.radius).max(0.0);
    }
    let to_local = |x: f64, y: f64| {
        let dx = x - pad.x;
        let dy = y - pad.y;
        (dx * pad.cos_a + dy * pad.sin_a, -dx * pad.sin_a + dy * pad.cos_a)
    };
    let (ax, ay) = to_local(x1, y1);
    let (bx, by) = to_local(x2, y2);
    if (ax.abs() <= pad.hw && ay.abs() <= pad.hh) || (bx.abs() <= pad.hw && by.abs() <= pad.hh) {
        return 0.0;
    }
    let hw = pad.hw; let hh = pad.hh;
    let d1 = dist_seg_seg(ax, ay, bx, by, -hw, -hh, hw, -hh);
    let d2 = dist_seg_seg(ax, ay, bx, by, hw, -hh, hw, hh);
    let d3 = dist_seg_seg(ax, ay, bx, by, hw, hh, -hw, hh);
    let d4 = dist_seg_seg(ax, ay, bx, by, -hw, hh, -hw, -hh);
    d1.min(d2).min(d3).min(d4)
}

fn in_board(x: f64, y: f64, margin: f64) -> bool {
    if x < margin || x > 85.0 - margin || y < margin || y > 56.0 - margin {
        return false;
    }
    let c = 2.0 + margin * 0.45;
    if x + y < c { return false; }
    if (85.0 - x) + y < c { return false; }
    if x + (56.0 - y) < c { return false; }
    if (85.0 - x) + (56.0 - y) < c { return false; }
    true
}

fn in_art_logo_bcu(_x: f64, _y: f64) -> bool {
    false
}

fn parse_custom_pad_boxes(kicad_src: &str) -> Vec<WorldPad> {
    let mut out = Vec::new();
    let lines: Vec<&str> = kicad_src.lines().collect();
    let mut fp_x = 0.0f64; let mut fp_y = 0.0f64; let mut fp_rot = 0.0f64;
    let mut in_fp = false;
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim();
        if t.starts_with("(footprint ") {
            in_fp = true;
            fp_x = 0.0; fp_y = 0.0; fp_rot = 0.0;
        } else if in_fp && t.starts_with("(at ") && lines[i].starts_with("\t\t(at ") {
            let parts: Vec<&str> = t.trim_start_matches("(at ").trim_end_matches(')').split_whitespace().collect();
            if parts.len() >= 2 {
                fp_x = parts[0].parse().unwrap_or(0.0);
                fp_y = parts[1].parse().unwrap_or(0.0);
                fp_rot = parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.0);
            }
        } else if in_fp && t.contains("smd custom") {
            let mut px = 0.0f64; let mut py = 0.0f64; let mut prot = 0.0f64;
            let mut sx = 0.0f64; let mut sy = 0.0f64;
            let mut lmask = 0u8;
            let mut net = String::new();
            let mut min_x = f64::INFINITY; let mut max_x = f64::NEG_INFINITY;
            let mut min_y = f64::INFINITY; let mut max_y = f64::NEG_INFINITY;
            let mut depth = 0i32;
            let mut j = i;
            let mut blk = String::new();
            while j < lines.len() {
                let lt = lines[j].trim();
                blk.push_str(lt);
                blk.push(' ');
                for ch in lt.chars() {
                    if ch == '(' { depth += 1; } else if ch == ')' { depth -= 1; }
                }
                if depth <= 0 { break; }
                j += 1;
            }
            if let Some(pos) = blk.find("(at ") {
                let rest = &blk[pos + 4..];
                if let Some(end) = rest.find(')') {
                    let parts: Vec<&str> = rest[..end].split_whitespace().collect();
                    if parts.len() >= 2 {
                        px = parts[0].parse().unwrap_or(0.0);
                        py = parts[1].parse().unwrap_or(0.0);
                        prot = parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    }
                }
            }
            if let Some(pos) = blk.find("(size ") {
                let rest = &blk[pos + 6..];
                if let Some(end) = rest.find(')') {
                    let parts: Vec<&str> = rest[..end].split_whitespace().collect();
                    if parts.len() >= 2 {
                        sx = parts[0].parse().unwrap_or(0.0);
                        sy = parts[1].parse().unwrap_or(0.0);
                    }
                }
            }
            if let Some(pos) = blk.find("(layers ") {
                let rest = &blk[pos + 8..];
                if let Some(end) = rest.find(')') {
                    let ls = &rest[..end];
                    if ls.contains("F.Cu") { lmask |= 1 << 0; }
                    if ls.contains("B.Cu") { lmask |= 1 << 4; }
                }
            }
            if let Some(pos) = blk.find("(net ") {
                let rest = &blk[pos + 5..];
                if let Some(end) = rest.find(')') {
                    let ns = &rest[..end];
                    if let (Some(a), Some(b)) = (ns.find('"'), ns.rfind('"')) {
                        if b > a { net = ns[a + 1..b].to_string(); }
                    }
                }
            }
            // Include anchor pad rect in bbox
            if sx > 0.0 && sy > 0.0 {
                min_x = min_x.min(-sx * 0.5); max_x = max_x.max(sx * 0.5);
                min_y = min_y.min(-sy * 0.5); max_y = max_y.max(sy * 0.5);
            }
            let mut rest = blk.as_str();
            while let Some(pos) = rest.find("(xy ") {
                rest = &rest[pos + 4..];
                if let Some(end) = rest.find(')') {
                    let coords: Vec<&str> = rest[..end].split_whitespace().collect();
                    if coords.len() >= 2 {
                        if let (Ok(x), Ok(y)) = (coords[0].parse::<f64>(), coords[1].parse::<f64>()) {
                            min_x = min_x.min(x); max_x = max_x.max(x);
                            min_y = min_y.min(y); max_y = max_y.max(y);
                        }
                    }
                    rest = &rest[end + 1..];
                } else { break; }
            }
            if min_x < max_x && min_y < max_y && lmask != 0 {
                let fr = -fp_rot * PI / 180.0;
                let pr = -prot * PI / 180.0;
                let cx_loc = (min_x + max_x) * 0.5;
                let cy_loc = (min_y + max_y) * 0.5;
                let hw = (max_x - min_x) * 0.5;
                let hh = (max_y - min_y) * 0.5;
                let wx_pad = fp_x + px * fr.cos() - py * fr.sin();
                let wy_pad = fp_y + px * fr.sin() + py * fr.cos();
                let wx = wx_pad + cx_loc * pr.cos() - cy_loc * pr.sin();
                let wy = wy_pad + cx_loc * pr.sin() + cy_loc * pr.cos();
                out.push(WorldPad {
                    x: wx, y: wy,
                    cos_a: pr.cos(), sin_a: pr.sin(),
                    hw, hh, is_circle: false, radius: hw.hypot(hh),
                    drill: 0.0, layer_mask: lmask, net,
                });
            }
            i = j;
        }
        i += 1;
    }
    out
}

fn parse_kicad_segs_vias(kicad_src: &str, num_to_net: &HashMap<usize, String>) -> (Vec<SegObs>, Vec<ViaObs>) {
    let mut segs = Vec::new();
    let mut vias = Vec::new();
    let lines: Vec<&str> = kicad_src.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim();
        if t == "(segment" && lines[i].starts_with("\t(segment") {
            let mut x1 = 0.0; let mut y1 = 0.0; let mut x2 = 0.0; let mut y2 = 0.0;
            let mut w = 0.15; let mut layer = None; let mut net = String::new(); let mut uuid = String::new();
            let mut j = i + 1;
            while j < lines.len() {
                let lt = lines[j].trim();
                if lt == ")" { break; }
                if lt.starts_with("(start ") {
                    let p: Vec<&str> = lt.trim_start_matches("(start ").trim_end_matches(')').split_whitespace().collect();
                    if p.len() >= 2 { x1 = p[0].parse().unwrap_or(0.0); y1 = p[1].parse().unwrap_or(0.0); }
                } else if lt.starts_with("(end ") {
                    let p: Vec<&str> = lt.trim_start_matches("(end ").trim_end_matches(')').split_whitespace().collect();
                    if p.len() >= 2 { x2 = p[0].parse().unwrap_or(0.0); y2 = p[1].parse().unwrap_or(0.0); }
                } else if lt.starts_with("(width ") {
                    w = lt.trim_start_matches("(width ").trim_end_matches(')').parse().unwrap_or(0.15);
                } else if lt.starts_with("(layer ") {
                    let ln = lt.trim_start_matches("(layer ").trim_end_matches(')').trim_matches('"');
                    layer = layer_idx(ln).or_else(|| match ln {
                        "In1.Cu" => Some(5),
                        "In3.Cu" => Some(6),
                        "In4.Cu" => Some(7),
                        _ => None,
                    });
                } else if lt.starts_with("(net ") {
                    if let Ok(nn) = lt.trim_start_matches("(net ").trim_end_matches(')').parse::<usize>() {
                        if let Some(s) = num_to_net.get(&nn) { net = s.clone(); }
                    }
                } else if lt.starts_with("(uuid ") {
                    uuid = lt.trim_start_matches("(uuid ").trim_end_matches(')').trim_matches('"').to_string();
                }
                j += 1;
            }
            if let Some(li) = layer {
                segs.push(SegObs { x1, y1, x2, y2, hw: w * 0.5, layer: li, net, uuid, active: true });
            }
            i = j;
        } else if t == "(via" && lines[i].starts_with("\t(via") {
            let mut x = 0.0; let mut y = 0.0; let mut size = 0.45; let mut drill = 0.25;
            let mut net = String::new(); let mut uuid = String::new();
            let mut j = i + 1;
            while j < lines.len() {
                let lt = lines[j].trim();
                if lt == ")" { break; }
                if lt.starts_with("(at ") {
                    let p: Vec<&str> = lt.trim_start_matches("(at ").trim_end_matches(')').split_whitespace().collect();
                    if p.len() >= 2 { x = p[0].parse().unwrap_or(0.0); y = p[1].parse().unwrap_or(0.0); }
                } else if lt.starts_with("(size ") {
                    size = lt.trim_start_matches("(size ").trim_end_matches(')').parse().unwrap_or(0.45);
                } else if lt.starts_with("(drill ") {
                    drill = lt.trim_start_matches("(drill ").trim_end_matches(')').parse().unwrap_or(0.25);
                } else if lt.starts_with("(net ") {
                    if let Ok(nn) = lt.trim_start_matches("(net ").trim_end_matches(')').parse::<usize>() {
                        if let Some(s) = num_to_net.get(&nn) { net = s.clone(); }
                    }
                } else if lt.starts_with("(uuid ") {
                    uuid = lt.trim_start_matches("(uuid ").trim_end_matches(')').trim_matches('"').to_string();
                }
                j += 1;
            }
            vias.push(ViaObs { x, y, r: size * 0.5, drill_r: drill * 0.5, net, uuid, active: true });
            i = j;
        }
        i += 1;
    }
    (segs, vias)
}

struct BoardIndex {
    pads: Vec<WorldPad>,
    segs: Vec<SegObs>,
    vias: Vec<ViaObs>,
    pad_grid: HashMap<(i32, i32), Vec<usize>>,
    seg_grid: HashMap<(i32, i32), Vec<usize>>,
    via_grid: HashMap<(i32, i32), Vec<usize>>,
}

impl BoardIndex {
    fn new(pcb: &Pcb, kicad_src: &str, num_to_net: &HashMap<usize, String>) -> Self {
        let mut idx = BoardIndex {
            pads: Vec::new(),
            segs: Vec::new(),
            vias: Vec::new(),
            pad_grid: HashMap::new(),
            seg_grid: HashMap::new(),
            via_grid: HashMap::new(),
        };
        for fp in &pcb.footprints {
            let r = fp.rotation * PI / 180.0;
            let cr = r.cos(); let sr = r.sin();
            for p in &fp.pads {
                let mut lmask = 0u8;
                let mut has_cu = false;
                for l in &p.layers {
                    if let Some(li) = layer_idx(l) { lmask |= 1 << li; has_cu = true; }
                    else if l == "In1Cu" || l == "In3Cu" || l == "In4Cu" || l == "*.Cu" { has_cu = true; }
                }
                let tht = p.pad_type == "THT" || p.pad_type == "NPTH" || p.layers.iter().any(|l| l == "*.Cu");
                if tht { lmask = 0b1111111; has_cu = true; }
                if !has_cu { continue; }
                let wx = fp.position.x + p.position.x * cr - p.position.y * sr;
                let wy = fp.position.y + p.position.x * sr + p.position.y * cr;
                let pr = (fp.rotation + p.rotation) * PI / 180.0;
                let (is_circle, radius, hw, hh) = match p.shape {
                    PadShape::Circle { diameter } => (true, diameter / 2.0, diameter / 2.0, diameter / 2.0),
                    PadShape::Rect { width, height } | PadShape::Oval { width, height } | PadShape::RoundRect { width, height } =>
                        (false, width.hypot(height) / 2.0, width / 2.0, height / 2.0),
                    PadShape::Other => (true, 0.5, 0.5, 0.5),
                };
                let drill = p.drill.as_ref().map(|d| d.diameter).unwrap_or(0.0);
                idx.add_pad(WorldPad {
                    x: wx, y: wy, cos_a: pr.cos(), sin_a: pr.sin(),
                    hw, hh, is_circle, radius, drill, layer_mask: lmask,
                    net: p.net.clone().unwrap_or_default(),
                });
            }
        }
        for wp in parse_custom_pad_boxes(kicad_src) {
            idx.add_pad(wp);
        }
        let (segs, vias) = parse_kicad_segs_vias(kicad_src, num_to_net);
        for s in segs { idx.add_seg(s); }
        for v in vias { idx.add_via(v); }
        idx
    }

    fn add_pad(&mut self, wp: WorldPad) {
        let pi = self.pads.len();
        let reach = wp.radius + 1.0;
        for bx in (wp.x - reach).floor() as i32..=(wp.x + reach).floor() as i32 {
            for by in (wp.y - reach).floor() as i32..=(wp.y + reach).floor() as i32 {
                self.pad_grid.entry((bx, by)).or_default().push(pi);
            }
        }
        self.pads.push(wp);
    }

    fn add_seg(&mut self, s: SegObs) -> usize {
        let si = self.segs.len();
        let reach = s.hw + 0.6;
        for bx in (s.x1.min(s.x2) - reach).floor() as i32..=(s.x1.max(s.x2) + reach).floor() as i32 {
            for by in (s.y1.min(s.y2) - reach).floor() as i32..=(s.y1.max(s.y2) + reach).floor() as i32 {
                self.seg_grid.entry((bx, by)).or_default().push(si);
            }
        }
        self.segs.push(s);
        si
    }

    fn add_via(&mut self, v: ViaObs) -> usize {
        let vi = self.vias.len();
        let reach = v.r + 0.6;
        for bx in (v.x - reach).floor() as i32..=(v.x + reach).floor() as i32 {
            for by in (v.y - reach).floor() as i32..=(v.y + reach).floor() as i32 {
                self.via_grid.entry((bx, by)).or_default().push(vi);
            }
        }
        self.vias.push(v);
        vi
    }

    // Strict pad/edge check (never violable even in soft mode)
    fn seg_pads_clear(&self, x1: f64, y1: f64, x2: f64, y2: f64, hw: f64, layer: usize, net: &str) -> bool {
        if !in_board(x1, y1, EDGE_CLR) || !in_board(x2, y2, EDGE_CLR) { return false; }
        if layer == 4 && (in_art_logo_bcu(x1, y1) || in_art_logo_bcu(x2, y2) || in_art_logo_bcu((x1+x2)*0.5, (y1+y2)*0.5)) { return false; }
        let lbit = 1u8 << layer;
        for bx in (x1.min(x2) - 0.5).floor() as i32..=(x1.max(x2) + 0.5).floor() as i32 {
            for by in (y1.min(y2) - 0.5).floor() as i32..=(y1.max(y2) + 0.5).floor() as i32 {
                if let Some(ps) = self.pad_grid.get(&(bx, by)) {
                    for &pi in ps {
                        let p = &self.pads[pi];
                        if p.net == net || (p.layer_mask & lbit) == 0 { continue; }
                        if dist_seg_pad(x1, y1, x2, y2, p) < hw + pair_clr(net, &p.net) { return false; }
                    }
                }
            }
        }
        true
    }

    fn seg_clear(&self, x1: f64, y1: f64, x2: f64, y2: f64, hw: f64, layer: usize, net: &str) -> bool {
        if !self.seg_pads_clear(x1, y1, x2, y2, hw, layer, net) { return false; }
        for bx in (x1.min(x2) - 0.5).floor() as i32..=(x1.max(x2) + 0.5).floor() as i32 {
            for by in (y1.min(y2) - 0.5).floor() as i32..=(y1.max(y2) + 0.5).floor() as i32 {
                if let Some(ss) = self.seg_grid.get(&(bx, by)) {
                    for &si in ss {
                        let s = &self.segs[si];
                        if !s.active || s.layer != layer || s.net == net { continue; }
                        if dist_seg_seg(x1, y1, x2, y2, s.x1, s.y1, s.x2, s.y2) < hw + s.hw + pair_clr(net, &s.net) { return false; }
                    }
                }
                if let Some(vs) = self.via_grid.get(&(bx, by)) {
                    for &vi in vs {
                        let v = &self.vias[vi];
                        if !v.active || v.net == net { continue; }
                        if dist_pt_seg_sq(v.x, v.y, x1, y1, x2, y2).sqrt() < hw + v.r + pair_clr(net, &v.net) { return false; }
                    }
                }
            }
        }
        true
    }

    // Soft cost: None = hard blocked (pad/edge/plane-net); Some(k) = crosses k signal obstacles
    fn seg_soft_cost(&self, x1: f64, y1: f64, x2: f64, y2: f64, hw: f64, layer: usize, net: &str) -> Option<i32> {
        if !self.seg_pads_clear(x1, y1, x2, y2, hw, layer, net) { return None; }
        let mut hits = 0i32;
        for bx in (x1.min(x2) - 0.5).floor() as i32..=(x1.max(x2) + 0.5).floor() as i32 {
            for by in (y1.min(y2) - 0.5).floor() as i32..=(y1.max(y2) + 0.5).floor() as i32 {
                if let Some(ss) = self.seg_grid.get(&(bx, by)) {
                    for &si in ss {
                        let s = &self.segs[si];
                        if !s.active || s.layer != layer || s.net == net { continue; }
                        if dist_seg_seg(x1, y1, x2, y2, s.x1, s.y1, s.x2, s.y2) < hw + s.hw + pair_clr(net, &s.net) {
                            if s.net == "__LOCKED__" { return None; }
                            hits += if is_hv_net(&s.net) { 10 } else if is_plane_net(&s.net) { 4 } else { 1 };
                        }
                    }
                }
                if let Some(vs) = self.via_grid.get(&(bx, by)) {
                    for &vi in vs {
                        let v = &self.vias[vi];
                        if !v.active || v.net == net { continue; }
                        if dist_pt_seg_sq(v.x, v.y, x1, y1, x2, y2).sqrt() < hw + v.r + pair_clr(net, &v.net) {
                            if v.net == "__LOCKED__" { return None; }
                            hits += if is_plane_net(&v.net) { 2 } else { 1 };
                        }
                    }
                }
            }
        }
        Some(hits)
    }

    fn via_pads_clear(&self, x: f64, y: f64, net: &str) -> bool {
        if !in_board(x, y, EDGE_CLR + VIA_D * 0.5) || in_art_logo_bcu(x, y) { return false; }
        let vr = VIA_D * 0.5; let dr = VIA_DRILL * 0.5;
        for bx in (x - 0.6).floor() as i32..=(x + 0.6).floor() as i32 {
            for by in (y - 0.6).floor() as i32..=(y + 0.6).floor() as i32 {
                if let Some(ps) = self.pad_grid.get(&(bx, by)) {
                    for &pi in ps {
                        let p = &self.pads[pi];
                        if p.net == net {
                            if p.drill > 0.0 && (x - p.x).hypot(y - p.y) < dr + p.drill * 0.5 + HOLE_CLR { return false; }
                            continue;
                        }
                        if dist_pt_pad(x, y, p) < vr + pair_clr(net, &p.net) { return false; }
                        if p.drill > 0.0 && (x - p.x).hypot(y - p.y) < dr + p.drill * 0.5 + HOLE_CLR { return false; }
                    }
                }
            }
        }
        true
    }

    fn via_clear(&self, x: f64, y: f64, net: &str) -> bool {
        if !self.via_pads_clear(x, y, net) { return false; }
        let vr = VIA_D * 0.5; let dr = VIA_DRILL * 0.5;
        for bx in (x - 0.6).floor() as i32..=(x + 0.6).floor() as i32 {
            for by in (y - 0.6).floor() as i32..=(y + 0.6).floor() as i32 {
                if let Some(ss) = self.seg_grid.get(&(bx, by)) {
                    for &si in ss {
                        let s = &self.segs[si];
                        if !s.active || s.net == net { continue; }
                        if dist_pt_seg_sq(x, y, s.x1, s.y1, s.x2, s.y2).sqrt() < vr + s.hw + pair_clr(net, &s.net) { return false; }
                    }
                }
                if let Some(vs) = self.via_grid.get(&(bx, by)) {
                    for &vi in vs {
                        let v = &self.vias[vi];
                        if !v.active { continue; }
                        let d = (x - v.x).hypot(y - v.y);
                        if v.net == net {
                            if d > 0.01 && d < dr + v.drill_r + HOLE_CLR { return false; }
                            continue;
                        }
                        if d < (vr + v.r + pair_clr(net, &v.net)).max(dr + v.drill_r + HOLE_CLR) { return false; }
                    }
                }
            }
        }
        true
    }

    fn via_soft_cost(&self, x: f64, y: f64, net: &str) -> Option<i32> {
        if !self.via_pads_clear(x, y, net) { return None; }
        let vr = VIA_D * 0.5; let dr = VIA_DRILL * 0.5;
        let mut hits = 0i32;
        for bx in (x - 0.6).floor() as i32..=(x + 0.6).floor() as i32 {
            for by in (y - 0.6).floor() as i32..=(y + 0.6).floor() as i32 {
                if let Some(ss) = self.seg_grid.get(&(bx, by)) {
                    for &si in ss {
                        let s = &self.segs[si];
                        if !s.active || s.net == net { continue; }
                        if dist_pt_seg_sq(x, y, s.x1, s.y1, s.x2, s.y2).sqrt() < vr + s.hw + pair_clr(net, &s.net) {
                            if s.layer >= 7 || s.net == "__LOCKED__" { return None; }
                            hits += if is_hv_net(&s.net) { 10 } else if is_plane_net(&s.net) { 4 } else { 1 };
                        }
                    }
                }
                if let Some(vs) = self.via_grid.get(&(bx, by)) {
                    for &vi in vs {
                        let v = &self.vias[vi];
                        if !v.active { continue; }
                        let d = (x - v.x).hypot(y - v.y);
                        if v.net == net {
                            if d > 0.01 && d < dr + v.drill_r + HOLE_CLR { return None; }
                            continue;
                        }
                        if d < (vr + v.r + pair_clr(net, &v.net)).max(dr + v.drill_r + HOLE_CLR) {
                            if v.net == "__LOCKED__" { return None; }
                            hits += if is_plane_net(&v.net) { 2 } else { 1 };
                        }
                    }
                }
            }
        }
        Some(hits)
    }

    fn collect_conflicts(&self, segs: &[NewSeg], vias: &[NewVia], net: &str) -> (HashSet<usize>, HashSet<usize>, HashSet<String>) {
        let mut c_segs = HashSet::new();
        let mut c_vias = HashSet::new();
        let mut c_nets = HashSet::new();
        for ns in segs {
            let hw = ns.w * 0.5;
            for (si, s) in self.segs.iter().enumerate() {
                if !s.active || s.layer != ns.layer || s.net == net { continue; }
                if dist_seg_seg(ns.x1, ns.y1, ns.x2, ns.y2, s.x1, s.y1, s.x2, s.y2) < hw + s.hw + pair_clr(net, &s.net) {
                    c_segs.insert(si);
                    c_nets.insert(s.net.clone());
                }
            }
            for (vi, v) in self.vias.iter().enumerate() {
                if !v.active || v.net == net { continue; }
                if dist_pt_seg_sq(v.x, v.y, ns.x1, ns.y1, ns.x2, ns.y2).sqrt() < hw + v.r + pair_clr(net, &v.net) {
                    c_vias.insert(vi);
                    c_nets.insert(v.net.clone());
                }
            }
        }
        let vr = VIA_D * 0.5; let dr = VIA_DRILL * 0.5;
        for nv in vias {
            for (si, s) in self.segs.iter().enumerate() {
                if !s.active || s.net == net { continue; }
                if dist_pt_seg_sq(nv.x, nv.y, s.x1, s.y1, s.x2, s.y2).sqrt() < vr + s.hw + pair_clr(net, &s.net) {
                    c_segs.insert(si);
                    c_nets.insert(s.net.clone());
                }
            }
            for (vi, v) in self.vias.iter().enumerate() {
                if !v.active || v.net == net { continue; }
                let d = (nv.x - v.x).hypot(nv.y - v.y);
                if d < (vr + v.r + pair_clr(net, &v.net)).max(dr + v.drill_r + HOLE_CLR) {
                    c_vias.insert(vi);
                    c_nets.insert(v.net.clone());
                }
            }
        }
        (c_segs, c_vias, c_nets)
    }

    fn component_points(&self, sx: f64, sy: f64, sl: Option<usize>, net: &str) -> Vec<(f64, f64, Option<usize>)> {
        let mut pts = vec![(sx, sy, sl)];
        let mut used_seg = vec![false; self.segs.len()];
        let mut used_via = vec![false; self.vias.len()];
        let mut used_pad = vec![false; self.pads.len()];
        let mut qi = 0;
        while qi < pts.len() && pts.len() < 2000 {
            let (cx, cy, cl) = pts[qi];
            qi += 1;
            // First check if (cx, cy, cl) touches a pad of `net`, and if so pull in all segs/vias touching that pad!
            for (pi, p) in self.pads.iter().enumerate() {
                if used_pad[pi] || p.net != net { continue; }
                if let Some(l) = cl { if (p.layer_mask & (1 << l)) == 0 { continue; } }
                if dist_pt_pad(cx, cy, p) < 0.03 {
                    used_pad[pi] = true;
                    let pl = if p.layer_mask == 0b1111111 { None } else {
                        (0..7).find(|&l| (p.layer_mask & (1 << l)) != 0)
                    };
                    pts.push((p.x, p.y, pl));
                    for (si, s) in self.segs.iter().enumerate() {
                        if used_seg[si] || !s.active || s.layer >= 7 || s.net != net { continue; }
                        if (p.layer_mask & (1 << s.layer)) == 0 { continue; }
                        if dist_seg_pad(s.x1, s.y1, s.x2, s.y2, p) < s.hw + 0.02 {
                            used_seg[si] = true;
                            pts.push((s.x1, s.y1, Some(s.layer)));
                            pts.push((s.x2, s.y2, Some(s.layer)));
                        }
                    }
                    for (vi, v) in self.vias.iter().enumerate() {
                        if used_via[vi] || !v.active || v.net != net { continue; }
                        if dist_pt_pad(v.x, v.y, p) < v.r + 0.02 {
                            used_via[vi] = true;
                            pts.push((v.x, v.y, None));
                        }
                    }
                }
            }
            for (si, s) in self.segs.iter().enumerate() {
                if used_seg[si] || !s.active || s.layer >= 7 || s.net != net { continue; }
                if let Some(l) = cl { if l != s.layer { continue; } }
                if dist_pt_seg_sq(cx, cy, s.x1, s.y1, s.x2, s.y2).sqrt() < s.hw + 0.02 {
                    used_seg[si] = true;
                    pts.push((s.x1, s.y1, Some(s.layer)));
                    pts.push((s.x2, s.y2, Some(s.layer)));
                }
            }
            for (vi, v) in self.vias.iter().enumerate() {
                if used_via[vi] || !v.active || v.net != net { continue; }
                if (cx - v.x).hypot(cy - v.y) < v.r + 0.02 {
                    used_via[vi] = true;
                    pts.push((v.x, v.y, None));
                }
            }
        }
        pts
    }

    // All connected components of all pads of `net` (using currently active segs & vias)
    fn net_pad_components(&self, net: &str) -> Vec<Vec<(f64, f64, Option<usize>)>> {
        let mut net_pads: Vec<usize> = Vec::new();
        for (pi, p) in self.pads.iter().enumerate() {
            if p.net == net { net_pads.push(pi); }
        }
        let mut visited_pad: HashSet<usize> = HashSet::new();
        let mut comps = Vec::new();
        for &pi in &net_pads {
            if visited_pad.contains(&pi) { continue; }
            let p = &self.pads[pi];
            let pl = if p.layer_mask == 0b1111111 { None } else {
                (0..7).find(|&l| (p.layer_mask & (1 << l)) != 0)
            };
            let pts = self.component_points(p.x, p.y, pl, net);
            for &pj in &net_pads {
                let q = &self.pads[pj];
                if pts.iter().any(|&(x, y, l)| (l.is_none() || (q.layer_mask & (1 << l.unwrap())) != 0) && dist_pt_pad(x, y, q) < 0.03) {
                    visited_pad.insert(pj);
                }
            }
            comps.push(pts);
        }
        comps
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct Node { f: i32, g: i32, x: u16, y: u16, l: u8 }
impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f.cmp(&self.f).then_with(|| other.g.cmp(&self.g))
    }
}
impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}

fn parse_net_and_layer(desc: &str) -> (String, Option<usize>) {
    let net = if let (Some(a), Some(b)) = (desc.find('['), desc.find(']')) {
        desc[a + 1..b].to_string()
    } else { String::new() };
    let layer = if desc.contains("on F.Cu - B.Cu") { None }
    else if desc.contains("on F.Cu") { Some(0) }
    else if desc.contains("on In2.Cu") { Some(1) }
    else if desc.contains("on In5.Cu") { Some(2) }
    else if desc.contains("on In6.Cu") { Some(3) }
    else if desc.contains("on B.Cu") { Some(4) }
    else { None };
    (net, layer)
}

#[derive(Clone, Debug)]
struct NewSeg { x1: f64, y1: f64, x2: f64, y2: f64, w: f64, layer: usize, net: String }
#[derive(Clone, Debug)]
struct NewVia { x: f64, y: f64, net: String }

fn find_entries_multi(idx: &BoardIndex, pts: &[(f64, f64, Option<usize>)], net: &str, radius_mm: f64, soft: bool) -> Vec<(usize, usize, usize, f64, f64)> {
    let mut out = Vec::new();
    let mut seen: HashSet<(usize, usize, usize)> = HashSet::new();
    let r_steps = (radius_mm / GRID).ceil() as isize;
    for &(x, y, l_opt) in pts {
        let layers: Vec<usize> = match l_opt { Some(l) => vec![l], None => vec![0, 1, 2, 3, 4] };
        let gx0 = (x / GRID).round() as isize;
        let gy0 = (y / GRID).round() as isize;
        for &l in &layers {
            let mut found = 0;
            for rad in 0..=r_steps {
                for dx in -rad..=rad {
                    for dy in -rad..=rad {
                        if dx.abs().max(dy.abs()) != rad { continue; }
                        let gx = gx0 + dx; let gy = gy0 + dy;
                        if gx < 5 || gx >= (GX as isize) - 5 || gy < 5 || gy >= (GY as isize) - 5 { continue; }
                        let key = (gx as usize, gy as usize, l);
                        if seen.contains(&key) { continue; }
                        let px = gx as f64 * GRID; let py = gy as f64 * GRID;
                        if (px - x).hypot(py - y) > radius_mm + 1e-6 { continue; }
                        let ok = if soft {
                            idx.seg_soft_cost(x, y, px, py, TRACE_W * 0.5, l, net).is_some()
                        } else {
                            idx.seg_clear(x, y, px, py, TRACE_W * 0.5, l, net)
                        };
                        if ok {
                            seen.insert(key);
                            out.push((gx as usize, gy as usize, l, x, y));
                            found += 1;
                            if found >= 10 { break; }
                        }
                    }
                    if found >= 10 { break; }
                }
                if found >= 7 { break; }
            }
        }
    }
    out
}

fn reconstruct(
    path: &[(u16, u16, u8)],
    start_xy: (f64, f64),
    end_xy: Option<(f64, f64)>,
    net: &str,
    add_end_via: bool,
) -> (Vec<NewSeg>, Vec<NewVia>) {
    let mut segs = Vec::new();
    let mut vias = Vec::new();
    let first = path[0];
    let fxf = first.0 as f64 * GRID; let fyf = first.1 as f64 * GRID;
    if (start_xy.0 - fxf).hypot(start_xy.1 - fyf) > 0.005 {
        segs.push(NewSeg { x1: start_xy.0, y1: start_xy.1, x2: fxf, y2: fyf, w: TRACE_W, layer: first.2 as usize, net: net.to_string() });
    }
    let mut i = 0;
    while i + 1 < path.len() {
        let (x1, y1, l1) = path[i];
        let (x2, y2, l2) = path[i + 1];
        if l1 != l2 {
            vias.push(NewVia { x: x1 as f64 * GRID, y: y1 as f64 * GRID, net: net.to_string() });
            i += 1;
            continue;
        }
        let dx = x2 as i32 - x1 as i32;
        let dy = y2 as i32 - y1 as i32;
        let mut j = i + 1;
        while j + 1 < path.len() {
            let (ax, ay, al) = path[j];
            let (bx, by, bl) = path[j + 1];
            if al == l1 && bl == l1 && (bx as i32 - ax as i32) == dx && (by as i32 - ay as i32) == dy {
                j += 1;
            } else { break; }
        }
        let (ex, ey, _) = path[j];
        segs.push(NewSeg {
            x1: x1 as f64 * GRID, y1: y1 as f64 * GRID,
            x2: ex as f64 * GRID, y2: ey as f64 * GRID,
            w: TRACE_W, layer: l1 as usize, net: net.to_string(),
        });
        i = j;
    }
    let last = *path.last().unwrap();
    let lxf = last.0 as f64 * GRID; let lyf = last.1 as f64 * GRID;
    if add_end_via {
        vias.push(NewVia { x: lxf, y: lyf, net: net.to_string() });
    }
    if let Some((tx, ty)) = end_xy {
        if (tx - lxf).hypot(ty - lyf) > 0.005 {
            segs.push(NewSeg { x1: lxf, y1: lyf, x2: tx, y2: ty, w: TRACE_W, layer: last.2 as usize, net: net.to_string() });
        }
    }
    (segs, vias)
}

// A* from c1 until reaching ANY legal via site (for VBUS48 / +3V3 planes!)
fn route_astar_to_plane(idx: &BoardIndex, c1: &[(f64, f64, Option<usize>)], net: &str, soft: bool, max_exp: usize) -> Option<(Vec<NewSeg>, Vec<NewVia>)> {
    let starts = find_entries_multi(idx, c1, net, 1.5, soft);
    if starts.is_empty() { return None; }
    let mut start_map = HashMap::new();
    let mut dist: HashMap<(u16, u16, u8), i32> = HashMap::new();
    let mut parent: HashMap<(u16, u16, u8), (u16, u16, u8)> = HashMap::new();
    let mut heap = BinaryHeap::new();
    for &(gx, gy, gl, ox, oy) in &starts {
        let key = (gx as u16, gy as u16, gl as u8);
        let init_g = (((gx as f64 * GRID - ox).hypot(gy as f64 * GRID - oy)) * 100.0) as i32;
        if dist.get(&key).map_or(true, |&d| init_g < d) {
            dist.insert(key, init_g);
            start_map.insert(key, (ox, oy));
            heap.push(Node { f: init_g, g: init_g, x: key.0, y: key.1, l: key.2 });
        }
    }
    let dirs: [(isize, isize, i32); 8] = [(1,0,10),(-1,0,10),(0,1,10),(0,-1,10),(1,1,14),(1,-1,14),(-1,1,14),(-1,-1,14)];
    let mut exp = 0;
    let mut hit = None;
    while let Some(cur) = heap.pop() {
        let key = (cur.x, cur.y, cur.l);
        if dist.get(&key).copied().unwrap_or(i32::MAX) < cur.g { continue; }
        let cx = cur.x as f64 * GRID; let cy = cur.y as f64 * GRID;
        let via_ok = if soft { idx.via_soft_cost(cx, cy, net).map_or(false, |h| h == 0) } else { idx.via_clear(cx, cy, net) };
        if via_ok {
            hit = Some(key);
            break;
        }
        exp += 1;
        if exp > max_exp { break; }
        let cl = cur.l as usize;
        for &(dx, dy, cost) in &dirs {
            let nx = cur.x as isize + dx; let ny = cur.y as isize + dy;
            if nx < 6 || nx >= (GX as isize) - 6 || ny < 6 || ny >= (GY as isize) - 6 { continue; }
            let nkey = (nx as u16, ny as u16, cur.l);
            let nxf = nx as f64 * GRID; let nyf = ny as f64 * GRID;
            let extra = if soft {
                match idx.seg_soft_cost(cx, cy, nxf, nyf, TRACE_W * 0.5, cl, net) {
                    Some(h) => h * 200,
                    None => continue,
                }
            } else {
                if !idx.seg_clear(cx, cy, nxf, nyf, TRACE_W * 0.5, cl, net) { continue; }
                0
            };
            let ng = cur.g + cost + extra;
            if dist.get(&nkey).copied().unwrap_or(i32::MAX) <= ng { continue; }
            dist.insert(nkey, ng);
            parent.insert(nkey, key);
            heap.push(Node { f: ng, g: ng, x: nkey.0, y: nkey.1, l: nkey.2 });
        }
    }
    let end_key = hit?;
    let mut path = vec![end_key];
    let mut k = end_key;
    while let Some(&p) = parent.get(&k) { path.push(p); k = p; }
    path.reverse();
    let start_xy = start_map[&path[0]];
    Some(reconstruct(&path, start_xy, None, net, true))
}

fn route_astar_core(
    idx: &BoardIndex,
    c1: &[(f64, f64, Option<usize>)],
    c2: &[(f64, f64, Option<usize>)],
    net: &str,
    soft: bool,
    max_expansions: usize,
) -> Option<(Vec<NewSeg>, Vec<NewVia>)> {
    if !soft {
        for &(sx, sy, sl) in c1 {
            for &(tx, ty, tl) in c2 {
                if (sx - tx).hypot(sy - ty) > 8.0 { continue; }
                if let (Some(l1), Some(l2)) = (sl, tl) {
                    if l1 == l2 && idx.seg_clear(sx, sy, tx, ty, TRACE_W * 0.5, l1, net) {
                        return Some((vec![NewSeg { x1: sx, y1: sy, x2: tx, y2: ty, w: TRACE_W, layer: l1, net: net.to_string() }], vec![]));
                    }
                }
            }
        }
    }
    let (mut starts, mut goals) = (
        find_entries_multi(idx, c1, net, 1.5, soft),
        find_entries_multi(idx, c2, net, 1.5, soft),
    );
    if starts.is_empty() || goals.is_empty() {
        if soft { println!("    [astar {}] empty entries: starts={} goals={}", net, starts.len(), goals.len()); }
        return None;
    }
    if starts.len() > goals.len() {
        std::mem::swap(&mut starts, &mut goals);
    }

    let mut start_map = HashMap::new();
    let mut goal_map = HashMap::new();
    for &(gx, gy, gl, ox, oy) in &goals {
        goal_map.insert((gx as u16, gy as u16, gl as u8), (ox, oy));
    }

    let mut min_xf = 85.0f64; let mut max_xf = 0.0f64;
    let mut min_yf = 56.0f64; let mut max_yf = 0.0f64;
    for &(gx, gy, ..) in starts.iter().chain(goals.iter()) {
        let x = gx as f64 * GRID; let y = gy as f64 * GRID;
        min_xf = min_xf.min(x); max_xf = max_xf.max(x);
        min_yf = min_yf.min(y); max_yf = max_yf.max(y);
    }
    let margin = if soft { 14.0 } else { 18.0 };
    let min_x = ((min_xf - margin).max(0.5) / GRID).floor() as usize;
    let max_x = ((max_xf + margin).min(84.5) / GRID).ceil() as usize;
    let min_y = ((min_yf - margin).max(0.5) / GRID).floor() as usize;
    let max_y = ((max_yf + margin).min(55.5) / GRID).ceil() as usize;

    let goal_pts: Vec<(i32, i32, u8)> = goals.iter().take(24).map(|g| (g.0 as i32, g.1 as i32, g.2 as u8)).collect();
    let h_mul = if soft { 15 } else { 13 };
    let heur = |x: usize, y: usize, l: u8| -> i32 {
        let mut best = i32::MAX;
        for &(gx, gy, gl) in &goal_pts {
            let dx = (x as i32 - gx).abs();
            let dy = (y as i32 - gy).abs();
            let d = (dx.min(dy) * 14 + (dx.max(dy) - dx.min(dy)) * 10 + if l == gl { 0 } else { 65 }) * h_mul / 10;
            if d < best { best = d; }
        }
        best
    };

    let mut dist: HashMap<(u16, u16, u8), i32> = HashMap::new();
    let mut parent: HashMap<(u16, u16, u8), (u16, u16, u8)> = HashMap::new();
    let mut heap = BinaryHeap::new();

    for &(gx, gy, gl, ox, oy) in &starts {
        let key = (gx as u16, gy as u16, gl as u8);
        let init_g = (((gx as f64 * GRID - ox).hypot(gy as f64 * GRID - oy)) * 100.0) as i32;
        if dist.get(&key).map_or(true, |&d| init_g < d) {
            dist.insert(key, init_g);
            start_map.insert(key, (ox, oy));
            heap.push(Node { f: init_g + heur(gx, gy, key.2), g: init_g, x: key.0, y: key.1, l: key.2 });
        }
    }

    let dirs: [(isize, isize, i32); 8] = [(1,0,10),(-1,0,10),(0,1,10),(0,-1,10),(1,1,14),(1,-1,14),(-1,1,14),(-1,-1,14)];
    let mut expansions = 0usize;
    let mut hit = None;

    while let Some(cur) = heap.pop() {
        let key = (cur.x, cur.y, cur.l);
        if dist.get(&key).copied().unwrap_or(i32::MAX) < cur.g { continue; }
        if goal_map.contains_key(&key) { hit = Some(key); break; }
        expansions += 1;
        if expansions > max_expansions { break; }

        let cx = cur.x as f64 * GRID; let cy = cur.y as f64 * GRID; let cl = cur.l as usize;
        for &(dx, dy, cost) in &dirs {
            let nx = cur.x as isize + dx; let ny = cur.y as isize + dy;
            if nx < min_x as isize || nx > max_x as isize || ny < min_y as isize || ny > max_y as isize { continue; }
            let nkey = (nx as u16, ny as u16, cur.l);
            let nxf = nx as f64 * GRID; let nyf = ny as f64 * GRID;
            let extra = if soft {
                match idx.seg_soft_cost(cx, cy, nxf, nyf, TRACE_W * 0.5, cl, net) {
                    Some(h) => h * 35,
                    None => continue,
                }
            } else {
                if !idx.seg_clear(cx, cy, nxf, nyf, TRACE_W * 0.5, cl, net) { continue; }
                0
            };
            let ng = cur.g + cost + extra;
            if dist.get(&nkey).copied().unwrap_or(i32::MAX) <= ng { continue; }
            dist.insert(nkey, ng);
            parent.insert(nkey, key);
            let h_w = 2;
            heap.push(Node { f: ng + heur(nx as usize, ny as usize, cur.l) * h_w, g: ng, x: nkey.0, y: nkey.1, l: nkey.2 });
        }

        let via_cost = 65;
        let mut via_extra: Option<Option<i32>> = None;
        for nl in 0..7u8 {
            if nl == cur.l { continue; }
            let nkey = (cur.x, cur.y, nl);
            let ve = *via_extra.get_or_insert_with(|| {
                if soft { idx.via_soft_cost(cx, cy, net).map(|h| h * 45) }
                else if idx.via_clear(cx, cy, net) { Some(0) } else { None }
            });
            let extra = match ve { Some(e) => e, None => break };
            let ng = cur.g + via_cost + extra;
            if dist.get(&nkey).copied().unwrap_or(i32::MAX) <= ng { continue; }
            dist.insert(nkey, ng);
            parent.insert(nkey, key);
            let h_w = 2;
            heap.push(Node { f: ng + heur(cur.x as usize, cur.y as usize, nl) * h_w, g: ng, x: nkey.0, y: nkey.1, l: nkey.2 });
        }
    }

    if hit.is_none() && soft {
        let mut best_d = i32::MAX;
        let mut best_k = (0u16, 0u16, 0u8);
        for &k in dist.keys() {
            let h = heur(k.0 as usize, k.1 as usize, k.2);
            if h < best_d { best_d = h; best_k = k; }
        }
        println!("    [astar {}] no hit: exp={} closest=({:.2},{:.2},L{}) d={:.2}mm goal=({:.2},{:.2})",
            net, expansions, best_k.0 as f64 * GRID, best_k.1 as f64 * GRID, best_k.2, best_d as f64 * GRID / 10.0,
            goal_pts[0].0 as f64 * GRID, goal_pts[0].1 as f64 * GRID);
    }
    let end_key = hit?;
    let mut path = vec![end_key];
    let mut k = end_key;
    while let Some(&p) = parent.get(&k) { path.push(p); k = p; }
    path.reverse();
    let start_xy = start_map[&path[0]];
    let end_xy = goal_map[&end_key];
    Some(reconstruct(&path, start_xy, Some(end_xy), net, false))
}

// Reconnect all disconnected pad components of `net` with strict 0-violation A*
fn reconnect_net(idx: &mut BoardIndex, net: &str, target_comps: usize, added_segs: &mut Vec<usize>, added_vias: &mut Vec<usize>) -> bool {
    let mut prev_len = usize::MAX;
    for _iter in 0..8 {
        let comps = idx.net_pad_components(net);
        if comps.len() <= target_comps { return true; }
        if comps.len() >= prev_len { return false; }
        prev_len = comps.len();
        // Connect the closest pair of components!
        let mut best_i = 0;
        let mut best_j = 1;
        let mut best_d = f64::INFINITY;
        for i in 0..comps.len() {
            for j in (i + 1)..comps.len() {
                for &(x1, y1, _) in &comps[i] {
                    for &(x2, y2, _) in &comps[j] {
                        let d = (x1 - x2).hypot(y1 - y2);
                        if d < best_d { best_d = d; best_i = i; best_j = j; }
                    }
                }
            }
        }
        if let Some((segs, vias)) = route_astar_core(idx, &comps[best_i], &comps[best_j], net, false, 1_200_000) {
            for s in segs {
                let si = idx.add_seg(SegObs {
                    x1: s.x1, y1: s.y1, x2: s.x2, y2: s.y2,
                    hw: s.w * 0.5, layer: s.layer, net: s.net, uuid: String::new(), active: true,
                });
                added_segs.push(si);
            }
            for v in vias {
                let vi = idx.add_via(ViaObs {
                    x: v.x, y: v.y, r: VIA_D * 0.5, drill_r: VIA_DRILL * 0.5, net: v.net, uuid: String::new(), active: true,
                });
                added_vias.push(vi);
            }
        } else {
            return false;
        }
    }
    idx.net_pad_components(net).len() <= target_comps
}

fn try_rrr(
    idx: &mut BoardIndex,
    c1: &[(f64, f64, Option<usize>)],
    c2: &[(f64, f64, Option<usize>)],
    net: &str,
    plane_target: bool,
    open_nets: &HashSet<String>,
) -> Option<(Vec<usize>, Vec<usize>, Vec<usize>, Vec<usize>)> {
    // 1) Soft A* to find minimal blocking set
    let soft_res = if plane_target {
        route_astar_to_plane(idx, c1, net, true, 400_000)
    } else {
        route_astar_core(idx, c1, c2, net, true, 1_200_000)
    };
    let soft_res = match soft_res {
        Some(r) => r,
        None => {
            println!("  [diag {}] soft A* found no path (pad/plane walled)", net);
            return None;
        }
    };
    let (c_segs, c_vias, mut c_nets) = idx.collect_conflicts(&soft_res.0, &soft_res.1, net);
    if c_nets.is_empty() || c_nets.len() > 22 {
        println!("  [diag {}] c_nets={:?} (segs={}, vias={})", net, c_nets, c_segs.len(), c_vias.len());
        return None;
    }

    // Record pre-rip component count for every signal net in c_nets
    let mut orig_comps: HashMap<String, usize> = HashMap::new();
    for bnet in &c_nets {
        if !is_plane_net(bnet) {
            orig_comps.insert(bnet.clone(), idx.net_pad_components(bnet).len().max(1));
        }
    }

    // 2) Deactivate conflicting segs/vias (+ nearby 3.0 mm for signal nets, 0.8 mm for plane nets)
    let mut ripped_segs: Vec<usize> = Vec::new();
    let mut ripped_vias: Vec<usize> = Vec::new();
    let mut conflict_pts: Vec<(f64, f64, String)> = Vec::new();
    for &si in &c_segs {
        let s = &idx.segs[si];
        conflict_pts.push(((s.x1 + s.x2) * 0.5, (s.y1 + s.y2) * 0.5, s.net.clone()));
    }
    for &vi in &c_vias {
        let v = &idx.vias[vi];
        conflict_pts.push((v.x, v.y, v.net.clone()));
    }
    for si in 0..idx.segs.len() {
        if !idx.segs[si].active || idx.segs[si].layer >= 7 || !c_nets.contains(&idx.segs[si].net) { continue; }
        let s = &idx.segs[si];
        let rad = if is_plane_net(&s.net) { 0.8 } else { 1.5 };
        let near = c_segs.contains(&si) || conflict_pts.iter().any(|(px, py, pn)| pn == &s.net && dist_pt_seg_sq(*px, *py, s.x1, s.y1, s.x2, s.y2).sqrt() < rad);
        if near {
            idx.segs[si].active = false;
            ripped_segs.push(si);
        }
    }
    for vi in 0..idx.vias.len() {
        if !idx.vias[vi].active || !c_nets.contains(&idx.vias[vi].net) { continue; }
        let v = &idx.vias[vi];
        let rad = if is_plane_net(&v.net) { 0.3 } else { 1.8 };
        let near = c_vias.contains(&vi) || conflict_pts.iter().any(|(px, py, pn)| pn == &v.net && (*px - v.x).hypot(*py - v.y) < rad);
        if near {
            idx.vias[vi].active = false;
            ripped_vias.push(vi);
        }
    }

    // 3) Try routing in up to 2 orders: [target first], and if a signal bnet fails, [failed bnet first, then target]
    let mut added_segs: Vec<usize> = Vec::new();
    let mut added_vias: Vec<usize> = Vec::new();
    let mut ok = false;
    let mut fail_who = String::from("target");

    // Loop up to 8 hops (ripping blockers of either target or any failed bnet!)
    for hop in 0..8 {
        let res1 = {
            let run_seq = |idx: &mut BoardIndex, seq: &[String], added_segs: &mut Vec<usize>, added_vias: &mut Vec<usize>| -> Result<(), String> {
                for item in seq {
                    if item == "__TARGET__" {
                        let target_res = if plane_target {
                            route_astar_to_plane(idx, c1, net, false, 200_000)
                        } else {
                            route_astar_core(idx, c1, c2, net, false, 1_200_000)
                        };
                        let (tsegs, tvias) = target_res.ok_or_else(|| String::from("target"))?;
                        for s in tsegs {
                            added_segs.push(idx.add_seg(SegObs {
                                x1: s.x1, y1: s.y1, x2: s.x2, y2: s.y2,
                                hw: s.w * 0.5, layer: s.layer, net: s.net, uuid: String::new(), active: true,
                            }));
                        }
                        for v in tvias {
                            added_vias.push(idx.add_via(ViaObs {
                                x: v.x, y: v.y, r: VIA_D * 0.5, drill_r: VIA_DRILL * 0.5, net: v.net, uuid: String::new(), active: true,
                            }));
                        }
                    } else if is_plane_net(item) {
                        let near_pads: Vec<(f64, f64, Option<usize>)> = idx.pads.iter().filter(|p| {
                            p.net == *item && p.layer_mask != 0b1111111 && conflict_pts.iter().any(|(px, py, pn)| pn == item && (*px - p.x).hypot(*py - p.y) < 4.0)
                        }).map(|p| {
                            let pl = (0..7).find(|&l| (p.layer_mask & (1 << l)) != 0);
                            (p.x, p.y, pl)
                        }).collect();
                        for &(px, py, pl) in &near_pads {
                            let comp = idx.component_points(px, py, pl, item);
                            let has_plane_via = comp.iter().any(|&(_, _, l)| l.is_none());
                            if !has_plane_via {
                                let (psegs, pvias) = route_astar_to_plane(idx, &comp, item, false, 120_000)
                                    .ok_or_else(|| format!("plane:{}", item))?;
                                for s in psegs {
                                    added_segs.push(idx.add_seg(SegObs {
                                        x1: s.x1, y1: s.y1, x2: s.x2, y2: s.y2,
                                        hw: s.w * 0.5, layer: s.layer, net: s.net, uuid: String::new(), active: true,
                                    }));
                                }
                                for v in pvias {
                                    added_vias.push(idx.add_via(ViaObs {
                                        x: v.x, y: v.y, r: VIA_D * 0.5, drill_r: VIA_DRILL * 0.5, net: v.net, uuid: String::new(), active: true,
                                    }));
                                }
                            }
                        }
                    } else if !reconnect_net(idx, item, *orig_comps.get(item).unwrap_or(&1), added_segs, added_vias) {
                        return Err(item.clone());
                    }
                }
                Ok(())
            };
            let mut seq: Vec<String> = Vec::with_capacity(c_nets.len() + 1);
            seq.push(String::from("__TARGET__"));
            let mut c_sorted: Vec<String> = c_nets.iter().cloned().collect();
            c_sorted.sort();
            seq.extend(c_sorted);
            let mut first_fail = String::new();
            let mut last_fail = String::new();
            let mut solved = false;
            for attempt in 0..8 {
                for &si in &added_segs { idx.segs[si].active = false; }
                for &vi in &added_vias { idx.vias[vi].active = false; }
                added_segs.clear();
                added_vias.clear();
                match run_seq(idx, &seq, &mut added_segs, &mut added_vias) {
                    Ok(()) => { solved = true; break; }
                    Err(who) => {
                        if attempt == 0 { first_fail = who.clone(); }
                        last_fail = who.clone();
                        let key = if who == "target" { "__TARGET__" } else { who.as_str() };
                        if let Some(pos) = seq.iter().position(|x| x == key) {
                            if pos == 0 { break; }
                            let item = seq.remove(pos);
                            seq.insert(0, item);
                        } else {
                            break;
                        }
                    }
                }
            }
            if solved { Ok(()) } else { Err((first_fail, last_fail)) }
        };

        match res1 {
            Ok(()) => { ok = true; break; }
            Err((who, who2)) => {
                fail_who = format!("{}->{}", who, who2);
                if hop < 7 && !plane_target && !who2.starts_with("plane:") && c_nets.len() < 30 {
                    let saved_s: Vec<(usize, String)> = added_segs.iter().map(|&si| (si, idx.segs[si].net.clone())).collect();
                    let saved_v: Vec<(usize, String)> = added_vias.iter().map(|&vi| (vi, idx.vias[vi].net.clone())).collect();
                    for &(si, _) in &saved_s { idx.segs[si].net = String::from("__LOCKED__"); }
                    for &(vi, _) in &saved_v { idx.vias[vi].net = String::from("__LOCKED__"); }
                    let (s2_opt, probe_net) = if who2 == "target" {
                        (route_astar_core(idx, c1, c2, net, true, 1_200_000), net.to_string())
                    } else {
                        let comps = idx.net_pad_components(&who2);
                        if comps.len() >= 2 {
                            let mut bi = 0; let mut bj = 1; let mut bd = f64::INFINITY;
                            for i in 0..comps.len() {
                                for j in (i+1)..comps.len() {
                                    for &(x1, y1, _) in &comps[i] {
                                        for &(x2, y2, _) in &comps[j] {
                                            let d = (x1 - x2).hypot(y1 - y2);
                                            if d < bd { bd = d; bi = i; bj = j; }
                                        }
                                    }
                                }
                            }
                            (route_astar_core(idx, &comps[bi], &comps[bj], &who2, true, 1_200_000), who2.clone())
                        } else {
                            (None, who2.clone())
                        }
                    };
                    for (si, n) in saved_s { idx.segs[si].net = n; }
                    for (vi, n) in saved_v { idx.vias[vi].net = n; }
                    if let Some((s2, v2)) = s2_opt {
                        let (cs2, cv2, cn2) = idx.collect_conflicts(&s2, &v2, &probe_net);
                        let new_nets: Vec<String> = cn2.into_iter().filter(|n| !c_nets.contains(n) && n != net).collect();
                        println!("    [{}-hop {} via {}] new_nets={:?}", hop + 2, net, probe_net, new_nets);
                        if !new_nets.is_empty() && c_nets.len() + new_nets.len() <= 32 {
                            // Rollback added segs/vias first
                            for &si in &added_segs { idx.segs[si].active = false; }
                            for &vi in &added_vias { idx.vias[vi].active = false; }
                            added_segs.clear();
                            added_vias.clear();
                            // Record orig_comps and rip new_nets!
                            for nn in &new_nets {
                                if !is_plane_net(nn) {
                                    orig_comps.insert(nn.clone(), idx.net_pad_components(nn).len().max(1));
                                }
                                c_nets.insert(nn.clone());
                            }
                            let mut cp2: Vec<(f64, f64, String)> = Vec::new();
                            for &si in &cs2 {
                                if si < idx.segs.len() && new_nets.contains(&idx.segs[si].net) {
                                    let s = &idx.segs[si];
                                    cp2.push(((s.x1 + s.x2) * 0.5, (s.y1 + s.y2) * 0.5, s.net.clone()));
                                }
                            }
                            for &vi in &cv2 {
                                if vi < idx.vias.len() && new_nets.contains(&idx.vias[vi].net) {
                                    let v = &idx.vias[vi];
                                    cp2.push((v.x, v.y, v.net.clone()));
                                }
                            }
                            for p in &cp2 { conflict_pts.push(p.clone()); }
                            for si in 0..idx.segs.len() {
                                if !idx.segs[si].active || idx.segs[si].layer >= 7 || !new_nets.contains(&idx.segs[si].net) { continue; }
                                let s = &idx.segs[si];
                                let rad = if is_plane_net(&s.net) { 0.8 } else { 1.5 };
                                if cs2.contains(&si) || cp2.iter().any(|(px, py, pn)| pn == &s.net && dist_pt_seg_sq(*px, *py, s.x1, s.y1, s.x2, s.y2).sqrt() < rad) {
                                    idx.segs[si].active = false;
                                    ripped_segs.push(si);
                                }
                            }
                            for vi in 0..idx.vias.len() {
                                if !idx.vias[vi].active || !new_nets.contains(&idx.vias[vi].net) { continue; }
                                let v = &idx.vias[vi];
                                let rad = if is_plane_net(&v.net) { 0.3 } else { 1.8 };
                                if cv2.contains(&vi) || cp2.iter().any(|(px, py, pn)| pn == &v.net && (*px - v.x).hypot(*py - v.y) < rad) {
                                    idx.vias[vi].active = false;
                                    ripped_vias.push(vi);
                                }
                            }
                            continue;
                        }
                    }
                }
                break;
            }
        }
    }

    if ok {
        // Prune any orphaned segments/vias of ripped signal nets that aren't connected to any pad of that net
        for bnet in &c_nets {
            if is_plane_net(bnet) { continue; }
            let comps = idx.net_pad_components(bnet);
            let all_pts: Vec<(f64, f64, Option<usize>)> = comps.into_iter().flatten().collect();
            for si in 0..idx.segs.len() {
                if !idx.segs[si].active || idx.segs[si].layer >= 7 || idx.segs[si].net != *bnet { continue; }
                let s = &idx.segs[si];
                let touched = all_pts.iter().any(|&(px, py, pl)| {
                    (pl.is_none() || pl == Some(s.layer)) && dist_pt_seg_sq(px, py, s.x1, s.y1, s.x2, s.y2).sqrt() < s.hw + 0.03
                });
                if !touched {
                    idx.segs[si].active = false;
                    ripped_segs.push(si);
                }
            }
            for vi in 0..idx.vias.len() {
                if !idx.vias[vi].active || idx.vias[vi].net != *bnet { continue; }
                let v = &idx.vias[vi];
                let touched = all_pts.iter().any(|&(px, py, _)| (px - v.x).hypot(py - v.y) < v.r + 0.03);
                if !touched {
                    idx.vias[vi].active = false;
                    ripped_vias.push(vi);
                }
            }
        }
        println!("  RRR SUCCEEDED for {} (ripped {:?}: {} segs, {} vias)", net, c_nets, ripped_segs.len(), ripped_vias.len());
        Some((ripped_segs, ripped_vias, added_segs, added_vias))
    } else {
        println!("  [diag {}] RRR rollback on c_nets={:?} (failed={})", net, c_nets, fail_who);
        // Rollback!
        for &si in &added_segs { idx.segs[si].active = false; }
        for &vi in &added_vias { idx.vias[vi].active = false; }
        for &si in &ripped_segs { idx.segs[si].active = true; }
        for &vi in &ripped_vias { idx.vias[vi].active = true; }
        None
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pcb_json_path = &args[1];
    let drc_json_path = &args[2];
    let kicad_in = &args[3];
    let kicad_out = &args[4];

    let pcb: Pcb = serde_json::from_str(&fs::read_to_string(pcb_json_path).unwrap()).unwrap();
    let drc: DrcJson = serde_json::from_str(&fs::read_to_string(drc_json_path).unwrap()).unwrap();
    let kicad_src = fs::read_to_string(kicad_in).unwrap();

    let mut net_num: HashMap<String, usize> = HashMap::new();
    let mut num_to_net: HashMap<usize, String> = HashMap::new();
    for line in kicad_src.lines() {
        let t = line.trim();
        if t.starts_with("(net ") && t.ends_with(')') {
            let inner = &t[5..t.len() - 1];
            if let Some(sp) = inner.find(' ') {
                if let Ok(n) = inner[..sp].parse::<usize>() {
                    let name = inner[sp + 1..].trim().trim_matches('"').to_string();
                    net_num.insert(name.clone(), n);
                    num_to_net.insert(n, name);
                }
            }
        }
    }

    let mut idx = BoardIndex::new(&pcb, &kicad_src, &num_to_net);
    let orig_seg_count = idx.segs.len();
    let orig_via_count = idx.vias.len();

    let mut items: Vec<(f64, String, Vec2, Option<usize>, Vec2, Option<usize>)> = Vec::new();
    for u in &drc.unconnected_items {
        if u.items.len() < 2 { continue; }
        let (net1, l1) = parse_net_and_layer(&u.items[0].description);
        let (_net2, l2) = parse_net_and_layer(&u.items[1].description);
        let d = (u.items[0].pos.x - u.items[1].pos.x).hypot(u.items[0].pos.y - u.items[1].pos.y);
        items.push((d, net1, u.items[0].pos.clone(), l1, u.items[1].pos.clone(), l2));
    }
    items.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

    let mut open_nets: HashSet<String> = items.iter().map(|it| it.1.clone()).collect();
    let mut routed = 0usize;
    for (d, net, p1, l1, p2, l2) in &items {
        let mut c1 = idx.component_points(p1.x, p1.y, *l1, net);
        let mut c2 = idx.component_points(p2.x, p2.y, *l2, net);
        if c1.len() <= 1 && !idx.pads.iter().any(|p| p.net == *net && (p.x - p1.x).hypot(p.y - p1.y) < 1.0) {
            if let Some(p) = idx.pads.iter().filter(|p| p.net == *net && (p.x - p2.x).hypot(p.y - p2.y) > 0.5).min_by(|a, b| (a.x - p1.x).hypot(a.y - p1.y).partial_cmp(&(b.x - p1.x).hypot(b.y - p1.y)).unwrap()) {
                let pl = (0..7).find(|&l| (p.layer_mask & (1 << l)) != 0);
                c1 = idx.component_points(p.x, p.y, pl, net);
            }
        }
        if c2.len() <= 1 && !idx.pads.iter().any(|p| p.net == *net && (p.x - p2.x).hypot(p.y - p2.y) < 1.0) {
            if let Some(p) = idx.pads.iter().filter(|p| p.net == *net && (p.x - p1.x).hypot(p.y - p1.y) > 0.5).min_by(|a, b| (a.x - p2.x).hypot(a.y - p2.y).partial_cmp(&(b.x - p2.x).hypot(b.y - p2.y)).unwrap()) {
                let pl = (0..7).find(|&l| (p.layer_mask & (1 << l)) != 0);
                c2 = idx.component_points(p.x, p.y, pl, net);
            }
        }

        // Try plane-via A* first for VBUS48 / +3V3 / GND on the smaller component!
        let mut done = false;
        if net == "VBUS48" || net == "GND" {
            let small = if c1.len() <= c2.len() { &c1 } else { &c2 };
            if let Some((segs, vias)) = route_astar_to_plane(&idx, small, net, false, 120_000) {
                println!("PLANE  {:14} ({:.2} mm): {} segs, {} vias", net, d, segs.len(), vias.len());
                for s in segs {
                    idx.add_seg(SegObs { x1: s.x1, y1: s.y1, x2: s.x2, y2: s.y2, hw: s.w * 0.5, layer: s.layer, net: s.net, uuid: String::new(), active: true });
                }
                for v in vias {
                    idx.add_via(ViaObs { x: v.x, y: v.y, r: VIA_D * 0.5, drill_r: VIA_DRILL * 0.5, net: v.net, uuid: String::new(), active: true });
                }
                done = true;
            } else if try_rrr(&mut idx, small, &[], net, true, &open_nets).is_some() {
                done = true;
            }
        }

        if !done {
            if let Some((segs, vias)) = route_astar_core(&idx, &c1, &c2, net, false, 700_000) {
                println!("DIRECT {:14} ({:.2} mm): {} segs, {} vias", net, d, segs.len(), vias.len());
                for s in segs {
                    idx.add_seg(SegObs { x1: s.x1, y1: s.y1, x2: s.x2, y2: s.y2, hw: s.w * 0.5, layer: s.layer, net: s.net, uuid: String::new(), active: true });
                }
                for v in vias {
                    idx.add_via(ViaObs { x: v.x, y: v.y, r: VIA_D * 0.5, drill_r: VIA_DRILL * 0.5, net: v.net, uuid: String::new(), active: true });
                }
                done = true;
            } else if try_rrr(&mut idx, &c1, &c2, net, false, &open_nets).is_some() {
                done = true;
            }
        }
        if done {
            open_nets.remove(net);
        }

        if done {
            routed += 1;
        } else {
            println!("STILL OPEN {:14} ({:.2} mm): ({:.2},{:.2}) -> ({:.2},{:.2})", net, d, p1.x, p1.y, p2.x, p2.y);
        }
    }

    println!("RRR Pass routed: {} / {}", routed, items.len());

    // Collect removed original UUIDs
    let mut removed_uuids: HashSet<String> = HashSet::new();
    for s in &idx.segs[..orig_seg_count] {
        if !s.active && !s.uuid.is_empty() { removed_uuids.insert(s.uuid.clone()); }
    }
    for v in &idx.vias[..orig_via_count] {
        if !v.active && !v.uuid.is_empty() { removed_uuids.insert(v.uuid.clone()); }
    }
    println!("Removing {} ripped original segments/vias", removed_uuids.len());

    // Filter out removed blocks from kicad_src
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
                    block_uuid = lt.trim_start_matches("(uuid ").trim_end_matches(')').trim_matches('"').to_string();
                }
                if lt == ")" { break; }
                j += 1;
            }
            if !removed_uuids.contains(&block_uuid) {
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

    // Append all newly added active segments & vias with globally unique UUIDs
    let ts_hex = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as u32;
    let mut extra = String::new();
    let mut uid = 1u64;
    for s in &idx.segs[orig_seg_count..] {
        if !s.active { continue; }
        let nn = net_num.get(&s.net).copied().unwrap_or(0);
        extra.push_str(&format!(
            "\t(segment\n\t\t(start {:.6} {:.6})\n\t\t(end {:.6} {:.6})\n\t\t(width {:.4})\n\t\t(layer \"{}\")\n\t\t(net {})\n\t\t(uuid \"{:08x}-0003-4000-8000-{:012x}\")\n\t)\n",
            s.x1, s.y1, s.x2, s.y2, s.hw * 2.0, KICAD_LAYERS[s.layer], nn, ts_hex, uid
        ));
        uid += 1;
    }
    for v in &idx.vias[orig_via_count..] {
        if !v.active { continue; }
        let nn = net_num.get(&v.net).copied().unwrap_or(0);
        extra.push_str(&format!(
            "\t(via\n\t\t(at {:.6} {:.6})\n\t\t(size {:.4})\n\t\t(drill {:.4})\n\t\t(layers \"F.Cu\" \"B.Cu\")\n\t\t(net {})\n\t\t(uuid \"{:08x}-0004-4000-8000-{:012x}\")\n\t)\n",
            v.x, v.y, VIA_D, VIA_DRILL, nn, ts_hex, uid
        ));
        uid += 1;
    }

    let last_paren = filtered.rfind(')').unwrap();
    let mut out = String::with_capacity(filtered.len() + extra.len());
    out.push_str(&filtered[..last_paren]);
    out.push_str(&extra);
    out.push_str(&filtered[last_paren..]);
    fs::write(kicad_out, out).unwrap();
}
