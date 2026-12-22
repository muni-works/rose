use anyhow::Result;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet};
use std::fs;
use vcad_ir::ecad::{CopperSource, Footprint, Pad, PadShape, PadType, Pcb, PcbLayer, Trace, Via, ViaType};
use vcad_ir::Vec2;

const ROUTING_LAYERS: [PcbLayer; 6] = [
    PcbLayer::FCu,
    PcbLayer::In2Cu,
    PcbLayer::In4Cu,
    PcbLayer::In5Cu,
    PcbLayer::In6Cu,
    PcbLayer::BCu,
];

fn layer_idx(l: PcbLayer) -> Option<usize> {
    ROUTING_LAYERS.iter().position(|&x| x == l)
}
fn layer_str(l: PcbLayer) -> &'static str {
    match l {
        PcbLayer::FCu => "F.Cu", PcbLayer::BCu => "B.Cu",
        PcbLayer::In1Cu => "In1.Cu", PcbLayer::In2Cu => "In2.Cu",
        PcbLayer::In3Cu => "In3.Cu", PcbLayer::In4Cu => "In4.Cu",
        PcbLayer::In5Cu => "In5.Cu", PcbLayer::In6Cu => "In6.Cu",
        _ => "F.Cu",
    }
}

fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let (abx, aby) = (b.x - a.x, b.y - a.y);
    let l2 = abx * abx + aby * aby;
    if l2 < 1e-12 { return (p.x - a.x).hypot(p.y - a.y); }
    let t = (((p.x - a.x) * abx + (p.y - a.y) * aby) / l2).clamp(0.0, 1.0);
    (p.x - (a.x + t * abx)).hypot(p.y - (a.y + t * aby))
}
fn seg_seg_dist(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> f64 {
    let cross = |o: Vec2, u: Vec2, v: Vec2| (u.x - o.x) * (v.y - o.y) - (u.y - o.y) * (v.x - o.x);
    let (c1, c2) = (cross(a, b, c), cross(a, b, d));
    let (c3, c4) = (cross(c, d, a), cross(c, d, b));
    if (c1 * c2 < 0.0) && (c3 * c4 < 0.0) { return 0.0; }
    seg_dist(a, c, d).min(seg_dist(b, c, d)).min(seg_dist(c, a, b)).min(seg_dist(d, a, b))
}
fn fp_pad_world(fp: &Footprint, pad: &Pad) -> Vec2 {
    let th = fp.rotation.to_radians();
    let (c, s) = (th.cos(), th.sin());
    Vec2::new(fp.position.x + pad.position.x * c - pad.position.y * s,
              fp.position.y + pad.position.x * s + pad.position.y * c)
}
fn pad_dist_pt(fp: &Footprint, pad: &Pad, pt: Vec2) -> f64 {
    let wp = fp_pad_world(fp, pad);
    let ang = (fp.rotation + pad.rotation).to_radians();
    let (c, s) = (ang.cos(), ang.sin());
    let dx = pt.x - wp.x;
    let dy = pt.y - wp.y;
    let lx = dx * c + dy * s;
    let ly = -dx * s + dy * c;
    let drill_r = pad.drill.as_ref().map(|d| d.diameter * 0.5).unwrap_or(0.0);
    let shape_d = match pad.shape {
        PadShape::Circle { diameter } => (lx.hypot(ly) - diameter * 0.5).max(0.0),
        PadShape::Rect { width, height }
        | PadShape::Oval { width, height }
        | PadShape::RoundRect { width, height, .. } => {
            let qx = (lx.abs() - width * 0.5).max(0.0);
            let qy = (ly.abs() - height * 0.5).max(0.0);
            qx.hypot(qy)
        }
        PadShape::Custom { ref vertices } => {
            if vertices.is_empty() { (lx.hypot(ly) - 0.5).max(0.0) }
            else {
                let mut inside = false;
                let mut min_d = f64::INFINITY;
                let n = vertices.len();
                for i in 0..n {
                    let a = vertices[i];
                    let b = vertices[(i + 1) % n];
                    if ((a.y > ly) != (b.y > ly)) && (lx < (b.x - a.x) * (ly - a.y) / (b.y - a.y + 1e-18) + a.x) {
                        inside = !inside;
                    }
                    let d = seg_dist(Vec2::new(lx, ly), a, b);
                    if d < min_d { min_d = d; }
                }
                if inside { 0.0 } else { min_d }
            }
        }
    };
    if drill_r > 0.0 { shape_d.min((lx.hypot(ly) - drill_r).max(0.0)) } else { shape_d }
}
fn pad_dist_seg(fp: &Footprint, pad: &Pad, a: Vec2, b: Vec2) -> f64 {
    let len = (b.x - a.x).hypot(b.y - a.y);
    let steps = ((len / 0.08).ceil() as usize).clamp(2, 60);
    let mut best = f64::INFINITY;
    for k in 0..=steps {
        let t = (k as f64) / (steps as f64);
        let p = Vec2::new(a.x + t * (b.x - a.x), a.y + t * (b.y - a.y));
        let d = pad_dist_pt(fp, pad, p);
        if d < best { best = d; if best <= 0.0 { return 0.0; } }
    }
    best
}

fn dsu_find(p: &mut [usize], mut i: usize) -> usize { while p[i] != i { p[i] = p[p[i]]; i = p[i]; } i }
fn dsu_union(p: &mut [usize], a: usize, b: usize) { let (ra, rb) = (dsu_find(p, a), dsu_find(p, b)); if ra != rb { p[ra] = rb; } }

// STRICT KiCad-faithful connectivity (trace centerline must touch pad copper or via/trace overlap)
fn net_islands(pcb: &Pcb, net: &str) -> Vec<Vec<(Vec2, PcbLayer, bool)>> {
    let mut pads: Vec<(&Footprint, &Pad, Vec2, PcbLayer, bool)> = Vec::new();
    for fp in &pcb.footprints {
        for p in &fp.pads {
            if p.net.as_deref() == Some(net) {
                let l = if fp.front { PcbLayer::FCu } else { PcbLayer::BCu };
                pads.push((fp, p, fp_pad_world(fp, p), l, matches!(p.pad_type, PadType::THT)));
            }
        }
    }
    if pads.len() < 2 { return vec![]; }
    let trs: Vec<&Trace> = pcb.traces.iter().filter(|t| t.net == net).collect();
    let vs: Vec<&Via> = pcb.vias.iter().filter(|v| v.net == net).collect();
    let (np, nt, nv) = (pads.len(), trs.len(), vs.len());
    let mut parent: Vec<usize> = (0..(np + nt + nv)).collect();

    for i in 0..nt {
        for j in (i + 1)..nt {
            if trs[i].layer != trs[j].layer { continue; }
            if seg_seg_dist(trs[i].start, trs[i].end, trs[j].start, trs[j].end) <= 0.002 {
                dsu_union(&mut parent, np + i, np + j);
            }
        }
    }
    for vi in 0..nv {
        let vp = vs[vi].position;
        let vr = vs[vi].diameter * 0.5 - 0.005;
        for ti in 0..nt {
            if seg_dist(vp, trs[ti].start, trs[ti].end) <= vr {
                dsu_union(&mut parent, np + nt + vi, np + ti);
            }
        }
        for vj in (vi + 1)..nv {
            if (vp.x - vs[vj].position.x).hypot(vp.y - vs[vj].position.y) <= vs[vi].diameter * 0.5 + vs[vj].diameter * 0.5 - 0.01 {
                dsu_union(&mut parent, np + nt + vi, np + nt + vj);
            }
        }
    }
    for pi in 0..np {
        let (fp, pad, _pp, pl, ptht) = pads[pi];
        for ti in 0..nt {
            if !ptht && trs[ti].layer != pl { continue; }
            // STRICT: trace centerline must be inside pad (<= 0.002 mm)
            if pad_dist_seg(fp, pad, trs[ti].start, trs[ti].end) <= 0.002 {
                dsu_union(&mut parent, pi, np + ti);
            }
        }
        for vi in 0..nv {
            if pad_dist_pt(fp, pad, vs[vi].position) <= vs[vi].diameter * 0.25 {
                dsu_union(&mut parent, pi, np + nt + vi);
            }
        }
    }
    let mut pad_roots: HashSet<usize> = HashSet::new();
    for pi in 0..np { pad_roots.insert(dsu_find(&mut parent, pi)); }
    if pad_roots.len() <= 1 { return vec![]; }

    let mut groups: BTreeMap<usize, Vec<(Vec2, PcbLayer, bool)>> = BTreeMap::new();
    for pi in 0..np {
        let r = dsu_find(&mut parent, pi);
        groups.entry(r).or_default().push((pads[pi].2, pads[pi].3, pads[pi].4));
    }
    for vi in 0..nv {
        let r = dsu_find(&mut parent, np + nt + vi);
        if pad_roots.contains(&r) {
            groups.entry(r).or_default().push((vs[vi].position, PcbLayer::FCu, true));
        }
    }
    for ti in 0..nt {
        let r = dsu_find(&mut parent, np + ti);
        if pad_roots.contains(&r) && layer_idx(trs[ti].layer).is_some() {
            let a = trs[ti].start;
            let b = trs[ti].end;
            let len = (b.x - a.x).hypot(b.y - a.y);
            let n = ((len / 0.8).ceil() as usize).clamp(1, 12);
            for k in 0..=n {
                let t = (k as f64) / (n as f64);
                groups.entry(r).or_default().push((Vec2::new(a.x + t * (b.x - a.x), a.y + t * (b.y - a.y)), trs[ti].layer, false));
            }
        }
    }
    groups.into_values().collect()
}

fn exact_seg_ok(pcb: &Pcb, a: Vec2, b: Vec2, w: f64, layer: PcbLayer, net: &str, hv_nets: &HashSet<String>) -> bool {
    let is_hv = hv_nets.contains(net);
    let hw = w * 0.5;
    for tr in &pcb.traces {
        if tr.layer != layer || tr.net == net { continue; }
        let clr = if is_hv || hv_nets.contains(&tr.net) { 0.204 } else { 0.104 };
        if seg_seg_dist(a, b, tr.start, tr.end) < hw + tr.width * 0.5 + clr { return false; }
    }
    for v in &pcb.vias {
        if v.net == net { continue; }
        let clr = if is_hv || hv_nets.contains(&v.net) { 0.204 } else { 0.104 };
        let req = (hw + v.diameter * 0.5 + clr).max(hw + v.drill * 0.5 + 0.194);
        if seg_dist(v.position, a, b) < req { return false; }
    }
    for fp in &pcb.footprints {
        for pad in &fp.pads {
            let is_npth = matches!(pad.pad_type, PadType::NPTH);
            let is_tht = matches!(pad.pad_type, PadType::THT);
            let has_cu = is_npth || is_tht || pad.layers.iter().any(|l| matches!(l, PcbLayer::FCu | PcbLayer::BCu));
            if !has_cu { continue; }
            let pnet = pad.net.as_deref().unwrap_or("");
            if !pnet.is_empty() && pnet == net { continue; }
            if !is_npth && !is_tht && ((fp.front && layer != PcbLayer::FCu) || (!fp.front && layer != PcbLayer::BCu)) { continue; }
            let clr = if is_npth { 0.198 } else if is_hv || hv_nets.contains(pnet) { 0.204 } else { 0.104 };
            if pad_dist_seg(fp, pad, a, b) < hw + clr { return false; }
        }
    }
    true
}
fn exact_via_ok(pcb: &Pcb, p: Vec2, net: &str, hv_nets: &HashSet<String>) -> bool {
    if p.x < 0.7 || p.x > 84.3 || p.y < 0.7 || p.y > 55.3 { return false; }
    if p.x > 70.0 && p.x < 73.0 && p.y > 1.9 && p.y < 3.6 { return false; }
    let is_hv = hv_nets.contains(net);
    for v in &pcb.vias {
        let same = v.net == net;
        let hole_req = v.drill * 0.5 + 0.10 + 0.258;
        let clr = if is_hv || hv_nets.contains(&v.net) { 0.204 } else { 0.104 };
        let req = if same { hole_req } else { (0.20 + v.diameter * 0.5 + clr).max(hole_req) };
        if (p.x - v.position.x).hypot(p.y - v.position.y) < req { return false; }
    }
    for tr in &pcb.traces {
        if tr.net == net { continue; }
        let clr = if is_hv || hv_nets.contains(&tr.net) { 0.204 } else { 0.104 };
        if seg_dist(p, tr.start, tr.end) < 0.20 + tr.width * 0.5 + clr { return false; }
    }
    for fp in &pcb.footprints {
        for pad in &fp.pads {
            let is_npth = matches!(pad.pad_type, PadType::NPTH);
            let is_tht = matches!(pad.pad_type, PadType::THT);
            let has_cu = is_npth || is_tht || pad.layers.iter().any(|l| matches!(l, PcbLayer::FCu | PcbLayer::BCu));
            if !has_cu { continue; }
            let pnet = pad.net.as_deref().unwrap_or("");
            if !pnet.is_empty() && pnet == net && !is_tht && !is_npth { continue; }
            let clr = if is_npth { 0.198 } else if is_hv || hv_nets.contains(pnet) { 0.204 } else { 0.104 };
            let req = if is_tht || is_npth { (0.358_f64).max(0.20 + clr) } else { (0.20 + clr).max(0.298_f64) };
            if pad_dist_pt(fp, pad, p) < req { return false; }
        }
    }
    true
}

struct GridOracle {
    nx: usize,
    ny: usize,
    x0: f64,
    y0: f64,
    step: f64,
    blocked: Vec<bool>,
    via_ok: Vec<bool>,
}
impl GridOracle {
    fn build(pcb: &Pcb, net: &str, hv_nets: &HashSet<String>, trace_w: f64, x0: f64, y0: f64, x1: f64, y1: f64, step: f64) -> Self {
        let nx = (((x1 - x0) / step).ceil() as usize).max(2) + 1;
        let ny = (((y1 - y0) / step).ceil() as usize).max(2) + 1;
        let mut blocked = vec![false; 6 * nx * ny];
        let mut via_ok = vec![true; nx * ny];
        let is_hv = hv_nets.contains(net);
        let base_clr = if is_hv { 0.210 } else { 0.110 };
        let hw = trace_w * 0.5;
        let via_r = 0.215;

        for iy in 0..ny {
            let py = y0 + (iy as f64) * step;
            for ix in 0..nx {
                let px = x0 + (ix as f64) * step;
                if px < 0.65 || px > 84.35 || py < 0.65 || py > 55.35 {
                    for li in 0..6 { blocked[li * nx * ny + iy * nx + ix] = true; }
                    via_ok[iy * nx + ix] = false;
                } else if px > 70.0 && px < 73.0 && py > 1.9 && py < 3.6 {
                    via_ok[iy * nx + ix] = false;
                }
            }
        }
        for tr in &pcb.traces {
            if tr.net == net { continue; }
            let Some(li) = layer_idx(tr.layer) else { continue; };
            let clr = if is_hv || hv_nets.contains(&tr.net) { 0.206 } else { base_clr };
            let tr_r = hw + tr.width * 0.5 + clr;
            let vr_r = via_r + tr.width * 0.5 + clr;
            let pad_b = tr_r.max(vr_r);
            let minx = tr.start.x.min(tr.end.x) - pad_b;
            let maxx = tr.start.x.max(tr.end.x) + pad_b;
            let miny = tr.start.y.min(tr.end.y) - pad_b;
            let maxy = tr.start.y.max(tr.end.y) + pad_b;
            if maxx < x0 || minx > x1 || maxy < y0 || miny > y1 { continue; }
            let ix0 = (((minx - x0) / step).floor() as isize).clamp(0, nx as isize - 1) as usize;
            let ix1 = (((maxx - x0) / step).ceil() as isize).clamp(0, nx as isize - 1) as usize;
            let iy0 = (((miny - y0) / step).floor() as isize).clamp(0, ny as isize - 1) as usize;
            let iy1 = (((maxy - y0) / step).ceil() as isize).clamp(0, ny as isize - 1) as usize;
            for iy in iy0..=iy1 {
                let py = y0 + (iy as f64) * step;
                for ix in ix0..=ix1 {
                    let px = x0 + (ix as f64) * step;
                    let d = seg_dist(Vec2::new(px, py), tr.start, tr.end);
                    if d < tr_r { blocked[li * nx * ny + iy * nx + ix] = true; }
                    if d < vr_r { via_ok[iy * nx + ix] = false; }
                }
            }
        }
        for v in &pcb.vias {
            let same = v.net == net;
            let clr = if is_hv || hv_nets.contains(&v.net) { 0.206 } else { base_clr };
            let hole_r = (v.drill * 0.5 + 0.10 + 0.258).max(0.46);
            let tr_r = if same { 0.0 } else { (hw + v.diameter * 0.5 + clr).max(hw + v.drill * 0.5 + 0.196) };
            let vr_r = if same { hole_r } else { (via_r + v.diameter * 0.5 + clr).max(hole_r) };
            let pad_b = tr_r.max(vr_r);
            if v.position.x + pad_b < x0 || v.position.x - pad_b > x1 || v.position.y + pad_b < y0 || v.position.y - pad_b > y1 { continue; }
            let ix0 = (((v.position.x - pad_b - x0) / step).floor() as isize).clamp(0, nx as isize - 1) as usize;
            let ix1 = (((v.position.x + pad_b - x0) / step).ceil() as isize).clamp(0, nx as isize - 1) as usize;
            let iy0 = (((v.position.y - pad_b - y0) / step).floor() as isize).clamp(0, ny as isize - 1) as usize;
            let iy1 = (((v.position.y + pad_b - y0) / step).ceil() as isize).clamp(0, ny as isize - 1) as usize;
            for iy in iy0..=iy1 {
                let py = y0 + (iy as f64) * step;
                for ix in ix0..=ix1 {
                    let px = x0 + (ix as f64) * step;
                    let d = (px - v.position.x).hypot(py - v.position.y);
                    if !same && d < tr_r {
                        for li in 0..6 { blocked[li * nx * ny + iy * nx + ix] = true; }
                    }
                    if d < vr_r { via_ok[iy * nx + ix] = false; }
                }
            }
        }
        for fp in &pcb.footprints {
            if fp.position.x + 14.0 < x0 || fp.position.x - 14.0 > x1 || fp.position.y + 14.0 < y0 || fp.position.y - 14.0 > y1 { continue; }
            for pad in &fp.pads {
                let is_npth = matches!(pad.pad_type, PadType::NPTH);
                let is_tht = matches!(pad.pad_type, PadType::THT);
                let has_cu = is_npth || is_tht || pad.layers.iter().any(|l| matches!(l, PcbLayer::FCu | PcbLayer::BCu));
                if !has_cu { continue; }
                let pnet = pad.net.as_deref().unwrap_or("");
                let same = !pnet.is_empty() && pnet == net;
                let clr = if is_npth { 0.198 } else if is_hv || hv_nets.contains(pnet) { 0.206 } else { base_clr };
                let wp = fp_pad_world(fp, pad);
                let rough = match pad.shape {
                    PadShape::Circle { diameter } => diameter * 0.5,
                    PadShape::Rect { width, height } | PadShape::Oval { width, height } | PadShape::RoundRect { width, height, .. } => width.hypot(height) * 0.5,
                    PadShape::Custom { .. } => 3.5,
                }.max(pad.drill.as_ref().map(|d| d.diameter * 0.5).unwrap_or(0.0));
                let tr_clr = hw + clr;
                let vr_clr = if same && !is_tht && !is_npth { 0.0_f64 }
                    else if is_tht || is_npth { (0.358_f64).max(via_r + clr) }
                    else { (via_r + clr).max(0.298_f64) };
                let bound = rough + tr_clr.max(vr_clr) + 0.05;
                if wp.x + bound < x0 || wp.x - bound > x1 || wp.y + bound < y0 || wp.y - bound > y1 { continue; }
                let ix0 = (((wp.x - bound - x0) / step).floor() as isize).clamp(0, nx as isize - 1) as usize;
                let ix1 = (((wp.x + bound - x0) / step).ceil() as isize).clamp(0, nx as isize - 1) as usize;
                let iy0 = (((wp.y - bound - y0) / step).floor() as isize).clamp(0, ny as isize - 1) as usize;
                let iy1 = (((wp.y + bound - y0) / step).ceil() as isize).clamp(0, ny as isize - 1) as usize;
                let smd_li = if fp.front { 0 } else { 5 };
                for iy in iy0..=iy1 {
                    let py = y0 + (iy as f64) * step;
                    for ix in ix0..=ix1 {
                        let px = x0 + (ix as f64) * step;
                        let d = pad_dist_pt(fp, pad, Vec2::new(px, py));
                        if !same && d < tr_clr {
                            if is_tht || is_npth {
                                for li in 0..6 { blocked[li * nx * ny + iy * nx + ix] = true; }
                            } else {
                                blocked[smd_li * nx * ny + iy * nx + ix] = true;
                            }
                        }
                        if vr_clr > 0.0 && d < vr_clr { via_ok[iy * nx + ix] = false; }
                    }
                }
            }
        }
        Self { nx, ny, x0, y0, step, blocked, via_ok }
    }
    fn world(&self, ix: usize, iy: usize) -> Vec2 {
        Vec2::new(self.x0 + (ix as f64) * self.step, self.y0 + (iy as f64) * self.step)
    }
    fn snap(&self, p: Vec2) -> (usize, usize) {
        let ix = (((p.x - self.x0) / self.step).round() as isize).clamp(0, self.nx as isize - 1) as usize;
        let iy = (((p.y - self.y0) / self.step).round() as isize).clamp(0, self.ny as isize - 1) as usize;
        (ix, iy)
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct Node { f: u32, g: u32, idx: usize }
impl Ord for Node { fn cmp(&self, o: &Self) -> Ordering { o.f.cmp(&self.f).then_with(|| o.g.cmp(&self.g)) } }
impl PartialOrd for Node { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }

// Escape stub: 1 or 2 exact segments (straight or L-bend) from an exact anchor into a free grid cell!
type Stub = Vec<(Vec2, Vec2, PcbLayer)>;

fn astar_bridge(
    pcb: &Pcb, net: &str, hv_nets: &HashSet<String>,
    src_pts: &[(Vec2, PcbLayer, bool)], dst_pts: &[(Vec2, PcbLayer, bool)],
    trace_w: f64, step: f64, margin: f64,
) -> Option<(Vec<Trace>, Vec<Via>)> {
    // 1. Direct straight-line or 1-via check!
    for &(sa, sl, stht) in src_pts {
        for &(db, dl, dtht) in dst_pts {
            let d = (sa.x - db.x).hypot(sa.y - db.y);
            if d < 3.5 {
                let cand_l = if sl == dl { Some(sl) } else if stht { Some(dl) } else if dtht { Some(sl) } else { None };
                if let Some(l) = cand_l {
                    if layer_idx(l).is_some() && exact_seg_ok(pcb, sa, db, trace_w, l, net, hv_nets) {
                        return Some((vec![Trace { start: sa, end: db, width: trace_w, layer: l, net: net.into(), source: Some(CopperSource::Autoroute) }], vec![]));
                    }
                    // Also try 2-segment L-bend on same layer!
                    for mid in [Vec2::new(sa.x, db.y), Vec2::new(db.x, sa.y)] {
                        if exact_seg_ok(pcb, sa, mid, trace_w, l, net, hv_nets) && exact_seg_ok(pcb, mid, db, trace_w, l, net, hv_nets) {
                            return Some((vec![
                                Trace { start: sa, end: mid, width: trace_w, layer: l, net: net.into(), source: Some(CopperSource::Autoroute) },
                                Trace { start: mid, end: db, width: trace_w, layer: l, net: net.into(), source: Some(CopperSource::Autoroute) },
                            ], vec![]));
                        }
                    }
                }
                // Try direct via drop at midpoint or nearby!
                if sl != dl && !stht && !dtht && layer_idx(sl).is_some() && layer_idx(dl).is_some() && d < 2.0 {
                    let mid = Vec2::new((sa.x + db.x) * 0.5, (sa.y + db.y) * 0.5);
                    for &(dx, dy) in &[(0.0,0.0),(0.3,0.0),(-0.3,0.0),(0.0,0.3),(0.0,-0.3),(0.5,0.5),(-0.5,0.5),(0.5,-0.5),(-0.5,-0.5)] {
                        let vp = Vec2::new(mid.x + dx, mid.y + dy);
                        if exact_via_ok(pcb, vp, net, hv_nets)
                            && exact_seg_ok(pcb, sa, vp, trace_w, sl, net, hv_nets)
                            && exact_seg_ok(pcb, vp, db, trace_w, dl, net, hv_nets)
                        {
                            return Some((vec![
                                Trace { start: sa, end: vp, width: trace_w, layer: sl, net: net.into(), source: Some(CopperSource::Autoroute) },
                                Trace { start: vp, end: db, width: trace_w, layer: dl, net: net.into(), source: Some(CopperSource::Autoroute) },
                            ], vec![Via { position: vp, diameter: 0.40, drill: 0.20, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: net.into(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) }]));
                        }
                    }
                }
            }
        }
    }

    // Bounding box covering closest points + generous margin (and cap total area so grid stays fast)
    let mut best_pair = (src_pts[0].0, dst_pts[0].0, f64::INFINITY);
    for &(a, _, _) in src_pts {
        for &(b, _, _) in dst_pts {
            let d = (a.x - b.x).hypot(a.y - b.y);
            if d < best_pair.2 { best_pair = (a, b, d); }
        }
    }
    let x0 = (best_pair.0.x.min(best_pair.1.x) - margin).max(0.5);
    let x1 = (best_pair.0.x.max(best_pair.1.x) + margin).min(84.5);
    let y0 = (best_pair.0.y.min(best_pair.1.y) - margin).max(0.5);
    let y1 = (best_pair.0.y.max(best_pair.1.y) + margin).min(55.5);

    let g = GridOracle::build(pcb, net, hv_nets, trace_w, x0, y0, x1, y1, step);
    let n_total = 6 * g.nx * g.ny;
    let plane = g.nx * g.ny;
    let mut dist = vec![u32::MAX; n_total];
    let mut prev = vec![usize::MAX; n_total];
    let mut is_goal = vec![false; n_total];
    let mut goal_stub: HashMap<usize, Stub> = HashMap::new();
    let mut src_stub: HashMap<usize, Stub> = HashMap::new();
    let mut goals_xy: Vec<(usize, usize)> = Vec::new();

    // Rich anchor seeding: direct snap, local neighborhood, AND axial 4-direction straight escapes (up to 1.8 mm)
    // so 0.50mm-pitch QFN/TSSOP pads escape straight out between neighboring pads!
    let seed_anchor = |pt: Vec2, lay: PcbLayer, tht: bool| -> Vec<(usize, Stub)> {
        let mut out = Vec::new();
        if pt.x < x0 - 0.5 || pt.x > x1 + 0.5 || pt.y < y0 - 0.5 || pt.y > y1 + 0.5 { return out; }
        let (sx, sy) = g.snap(pt);
        let layers: Vec<usize> = if tht { (0..6).collect() } else { layer_idx(lay).into_iter().collect() };
        for li in layers {
            let l = ROUTING_LAYERS[li];
            let wp0 = g.world(sx, sy);
            let c0 = li * plane + sy * g.nx + sx;
            if exact_seg_ok(pcb, pt, wp0, trace_w, l, net, hv_nets) {
                let st = if (pt.x - wp0.x).hypot(pt.y - wp0.y) > 0.003 { vec![(pt, wp0, l)] } else { vec![] };
                out.push((c0, st));
            }
            // Local 1-segment probes
            for dy in -5_isize..=5 {
                for dx in -5_isize..=5 {
                    if dx == 0 && dy == 0 { continue; }
                    let nx_i = sx as isize + dx; let ny_i = sy as isize + dy;
                    if nx_i < 0 || ny_i < 0 || nx_i >= g.nx as isize || ny_i >= g.ny as isize { continue; }
                    let idx = li * plane + (ny_i as usize) * g.nx + (nx_i as usize);
                    if !g.blocked[idx] {
                        let wp = g.world(nx_i as usize, ny_i as usize);
                        if (wp.x - pt.x).hypot(wp.y - pt.y) <= 0.70 && exact_seg_ok(pcb, pt, wp, trace_w, l, net, hv_nets) {
                            out.push((idx, vec![(pt, wp, l)]));
                        }
                    }
                }
            }
            // Axial 4-direction straight escapes + L-bend onto nearest free grid cell (for fine-pitch pads!)
            for &(ax, ay) in &[(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                for &r in &[0.35, 0.65, 1.0, 1.4, 1.8] {
                    let mid = Vec2::new(pt.x + ax * r, pt.y + ay * r);
                    if mid.x < x0 || mid.x > x1 || mid.y < y0 || mid.y > y1 { continue; }
                    if !exact_seg_ok(pcb, pt, mid, trace_w, l, net, hv_nets) { break; }
                    let (mx, my) = g.snap(mid);
                    for dy in -2_isize..=2 {
                        for dx in -2_isize..=2 {
                            let nx_i = mx as isize + dx; let ny_i = my as isize + dy;
                            if nx_i < 0 || ny_i < 0 || nx_i >= g.nx as isize || ny_i >= g.ny as isize { continue; }
                            let idx = li * plane + (ny_i as usize) * g.nx + (nx_i as usize);
                            if !g.blocked[idx] {
                                let wp = g.world(nx_i as usize, ny_i as usize);
                                if exact_seg_ok(pcb, mid, wp, trace_w, l, net, hv_nets) {
                                    out.push((idx, vec![(pt, mid, l), (mid, wp, l)]));
                                }
                            }
                        }
                    }
                }
            }
        }
        out
    };

    for &(dp, dl, dtht) in dst_pts {
        for (idx, st) in seed_anchor(dp, dl, dtht) {
            if !is_goal[idx] {
                is_goal[idx] = true;
                // Reverse stub so it goes from grid cell -> exact goal point
                let rev: Stub = st.into_iter().rev().map(|(a, b, l)| (b, a, l)).collect();
                goal_stub.insert(idx, rev);
                let rem = idx % plane;
                goals_xy.push((rem % g.nx, rem / g.nx));
            }
        }
    }
    let mut heap = BinaryHeap::new();
    let mut n_src = 0usize;
    for &(sp, sl, stht) in src_pts {
        for (idx, st) in seed_anchor(sp, sl, stht) {
            if dist[idx] > 0 {
                dist[idx] = 0;
                src_stub.insert(idx, st);
                n_src += 1;
            }
        }
    }
    if n_src == 0 || goals_xy.is_empty() {
        eprintln!("    [seed empty {}]: n_src={} n_dst={} best_gap={:.2}mm", net, n_src, goals_xy.len(), best_pair.2);
        return None;
    }
    goals_xy.sort_unstable(); goals_xy.dedup();
    let h_fn = |ix: usize, iy: usize| -> u32 {
        let mut best = u32::MAX;
        for &(gx, gy) in goals_xy.iter().step_by((goals_xy.len() / 16).max(1)) {
            let dx = ix.abs_diff(gx) as u32;
            let dy = iy.abs_diff(gy) as u32;
            let d = dx.min(dy) * 14 + (dx.max(dy) - dx.min(dy)) * 10;
            if d < best { best = d; }
        }
        best
    };
    for &idx in src_stub.keys() {
        let rem = idx % plane;
        heap.push(Node { f: h_fn(rem % g.nx, rem / g.nx), g: 0, idx });
    }

    let dirs: [(isize, isize, u32); 8] = [
        (1,0,10), (-1,0,10), (0,1,10), (0,-1,10),
        (1,1,14), (1,-1,14), (-1,1,14), (-1,-1,14),
    ];
    let via_cost = 60u32;
    let mut hit: Option<usize> = None;
    let mut popped = 0usize;

    while let Some(Node { g: cg, idx, .. }) = heap.pop() {
        if cg > dist[idx] { continue; }
        if is_goal[idx] { hit = Some(idx); break; }
        popped += 1;
        if popped > 2_000_000 { break; }

        let li = idx / plane;
        let rem = idx % plane;
        let ix = rem % g.nx;
        let iy = rem / g.nx;

        for &(dx, dy, cost) in &dirs {
            let nx_i = ix as isize + dx; let ny_i = iy as isize + dy;
            if nx_i < 0 || ny_i < 0 || nx_i >= g.nx as isize || ny_i >= g.ny as isize { continue; }
            let nidx = li * plane + (ny_i as usize) * g.nx + (nx_i as usize);
            if g.blocked[nidx] && !is_goal[nidx] { continue; }
            let ng = cg + cost + if li == 2 { 2 } else { 0 };
            if ng < dist[nidx] {
                dist[nidx] = ng;
                prev[nidx] = idx;
                heap.push(Node { f: ng + h_fn(nx_i as usize, ny_i as usize), g: ng, idx: nidx });
            }
        }
        if g.via_ok[rem] && exact_via_ok(pcb, g.world(ix, iy), net, hv_nets) {
            for nli in 0..6 {
                if nli == li { continue; }
                let nidx = nli * plane + rem;
                if g.blocked[nidx] && !is_goal[nidx] { continue; }
                let ng = cg + via_cost;
                if ng < dist[nidx] {
                    dist[nidx] = ng;
                    prev[nidx] = idx;
                    heap.push(Node { f: ng + h_fn(ix, iy), g: ng, idx: nidx });
                }
            }
        }
    }

    let Some(goal_idx) = hit else {
        eprintln!("    [no path {}]: popped={} n_src={} n_dst={}", net, popped, n_src, goals_xy.len());
        return None;
    };

    let mut path = Vec::new();
    let mut cur = goal_idx;
    while cur != usize::MAX { path.push(cur); cur = prev[cur]; }
    path.reverse();

    let mut traces: Vec<Trace> = Vec::new();
    let mut vias: Vec<Via> = Vec::new();

    for &(a, b, l) in &src_stub[&path[0]] {
        if (a.x - b.x).hypot(a.y - b.y) > 0.002 {
            traces.push(Trace { start: a, end: b, width: trace_w, layer: l, net: net.into(), source: Some(CopperSource::Autoroute) });
        }
    }
    let mut seg_start_idx = 0usize;
    let mut prev_dir: Option<(isize, isize)> = None;
    for k in 1..path.len() {
        let a = path[k - 1]; let b = path[k];
        let (la, ra) = (a / plane, a % plane);
        let (lb, rb) = (b / plane, b % plane);
        let (xa, ya) = (ra % g.nx, ra / g.nx);
        let (xb, yb) = (rb % g.nx, rb / g.nx);
        if la != lb {
            if k - 1 > seg_start_idx {
                let rs = path[seg_start_idx] % plane;
                traces.push(Trace { start: g.world(rs % g.nx, rs / g.nx), end: g.world(xa, ya), width: trace_w, layer: ROUTING_LAYERS[la], net: net.into(), source: Some(CopperSource::Autoroute) });
            }
            let vp = g.world(xa, ya);
            if !exact_via_ok(pcb, vp, net, hv_nets) { eprintln!("    [via drc fail {}]", net); return None; }
            vias.push(Via { position: vp, diameter: 0.40, drill: 0.20, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: net.into(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
            seg_start_idx = k; prev_dir = None;
        } else {
            let dir = (xb as isize - xa as isize, yb as isize - ya as isize);
            if let Some(pd) = prev_dir {
                if pd != dir {
                    let rs = path[seg_start_idx] % plane;
                    traces.push(Trace { start: g.world(rs % g.nx, rs / g.nx), end: g.world(xa, ya), width: trace_w, layer: ROUTING_LAYERS[la], net: net.into(), source: Some(CopperSource::Autoroute) });
                    seg_start_idx = k - 1;
                }
            }
            prev_dir = Some(dir);
        }
    }
    if path.len() - 1 > seg_start_idx {
        let s_i = path[seg_start_idx]; let e_i = *path.last().unwrap();
        let (ls, rs, re) = (s_i / plane, s_i % plane, e_i % plane);
        traces.push(Trace { start: g.world(rs % g.nx, rs / g.nx), end: g.world(re % g.nx, re / g.nx), width: trace_w, layer: ROUTING_LAYERS[ls], net: net.into(), source: Some(CopperSource::Autoroute) });
    }
    for &(a, b, l) in &goal_stub[path.last().unwrap()] {
        if (a.x - b.x).hypot(a.y - b.y) > 0.002 {
            traces.push(Trace { start: a, end: b, width: trace_w, layer: l, net: net.into(), source: Some(CopperSource::Autoroute) });
        }
    }

    for t in &traces {
        if !exact_seg_ok(pcb, t.start, t.end, t.width, t.layer, net, hv_nets) {
            eprintln!("    [seg drc fail {} on {:?} ({:.2},{:.2})->({:.2},{:.2})]", net, t.layer, t.start.x, t.start.y, t.end.x, t.end.y);
            return None;
        }
    }
    Some((traces, vias))
}

#[derive(Debug, Clone)]
struct Span { start: usize, end: usize, head: String }
fn list_children(s: &str, start: usize, end: usize) -> Result<Vec<Span>> {
    let b = s.as_bytes();
    let mut i = start;
    while i < end && b[i] != b'(' { i += 1; }
    if i >= end { return Ok(vec![]); }
    i += 1;
    while i < end && b[i].is_ascii_whitespace() { i += 1; }
    while i < end && !b[i].is_ascii_whitespace() && b[i] != b'(' && b[i] != b')' { i += 1; }
    let mut out = Vec::new();
    while i < end {
        while i < end && b[i].is_ascii_whitespace() { i += 1; }
        if i >= end || b[i] == b')' { break; }
        if b[i] == b'(' {
            let cs = i; let mut depth = 0i32; let mut in_q = false; let mut esc = false;
            while i < end {
                let c = b[i];
                if in_q { if esc { esc = false; } else if c == b'\\' { esc = true; } else if c == b'"' { in_q = false; } }
                else if c == b'"' { in_q = true; }
                else if c == b'(' { depth += 1; }
                else if c == b')' { depth -= 1; if depth == 0 { i += 1; break; } }
                i += 1;
            }
            let ce = i;
            let mut j = cs + 1;
            while j < ce && b[j].is_ascii_whitespace() { j += 1; }
            let hs = j;
            while j < ce && !b[j].is_ascii_whitespace() && b[j] != b'(' && b[j] != b')' { j += 1; }
            out.push(Span { start: cs, end: ce, head: s[hs..j].to_string() });
        } else if b[i] == b'"' {
            i += 1; let mut esc = false;
            while i < end { let c = b[i]; i += 1; if esc { esc = false; } else if c == b'\\' { esc = true; } else if c == b'"' { break; } }
        } else {
            while i < end && !b[i].is_ascii_whitespace() && b[i] != b')' && b[i] != b'(' { i += 1; }
        }
    }
    Ok(out)
}
fn parse_first_quoted(s: &str) -> Option<String> {
    let a = s.find('"')? + 1; let b = s[a..].find('"')? + a; Some(s[a..b].to_string())
}

fn emit_nopour(pcb: &Pcb, out_path: &str) -> Result<()> {
    let base_kicad = fs::read_to_string("/tmp/nerv_conn_nopour.kicad_pcb")?;
    let top_spans = list_children(&base_kicad, 0, base_kicad.len())?;
    let mut net_id_map: BTreeMap<String, u32> = BTreeMap::new();
    let mut out = String::with_capacity(base_kicad.len() + 200_000);
    out.push_str("(kicad_pcb\n");
    for sp in &top_spans {
        let block = &base_kicad[sp.start..sp.end];
        match sp.head.as_str() {
            "segment" | "via" | "arc" => {}
            "net" => {
                let inner = &block[1..block.len() - 1];
                let mut parts = inner.splitn(3, char::is_whitespace);
                let _ = parts.next();
                if let (Some(id_s), Some(rest)) = (parts.next(), parts.next()) {
                    if let Ok(id) = id_s.parse::<u32>() {
                        if let Some(name) = parse_first_quoted(rest) { net_id_map.insert(name, id); }
                    }
                }
                out.push('\t'); out.push_str(block); out.push('\n');
            }
            _ => { out.push('\t'); out.push_str(block); out.push('\n'); }
        }
    }
    for (ti, t) in pcb.traces.iter().enumerate() {
        let nid = *net_id_map.get(&t.net).unwrap_or(&0);
        out.push_str(&format!(
            "\t(segment (start {:.4} {:.4}) (end {:.4} {:.4}) (width {:.4}) (layer \"{}\") (net {}) (uuid \"f0000000-0000-4000-8000-{:012x}\"))\n",
            t.start.x, t.start.y, t.end.x, t.end.y, t.width, layer_str(t.layer), nid, ti + 1
        ));
    }
    for (vi, v) in pcb.vias.iter().enumerate() {
        let nid = *net_id_map.get(&v.net).unwrap_or(&0);
        out.push_str(&format!(
            "\t(via (at {:.4} {:.4}) (size {:.4}) (drill {:.4}) (layers \"F.Cu\" \"B.Cu\") (net {}) (uuid \"f1000000-0000-4000-8000-{:012x}\"))\n",
            v.position.x, v.position.y, v.diameter, v.drill, nid, vi + 1
        ));
    }
    out.push_str(")\n");
    fs::write(out_path, &out)?;
    eprintln!("Wrote {} ({} bytes)", out_path, out.len());
    Ok(())
}

// Remove any trace/via connected components that contain NO pad of that net (prevents KiCad orphan-stub DRC)!
fn prune_padless_islands(pcb: &mut Pcb, plane_nets: &HashSet<&str>) {
    let all_nets: HashSet<String> = pcb.traces.iter().map(|t| t.net.clone())
        .chain(pcb.vias.iter().map(|v| v.net.clone()))
        .filter(|n| !n.is_empty() && !plane_nets.contains(n.as_str()))
        .collect();
    let mut drop_t: HashSet<usize> = HashSet::new();
    let mut drop_v: HashSet<usize> = HashSet::new();

    for net in all_nets {
        let mut pads: Vec<(&Footprint, &Pad, PcbLayer, bool)> = Vec::new();
        for fp in &pcb.footprints {
            for p in &fp.pads {
                if p.net.as_deref() == Some(net.as_str()) {
                    let l = if fp.front { PcbLayer::FCu } else { PcbLayer::BCu };
                    pads.push((fp, p, l, matches!(p.pad_type, PadType::THT)));
                }
            }
        }
        let t_idx: Vec<usize> = pcb.traces.iter().enumerate().filter(|(_, t)| t.net == net).map(|(i, _)| i).collect();
        let v_idx: Vec<usize> = pcb.vias.iter().enumerate().filter(|(_, v)| v.net == net).map(|(i, _)| i).collect();
        let (np, nt, nv) = (pads.len(), t_idx.len(), v_idx.len());
        if nt == 0 && nv == 0 { continue; }
        let mut parent: Vec<usize> = (0..(np + nt + nv)).collect();
        for i in 0..nt {
            let ti = &pcb.traces[t_idx[i]];
            for j in (i + 1)..nt {
                let tj = &pcb.traces[t_idx[j]];
                if ti.layer == tj.layer && seg_seg_dist(ti.start, ti.end, tj.start, tj.end) <= 0.015 {
                    dsu_union(&mut parent, np + i, np + j);
                }
            }
        }
        for vi in 0..nv {
            let vp = pcb.vias[v_idx[vi]].position;
            let vr = pcb.vias[v_idx[vi]].diameter * 0.5 + 0.01;
            for i in 0..nt {
                let ti = &pcb.traces[t_idx[i]];
                if seg_dist(vp, ti.start, ti.end) <= vr { dsu_union(&mut parent, np + nt + vi, np + i); }
            }
        }
        for pi in 0..np {
            let (fp, pad, pl, ptht) = pads[pi];
            for i in 0..nt {
                let ti = &pcb.traces[t_idx[i]];
                if !ptht && ti.layer != pl { continue; }
                if pad_dist_seg(fp, pad, ti.start, ti.end) <= ti.width * 0.5 + 0.01 { dsu_union(&mut parent, pi, np + i); }
            }
            for vi in 0..nv {
                if pad_dist_pt(fp, pad, pcb.vias[v_idx[vi]].position) <= pcb.vias[v_idx[vi]].diameter * 0.5 + 0.01 {
                    dsu_union(&mut parent, pi, np + nt + vi);
                }
            }
        }
        let mut pad_roots: HashSet<usize> = HashSet::new();
        for pi in 0..np { pad_roots.insert(dsu_find(&mut parent, pi)); }
        for i in 0..nt {
            if !pad_roots.contains(&dsu_find(&mut parent, np + i)) { drop_t.insert(t_idx[i]); }
        }
        for vi in 0..nv {
            if !pad_roots.contains(&dsu_find(&mut parent, np + nt + vi)) { drop_v.insert(v_idx[vi]); }
        }
    }
    if !drop_t.is_empty() || !drop_v.is_empty() {
        eprintln!("Pruned {} orphan traces and {} orphan vias", drop_t.len(), drop_v.len());
        let mut ti = 0usize;
        pcb.traces.retain(|_| { let keep = !drop_t.contains(&ti); ti += 1; keep });
        let mut vi = 0usize;
        pcb.vias.retain(|_| { let keep = !drop_v.contains(&vi); vi += 1; keep });
    }
}

fn main() -> Result<()> {
    let mut pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_a2_finished6.pcb.json")?)?;
    let plane_nets: HashSet<&str> = ["GND", "VBUS48", "+3V3", "+5V", "VIN_RAW", "VIN_F", "VIN", "VIN_S", "P1_OUT", "P2_OUT", "P3_OUT", "P4_OUT", "P5_OUT"].into_iter().collect();
    let hv_nets: HashSet<String> = pcb.rules.net_class_assignments.get("HV").cloned().unwrap_or_default().into_iter().collect();

    // 1. Remove the redundant legacy +3V3 B.Cu loop caging FB4.2 (R506.1 & other end are stitched to In4.Cu +3V3 plane!)
    let before_3v3 = pcb.traces.len();
    pcb.traces.retain(|t| {
        if t.net == "+3V3" && t.layer == PcbLayer::BCu {
            let mx = (t.start.x + t.end.x) * 0.5;
            let my = (t.start.y + t.end.y) * 0.5;
            if mx > 61.1 && mx < 64.9 && my > 11.7 && my < 13.7 {
                return false;
            }
        }
        true
    });
    eprintln!("Removed {} redundant +3V3 B.Cu cage segments around FB4.2", before_3v3 - pcb.traces.len());

    let mut all_sig_nets: Vec<String> = pcb.footprints.iter()
        .flat_map(|f| f.pads.iter().filter_map(|p| p.net.clone()))
        .filter(|n| !n.is_empty() && !plane_nets.contains(n.as_str()))
        .collect::<HashSet<_>>().into_iter().collect();
    all_sig_nets.sort();

    // 2. Wide-margin strict A* (margin=18.0mm, step=0.08 then 0.06) — closes PHY_VDDIO and PHY_RST!
    for &(step, margin) in &[(0.08_f64, 18.0_f64), (0.06_f64, 14.0_f64)] {
        for net in &all_sig_nets {
            loop {
                let islands = net_islands(&pcb, net);
                if islands.len() <= 1 { break; }
                let mut best = (0usize, 1usize, f64::INFINITY);
                for i in 0..islands.len() {
                    for j in (i + 1)..islands.len() {
                        for &(a, _, _) in &islands[i] {
                            for &(b, _, _) in &islands[j] {
                                let d = (a.x - b.x).hypot(a.y - b.y);
                                if d < best.2 { best = (i, j, d); }
                            }
                        }
                    }
                }
                if let Some((trs, vs)) = astar_bridge(&pcb, net, &hv_nets, &islands[best.0], &islands[best.1], 0.10, step, margin) {
                    eprintln!("  WIDE STRICT CLOSED {} (gap {:.2}mm, step={:.2}): +{}t/+{}v", net, best.2, step, trs.len(), vs.len());
                    pcb.traces.extend(trs);
                    pcb.vias.extend(vs);
                } else { break; }
            }
        }
    }

    // 3. Explicit multi-victim rip-up-and-reroute for P3_SRC / PHY_RST / PHY_VDDIO (wider 8-candidate pairs + triples!)
    let mut todo: Vec<String> = all_sig_nets.iter().filter(|n| net_islands(&pcb, n).len() > 1).cloned().collect();
    eprintln!("Remaining after wide strict: {:?}", todo);
    for net in todo.drain(..) {
        let islands = net_islands(&pcb, &net);
        if islands.len() <= 1 { continue; }
        let mut best = (0usize, 1usize, f64::INFINITY, islands[0][0].0, islands[1][0].0);
        for i in 0..islands.len() {
            for j in (i + 1)..islands.len() {
                for &(a, _, _) in &islands[i] {
                    for &(b, _, _) in &islands[j] {
                        let d = (a.x - b.x).hypot(a.y - b.y);
                        if d < best.2 { best = (i, j, d, a, b); }
                    }
                }
            }
        }
        let mut sets: Vec<Vec<String>> = Vec::new();
        if net == "P3_SRC" {
            sets.push(vec!["P3_PD".into(), "P3_PU".into()]);
            sets.push(vec!["P3_BST".into(), "P3_PD".into(), "P3_PU".into()]);
            sets.push(vec!["P3_BST".into(), "HS_INP_G".into()]);
            sets.push(vec!["P3_BST".into(), "P3_PD".into(), "HS_INP_G".into()]);
            sets.push(vec!["P3_PD".into(), "P3_PU".into(), "P3_FLTT".into()]);
            sets.push(vec!["P3_BST".into(), "P3_PD".into(), "P3_PU".into(), "P3_FLTT".into()]);
        } else if net == "PHY_RST" {
            sets.push(vec!["PHY_INT".into()]);
            sets.push(vec!["PHY_XO".into()]);
            sets.push(vec!["PHY_INT".into(), "PHY_XO".into()]);
            sets.push(vec!["HS_EN".into()]);
            sets.push(vec!["HS_IWRN".into()]);
            sets.push(vec!["HS_EN".into(), "HS_IWRN".into()]);
            sets.push(vec!["PHY_XO".into(), "HS_EN".into()]);
        } else if net == "PHY_VDDIO" {
            sets.push(vec!["PHY_XIR".into()]);
            sets.push(vec!["PHY_XIR".into(), "PHY_XI".into()]);
            sets.push(vec!["ETH_CRSDV".into()]);
            sets.push(vec!["PHY_XIR".into(), "ETH_CRSDV".into()]);
        }
        for vset in sets {
            let mut trial = pcb.clone();
            let vhash: HashSet<&str> = vset.iter().map(|s| s.as_str()).collect();
            let rad = 5.0;
            trial.traces.retain(|tr| {
                if !vhash.contains(tr.net.as_str()) { return true; }
                seg_dist(best.3, tr.start, tr.end).min(seg_dist(best.4, tr.start, tr.end)).min(seg_seg_dist(best.3, best.4, tr.start, tr.end)) > rad
            });
            trial.vias.retain(|v| {
                if !vhash.contains(v.net.as_str()) { return true; }
                (v.position.x - best.3.x).hypot(v.position.y - best.3.y)
                    .min((v.position.x - best.4.x).hypot(v.position.y - best.4.y))
                    .min(seg_dist(v.position, best.3, best.4)) > rad
            });
            let mut ok = true;
            loop {
                let isl = net_islands(&trial, &net);
                if isl.len() <= 1 { break; }
                let mut bp = (0usize, 1usize, f64::INFINITY);
                for i in 0..isl.len() {
                    for j in (i + 1)..isl.len() {
                        for &(a, _, _) in &isl[i] {
                            for &(b, _, _) in &isl[j] {
                                let d = (a.x - b.x).hypot(a.y - b.y);
                                if d < bp.2 { bp = (i, j, d); }
                            }
                        }
                    }
                }
                if let Some((trs, vs)) = astar_bridge(&trial, &net, &hv_nets, &isl[bp.0], &isl[bp.1], 0.10, 0.08, 12.0) {
                    trial.traces.extend(trs);
                    trial.vias.extend(vs);
                } else { ok = false; break; }
            }
            if !ok { eprintln!("  set {:?} could not route {}", vset, net); continue; }
            for vn in &vset {
                let mut tries = 0;
                while tries < 6 {
                    let isl = net_islands(&trial, vn);
                    if isl.len() <= 1 { break; }
                    let mut bp = (0usize, 1usize, f64::INFINITY);
                    for i in 0..isl.len() {
                        for j in (i + 1)..isl.len() {
                            for &(a, _, _) in &isl[i] {
                                for &(b, _, _) in &isl[j] {
                                    let d = (a.x - b.x).hypot(a.y - b.y);
                                    if d < bp.2 { bp = (i, j, d); }
                                }
                            }
                        }
                    }
                    if let Some((trs, vs)) = astar_bridge(&trial, vn, &hv_nets, &isl[bp.0], &isl[bp.1], 0.10, 0.08, 12.0) {
                        trial.traces.extend(trs);
                        trial.vias.extend(vs);
                        tries += 1;
                    } else { ok = false; break; }
                }
                if net_islands(&trial, vn).len() > 1 { eprintln!("  set {:?} routed {} but victim {} stayed open", vset, net, vn); ok = false; break; }
            }
            if ok {
                eprintln!("  SOLVED {} with {:?}!", net, vset);
                pcb = trial;
                break;
            }
        }
    }

    // 4. Prune padless orphan stubs (P5_CANH, Y4_OSC1, etc.)!
    prune_padless_islands(&mut pcb, &plane_nets);

    fs::write("/tmp/nerv_a2_zero.pcb.json", serde_json::to_string(&pcb)?)?;
    emit_nopour(&pcb, "/tmp/nerv_finished_nopour.kicad_pcb")?;
    Ok(())
}
