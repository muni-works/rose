use anyhow::{anyhow, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use vcad_ecad_pcb::copper_pour::fill_zones;
use vcad_ecad_pcb::router::auto::{route_all_with_opts, RouteOptions};
use vcad_ir::ecad::{CopperSource, Footprint, Pad, PadShape, PadType, Pcb, PcbLayer, ThermalReliefStyle, Trace, Via, ViaType, Zone};
use vcad_ir::Vec2;
use vcad_kernel_math::Point2;
use vcad_kernel_sheet::poly2d::{self, Poly};

#[derive(Debug, Clone)]
struct SexpSpan { start: usize, end: usize, head: String }

fn skip_ws(b: &[u8], mut i: usize) -> usize { while i < b.len() && b[i].is_ascii_whitespace() { i += 1; } i }
fn parse_sexp_end(b: &[u8], start: usize) -> Result<usize> {
    let mut i = start + 1; let mut depth = 1usize; let mut in_str = false;
    while i < b.len() {
        let c = b[i];
        if in_str { if c == b'\\' { i += 2; continue; } if c == b'"' { in_str = false; } }
        else { if c == b'"' { in_str = true; } else if c == b'(' { depth += 1; } else if c == b')' { depth -= 1; if depth == 0 { return Ok(i + 1); } } }
        i += 1;
    }
    Err(anyhow!("unterminated sexp at {}", start))
}
fn read_token(s: &str, mut i: usize) -> (String, usize) {
    let b = s.as_bytes(); i = skip_ws(b, i);
    if i >= b.len() { return (String::new(), i); }
    if b[i] == b'"' {
        let mut out = String::new(); i += 1;
        while i < b.len() && b[i] != b'"' { if b[i] == b'\\' && i+1 < b.len() { i += 1; } out.push(b[i] as char); i += 1; }
        return (out, (i + 1).min(b.len()));
    }
    let st = i;
    while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'(' && b[i] != b')' { i += 1; }
    (s[st..i].to_string(), i)
}
fn list_children(s: &str, start: usize, end: usize) -> Result<Vec<SexpSpan>> {
    let b = s.as_bytes(); let mut i = skip_ws(b, start + 1);
    let (_, after_head) = read_token(s, i); i = after_head;
    let mut out = Vec::new();
    while i < end - 1 {
        i = skip_ws(b, i);
        if i >= end - 1 { break; }
        if b[i] == b')' { break; }
        if b[i] == b'(' {
            let e = parse_sexp_end(b, i)?;
            let (head, _) = read_token(s, i + 1);
            out.push(SexpSpan { start: i, end: e, head });
            i = e;
        } else { let (_, next) = read_token(s, i); i = next; }
    }
    Ok(out)
}
fn fp_ref(fp_sexp: &str) -> Result<String> {
    for ch in list_children(fp_sexp, 0, fp_sexp.len())? {
        if ch.head == "property" {
            let (pname, after) = read_token(fp_sexp, ch.start + 1 + "property".len());
            if pname == "Reference" { return Ok(read_token(fp_sexp, after).0); }
        }
    }
    Ok(String::new())
}
fn patch_fp_at(fp_sexp: &str, nx: f64, ny: f64) -> Result<String> {
    for ch in list_children(fp_sexp, 0, fp_sexp.len())? {
        if ch.head == "at" {
            let inner = &fp_sexp[ch.start + 1..ch.end - 1];
            let toks: Vec<&str> = inner.split_whitespace().collect();
            let repl = if toks.len() >= 4 {
                format!("(at {:.4} {:.4} {})", nx, ny, toks[3])
            } else {
                format!("(at {:.4} {:.4})", nx, ny)
            };
            let mut out = fp_sexp.to_string();
            out.replace_range(ch.start..ch.end, &repl);
            return Ok(out);
        }
    }
    Ok(fp_sexp.to_string())
}

fn layer_to_kicad(l: PcbLayer) -> &'static str {
    match l {
        PcbLayer::FCu => "F.Cu", PcbLayer::In1Cu => "In1.Cu", PcbLayer::In2Cu => "In2.Cu",
        PcbLayer::In3Cu => "In3.Cu", PcbLayer::In4Cu => "In4.Cu", PcbLayer::In5Cu => "In5.Cu",
        PcbLayer::In6Cu => "In6.Cu", PcbLayer::BCu => "B.Cu", _ => "F.Cu",
    }
}
fn kicad_to_layer(s: &str) -> Option<PcbLayer> {
    match s {
        "F.Cu" => Some(PcbLayer::FCu), "In1.Cu" => Some(PcbLayer::In1Cu), "In2.Cu" => Some(PcbLayer::In2Cu),
        "In3.Cu" => Some(PcbLayer::In3Cu), "In4.Cu" => Some(PcbLayer::In4Cu), "In5.Cu" => Some(PcbLayer::In5Cu),
        "In6.Cu" => Some(PcbLayer::In6Cu), "B.Cu" => Some(PcbLayer::BCu), _ => None,
    }
}
fn signed_area(pts: &[Vec2]) -> f64 {
    let n = pts.len(); if n < 3 { return 0.0; }
    let mut a = 0.0;
    for i in 0..n { let p = pts[i]; let q = pts[(i+1)%n]; a += p.x*q.y - q.x*p.y; }
    0.5 * a
}
fn pt_in_ring(pt: Vec2, ring: &[Vec2]) -> bool {
    let mut inside = false; let n = ring.len();
    for i in 0..n {
        let a = ring[i]; let b = ring[(i+1)%n];
        if ((a.y > pt.y) != (b.y > pt.y)) && (pt.x < (b.x - a.x)*(pt.y - a.y)/(b.y - a.y) + a.x) { inside = !inside; }
    }
    inside
}
fn poly_to_kicad_single(outer: &[Vec2], holes: &[Vec<Vec2>]) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = outer.to_vec();
    if signed_area(&out) < 0.0 { out.reverse(); }
    if holes.is_empty() { return out; }
    let mut sorted: Vec<Vec<Vec2>> = holes.iter().map(|h| {
        let mut v = h.clone(); if signed_area(&v) > 0.0 { v.reverse(); } v
    }).collect();
    sorted.sort_by(|a, b| {
        let am = a.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        let bm = b.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
        bm.partial_cmp(&am).unwrap()
    });
    for hole in sorted {
        if hole.len() < 3 { continue; }
        let mut best_d = f64::INFINITY; let (mut oi_b, mut hi_b) = (0, 0);
        for (hi, hp) in hole.iter().enumerate() {
            for (oi, op) in out.iter().enumerate() {
                let d = (hp.x - op.x).hypot(hp.y - op.y);
                if d < best_d { best_d = d; oi_b = oi; hi_b = hi; }
            }
        }
        let mut merged = Vec::with_capacity(out.len() + hole.len() + 2);
        merged.extend_from_slice(&out[..=oi_b]);
        for k in 0..=hole.len() { merged.push(hole[(hi_b + k) % hole.len()]); }
        merged.push(out[oi_b]);
        merged.extend_from_slice(&out[oi_b + 1..]);
        out = merged;
    }
    out
}
fn rings_to_kicad_polygons(rings: &[Vec<Vec2>]) -> Vec<Vec<Vec2>> {
    let mut valid: Vec<(Vec<Vec2>, f64)> = rings.iter().filter(|r| r.len() >= 3)
        .map(|r| (r.clone(), signed_area(r).abs())).filter(|(_, a)| *a > 0.02).collect();
    valid.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let n = valid.len();
    let mut parent: Vec<Option<usize>> = vec![None; n];
    for i in 0..n {
        let p = valid[i].0[0];
        for j in (0..i).rev() { if pt_in_ring(p, &valid[j].0) { parent[i] = Some(j); break; } }
    }
    let mut depth = vec![0usize; n];
    for i in 0..n { let mut d = 0; let mut cur = parent[i]; while let Some(p) = cur { d += 1; cur = parent[p]; } depth[i] = d; }
    let mut out = Vec::new();
    for i in 0..n {
        if depth[i] % 2 == 0 {
            let holes: Vec<Vec<Vec2>> = (0..n).filter(|&k| parent[k] == Some(i)).map(|k| valid[k].0.clone()).collect();
            out.push(poly_to_kicad_single(&valid[i].0, &holes));
        }
    }
    out
}
fn rounded_rect_ring(x0: f64, y0: f64, x1: f64, y1: f64, r: f64, segs: usize) -> Vec<Point2> {
    let mut pts = Vec::new();
    let corners = [(x1-r,y0+r,-std::f64::consts::FRAC_PI_2,0.0),(x1-r,y1-r,0.0,std::f64::consts::FRAC_PI_2),
                   (x0+r,y1-r,std::f64::consts::FRAC_PI_2,std::f64::consts::PI),(x0+r,y0+r,std::f64::consts::PI,1.5*std::f64::consts::PI)];
    for (cx,cy,a0,a1) in corners {
        for k in 0..=segs { let a = a0 + (a1-a0)*(k as f64)/(segs as f64); pts.push(Point2::new(cx + r*a.cos(), cy + r*a.sin())); }
    }
    pts
}
fn circle_poly(cx: f64, cy: f64, r: f64, n: usize) -> Poly {
    let outer = (0..n).map(|k| { let a = 2.0*std::f64::consts::PI*(k as f64)/(n as f64); Point2::new(cx+r*a.cos(), cy+r*a.sin()) }).collect();
    Poly { outer, holes: vec![] }
}
fn capsule_poly(ax: f64, ay: f64, bx: f64, by: f64, r: f64) -> Poly {
    let dx = bx - ax; let dy = by - ay; let len = dx.hypot(dy);
    if len < 1e-6 { return circle_poly(ax, ay, r, 16); }
    let ang = dy.atan2(dx); let mut outer = Vec::new();
    for k in 0..=8 { let a = ang - std::f64::consts::FRAC_PI_2 + std::f64::consts::PI*(k as f64)/8.0; outer.push(Point2::new(bx+r*a.cos(), by+r*a.sin())); }
    for k in 0..=8 { let a = ang + std::f64::consts::FRAC_PI_2 + std::f64::consts::PI*(k as f64)/8.0; outer.push(Point2::new(ax+r*a.cos(), ay+r*a.sin())); }
    Poly { outer, holes: vec![] }
}
fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let (abx, aby) = (b.x - a.x, b.y - a.y); let l2 = abx*abx + aby*aby;
    if l2 < 1e-12 { return (p.x - a.x).hypot(p.y - a.y); }
    let t = (((p.x - a.x)*abx + (p.y - a.y)*aby) / l2).clamp(0.0, 1.0);
    (p.x - (a.x + t*abx)).hypot(p.y - (a.y + t*aby))
}
fn pad_rad(pad: &Pad) -> f64 {
    match pad.shape {
        PadShape::Circle { diameter } => diameter * 0.5,
        PadShape::Rect { width, height }
        | PadShape::Oval { width, height }
        | PadShape::RoundRect { width, height, .. } => width.max(height) * 0.5,
        _ => 0.5,
    }
}
fn fp_pad_world(fp: &Footprint, pad: &Pad) -> Vec2 {
    let th = fp.rotation.to_radians();
    let (c, s) = (th.cos(), th.sin());
    Vec2::new(fp.position.x + pad.position.x*c - pad.position.y*s, fp.position.y + pad.position.x*s + pad.position.y*c)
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
            if vertices.is_empty() {
                (lx.hypot(ly) - 0.5).max(0.0)
            } else {
                // Exact point-in-polygon + min edge distance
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
        _ => (lx.hypot(ly) - 0.5).max(0.0),
    };
    if drill_r > 0.0 {
        shape_d.min((lx.hypot(ly) - drill_r).max(0.0))
    } else {
        shape_d
    }
}
fn pad_dist_seg(fp: &Footprint, pad: &Pad, a: Vec2, b: Vec2) -> f64 {
    let len = (b.x - a.x).hypot(b.y - a.y);
    let steps = ((len / 0.15).ceil() as usize).clamp(2, 40);
    let mut best = f64::INFINITY;
    for k in 0..=steps {
        let t = (k as f64) / (steps as f64);
        let p = Vec2::new(a.x + t * (b.x - a.x), a.y + t * (b.y - a.y));
        let d = pad_dist_pt(fp, pad, p);
        if d < best { best = d; if best <= 0.0 { return 0.0; } }
    }
    best
}
fn parse_zone_outline_poly(zs: &str) -> Result<Vec<Vec2>> {
    let mut pts = Vec::new();
    for ch in list_children(zs, 0, zs.len())? {
        if ch.head == "polygon" {
            for s in list_children(zs, ch.start, ch.end)? {
                if s.head == "pts" {
                    for xy in list_children(zs, s.start, s.end)? {
                        let inner = &zs[xy.start+1..xy.end-1];
                        let mut it = inner.split_whitespace(); let _ = it.next();
                        if let (Some(xs), Some(ys)) = (it.next(), it.next()) {
                            if let (Ok(x), Ok(y)) = (xs.parse::<f64>(), ys.parse::<f64>()) { pts.push(Vec2::new(x, y)); }
                        }
                    }
                }
            }
        }
    }
    Ok(pts)
}

