use anyhow::{anyhow, Result};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fs;
use vcad_ecad_pcb::copper_pour::fill_zones;
use vcad_ir::ecad::{
    CopperSource, Footprint, Pad, PadShape, PadType, Pcb, PcbLayer, ThermalReliefStyle, Trace, Via,
    ViaType, Zone, ZoneFillType,
};
use vcad_ir::Vec2;

fn layer_str(l: PcbLayer) -> &'static str {
    match l {
        PcbLayer::FCu => "F.Cu", PcbLayer::BCu => "B.Cu",
        PcbLayer::In1Cu => "In1.Cu", PcbLayer::In2Cu => "In2.Cu",
        PcbLayer::In3Cu => "In3.Cu", PcbLayer::In4Cu => "In4.Cu",
        PcbLayer::In5Cu => "In5.Cu", PcbLayer::In6Cu => "In6.Cu",
        _ => "F.Cu",
    }
}
fn str_layer(s: &str) -> Option<PcbLayer> {
    match s {
        "F.Cu" => Some(PcbLayer::FCu), "B.Cu" => Some(PcbLayer::BCu),
        "In1.Cu" => Some(PcbLayer::In1Cu), "In2.Cu" => Some(PcbLayer::In2Cu),
        "In3.Cu" => Some(PcbLayer::In3Cu), "In4.Cu" => Some(PcbLayer::In4Cu),
        "In5.Cu" => Some(PcbLayer::In5Cu), "In6.Cu" => Some(PcbLayer::In6Cu),
        _ => None,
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
    Vec2::new(
        fp.position.x + pad.position.x * c - pad.position.y * s,
        fp.position.y + pad.position.x * s + pad.position.y * c,
    )
}
fn pad_dist_pt(fp: &Footprint, pad: &Pad, pt: Vec2) -> f64 {
    let wp = fp_pad_world(fp, pad);
    let ang = (fp.rotation + pad.rotation).to_radians();
    let (c, s) = (ang.cos(), ang.sin());
    let dx = pt.x - wp.x; let dy = pt.y - wp.y;
    let lx = dx * c + dy * s; let ly = -dx * s + dy * c;
    let drill_r = pad.drill.as_ref().map(|d| d.diameter * 0.5).unwrap_or(0.0);
    let shape_d = match pad.shape {
        PadShape::Circle { diameter } => (lx.hypot(ly) - diameter * 0.5).max(0.0),
        PadShape::Rect { width, height } | PadShape::Oval { width, height } | PadShape::RoundRect { width, height, .. } => {
            ((lx.abs() - width * 0.5).max(0.0)).hypot((ly.abs() - height * 0.5).max(0.0))
        }
        PadShape::Custom { ref vertices } => {
            if vertices.is_empty() { (lx.hypot(ly) - 0.5).max(0.0) } else {
                let mut inside = false; let mut min_d = f64::INFINITY; let n = vertices.len();
                for i in 0..n {
                    let a = vertices[i]; let b = vertices[(i + 1) % n];
                    if ((a.y > ly) != (b.y > ly)) && (lx < (b.x - a.x) * (ly - a.y) / (b.y - a.y + 1e-18) + a.x) { inside = !inside; }
                    let d = seg_dist(Vec2::new(lx, ly), a, b); if d < min_d { min_d = d; }
                }
                if inside { 0.0 } else { min_d }
            }
        }
    };
    if drill_r > 0.0 { shape_d.min((lx.hypot(ly) - drill_r).max(0.0)) } else { shape_d }
}
fn pad_dist_seg(fp: &Footprint, pad: &Pad, a: Vec2, b: Vec2) -> f64 {
    let len = (b.x - a.x).hypot(b.y - a.y);
    let steps = ((len / 0.05).ceil() as usize).clamp(2, 100);
    let mut best = f64::INFINITY;
    for k in 0..=steps {
        let t = (k as f64) / (steps as f64);
        let d = pad_dist_pt(fp, pad, Vec2::new(a.x + t * (b.x - a.x), a.y + t * (b.y - a.y)));
        if d < best { best = d; if best <= 0.0 { return 0.0; } }
    }
    best
}
fn seg_ok(pcb: &Pcb, a: Vec2, b: Vec2, w: f64, layer: PcbLayer, net: &str, hv: &HashSet<String>) -> bool {
    if a.x < 0.5 || a.x > 84.5 || a.y < 0.5 || a.y > 55.5 || b.x < 0.5 || b.x > 84.5 || b.y < 0.5 || b.y > 55.5 { return false; }
    let is_hv = hv.contains(net); let hw = w * 0.5;
    for tr in &pcb.traces {
        if tr.layer != layer || tr.net == net { continue; }
        let clr = if is_hv || hv.contains(&tr.net) { 0.205 } else { 0.105 };
        if seg_seg_dist(a, b, tr.start, tr.end) < hw + tr.width * 0.5 + clr { return false; }
    }
    for v in &pcb.vias {
        if v.net == net { continue; }
        let clr = if is_hv || hv.contains(&v.net) { 0.205 } else { 0.105 };
        let req = (hw + v.diameter * 0.5 + clr).max(hw + v.drill * 0.5 + 0.195);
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
            let clr = if is_npth { 0.198 } else if is_hv || hv.contains(pnet) { 0.205 } else { 0.105 };
            if pad_dist_seg(fp, pad, a, b) < hw + clr { return false; }
        }
    }
    true
}
fn via_ok(pcb: &Pcb, p: Vec2, diam: f64, drill: f64, net: &str, hv: &HashSet<String>) -> bool {
    if p.x < 0.8 || p.x > 84.2 || p.y < 0.8 || p.y > 55.2 { return false; }
    // Keep out of J6 translated keepout box (70.23..72.77, 2.115..3.385)
    if p.x > 69.9 && p.x < 73.1 && p.y > 1.8 && p.y < 3.7 { return false; }
    let is_hv = hv.contains(net);
    let vr = diam * 0.5; let vdr = drill * 0.5;
    for v in &pcb.vias {
        let same = v.net == net;
        let hole_req = v.drill * 0.5 + vdr + 0.260;
        let clr = if is_hv || hv.contains(&v.net) { 0.205 } else { 0.105 };
        let req = if same { hole_req } else { (vr + v.diameter * 0.5 + clr).max(hole_req) };
        if (p.x - v.position.x).hypot(p.y - v.position.y) < req { return false; }
    }
    for tr in &pcb.traces {
        if tr.net == net { continue; }
        let clr = if is_hv || hv.contains(&tr.net) { 0.205 } else { 0.105 };
        let req = (vr + tr.width * 0.5 + clr).max(vdr + tr.width * 0.5 + 0.195);
        if seg_dist(p, tr.start, tr.end) < req { return false; }
    }
    for fp in &pcb.footprints {
        for pad in &fp.pads {
            let is_npth = matches!(pad.pad_type, PadType::NPTH);
            let is_tht = matches!(pad.pad_type, PadType::THT);
            let has_cu = is_npth || is_tht || pad.layers.iter().any(|l| matches!(l, PcbLayer::FCu | PcbLayer::BCu));
            if !has_cu { continue; }
            let pnet = pad.net.as_deref().unwrap_or("");
            if !pnet.is_empty() && pnet == net && !is_tht && !is_npth { continue; }
            let clr = if is_npth { 0.198 } else if is_hv || hv.contains(pnet) { 0.205 } else { 0.105 };
            let req = if is_tht || is_npth { (vdr + 0.265).max(vr + clr) } else { (vr + clr).max(vdr + 0.198) };
            if pad_dist_pt(fp, pad, p) < req { return false; }
        }
    }
    true
}
fn add_poly(pcb: &mut Pcb, pts: &[Vec2], w: f64, layer: PcbLayer, net: &str, hv: &HashSet<String>) -> bool {
    for k in 0..(pts.len() - 1) {
        if (pts[k].x - pts[k+1].x).hypot(pts[k].y - pts[k+1].y) < 1e-6 { continue; }
        if !seg_ok(pcb, pts[k], pts[k + 1], w, layer, net, hv) { return false; }
    }
    for k in 0..(pts.len() - 1) {
        if (pts[k].x - pts[k+1].x).hypot(pts[k].y - pts[k+1].y) < 1e-6 { continue; }
        pcb.traces.push(Trace { start: pts[k], end: pts[k + 1], width: w, layer, net: net.into(), source: Some(CopperSource::Autoroute) });
    }
    true
}
fn stitch_pad_to_via(pcb: &mut Pcb, start: Vec2, layer: PcbLayer, net: &str, diam: f64, drill: f64, w: f64, hv: &HashSet<String>, max_r: f64, step: f64, pred: impl Fn(Vec2) -> bool) -> Option<Vec2> {
    // 2D BFS on `layer` around `start` at `step` mm until a valid via spot satisfying `pred` is reached
    let x0 = (start.x - max_r).max(0.6); let y0 = (start.y - max_r).max(0.6);
    let x1 = (start.x + max_r).min(84.4); let y1 = (start.y + max_r).min(55.4);
    let nx = (((x1 - x0) / step).ceil() as usize).max(2);
    let ny = (((y1 - y0) / step).ceil() as usize).max(2);
    let sx = ((start.x - x0) / step).round().clamp(0.0, (nx - 1) as f64) as usize;
    let sy = ((start.y - y0) / step).round().clamp(0.0, (ny - 1) as f64) as usize;
    let mut par = vec![usize::MAX; nx * ny];
    let mut q = VecDeque::new();
    let si = sy * nx + sx;
    // Direct check at start
    if via_ok(pcb, start, diam, drill, net, hv) && pred(start) {
        pcb.vias.push(Via { position: start, diameter: diam, drill, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: net.into(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
        return Some(start);
    }
    // Seed reachable grid points within 0.30mm of start
    let seed_r = (0.30 / step).ceil() as usize;
    for iy in sy.saturating_sub(seed_r)..=(sy + seed_r).min(ny - 1) {
        for ix in sx.saturating_sub(seed_r)..=(sx + seed_r).min(nx - 1) {
            let p = Vec2::new(x0 + ix as f64 * step, y0 + iy as f64 * step);
            if seg_ok(pcb, start, p, w, layer, net, hv) {
                let idx = iy * nx + ix;
                if par[idx] == usize::MAX { par[idx] = si; q.push_back((ix, iy)); }
            }
        }
    }
    par[si] = si;
    while let Some((ix, iy)) = q.pop_front() {
        let p = Vec2::new(x0 + ix as f64 * step, y0 + iy as f64 * step);
        if via_ok(pcb, p, diam, drill, net, hv) && pred(p) {
            let mut pts = Vec::new(); let mut cur = iy * nx + ix;
            loop {
                pts.push(Vec2::new(x0 + (cur % nx) as f64 * step, y0 + (cur / nx) as f64 * step));
                if cur == si { break; }
                let nxt = par[cur];
                if nxt == cur { break; }
                cur = nxt;
            }
            pts.reverse();
            let mut full = vec![start]; full.extend(pts);
            if add_poly(pcb, &full, w, layer, net, hv) {
                pcb.vias.push(Via { position: p, diameter: diam, drill, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: net.into(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
                return Some(p);
            }
        }
        for &(dx, dy) in &[(1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)] {
            let nxi = ix as isize + dx; let nyi = iy as isize + dy;
            if nxi < 0 || nyi < 0 || nxi >= nx as isize || nyi >= ny as isize { continue; }
            let ni = nyi as usize * nx + nxi as usize;
            if par[ni] != usize::MAX { continue; }
            let np = Vec2::new(x0 + nxi as f64 * step, y0 + nyi as f64 * step);
            if seg_ok(pcb, p, np, w, layer, net, hv) {
                par[ni] = iy * nx + ix; q.push_back((nxi as usize, nyi as usize));
            }
        }
    }
    None
}
fn bfs_connect_2d(pcb: &mut Pcb, a: Vec2, targets: &[Vec2], layer: PcbLayer, net: &str, w: f64, hv: &HashSet<String>, pad_r: f64, step: f64) -> Option<Vec2> {
    let mut x0 = a.x; let mut x1 = a.x; let mut y0 = a.y; let mut y1 = a.y;
    for t in targets { x0 = x0.min(t.x); x1 = x1.max(t.x); y0 = y0.min(t.y); y1 = y1.max(t.y); }
    x0 = (x0 - pad_r).max(0.6); x1 = (x1 + pad_r).min(84.4);
    y0 = (y0 - pad_r).max(0.6); y1 = (y1 + pad_r).min(55.4);
    let nx = (((x1 - x0) / step).ceil() as usize).max(2);
    let ny = (((y1 - y0) / step).ceil() as usize).max(2);
    let sx = ((a.x - x0) / step).round().clamp(0.0, (nx - 1) as f64) as usize;
    let sy = ((a.y - y0) / step).round().clamp(0.0, (ny - 1) as f64) as usize;
    let si = sy * nx + sx;
    let mut par = vec![usize::MAX; nx * ny];
    let mut q = VecDeque::new();
    let seed_r = (0.30 / step).ceil() as usize;
    for iy in sy.saturating_sub(seed_r)..=(sy + seed_r).min(ny - 1) {
        for ix in sx.saturating_sub(seed_r)..=(sx + seed_r).min(nx - 1) {
            let p = Vec2::new(x0 + ix as f64 * step, y0 + iy as f64 * step);
            if seg_ok(pcb, a, p, w, layer, net, hv) {
                let idx = iy * nx + ix;
                if par[idx] == usize::MAX { par[idx] = si; q.push_back((ix, iy)); }
            }
        }
    }
    par[si] = si;
    while let Some((ix, iy)) = q.pop_front() {
        let p = Vec2::new(x0 + ix as f64 * step, y0 + iy as f64 * step);
        for &tgt in targets {
            if (p.x - tgt.x).hypot(p.y - tgt.y) < 0.50 && seg_ok(pcb, p, tgt, w, layer, net, hv) {
                let mut pts = Vec::new(); let mut cur = iy * nx + ix;
                loop {
                    pts.push(Vec2::new(x0 + (cur % nx) as f64 * step, y0 + (cur / nx) as f64 * step));
                    if cur == si { break; }
                    let nxt = par[cur]; if nxt == cur { break; }
                    cur = nxt;
                }
                pts.reverse();
                let mut full = vec![a]; full.extend(pts); full.push(tgt);
                if add_poly(pcb, &full, w, layer, net, hv) { return Some(tgt); }
            }
        }
        for &(dx, dy) in &[(1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)] {
            let nxi = ix as isize + dx; let nyi = iy as isize + dy;
            if nxi < 0 || nyi < 0 || nxi >= nx as isize || nyi >= ny as isize { continue; }
            let ni = nyi as usize * nx + nxi as usize;
            if par[ni] != usize::MAX { continue; }
            let np = Vec2::new(x0 + nxi as f64 * step, y0 + nyi as f64 * step);
            if seg_ok(pcb, p, np, w, layer, net, hv) {
                par[ni] = iy * nx + ix; q.push_back((nxi as usize, nyi as usize));
            }
        }
    }
    None
}

fn bfs_connect_3d(
    pcb: &mut Pcb,
    a: Vec2,
    a_layers: &[PcbLayer],
    targets: &[(Vec2, Vec<PcbLayer>)],
    net: &str,
    w: f64,
    via_d: f64,
    via_drill: f64,
    hv: &HashSet<String>,
    pad_r: f64,
    step: f64,
) -> Option<Vec2> {
    let layers = [PcbLayer::FCu, PcbLayer::In2Cu, PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::BCu];
    let nl = layers.len();
    let mut x0 = a.x; let mut x1 = a.x; let mut y0 = a.y; let mut y1 = a.y;
    for (t, _) in targets { x0 = x0.min(t.x); x1 = x1.max(t.x); y0 = y0.min(t.y); y1 = y1.max(t.y); }
    x0 = (x0 - pad_r).max(0.6); x1 = (x1 + pad_r).min(84.4);
    y0 = (y0 - pad_r).max(0.6); y1 = (y1 + pad_r).min(55.4);
    let nx = (((x1 - x0) / step).ceil() as usize).max(2);
    let ny = (((y1 - y0) / step).ceil() as usize).max(2);
    let sx = ((a.x - x0) / step).round().clamp(0.0, (nx - 1) as f64) as usize;
    let sy = ((a.y - y0) / step).round().clamp(0.0, (ny - 1) as f64) as usize;
    let total = nl * nx * ny;
    let mut dist = vec![u32::MAX; total];
    let mut par = vec![usize::MAX; total];
    let mut heap = std::collections::BinaryHeap::new();
    let id = |l: usize, ix: usize, iy: usize| -> usize { (l * ny + iy) * nx + ix };

    let seed_r = (0.35 / step).ceil() as usize;
    for (li, &lyr) in layers.iter().enumerate() {
        if !a_layers.contains(&lyr) { continue; }
        let si = id(li, sx, sy);
        dist[si] = 0; par[si] = si;
        for iy in sy.saturating_sub(seed_r)..=(sy + seed_r).min(ny - 1) {
            for ix in sx.saturating_sub(seed_r)..=(sx + seed_r).min(nx - 1) {
                let p = Vec2::new(x0 + ix as f64 * step, y0 + iy as f64 * step);
                if seg_ok(pcb, a, p, w, lyr, net, hv) {
                    let ni = id(li, ix, iy);
                    let c = ((p.x - a.x).hypot(p.y - a.y) * 100.0) as u32 + 1;
                    if c < dist[ni] {
                        dist[ni] = c; par[ni] = si;
                        heap.push(std::cmp::Reverse((c, li, ix, iy)));
                    }
                }
            }
        }
    }

    let mut visited = 0usize;
    let mut best_d = f64::INFINITY;
    let mut best_p = a;
    let mut via_cache: Vec<i8> = vec![-1; nx * ny];
    while let Some(std::cmp::Reverse((d, li, ix, iy))) = heap.pop() {
        let cur = id(li, ix, iy);
        if d > dist[cur] { continue; }
        visited += 1;
        let p = Vec2::new(x0 + ix as f64 * step, y0 + iy as f64 * step);
        for (tgt, _) in targets {
            let td = (p.x - tgt.x).hypot(p.y - tgt.y);
            if td < best_d { best_d = td; best_p = p; }
        }
        let lyr = layers[li];
        for (tgt, t_layers) in targets {
            if !t_layers.contains(&lyr) { continue; }
            if (p.x - tgt.x).hypot(p.y - tgt.y) < 0.55 && seg_ok(pcb, p, *tgt, w, lyr, net, hv) {
                // Reconstruct 3D path!
                let mut chain: Vec<(usize, Vec2)> = Vec::new();
                let mut c = cur;
                loop {
                    let l = c / (nx * ny);
                    let rem = c % (nx * ny);
                    let y = rem / nx; let x = rem % nx;
                    chain.push((l, Vec2::new(x0 + x as f64 * step, y0 + y as f64 * step)));
                    let p_idx = par[c];
                    if p_idx == c || p_idx == usize::MAX { break; }
                    c = p_idx;
                }
                chain.reverse();
                // Replace first point with exact `a`, append exact `tgt`
                let start_l = chain[0].0;
                chain.insert(0, (start_l, a));
                chain.push((li, *tgt));
                // Validate & commit traces + vias
                let mut new_vias: Vec<Via> = Vec::new();
                let mut new_traces: Vec<Trace> = Vec::new();
                let mut ok = true;
                for k in 0..(chain.len() - 1) {
                    let (l1, p1) = chain[k]; let (l2, p2) = chain[k + 1];
                    if l1 != l2 {
                        if !via_ok(pcb, p1, via_d, via_drill, net, hv) { ok = false; break; }
                        new_vias.push(Via {
                            position: p1, diameter: via_d, drill: via_drill,
                            start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu,
                            net: net.into(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through),
                        });
                    } else if (p1.x - p2.x).hypot(p1.y - p2.y) > 1e-6 {
                        if !seg_ok(pcb, p1, p2, w, layers[l1], net, hv) { ok = false; break; }
                        new_traces.push(Trace {
                            start: p1, end: p2, width: w, layer: layers[l1],
                            net: net.into(), source: Some(CopperSource::Autoroute),
                        });
                    }
                }
                // Check mutual via spacing among new_vias
                if ok {
                    for i in 0..new_vias.len() {
                        for j in (i+1)..new_vias.len() {
                            if (new_vias[i].position.x - new_vias[j].position.x).hypot(new_vias[i].position.y - new_vias[j].position.y) < via_drill + 0.27 {
                                ok = false;
                            }
                        }
                    }
                }
                if ok {
                    pcb.traces.extend(new_traces);
                    pcb.vias.extend(new_vias);
                    return Some(*tgt);
                }
            }
        }
        // Same-layer moves (8-connected)
        for &(dx, dy) in &[(1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)] {
            let nxi = ix as isize + dx; let nyi = iy as isize + dy;
            if nxi < 0 || nyi < 0 || nxi >= nx as isize || nyi >= ny as isize { continue; }
            let ni = id(li, nxi as usize, nyi as usize);
            let step_c = if dx != 0 && dy != 0 { (step * 141.4) as u32 } else { (step * 100.0) as u32 };
            let nd = d + step_c;
            if nd >= dist[ni] { continue; }
            let np = Vec2::new(x0 + nxi as f64 * step, y0 + nyi as f64 * step);
            if seg_ok(pcb, p, np, w, lyr, net, hv) {
                dist[ni] = nd; par[ni] = cur;
                heap.push(std::cmp::Reverse((nd, li, nxi as usize, nyi as usize)));
            }
        }
        // Layer change via (cost 300 = 3.0 mm penalty)
        let vi = iy * nx + ix;
        if via_cache[vi] == -1 {
            via_cache[vi] = if via_ok(pcb, p, via_d, via_drill, net, hv) { 1 } else { 0 };
        }
        if via_cache[vi] == 1 {
            let nd = d + 300;
            for nli in 0..nl {
                if nli == li { continue; }
                let ni = id(nli, ix, iy);
                if nd < dist[ni] {
                    dist[ni] = nd; par[ni] = cur;
                    heap.push(std::cmp::Reverse((nd, nli, ix, iy)));
                }
            }
        }
    }
    eprintln!("    [bfs3d fail {} w={:.2} step={:.2}: visited={} best_d={:.2} @ ({:.2},{:.2})]", net, w, step, visited, best_d, best_p.x, best_p.y);
    None
}

// --- S-expr & polygon helpers (same as conn_eco_route) ---
#[derive(Debug, Clone)]
struct Span { start: usize, end: usize, head: String }
fn list_children(s: &str, start: usize, end: usize) -> Result<Vec<Span>> {
    let b = s.as_bytes(); let mut i = start;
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
            let ce = i; let mut j = cs + 1;
            while j < ce && b[j].is_ascii_whitespace() { j += 1; }
            let hs = j;
            while j < ce && !b[j].is_ascii_whitespace() && b[j] != b'(' && b[j] != b')' { j += 1; }
            out.push(Span { start: cs, end: ce, head: s[hs..j].to_string() });
        } else if b[i] == b'"' {
            i += 1; let mut esc = false;
            while i < end { let c = b[i]; i += 1; if esc { esc = false; } else if c == b'\\' { esc = true; } else if c == b'"' { break; } }
        } else { while i < end && !b[i].is_ascii_whitespace() && b[i] != b')' && b[i] != b'(' { i += 1; } }
    }
    Ok(out)
}
fn read_token(s: &str, mut i: usize) -> (String, usize) {
    let b = s.as_bytes();
    while i < b.len() && b[i].is_ascii_whitespace() { i += 1; }
    if i < b.len() && b[i] == b'"' {
        i += 1; let mut out = String::new();
        while i < b.len() {
            if b[i] == b'\\' && i + 1 < b.len() { out.push(b[i+1] as char); i += 2; }
            else if b[i] == b'"' { i += 1; break; }
            else { out.push(b[i] as char); i += 1; }
        }
        return (out, i);
    }
    let st = i;
    while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'(' && b[i] != b')' { i += 1; }
    (s[st..i].to_string(), i)
}
fn fp_ref(block: &str) -> Result<String> {
    for ch in list_children(block, 0, block.len())? {
        if ch.head == "property" {
            let (k, nxt) = read_token(block, ch.start + 1 + 8);
            if k == "Reference" { return Ok(read_token(block, nxt).0); }
        }
    }
    Ok(String::new())
}
fn patch_fp_at(block: &str, nx: f64, ny: f64) -> Result<String> {
    for ch in list_children(block, 0, block.len())? {
        if ch.head == "at" {
            let inner = &block[ch.start..ch.end];
            let toks: Vec<&str> = inner.trim_matches(|c| c == '(' || c == ')').split_whitespace().collect();
            let repl = if toks.len() >= 4 { format!("(at {:.4} {:.4} {})", nx, ny, toks[3]) } else { format!("(at {:.4} {:.4})", nx, ny) };
            let mut s = String::with_capacity(block.len() + 16);
            s.push_str(&block[..ch.start]); s.push_str(&repl); s.push_str(&block[ch.end..]);
            return Ok(s);
        }
    }
    Ok(block.to_string())
}
fn parse_zone_outline_poly(zblock: &str) -> Result<Vec<Vec2>> {
    let mut pts = Vec::new();
    for ch in list_children(zblock, 0, zblock.len())? {
        if ch.head == "polygon" {
            for pc in list_children(zblock, ch.start, ch.end)? {
                if pc.head == "pts" {
                    for xy in list_children(zblock, pc.start, pc.end)? {
                        if xy.head == "xy" {
                            let (xs, nxt) = read_token(zblock, xy.start + 1 + 2);
                            let (ys, _) = read_token(zblock, nxt);
                            if let (Ok(x), Ok(y)) = (xs.parse::<f64>(), ys.parse::<f64>()) { pts.push(Vec2::new(x, y)); }
                        }
                    }
                }
            }
        }
    }
    Ok(pts)
}
fn signed_area(pts: &[Vec2]) -> f64 {
    let mut a = 0.0;
    for i in 0..pts.len() { let p = pts[i]; let q = pts[(i+1)%pts.len()]; a += p.x * q.y - q.x * p.y; }
    0.5 * a
}
fn point_in_poly(p: Vec2, ring: &[Vec2]) -> bool {
    let mut inside = false;
    let n = ring.len();
    for i in 0..n {
        let a = ring[i]; let b = ring[(i + 1) % n];
        if ((a.y > p.y) != (b.y > p.y)) && (p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y + 1e-18) + a.x) {
            inside = !inside;
        }
    }
    inside
}
fn rings_to_kicad_polygons(rings: &[Vec<Vec2>]) -> Vec<Vec<Vec2>> {
    let mut outers: Vec<(Vec<Vec2>, Vec<Vec<Vec2>>)> = Vec::new();
    let mut holes: Vec<Vec<Vec2>> = Vec::new();
    for r in rings {
        if r.len() < 3 { continue; }
        let a = signed_area(r);
        if a.abs() < 1e-5 { continue; }
        if a > 0.0 { outers.push((r.clone(), vec![])); } else { holes.push(r.clone()); }
    }
    for h in holes {
        let probe = h[0];
        let mut best: Option<(usize, f64)> = None;
        for (oi, (o, _)) in outers.iter().enumerate() {
            if point_in_poly(probe, o) {
                let area = signed_area(o).abs();
                if best.map(|b| area < b.1).unwrap_or(true) { best = Some((oi, area)); }
            }
        }
        if let Some((oi, _)) = best { outers[oi].1.push(h); }
    }
    let mut result = Vec::new();
    for (mut outer, mut my_holes) in outers {
        my_holes.sort_by(|a, b| {
            let ma = a.iter().map(|p| p.x).fold(-1e9_f64, f64::max);
            let mb = b.iter().map(|p| p.x).fold(-1e9_f64, f64::max);
            mb.partial_cmp(&ma).unwrap()
        });
        for hole in my_holes {
            let (mut hi, mut oi, mut best_d) = (0usize, 0usize, f64::INFINITY);
            for (i, hp) in hole.iter().enumerate() {
                for (j, op) in outer.iter().enumerate() {
                    let d = (hp.x - op.x).hypot(hp.y - op.y);
                    if d < best_d { best_d = d; hi = i; oi = j; }
                }
            }
            let mut merged = Vec::with_capacity(outer.len() + hole.len() + 2);
            merged.extend_from_slice(&outer[..=oi]);
            for k in 0..hole.len() { merged.push(hole[(hi + k) % hole.len()]); }
            merged.push(hole[hi]);
            merged.extend_from_slice(&outer[oi..]);
            outer = merged;
        }
        result.push(outer);
    }
    result
}
fn rounded_rect_ring(x0: f64, y0: f64, x1: f64, y1: f64, r: f64, segs: usize) -> Vec<Vec2> {
    let corners = [(x1-r, y1-r, 0.0, std::f64::consts::FRAC_PI_2),
                   (x0+r, y1-r, std::f64::consts::FRAC_PI_2, std::f64::consts::PI),
                   (x0+r, y0+r, std::f64::consts::PI, 3.0*std::f64::consts::FRAC_PI_2),
                   (x1-r, y0+r, 3.0*std::f64::consts::FRAC_PI_2, 2.0*std::f64::consts::PI)];
    let mut pts = Vec::new();
    for (cx, cy, a0, a1) in corners {
        for k in 0..=segs {
            let a = a0 + (a1 - a0) * (k as f64) / (segs as f64);
            pts.push(Vec2::new(cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    pts
}
fn poly_contains_copper(poly: &[Vec2], pcb: &Pcb, net: &str, layer: PcbLayer) -> bool {
    for v in &pcb.vias {
        if v.net == net && point_in_poly(v.position, poly) { return true; }
    }
    for fp in &pcb.footprints {
        for pad in &fp.pads {
            if pad.net.as_deref() != Some(net) { continue; }
            let is_tht = matches!(pad.pad_type, PadType::THT);
            let lmatch = is_tht || (fp.front && layer == PcbLayer::FCu) || (!fp.front && layer == PcbLayer::BCu);
            if lmatch && point_in_poly(fp_pad_world(fp, pad), poly) { return true; }
        }
    }
    for tr in &pcb.traces {
        if tr.net == net && tr.layer == layer && (point_in_poly(tr.start, poly) || point_in_poly(tr.end, poly)) {
            return true;
        }
    }
    false
}

fn main() -> Result<()> {
    let mut pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_a2_finished6.pcb.json")?)?;
    let hv: HashSet<String> = pcb.rules.net_class_assignments.get("HV").cloned().unwrap_or_default().into_iter().collect();
    eprintln!("Loaded zero-signal-error PCB: {} fps, {} traces, {} vias", pcb.footprints.len(), pcb.traces.len(), pcb.vias.len());

    // 1. Bridge +5V J7.4 In5.Cu component ((77.20,40.90) .. (76.04,11.54)) to main +5V tree (VIA(71.30,46.60) / VIA(67.45,24.35) / VIA(60.30,24.40))!
    {
        let mut bridged = false;
        let main_5v = vec![Vec2::new(71.30, 46.60), Vec2::new(67.45, 24.35), Vec2::new(60.30, 24.40)];
        for &(src, lbl) in &[(Vec2::new(77.20, 40.90), "tail(77.2,40.9)"), (Vec2::new(76.04, 11.54), "J7.4")] {
            for &lyr in &[PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::In2Cu, PcbLayer::BCu, PcbLayer::FCu] {
                if lbl.starts_with("tail") && lyr != PcbLayer::In5Cu { continue; }
                if let Some(hit) = bfs_connect_2d(&mut pcb, src, &main_5v, lyr, "+5V", 0.20, &hv, 4.0, 0.10) {
                    eprintln!("1. Bridged +5V {} -> ({:.2},{:.2}) on {}", lbl, hit.x, hit.y, layer_str(lyr));
                    bridged = true; break;
                }
            }
            if bridged { break; }
        }
        if !bridged {
            for &lyr in &[PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::In2Cu, PcbLayer::BCu, PcbLayer::FCu] {
                if let Some(hit) = bfs_connect_2d(&mut pcb, Vec2::new(76.04, 11.54), &main_5v, lyr, "+5V", 0.12, &hv, 4.0, 0.08) {
                    eprintln!("1. Bridged +5V J7.4 (0.12mm) -> ({:.2},{:.2}) on {}", hit.x, hit.y, layer_str(lyr));
                    bridged = true; break;
                }
            }
        }
        if !bridged { eprintln!("1. WARNING: +5V bridge failed!"); }
    }

    // 2. Stitch the 4 missing GND pads straight to solid In1.Cu GND plane (or nearby GND via)!
    for &(label, pos, layer) in &[
        ("C45.2/C29.2", Vec2::new(76.48, 2.00), PcbLayer::FCu),
        ("C83.2", Vec2::new(76.83, 1.60), PcbLayer::BCu),
        ("U13.6", Vec2::new(70.95, 13.49), PcbLayer::BCu),
    ] {
        if let Some(vp) = stitch_pad_to_via(&mut pcb, pos, layer, "GND", 0.35, 0.15, 0.15, &hv, 2.5, 0.08, |_| true) {
            eprintln!("2. Stitched GND {} -> VIA({:.2},{:.2})", label, vp.x, vp.y);
        } else {
            eprintln!("2. WARNING: GND {} stitch failed!", label);
        }
    }
    // C48.2 (77.18, 27.10, B.Cu): rip the 3 B.Cu Y5_OSC1 detour segments boxing C48.2 in, connect C48.2 to GND, then re-route Y5_OSC1 via 3D BFS!
    {
        let mut ripped_y5: Vec<Trace> = Vec::new();
        pcb.traces.retain(|t| {
            let is_box = t.net == "Y5_OSC1" && t.layer == PcbLayer::BCu
                && t.start.x > 76.4 && t.start.x < 77.8 && t.start.y > 25.8 && t.start.y < 28.2
                && t.end.x > 76.4 && t.end.x < 77.8 && t.end.y > 25.8 && t.end.y < 28.2;
            if is_box { ripped_y5.push(t.clone()); false } else { true }
        });
        eprintln!("2. Temporarily ripped {} Y5_OSC1 B.Cu box segments around C48.2", ripped_y5.len());
        let gnd_tgts = vec![Vec2::new(78.88, 26.10), Vec2::new(78.98, 28.00), Vec2::new(78.83, 25.65), Vec2::new(76.50, 29.88)];
        let c48_ok = if let Some(hit) = bfs_connect_2d(&mut pcb, Vec2::new(77.18, 27.10), &gnd_tgts, PcbLayer::BCu, "GND", 0.10, &hv, 3.0, 0.06) {
            eprintln!("2. Connected GND C48.2 on B.Cu -> ({:.2},{:.2})", hit.x, hit.y);
            true
        } else if let Some(vp) = stitch_pad_to_via(&mut pcb, Vec2::new(77.18, 27.10), PcbLayer::BCu, "GND", 0.35, 0.15, 0.10, &hv, 3.5, 0.06, |_| true) {
            eprintln!("2. Stitched GND C48.2 -> VIA({:.2},{:.2})", vp.x, vp.y);
            true
        } else {
            eprintln!("2. WARNING: GND C48.2 still failed!");
            false
        };
        if c48_ok && !ripped_y5.is_empty() {
            let all_lyrs = vec![PcbLayer::FCu, PcbLayer::In2Cu, PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::BCu];
            // Re-route Y5_OSC1 from (76.98, 25.99) on B.Cu to VIA(76.54, 28.08) on any layer!
            if let Some(hit) = bfs_connect_3d(&mut pcb, Vec2::new(76.98, 25.99), &[PcbLayer::BCu], &[(Vec2::new(76.54, 28.08), all_lyrs)], "Y5_OSC1", 0.10, 0.35, 0.15, &hv, 3.0, 0.08) {
                eprintln!("2. Re-routed Y5_OSC1 around C48.2 -> ({:.2},{:.2})!", hit.x, hit.y);
            } else {
                eprintln!("2. WARNING: Y5_OSC1 re-route failed!");
            }
        }
    }

    // 3. Stitch/bridge the 4 missing +3V3 pads/islands!
    let in4_open_for_3v3 = |p_pcb: &Pcb, p: Vec2| -> bool {
        for tr in &p_pcb.traces {
            if tr.layer == PcbLayer::In4Cu && tr.net != "+3V3" && seg_dist(p, tr.start, tr.end) < 0.45 {
                return false;
            }
        }
        true
    };
    {
        let snap = pcb.clone();
        if let Some(vp) = stitch_pad_to_via(&mut pcb, Vec2::new(67.99, 5.75), PcbLayer::FCu, "+3V3", 0.35, 0.15, 0.15, &hv, 3.0, 0.08, |p| in4_open_for_3v3(&snap, p)) {
            eprintln!("3a. Stitched +3V3 R63.1 -> VIA({:.2},{:.2})", vp.x, vp.y);
        }
    }
    // 3b. R506.1 (64.85, 11.99, B.Cu): fine 0.05mm BFS to nearby +3V3 via/trace OR drop a stitch via and bridge on inner layer!
    {
        let r506_tgts = vec![
            Vec2::new(66.20, 9.90), Vec2::new(65.90, 9.60), Vec2::new(68.00, 9.90),
            Vec2::new(65.90, 8.40), Vec2::new(61.56, 9.69), Vec2::new(60.71, 12.70),
        ];
        if let Some(hit) = bfs_connect_2d(&mut pcb, Vec2::new(64.85, 11.99), &r506_tgts, PcbLayer::BCu, "+3V3", 0.10, &hv, 3.0, 0.05) {
            eprintln!("3b. Connected +3V3 R506.1 on B.Cu -> ({:.2},{:.2})", hit.x, hit.y);
        } else if let Some(vp) = stitch_pad_to_via(&mut pcb, Vec2::new(64.85, 11.99), PcbLayer::BCu, "+3V3", 0.35, 0.15, 0.10, &hv, 3.5, 0.05, |_| true) {
            eprintln!("3b. Stitched +3V3 R506.1 -> VIA({:.2},{:.2})", vp.x, vp.y);
            // Also bridge this via to one of the main +3V3 vias on any free layer so it can't land in an In4 island!
            for &lyr in &[PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::In2Cu, PcbLayer::FCu, PcbLayer::BCu] {
                if let Some(hit) = bfs_connect_2d(&mut pcb, vp, &r506_tgts, lyr, "+3V3", 0.10, &hv, 3.0, 0.08) {
                    eprintln!("3b. Bridged R506.1 via -> ({:.2},{:.2}) on {}", hit.x, hit.y, layer_str(lyr));
                    break;
                }
            }
        } else {
            eprintln!("3b. WARNING: R506.1 +3V3 failed!");
        }
    }
    // 3c. R35.1 ALREADY touches VIA(66.08, 21.97)! Bridge VIA(66.08, 21.97) -> VIA(68.11, 23.70) / VIA(62.70, 21.40) on ANY layer!
    {
        let r35_via = Vec2::new(66.08, 21.97);
        let r35_tgts = vec![Vec2::new(68.11, 23.70), Vec2::new(70.60, 23.79), Vec2::new(62.70, 21.40)];
        let mut ok = false;
        for &lyr in &[PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::In2Cu, PcbLayer::FCu, PcbLayer::BCu] {
            if let Some(hit) = bfs_connect_2d(&mut pcb, r35_via, &r35_tgts, lyr, "+3V3", 0.10, &hv, 3.0, 0.06) {
                eprintln!("3c. Bridged +3V3 R35.1 VIA(66.08,21.97) -> ({:.2},{:.2}) on {}", hit.x, hit.y, layer_str(lyr));
                ok = true; break;
            }
        }
        if !ok { eprintln!("3c. WARNING: R35.1 +3V3 bridge failed!"); }
    }
    // 3d. Bridge ALL 5 isolated In4.Cu +3V3 islands directly to MAIN-sheet +3V3 vias via 3D BFS!
    {
        let all_lyrs = vec![PcbLayer::FCu, PcbLayer::In2Cu, PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::BCu];
        let bridges: Vec<(&str, Vec2, Vec<Vec2>)> = vec![
            ("poly2(41.93,27.27)", Vec2::new(41.93, 27.27), vec![Vec2::new(35.83, 25.18), Vec2::new(52.70, 27.05), Vec2::new(35.95, 21.00)]),
            ("poly3(53.75,21.08)", Vec2::new(53.75, 21.08), vec![Vec2::new(55.91, 21.32), Vec2::new(52.99, 26.00), Vec2::new(53.64, 26.10)]),
            ("poly6(68.21,4.06)",  Vec2::new(68.21,  4.06), vec![Vec2::new(70.40,  3.90), Vec2::new(65.90,  8.40), Vec2::new(68.00,  9.90)]),
            ("poly7(70.60,23.79)", Vec2::new(70.60, 23.79), vec![Vec2::new(68.11, 23.70), Vec2::new(71.29, 27.30), Vec2::new(66.00, 29.85)]),
            ("poly8(77.40,21.42)", Vec2::new(77.40, 21.42), vec![Vec2::new(70.60, 23.79), Vec2::new(71.29, 27.30), Vec2::new(80.59, 28.42), Vec2::new(73.71, 29.59)]),
        ];
        for (lbl, src, tgts_pts) in bridges {
            let tgts: Vec<(Vec2, Vec<PcbLayer>)> = tgts_pts.into_iter().map(|t| (t, all_lyrs.clone())).collect();
            if let Some(hit) = bfs_connect_3d(&mut pcb, src, &all_lyrs, &tgts, "+3V3", 0.10, 0.35, 0.15, &hv, 3.5, 0.12) {
                eprintln!("3d. Bridged +3V3 {} -> ({:.2},{:.2})", lbl, hit.x, hit.y);
            } else {
                eprintln!("3d. WARNING: +3V3 {} bridge failed!", lbl);
            }
        }
    }

    // 4. Stitch C603.1 (77.20, 38.52, B.Cu) on P4_OUT & bridge P3_OUT / P4_OUT cleanly to J13.1 / J14.1!
    {
        let mut c603_v = stitch_pad_to_via(&mut pcb, Vec2::new(77.20, 38.52), PcbLayer::BCu, "P4_OUT", 0.45, 0.25, 0.25, &hv, 2.5, 0.08, |p| p.x < 78.5 && p.y > 36.0 && p.y < 41.0);
        if c603_v.is_none() {
            c603_v = stitch_pad_to_via(&mut pcb, Vec2::new(77.20, 38.52), PcbLayer::BCu, "P4_OUT", 0.35, 0.15, 0.15, &hv, 3.0, 0.08, |_| true);
        }
        eprintln!("4a. C603.1 P4_OUT stitch via: {:?}", c603_v);

        // Bridge P3_OUT: J13.1 (73.27, 26.25) -> VIA(69.20, 18.80) / Q23.5 (68.00, 17.40) / C503.1 (69.40, 19.13)
        let j13_1 = Vec2::new(73.27, 26.25);
        let all_lyrs = vec![PcbLayer::FCu, PcbLayer::In2Cu, PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::BCu];
        let p3_tgts = vec![
            (Vec2::new(69.20, 18.80), all_lyrs.clone()),
            (Vec2::new(68.00, 17.40), vec![PcbLayer::FCu]),
            (Vec2::new(75.00, 14.50), vec![PcbLayer::FCu]),
            (Vec2::new(69.40, 19.13), vec![PcbLayer::BCu]),
        ];
        // Try wide power busbar first (margin=9.0 reaches east highway x=78..83.5!), then fall back
        let mut p3_ok = false;
        for &(w, vd, vdr, step, mgn) in &[
            (0.80, 0.45, 0.25, 0.16, 9.0),
            (0.60, 0.45, 0.25, 0.14, 9.0),
            (0.45, 0.45, 0.25, 0.12, 9.0),
            (0.35, 0.45, 0.25, 0.12, 9.0),
            (0.25, 0.45, 0.25, 0.10, 9.0),
            (0.15, 0.35, 0.15, 0.08, 5.0),
        ] {
            if let Some(hit) = bfs_connect_3d(&mut pcb, j13_1, &all_lyrs, &p3_tgts, "P3_OUT", w, vd, vdr, &hv, mgn, step) {
                eprintln!("4b. P3_OUT 3D bridge (w={:.2}, via={:.2}/{:.2}) J13.1 -> ({:.2},{:.2})!", w, vd, vdr, hit.x, hit.y);
                p3_ok = true; break;
            }
        }
        if !p3_ok { eprintln!("4b. WARNING: P3_OUT J13.1 3D bridge failed!"); }

        // Bridge P4_OUT: C603 via -> Q24.5/VIA(67.27,37.25) AND J14.1 (73.27,44.25) -> C603 via / VIA(67.27,37.25)
        let j14_1 = Vec2::new(73.27, 44.25);
        let mut p4_tgts = vec![Vec2::new(67.27, 37.25), Vec2::new(68.00, 35.90)];
        if let Some(cv) = c603_v {
            for &w in &[0.25, 0.18, 0.12] {
                let mut ok = false;
                for &lyr in &[PcbLayer::FCu, PcbLayer::BCu, PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::In2Cu] {
                    if let Some(hit) = bfs_connect_2d(&mut pcb, cv, &p4_tgts, lyr, "P4_OUT", w, &hv, 4.5, 0.08) {
                        eprintln!("4d. P4_OUT C603 via (w={:.2}) -> ({:.2},{:.2}) on {}!", w, hit.x, hit.y, layer_str(lyr));
                        ok = true; break;
                    }
                }
                if ok { break; }
            }
            p4_tgts.push(cv);
        }
        let mut p4_ok = false;
        'p4: for &w in &[0.25, 0.18, 0.12] {
            for &lyr in &[PcbLayer::FCu, PcbLayer::BCu, PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::In2Cu] {
                if let Some(hit) = bfs_connect_2d(&mut pcb, j14_1, &p4_tgts, lyr, "P4_OUT", w, &hv, 4.5, 0.08) {
                    eprintln!("4c. P4_OUT bridge (w={:.2}) J14.1 -> ({:.2},{:.2}) on {}!", w, hit.x, hit.y, layer_str(lyr));
                    p4_ok = true; break 'p4;
                }
            }
        }
        // 4e. Add stitched 0.45/0.25mm power-via arrays inside Q23.5 (P3_OUT) and Q24.5 (P4_OUT) F.Cu pours
        // so solid In2.Cu + In6.Cu power pours deliver full 15A continuous current directly into J13.1 and J14.1 THT barrels!
        let mut p3_pv = 0usize;
        for yi in 0..28 {
            for xi in 0..44 {
                if p3_pv >= 8 { break; }
                let p = Vec2::new(65.0 + xi as f64 * 0.25, 12.6 + yi as f64 * 0.25);
                if via_ok(&pcb, p, 0.45, 0.25, "P3_OUT", &hv) {
                    pcb.vias.push(Via { position: p, diameter: 0.45, drill: 0.25, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: "P3_OUT".into(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
                    p3_pv += 1;
                }
            }
        }
        let mut p4_pv = 0usize;
        for yi in 0..28 {
            for xi in 0..52 {
                if p4_pv >= 8 { break; }
                let p = Vec2::new(65.2 + xi as f64 * 0.25, 32.0 + yi as f64 * 0.25);
                if via_ok(&pcb, p, 0.45, 0.25, "P4_OUT", &hv) {
                    pcb.vias.push(Via { position: p, diameter: 0.45, drill: 0.25, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: "P4_OUT".into(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
                    p4_pv += 1;
                }
            }
        }
        eprintln!("4e. Stitched {} P3_OUT and {} P4_OUT 0.45/0.25mm power vias for In2.Cu/In6.Cu 15A pours", p3_pv, p4_pv);
    }

    // 2c. Open the In5 P3_OUT pour neck. The In5 P3_OUT fill splits into a source-side and a
    // J13-side island; only the Y4_OSC2 and PHY_VDDA In5 runs sit in the 1.6 mm band between
    // them. Rip those runs and re-route both nets on a non-In5 layer between their own through
    // vias, restoring the original copper if the re-route fails.
    {
        let seg_hits = |t: &Trace, x0: f64, y0: f64, x1: f64, y1: f64| -> bool {
            let (lx, hx) = (t.start.x.min(t.end.x), t.start.x.max(t.end.x));
            let (ly, hy) = (t.start.y.min(t.end.y), t.start.y.max(t.end.y));
            !(hx < x0 || lx > x1 || hy < y0 || ly > y1)
        };
        let jobs: [(&str, (f64, f64, f64, f64), Vec2, Vec2, f64); 2] = [
            ("Y4_OSC2", (66.8, 20.0, 75.0, 26.0), Vec2::new(67.6, 22.0), Vec2::new(74.4, 23.35), 0.15),
            (
                "PHY_VDDA",
                (70.2, 16.5, 71.6, 23.5),
                Vec2::new(71.08838834764832, 22.761611652351682),
                Vec2::new(71.05892556509887, 16.291074434901123),
                0.15,
            ),
        ];
        for (net, (x0, y0, x1, y1), a, b, w) in jobs {
            let mut ripped: Vec<Trace> = Vec::new();
            pcb.traces.retain(|t| {
                let hit = t.net == net && t.layer == PcbLayer::In5Cu && seg_hits(t, x0, y0, x1, y1);
                if hit { ripped.push(t.clone()); false } else { true }
            });
            let mut done = false;
            for &lyr in &[PcbLayer::BCu, PcbLayer::FCu, PcbLayer::In4Cu, PcbLayer::In6Cu, PcbLayer::In2Cu] {
                if let Some(hit) = bfs_connect_2d(&mut pcb, a, &[b], lyr, net, w, &hv, 3.0, 0.08) {
                    eprintln!(
                        "2c. Re-routed {} on {} -> ({:.2},{:.2}) after ripping {} In5 segs",
                        net, layer_str(lyr), hit.x, hit.y, ripped.len()
                    );
                    done = true;
                    break;
                }
            }
            if !done {
                eprintln!("2c. WARNING: {} re-route failed, restoring {} In5 segs", net, ripped.len());
                pcb.traces.extend(ripped);
            }
        }
    }

    // 5. Parse original KiCad PCB template & build ALL 25 zones for vcad::copper_pour::fill_zones!
    let moves: Vec<(&str, f64, f64)> = vec![
        ("J13", 73.27, 26.25), ("J14", 73.27, 44.25), ("J6",  71.50,  2.75),
        ("C70", 72.10, 31.00), ("C504", 74.80, 31.00), ("C87", 77.45, 31.00), ("C25", 79.55, 31.00), ("C69", 81.65, 31.00),
        ("C603", 77.20, 40.00),
        ("U13", 68.75, 13.24), ("R506", 64.85, 12.50), ("R37", 63.70, 12.50),
        ("C500", 70.85, 8.20), ("C2",  22.55,  1.85), ("C404", 7.75, 46.25), ("R86", 14.50, 42.00),
        ("Q35", 75.50, 50.20), ("R82", 70.50, 47.75), ("R80", 73.85, 52.95),
        ("R63", 68.50,  5.75), ("C42", 70.90,  5.65), ("C29", 76.35,  3.15),
        ("Q34", 73.60, 30.20), ("D25", 75.00, 48.25), ("C702", 77.05, 45.00),
        ("C46", 75.90, 14.70), ("C48", 76.70, 27.10), ("CY5A", 77.35, 25.00),
        ("R35", 66.75, 22.75), ("R505", 77.55, 19.45), ("R601", 75.90, 32.85),
        ("R40", 68.90,  4.50), ("C83", 76.35,  1.60), ("R500", 76.35, 4.00),
        ("R501", 76.10, 5.10), ("R3",  68.30,  5.50),
    ];
    let move_map: HashMap<&str, (f64, f64)> = moves.iter().copied().map(|(r, x, y)| (r, (x, y))).collect();

    let orig_kicad = fs::read_to_string("/tmp/nerv_card_fin.pre_conn_fix.kicad_pcb")?;
    let top_spans = list_children(&orig_kicad, 0, orig_kicad.len())?;
    let mut net_id_map: BTreeMap<String, u32> = BTreeMap::new();
    let mut header_blocks: Vec<String> = Vec::new();
    let mut fp_blocks: Vec<String> = Vec::new();
    // (net, layer_str, priority, orig_clearance, raw_block)
    let mut zone_blocks: Vec<(String, String, u32, f64, String)> = Vec::new();

    for sp in &top_spans {
        let slice = &orig_kicad[sp.start..sp.end];
        match sp.head.as_str() {
            "net" => {
                let (nid_s, after) = read_token(&orig_kicad, sp.start + 1 + 3);
                let (nname, _) = read_token(&orig_kicad, after);
                if let Ok(nid) = nid_s.parse::<u32>() { net_id_map.insert(nname, nid); }
                header_blocks.push(slice.to_string());
            }
            "segment" | "via" | "arc" => {}
            "gr_text" => { if !slice.contains("SHUNT 1-2") { header_blocks.push(slice.to_string()); } }
            "footprint" => {
                let r = fp_ref(slice)?;
                let mut block = slice.to_string();
                if let Some(&(nx, ny)) = move_map.get(r.as_str()) { block = patch_fp_at(&block, nx, ny)?; }
                if ["J11","J12","J13","J14"].contains(&r.as_str()) {
                    block = block.replace("(end 1.050 10.100)", "(end 1.050 12.250)");
                }
                if r == "J7" && !block.contains("Samtec_ESW_2x04_klik.wrl") {
                    let ins = "\t\t(model \"${KIPRJMOD}/../nerv.3dshapes/Samtec_ESW_2x04_klik.wrl\" (offset (xyz 0 0 0)) (scale (xyz 1 1 1)) (rotate (xyz 0 0 0)))\n\t)";
                    if let Some(pos) = block.rfind(')') { block.replace_range(pos.., ins); }
                }
                if r == "NERV_SILK_FRONT" {
                    let mut cleaned = String::new();
                    for line in block.lines() {
                        if line.contains("(fp_line") {
                            let nums: Vec<f64> = line.split(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
                                .filter_map(|t| t.parse().ok()).collect();
                            if nums.len() >= 4 {
                                let (x1, y1) = (nums[0] + 42.5, nums[1] + 28.0);
                                if x1 > 69.0 && x1 < 73.5 && y1 > 6.5 && y1 < 9.5 { continue; }
                                if x1 > 73.2 && x1 < 77.5 && y1 > 52.0 && y1 < 53.65 {
                                    cleaned.push_str(&format!(
                                        "\t\t(fp_line (start {:.4} {:.4}) (end {:.4} {:.4}) (stroke (width 0.160) (type solid)) (layer \"F.SilkS\"))\n",
                                        nums[0] + 0.75, nums[1], nums[2] + 0.75, nums[3]
                                    ));
                                    continue;
                                }
                            }
                        }
                        cleaned.push_str(line); cleaned.push('\n');
                    }
                    block = cleaned.trim_end().to_string();
                }
                fp_blocks.push(block);
            }
            "zone" => {
                let mut znet = String::new(); let mut zlayer = String::new();
                let mut zprio = 0u32; let mut zclr = 0.2_f64;
                for ch in list_children(slice, 0, slice.len())? {
                    if ch.head == "net_name" { znet = read_token(slice, ch.start + 1 + 8).0; }
                    if ch.head == "layer" { zlayer = read_token(slice, ch.start + 1 + 5).0; }
                    if ch.head == "priority" { zprio = read_token(slice, ch.start + 1 + 8).0.parse().unwrap_or(0); }
                    if ch.head == "connect_pads" {
                        for cc in list_children(slice, ch.start, ch.end)? {
                            if cc.head == "clearance" { zclr = read_token(slice, cc.start + 1 + 9).0.parse().unwrap_or(0.2); }
                        }
                    }
                }
                zone_blocks.push((znet, zlayer, zprio, zclr, slice.to_string()));
            }
            _ => { header_blocks.push(slice.to_string()); }
        }
    }

    // Build NPTH cutouts & pour ALL 25 zones through vcad_ecad_pcb::copper_pour::fill_zones!
    let mut npth_cutouts: Vec<Vec<Vec2>> = Vec::new();
    for fp in &pcb.footprints {
        for pad in &fp.pads {
            if matches!(pad.pad_type, PadType::NPTH) {
                let wp = fp_pad_world(fp, pad);
                let r = pad.drill.as_ref().map(|d| d.diameter * 0.5).unwrap_or(0.5) + 0.28;
                npth_cutouts.push((0..16).map(|k| {
                    let a = 2.0 * std::f64::consts::PI * (k as f64) / 16.0;
                    Vec2::new(wp.x + r * a.cos(), wp.y + r * a.sin())
                }).collect());
            }
        }
    }
    let board_inset: Vec<Vec2> = rounded_rect_ring(0.35, 0.35, 84.65, 55.65, 1.65, 8);
    let mut bcu_gnd_holes: Vec<Vec<Vec2>> = Vec::new();
    for (zn, zl, _, _, zs) in &zone_blocks {
        if zl == "B.Cu" && zn != "GND" {
            let pts = parse_zone_outline_poly(zs)?;
            if !pts.is_empty() {
                let (mut x0, mut y0, mut x1, mut y1) = (1e9_f64, 1e9_f64, -1e9_f64, -1e9_f64);
                for p in pts { x0 = x0.min(p.x); y0 = y0.min(p.y); x1 = x1.max(p.x); y1 = y1.max(p.y); }
                let m = 0.40;
                bcu_gnd_holes.push(vec![Vec2::new(x0-m,y0-m),Vec2::new(x0-m,y1+m),Vec2::new(x1+m,y1+m),Vec2::new(x1+m,y0-m)]);
            }
        }
    }
    let mut ext_outlines: HashMap<(String, String), Vec<Vec2>> = HashMap::new();
    let mut pour_pcb = pcb.clone();
    pour_pcb.outline.cutouts = npth_cutouts;
    pour_pcb.zones.clear();

    let mut non_fcu_zones: Vec<Zone> = Vec::new();
    let mut fcu_zones: Vec<Zone> = Vec::new();

    for (zn, zl, zprio, zclr, zs) in &zone_blocks {
        let Some(layer) = str_layer(zl) else { continue; };
        let is_keepout = zs.contains("(keepout");
        if is_keepout || zn.is_empty() { continue; }
        let mut outline = if (*zn == "GND" && (zl == "In1.Cu" || zl == "B.Cu")) || (*zn == "VBUS48" && zl == "In3.Cu") || (*zn == "+3V3" && zl == "In4.Cu") {
            board_inset.clone()
        } else {
            let mut pts = parse_zone_outline_poly(zs)?;
            if zl == "F.Cu" && zn == "P3_OUT" {
                let max_y = pts.iter().map(|p| p.y).fold(-1e9_f64, f64::max);
                let max_x = pts.iter().map(|p| p.x).fold(-1e9_f64, f64::max);
                for p in &mut pts {
                    if (p.y - max_y).abs() < 2.5 { p.y += 3.0; }
                    if (p.x - max_x).abs() < 2.0 { p.x = p.x.max(79.80); }
                }
                ext_outlines.insert((zn.clone(), zl.clone()), pts.clone());
            } else if zl == "F.Cu" && zn == "P4_OUT" {
                let max_y = pts.iter().map(|p| p.y).fold(-1e9_f64, f64::max);
                let max_x = pts.iter().map(|p| p.x).fold(-1e9_f64, f64::max);
                for p in &mut pts {
                    if (p.y - max_y).abs() < 2.5 { p.y += 3.0; }
                    if (p.x - max_x).abs() < 2.0 { p.x = p.x.max(79.50); }
                }
                ext_outlines.insert((zn.clone(), zl.clone()), pts.clone());
            }
            pts
        };
        if outline.len() < 3 { continue; }
        if signed_area(&outline) < 0.0 { outline.reverse(); }
        let holes = if *zn == "GND" && zl == "B.Cu" { bcu_gnd_holes.clone() } else { vec![] };
        let clr = if layer == PcbLayer::FCu { 0.35 } else if *zclr >= 0.29 { 0.345 } else if zl == "B.Cu" && zn == "GND" { 0.25 } else { 0.225 };
        let relief = if (*zn == "VBUS48" && zl == "In3.Cu") || (*zn == "GND" && zl == "B.Cu") { ThermalReliefStyle::Relief } else { ThermalReliefStyle::Direct };
        let z = Zone {
            outline, holes, net: zn.clone(), layer, clearance: clr, min_area: 0.05,
            fill_type: ZoneFillType::Solid, thermal_relief: relief,
            thermal_gap: Some(0.30), thermal_spoke_width: Some(0.40), priority: *zprio,
        };
        if layer == PcbLayer::FCu { fcu_zones.push(z); } else { non_fcu_zones.push(z); }
    }

    // Add dedicated high-current In2.Cu + In5.Cu (P3_OUT) + In6.Cu power pours for P3_OUT (J13) and P4_OUT (J14)
    let p3_in2_outline = vec![Vec2::new(65.0, 13.0), Vec2::new(79.8, 13.0), Vec2::new(79.8, 28.5), Vec2::new(65.0, 28.5)];
    let p4_in2_outline = vec![Vec2::new(65.0, 32.0), Vec2::new(81.5, 32.0), Vec2::new(81.5, 46.8), Vec2::new(65.0, 46.8)];
    for &lyr in &[PcbLayer::In2Cu, PcbLayer::In5Cu, PcbLayer::In6Cu] {
        non_fcu_zones.push(Zone {
            outline: p3_in2_outline.clone(), holes: vec![], net: "P3_OUT".into(), layer: lyr,
            clearance: 0.35, min_area: 0.25, fill_type: ZoneFillType::Solid, thermal_relief: ThermalReliefStyle::Direct,
            thermal_gap: Some(0.30), thermal_spoke_width: Some(0.40), priority: 2,
        });
    }
    for &lyr in &[PcbLayer::In2Cu, PcbLayer::In6Cu] {
        non_fcu_zones.push(Zone {
            outline: p4_in2_outline.clone(), holes: vec![], net: "P4_OUT".into(), layer: lyr,
            clearance: 0.35, min_area: 0.25, fill_type: ZoneFillType::Solid, thermal_relief: ThermalReliefStyle::Direct,
            thermal_gap: Some(0.30), thermal_spoke_width: Some(0.40), priority: 2,
        });
    }

    // Pre-fill P3_OUT and P4_OUT across {F.Cu, In2.Cu, In5.Cu, In6.Cu} and stitch overlapping copper regions with 0.45/0.25mm power vias
    {
        let mut pre_pcb = pour_pcb.clone();
        pre_pcb.zones.clear();
        for z in fcu_zones.iter().chain(non_fcu_zones.iter()) {
            if z.net == "P3_OUT" || z.net == "P4_OUT" {
                pre_pcb.zones.push(z.clone());
            }
        }
        let pre_filled = fill_zones(&pre_pcb);
        let other_fcu_outlines: Vec<Vec<Vec2>> = fcu_zones.iter()
            .filter(|z| z.net != "P3_OUT" && z.net != "P4_OUT")
            .map(|z| z.outline.clone())
            .collect();
        for (net_name, x1, y0, y1, src_pt, dst_pt) in &[
            ("P3_OUT", 79.6_f64, 13.2_f64, 28.2_f64, Vec2::new(67.7, 16.5), Vec2::new(73.27, 26.25)),
            ("P4_OUT", 81.2_f64, 32.3_f64, 46.5_f64, Vec2::new(67.7, 35.5), Vec2::new(73.27, 44.25)),
        ] {
            let mut all_polys: Vec<Vec<Vec2>> = Vec::new();
            for fz in &pre_filled {
                if fz.net == *net_name {
                    for p in rings_to_kicad_polygons(&fz.polygons) {
                        all_polys.push(p);
                    }
                }
            }
            // Find candidate 0.45/0.25mm power stitch vias on 0.20mm grid
            let mut cand_vias: Vec<(Vec2, f64, f64, Vec<usize>)> = Vec::new();
            for &(vdia, vdrl, min_sp) in &[(0.45_f64, 0.25_f64, 0.68_f64)] {
                let mut y = *y0;
                while y <= *y1 + 1e-6 {
                    let mut x = 69.5_f64;
                    while x <= *x1 + 1e-6 {
                        let pt = Vec2::new(x, y);
                        if cand_vias.iter().all(|(q, _, _, _)| (q.x - pt.x).hypot(q.y - pt.y) >= min_sp)
                            && !other_fcu_outlines.iter().any(|o| point_in_poly(pt, o))
                            && via_ok(&pcb, pt, vdia, vdrl, net_name, &hv)
                        {
                            let hits: Vec<usize> = all_polys.iter().enumerate()
                                .filter(|(_, poly)| point_in_poly(pt, poly))
                                .map(|(i, _)| i)
                                .collect();
                            if hits.len() >= 2 {
                                cand_vias.push((pt, vdia, vdrl, hits));
                            }
                        }
                        x += 0.20;
                    }
                    y += 0.20;
                }
            }
            // Build connected components of polygons via candidate vias and keep ONLY vias connected to src_pt or dst_pt!
            let mut adj: Vec<Vec<usize>> = vec![vec![]; all_polys.len()];
            for (_, _, _, hits) in &cand_vias {
                for &a in hits { for &b in hits { if a != b { adj[a].push(b); } } }
            }
            let mut reachable = vec![false; all_polys.len()];
            let mut q: std::collections::VecDeque<usize> = std::collections::VecDeque::new();
            for (i, poly) in all_polys.iter().enumerate() {
                if point_in_poly(*src_pt, poly) || point_in_poly(*dst_pt, poly) {
                    reachable[i] = true;
                    q.push_back(i);
                }
            }
            while let Some(u) = q.pop_front() {
                for &v in &adj[u] {
                    if !reachable[v] { reachable[v] = true; q.push_back(v); }
                }
            }
            let mut placed = 0usize;
            for (pt, vdia, vdrl, hits) in &cand_vias {
                if hits.iter().any(|&i| reachable[i]) && via_ok(&pcb, *pt, *vdia, *vdrl, net_name, &hv) {
                    pcb.vias.push(Via {
                        position: *pt, diameter: *vdia, drill: *vdrl,
                        start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: (*net_name).into(),
                        source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through),
                    });
                    placed += 1;
                }
            }
            eprintln!("4f. Multi-layer stitched {} {} 0.45/0.25mm power vias (only SRC/DST connected components)", placed, net_name);
        }
        // Refresh pour_pcb with the newly stitched power vias!
        let saved_cutouts = pour_pcb.outline.cutouts.clone();
        pour_pcb = pcb.clone();
        pour_pcb.outline.cutouts = saved_cutouts;
        pour_pcb.zones.clear();
    }

    // 5a. Pour all non-F.Cu zones in one pass
    pour_pcb.zones = non_fcu_zones;
    eprintln!("5a. Running vcad fill_zones across {} non-F.Cu zones...", pour_pcb.zones.len());
    let mut filled_map: HashMap<(String, String), Vec<Vec<Vec2>>> = HashMap::new();
    for fz in &fill_zones(&pour_pcb) {
        let lyr_s = layer_str(fz.layer).to_string();
        let bridged = rings_to_kicad_polygons(&fz.polygons);
        let kept: Vec<Vec<Vec2>> = if (fz.net == "GND" && fz.layer == PcbLayer::In1Cu) || (fz.net == "VBUS48" && fz.layer == PcbLayer::In3Cu) {
            bridged
        } else if fz.net == "+3V3" && fz.layer == PcbLayer::In4Cu {
            // Keep main +3V3 sheet and any active islands; print their area so we can verify 0 isolated islands
            let mut ks = Vec::new();
            for poly in bridged {
                let area = signed_area(&poly).abs();
                if poly_contains_copper(&poly, &pcb, &fz.net, fz.layer) && area > 2.0 {
                    eprintln!("    In4.Cu +3V3 island area={:.1}mm^2", area);
                    ks.push(poly);
                }
            }
            ks
        } else {
            bridged.into_iter().filter(|poly| poly_contains_copper(poly, &pcb, &fz.net, fz.layer)).collect()
        };
        eprintln!("  filled {:8} on {:6}: {} active polygons", fz.net, lyr_s, kept.len());
        filled_map.insert((fz.net.clone(), lyr_s), kept);
    }

    // 5b. Pour F.Cu zones sequentially (highest priority first), feeding each filled zone's outer rings + perimeter edges
    // as clearance blockers into subsequent F.Cu zones -> mathematically guarantees >= 0.35mm zone-to-zone clearance!
    fcu_zones.sort_by(|a, b| b.priority.cmp(&a.priority));
    eprintln!("5b. Running sequential vcad fill_zones across {} F.Cu zones...", fcu_zones.len());
    let mut fcu_pcb = pour_pcb.clone();
    let mut fcu_block_holes: Vec<Vec<Vec2>> = Vec::new();
    for mut z in fcu_zones {
        z.holes.extend(fcu_block_holes.iter().cloned());
        fcu_pcb.zones = vec![z.clone()];
        let res = fill_zones(&fcu_pcb);
        let mut kept: Vec<Vec<Vec2>> = Vec::new();
        for fz in &res {
            let bridged = rings_to_kicad_polygons(&fz.polygons);
            for poly in bridged {
                if poly_contains_copper(&poly, &pcb, &fz.net, PcbLayer::FCu) {
                    kept.push(poly);
                }
            }
            // Add every filled outer ring (CCW) to fcu_block_holes & perimeter edges as 0.01mm dummy traces
            for ring in &fz.polygons {
                if ring.len() >= 3 && signed_area(ring) > 1e-4 {
                    // Only block using rings that belong to active copper (not discarded floating slivers)
                    if poly_contains_copper(ring, &pcb, &fz.net, PcbLayer::FCu) {
                        fcu_block_holes.push(ring.clone());
                        for k in 0..ring.len() {
                            let a = ring[k]; let b = ring[(k + 1) % ring.len()];
                            if (a.x - b.x).hypot(a.y - b.y) > 1e-4 {
                                fcu_pcb.traces.push(Trace {
                                    start: a, end: b, width: 0.01, layer: PcbLayer::FCu,
                                    net: "__ZONE_CLIP__".into(), source: None,
                                });
                            }
                        }
                    }
                }
            }
        }
        eprintln!("  filled {:8} on F.Cu  : {} active polygons (prio={})", z.net, kept.len(), z.priority);
        filled_map.insert((z.net.clone(), "F.Cu".to_string()), kept);
    }

    // 6. Emit final poured electronics/nerv/place/nerv_card_fin.kicad_pcb!
    let mut out = String::with_capacity(7_000_000);
    out.push_str("(kicad_pcb\n\t(version 20240108)\n\t(generator \"vcad\")\n\t(generator_version \"0.9\")\n");
    for h in &header_blocks {
        if h.starts_with("(version") || h.starts_with("(generator") { continue; }
        out.push('\t'); out.push_str(h); out.push('\n');
    }
    out.push_str("\t(gr_text \"SWD\"\n\t\t(at 67.10 2.75)\n\t\t(layer \"F.SilkS\")\n\t\t(uuid \"a2900000-0000-4000-8000-000000000001\")\n\t\t(effects (font (size 0.65 0.65) (thickness 0.12)))\n\t)\n");
    out.push_str("\t(gr_text \"SHUNT 1-2\\nw/o klik\"\n\t\t(at 75.80 5.85)\n\t\t(layer \"F.SilkS\")\n\t\t(uuid \"00000000-0000-0000-0000-00000000a799\")\n\t\t(effects (font (size 0.52 0.52) (thickness 0.10)))\n\t)\n");
    for fb in &fp_blocks { out.push('\t'); out.push_str(fb); out.push('\n'); }
    for (idx, tr) in pcb.traces.iter().enumerate() {
        let nid = *net_id_map.get(&tr.net).unwrap_or(&0);
        out.push_str(&format!(
            "\t(segment (start {:.4} {:.4}) (end {:.4} {:.4}) (width {:.4}) (layer \"{}\") (net {}) (uuid \"a2300000-0000-4000-8000-{:012x}\"))\n",
            tr.start.x, tr.start.y, tr.end.x, tr.end.y, tr.width, layer_str(tr.layer), nid, idx + 1
        ));
    }
    for (idx, v) in pcb.vias.iter().enumerate() {
        let nid = *net_id_map.get(&v.net).unwrap_or(&0);
        out.push_str(&format!(
            "\t(via (at {:.4} {:.4}) (size {:.4}) (drill {:.4}) (layers \"F.Cu\" \"B.Cu\") (net {}) (uuid \"a2400000-0000-4000-8000-{:012x}\"))\n",
            v.position.x, v.position.y, v.diameter, v.drill, nid, idx + 1
        ));
    }
    for (zn, zl, _, _, zs) in &zone_blocks {
        let nid = *net_id_map.get(zn).unwrap_or(&0);
        let zch = list_children(zs, 0, zs.len())?;
        let mut z_out = String::from("\t(zone\n");
        for c in &zch {
            if c.head == "filled_polygon" { continue; }
            else if c.head == "net" { z_out.push_str(&format!("\t\t(net {})\n", nid)); }
            else if c.head == "polygon" && ext_outlines.contains_key(&(zn.clone(), zl.clone())) {
                z_out.push_str("\t\t(polygon (pts");
                for p in &ext_outlines[&(zn.clone(), zl.clone())] { z_out.push_str(&format!(" (xy {:.4} {:.4})", p.x, p.y)); }
                z_out.push_str("))\n");
            } else {
                z_out.push_str("\t\t"); z_out.push_str(&zs[c.start..c.end]); z_out.push('\n');
            }
        }
        if let Some(polys) = filled_map.get(&(zn.clone(), zl.clone())) {
            for poly in polys {
                z_out.push_str(&format!("\t\t(filled_polygon\n\t\t\t(layer \"{}\")\n\t\t\t(pts\n", zl));
                for pt in poly { z_out.push_str(&format!("\t\t\t\t(xy {:.4} {:.4})\n", pt.x, pt.y)); }
                z_out.push_str("\t\t\t)\n\t\t)\n");
            }
        }
        z_out.push_str("\t)\n");
        out.push_str(&z_out);
    }
    // Emit the high-current In2.Cu + In5.Cu + In6.Cu power pour zones for P3_OUT and P4_OUT
    for (zn, lyr_s, outline, uuid) in &[
        ("P3_OUT", "In2.Cu", &p3_in2_outline, "a2800000-0000-4000-8000-000000000003"),
        ("P4_OUT", "In2.Cu", &p4_in2_outline, "a2800000-0000-4000-8000-000000000004"),
        ("P3_OUT", "In5.Cu", &p3_in2_outline, "a2800000-0000-4000-8000-000000000023"),
        ("P4_OUT", "In5.Cu", &p4_in2_outline, "a2800000-0000-4000-8000-000000000024"),
        ("P3_OUT", "In6.Cu", &p3_in2_outline, "a2800000-0000-4000-8000-000000000013"),
        ("P4_OUT", "In6.Cu", &p4_in2_outline, "a2800000-0000-4000-8000-000000000014"),
    ] {
        let nid = *net_id_map.get(*zn).unwrap_or(&0);
        if let Some(polys) = filled_map.get(&(zn.to_string(), lyr_s.to_string())) {
            if !polys.is_empty() {
                out.push_str(&format!(
                    "\t(zone\n\t\t(net {})\n\t\t(net_name \"{}\")\n\t\t(layer \"{}\")\n\t\t(uuid \"{}\")\n\t\t(hatch edge 0.5)\n\t\t(priority 2)\n\t\t(connect_pads yes (clearance 0.3))\n\t\t(min_thickness 0.25)\n\t\t(filled_areas_thickness no)\n\t\t(fill yes (thermal_gap 0.3) (thermal_bridge_width 0.4))\n\t\t(polygon (pts",
                    nid, zn, lyr_s, uuid
                ));
                for p in *outline { out.push_str(&format!(" (xy {:.4} {:.4})", p.x, p.y)); }
                out.push_str("))\n");
                for poly in polys {
                    out.push_str(&format!("\t\t(filled_polygon\n\t\t\t(layer \"{}\")\n\t\t\t(pts\n", lyr_s));
                    for pt in poly { out.push_str(&format!("\t\t\t\t(xy {:.4} {:.4})\n", pt.x, pt.y)); }
                    out.push_str("\t\t\t)\n\t\t)\n");
                }
                out.push_str("\t)\n");
            }
        }
    }
    out.push_str(")\n");

    let out = out
        .replace("(xy 72.77 4.865)", "(xy 72.77 2.115)")
        .replace("(xy 70.23 4.865)", "(xy 70.23 2.115)")
        .replace("(xy 70.23 6.135)", "(xy 70.23 3.385)")
        .replace("(xy 72.77 6.135)", "(xy 72.77 3.385)");

    fs::write("electronics/nerv/place/nerv_card_fin.kicad_pcb", &out)?;
    fs::write("/tmp/nerv_a2_poured_final.pcb.json", serde_json::to_string(&pcb)?)?;
    eprintln!("Wrote electronics/nerv/place/nerv_card_fin.kicad_pcb ({} bytes)", out.len());
    Ok(())
}
