use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs;

const STEP: f64 = 0.05;
const GW: usize = 1701;
const GH: usize = 1121;
const NL: usize = 5;
const LNAMES: [&str; NL] = ["F.Cu", "In2.Cu", "In5.Cu", "In6.Cu", "B.Cu"];

fn layer_to_idx(s: &str) -> Option<usize> {
    match s {
        "F.Cu" => Some(0),
        "In2.Cu" => Some(1),
        "In5.Cu" => Some(2),
        "In6.Cu" => Some(3),
        "B.Cu" => Some(4),
        _ => None,
    }
}

fn is_hv_name(n: &str) -> bool {
    n == "VBUS48" || n == "VIN" || n == "VIN_RAW" || n == "VIN_S" || n == "VIN_F" || n == "VBAT"
        || n.ends_with("_SRC") || n.ends_with("_OUT") || n.ends_with("_SH")
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct Node { f: i32, g: i32, l: usize, x: i32, y: i32 }
impl Ord for Node {
    fn cmp(&self, o: &Self) -> Ordering { o.f.cmp(&self.f).then_with(|| o.g.cmp(&self.g)) }
}
impl PartialOrd for Node { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }

fn to_gx(x: f64) -> i32 { (x / STEP).round() as i32 }
fn to_gy(y: f64) -> i32 { (y / STEP).round() as i32 }
fn to_wx(gx: i32) -> f64 { gx as f64 * STEP }
fn to_wy(gy: i32) -> f64 { gy as f64 * STEP }

fn find_end(b: &[u8], s: usize) -> usize {
    let mut d = 0i32; let mut q = false; let mut i = s;
    while i < b.len() {
        let c = b[i];
        if c == b'"' && (i == 0 || b[i-1] != b'\\') { q = !q; }
        else if !q { if c == b'(' { d += 1; } else if c == b')' { d -= 1; if d == 0 { return i + 1; } } }
        i += 1;
    }
    b.len()
}

fn get_val<'a>(blk: &'a str, key: &str) -> Option<&'a str> {
    let p = blk.find(key)?;
    let rest = &blk[p + key.len()..];
    let e = rest.find(')')?;
    Some(rest[..e].trim())
}

fn mark_disc(grid: &mut [u16], l: usize, cx: f64, cy: f64, rad: f64, net: u16) {
    let gx0 = to_gx(cx - rad).max(0) as usize;
    let gx1 = to_gx(cx + rad).min(GW as i32 - 1) as usize;
    let gy0 = to_gy(cy - rad).max(0) as usize;
    let gy1 = to_gy(cy + rad).min(GH as i32 - 1) as usize;
    let r2 = rad * rad;
    let base = l * GH * GW;
    for gy in gy0..=gy1 {
        let dy = to_wy(gy as i32) - cy;
        for gx in gx0..=gx1 {
            let dx = to_wx(gx as i32) - cx;
            if dx*dx + dy*dy <= r2 {
                let idx = base + gy * GW + gx;
                if grid[idx] == 0 { grid[idx] = net; }
                else if grid[idx] != net { grid[idx] = 65535; }
            }
        }
    }
}

fn mark_rect(grid: &mut [u16], l: usize, cx: f64, cy: f64, hw: f64, hh: f64, cos_a: f64, sin_a: f64, clr: f64, net: u16) {
    let ext = (hw + clr).hypot(hh + clr);
    let gx0 = to_gx(cx - ext).max(0) as usize;
    let gx1 = to_gx(cx + ext).min(GW as i32 - 1) as usize;
    let gy0 = to_gy(cy - ext).max(0) as usize;
    let gy1 = to_gy(cy + ext).min(GH as i32 - 1) as usize;
    let base = l * GH * GW;
    let lim_x = hw + clr;
    let lim_y = hh + clr;
    for gy in gy0..=gy1 {
        let dy = to_wy(gy as i32) - cy;
        for gx in gx0..=gx1 {
            let dx = to_wx(gx as i32) - cx;
            let lx = dx * cos_a + dy * sin_a;
            let ly = -dx * sin_a + dy * cos_a;
            if lx.abs() <= lim_x && ly.abs() <= lim_y {
                let idx = base + gy * GW + gx;
                if grid[idx] == 0 { grid[idx] = net; }
                else if grid[idx] != net { grid[idx] = 65535; }
            }
        }
    }
}

fn mark_seg(grid: &mut [u16], l: usize, x1: f64, y1: f64, x2: f64, y2: f64, rad: f64, net: u16) {
    let len = (x2 - x1).hypot(y2 - y1);
    let steps = (len / (STEP * 0.5)).ceil().max(1.0) as i32;
    for s in 0..=steps {
        let t = s as f64 / steps as f64;
        mark_disc(grid, l, x1 + t*(x2-x1), y1 + t*(y2-y1), rad, net);
    }
}

#[derive(Clone)]
struct Anchor { x: f64, y: f64, layer: Option<usize> } // None = all layers (THT/via)