#[derive(Clone)]
struct AnchorPt { pos: Vec2, layer: PcbLayer, is_tht: bool, is_pad: bool }

fn fine_pitch_tip(fp: &Footprint, pad: &Pad) -> Option<Vec2> {
    if matches!(pad.pad_type, PadType::THT | PadType::NPTH) { return None; }
    let (w, h) = match pad.shape {
        PadShape::Rect { width, height } | PadShape::Oval { width, height } | PadShape::RoundRect { width, height, .. } => (width, height),
        _ => return None,
    };
    if w.min(h) > 0.36 || w.max(h) < 0.70 { return None; }
    let wp = fp_pad_world(fp, pad);
    let dx = wp.x - fp.position.x;
    let dy = wp.y - fp.position.y;
    // Push outward along the pad's long axis away from footprint center
    let ang = (fp.rotation + pad.rotation).to_radians();
    let (ux, uy, half_len) = if w >= h { (ang.cos(), ang.sin(), w * 0.5) } else { (-ang.sin(), ang.cos(), h * 0.5) };
    let sign = if dx * ux + dy * uy >= 0.0 { 1.0 } else { -1.0 };
    let ext = half_len + 0.18;
    Some(Vec2::new(wp.x + sign * ux * ext, wp.y + sign * uy * ext))
}

fn add_npth_blockers(work: &mut Pcb) {
    let mut blk_idx = 0usize;
    let mut extras = Vec::new();
    for fp in &work.footprints {
        for p in &fp.pads {
            if matches!(p.pad_type, PadType::NPTH) {
                let d = p.drill.as_ref().map(|dr| dr.diameter).unwrap_or(1.0);
                let wp = fp_pad_world(fp, p);
                blk_idx += 1;
                extras.push(Footprint {
                    reference: format!("__NPTH_{}", blk_idx),
                    value: "".into(), footprint_name: "".into(),
                    position: wp, rotation: 0.0, front: true,
                    pads: vec![Pad {
                        number: "1".into(),
                        pad_type: PadType::THT,
                        shape: PadShape::Circle { diameter: d + 0.48 },
                        position: Vec2::new(0.0, 0.0), rotation: 0.0,
                        drill: Some(vcad_ir::ecad::DrillSpec { diameter: d + 0.26, oval: false, oval_height: None }),
                        net: Some(format!("__NPTH_NET_{}", blk_idx)),
                        layers: vec![PcbLayer::FCu, PcbLayer::In2Cu, PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::BCu],
                    }],
                    graphics: vec![], model_3d: None, properties: Default::default(),
                });
            }
        }
    }
    work.footprints.extend(extras);
}

fn dsu_find(p: &mut [usize], mut i: usize) -> usize {
    while p[i] != i { p[i] = p[p[i]]; i = p[i]; } i
}
fn dsu_union(p: &mut [usize], a: usize, b: usize) {
    let (ra, rb) = (dsu_find(p, a), dsu_find(p, b));
    if ra != rb { p[ra] = rb; }
}

