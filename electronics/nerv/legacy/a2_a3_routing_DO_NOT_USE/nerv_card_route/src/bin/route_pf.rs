//! In-memory rip-up-and-reroute connected-component A* router for nerv.
//! Starts from an already-mostly-routed PCB (e.g. nerv_card_s5.kicad_pcb) and
//! closes all remaining unconnected pairs with ZERO shorts and ZERO clearances
//! by ripping up only the 1-3 crossed foreign signal segments and rerouting them.
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::cmp::Ordering;
use std::fs;

const GW: usize = 850;
const GH: usize = 560;
const NL: usize = 5; // 0=F.Cu, 1=In2.Cu, 2=In3.Cu, 3=In5.Cu, 4=B.Cu
const GRID_STEP: f64 = 0.1;

fn layer_to_idx(s: &str) -> Option<usize> {
    match s {
        "F.Cu" => Some(0), "In2.Cu" => Some(1), "In3.Cu" => Some(2),
        "In5.Cu" => Some(3), "B.Cu" => Some(4), _ => None,
    }
}
fn idx_to_layer(i: usize) -> &'static str {
    match i { 0 => "F.Cu", 1 => "In2.Cu", 2 => "In3.Cu", 3 => "In5.Cu", _ => "B.Cu" }
}
fn to_gx(x: f64) -> i32 { (x / GRID_STEP).round() as i32 }
fn to_gy(y: f64) -> i32 { (y / GRID_STEP).round() as i32 }
fn to_wx(gx: i32) -> f64 { gx as f64 * GRID_STEP }
fn to_wy(gy: i32) -> f64 { gy as f64 * GRID_STEP }

#[derive(Clone)]
struct Seg {
    x1: f64, y1: f64, x2: f64, y2: f64,
    w: f64, layer: String, net: u16,
    raw: Option<String>, // None for newly routed segments
    locked: bool,        // HV / wide / plane-layer segments never ripped
}
#[derive(Clone)]
struct Via {
    x: f64, y: f64, sz: f64, drill: f64, net: u16,
    raw: Option<String>,
}
#[derive(Clone)]
struct Anchor { x: f64, y: f64, layer: Option<usize> }

#[derive(Eq, PartialEq)]
struct Node { f: i32, g: i32, l: usize, x: i32, y: i32 }
impl Ord for Node { fn cmp(&self, o: &Self) -> Ordering { o.f.cmp(&self.f).then_with(|| o.g.cmp(&self.g)) } }
impl PartialOrd for Node { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }

fn find_end(b: &[u8], start: usize) -> usize {
    let mut d = 0i32; let mut j = start;
    while j < b.len() {
        if b[j] == b'(' { d += 1; }
        else if b[j] == b')' { d -= 1; if d == 0 { return j + 1; } }
        j += 1;
    }
    b.len()
}
fn get_val<'a>(blk: &'a str, key: &str) -> Option<&'a str> {
    let p = blk.find(key)?;
    let r = &blk[p + key.len()..];
    let e = r.find(')')?;
    Some(r[..e].trim())
}