struct Dsu { p: Vec<usize> }
impl Dsu {
    fn new(n: usize) -> Self { Self { p: (0..n).collect() } }
    fn find(&mut self, x: usize) -> usize {
        if self.p[x] != x { self.p[x] = self.find(self.p[x]); }
        self.p[x]
    }
    fn union(&mut self, a: usize, b: usize) {
        let ra = self.find(a); let rb = self.find(b);
        if ra != rb { self.p[ra] = rb; }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let drc_path = &args[1];
    let pcb_in = &args[2];
    let pcb_out = &args[3];

    let text = fs::read_to_string(pcb_in).unwrap();
    let drc: serde_json::Value = serde_json::from_str(&fs::read_to_string(drc_path).unwrap()).unwrap();

    let mut net_to_id: HashMap<String, u16> = HashMap::new();
    let mut id_to_net: HashMap<u16, String> = HashMap::new();
    for l in text.lines() {
        let lt = l.trim();
        if lt.starts_with("(net ") && lt.contains('"') {
            let rest = &lt[5..];
            if let Some(sp) = rest.find(' ') {
                if let Ok(id) = rest[..sp].parse::<u16>() {
                    let name = rest[sp+1..].trim_end_matches(')').trim_matches('"').to_string();
                    net_to_id.insert(name.clone(), id);
                    id_to_net.insert(id, name);
                }
            }
        }
    }
    let mut hv_nets: HashSet<u16> = HashSet::new();
    for (nm, &id) in &net_to_id { if is_hv_name(nm) { hv_nets.insert(id); } }

    // Collect unconnected pairs from DRC to know which nets need routing
    let mut target_nets: Vec<(String, f64, f64, f64, f64)> = Vec::new();
    if let Some(arr) = drc["unconnected_items"].as_array() {
        for u in arr {
            if let Some(items) = u["items"].as_array() {
                if items.len() >= 2 {
                    let d0 = items[0]["description"].as_str().unwrap_or("");
                    let net = d0.find('[').and_then(|a| d0[a+1..].find(']').map(|b| &d0[a+1..a+1+b])).unwrap_or("").to_string();
                    let x1 = items[0]["pos"]["x"].as_f64().unwrap_or(0.0);
                    let y1 = items[0]["pos"]["y"].as_f64().unwrap_or(0.0);
                    let x2 = items[1]["pos"]["x"].as_f64().unwrap_or(0.0);
                    let y2 = items[1]["pos"]["y"].as_f64().unwrap_or(0.0);
                    if !net.is_empty() && net != "VIN" { target_nets.push((net, x1, y1, x2, y2)); }
                }
            }
        }
    }

    // Also collect bad dangling points from DRC to strip
    let mut bad_track_pts: Vec<(f64, f64)> = Vec::new();
    let mut bad_via_pts: Vec<(f64, f64)> = Vec::new();
    if let Some(arr) = drc["violations"].as_array() {
        for v in arr {
            let vt = v["type"].as_str().unwrap_or("");
            if vt == "track_dangling" || vt == "via_dangling" {
                if let Some(items) = v["items"].as_array() {
                    for it in items {
                        let x = it["pos"]["x"].as_f64().unwrap_or(-99.0);
                        let y = it["pos"]["y"].as_f64().unwrap_or(-99.0);
                        if vt == "track_dangling" { bad_track_pts.push((x, y)); }
                        else { bad_via_pts.push((x, y)); }
                    }
                }
            }
        }
    }

    let mut grid = vec![0u16; NL * GH * GW];
    let mut pad_interiors: Vec<(usize, f64, f64, f64, f64, f64, f64, u16)> = Vec::new();
    let mut via_grid = vec![0u16; GH * GW];
    let mut hard_grid = vec![0u16; NL * GH * GW];
    let mut hard_via = vec![0u16; GH * GW];
    let mut hard_snap = false;
    // Border + J6 keepout on via_grid
    for y in 0..GH {
        for x in 0..GW {
            let wx = to_wx(x as i32); let wy = to_wy(y as i32);
            if wx < 1.2 || wx > 83.8 || wy < 1.2 || wy > 54.8 {
                via_grid[y*GW + x] = 65535;
                for l in 0..NL { grid[(l*GH + y)*GW + x] = 65535; }
            }
            if wx >= 69.8 && wx <= 73.6 && wy >= 4.2 && wy <= 7.0 {
                via_grid[y*GW + x] = 65535;
            }
        }
    }

    // Per-net anchors & edges for connected-component analysis
    let mut net_anchors: HashMap<u16, Vec<Anchor>> = HashMap::new();
    let mut net_edges: HashMap<u16, Vec<(usize, usize)>> = HashMap::new();

    let mut clean_pcb = String::with_capacity(text.len() + 32768);
    let b = text.as_bytes();
    let mut i = 0; let mut last = 0;
    let mut stripped_t = 0; let mut stripped_v = 0;

    while i < b.len() {
        if b[i] == b'(' {
            if text[i..].starts_with("(footprint ") {
                let end = find_end(b, i);
                let blk = &text[i..end];
                if let Some(at) = get_val(blk, "(at ") {
                    let xy: Vec<f64> = at.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                    if xy.len() >= 2 {
                        let (fx, fy, fa) = (xy[0], xy[1], xy.get(2).copied().unwrap_or(0.0));
                        let rad = (-fa).to_radians();
                        let bb = blk.as_bytes();
                        let mut p = 0;
                        while p < bb.len() {
                            if bb[p] == b'(' && blk[p..].starts_with("(pad ") {
                                let pe = find_end(bb, p);
                                let pblk = &blk[p..pe];
                                let pat = get_val(pblk, "(at ").unwrap_or("");
                                let pxy: Vec<f64> = pat.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                                let sz = get_val(pblk, "(size ").unwrap_or("");
                                let sxy: Vec<f64> = sz.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                                let drill: f64 = get_val(pblk, "(drill ").and_then(|s| s.split_whitespace().next()?.parse().ok()).unwrap_or(0.0);
                                let net: u16 = get_val(pblk, "(net ").and_then(|s| s.split_whitespace().next()?.parse().ok()).unwrap_or(0);
                                let pnet = if net == 0 { 65535 } else { net };
                                if pxy.len() >= 2 && sxy.len() >= 2 {
                                    let wx = fx + pxy[0]*rad.cos() - pxy[1]*rad.sin();
                                    let wy = fy + pxy[0]*rad.sin() + pxy[1]*rad.cos();
                                    let mut min_x = -sxy[0]*0.5; let mut max_x = sxy[0]*0.5;
                                    let mut min_y = -sxy[1]*0.5; let mut max_y = sxy[1]*0.5;
                                    if pblk.contains("smd custom") {
                                        let mut rest = pblk;
                                        while let Some(pos) = rest.find("(xy ") {
                                            rest = &rest[pos + 4..];
                                            if let Some(ep) = rest.find(')') {
                                                let pts: Vec<f64> = rest[..ep].split_whitespace().filter_map(|t| t.parse().ok()).collect();
                                                if pts.len() >= 2 {
                                                    min_x = min_x.min(pts[0]); max_x = max_x.max(pts[0]);
                                                    min_y = min_y.min(pts[1]); max_y = max_y.max(pts[1]);
                                                }
                                                rest = &rest[ep + 1..];
                                            } else { break; }
                                        }
                                    }
                                    let pad_rot = pxy.get(2).copied().unwrap_or(fa);
                                    let prad = (-pad_rot).to_radians();
                                    let (pc, ps) = (prad.cos(), prad.sin());
                                    let cx_loc = (min_x + max_x)*0.5; let cy_loc = (min_y + max_y)*0.5;
                                    let hw = (max_x - min_x)*0.5; let hh = (max_y - min_y)*0.5;
                                    let rcx = wx + cx_loc*pc - cy_loc*ps;
                                    let rcy = wy + cx_loc*ps + cy_loc*pc;
                                    let is_hv = hv_nets.contains(&net);
                                    let extra = if is_hv { 0.32 } else { 0.175 };
                                    let v_extra = if is_hv { 0.44 } else { 0.295 };
                                    let max_span = sxy[0].max(sxy[1]);
                                    let span = if pblk.contains("thru_hole") && pblk.contains("rect") { max_span * 1.42 } else { max_span };
                                    let r = 0.5 * span + extra;
                                    if pblk.contains("thru_hole") || pblk.contains("np_thru_hole") {
                                        for l in 0..NL { mark_disc(&mut grid, l, wx, wy, r.max(drill*0.5 + 0.30), pnet); }
                                        mark_disc(&mut via_grid, 0, wx, wy, (drill*0.5 + 0.45).max(r + 0.25), 65535);
                                        if net > 0 { net_anchors.entry(net).or_default().push(Anchor { x: wx, y: wy, layer: None }); }
                                    } else if pblk.contains("\"F.Cu\"") {
                                        mark_rect(&mut grid, 0, rcx, rcy, hw, hh, pc, ps, extra, pnet);
                                        pad_interiors.push((0, rcx, rcy, hw, hh, pc, ps, pnet));
                                        mark_rect(&mut via_grid, 0, rcx, rcy, hw, hh, pc, ps, v_extra, pnet);
                                        if net > 0 { net_anchors.entry(net).or_default().push(Anchor { x: wx, y: wy, layer: Some(0) }); }
                                    } else if pblk.contains("\"B.Cu\"") {
                                        mark_rect(&mut grid, 4, rcx, rcy, hw, hh, pc, ps, extra, pnet);
                                        pad_interiors.push((4, rcx, rcy, hw, hh, pc, ps, pnet));
                                        mark_rect(&mut via_grid, 0, rcx, rcy, hw, hh, pc, ps, v_extra, pnet);
                                        if net > 0 { net_anchors.entry(net).or_default().push(Anchor { x: wx, y: wy, layer: Some(4) }); }
                                    }
                                }
                                p = pe; continue;
                            }
                            p += 1;
                        }
                    }
                }
                i = end; continue;
            }
            if text[i..].starts_with("(via") && (b[i+4] == b' ' || b[i+4] == b'\n' || b[i+4] == b'\t') {
                let end = find_end(b, i);
                let blk = &text[i..end];
                let xy: Vec<f64> = get_val(blk, "(at ").unwrap_or("").split_whitespace().filter_map(|s| s.parse().ok()).collect();
                let sz: f64 = get_val(blk, "(size ").and_then(|s| s.parse().ok()).unwrap_or(0.5);
                let net: u16 = get_val(blk, "(net ").and_then(|s| s.parse().ok()).unwrap_or(0);
                if xy.len() >= 2 {
                    if ((xy[0] - 58.6).hypot(xy[1] - 48.1) < 0.06 || (xy[0] - 30.1).hypot(xy[1] - 30.7) < 0.06) || false && bad_via_pts.iter().any(|&(bx, by)| (xy[0]-bx).hypot(xy[1]-by) < 0.08) {
                        clean_pcb.push_str(&text[last..i]); last = end; stripped_v += 1; i = end; continue;
                    }
                    let pnet = if net == 0 { 65535 } else { net };
                    let gclr = if hv_nets.contains(&net) { 0.35 } else { 0.19 };
                    let vclr = if hv_nets.contains(&net) { 0.46 } else { 0.32 };
                    for l in 0..NL { mark_disc(&mut grid, l, xy[0], xy[1], sz*0.5 + gclr, pnet); }
                    mark_disc(&mut via_grid, 0, xy[0], xy[1], sz*0.5 + vclr, 65535);
                    if net > 0 { net_anchors.entry(net).or_default().push(Anchor { x: xy[0], y: xy[1], layer: None }); }
                }
                i = end; continue;
            }
            if text[i..].starts_with("(segment") {
                if !hard_snap { hard_grid.copy_from_slice(&grid); hard_via.copy_from_slice(&via_grid); hard_snap = true; }
                let end = find_end(b, i);
                let blk = &text[i..end];
                let sxy: Vec<f64> = get_val(blk, "(start ").unwrap_or("").split_whitespace().filter_map(|s| s.parse().ok()).collect();
                let exy: Vec<f64> = get_val(blk, "(end ").unwrap_or("").split_whitespace().filter_map(|s| s.parse().ok()).collect();
                let w: f64 = get_val(blk, "(width ").and_then(|s| s.parse().ok()).unwrap_or(0.15);
                let ls = get_val(blk, "(layer ").unwrap_or("").trim_matches('"');
                let net: u16 = get_val(blk, "(net ").and_then(|s| s.parse().ok()).unwrap_or(0);
                if sxy.len() >= 2 && exy.len() >= 2 {
                    if (id_to_net.get(&net).map(|s| s.as_str()) == Some("VIN") && ls == "F.Cu" && sxy[0] > 44.0 && sxy[0] < 55.0 && sxy[1] > 20.0 && sxy[1] < 24.5 && (sxy[0]-exy[0]).hypot(sxy[1]-exy[1]) < 0.35)
                        || (net == 1 && ls == "B.Cu" && sxy[0] > 70.6 && sxy[0] < 71.3 && sxy[1] > 10.9 && sxy[1] < 12.1 && exy[0] > 70.6 && exy[0] < 71.3 && exy[1] > 10.9 && exy[1] < 12.1)
                        || (id_to_net.get(&net).map(|s| s.as_str()) == Some("VIN") && ((sxy[0]-53.65).hypot(sxy[1]-23.45) < 0.15 || (sxy[0]-44.7).hypot(sxy[1]-22.15) < 0.15 || (sxy[0]-46.55).hypot(sxy[1]-20.8) < 0.15 || (sxy[0]-46.1).hypot(sxy[1]-20.8) < 0.15) && (sxy[0]-exy[0]).hypot(sxy[1]-exy[1]) < 0.20)
                        || ((sxy[0]-73.6).hypot(sxy[1]-10.25) < 0.10 && (sxy[0]-exy[0]).hypot(sxy[1]-exy[1]) < 0.15)
                        || false && bad_track_pts.iter().any(|&(bx, by)| { let dx = exy[0]-sxy[0]; let dy = exy[1]-sxy[1]; let l2 = dx*dx+dy*dy; let t = if l2 > 1e-9 { ((bx-sxy[0])*dx + (by-sxy[1])*dy) / l2 } else { 0.0 }.clamp(0.0, 1.0); (sxy[0]+t*dx-bx).hypot(sxy[1]+t*dy-by) < 0.14 }) {
                        clean_pcb.push_str(&text[last..i]); last = end; stripped_t += 1; i = end; continue;
                    }
                    let pnet = if net == 0 { 65535 } else { net };
                    let clr_t = if hv_nets.contains(&net) { 0.32 } else { 0.175 };
                    let clr_v = if hv_nets.contains(&net) { 0.44 } else { 0.295 };
                    mark_seg(&mut via_grid, 0, sxy[0], sxy[1], exy[0], exy[1], w*0.5 + clr_v, pnet);
                    if let Some(l) = layer_to_idx(ls) {
                        mark_seg(&mut grid, l, sxy[0], sxy[1], exy[0], exy[1], w*0.5 + clr_t, pnet);
                        if net > 0 {
                            let v = net_anchors.entry(net).or_default();
                            let i1 = v.len(); v.push(Anchor { x: sxy[0], y: sxy[1], layer: Some(l) });
                            let i2 = v.len(); v.push(Anchor { x: exy[0], y: exy[1], layer: Some(l) });
                            net_edges.entry(net).or_default().push((i1, i2));
                        }
                    } else if matches!(ls, "In4.Cu" | "In3.Cu" | "In1.Cu") && net > 0 {
                        let v = net_anchors.entry(net).or_default();
                        let i1 = v.len(); v.push(Anchor { x: sxy[0], y: sxy[1], layer: Some(99) });
                        let i2 = v.len(); v.push(Anchor { x: exy[0], y: exy[1], layer: Some(99) });
                        net_edges.entry(net).or_default().push((i1, i2));
                    }
                }
                i = end; continue;
            }
        }
        i += 1;
    }
    clean_pcb.push_str(&text[last..]);
    for &(l, rcx, rcy, hw, hh, pc, ps, pnet) in &pad_interiors {
        let ext = hw.hypot(hh);
        let gx0 = to_gx(rcx - ext).max(0) as usize;
        let gx1 = to_gx(rcx + ext).min(GW as i32 - 1) as usize;
        let gy0 = to_gy(rcy - ext).max(0) as usize;
        let gy1 = to_gy(rcy + ext).min(GH as i32 - 1) as usize;
        let base = l * GH * GW;
        let lx_lim = (hw - 0.02).max(0.02);
        let ly_lim = (hh - 0.02).max(0.02);
        for gy in gy0..=gy1 {
            let dy = to_wy(gy as i32) - rcy;
            for gx in gx0..=gx1 {
                let dx = to_wx(gx as i32) - rcx;
                let lx = dx * pc + dy * ps;
                let ly = -dx * ps + dy * pc;
                if lx.abs() <= lx_lim && ly.abs() <= ly_lim {
                    grid[base + gy * GW + gx] = pnet;
                }
            }
        }
    }
    println!("Stripped {} dangling tracks, {} dangling vias", stripped_t, stripped_v);

    // Build DSU per target net + route component-to-component!
    let mut emitted = String::new();
    let mut uid = 910000usize;
    let dirs: [(i32, i32, i32); 8] = [
        (1,0,10),(-1,0,10),(0,1,10),(0,-1,10),(1,1,14),(1,-1,14),(-1,1,14),(-1,-1,14)
    ];
    let mut dist = vec![i32::MAX; NL * GH * GW];
    let mut parent = vec![u32::MAX; NL * GH * GW];
    let mut is_goal = vec![false; NL * GH * GW];
    let mut touched: Vec<usize> = Vec::with_capacity(200000);
    let mut goal_cells: Vec<usize> = Vec::new();

    // Sort target pairs shortest first
    target_nets.sort_by(|a, b| (a.1-a.3).hypot(a.2-a.4).partial_cmp(&(b.1-b.3).hypot(b.2-b.4)).unwrap());

    let mut routed = 0usize;
    let mut failed = 0usize;
    let mut seen_pair: HashSet<(u16, i32, i32, i32, i32)> = HashSet::new();

    for (net, x1, y1, x2, y2) in &target_nets {
        let Some(&nid) = net_to_id.get(net) else { continue; };
        let key = (nid, to_gx(*x1)/3, to_gy(*y1)/3, to_gx(*x2)/3, to_gy(*y2)/3);
        if !seen_pair.insert(key) { continue; }

        let anchors = match net_anchors.get(&nid) { Some(a) => a, None => continue };
        let n = anchors.len();
        let mut dsu = Dsu::new(n);
        if let Some(edges) = net_edges.get(&nid) {
            for &(u, v) in edges { dsu.union(u, v); }
        }
        // Connect coincident anchors on same layer (or THT/via)
        let mut grid_map: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (idx, a) in anchors.iter().enumerate() {
            grid_map.entry((to_gx(a.x), to_gy(a.y))).or_default().push(idx);
        }
        for (&(gx, gy), list) in &grid_map {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    if let Some(other) = grid_map.get(&(gx+dx, gy+dy)) {
                        for &u in list {
                            for &v in other {
                                if u >= v { continue; }
                                if (anchors[u].x - anchors[v].x).hypot(anchors[u].y - anchors[v].y) < 0.12 {
                                    if anchors[u].layer.is_none() || anchors[v].layer.is_none() || anchors[u].layer == anchors[v].layer {
                                        dsu.union(u, v);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // For plane nets (GND, +3V3, VBUS48), all vias/THTs are already connected via inner planes!
        if net == "VBUS48" {
            let mut first_thru: Option<usize> = None;
            for (idx, a) in anchors.iter().enumerate() {
                if a.layer.is_none() {
                    if let Some(f) = first_thru { dsu.union(f, idx); } else { first_thru = Some(idx); }
                }
            }
        }

        // Find anchor closest to (x1,y1) and (x2,y2)
        let a1 = (0..n).min_by(|&i, &j| (anchors[i].x-x1).hypot(anchors[i].y-y1).partial_cmp(&(anchors[j].x-x1).hypot(anchors[j].y-y1)).unwrap()).unwrap();
        let a2 = (0..n).min_by(|&i, &j| (anchors[i].x-x2).hypot(anchors[i].y-y2).partial_cmp(&(anchors[j].x-x2).hypot(anchors[j].y-y2)).unwrap()).unwrap();
        let r1 = dsu.find(a1);
        let r2 = dsu.find(a2);
        if r1 == r2 { continue; } // already connected by earlier route!

        let comp1: Vec<usize> = (0..n).filter(|&i| dsu.find(i) == r1).collect();
        let comp2: Vec<usize> = (0..n).filter(|&i| dsu.find(i) == r2).collect();
        // Always search from smaller component to larger component!
        let (src_c, dst_c) = if comp1.len() <= comp2.len() { (&comp1, &comp2) } else { (&comp2, &comp1) };

        // Pick heuristic target = dst anchor closest to src centroid
        let scx: f64 = src_c.iter().map(|&i| anchors[i].x).sum::<f64>() / src_c.len() as f64;
        let scy: f64 = src_c.iter().map(|&i| anchors[i].y).sum::<f64>() / src_c.len() as f64;
        let best_dst = *dst_c.iter().min_by(|&&i, &&j| (anchors[i].x-scx).hypot(anchors[i].y-scy).partial_cmp(&(anchors[j].x-scx).hypot(anchors[j].y-scy)).unwrap()).unwrap();
        let tx = to_gx(anchors[best_dst].x).clamp(3, GW as i32 - 4);
        let ty = to_gy(anchors[best_dst].y).clamp(3, GH as i32 - 4);

        for &idx in &touched { dist[idx] = i32::MAX; parent[idx] = u32::MAX; }
        touched.clear();
        for &idx in &goal_cells { is_goal[idx] = false; }
        goal_cells.clear();

        // Mark all cells of dst_c as goals
        let mut goal_anchor_map: HashMap<usize, usize> = HashMap::new();
        for &di in dst_c {
            let gx = to_gx(anchors[di].x).clamp(3, GW as i32 - 4) as usize;
            let gy = to_gy(anchors[di].y).clamp(3, GH as i32 - 4) as usize;
            let ls: Vec<usize> = match anchors[di].layer {
                Some(99) => {
                    let vi = gy * GW + gx;
                    if via_grid[vi] == 0 || via_grid[vi] == nid { (0..NL).collect() } else { vec![] }
                }
                Some(l) => vec![l],
                None => (0..NL).collect(),
            };
            for l in ls {
                let idx = (l * GH + gy) * GW + gx;
                if !is_goal[idx] { is_goal[idx] = true; goal_cells.push(idx); goal_anchor_map.insert(idx, di); }
            }
        }

        // Seed PQ with all cells of src_c
        let mut goal_pts: Vec<(i32, i32)> = Vec::new();
        let gstep = (dst_c.len() / 16).max(1);
        for &di in dst_c.iter().step_by(gstep).take(16) { goal_pts.push((to_gx(anchors[di].x), to_gy(anchors[di].y))); }
        if goal_pts.is_empty() { goal_pts.push((tx, ty)); }
        let calc_h = |x: i32, y: i32| -> i32 { goal_pts.iter().map(|&(gx, gy)| ((x-gx).abs() + (y-gy).abs()) * 18).min().unwrap_or(0) };
        let mut goal_idx: Option<usize> = None;
        let mut src_anchor_map: HashMap<usize, usize> = HashMap::new();
        let mut expands = 0usize;
        let mut best_h = i32::MAX;
        let mut best_pt = (0usize, 0i32, 0i32);
        let mut used_ripup = false;
        for allow_ripup in [false] {
            for &idx in &touched { dist[idx] = i32::MAX; parent[idx] = u32::MAX; }
            touched.clear();
            src_anchor_map.clear();
            let mut pq = BinaryHeap::new();
        
        let mut near_pts: Vec<(i32, i32)> = Vec::new();
        for &si in src_c {
            let gx = to_gx(anchors[si].x).clamp(3, GW as i32 - 4);
            let gy = to_gy(anchors[si].y).clamp(3, GH as i32 - 4);
            near_pts.push((gx, gy));
            let ls: Vec<usize> = match anchors[si].layer {
                Some(99) => {
                    let vi = gy as usize * GW + gx as usize;
                    if via_grid[vi] == 0 || via_grid[vi] == nid { (0..NL).collect() } else { vec![] }
                }
                Some(l) => vec![l],
                None => (0..NL).collect(),
            };
            for l in ls {
                let idx = (l * GH + gy as usize) * GW + gx as usize;
                if dist[idx] > 0 {
                    dist[idx] = 0; touched.push(idx); src_anchor_map.insert(idx, si);
                    let h = calc_h(gx, gy);
                    pq.push(Node { f: h, g: 0, l, x: gx, y: gy });
                }
            }
        }
        if src_c.len() > 2 { near_pts.clear(); }
        if dst_c.len() <= 2 { for &di in dst_c { near_pts.push((to_gx(anchors[di].x), to_gy(anchors[di].y))); } }

        
        expands = 0;
        while let Some(cur) = pq.pop() {
            let cidx = (cur.l * GH + cur.y as usize) * GW + cur.x as usize;
            if cur.g > dist[cidx] { continue; }
            if is_goal[cidx] { goal_idx = Some(cidx); break; }
            if net == "GND" && !src_c.iter().any(|&i| anchors[i].layer.is_none()) && cur.g > 0 && via_grid[cur.y as usize * GW + cur.x as usize] == 0 {
                goal_idx = Some(cidx); break;
            }
            expands += 1;
            let ch = calc_h(cur.x, cur.y); if ch < best_h { best_h = ch; best_pt = (cur.l, cur.x, cur.y); }
            if expands > 12_000_000 { break; }

            for &(dx, dy, cost) in &dirs {
                let nx = cur.x + dx; let ny = cur.y + dy;
                if nx < 3 || nx >= GW as i32 - 3 || ny < 3 || ny >= GH as i32 - 3 { continue; }
                let nidx = (cur.l * GH + ny as usize) * GW + nx as usize;
                let gval = grid[nidx];
                let hval = hard_grid[nidx];
                if gval != 0 && gval != nid && !is_goal[nidx] {
                    if allow_ripup && (hval == 0 || hval == nid) {
                        // Crossable foreign track in rip-up mode!
                    } else {
                        let near = near_pts.iter().any(|&(px, py)| (nx-px).abs() <= 2 && (ny-py).abs() <= 2);
                        if !near { continue; }
                    }
                }
                let pen = if gval != 0 && gval != nid { if allow_ripup && (hval == 0 || hval == nid) { 180 } else { 8000 } } else { 0 };
                let ng = cur.g + cost + pen;
                if ng < dist[nidx] {
                    if dist[nidx] == i32::MAX { touched.push(nidx); }
                    dist[nidx] = ng; parent[nidx] = cidx as u32;
                    let h = calc_h(nx, ny);
                    pq.push(Node { f: ng + h, g: ng, l: cur.l, x: nx, y: ny });
                }
            }
            let vi = cur.y as usize * GW + cur.x as usize;
            if via_grid[vi] == 0 || via_grid[vi] == nid || (allow_ripup && (hard_via[vi] == 0 || hard_via[vi] == nid)) {
                for nl in 0..NL {
                    if nl == cur.l { continue; }
                    let nidx = (nl * GH + cur.y as usize) * GW + cur.x as usize;
                    let gval = grid[nidx];
                    let hval = hard_grid[nidx];
                    if gval != 0 && gval != nid && !is_goal[nidx] && !(allow_ripup && (hval == 0 || hval == nid)) { continue; }
                    let vpen = if via_grid[vi] != 0 && via_grid[vi] != nid { 250 } else { 0 };
                    let ng = cur.g + 50 + vpen;
                    if ng < dist[nidx] {
                        if dist[nidx] == i32::MAX { touched.push(nidx); }
                        dist[nidx] = ng; parent[nidx] = cidx as u32;
                        let h = calc_h(cur.x, cur.y);
                        pq.push(Node { f: ng + h, g: ng, l: nl, x: cur.x, y: cur.y });
                    }
                }
            }
        }

        
            if goal_idx.is_some() { used_ripup = allow_ripup; break; }
        }
        if let Some(gidx) = goal_idx {
            let mut path: Vec<(usize, i32, i32)> = Vec::new();
            let mut cur = gidx;
            let mut start_idx = gidx;
            while cur != u32::MAX as usize {
                start_idx = cur;
                let l = cur / (GH * GW);
                let rem = cur % (GH * GW);
                let y = (rem / GW) as i32;
                let x = (rem % GW) as i32;
                path.push((l, x, y));
                let p = parent[cur];
                if p == u32::MAX { break; }
                cur = p as usize;
            }
            path.reverse();

            // Exact start & end coordinates from their anchors
            let sa = src_anchor_map.get(&start_idx).copied().unwrap_or(src_c[0]);
            let plane_drop = !is_goal[gidx] && (net == "GND" || net == "+3V3");
            let da = goal_anchor_map.get(&gidx).copied().unwrap_or(best_dst);
            let (sx_f, sy_f) = (anchors[sa].x, anchors[sa].y);
            let (ex_f, ey_f) = if plane_drop { (to_wx(path.last().unwrap().1), to_wy(path.last().unwrap().2)) } else { (anchors[da].x, anchors[da].y) };
            let w_trace = if hv_nets.contains(&nid) { 0.30 } else if net == "+5V" || net == "+3V3" || net == "GND" { 0.127 } else { 0.105 };
            let clr_t = if hv_nets.contains(&nid) { 0.32 } else { 0.175 };
            let clr_v = if hv_nets.contains(&nid) { 0.44 } else { 0.295 };

            // Compress collinear steps + emit segments & vias
            let mut new_segs: Vec<(usize, f64, f64, f64, f64)> = Vec::new();
            let mut new_vias: Vec<(f64, f64)> = if plane_drop { vec![(ex_f, ey_f)] } else { Vec::new() };
            if anchors[sa].layer == Some(99) { new_vias.push((sx_f, sy_f)); }
            if !plane_drop && anchors[da].layer == Some(99) { new_vias.push((ex_f, ey_f)); }
            if path.len() >= 1 {
                let mut prev = (path[0].0, sx_f, sy_f);
                let mut idx_p = 1;
                while idx_p < path.len() {
                    if path[idx_p].0 != prev.0 {
                        let vx = to_wx(path[idx_p].1); let vy = to_wy(path[idx_p].2);
                        if (prev.1 - vx).hypot(prev.2 - vy) > 0.01 {
                            new_segs.push((prev.0, prev.1, prev.2, vx, vy));
                        }
                        new_vias.push((vx, vy));
                        prev = (path[idx_p].0, vx, vy);
                        idx_p += 1;
                        continue;
                    }
                    // Extend collinear run
                    let mut end_p = idx_p;
                    let dx0 = path[idx_p].1 - path[idx_p-1].1;
                    let dy0 = path[idx_p].2 - path[idx_p-1].2;
                    while end_p + 1 < path.len() && path[end_p+1].0 == prev.0
                        && (path[end_p+1].1 - path[end_p].1) == dx0
                        && (path[end_p+1].2 - path[end_p].2) == dy0 {
                        end_p += 1;
                    }
                    let nx = if end_p + 1 == path.len() { ex_f } else { to_wx(path[end_p].1) };
                    let ny = if end_p + 1 == path.len() { ey_f } else { to_wy(path[end_p].2) };
                    if (prev.1 - nx).hypot(prev.2 - ny) > 0.01 {
                        new_segs.push((prev.0, prev.1, prev.2, nx, ny));
                    }
                    prev = (prev.0, nx, ny);
                    idx_p = end_p + 1;
                }
                if (prev.1 - ex_f).hypot(prev.2 - ey_f) > 0.01 {
                    new_segs.push((prev.0, prev.1, prev.2, ex_f, ey_f));
                }
            }

            let v_anc = net_anchors.entry(nid).or_default();
            let v_edg = net_edges.entry(nid).or_default();
            for (l, x1, y1, x2, y2) in new_segs {
                emitted.push_str(&format!("\t(segment (start {:.4} {:.4}) (end {:.4} {:.4}) (width {:.2}) (layer \"{}\") (net {}) (uuid \"00000000-0000-0000-0000-0000cc{:06}\"))\n", x1, y1, x2, y2, w_trace, LNAMES[l], nid, uid));
                uid += 1;
                mark_seg(&mut grid, l, x1, y1, x2, y2, w_trace*0.5 + clr_t, nid);
                mark_seg(&mut via_grid, 0, x1, y1, x2, y2, w_trace*0.5 + clr_v, nid);
                let u1 = v_anc.len(); v_anc.push(Anchor { x: x1, y: y1, layer: Some(l) });
                let u2 = v_anc.len(); v_anc.push(Anchor { x: x2, y: y2, layer: Some(l) });
                v_edg.push((u1, u2));
            }
            for (vx, vy) in new_vias {
                emitted.push_str(&format!("\t(via (at {:.4} {:.4}) (size 0.35) (drill 0.15) (layers \"F.Cu\" \"B.Cu\") (net {}) (uuid \"00000000-0000-0000-0000-0000cc{:06}\"))\n", vx, vy, nid, uid));
                uid += 1;
                let gr = if hv_nets.contains(&nid) { 0.88 } else { 0.56 };
                let vr = if hv_nets.contains(&nid) { 0.95 } else { 0.68 };
                for l in 0..NL { mark_disc(&mut grid, l, vx, vy, gr, nid); }
                mark_disc(&mut via_grid, 0, vx, vy, vr, nid);
                v_anc.push(Anchor { x: vx, y: vy, layer: None });
            }
            routed += 1;
        } else {
            println!("  FAILED: {} ({:.2},{:.2}) -> ({:.2},{:.2}) [|C1|={}, |C2|={}, exp={}, best=L{}({:.1},{:.1}) h={}]", net, x1, y1, x2, y2, src_c.len(), dst_c.len(), expands, best_pt.0, to_wx(best_pt.1), to_wy(best_pt.2), best_h);
            failed += 1;
        }
    }

    let insert_pos = clean_pcb.rfind(')').unwrap();
    clean_pcb.insert_str(insert_pos, &emitted);
    fs::write(pcb_out, clean_pcb).unwrap();
    println!("route_cc: routed {} components, failed {} -> {}", routed, failed, pcb_out);
}
