use std::fs;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::cmp::Ordering;

const STEP: f64 = 0.10;
const GW: usize = 850; // 85.0 / 0.10
const GH: usize = 560; // 56.0 / 0.10
const NL: usize = 5;   // 0:F.Cu, 1:In2.Cu, 2:In5.Cu, 3:In6.Cu, 4:B.Cu
const LNAMES: [&str; NL] = ["F.Cu", "In2.Cu", "In5.Cu", "In6.Cu", "B.Cu"];

fn is_hv_name(n: &str) -> bool {
    n == "VBUS48" || n == "VIN" || n == "VIN_F" || n == "VBAT" || n.ends_with("_SRC") || n.ends_with("_OUT") || n.ends_with("_SH")
}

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
fn to_gx(x: f64) -> i32 { (x / STEP).round() as i32 }
fn to_gy(y: f64) -> i32 { (y / STEP).round() as i32 }
fn to_wx(gx: i32) -> f64 { gx as f64 * STEP }
fn to_wy(gy: i32) -> f64 { gy as f64 * STEP }

fn find_end(b: &[u8], s: usize) -> usize {
    let mut d = 0i32; let mut q = false; let mut j = s;
    while j < b.len() {
        match b[j] { b'"' => q = !q, b'(' if !q => d += 1, b')' if !q => { d -= 1; if d == 0 { return j+1; } } _ => {} }
        j += 1;
    }
    b.len()
}
fn get_val<'a>(blk: &'a str, key: &str) -> Option<&'a str> {
    let idx = blk.find(key)?;
    let rest = &blk[idx + key.len()..];
    Some(&rest[..rest.find(')')?])
}

#[derive(Eq, PartialEq)]
struct Node { f: i32, g: i32, l: usize, x: i32, y: i32 }
impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering { other.f.cmp(&self.f).then_with(|| other.g.cmp(&self.g)) }
}
impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}