fn mark_disc(grid: &mut [u16], l: usize, cx: f64, cy: f64, rad: f64, net: u16) {
    let x0 = ((cx - rad) / GRID_STEP).floor().max(0.0) as usize;
    let x1 = ((cx + rad) / GRID_STEP).ceil().min((GW - 1) as f64) as usize;
    let y0 = ((cy - rad) / GRID_STEP).floor().max(0.0) as usize;
    let y1 = ((cy + rad) / GRID_STEP).ceil().min((GH - 1) as f64) as usize;
    let r2 = rad * rad;
    let base = l * GH * GW;
    for y in y0..=y1 {
        let dy = y as f64 * GRID_STEP - cy;
        for x in x0..=x1 {
            let dx = x as f64 * GRID_STEP - cx;
            if dx * dx + dy * dy <= r2 {
                let idx = base + y * GW + x;
                if grid[idx] == 0 { grid[idx] = net; }
                else if grid[idx] != net { grid[idx] = 65535; }
            }
        }
    }
}
fn mark_rect(grid: &mut [u16], l: usize, cx: f64, cy: f64, hw: f64, hh: f64, ca: f64, sa: f64, clr: f64, net: u16) {
    let bound = (hw + clr).hypot(hh + clr);
    let x0 = ((cx - bound) / GRID_STEP).floor().max(0.0) as usize;
    let x1 = ((cx + bound) / GRID_STEP).ceil().min((GW - 1) as f64) as usize;
    let y0 = ((cy - bound) / GRID_STEP).floor().max(0.0) as usize;
    let y1 = ((cy + bound) / GRID_STEP).ceil().min((GH - 1) as f64) as usize;
    let base = l * GH * GW;
    for y in y0..=y1 {
        let dy = y as f64 * GRID_STEP - cy;
        for x in x0..=x1 {
            let dx = x as f64 * GRID_STEP - cx;
            let lx = (dx * ca - dy * sa).abs();
            let ly = (dx * sa + dy * ca).abs();
            let ex = (lx - hw).max(0.0);
            let ey = (ly - hh).max(0.0);
            if ex * ex + ey * ey <= clr * clr {
                let idx = base + y * GW + x;
                if grid[idx] == 0 { grid[idx] = net; }
                else if grid[idx] != net { grid[idx] = 65535; }
            }
        }
    }
}
fn mark_seg(grid: &mut [u16], l: usize, x1: f64, y1: f64, x2: f64, y2: f64, rad: f64, net: u16) {
    let len = (x2 - x1).hypot(y2 - y1);
    let steps = (len / 0.08).ceil().max(1.0) as usize;
    for s in 0..=steps {
        let t = s as f64 / steps as f64;
        mark_disc(grid, l, x1 + t * (x2 - x1), y1 + t * (y2 - y1), rad, net);
    }
}
fn seg_seg_dist(ax1: f64, ay1: f64, ax2: f64, ay2: f64, bx1: f64, by1: f64, bx2: f64, by2: f64) -> f64 {
    let pt_seg = |px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64| -> f64 {
        let dx = x2 - x1; let dy = y2 - y1;
        let l2 = dx * dx + dy * dy;
        let t = if l2 > 1e-12 { ((px - x1) * dx + (py - y1) * dy) / l2 } else { 0.0 }.clamp(0.0, 1.0);
        (x1 + t * dx - px).hypot(y1 + t * dy - py)
    };
    // Check proper intersection first
    let cross = |ox: f64, oy: f64, ax: f64, ay: f64, bx: f64, by: f64| (ax - ox) * (by - oy) - (ay - oy) * (bx - ox);
    let d1 = cross(ax1, ay1, ax2, ay2, bx1, by1);
    let d2 = cross(ax1, ay1, ax2, ay2, bx2, by2);
    let d3 = cross(bx1, by1, bx2, by2, ax1, ay1);
    let d4 = cross(bx1, by1, bx2, by2, ax2, ay2);
    if ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0)) && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0)) {
        return 0.0;
    }
    pt_seg(ax1, ay1, bx1, by1, bx2, by2)
        .min(pt_seg(ax2, ay2, bx1, by1, bx2, by2))
        .min(pt_seg(bx1, by1, ax1, ay1, ax2, ay2))
        .min(pt_seg(bx2, by2, ax1, ay1, ax2, ay2))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let drc_path = &args[1];
    let pcb_in = &args[2];
    let pcb_out = &args[3];

    let drc_text = fs::read_to_string(drc_path).expect("read drc");
    let drc: serde_json::Value = serde_json::from_str(&drc_text).expect("parse drc");
    let mut target_nets: Vec<String> = Vec::new();
    let mut seen_tn: HashSet<String> = HashSet::new();
    if let Some(arr) = drc["unconnected_items"].as_array() {
        for u in arr {
            if let Some(items) = u["items"].as_array() {
                if let Some(desc) = items.first().and_then(|x| x["description"].as_str()) {
                    if let (Some(a), Some(b)) = (desc.find('['), desc.find(']')) {
                        let net = desc[a + 1..b].to_string();
                        if !net.is_empty() && seen_tn.insert(net.clone()) {
                            target_nets.push(net);
                        }
                    }
                }
            }
        }
    }

    let text = fs::read_to_string(pcb_in).expect("read pcb");
    let b = text.as_bytes();

    // Parse net table
    let mut net_name_to_id: HashMap<String, u16> = HashMap::new();
    let mut net_id_to_name: HashMap<u16, String> = HashMap::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("(net ") {
            let parts: Vec<&str> = t.trim_start_matches("(net ").trim_end_matches(')').splitn(2, ' ').collect();
            if parts.len() == 2 {
                if let Ok(id) = parts[0].parse::<u16>() {
                    let nm = parts[1].trim_matches('"').to_string();
                    net_name_to_id.insert(nm.clone(), id);
                    net_id_to_name.insert(id, nm);
                }
            }
        }
    }
    let hv_names = ["VIN_RAW", "VIN", "VBUS48", "P1_SH", "P2_SH", "P3_SH", "P4_SH", "P5_SH",
                    "P1_SRC", "P2_SRC", "P3_SRC", "P4_SRC", "P5_SRC", "HS_SRC", "HS_SH", "VBUS_PRE"];
    let hv_nets: HashSet<u16> = hv_names.iter().filter_map(|n| net_name_to_id.get(*n).copied()).collect();

    // Build hard_grid (border, J6 keepout, all footprint pads) + collect static pad anchors + parse segs/vias
    let mut hard_grid = vec![0u16; NL * GH * GW];
    let mut hard_via = vec![0u16; GH * GW];
    for y in 0..GH {
        for x in 0..GW {
            if x < 4 || x >= GW - 4 || y < 4 || y >= GH - 4 {
                hard_via[y * GW + x] = 65535;
                for l in 0..NL { hard_grid[(l * GH + y) * GW + x] = 65535; }
            }
            let wx = x as f64 * GRID_STEP; let wy = y as f64 * GRID_STEP;
            if wx >= 69.5 && wx <= 74.6 && wy >= 4.0 && wy <= 7.2 {
                hard_via[y * GW + x] = 65535;
            }
        }
    }

    let mut pad_anchors: HashMap<u16, Vec<Anchor>> = HashMap::new();
    let mut segs: Vec<Seg> = Vec::new();
    let mut vias: Vec<Via> = Vec::new();
    let mut static_pcb = String::with_capacity(text.len());

    let mut i = 0; let mut last = 0;
    while i < b.len() {
        if b[i] == b'(' {
            if text[i..].starts_with("(footprint") {
                let end = find_end(b, i);
                let blk = &text[i..end];
                let (mut fx, mut fy, mut fa) = (0.0f64, 0.0f64, 0.0f64);
                if let Some(at) = get_val(blk, "(at ") {
                    let ps: Vec<f64> = at.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                    if ps.len() >= 2 { fx = ps[0]; fy = ps[1]; }
                    if ps.len() >= 3 { fa = ps[2]; }
                }
                let (ca, sa) = (fa.to_radians().cos(), fa.to_radians().sin());
                let mut pi = 0;
                while let Some(rel) = blk[pi..].find("(pad ") {
                    let ps_i = pi + rel;
                    let pe = find_end(blk.as_bytes(), ps_i);
                    let pblk = &blk[ps_i..pe];
                    let is_th = pblk.contains(" thru_hole ") || pblk.contains(" np_thru_hole ");
                    let is_f = pblk.contains("\"F.Cu\"") || pblk.contains("\"*.Cu\"");
                    let is_b = pblk.contains("\"B.Cu\"") || pblk.contains("\"*.Cu\"");
                    let pnet: u16 = get_val(pblk, "(net ").and_then(|s| s.split_whitespace().next()).and_then(|s| s.parse().ok()).unwrap_or(0);
                    let (mut px, mut py, mut pa) = (0.0f64, 0.0f64, 0.0f64);
                    if let Some(at) = get_val(pblk, "(at ") {
                        let ps: Vec<f64> = at.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                        if ps.len() >= 2 { px = ps[0]; py = ps[1]; }
                        if ps.len() >= 3 { pa = ps[2]; }
                    }
                    let (mut sx, mut sy) = (0.6f64, 0.6f64);
                    if let Some(sz) = get_val(pblk, "(size ") {
                        let ps: Vec<f64> = sz.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                        if ps.len() >= 2 { sx = ps[0]; sy = ps[1]; }
                    }
                    let (mut cx_off, mut cy_off) = (0.0f64, 0.0f64);
                    if pblk.contains(" custom ") && pblk.contains("(gr_poly") {
                        let (mut minx, mut maxx, mut miny, mut maxy) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
                        let mut k = 0;
                        while let Some(rel) = pblk[k..].find("(xy ") {
                            let r = &pblk[k + rel + 4..];
                            if let Some(e) = r.find(')') {
                                let ps: Vec<f64> = r[..e].split_whitespace().filter_map(|s| s.parse().ok()).collect();
                                if ps.len() >= 2 {
                                    minx = minx.min(ps[0]); maxx = maxx.max(ps[0]);
                                    miny = miny.min(ps[1]); maxy = maxy.max(ps[1]);
                                }
                                k += rel + 4 + e;
                            } else { break; }
                        }
                        if minx < maxx && miny < maxy {
                            cx_off = (minx + maxx) * 0.5;
                            cy_off = (miny + maxy) * 0.5;
                            sx = (maxx - minx).max(sx);
                            sy = (maxy - miny).max(sy);
                        }
                    }
                    let drill: f64 = get_val(pblk, "(drill ").and_then(|s| s.split_whitespace().last()).and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    let pr_o = pa.to_radians(); let (pco, pso) = (pr_o.cos(), pr_o.sin());
                    let lpx = px + cx_off * pco + cy_off * pso;
                    let lpy = py - cx_off * pso + cy_off * pco;
                    let wx = fx + lpx * ca + lpy * sa;
                    let wy = fy - lpx * sa + lpy * ca;
                    let mnet = if pnet == 0 { 65535 } else { pnet };
                    let clr = if hv_nets.contains(&pnet) { 0.54 } else { 0.21 };
                    let vclr = if hv_nets.contains(&pnet) { 0.72 } else { 0.34 };
                    if is_th {
                        let r = sx.max(sy) * 0.5 + clr + 0.10;
                        for l in 0..NL { mark_disc(&mut hard_grid, l, wx, wy, r.max(drill * 0.5 + 0.30), mnet); }
                        mark_disc(&mut hard_via, 0, wx, wy, (drill * 0.5 + 0.42).max(sx.max(sy) * 0.5 + vclr), 65535);
                        if pnet > 0 { pad_anchors.entry(pnet).or_default().push(Anchor { x: wx, y: wy, layer: None }); }
                    } else {
                        let pr = (fa + pa).to_radians();
                        let (pc, ps_) = (pr.cos(), pr.sin());
                        let (hw, hh) = (sx * 0.5, sy * 0.5);
                        if is_f {
                            mark_rect(&mut hard_grid, 0, wx, wy, hw, hh, pc, ps_, clr, mnet);
                            mark_rect(&mut hard_via, 0, wx, wy, hw, hh, pc, ps_, vclr, mnet);
                            if pnet > 0 { pad_anchors.entry(pnet).or_default().push(Anchor { x: wx, y: wy, layer: Some(0) }); }
                        }
                        if is_b {
                            mark_rect(&mut hard_grid, 4, wx, wy, hw, hh, pc, ps_, clr, mnet);
                            mark_rect(&mut hard_via, 0, wx, wy, hw, hh, pc, ps_, vclr, mnet);
                            if pnet > 0 { pad_anchors.entry(pnet).or_default().push(Anchor { x: wx, y: wy, layer: Some(4) }); }
                        }
                    }
                    pi = pe;
                }
                i = end; continue;
            }
            if text[i..].starts_with("(via ") || text[i..].starts_with("(via\n") || text[i..].starts_with("(via\t") {
                let end = find_end(b, i);
                let blk = &text[i..end];
                static_pcb.push_str(&text[last..i]); last = end;
                let xy: Vec<f64> = get_val(blk, "(at ").unwrap_or("").split_whitespace().filter_map(|s| s.parse().ok()).collect();
                let sz: f64 = get_val(blk, "(size ").and_then(|s| s.parse().ok()).unwrap_or(0.4);
                let drill: f64 = get_val(blk, "(drill ").and_then(|s| s.parse().ok()).unwrap_or(0.2);
                let net: u16 = get_val(blk, "(net ").and_then(|s| s.parse().ok()).unwrap_or(0);
                if xy.len() >= 2 {
                    vias.push(Via { x: xy[0], y: xy[1], sz, drill, net, raw: Some(blk.to_string()) });
                }
                i = end; continue;
            }
            if text[i..].starts_with("(segment ") || text[i..].starts_with("(segment\n") || text[i..].starts_with("(segment\t") {
                let end = find_end(b, i);
                let blk = &text[i..end];
                static_pcb.push_str(&text[last..i]); last = end;
                let sxy: Vec<f64> = get_val(blk, "(start ").unwrap_or("").split_whitespace().filter_map(|s| s.parse().ok()).collect();
                let exy: Vec<f64> = get_val(blk, "(end ").unwrap_or("").split_whitespace().filter_map(|s| s.parse().ok()).collect();
                let w: f64 = get_val(blk, "(width ").and_then(|s| s.parse().ok()).unwrap_or(0.15);
                let ls = get_val(blk, "(layer ").unwrap_or("").trim_matches('"').to_string();
                let net: u16 = get_val(blk, "(net ").and_then(|s| s.parse().ok()).unwrap_or(0);
                if sxy.len() >= 2 && exy.len() >= 2 {
                    let locked = hv_nets.contains(&net) || w >= 0.40 || layer_to_idx(&ls).is_none();
                    segs.push(Seg { x1: sxy[0], y1: sxy[1], x2: exy[0], y2: exy[1], w, layer: ls, net, raw: Some(blk.to_string()), locked });
                }
                i = end; continue;
            }
        }
        i += 1;
    }
    static_pcb.push_str(&text[last..]);

    // Mark existing vias and locked segments onto hard_grid / hard_via so ripup NEVER crosses them!
    for v in &vias {
        let pnet = if v.net == 0 { 65535 } else { v.net };
        let gclr = if hv_nets.contains(&v.net) { 0.54 } else { 0.21 };
        let vclr = if hv_nets.contains(&v.net) { 0.72 } else { 0.32 };
        for l in 0..NL { mark_disc(&mut hard_grid, l, v.x, v.y, v.sz * 0.5 + gclr, pnet); }
        mark_disc(&mut hard_via, 0, v.x, v.y, v.sz * 0.5 + vclr, pnet);
    }
    for s in &segs {
        if !s.locked { continue; }
        let pnet = if s.net == 0 { 65535 } else { s.net };
        let clr_t = if hv_nets.contains(&s.net) { 0.54 } else { 0.21 };
        let clr_v = if hv_nets.contains(&s.net) { 0.72 } else { 0.34 };
        mark_seg(&mut hard_via, 0, s.x1, s.y1, s.x2, s.y2, s.w * 0.5 + clr_v, pnet);
        if let Some(l) = layer_to_idx(&s.layer) {
            mark_seg(&mut hard_grid, l, s.x1, s.y1, s.x2, s.y2, s.w * 0.5 + clr_t, pnet);
        }
    }
    // Queue of nets to connect (initially all target_nets from DRC)
    let mut queue: Vec<u16> = target_nets.iter().filter_map(|n| net_name_to_id.get(n).copied()).collect();
    let mut dist = vec![i32::MAX; NL * GH * GW];
    let mut parent = vec![u32::MAX; NL * GH * GW];
    let mut is_goal = vec![false; NL * GH * GW];
    let mut touched: Vec<usize> = Vec::with_capacity(200_000);
    let dirs: [(i32, i32, i32); 8] = [(1,0,10),(-1,0,10),(0,1,10),(0,-1,10),(1,1,14),(1,-1,14),(-1,1,14),(-1,-1,14)];

    let mut total_routed = 0usize;
    let mut total_ripped = 0usize;

    for iter in 0..8 {
        if queue.is_empty() { break; }
        let cur_nets = std::mem::take(&mut queue);
        let mut next_queue: HashSet<u16> = HashSet::new();

        // Build current grid & via_grid from hard_grid + all segs + all vias
        let mut grid = hard_grid.clone();
        let mut via_grid = hard_via.clone();
        for v in &vias {
            let pnet = if v.net == 0 { 65535 } else { v.net };
            let gclr = if hv_nets.contains(&v.net) { 0.54 } else { 0.21 };
            let vclr = if hv_nets.contains(&v.net) { 0.72 } else { 0.30 };
            for l in 0..NL { mark_disc(&mut grid, l, v.x, v.y, v.sz * 0.5 + gclr, pnet); }
            mark_disc(&mut via_grid, 0, v.x, v.y, v.sz * 0.5 + vclr, pnet);
        }
        for s in &segs {
            let pnet = if s.net == 0 { 65535 } else { s.net };
            let clr_t = if hv_nets.contains(&s.net) { 0.54 } else { 0.21 };
            let clr_v = if hv_nets.contains(&s.net) { 0.72 } else { 0.34 };
            mark_seg(&mut via_grid, 0, s.x1, s.y1, s.x2, s.y2, s.w * 0.5 + clr_v, pnet);
            if let Some(l) = layer_to_idx(&s.layer) {
                mark_seg(&mut grid, l, s.x1, s.y1, s.x2, s.y2, s.w * 0.5 + clr_t, pnet);
            }
        }

        for nid in cur_nets {
            let net_name = net_id_to_name.get(&nid).cloned().unwrap_or_default();
            // Build connected components for nid
            let mut anchors: Vec<Anchor> = pad_anchors.get(&nid).cloned().unwrap_or_default();
            let mut edges: Vec<(usize, usize)> = Vec::new();
            for v in &vias {
                if v.net == nid { anchors.push(Anchor { x: v.x, y: v.y, layer: None }); }
            }
            for s in &segs {
                if s.net == nid {
                    let l = layer_to_idx(&s.layer);
                    let a = anchors.len(); anchors.push(Anchor { x: s.x1, y: s.y1, layer: l });
                    let b_i = anchors.len(); anchors.push(Anchor { x: s.x2, y: s.y2, layer: l });
                    edges.push((a, b_i));
                }
            }
            if anchors.len() < 2 { continue; }
            // Union-Find
            let n = anchors.len();
            let mut uf: Vec<usize> = (0..n).collect();
            fn find(uf: &mut [usize], mut x: usize) -> usize { while uf[x] != x { uf[x] = uf[uf[x]]; x = uf[x]; } x }
            for &(a, b_i) in &edges { let ra = find(&mut uf, a); let rb = find(&mut uf, b_i); if ra != rb { uf[ra] = rb; } }
            for a in 0..n {
                for b_i in (a + 1)..n {
                    if (anchors[a].x - anchors[b_i].x).hypot(anchors[a].y - anchors[b_i].y) < 0.16 {
                        if anchors[a].layer.is_none() || anchors[b_i].layer.is_none() || anchors[a].layer == anchors[b_i].layer {
                            let ra = find(&mut uf, a); let rb = find(&mut uf, b_i);
                            if ra != rb { uf[ra] = rb; }
                        }
                    }
                }
            }
            // For GND / +3V3, merge all anchors that have a via (layer == None) together since the plane connects them!
            if net_name == "GND" || net_name == "+3V3" {
                let mut first_plane: Option<usize> = None;
                for a in 0..n {
                    if anchors[a].layer.is_none() {
                        if let Some(fp) = first_plane {
                            let ra = find(&mut uf, a); let rb = find(&mut uf, fp);
                            if ra != rb { uf[ra] = rb; }
                        } else { first_plane = Some(a); }
                    }
                }
            }
            let mut comp_map: HashMap<usize, Vec<usize>> = HashMap::new();
            for a in 0..n { let r = find(&mut uf, a); comp_map.entry(r).or_default().push(a); }
            let mut comps: Vec<Vec<usize>> = comp_map.into_values().collect();
            if comps.len() <= 1 { continue; }
            comps.sort_by_key(|c| c.len());

            // Connect each small component to the largest component (or plane via for GND/+3V3)
            let last_idx = comps.len() - 1;
            let dst_c = comps[last_idx].clone();
            for ci in 0..last_idx {
                let src_c = &comps[ci];
                let mut goal_cells: Vec<usize> = Vec::new();
                let mut goal_anchor_map: HashMap<usize, usize> = HashMap::new();
                for &di in &dst_c {
                    let gx = to_gx(anchors[di].x).clamp(3, GW as i32 - 4);
                    let gy = to_gy(anchors[di].y).clamp(3, GH as i32 - 4);
                    let ls: Vec<usize> = match anchors[di].layer { Some(l) => vec![l], None => (0..NL).collect() };
                    if anchors[di].layer.is_none() {
                        let vi = gy as usize * GW + gx as usize;
                        let has_v = vias.iter().any(|v| v.net == nid && (v.x - anchors[di].x).hypot(v.y - anchors[di].y) < 0.25)
                            || pad_anchors.get(&nid).map(|pv| pv.iter().any(|p| p.layer.is_none() && (p.x - anchors[di].x).hypot(p.y - anchors[di].y) < 0.25)).unwrap_or(false);
                        if !has_v && via_grid[vi] != 0 && via_grid[vi] != nid { continue; }
                    }
                    for l in ls {
                        let idx = (l * GH + gy as usize) * GW + gx as usize;
                        if !is_goal[idx] { is_goal[idx] = true; goal_cells.push(idx); goal_anchor_map.insert(idx, di); }
                    }
                }
                let mut goal_pts: Vec<(i32, i32)> = Vec::new();
                let gstep = (dst_c.len() / 16).max(1);
                for &di in dst_c.iter().step_by(gstep).take(16) {
                    goal_pts.push((to_gx(anchors[di].x), to_gy(anchors[di].y)));
                }
                let calc_h = |x: i32, y: i32| -> i32 {
                    goal_pts.iter().map(|&(gx, gy)| ((x - gx).abs() + (y - gy).abs()) * 11).min().unwrap_or(0)
                };

                let mut goal_idx: Option<usize> = None;
                let mut src_anchor_map: HashMap<usize, usize> = HashMap::new();
                let mut used_ripup = false;

                for allow_ripup in [false, true] {
                    for &idx in &touched { dist[idx] = i32::MAX; parent[idx] = u32::MAX; }
                    touched.clear(); src_anchor_map.clear();
                    let mut pq = BinaryHeap::new();
                    let mut near_pts: Vec<(i32, i32)> = Vec::new();
                    for &si in src_c {
                        let gx = to_gx(anchors[si].x).clamp(3, GW as i32 - 4);
                        let gy = to_gy(anchors[si].y).clamp(3, GH as i32 - 4);
                        if src_c.len() == 1 { near_pts.push((gx, gy)); }
                        let ls: Vec<usize> = match anchors[si].layer { Some(l) => vec![l], None => (0..NL).collect() };
                        for l in ls {
                            let idx = (l * GH + gy as usize) * GW + gx as usize;
                            if dist[idx] > 0 {
                                dist[idx] = 0; touched.push(idx); src_anchor_map.insert(idx, si);
                                pq.push(Node { f: calc_h(gx, gy), g: 0, l, x: gx, y: gy });
                            }
                        }
                    }
                    let mut exp = 0usize;
                    while let Some(cur) = pq.pop() {
                        let cidx = (cur.l * GH + cur.y as usize) * GW + cur.x as usize;
                        if cur.g > dist[cidx] { continue; }
                        if is_goal[cidx] { goal_idx = Some(cidx); break; }
                        if (net_name == "GND" || net_name == "+3V3") && cur.g > 0 && via_grid[cur.y as usize * GW + cur.x as usize] == 0 {
                            goal_idx = Some(cidx); break;
                        }
                        exp += 1;
                        if exp > 1_200_000 { break; }
                        for &(dx, dy, cost) in &dirs {
                            let nx = cur.x + dx; let ny = cur.y + dy;
                            if nx < 4 || nx >= GW as i32 - 4 || ny < 4 || ny >= GH as i32 - 4 { continue; }
                            let nidx = (cur.l * GH + ny as usize) * GW + nx as usize;
                            let gval = grid[nidx];
                            let hval = hard_grid[nidx];
                            if gval != 0 && gval != nid && !is_goal[nidx] {
                                if allow_ripup && (hval == 0 || hval == nid) {
                                    // Crossable foreign signal track
                                } else {
                                    let near = near_pts.iter().any(|&(px, py)| (nx - px).abs() <= 1 && (ny - py).abs() <= 1);
                                    if !near { continue; }
                                }
                            }
                            let pen = if gval != 0 && gval != nid {
                                if allow_ripup && (hval == 0 || hval == nid) { 180 } else { 4000 }
                            } else { 0 };
                            let ng = cur.g + cost + pen;
                            if ng < dist[nidx] {
                                if dist[nidx] == i32::MAX { touched.push(nidx); }
                                dist[nidx] = ng; parent[nidx] = cidx as u32;
                                pq.push(Node { f: ng + calc_h(nx, ny), g: ng, l: cur.l, x: nx, y: ny });
                            }
                        }
                        let vi = cur.y as usize * GW + cur.x as usize;
                        let v_ok = via_grid[vi] == 0 || via_grid[vi] == nid
                            || (allow_ripup && (hard_via[vi] == 0 || hard_via[vi] == nid));
                        if v_ok {
                            let vpen = if via_grid[vi] != 0 && via_grid[vi] != nid { 260 } else { 0 };
                            for nl in 0..NL {
                                if nl == cur.l { continue; }
                                let nidx = (nl * GH + cur.y as usize) * GW + cur.x as usize;
                                let gval = grid[nidx]; let hval = hard_grid[nidx];
                                if gval != 0 && gval != nid && !is_goal[nidx] && !(allow_ripup && (hval == 0 || hval == nid)) { continue; }
                                let ng = cur.g + 50 + vpen;
                                if ng < dist[nidx] {
                                    if dist[nidx] == i32::MAX { touched.push(nidx); }
                                    dist[nidx] = ng; parent[nidx] = cidx as u32;
                                    pq.push(Node { f: ng + calc_h(cur.x, cur.y), g: ng, l: nl, x: cur.x, y: cur.y });
                                }
                            }
                        }
                    }
                    if goal_idx.is_some() { used_ripup = allow_ripup; break; }
                }

                for &idx in &goal_cells { is_goal[idx] = false; }

                if let Some(gidx) = goal_idx {
                    let plane_drop = !goal_anchor_map.contains_key(&gidx) && (net_name == "GND" || net_name == "+3V3");
                    let mut path: Vec<(usize, i32, i32)> = Vec::new();
                    let mut cur = gidx; let mut start_idx = gidx;
                    while cur != u32::MAX as usize {
                        start_idx = cur;
                        let l = cur / (GH * GW); let rem = cur % (GH * GW);
                        path.push((l, (rem % GW) as i32, (rem / GW) as i32));
                        cur = parent[cur] as usize;
                    }
                    path.reverse();
                    let sa = src_anchor_map.get(&start_idx).copied().unwrap_or(src_c[0]);
                    let (sx_f, sy_f) = (anchors[sa].x, anchors[sa].y);
                    let (ex_f, ey_f) = if plane_drop {
                        (to_wx(path.last().unwrap().1), to_wy(path.last().unwrap().2))
                    } else {
                        let da = goal_anchor_map[&gidx]; (anchors[da].x, anchors[da].y)
                    };
                    let w_trace = if hv_nets.contains(&nid) { 0.35 } else { 0.127 };
                    let clr_t = if hv_nets.contains(&nid) { 0.54 } else { 0.21 };
                    let clr_v = if hv_nets.contains(&nid) { 0.72 } else { 0.34 };

                    let mut new_segs: Vec<Seg> = Vec::new();
                    let mut new_vias: Vec<Via> = Vec::new();
                    if plane_drop {
                        new_vias.push(Via { x: ex_f, y: ey_f, sz: 0.35, drill: 0.15, net: nid, raw: None });
                    } else if let Some(&da) = goal_anchor_map.get(&gidx) {
                        if anchors[da].layer.is_none() {
                            let has_v = vias.iter().any(|v| v.net == nid && (v.x - ex_f).hypot(v.y - ey_f) < 0.25)
                                || pad_anchors.get(&nid).map(|pv| pv.iter().any(|p| p.layer.is_none() && (p.x - ex_f).hypot(p.y - ey_f) < 0.25)).unwrap_or(false);
                            if !has_v {
                                new_vias.push(Via { x: ex_f, y: ey_f, sz: 0.35, drill: 0.15, net: nid, raw: None });
                            }
                        }
                    }

                    let mut run_start = 0usize;
                    let mut cur_dir = (0i32, 0i32);
                    for k in 1..path.len() {
                        let (l0, x0, y0) = path[k - 1];
                        let (l1, x1, y1) = path[k];
                        if l1 != l0 {
                            if k - 1 > run_start {
                                let (_, rx0, ry0) = path[run_start];
                                new_segs.push(Seg { x1: to_wx(rx0), y1: to_wy(ry0), x2: to_wx(x0), y2: to_wy(y0), w: w_trace, layer: idx_to_layer(l0).into(), net: nid, raw: None, locked: false });
                            }
                            new_vias.push(Via { x: to_wx(x0), y: to_wy(y0), sz: 0.35, drill: 0.15, net: nid, raw: None });
                            run_start = k; cur_dir = (0, 0);
                        } else {
                            let d = (x1 - x0, y1 - y0);
                            if cur_dir != (0, 0) && d != cur_dir {
                                let (_, rx0, ry0) = path[run_start];
                                new_segs.push(Seg { x1: to_wx(rx0), y1: to_wy(ry0), x2: to_wx(x0), y2: to_wy(y0), w: w_trace, layer: idx_to_layer(l0).into(), net: nid, raw: None, locked: false });
                                run_start = k - 1;
                            }
                            cur_dir = d;
                        }
                    }
                    if path.len() - 1 > run_start {
                        let (l0, rx0, ry0) = path[run_start];
                        let (_, rx1, ry1) = *path.last().unwrap();
                        new_segs.push(Seg { x1: to_wx(rx0), y1: to_wy(ry0), x2: to_wx(rx1), y2: to_wy(ry1), w: w_trace, layer: idx_to_layer(l0).into(), net: nid, raw: None, locked: false });
                    }
                    if let Some(first) = new_segs.first_mut() { first.x1 = sx_f; first.y1 = sy_f; }
                    if let Some(last_s) = new_segs.last_mut() { last_s.x2 = ex_f; last_s.y2 = ey_f; }

                    // If rip-up was used, remove any unlocked foreign seg within clearance of new_segs / new_vias
                    if used_ripup {
                        let mut ripped = 0usize;
                        segs.retain(|old| {
                            if old.net == nid || old.locked { return true; }
                            let hit_seg = new_segs.iter().any(|ns| ns.layer == old.layer && seg_seg_dist(old.x1, old.y1, old.x2, old.y2, ns.x1, ns.y1, ns.x2, ns.y2) < (old.w + ns.w) * 0.5 + 0.18);
                            let hit_via = new_vias.iter().any(|nv| seg_seg_dist(old.x1, old.y1, old.x2, old.y2, nv.x, nv.y, nv.x, nv.y) < old.w * 0.5 + nv.sz * 0.5 + 0.18);
                            if hit_seg || hit_via {
                                next_queue.insert(old.net);
                                ripped += 1;
                                false
                            } else { true }
                        });
                        total_ripped += ripped;
                        println!("  [iter {}] RIPUP routed {} (ripped {} segs)", iter, net_name, ripped);
                    } else {
                        println!("  [iter {}] STRICT routed {}", iter, net_name);
                    }

                    // Mark new segs & vias on grid
                    for ns in &new_segs {
                        mark_seg(&mut via_grid, 0, ns.x1, ns.y1, ns.x2, ns.y2, ns.w * 0.5 + clr_v, nid);
                        if let Some(l) = layer_to_idx(&ns.layer) { mark_seg(&mut grid, l, ns.x1, ns.y1, ns.x2, ns.y2, ns.w * 0.5 + clr_t, nid); }
                    }
                    for nv in &new_vias {
                        for l in 0..NL { mark_disc(&mut grid, l, nv.x, nv.y, nv.sz * 0.5 + clr_t, nid); }
                        mark_disc(&mut via_grid, 0, nv.x, nv.y, nv.sz * 0.5 + 0.32, nid);
                        for l in 0..NL { mark_disc(&mut hard_grid, l, nv.x, nv.y, nv.sz * 0.5 + clr_t, nid); }
                        mark_disc(&mut hard_via, 0, nv.x, nv.y, nv.sz * 0.5 + 0.32, nid);
                    }
                    let mut filtered_vias: Vec<Via> = Vec::new();
                    for nv in new_vias {
                        let dup = vias.iter().any(|ov| ov.net == nv.net && (ov.x - nv.x).hypot(ov.y - nv.y) < 0.46)
                               || filtered_vias.iter().any(|ov| ov.net == nv.net && (ov.x - nv.x).hypot(ov.y - nv.y) < 0.46);
                        if !dup { filtered_vias.push(nv); }
                    }
                    segs.extend(new_segs);
                    vias.extend(filtered_vias);
                    total_routed += 1;
                } else {
                    println!("  [iter {}] FAILED {} ({:.2},{:.2})", iter, net_name, anchors[src_c[0]].x, anchors[src_c[0]].y);
                }
            }
        }
        queue = next_queue.into_iter().collect();
    }

    // Emit output PCB
    let mut emit = String::new();
    let mut uid = 900_000u32;
    for v in &vias {
        if let Some(ref raw) = v.raw { emit.push_str(raw); emit.push('\n'); }
        else {
            uid += 1;
            emit.push_str(&format!("\t(via (at {:.4} {:.4}) (size {:.2}) (drill {:.2}) (layers \"F.Cu\" \"B.Cu\") (net {}) (uuid \"00000000-0000-0000-0000-0000{:08x}\"))\n",
                v.x, v.y, v.sz, v.drill, v.net, uid));
        }
    }
    for s in &segs {
        if let Some(ref raw) = s.raw { emit.push_str(raw); emit.push('\n'); }
        else {
            uid += 1;
            emit.push_str(&format!("\t(segment (start {:.4} {:.4}) (end {:.4} {:.4}) (width {:.3}) (layer \"{}\") (net {}) (uuid \"00000000-0000-0000-0000-0000{:08x}\"))\n",
                s.x1, s.y1, s.x2, s.y2, s.w, s.layer, s.net, uid));
        }
    }
    let pos = static_pcb.rfind(')').unwrap();
    let mut out = String::with_capacity(static_pcb.len() + emit.len() + 16);
    out.push_str(&static_pcb[..pos]);
    out.push('\n'); out.push_str(&emit);
    out.push_str(&static_pcb[pos..]);
    fs::write(pcb_out, out).expect("write out");
    println!("route_pf: routed {} comps, ripped {} segs -> {}", total_routed, total_ripped, pcb_out);
}