// Compute disconnected pad-bearing islands for `net` and return up to 5 diverse anchor pairs per MST bridge.
fn compute_net_bridges(pcb: &Pcb, net: &str) -> Vec<Vec<(AnchorPt, AnchorPt)>> {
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
        for j in (i+1)..nt {
            if trs[i].layer != trs[j].layer { continue; }
            let tol = (trs[i].width + trs[j].width) * 0.25 + 0.02;
            if seg_dist(trs[i].start, trs[j].start, trs[j].end) <= tol
                || seg_dist(trs[i].end, trs[j].start, trs[j].end) <= tol
                || seg_dist(trs[j].start, trs[i].start, trs[i].end) <= tol
                || seg_dist(trs[j].end, trs[i].start, trs[i].end) <= tol {
                dsu_union(&mut parent, np + i, np + j);
            }
        }
    }
    for vi in 0..nv {
        let vp = vs[vi].position;
        let vr = vs[vi].diameter * 0.5 + 0.02;
        for ti in 0..nt {
            if seg_dist(vp, trs[ti].start, trs[ti].end) <= vr + trs[ti].width * 0.25 {
                dsu_union(&mut parent, np + nt + vi, np + ti);
            }
        }
        for vj in (vi+1)..nv {
            if (vp.x - vs[vj].position.x).hypot(vp.y - vs[vj].position.y) <= vr + vs[vj].diameter * 0.5 {
                dsu_union(&mut parent, np + nt + vi, np + nt + vj);
            }
        }
    }
    for pi in 0..np {
        let (fp, pad, _pp, pl, ptht) = pads[pi];
        for ti in 0..nt {
            if !ptht && trs[ti].layer != pl { continue; }
            if pad_dist_seg(fp, pad, trs[ti].start, trs[ti].end) <= trs[ti].width * 0.5 + 0.01 {
                dsu_union(&mut parent, pi, np + ti);
            }
        }
        for vi in 0..nv {
            if pad_dist_pt(fp, pad, vs[vi].position) <= vs[vi].diameter * 0.5 + 0.01 {
                dsu_union(&mut parent, pi, np + nt + vi);
            }
        }
    }

    let mut pad_roots: HashSet<usize> = HashSet::new();
    for pi in 0..np { pad_roots.insert(dsu_find(&mut parent, pi)); }
    if pad_roots.len() <= 1 { return vec![]; }

    let mut anchors: HashMap<usize, Vec<AnchorPt>> = HashMap::new();
    for pi in 0..np {
        let r = dsu_find(&mut parent, pi);
        anchors.entry(r).or_default().push(AnchorPt { pos: pads[pi].2, layer: pads[pi].3, is_tht: pads[pi].4, is_pad: true });
    }
    for vi in 0..nv {
        let r = dsu_find(&mut parent, np + nt + vi);
        if pad_roots.contains(&r) {
            anchors.entry(r).or_default().push(AnchorPt { pos: vs[vi].position, layer: PcbLayer::FCu, is_tht: true, is_pad: false });
        }
    }
    for ti in 0..nt {
        let r = dsu_find(&mut parent, np + ti);
        if pad_roots.contains(&r) && !matches!(trs[ti].layer, PcbLayer::In1Cu | PcbLayer::In3Cu) {
            anchors.entry(r).or_default().push(AnchorPt { pos: trs[ti].start, layer: trs[ti].layer, is_tht: false, is_pad: false });
            anchors.entry(r).or_default().push(AnchorPt { pos: trs[ti].end, layer: trs[ti].layer, is_tht: false, is_pad: false });
        }
    }

    let roots: Vec<usize> = pad_roots.into_iter().collect();
    let k = roots.len();
    let mut in_tree = vec![false; k];
    in_tree[0] = true;
    let mut bridges = Vec::new();
    for _ in 1..k {
        let mut best_d = f64::INFINITY;
        let mut best_ij: Option<(usize, usize)> = None;
        for i in 0..k {
            if !in_tree[i] { continue; }
            for j in 0..k {
                if in_tree[j] { continue; }
                for a in &anchors[&roots[i]] {
                    for b in &anchors[&roots[j]] {
                        let d = (a.pos.x - b.pos.x).hypot(a.pos.y - b.pos.y);
                        if d < best_d { best_d = d; best_ij = Some((i, j)); }
                    }
                }
            }
        }
        if let Some((bi, bj)) = best_ij {
            in_tree[bj] = true;
            let mut cands: Vec<(f64, AnchorPt, AnchorPt)> = Vec::new();
            for a in &anchors[&roots[bi]] {
                for b in &anchors[&roots[bj]] {
                    let d = (a.pos.x - b.pos.x).hypot(a.pos.y - b.pos.y);
                    // Small preference for FCu/BCu/THT over inner-layer anchors so outer/THT are tried early too
                    let pen = if a.is_tht || matches!(a.layer, PcbLayer::FCu | PcbLayer::BCu) { 0.0 } else { 0.4 }
                            + if b.is_tht || matches!(b.layer, PcbLayer::FCu | PcbLayer::BCu) { 0.0 } else { 0.4 };
                    cands.push((d + pen, a.clone(), b.clone()));
                }
            }
            cands.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
            let mut picked: Vec<(AnchorPt, AnchorPt)> = Vec::new();
            for (_, a, b) in cands {
                let dup = picked.iter().any(|(pa, pb)|
                    (pa.pos.x - a.pos.x).hypot(pa.pos.y - a.pos.y) < 0.35 && pa.layer == a.layer &&
                    (pb.pos.x - b.pos.x).hypot(pb.pos.y - b.pos.y) < 0.35 && pb.layer == b.layer
                );
                if !dup {
                    picked.push((a, b));
                    if picked.len() >= 5 { break; }
                }
            }
            bridges.push(picked);
        }
    }
    bridges
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let skip_pours = args.iter().any(|a| a == "--skip-pours");
    let pour_from = args.windows(2).find(|w| w[0] == "--pour-from").map(|w| w[1].clone());
    let mut pcb: Pcb = serde_json::from_str(&fs::read_to_string(
        pour_from.as_deref().unwrap_or("/tmp/nerv_a2_assembled.pcb.json")
    )?)?;
    // Enforce fab-legal rules matching KiCad board setup
    pcb.rules.default_rules.via_diameter = 0.40;
    pcb.rules.default_rules.via_drill = 0.20;
    pcb.rules.edge_clearance = 0.35;
    pcb.rules.min_drill = 0.20;
    eprintln!("Loaded Rev A2 PCB: {} fps, {} traces, {} vias", pcb.footprints.len(), pcb.traces.len(), pcb.vias.len());

    let moves: Vec<(&str, f64, f64)> = vec![
        ("J13", 73.27, 26.25), ("J14", 73.27, 44.25), ("J6",  71.50,  2.75),
        // Channel row at y = 31.00 strictly between J13 (30.00) and J14 (32.00) with C504 included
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

    if pour_from.is_none() {
    let mut old_moved_pads: Vec<(Vec2, String, bool)> = Vec::new();
    let mut new_moved_pads: Vec<(Vec2, f64, String, bool, bool)> = Vec::new();
    let mut touched_nets: HashSet<String> = HashSet::new();

    for fp in &mut pcb.footprints {
        if let Some(&(nx, ny)) = move_map.get(fp.reference.as_str()) {
            let is_front = fp.front;
            for p in &fp.pads {
                let wp = fp_pad_world(fp, p);
                let net = p.net.clone().unwrap_or_default();
                if !net.is_empty() { touched_nets.insert(net.clone()); }
                old_moved_pads.push((wp, net, matches!(p.pad_type, PadType::THT | PadType::NPTH)));
            }
            fp.position = Vec2::new(nx, ny);
            for p in &fp.pads {
                let wp = fp_pad_world(fp, p);
                new_moved_pads.push((wp, pad_rad(p), p.net.clone().unwrap_or_default(), matches!(p.pad_type, PadType::THT | PadType::NPTH), is_front));
            }
        }
    }

    let plane_nets: HashSet<&str> = ["GND", "VBUS48", "+3V3", "+5V", "VIN_RAW", "VIN_F", "VIN", "VIN_S", "P1_OUT", "P2_OUT", "P3_OUT", "P4_OUT", "P5_OUT"].into_iter().collect();

    let moved_fps_snap: Vec<Footprint> = pcb.footprints.iter().filter(|f| moves.iter().any(|m| m.0 == f.reference)).cloned().collect();
    let pad_hits_trace = |tr: &Trace| -> bool {
        for fp in &moved_fps_snap {
            for pad in &fp.pads {
                let pnet = pad.net.as_deref().unwrap_or("");
                if !pnet.is_empty() && pnet == tr.net { continue; }
                let is_tht = matches!(pad.pad_type, PadType::THT | PadType::NPTH);
                let layer_match = is_tht || (fp.front && tr.layer == PcbLayer::FCu) || (!fp.front && tr.layer == PcbLayer::BCu);
                if !layer_match { continue; }
                let margin = if matches!(pad.pad_type, PadType::NPTH) { 0.38 } else { 0.22 };
                if pad_dist_seg(fp, pad, tr.start, tr.end) < tr.width * 0.5 + margin { return true; }
            }
        }
        false
    };
    let pad_hits_via = |v: &Via| -> bool {
        for fp in &moved_fps_snap {
            for pad in &fp.pads {
                let pnet = pad.net.as_deref().unwrap_or("");
                if !pnet.is_empty() && pnet == v.net { continue; }
                let margin = if matches!(pad.pad_type, PadType::NPTH) { 0.40 } else { 0.24 };
                if pad_dist_pt(fp, pad, v.position) < v.diameter * 0.5 + margin { return true; }
            }
        }
        false
    };

    // SURGICAL RIP-UP ONLY: strip ONLY colliding traces/vias and the immediate pad-contact stub on old moved pads.
    // KEEP intact trunks right up to the moved region so trunk-to-pad bridges are tiny (1-5 mm)!
    let (tb, vb) = (pcb.traces.len(), pcb.vias.len());
    pcb.traces.retain(|tr| {
        if pad_hits_trace(tr) {
            if !plane_nets.contains(tr.net.as_str()) { touched_nets.insert(tr.net.clone()); }
            return false;
        }
        for (op, onet, _) in &old_moved_pads {
            if *onet == tr.net && ((tr.start.x - op.x).hypot(tr.start.y - op.y) < 0.35 || (tr.end.x - op.x).hypot(tr.end.y - op.y) < 0.35) {
                return false;
            }
        }
        true
    });
    pcb.vias.retain(|v| {
        if pad_hits_via(v) {
            if !plane_nets.contains(v.net.as_str()) { touched_nets.insert(v.net.clone()); }
            return false;
        }
        true
    });
    eprintln!("Minimal surgical strip: -{} traces, -{} vias", tb - pcb.traces.len(), vb - pcb.vias.len());

    // Helper: check if a straight trace segment from a -> b on `layer` for `net` is 100% clear of ALL diff-net pads, vias, traces!
    let is_seg_clear = |pcb: &Pcb, a: Vec2, b: Vec2, width: f64, layer: PcbLayer, net: &str, clr: f64| -> bool {
        let hw = width * 0.5;
        for tr in &pcb.traces {
            if tr.layer != layer || tr.net == net { continue; }
            for k in 0..=10 {
                let t = (k as f64) / 10.0;
                let p = Vec2::new(a.x + t*(b.x-a.x), a.y + t*(b.y-a.y));
                if seg_dist(p, tr.start, tr.end) < hw + tr.width*0.5 + clr { return false; }
            }
        }
        for v in &pcb.vias {
            if v.net == net { continue; }
            if seg_dist(v.position, a, b) < hw + v.diameter*0.5 + clr { return false; }
        }
        for fp in &pcb.footprints {
            for pad in &fp.pads {
                let pnet = pad.net.as_deref().unwrap_or("");
                if pnet == net { continue; }
                let is_tht = matches!(pad.pad_type, PadType::THT | PadType::NPTH);
                let lmatch = is_tht || (fp.front && layer == PcbLayer::FCu) || (!fp.front && layer == PcbLayer::BCu);
                if !lmatch { continue; }
                if pad_dist_seg(fp, pad, a, b) < hw + clr { return false; }
            }
        }
        true
    };
    let is_via_clear = |pcb: &Pcb, p: Vec2, net: &str| -> bool {
        if p.x < 1.2 || p.x > 83.8 || p.y < 1.2 || p.y > 54.8 { return false; }
        if p.x > 69.9 && p.x < 73.1 && p.y > 1.8 && p.y < 3.7 { return false; }
        for v in &pcb.vias {
            let min_d = if v.net == net { 0.52 } else { 0.62 };
            if (v.position.x - p.x).hypot(v.position.y - p.y) < min_d { return false; }
        }
        for tr in &pcb.traces {
            if tr.net == net { continue; }
            if seg_dist(p, tr.start, tr.end) < 0.20 + tr.width*0.5 + 0.16 { return false; }
        }
        for fp in &pcb.footprints {
            for pad in &fp.pads {
                let has_cu = pad.drill.is_some() || pad.layers.iter().any(|l| matches!(l, PcbLayer::FCu | PcbLayer::BCu));
                if !has_cu { continue; }
                let pnet = pad.net.as_deref().unwrap_or("");
                let min_d = if pnet == net && !matches!(pad.pad_type, PadType::THT | PadType::NPTH) { 0.12 } else { 0.46 };
                if pad_dist_pt(fp, pad, p) < min_d { return false; }
            }
        }
        true
    };

    // Pre-fanout fine-pitch pads on moved footprints (like U13 0.50mm pitch) AND U21 disconnected pins so router starts clear of 0.20mm pad alleys!
    let mut fanouts_added = 0usize;
    for fp_idx in 0..pcb.footprints.len() {
        let fp = pcb.footprints[fp_idx].clone();
        if !moves.iter().any(|m| m.0 == fp.reference) && fp.reference != "U21" { continue; }
        let layer = if fp.front { PcbLayer::FCu } else { PcbLayer::BCu };
        for pad in &fp.pads {
            let net = match &pad.net { Some(n) if !n.is_empty() => n.clone(), _ => continue };
            if let Some(tip) = fine_pitch_tip(&fp, pad) {
                let wp = fp_pad_world(&fp, pad);
                // Skip if pad already has a trace attached
                let has_tr = pcb.traces.iter().any(|t| t.net == net && t.layer == layer && pad_dist_seg(&fp, pad, t.start, t.end) <= t.width * 0.5 + 0.02);
                if has_tr { continue; }
                let w_stub = if net == "VBUS48" { 0.15 } else { 0.12 };
                // Check clearance to other-net copper at tip (allow inside own pad's alley since straight outward!)
                let mut ok = true;
                for v in &pcb.vias {
                    if v.net != net && seg_dist(v.position, wp, tip) < w_stub*0.5 + v.diameter*0.5 + 0.12 { ok = false; break; }
                }
                if ok {
                    for tr in &pcb.traces {
                        if tr.layer == layer && tr.net != net && seg_dist(tip, tr.start, tr.end) < w_stub*0.5 + tr.width*0.5 + 0.12 { ok = false; break; }
                    }
                }
                if ok {
                    pcb.traces.push(Trace { start: wp, end: tip, width: w_stub, layer, net, source: Some(CopperSource::Autoroute) });
                    fanouts_added += 1;
                }
            }
        }
    }
    eprintln!("Added {} fine-pitch outward fanout stubs", fanouts_added);

    // Stitch moved SMD plane pads (GND, +3V3, VBUS48) with 100% collision-checked stubs + 0.45/0.25 vias!
    let mut plane_vias_added = 0;
    let mut missed_plane_pads: Vec<(String, Vec2, PcbLayer, String)> = Vec::new();
    for &(rname, _, _) in &moves {
        let fp = match pcb.footprints.iter().find(|f| f.reference == rname) { Some(f) => f.clone(), None => continue };
        let layer = if fp.front { PcbLayer::FCu } else { PcbLayer::BCu };
        for pad in &fp.pads {
            if matches!(pad.pad_type, PadType::THT | PadType::NPTH) { continue; }
            let net = match &pad.net { Some(n) if !n.is_empty() => n.clone(), _ => continue };
            if !matches!(net.as_str(), "GND" | "+3V3" | "VBUS48") { continue; }
            if net == "GND" && !fp.front { continue; }
            let wp = fp_pad_world(&fp, pad);
            if pcb.vias.iter().any(|v| v.net == net && pad_dist_pt(&fp, pad, v.position) <= v.diameter * 0.5 + 0.01) {
                continue;
            }
            let mut found = None;
            'search: for dist_i in 3..=25 {
                let d = dist_i as f64 * 0.16;
                for ang_i in 0..32 {
                    let a = (ang_i as f64) * std::f64::consts::PI / 16.0;
                    let vp = Vec2::new(wp.x + d*a.cos(), wp.y + d*a.sin());
                    if is_via_clear(&pcb, vp, &net) && is_seg_clear(&pcb, wp, vp, 0.18, layer, &net, 0.15) {
                        found = Some(vp); break 'search;
                    }
                }
            }
            if let Some(vp) = found {
                pcb.traces.push(Trace { start: wp, end: vp, width: 0.18, layer, net: net.clone(), source: Some(CopperSource::Autoroute) });
                pcb.vias.push(Via { position: vp, diameter: 0.40, drill: 0.20, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: net.clone(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
                plane_vias_added += 1;
            } else {
                missed_plane_pads.push((format!("{}.{}", rname, pad.number), wp, layer, net));
            }
        }
    }
    eprintln!("Added {} collision-free plane vias; {} plane pads need routed stitch: {:?}", plane_vias_added, missed_plane_pads.len(), missed_plane_pads.iter().map(|x| &x.0).collect::<Vec<_>>());

    // Route any missed plane pad to nearest of top-6 same-net vias using vcad single-bridge!
    let mut failed_plane_bridges: Vec<(String, Vec2, PcbLayer, Vec2)> = Vec::new();
    for (label, wp, layer, net) in missed_plane_pads {
        let mut cands: Vec<(f64, Vec2)> = pcb.vias.iter()
            .filter(|v| v.net == net)
            .map(|v| ((v.position.x - wp.x).hypot(v.position.y - wp.y), v.position))
            .collect();
        cands.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let mut done = false;
        for (ci, (best_d, vp)) in cands.into_iter().take(6).enumerate() {
            let tag = format!("__PL_{}_{}", label.replace('.', "_"), ci);
            let start_pt = if let Some((rf, pn)) = label.split_once('.') {
                pcb.footprints.iter().find(|f| f.reference == rf)
                    .and_then(|f| f.pads.iter().find(|p| p.number == pn).and_then(|p| fine_pitch_tip(f, p)))
                    .unwrap_or(wp)
            } else { wp };
            let mut work = pcb.clone();
            work.zones.clear();
            add_npth_blockers(&mut work);
            work.footprints.push(Footprint {
                reference: format!("__PA_{}", label), value: "".into(), footprint_name: "".into(),
                position: start_pt, rotation: 0.0, front: layer == PcbLayer::FCu,
                pads: vec![Pad { number: "1".into(), pad_type: PadType::SMD, shape: PadShape::Circle { diameter: 0.15 }, position: Vec2::new(0.0,0.0), rotation: 0.0, drill: None, net: Some(tag.clone()), layers: vec![layer] }],
                graphics: vec![], model_3d: None, properties: Default::default(),
            });
            work.footprints.push(Footprint {
                reference: format!("__PB_{}", label), value: "".into(), footprint_name: "".into(),
                position: vp, rotation: 0.0, front: true,
                pads: vec![Pad { number: "1".into(), pad_type: PadType::THT, shape: PadShape::Circle { diameter: 0.40 }, position: Vec2::new(0.0,0.0), rotation: 0.0, drill: Some(vcad_ir::ecad::DrillSpec { diameter: 0.20, oval: false, oval_height: None }), net: Some(tag.clone()), layers: vec![PcbLayer::FCu, PcbLayer::BCu] }],
                graphics: vec![], model_3d: None, properties: Default::default(),
            });
            if let Some((rf, pn)) = label.split_once('.') {
                for fp in &mut work.footprints {
                    if fp.reference == rf { fp.pads.retain(|p| p.number != pn); }
                }
            }
            if let Some(hv_list) = work.rules.net_class_assignments.get_mut("HV") {
                if hv_list.iter().any(|n| n == &net) { hv_list.push(tag.clone()); }
            }
            work.vias.retain(|v| !((v.position.x - vp.x).hypot(v.position.y - vp.y) < 0.05 && v.net == net));
            for tr in &mut work.traces { if tr.net == net { tr.net = tag.clone(); } }
            for v in &mut work.vias { if v.net == net { v.net = tag.clone(); } }
            let mut opts = RouteOptions { through_vias_only: true, effort: 5.0, no_route_layers: vec![PcbLayer::In1Cu, PcbLayer::In3Cu], ..Default::default() };
            opts.pour_policy.pour_power_rails = false;
            let res = route_all_with_opts(&work, 0.15, &[tag.clone()], &opts);
            if res.unrouted_nets.is_empty() && (!res.traces.is_empty() || !res.vias.is_empty()) {
                eprintln!("  plane bridge {} ({} -> via#{} dist {:.2}mm): 100%, +{}t/+{}v", label, net, ci, best_d, res.traces.len(), res.vias.len());
                for t in &res.traces { pcb.traces.push(Trace { start: t.start, end: t.end, width: t.width, layer: t.layer, net: net.clone(), source: Some(CopperSource::Autoroute) }); }
                for v in &res.vias { pcb.vias.push(Via { position: v.position, diameter: 0.40, drill: 0.20, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: net.clone(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) }); }
                done = true;
                break;
            }
        }
        if !done {
            eprintln!("  plane bridge {} ({}): deferring to joint PathFinder batch", label, net);
            if let Some(vp) = pcb.vias.iter().filter(|v| v.net == net).min_by(|a,b| ((a.position.x-wp.x).hypot(a.position.y-wp.y)).partial_cmp(&((b.position.x-wp.x).hypot(b.position.y-wp.y))).unwrap()).map(|v| v.position) {
                let sp = label.split_once('.').and_then(|(rf,pn)| pcb.footprints.iter().find(|f| f.reference == rf).and_then(|f| f.pads.iter().find(|p| p.number == pn).and_then(|p| fine_pitch_tip(f, p)))).unwrap_or(wp);
                failed_plane_bridges.push((net, sp, layer, vp));
            }
        }
    }

    // TRUNK-TO-PAD BRIDGING for ALL disconnected signal nets!
    let mut all_sig_nets: Vec<String> = pcb.footprints.iter()
        .flat_map(|f| f.pads.iter().filter_map(|p| p.net.clone()))
        .filter(|n| !n.is_empty() && !plane_nets.contains(n.as_str()))
        .collect::<HashSet<_>>().into_iter().collect();
    all_sig_nets.sort();

    for (round, (w, eff)) in [(0.15_f64, 3.0_f64), (0.12_f64, 5.0_f64)].into_iter().enumerate().map(|(i,x)| (i+1, x)) {
        let mut pending: Vec<(String, Vec<(AnchorPt, AnchorPt)>)> = Vec::new();
        for net in &all_sig_nets {
            for cands in compute_net_bridges(&pcb, net) {
                pending.push((net.clone(), cands));
            }
        }
        eprintln!("Round {} @ {:.2}mm: {} disconnected signal bridges", round, w, pending.len());
        if pending.is_empty() { break; }

        let mut routed_cnt = 0;
        let mut still_fail = Vec::new();
        for (bi, (net, cands)) in pending.into_iter().enumerate() {
            let mut ok = false;
            let try_limit = if round == 1 { 2 } else { 4 };
            for (ci, (a, b)) in cands.iter().take(try_limit).enumerate() {
                let dist = (a.pos.x - b.pos.x).hypot(a.pos.y - b.pos.y);
                let direct_layer = if a.layer == b.layer { Some(a.layer) }
                    else if a.is_tht { Some(b.layer) }
                    else if b.is_tht { Some(a.layer) } else { None };
                if dist < 4.5 {
                    if let Some(dl) = direct_layer {
                        if !matches!(dl, PcbLayer::In1Cu | PcbLayer::In3Cu)
                            && is_seg_clear(&pcb, a.pos, b.pos, w, dl, &net, 0.14) {
                            pcb.traces.push(Trace { start: a.pos, end: b.pos, width: w, layer: dl, net: net.clone(), source: Some(CopperSource::Autoroute) });
                            ok = true; break;
                        }
                    }
                }
                if dist < 0.30 {
                    if is_via_clear(&pcb, a.pos, &net) {
                        pcb.vias.push(Via { position: a.pos, diameter: 0.40, drill: 0.20, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: net.clone(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
                        ok = true; break;
                    }
                    'vring: for ri in 1..=10 {
                        let r = ri as f64 * 0.14;
                        for ai in 0..24 {
                            let th = (ai as f64) * std::f64::consts::PI / 12.0;
                            let vp = Vec2::new(a.pos.x + r * th.cos(), a.pos.y + r * th.sin());
                            if is_via_clear(&pcb, vp, &net)
                                && (a.is_tht || is_seg_clear(&pcb, a.pos, vp, w, a.layer, &net, 0.13))
                                && (b.is_tht || is_seg_clear(&pcb, b.pos, vp, w, b.layer, &net, 0.13)) {
                                if !a.is_tht { pcb.traces.push(Trace { start: a.pos, end: vp, width: w, layer: a.layer, net: net.clone(), source: Some(CopperSource::Autoroute) }); }
                                if !b.is_tht { pcb.traces.push(Trace { start: b.pos, end: vp, width: w, layer: b.layer, net: net.clone(), source: Some(CopperSource::Autoroute) }); }
                                pcb.vias.push(Via { position: vp, diameter: 0.40, drill: 0.20, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: net.clone(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
                                ok = true; break 'vring;
                            }
                        }
                    }
                    if ok { break; }
                }
                let tag = format!("__BR_{}_{}_{}", round, bi, ci);
                let mut work = pcb.clone();
                work.zones.clear();
                add_npth_blockers(&mut work);
                for fp in &mut work.footprints {
                    let fpc = fp.clone();
                    for p in &mut fp.pads {
                        if p.net.as_deref() == Some(net.as_str()) {
                            let near_ab = pad_dist_pt(&fpc, p, a.pos) < 0.15 || pad_dist_pt(&fpc, p, b.pos) < 0.15;
                            p.net = Some(if near_ab { tag.clone() } else { format!("__BLK_{}", net) });
                        }
                    }
                }
                for tr in &mut work.traces { if tr.net == net { tr.net = tag.clone(); } }
                for v in &mut work.vias { if v.net == net { v.net = tag.clone(); } }
                let mk_pad = |ap: &AnchorPt| Pad {
                    number: "1".into(),
                    pad_type: if ap.is_tht { PadType::THT } else { PadType::SMD },
                    shape: PadShape::Circle { diameter: if ap.is_tht { 0.40 } else { 0.16 } },
                    position: Vec2::new(0.0, 0.0), rotation: 0.0,
                    drill: if ap.is_tht { Some(vcad_ir::ecad::DrillSpec { diameter: 0.20, oval: false, oval_height: None }) } else { None },
                    net: Some(tag.clone()),
                    layers: if ap.is_tht { vec![PcbLayer::FCu, PcbLayer::BCu] } else { vec![ap.layer] },
                };
                work.footprints.push(Footprint { reference: format!("__BA_{}_{}", bi, ci), value: "".into(), footprint_name: "".into(), position: a.pos, rotation: 0.0, front: a.layer == PcbLayer::FCu, pads: vec![mk_pad(a)], graphics: vec![], model_3d: None, properties: Default::default() });
                work.footprints.push(Footprint { reference: format!("__BB_{}_{}", bi, ci), value: "".into(), footprint_name: "".into(), position: b.pos, rotation: 0.0, front: b.layer == PcbLayer::FCu, pads: vec![mk_pad(b)], graphics: vec![], model_3d: None, properties: Default::default() });
                if let Some(hv_list) = work.rules.net_class_assignments.get_mut("HV") {
                    if hv_list.iter().any(|n| n == &net) { hv_list.push(tag.clone()); }
                }
                let mut opts = RouteOptions {
                    through_vias_only: true,
                    effort: eff,
                    no_route_layers: vec![PcbLayer::In1Cu, PcbLayer::In3Cu],
                    ..Default::default()
                };
                opts.pour_policy.pour_power_rails = false;
                let res = route_all_with_opts(&work, w, &[tag.clone()], &opts);
                if res.unrouted_nets.is_empty() && (!res.traces.is_empty() || !res.vias.is_empty()) {
                    for t in &res.traces { pcb.traces.push(Trace { start: t.start, end: t.end, width: t.width, layer: t.layer, net: net.clone(), source: Some(CopperSource::Autoroute) }); }
                    for v in &res.vias { pcb.vias.push(Via { position: v.position, diameter: 0.40, drill: 0.20, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: net.clone(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) }); }
                    ok = true; break;
                }
            }
            if ok { routed_cnt += 1; }
            else {
                let d0 = cands.first().map(|(a,b)| (a.pos.x-b.pos.x).hypot(a.pos.y-b.pos.y)).unwrap_or(0.0);
                still_fail.push(format!("{}({:.1}mm)", net, d0));
            }
        }
        eprintln!("  Round {} routed {}/{}; remaining: {:?}", round, routed_cnt, routed_cnt + still_fail.len(), still_fail);
        if still_fail.is_empty() { break; }
    }

    // MONOTONIC SURGICAL RATCHET for remaining hard bridges:
    // For each remaining bridge:
    //   (a) Try 16-direction escape stubs from trapped anchors (0.25..0.90mm) into open cells.
    //   (b) Try ripping ONLY the 1..N closest blocking signal nets near a/b (and midpoint) and jointly routing [bridge + victims];
    //       ACCEPT ONLY when res.unrouted_nets.is_empty() (strictly reduces unconnected count, NEVER breaks a victim!).
    for (r_pass, (w_r, max_v, rip_r, eff_r)) in [
        (0.12_f64, 2usize, 1.2_f64, 3.5_f64),
        (0.10_f64, 4usize, 1.8_f64, 4.5_f64),
    ].into_iter().enumerate() {
        let mut hard: Vec<(String, Vec<(AnchorPt, AnchorPt)>)> = Vec::new();
        for net in &all_sig_nets {
            for cands in compute_net_bridges(&pcb, net) {
                hard.push((net.clone(), cands));
            }
        }
        eprintln!("Ratchet pass {} @ {:.2}mm (max_v={}): {} remaining bridges", r_pass + 1, w_r, max_v, hard.len());
        if hard.is_empty() { break; }

        let mut solved = 0usize;
        let mut still = Vec::new();
        for (bi, (net, cands)) in hard.into_iter().enumerate() {
            let mut ok = false;

            // (a) Escape-stub probe on pass 0: if a or b is tight, try adding a clean 0.25..0.85mm stub to an open cell and routing from there!
            if r_pass <= 1 {
                'esc: for (ci, (a, b)) in cands.iter().take(2).enumerate() {
                    let find_esc = |ap: &AnchorPt| -> Vec<Vec2> {
                        let mut pts = vec![ap.pos];
                        if ap.is_tht { return pts; }
                        for &r in &[0.35_f64, 0.65_f64, 0.95_f64] {
                            for ai in 0..8 {
                                let th = (ai as f64) * std::f64::consts::PI / 4.0;
                                let p = Vec2::new(ap.pos.x + r * th.cos(), ap.pos.y + r * th.sin());
                                if p.x > 1.0 && p.x < 84.0 && p.y > 1.0 && p.y < 55.0
                                    && is_seg_clear(&pcb, ap.pos, p, w_r, ap.layer, &net, 0.13) {
                                    pts.push(p);
                                    if pts.len() >= 4 { return pts; }
                                }
                            }
                        }
                        pts
                    };
                    let ea = find_esc(a);
                    let eb = find_esc(b);
                    for (ia, &pa) in ea.iter().enumerate() {
                        for (ib, &pb) in eb.iter().enumerate() {
                            if ia == 0 && ib == 0 { continue; }
                            let tag = format!("__ESC_{}_{}_{}_{}", bi, ci, ia, ib);
                            let mut work = pcb.clone();
                            work.zones.clear();
                            add_npth_blockers(&mut work);
                            for fp in &mut work.footprints {
                                let fpc = fp.clone();
                                for p in &mut fp.pads {
                                    if p.net.as_deref() == Some(net.as_str()) {
                                        let near_ab = pad_dist_pt(&fpc, p, pa) < 0.15 || pad_dist_pt(&fpc, p, pb) < 0.15
                                            || pad_dist_pt(&fpc, p, a.pos) < 0.15 || pad_dist_pt(&fpc, p, b.pos) < 0.15;
                                        p.net = Some(if near_ab { tag.clone() } else { format!("__BLK_{}", net) });
                                    }
                                }
                            }
                            for tr in &mut work.traces { if tr.net == net { tr.net = tag.clone(); } }
                            for v in &mut work.vias { if v.net == net { v.net = tag.clone(); } }
                            if let Some(hv_list) = work.rules.net_class_assignments.get_mut("HV") {
                                if hv_list.iter().any(|n| n == &net) { hv_list.push(tag.clone()); }
                            }
                            let mk = |pos: Vec2, ap: &AnchorPt| Pad {
                                number: "1".into(),
                                pad_type: if ap.is_tht { PadType::THT } else { PadType::SMD },
                                shape: PadShape::Circle { diameter: if ap.is_tht { 0.40 } else { 0.14 } },
                                position: Vec2::new(0.0, 0.0), rotation: 0.0,
                                drill: if ap.is_tht { Some(vcad_ir::ecad::DrillSpec { diameter: 0.20, oval: false, oval_height: None }) } else { None },
                                net: Some(tag.clone()),
                                layers: if ap.is_tht { vec![PcbLayer::FCu, PcbLayer::BCu] } else { vec![ap.layer] },
                            };
                            work.footprints.push(Footprint { reference: "__EA".into(), value: "".into(), footprint_name: "".into(), position: pa, rotation: 0.0, front: a.layer == PcbLayer::FCu, pads: vec![mk(pa, a)], graphics: vec![], model_3d: None, properties: Default::default() });
                            work.footprints.push(Footprint { reference: "__EB".into(), value: "".into(), footprint_name: "".into(), position: pb, rotation: 0.0, front: b.layer == PcbLayer::FCu, pads: vec![mk(pb, b)], graphics: vec![], model_3d: None, properties: Default::default() });
                            let mut opts = RouteOptions { through_vias_only: true, effort: 3.0, negotiation_rounds: 3, use_push_shove: true, no_route_layers: vec![PcbLayer::In1Cu, PcbLayer::In3Cu], ..Default::default() };
                            opts.pour_policy.pour_power_rails = false;
                            let res = route_all_with_opts(&work, w_r, &[tag.clone()], &opts);
                            if res.unrouted_nets.is_empty() && (!res.traces.is_empty() || !res.vias.is_empty()) {
                                if ia > 0 { pcb.traces.push(Trace { start: a.pos, end: pa, width: w_r, layer: a.layer, net: net.clone(), source: Some(CopperSource::Autoroute) }); }
                                if ib > 0 { pcb.traces.push(Trace { start: b.pos, end: pb, width: w_r, layer: b.layer, net: net.clone(), source: Some(CopperSource::Autoroute) }); }
                                for t in &res.traces { pcb.traces.push(Trace { start: t.start, end: t.end, width: t.width, layer: t.layer, net: net.clone(), source: Some(CopperSource::Autoroute) }); }
                                for v in &res.vias { pcb.vias.push(Via { position: v.position, diameter: 0.40, drill: 0.20, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: net.clone(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) }); }
                                eprintln!("    [esc] routed {}!", net);
                                ok = true; break 'esc;
                            }
                        }
                    }
                }
            }

            // (b) Surgical 1..max_v local-victim rip-up + joint PathFinder routing!
            if !ok {
                for (a, b) in cands.iter().take(2) {
                    // Find closest blocking signal traces near a, b, and segment a-b!
                    let mut bscore: HashMap<String, f64> = HashMap::new();
                    for tr in &pcb.traces {
                        if tr.net == net || plane_nets.contains(tr.net.as_str()) { continue; }
                        let mid = Vec2::new((tr.start.x + tr.end.x)*0.5, (tr.start.y + tr.end.y)*0.5);
                        let da = seg_dist(a.pos, tr.start, tr.end);
                        let db = seg_dist(b.pos, tr.start, tr.end);
                        let dm = seg_dist(mid, a.pos, b.pos);
                        let d = da.min(db).min(dm + 0.35);
                        if d < rip_r {
                            let e = bscore.entry(tr.net.clone()).or_insert(99.0);
                            if d < *e { *e = d; }
                        }
                    }
                    let mut blks: Vec<(String, f64)> = bscore.into_iter().collect();
                    blks.sort_by(|x, y| x.1.partial_cmp(&y.1).unwrap());
                    let victims: Vec<String> = blks.into_iter().take(max_v).map(|x| x.0).collect();
                    if victims.is_empty() { continue; }

                    let saved_t = pcb.traces.clone();
                    let saved_v = pcb.vias.clone();
                    let vset: HashSet<&str> = victims.iter().map(|s| s.as_str()).collect();
                    pcb.traces.retain(|tr| {
                        if !vset.contains(tr.net.as_str()) { return true; }
                        let mid = Vec2::new((tr.start.x + tr.end.x)*0.5, (tr.start.y + tr.end.y)*0.5);
                        seg_dist(a.pos, tr.start, tr.end) > rip_r + 0.4
                            && seg_dist(b.pos, tr.start, tr.end) > rip_r + 0.4
                            && seg_dist(mid, a.pos, b.pos) > rip_r
                    });
                    pcb.vias.retain(|v| {
                        if !vset.contains(v.net.as_str()) { return true; }
                        (v.position.x - a.pos.x).hypot(v.position.y - a.pos.y) > rip_r * 0.8
                            && (v.position.x - b.pos.x).hypot(v.position.y - b.pos.y) > rip_r * 0.8
                    });

                    // Build tiny joint work PCB for [net + ripped victims]
                    let mut work = pcb.clone();
                    work.zones.clear();
                    add_npth_blockers(&mut work);
                    let mut tags = Vec::new();
                    let mut prio = Vec::new();
                    let mut t2n: HashMap<String, String> = HashMap::new();
                    let mut all_pairs: Vec<(String, bool, Vec<(AnchorPt, AnchorPt)>)> = vec![(net.clone(), true, vec![(a.clone(), b.clone())])];
                    for vn in &victims {
                        let vbs: Vec<(AnchorPt, AnchorPt)> = compute_net_bridges(&pcb, vn).into_iter().filter_map(|c| c.into_iter().next()).collect();
                        if !vbs.is_empty() { all_pairs.push((vn.clone(), false, vbs)); }
                    }
                    for (ti, (rn, is_p, pairs)) in all_pairs.into_iter().enumerate() {
                        let tag = format!("__RT_{}_{}_{}", r_pass, bi, ti);
                        t2n.insert(tag.clone(), rn.clone());
                        tags.push(tag.clone());
                        if is_p { prio.push(tag.clone()); }
                        for fp in &mut work.footprints {
                            let fpc = fp.clone();
                            for p in &mut fp.pads {
                                if p.net.as_deref() == Some(rn.as_str()) {
                                    let near_any = pairs.iter().any(|(pa, pb)| pad_dist_pt(&fpc, p, pa.pos) < 0.15 || pad_dist_pt(&fpc, p, pb.pos) < 0.15);
                                    p.net = Some(if near_any { tag.clone() } else { format!("__BLK_{}", rn) });
                                }
                            }
                        }
                        for tr in &mut work.traces { if tr.net == rn { tr.net = tag.clone(); } }
                        for v in &mut work.vias { if v.net == rn { v.net = tag.clone(); } }
                        if let Some(hv_list) = work.rules.net_class_assignments.get_mut("HV") {
                            if hv_list.iter().any(|n| n == &rn) { hv_list.push(tag.clone()); }
                        }
                        for (pi, (pa, pb)) in pairs.iter().enumerate() {
                            for (si, ap) in [pa, pb].iter().enumerate() {
                                let pad = Pad {
                                    number: "1".into(),
                                    pad_type: if ap.is_tht { PadType::THT } else { PadType::SMD },
                                    shape: PadShape::Circle { diameter: if ap.is_tht { 0.40 } else { 0.15 } },
                                    position: Vec2::new(0.0, 0.0), rotation: 0.0,
                                    drill: if ap.is_tht { Some(vcad_ir::ecad::DrillSpec { diameter: 0.20, oval: false, oval_height: None }) } else { None },
                                    net: Some(tag.clone()),
                                    layers: if ap.is_tht { vec![PcbLayer::FCu, PcbLayer::BCu] } else { vec![ap.layer] },
                                };
                                work.footprints.push(Footprint { reference: format!("__R_{}_{}_{}", ti, pi, si), value: "".into(), footprint_name: "".into(), position: ap.pos, rotation: 0.0, front: ap.layer == PcbLayer::FCu, pads: vec![pad], graphics: vec![], model_3d: None, properties: Default::default() });
                            }
                        }
                    }
                    let mut opts = RouteOptions {
                        through_vias_only: true,
                        negotiation_rounds: 6,
                        use_push_shove: true,
                        priority_nets: prio,
                        effort: eff_r,
                        no_route_layers: vec![PcbLayer::In1Cu, PcbLayer::In3Cu],
                        ..Default::default()
                    };
                    opts.pour_policy.pour_power_rails = false;
                    let res = route_all_with_opts(&work, w_r, &tags, &opts);
                    if res.unrouted_nets.is_empty() {
                        for t in &res.traces {
                            if let Some(rn) = t2n.get(&t.net) {
                                pcb.traces.push(Trace { start: t.start, end: t.end, width: t.width, layer: t.layer, net: rn.clone(), source: Some(CopperSource::Autoroute) });
                            }
                        }
                        for v in &res.vias {
                            if let Some(rn) = t2n.get(&v.net) {
                                pcb.vias.push(Via { position: v.position, diameter: 0.40, drill: 0.20, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: rn.clone(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
                            }
                        }
                        eprintln!("    [ratchet] routed {} with victims {:?}!", net, victims);
                        ok = true;
                        break;
                    } else {
                        pcb.traces = saved_t;
                        pcb.vias = saved_v;
                    }
                }
            }
            if ok { solved += 1; } else { still.push(net); }
        }
        eprintln!("  Ratchet pass {} solved {}/{}; remaining: {:?}", r_pass + 1, solved, solved + still.len(), still);
        if still.is_empty() { break; }
    }

    // Safe per-net prune_dangling_copper: restore any net if vcad's 0.05mm pad-center check would disconnect a real pad!
    let mut pruned = pcb.clone();
    let (pt, pv) = vcad_ecad_pcb::drc::prune_dangling_copper(&mut pruned);
    let mut restored_nets = 0usize;
    for net in &all_sig_nets {
        if compute_net_bridges(&pruned, net).len() > compute_net_bridges(&pcb, net).len() {
            pruned.traces.retain(|t| t.net != *net);
            pruned.vias.retain(|v| v.net != *net);
            pruned.traces.extend(pcb.traces.iter().filter(|t| t.net == *net).cloned());
            pruned.vias.extend(pcb.vias.iter().filter(|v| v.net == *net).cloned());
            restored_nets += 1;
        }
    }
    pcb = pruned;
    eprintln!("vcad prune_dangling_copper: -{} traces, -{} vias (restored {} pad-edge nets)", pt, pv, restored_nets);
    }

    // Write KiCad PCB (exact same S-expression emitter!)
    let orig_kicad = fs::read_to_string("/tmp/nerv_card_fin.pre_conn_fix.kicad_pcb")?;
    let top_spans = list_children(&orig_kicad, 0, orig_kicad.len())?;
    let mut net_id_map: BTreeMap<String, u32> = BTreeMap::new();
    let mut header_blocks: Vec<String> = Vec::new();
    let mut fp_blocks: Vec<String> = Vec::new();
    let mut zone_blocks: Vec<(String, String, String)> = Vec::new();
    let mut npth_cutouts: Vec<Vec<Vec2>> = Vec::new();

    for sp in &top_spans {
        let slice = &orig_kicad[sp.start..sp.end];
        match sp.head.as_str() {
            "net" => {
                let (nid_s, after) = read_token(orig_kicad.as_str(), sp.start + 1 + 3);
                let (nname, _) = read_token(orig_kicad.as_str(), after);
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
                for ch in list_children(slice, 0, slice.len())? {
                    if ch.head == "net_name" { znet = read_token(slice, ch.start + 1 + 8).0; }
                    if ch.head == "layer" { zlayer = read_token(slice, ch.start + 1 + 5).0; }
                }
                zone_blocks.push((znet, zlayer, slice.to_string()));
            }
            _ => { header_blocks.push(slice.to_string()); }
        }
    }

    let mut filled_map: HashMap<(String, String), Vec<Vec<Vec2>>> = HashMap::new();
    let mut extended_local_outlines: HashMap<String, Vec<Vec2>> = HashMap::new();
    for (zn, zl, zs) in &zone_blocks {
        if zl == "F.Cu" && (zn == "P3_OUT" || zn == "P4_OUT") {
            let mut pts = parse_zone_outline_poly(zs)?;
            let max_y = pts.iter().map(|p| p.y).fold(-1e9_f64, f64::max);
            for p in &mut pts { if (p.y - max_y).abs() < 2.5 { p.y += 3.0; } }
            extended_local_outlines.insert(zn.clone(), pts);
        }
    }
    for fp in &pcb.footprints {
        for pad in &fp.pads {
            if matches!(pad.pad_type, PadType::NPTH) {
                let wp = fp_pad_world(fp, pad);
                let r = pad.drill.as_ref().map(|d| d.diameter * 0.5).unwrap_or(0.5) + 0.25;
                npth_cutouts.push((0..16).map(|k| {
                    let a = 2.0*std::f64::consts::PI*(k as f64)/16.0;
                    Vec2::new(wp.x + r*a.cos(), wp.y + r*a.sin())
                }).collect());
            }
        }
    }

    if !skip_pours {
        let board_inset_vec2: Vec<Vec2> = rounded_rect_ring(0.35, 0.35, 84.65, 55.65, 1.65, 8)
            .into_iter().map(|p| Vec2::new(p.x, p.y)).collect();
        let mut bcu_gnd_holes: Vec<Vec<Vec2>> = Vec::new();
        for (zn, zl, zs) in &zone_blocks {
            if zl == "B.Cu" && zn != "GND" {
                let pts = parse_zone_outline_poly(zs)?;
                if !pts.is_empty() {
                    let (mut x0, mut y0, mut x1, mut y1) = (1e9_f64, 1e9_f64, -1e9_f64, -1e9_f64);
                    for p in pts { x0 = x0.min(p.x); y0 = y0.min(p.y); x1 = x1.max(p.x); y1 = y1.max(p.y); }
                    let m = 0.38;
                    bcu_gnd_holes.push(vec![Vec2::new(x0-m,y0-m),Vec2::new(x0-m,y1+m),Vec2::new(x1+m,y1+m),Vec2::new(x1+m,y0-m)]);
                }
            }
        }
        let mut pour_pcb = pcb.clone();
        pour_pcb.outline.cutouts = npth_cutouts.clone();
        pour_pcb.zones = vec![
            Zone { outline: board_inset_vec2.clone(), holes: vec![], net: "GND".into(), layer: PcbLayer::In1Cu, clearance: 0.22, min_area: 0.05, fill_type: vcad_ir::ecad::ZoneFillType::Solid, thermal_relief: ThermalReliefStyle::Direct, thermal_gap: Some(0.30), thermal_spoke_width: Some(0.40), priority: 0 },
            Zone { outline: board_inset_vec2.clone(), holes: vec![], net: "VBUS48".into(), layer: PcbLayer::In3Cu, clearance: 0.22, min_area: 0.05, fill_type: vcad_ir::ecad::ZoneFillType::Solid, thermal_relief: ThermalReliefStyle::Relief, thermal_gap: Some(0.30), thermal_spoke_width: Some(0.40), priority: 0 },
            Zone { outline: board_inset_vec2.clone(), holes: vec![], net: "+3V3".into(), layer: PcbLayer::In4Cu, clearance: 0.22, min_area: 0.05, fill_type: vcad_ir::ecad::ZoneFillType::Solid, thermal_relief: ThermalReliefStyle::Direct, thermal_gap: Some(0.30), thermal_spoke_width: Some(0.40), priority: 4 },
            Zone { outline: board_inset_vec2.clone(), holes: bcu_gnd_holes, net: "GND".into(), layer: PcbLayer::BCu, clearance: 0.25, min_area: 0.10, fill_type: vcad_ir::ecad::ZoneFillType::Solid, thermal_relief: ThermalReliefStyle::Relief, thermal_gap: Some(0.30), thermal_spoke_width: Some(0.40), priority: 0 },
        ];
        for (zn, pts) in &extended_local_outlines {
            pour_pcb.zones.push(Zone {
                outline: pts.clone(), holes: vec![], net: zn.clone(), layer: PcbLayer::FCu,
                clearance: 0.28, min_area: 0.05, fill_type: vcad_ir::ecad::ZoneFillType::Solid,
                thermal_relief: ThermalReliefStyle::Direct, thermal_gap: Some(0.30), thermal_spoke_width: Some(0.40), priority: 1,
            });
        }
        eprintln!("Running vcad fill_zones...");
        let filled = fill_zones(&pour_pcb);
        for fz in &filled {
            let bridged = rings_to_kicad_polygons(&fz.polygons);
            eprintln!("  filled {} on {}: {} polygons", fz.net, layer_to_kicad(fz.layer), bridged.len());
            filled_map.insert((fz.net.clone(), layer_to_kicad(fz.layer).to_string()), bridged);
        }
    }

    let clip_local = |znet: &str, zlayer_str: &str, zs: &str| -> Result<Vec<Vec<Vec2>>> {
        let zlayer = kicad_to_layer(zlayer_str).ok_or_else(|| anyhow!("bad layer"))?;
        let outline = parse_zone_outline_poly(zs)?;
        if outline.len() < 3 { return Ok(vec![]); }
        let mut base = Poly { outer: outline.iter().map(|p| Point2::new(p.x, p.y)).collect(), holes: vec![] };
        if signed_area(&outline) < 0.0 { base.outer.reverse(); }
        let clr = 0.28;
        let (mut x0, mut y0, mut x1, mut y1) = (1e9_f64, 1e9_f64, -1e9_f64, -1e9_f64);
        for p in &outline { x0 = x0.min(p.x); y0 = y0.min(p.y); x1 = x1.max(p.x); y1 = y1.max(p.y); }
        let mut clips: Vec<Poly> = Vec::new();
        for tr in &pcb.traces {
            if tr.net == znet || tr.layer != zlayer { continue; }
            let r = tr.width * 0.5 + clr;
            if tr.start.x.max(tr.end.x)+r < x0 || tr.start.x.min(tr.end.x)-r > x1 || tr.start.y.max(tr.end.y)+r < y0 || tr.start.y.min(tr.end.y)-r > y1 { continue; }
            clips.push(capsule_poly(tr.start.x, tr.start.y, tr.end.x, tr.end.y, r));
        }
        for v in &pcb.vias {
            if v.net == znet { continue; }
            let r = v.diameter * 0.5 + clr;
            if v.position.x+r < x0 || v.position.x-r > x1 || v.position.y+r < y0 || v.position.y-r > y1 { continue; }
            clips.push(circle_poly(v.position.x, v.position.y, r, 16));
        }
        for fp in &pcb.footprints {
            for pad in &fp.pads {
                let pnet = pad.net.as_deref().unwrap_or("");
                if pnet == znet { continue; }
                let is_tht = matches!(pad.pad_type, PadType::THT | PadType::NPTH);
                let lmatch = is_tht || (fp.front && zlayer == PcbLayer::FCu) || (!fp.front && zlayer == PcbLayer::BCu);
                if !lmatch { continue; }
                let wp = fp_pad_world(fp, pad);
                let rad = pad_rad(pad) + clr;
                if wp.x+rad < x0 || wp.x-rad > x1 || wp.y+rad < y0 || wp.y-rad > y1 { continue; }
                clips.push(circle_poly(wp.x, wp.y, rad, 16));
            }
        }
        for cut in &npth_cutouts {
            clips.push(Poly::new(cut.iter().map(|v| Point2::new(v.x, v.y)).collect()));
        }
        let res = if clips.is_empty() { vec![base] } else { poly2d::difference(&[base], &clips) };
        let mut rings: Vec<Vec<Vec2>> = Vec::new();
        for p in res {
            if p.area() < 0.02 { continue; }
            rings.push(p.outer.into_iter().map(|q| Vec2::new(q.x, q.y)).collect());
            for h in p.holes { rings.push(h.into_iter().map(|q| Vec2::new(q.x, q.y)).collect()); }
        }
        Ok(rings_to_kicad_polygons(&rings))
    };

    let mut out = String::new();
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
            tr.start.x, tr.start.y, tr.end.x, tr.end.y, tr.width, layer_to_kicad(tr.layer), nid, idx + 1
        ));
    }
    for (idx, v) in pcb.vias.iter().enumerate() {
        let nid = *net_id_map.get(&v.net).unwrap_or(&0);
        out.push_str(&format!(
            "\t(via (at {:.4} {:.4}) (size {:.4}) (drill {:.4}) (layers \"F.Cu\" \"B.Cu\") (net {}) (uuid \"a2400000-0000-4000-8000-{:012x}\"))\n",
            v.position.x, v.position.y, v.diameter, v.drill, nid, idx + 1
        ));
    }
    for (zn, zl, zs) in &zone_blocks {
        let nid = *net_id_map.get(zn).unwrap_or(&0);
        let zch = list_children(zs, 0, zs.len())?;
        let mut z_out = String::from("\t(zone\n");
        for c in &zch {
            if c.head == "filled_polygon" { continue; }
            else if c.head == "net" { z_out.push_str(&format!("\t\t(net {})\n", nid)); }
            else if c.head == "polygon" && zl == "F.Cu" && extended_local_outlines.contains_key(zn) {
                z_out.push_str("\t\t(polygon (pts");
                for p in &extended_local_outlines[zn] { z_out.push_str(&format!(" (xy {:.4} {:.4})", p.x, p.y)); }
                z_out.push_str("))\n");
            } else {
                z_out.push_str("\t\t"); z_out.push_str(&zs[c.start..c.end]); z_out.push('\n');
            }
        }
        let polys = if skip_pours { vec![] }
            else if let Some(p) = filled_map.get(&(zn.clone(), zl.clone())) { p.clone() }
            else { clip_local(zn, zl, zs)? };
        for poly in polys {
            z_out.push_str(&format!("\t\t(filled_polygon\n\t\t\t(layer \"{}\")\n\t\t\t(pts\n", zl));
            for pt in poly { z_out.push_str(&format!("\t\t\t\t(xy {:.4} {:.4})\n", pt.x, pt.y)); }
            z_out.push_str("\t\t\t)\n\t\t)\n");
        }
        z_out.push_str("\t)\n");
        out.push_str(&z_out);
    }
    out.push_str(")\n");

    let out_path = if skip_pours { "/tmp/nerv_conn_nopour.kicad_pcb" } else { "electronics/nerv/place/nerv_card_fin.kicad_pcb" };
    let out = out.replace("(xy 72.77 4.865)", "(xy 72.77 2.115)").replace("(xy 70.23 4.865)", "(xy 70.23 2.115)").replace("(xy 70.23 6.135)", "(xy 70.23 3.385)").replace("(xy 72.77 6.135)", "(xy 72.77 3.385)");
    fs::write(out_path, &out)?;
    fs::write("/tmp/nerv_a2_conn_fixed.pcb.json", serde_json::to_string(&pcb)?)?;
    eprintln!("Wrote {} ({} bytes)", out_path, out.len());
    Ok(())
}