fn mark_disc(grid: &mut [u16], l: usize, cx: f64, cy: f64, rad: f64, net: u16) {
    let r = (rad / STEP).ceil() as i32;
    let gx0 = to_gx(cx); let gy0 = to_gy(cy);
    let r2 = rad * rad;
    for dy in -r..=r {
        let y = gy0 + dy; if y < 2 || y >= (GH as i32) - 2 { continue; }
        for dx in -r..=r {
            let x = gx0 + dx; if x < 2 || x >= (GW as i32) - 2 { continue; }
            let ddx = to_wx(x) - cx; let ddy = to_wy(y) - cy;
            if ddx*ddx + ddy*ddy <= r2 {
                let idx = (l * GH + y as usize) * GW + x as usize;
                if grid[idx] == 0 { grid[idx] = net; }
                else if grid[idx] != net { grid[idx] = 65535; } // multi-net conflict wall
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
        let wy = to_wy(gy as i32);
        let dy = wy - cy;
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let drc_path = args.get(1).map(|s| s.as_str()).unwrap_or("electronics/nerv/place/drc_pre.json");
    let pcb_in = args.get(2).map(|s| s.as_str()).unwrap_or("/tmp/nerv_card_prezone.kicad_pcb");
    let pcb_out = args.get(3).map(|s| s.as_str()).unwrap_or("/tmp/nerv_card_routed.kicad_pcb");

    let text = fs::read_to_string(pcb_in).unwrap();
    let drc: serde_json::Value = serde_json::from_str(&fs::read_to_string(drc_path).unwrap()).unwrap();

    // Build net name -> id map
    let mut net_to_id: HashMap<String, u16> = HashMap::new();
    for l in text.lines() {
        let lt = l.trim();
        if lt.starts_with("(net ") && lt.contains('"') {
            let rest = &lt[5..];
            if let Some(sp) = rest.find(' ') {
                if let Ok(id) = rest[..sp].parse::<u16>() {
                    let q1 = rest.find('"').unwrap();
                    let q2 = rest[q1+1..].find('"').unwrap() + q1 + 1;
                    net_to_id.insert(rest[q1+1..q2].to_string(), id);
                }
            }
        }
    }

    // Collect positions of dangling tracks/vias from DRC to strip cleanly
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

    // Strip bad dangling tracks/vias & build obstacle grids
    // grid[l][y][x]: 0 = free, net_id = owned by net_id, 65535 = blocked for all
    // via_grid[y][x]: 0 = free for via, net_id = same-net via/pad, 65535 = blocked for via
    let mut hv_nets: HashSet<u16> = HashSet::new();
    for (nm, &id) in &net_to_id { if is_hv_name(nm) { hv_nets.insert(id); } }
    let mut grid = vec![0u16; NL * GH * GW];
    let mut via_grid = vec![0u16; GH * GW];

    // Block J6 TC2030 keepout (70.0..73.6, 4.2..7.0) on via_grid
    for y in 0..GH { for x in 0..GW { let wx = to_wx(x as i32); let wy = to_wy(y as i32); if wx >= 69.8 && wx <= 73.6 && wy >= 4.2 && wy <= 7.0 { via_grid[y*GW + x] = 65535; } } }
    // Mark board border margin (1.0 mm)
    for y in 0..GH {
        for x in 0..GW {
            let wx = to_wx(x as i32); let wy = to_wy(y as i32);
            if wx < 1.2 || wx > 83.8 || wy < 1.2 || wy > 54.8 {
                via_grid[y*GW + x] = 65535;
                for l in 0..NL { grid[(l*GH + y)*GW + x] = 65535; }
            }
        }
    }

    let mut clean_pcb = String::with_capacity(text.len() + 32768);
    let b = text.as_bytes();
    let mut i = 0;
    let mut last = 0;
    let mut stripped_t = 0usize;
    let mut stripped_v = 0usize;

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
                                let psz = get_val(pblk, "(size ").unwrap_or("0.5 0.5");
                                let sxy: Vec<f64> = psz.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                                let drill: f64 = get_val(pblk, "(drill ").and_then(|s| s.split_whitespace().next()).and_then(|s| s.parse().ok()).unwrap_or(0.0);
                                let net: u16 = get_val(pblk, "(net ").and_then(|s| s.split_whitespace().next()).and_then(|s| s.parse().ok()).unwrap_or(0);
                                let pnet = if net == 0 { 65535 } else { net };
                                if pxy.len() >= 2 && sxy.len() >= 2 {
                                    let wx = fx + pxy[0]*rad.cos() - pxy[1]*rad.sin();
                                    let wy = fy + pxy[0]*rad.sin() + pxy[1]*rad.cos();
                                    let mut min_x = -sxy[0] * 0.5; let mut max_x = sxy[0] * 0.5;
                                    let mut min_y = -sxy[1] * 0.5; let mut max_y = sxy[1] * 0.5;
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
                                    let cx_loc = (min_x + max_x) * 0.5;
                                    let cy_loc = (min_y + max_y) * 0.5;
                                    let hw = (max_x - min_x) * 0.5;
                                    let hh = (max_y - min_y) * 0.5;
                                    let rcx = wx + cx_loc * pc - cy_loc * ps;
                                    let rcy = wy + cx_loc * ps + cy_loc * pc;
                                    let is_hv = hv_nets.contains(&net);
                                    let extra = if is_hv { 0.54 } else { 0.22 };
                                    let v_extra = if is_hv { 0.72 } else { 0.36 };
                                    let max_span = sxy[0].max(sxy[1]);
                                    let span = if pblk.contains("thru_hole") && pblk.contains("rect") { max_span * 1.42 } else { max_span };
                                    let r = 0.5 * span + extra;
                                    if pblk.contains("thru_hole") || pblk.contains("np_thru_hole") {
                                        for l in 0..NL { mark_disc(&mut grid, l, wx, wy, r.max(drill*0.5 + 0.30), pnet); }
                                        mark_disc(&mut via_grid, 0, wx, wy, (drill*0.5 + 0.45).max(r + 0.25), 65535);
                                    } else if pblk.contains("\"F.Cu\"") {
                                        mark_rect(&mut grid, 0, rcx, rcy, hw, hh, pc, ps, extra, pnet);
                                        mark_rect(&mut via_grid, 0, rcx, rcy, hw, hh, pc, ps, v_extra, pnet);
                                    } else if pblk.contains("\"B.Cu\"") {
                                        mark_rect(&mut grid, 4, rcx, rcy, hw, hh, pc, ps, extra, pnet);
                                        mark_rect(&mut via_grid, 0, rcx, rcy, hw, hh, pc, ps, v_extra, pnet);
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
                let at = get_val(blk, "(at ").unwrap_or("");
                let xy: Vec<f64> = at.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                let drill: f64 = get_val(blk, "(drill ").and_then(|s| s.parse().ok()).unwrap_or(0.3);
                let sz: f64 = get_val(blk, "(size ").and_then(|s| s.parse().ok()).unwrap_or(0.6);
                let net: u16 = get_val(blk, "(net ").and_then(|s| s.parse().ok()).unwrap_or(0);
                if xy.len() >= 2 {
                    let is_bad = bad_via_pts.iter().any(|&(bx, by)| (bx-xy[0]).hypot(by-xy[1]) < 0.05);
                    if is_bad {
                        clean_pcb.push_str(&text[last..i]);
                        last = end;
                        stripped_v += 1;
                        i = end; continue;
                    }
                    let pnet = if net == 0 { 65535 } else { net };
                    for l in 0..NL { mark_disc(&mut grid, l, xy[0], xy[1], sz*0.5 + 0.24, pnet); }
                    // Hole-to-hole clearance >= 0.254 + 0.125 + drill/2 => center dist >= 0.56
                    mark_disc(&mut via_grid, 0, xy[0], xy[1], (drill*0.5 + 0.45).max(0.58), 65535);
                }
                i = end; continue;
            }
            if text[i..].starts_with("(segment") {
                let end = find_end(b, i);
                let blk = &text[i..end];
                if let (Some(st), Some(en), Some(ls), Some(ns)) = (get_val(blk, "(start "), get_val(blk, "(end "), get_val(blk, "(layer "), get_val(blk, "(net ")) {
                    let sxy: Vec<f64> = st.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                    let exy: Vec<f64> = en.split_whitespace().filter_map(|s| s.parse().ok()).collect();
                    let w: f64 = get_val(blk, "(width ").and_then(|s| s.parse().ok()).unwrap_or(0.15);
                    let net: u16 = ns.parse().unwrap_or(0);
                    if sxy.len() >= 2 && exy.len() >= 2 {
                        let is_bad = bad_track_pts.iter().any(|&(bx, by)| (bx-sxy[0]).hypot(by-sxy[1]) < 0.03 || (bx-exy[0]).hypot(by-exy[1]) < 0.03);
                        if is_bad {
                            clean_pcb.push_str(&text[last..i]);
                            last = end;
                            stripped_t += 1;
                            i = end; continue;
                        }
                        let pnet = if net == 0 { 65535 } else { net };
                        let clr_t = if hv_nets.contains(&net) { 0.54 } else { 0.23 };
                        let clr_v = if hv_nets.contains(&net) { 0.72 } else { 0.39 };
                        mark_seg(&mut via_grid, 0, sxy[0], sxy[1], exy[0], exy[1], w*0.5 + clr_v, pnet);
                        if let Some(l) = layer_to_idx(ls.trim_matches('"')) {
                            mark_seg(&mut grid, l, sxy[0], sxy[1], exy[0], exy[1], w*0.5 + clr_t, pnet);
                        }
                    }
                }
                i = end; continue;
            }
        }
        i += 1;
    }
    clean_pcb.push_str(&text[last..]);
    println!("Stripped {} dangling tracks, {} dangling vias", stripped_t, stripped_v);

    // Parse unconnected items from drc_pre.json
    let mut pairs: Vec<(String, u16, f64, f64, Option<usize>, f64, f64, Option<usize>)> = Vec::new();
    if let Some(arr) = drc["unconnected_items"].as_array() {
        for u in arr {
            let d0 = u["items"][0]["description"].as_str().unwrap_or("");
            let d1 = u["items"][1]["description"].as_str().unwrap_or("");
            let net = if let (Some(lb), Some(rb)) = (d0.find('['), d0.find(']')) { d0[lb+1..rb].to_string() } else { continue; };
            let nid = match net_to_id.get(&net) { Some(&v) => v, None => continue };
            let x1 = u["items"][0]["pos"]["x"].as_f64().unwrap_or(0.0);
            let y1 = u["items"][0]["pos"]["y"].as_f64().unwrap_or(0.0);
            let x2 = u["items"][1]["pos"]["x"].as_f64().unwrap_or(0.0);
            let y2 = u["items"][1]["pos"]["y"].as_f64().unwrap_or(0.0);
            let parse_l = |d: &str| -> Option<usize> {
                if d.contains("PTH ") || d.contains("Via ") { None }
                else if d.contains("on F.Cu") { Some(0) }
                else if d.contains("on In2.Cu") { Some(1) }
                else if d.contains("on In5.Cu") { Some(2) }
                else if d.contains("on In6.Cu") { Some(3) }
                else if d.contains("on B.Cu") { Some(4) }
                else { None }
            };
            pairs.push((net, nid, x1, y1, parse_l(d0), x2, y2, parse_l(d1)));
        }
    }
    // Route shortest pairs first
    pairs.sort_by(|a, b| (a.2-a.5).hypot(a.3-a.6).partial_cmp(&(b.2-b.5).hypot(b.3-b.6)).unwrap());

    let mut emitted = String::new();
    let mut routed = 0usize;
    let mut failed = 0usize;
    let mut uid = 1usize;

    let dirs: [(i32, i32, i32); 8] = [(1,0,10),(-1,0,10),(0,1,10),(0,-1,10),(1,1,14),(1,-1,14),(-1,1,14),(-1,-1,14)];
    let mut dist = vec![i32::MAX; NL * GH * GW];
    let mut parent = vec![u32::MAX; NL * GH * GW];
    let mut touched: Vec<usize> = Vec::with_capacity(65536);

    for (net, nid, x1, y1, l1_opt, x2, y2, l2_opt) in &pairs {
        let sx = to_gx(*x1).clamp(3, GW as i32 - 4);
        let sy = to_gy(*y1).clamp(3, GH as i32 - 4);
        let tx = to_gx(*x2).clamp(3, GW as i32 - 4);
        let ty = to_gy(*y2).clamp(3, GH as i32 - 4);

        // Quick GND / +3V3 plane drop if one endpoint is a pad and we can drop a via nearby!
        if (net == "GND" || net == "+3V3") && (l1_opt.is_some() || l2_opt.is_some()) {
            let mut dropped_any = false;
            for &(px, py, pl_opt) in &[(*x1, *y1, *l1_opt), (*x2, *y2, *l2_opt)] {
                if let Some(pl) = pl_opt {
                    // Find nearest free via cell within 1.8 mm on pl
                    let mut best: Option<(f64, i32, i32)> = None;
                    let gx0 = to_gx(px); let gy0 = to_gy(py);
                    for dy in -12..=12 {
                        for dx in -12..=12 {
                            let vx = gx0 + dx; let vy = gy0 + dy;
                            if vx < 5 || vx >= GW as i32 - 5 || vy < 5 || vy >= GH as i32 - 5 { continue; }
                            let vi = vy as usize * GW + vx as usize;
                            let gi = (pl * GH + vy as usize) * GW + vx as usize;
                            if (via_grid[vi] == 0 || via_grid[vi] == *nid) && (grid[gi] == 0 || grid[gi] == *nid) {
                                let d = (to_wx(vx)-px).hypot(to_wy(vy)-py);
                                if d >= 0.35 && best.map_or(true, |b| d < b.0) {
                                    let steps = (d / 0.08).ceil() as i32;
                                    let mut line_ok = true;
                                    for st in 1..steps {
                                        let t = st as f64 / steps as f64;
                                        let lx = to_gx(px + t * (to_wx(vx) - px)).clamp(0, GW as i32 - 1) as usize;
                                        let ly = to_gy(py + t * (to_wy(vy) - py)).clamp(0, GH as i32 - 1) as usize;
                                        let gv = grid[(pl * GH + ly) * GW + lx];
                                        if gv != 0 && gv != *nid { line_ok = false; break; }
                                    }
                                    if line_ok { best = Some((d, vx, vy)); }
                                }
                            }
                        }
                    }
                    if let Some((_, vx, vy)) = best {
                        let wx = to_wx(vx); let wy = to_wy(vy);
                        emitted.push_str(&format!("\t(segment (start {:.4} {:.4}) (end {:.4} {:.4}) (width 0.18) (layer \"{}\") (net {}) (uuid \"00000000-0000-0000-0000-0000rt{:06}\"))\n", px, py, wx, wy, LNAMES[pl], nid, uid)); uid += 1;
                        emitted.push_str(&format!("\t(via (at {:.4} {:.4}) (size 0.5) (drill 0.25) (layers \"F.Cu\" \"B.Cu\") (net {}) (uuid \"00000000-0000-0000-0000-0000rt{:06}\"))\n", wx, wy, nid, uid)); uid += 1;
                        mark_seg(&mut grid, pl, px, py, wx, wy, 0.30, *nid);
                        for l in 0..NL { mark_disc(&mut grid, l, wx, wy, 0.48, *nid); }
                        mark_disc(&mut via_grid, 0, wx, wy, 0.58, 65535);
                        dropped_any = true;
                    }
                }
            }
            if dropped_any { routed += 1; continue; }
        }

        // 3D A*
        for &idx in &touched { dist[idx] = i32::MAX; parent[idx] = u32::MAX; }
        touched.clear();
        let mut pq = BinaryHeap::new();
        let start_layers: Vec<usize> = match *l1_opt { Some(l) => vec![l], None => (0..NL).collect() };
        for &sl in &start_layers {
            let idx = (sl * GH + sy as usize) * GW + sx as usize;
            dist[idx] = 0; touched.push(idx);
            let h = ((sx-tx).abs() + (sy-ty).abs()) * 10;
            pq.push(Node { f: h, g: 0, l: sl, x: sx, y: sy });
        }

        let mut goal_idx: Option<usize> = None;
        let mut expands = 0usize;
        while let Some(cur) = pq.pop() {
            let cidx = (cur.l * GH + cur.y as usize) * GW + cur.x as usize;
            if cur.g > dist[cidx] { continue; }
            if (cur.x - tx).abs() <= 1 && (cur.y - ty).abs() <= 1 && l2_opt.map_or(true, |tl| tl == cur.l) {
                goal_idx = Some(cidx);
                break;
            }
            expands += 1;
            if expands > 3_000_000 { break; }

            // 8 planar neighbors
            for &(dx, dy, cost) in &dirs {
                let nx = cur.x + dx; let ny = cur.y + dy;
                if nx < 3 || nx >= GW as i32 - 3 || ny < 3 || ny >= GH as i32 - 3 { continue; }
                let nidx = (cur.l * GH + ny as usize) * GW + nx as usize;
                let gval = grid[nidx];
                let near_end = ((nx-sx).abs() <= 3 && (ny-sy).abs() <= 3) || ((nx-tx).abs() <= 3 && (ny-ty).abs() <= 3);
                if gval != 0 && gval != *nid && !near_end { continue; }
                let ng = cur.g + cost + if gval != 0 && gval != *nid { 80 } else { 0 };
                if ng < dist[nidx] {
                    if dist[nidx] == i32::MAX { touched.push(nidx); }
                    dist[nidx] = ng; parent[nidx] = cidx as u32;
                    let h = ((nx-tx).abs() + (ny-ty).abs()) * 14;
                    pq.push(Node { f: ng + h, g: ng, l: cur.l, x: nx, y: ny });
                }
            }
            // Via transition to other layers
            let vi = cur.y as usize * GW + cur.x as usize;
            if via_grid[vi] == 0 || via_grid[vi] == *nid {
                for nl in 0..NL {
                    if nl == cur.l { continue; }
                    let nidx = (nl * GH + cur.y as usize) * GW + cur.x as usize;
                    let gval = grid[nidx];
                    if gval != 0 && gval != *nid { continue; }
                    let ng = cur.g + 45;
                    if ng < dist[nidx] {
                        if dist[nidx] == i32::MAX { touched.push(nidx); }
                        dist[nidx] = ng; parent[nidx] = cidx as u32;
                        let h = ((cur.x-tx).abs() + (cur.y-ty).abs()) * 14;
                        pq.push(Node { f: ng + h, g: ng, l: nl, x: cur.x, y: cur.y });
                    }
                }
            }
        }

        if let Some(gidx) = goal_idx {
            let mut path: Vec<(usize, i32, i32)> = Vec::new();
            let mut cur = gidx;
            while cur != u32::MAX as usize {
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
            // Emit exact start stub -> path -> exact end stub
            let (sl, fx, fy) = path[0];
            if (*x1 - to_wx(fx)).hypot(*y1 - to_wy(fy)) > 0.005 {
                emitted.push_str(&format!("\t(segment (start {:.4} {:.4}) (end {:.4} {:.4}) (width 0.15) (layer \"{}\") (net {}) (uuid \"00000000-0000-0000-0000-0000rt{:06}\"))\n", x1, y1, to_wx(fx), to_wy(fy), LNAMES[sl], nid, uid)); uid += 1;
            }
            let mut k = 0;
            while k + 1 < path.len() {
                let (l0, x0, y0) = path[k];
                let (l1, x1g, y1g) = path[k + 1];
                if l0 != l1 {
                    let wx = to_wx(x0); let wy = to_wy(y0);
                    emitted.push_str(&format!("\t(via (at {:.4} {:.4}) (size 0.5) (drill 0.25) (layers \"F.Cu\" \"B.Cu\") (net {}) (uuid \"00000000-0000-0000-0000-0000rt{:06}\"))\n", wx, wy, nid, uid)); uid += 1;
                    for l in 0..NL { mark_disc(&mut grid, l, wx, wy, 0.48, *nid); }
                    mark_disc(&mut via_grid, 0, wx, wy, 0.58, 65535);
                    k += 1;
                } else {
                    // Merge collinear steps on same layer
                    let dx = x1g - x0; let dy = y1g - y0;
                    let mut m = k + 1;
                    while m + 1 < path.len() && path[m+1].0 == l0 && (path[m+1].1 - path[m].1) == dx && (path[m+1].2 - path[m].2) == dy {
                        m += 1;
                    }
                    let ax = to_wx(x0); let ay = to_wy(y0);
                    let bx = to_wx(path[m].1); let by = to_wy(path[m].2);
                    emitted.push_str(&format!("\t(segment (start {:.4} {:.4}) (end {:.4} {:.4}) (width 0.15) (layer \"{}\") (net {}) (uuid \"00000000-0000-0000-0000-0000rt{:06}\"))\n", ax, ay, bx, by, LNAMES[l0], nid, uid)); uid += 1;
                    mark_seg(&mut grid, l0, ax, ay, bx, by, 0.28, *nid);
                    mark_seg(&mut via_grid, 0, ax, ay, bx, by, 0.42, *nid);
                    k = m;
                }
            }
            let (el, lx, ly) = *path.last().unwrap();
            if (*x2 - to_wx(lx)).hypot(*y2 - to_wy(ly)) > 0.005 {
                emitted.push_str(&format!("\t(segment (start {:.4} {:.4}) (end {:.4} {:.4}) (width 0.15) (layer \"{}\") (net {}) (uuid \"00000000-0000-0000-0000-0000rt{:06}\"))\n", to_wx(lx), to_wy(ly), x2, y2, LNAMES[el], nid, uid)); uid += 1;
            }
            routed += 1;
        } else {
            println!("  FAILED: {} ({:.2},{:.2}) [{:?}] -> ({:.2},{:.2}) [{:?}] exp={}", net, x1, y1, l1_opt, x2, y2, l2_opt, expands);
            failed += 1;
        }
    }

    // Add 4 stitching vias on P5_SH (net 178) inside Q15..RS15 overlap (X=60..67, Y=44.5..49.5) where via_grid is free
    let mut p5_added = 0;
    for gy in to_gy(44.5)..=to_gy(49.5) {
        if p5_added >= 5 { break; }
        for gx in to_gx(60.0)..=to_gx(67.0) {
            if p5_added >= 5 { break; }
            let vi = gy as usize * GW + gx as usize;
            if via_grid[vi] == 0 || via_grid[vi] == 178 {
                let wx = to_wx(gx); let wy = to_wy(gy);
                emitted.push_str(&format!("\t(via (at {:.3} {:.3}) (size 0.6) (drill 0.3) (layers \"F.Cu\" \"B.Cu\") (net 178) (uuid \"00000000-0000-0000-0000-0000p5s{:05}\"))\n", wx, wy, p5_added));
                mark_disc(&mut via_grid, 0, wx, wy, 0.72, 65535);
                p5_added += 1;
            }
        }
    }
    println!("Routed {}/{} pairs (failed {}), added {} P5_SH stitching vias", routed, pairs.len(), failed, p5_added);

    let close_pos = clean_pcb.rfind(')').unwrap();
    clean_pcb.insert_str(close_pos, &format!("\n{}\n", emitted));
    fs::write(pcb_out, clean_pcb).unwrap();
    println!("Wrote {}", pcb_out);
}
