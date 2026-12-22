use anyhow::Result;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use vcad_ir::ecad::{CopperSource, Footprint, Pad, PadShape, PadType, Pcb, PcbLayer, Trace, Via, ViaType};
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
fn via_blame(pcb: &Pcb, p: Vec2, net: &str, hv: &HashSet<String>) -> Option<(f64, String)> {
    let is_hv = hv.contains(net);
    let vr = 0.175_f64; let vdr = 0.075_f64; // board standard 0.35/0.15 via (from nerv_card_fin.kicad_pro)
    let mut worst: Option<(f64, String)> = None;
    let mut upd = |deficit: f64, msg: String| {
        if deficit > 0.0 && worst.as_ref().map(|w| deficit > w.0).unwrap_or(true) { worst = Some((deficit, msg)); }
    };
    for v in &pcb.vias {
        let same = v.net == net;
        let hole_req = v.drill * 0.5 + vdr + 0.260;
        let clr = if is_hv || hv.contains(&v.net) { 0.205 } else { 0.105 };
        let req = if same { hole_req } else { (vr + v.diameter * 0.5 + clr).max(hole_req) };
        let d = (p.x - v.position.x).hypot(p.y - v.position.y);
        if d < req { upd(req - d, format!("VIA[{}]@({:.2},{:.2})", v.net, v.position.x, v.position.y)); }
    }
    for tr in &pcb.traces {
        if tr.net == net { continue; }
        let clr = if is_hv || hv.contains(&tr.net) { 0.205 } else { 0.105 };
        let req = (vr + tr.width * 0.5 + clr).max(vdr + tr.width * 0.5 + 0.195);
        let d = seg_dist(p, tr.start, tr.end);
        if d < req { upd(req - d, format!("TR[{}][{}]@({:.2},{:.2})-({:.2},{:.2})", tr.net, layer_str(tr.layer), tr.start.x, tr.start.y, tr.end.x, tr.end.y)); }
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
            let req = if is_tht || is_npth { (0.34_f64).max(vr + clr) } else { (vr + clr).max(vdr + 0.198_f64) };
            let d = pad_dist_pt(fp, pad, p);
            if d < req { upd(req - d, format!("PAD[{}.{}({})]", fp.reference, pad.number, pnet)); }
        }
    }
    worst
}
fn via_ok(pcb: &Pcb, p: Vec2, net: &str, hv: &HashSet<String>) -> bool {
    via_blame(pcb, p, net, hv).is_none()
}

fn add_poly(pcb: &mut Pcb, pts: &[Vec2], w: f64, layer: PcbLayer, net: &str, hv: &HashSet<String>) -> bool {
    for k in 0..(pts.len() - 1) {
        if !seg_ok(pcb, pts[k], pts[k + 1], w, layer, net, hv) {
            eprintln!("  FAIL {} {:?} ({:.2},{:.2})->({:.2},{:.2})", net, layer, pts[k].x, pts[k].y, pts[k+1].x, pts[k+1].y);
            return false;
        }
    }
    for k in 0..(pts.len() - 1) {
        pcb.traces.push(Trace { start: pts[k], end: pts[k + 1], width: w, layer, net: net.into(), source: Some(CopperSource::Autoroute) });
    }
    true
}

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
fn parse_first_quoted(s: &str) -> Option<String> { let a = s.find('"')? + 1; let b = s[a..].find('"')? + a; Some(s[a..b].to_string()) }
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
                let mut parts = inner.splitn(3, char::is_whitespace); let _ = parts.next();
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
    Ok(())
}

fn main() -> Result<()> {
    let mut pcb: Pcb = serde_json::from_str(&fs::read_to_string("/tmp/nerv_a2_finished5.pcb.json")?)?;
    let hv: HashSet<String> = pcb.rules.net_class_assignments.get("HV").cloned().unwrap_or_default().into_iter().collect();

    // 1. Delete the dead Y4_OSC1 orphan stub (VIA (70.371, 27.491) + its 2 F.Cu traces)
    let bt = pcb.traces.len(); let bv = pcb.vias.len();
    pcb.traces.retain(|t| !(t.net == "Y4_OSC1" && t.layer == PcbLayer::FCu && t.start.y > 27.0));
    pcb.vias.retain(|v| !(v.net == "Y4_OSC1" && v.position.y > 27.0));
    eprintln!("1. Y4_OSC1 dead stub removed: -{}t/-{}v", bt - pcb.traces.len(), bv - pcb.vias.len());

    // 2. Relocate VIA[PHY_VDDIO]@(67.50, 19.50) out of the 1.00mm corridor between C84 (x<=67.05) and C503.1 (x>=68.05)
    //    so P3_SRC drops straight down x=67.55 -> VIA(67.40, 20.90) -> Q23.2!
    {
        // Check if VIA[PHY_VDDIO]@(67.50, 19.50) can slide to a clean spot on In2.Cu & In6.Cu (e.g. near (66.00, 19.20) or (65.70, 19.50) which ALREADY has a PHY_VDDIO via!)
        // Wait: (65.70, 19.50) ALREADY has VIA[PHY_VDDIO]! Let's remove VIA(67.50, 19.50) and reroute its 2 stubs (In6.Cu (67.2,19.2) & In2.Cu (65.5,17.5)) to VIA(65.70, 19.50)!
        let old_v = Vec2::new(67.50, 19.50);
        let alt_v = Vec2::new(65.70, 19.50);
        // Save snapshot in case needed
        let mut pcb2 = pcb.clone();
        pcb2.vias.retain(|v| !(v.net == "PHY_VDDIO" && (v.position.x - old_v.x).hypot(v.position.y - old_v.y) < 0.05));
        pcb2.traces.retain(|t| !(t.net == "PHY_VDDIO" && (
            (t.start.x - old_v.x).hypot(t.start.y - old_v.y) < 0.05 || (t.end.x - old_v.x).hypot(t.end.y - old_v.y) < 0.05
        )));
        // Reconnect In6.Cu (66.0, 19.2) -> alt_v (65.70, 19.50) and In2.Cu (65.5, 17.5) -> alt_v (65.70, 19.50) via 0.05mm 2D BFS!
        let bfs_2d = |p_pcb: &Pcb, a: Vec2, b: Vec2, lyr: PcbLayer, net: &str| -> Option<Vec<Vec2>> {
            let (gx0, gy0, gstep, gnx, gny) = (63.5_f64, 16.5_f64, 0.05_f64, 100usize, 80usize);
            let mut par = vec![usize::MAX; gnx * gny];
            let mut q = std::collections::VecDeque::new();
            let sx = ((a.x - gx0) / gstep).round() as usize;
            let sy = ((a.y - gy0) / gstep).round() as usize;
            if sx >= gnx || sy >= gny { return None; }
            let si = sy * gnx + sx; par[si] = si; q.push_back((sx, sy));
            while let Some((ix, iy)) = q.pop_front() {
                let p = Vec2::new(gx0 + ix as f64 * gstep, gy0 + iy as f64 * gstep);
                if (p.x - b.x).hypot(p.y - b.y) < 0.25 && seg_ok(p_pcb, p, b, 0.10, lyr, net, &hv) {
                    let mut pts = Vec::new(); let mut cur = iy * gnx + ix;
                    loop {
                        pts.push(Vec2::new(gx0 + (cur % gnx) as f64 * gstep, gy0 + (cur / gnx) as f64 * gstep));
                        if cur == si { break; }
                        cur = par[cur];
                    }
                    pts.reverse();
                    let mut full = vec![a]; full.extend(pts); full.push(b);
                    return Some(full);
                }
                for &(dx, dy) in &[(1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)] {
                    let nxi = ix as isize + dx; let nyi = iy as isize + dy;
                    if nxi < 0 || nyi < 0 || nxi >= gnx as isize || nyi >= gny as isize { continue; }
                    let ni = nyi as usize * gnx + nxi as usize;
                    if par[ni] != usize::MAX { continue; }
                    let np = Vec2::new(gx0 + nxi as f64 * gstep, gy0 + nyi as f64 * gstep);
                    if seg_ok(p_pcb, p, np, 0.10, lyr, net, &hv) {
                        par[ni] = iy * gnx + ix; q.push_back((nxi as usize, nyi as usize));
                    }
                }
            }
            None
        };
        let p_in6 = bfs_2d(&pcb2, Vec2::new(66.0, 19.2), alt_v, PcbLayer::In6Cu, "PHY_VDDIO");
        if let Some(pts6) = p_in6 {
            if add_poly(&mut pcb2, &pts6, 0.10, PcbLayer::In6Cu, "PHY_VDDIO", &hv) {
                pcb = pcb2;
                eprintln!("2a. Relocated VIA[PHY_VDDIO]@(67.50,19.50) onto existing VIA(65.70,19.50) cleanly!");
            }
        }
    }
    let p3_ok = {
        let mut ok = false;
        for &wx in &[67.55, 67.50, 67.60, 67.45, 67.65] {
            let bcu_path = [
                Vec2::new(66.55, 14.49),
                Vec2::new(67.75, 14.49),
                Vec2::new(67.75, 18.20),
                Vec2::new(wx, 18.60),
                Vec2::new(wx, 20.50),
                Vec2::new(67.40, 20.90),
            ];
            let vp = Vec2::new(67.40, 20.90);
            let fcu_path = [vp, Vec2::new(67.36, 20.67)];
            if via_ok(&pcb, vp, "P3_SRC", &hv)
                && (0..(bcu_path.len() - 1)).all(|k| seg_ok(&pcb, bcu_path[k], bcu_path[k + 1], 0.10, PcbLayer::BCu, "P3_SRC", &hv))
                && seg_ok(&pcb, fcu_path[0], fcu_path[1], 0.10, PcbLayer::FCu, "P3_SRC", &hv)
            {
                add_poly(&mut pcb, &bcu_path, 0.10, PcbLayer::BCu, "P3_SRC", &hv);
                add_poly(&mut pcb, &fcu_path, 0.10, PcbLayer::FCu, "P3_SRC", &hv);
                pcb.vias.push(Via { position: vp, diameter: 0.35, drill: 0.15, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: "P3_SRC".into(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
                eprintln!("2. P3_SRC CLOSED cleanly via wx={:.2} -> VIA (67.40, 20.90) -> Q23.2!", wx);
                ok = true;
                break;
            }
        }
        ok
    };
    if !p3_ok {
        let esc = [Vec2::new(66.55, 14.49), Vec2::new(67.75, 14.49), Vec2::new(67.75, 18.00)];
        if add_poly(&mut pcb, &esc, 0.10, PcbLayer::BCu, "P3_SRC", &hv) {
            eprintln!("2. P3_SRC escaped cleanly to (67.75, 18.00)!");
        }
        // Wide B.Cu BFS from (67.75, 18.00) (0.08mm step across x=55..82, y=6..36) to find ANY valid via spot!
        let (x0, y0, step, nx, ny) = (55.0_f64, 6.0_f64, 0.08_f64, 340usize, 375usize);
        let mut parent = vec![usize::MAX; nx * ny];
        let mut q = std::collections::VecDeque::new();
        let sx = ((67.75 - x0) / step).round() as usize;
        let sy = ((18.00 - y0) / step).round() as usize;
        let start_i = sy * nx + sx;
        parent[start_i] = start_i;
        q.push_back((sx, sy));
        // Also seed exact escape endpoints so step alignment never blocks
        let mut found: Option<(usize, Vec2)> = None;
        let mut p3_vias: Vec<(usize, Vec2)> = Vec::new();
        while let Some((ix, iy)) = q.pop_front() {
            let p = Vec2::new(x0 + ix as f64 * step, y0 + iy as f64 * step);
            let q23 = Vec2::new(67.36, 20.67);
            if via_ok(&pcb, p, "P3_SRC", &hv) {
                if (p.x - q23.x).hypot(p.y - q23.y) < 3.5 && seg_ok(&pcb, p, q23, 0.10, PcbLayer::FCu, "P3_SRC", &hv) {
                    found = Some((iy * nx + ix, p));
                    break;
                }
                if p3_vias.len() < 400 { p3_vias.push((iy * nx + ix, p)); }
            }
            for &(dx, dy) in &[(1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)] {
                let nx_i = ix as isize + dx; let ny_i = iy as isize + dy;
                if nx_i < 0 || ny_i < 0 || nx_i >= nx as isize || ny_i >= ny as isize { continue; }
                let ni = ny_i as usize * nx + nx_i as usize;
                if parent[ni] != usize::MAX { continue; }
                let np = Vec2::new(x0 + nx_i as f64 * step, y0 + ny_i as f64 * step);
                if seg_ok(&pcb, p, np, 0.10, PcbLayer::BCu, "P3_SRC", &hv) {
                    parent[ni] = iy * nx + ix;
                    q.push_back((nx_i as usize, ny_i as usize));
                }
            }
        }
        if let Some((goal_i, vp)) = found {
            let mut pts = Vec::new(); let mut cur = goal_i;
            loop {
                pts.push(Vec2::new(x0 + (cur % nx) as f64 * step, y0 + (cur / nx) as f64 * step));
                if cur == start_i { break; }
                cur = parent[cur];
            }
            pts.reverse();
            add_poly(&mut pcb, &pts, 0.10, PcbLayer::BCu, "P3_SRC", &hv);
            pcb.vias.push(Via { position: vp, diameter: 0.35, drill: 0.15, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: "P3_SRC".into(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
            add_poly(&mut pcb, &[vp, Vec2::new(67.36, 20.67)], 0.10, PcbLayer::FCu, "P3_SRC", &hv);
            eprintln!("2b. P3_SRC CLOSED via B.Cu BFS ({} pts) -> VIA({:.2},{:.2}) -> Q23.2!", pts.len(), vp.x, vp.y);
        } else {
            eprintln!("2b. P3_SRC B.Cu BFS found {} via spots; trying multi-layer bridge to VIA(67.40,20.90) / Q23.2!", p3_vias.len());
            let q23 = Vec2::new(67.36, 20.67);
            let vp2 = Vec2::new(67.40, 20.90);
            p3_vias.sort_by(|a, b| ((a.1.x-q23.x).hypot(a.1.y-q23.y)).partial_cmp(&((b.1.x-q23.x).hypot(b.1.y-q23.y))).unwrap());
            let mut closed2 = false;
            for &(gi, vp1) in p3_vias.iter().take(40) {
                for &lyr in &[PcbLayer::FCu, PcbLayer::In2Cu, PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::In4Cu] {
                    let tgt = if lyr == PcbLayer::FCu { q23 } else { vp2 };
                    let (gx0, gy0, gstep, gnx, gny) = (55.0_f64, 6.0_f64, 0.12_f64, 230usize, 250usize);
                    let mut gp = vec![usize::MAX; gnx * gny];
                    let mut gq = std::collections::VecDeque::new();
                    let gsx = ((vp1.x - gx0) / gstep).round() as usize;
                    let gsy = ((vp1.y - gy0) / gstep).round() as usize;
                    if gsx >= gnx || gsy >= gny { continue; }
                    let gsi = gsy * gnx + gsx; gp[gsi] = gsi; gq.push_back((gsx, gsy));
                    let mut hit: Option<usize> = None;
                    while let Some((ix, iy)) = gq.pop_front() {
                        let p = Vec2::new(gx0 + ix as f64 * gstep, gy0 + iy as f64 * gstep);
                        if (p.x - tgt.x).hypot(p.y - tgt.y) < 1.2 && seg_ok(&pcb, p, tgt, 0.10, lyr, "P3_SRC", &hv) {
                            hit = Some(iy * gnx + ix); break;
                        }
                        for &(dx, dy) in &[(1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)] {
                            let nxi = ix as isize + dx; let nyi = iy as isize + dy;
                            if nxi < 0 || nyi < 0 || nxi >= gnx as isize || nyi >= gny as isize { continue; }
                            let ni = nyi as usize * gnx + nxi as usize;
                            if gp[ni] != usize::MAX { continue; }
                            let np = Vec2::new(gx0 + nxi as f64 * gstep, gy0 + nyi as f64 * gstep);
                            if seg_ok(&pcb, p, np, 0.10, lyr, "P3_SRC", &hv) {
                                gp[ni] = iy * gnx + ix; gq.push_back((nxi as usize, nyi as usize));
                            }
                        }
                    }
                    if let Some(gh) = hit {
                        if lyr != PcbLayer::FCu && (!via_ok(&pcb, vp2, "P3_SRC", &hv) || !seg_ok(&pcb, vp2, q23, 0.10, PcbLayer::FCu, "P3_SRC", &hv)) {
                            continue;
                        }
                        let mut bpts = vec![Vec2::new(67.75, 18.00)];
                        let mut raw = Vec::new(); let mut cur = gi;
                        loop {
                            raw.push(Vec2::new(x0 + (cur % nx) as f64 * step, y0 + (cur / nx) as f64 * step));
                            if cur == start_i { break; }
                            cur = parent[cur];
                        }
                        raw.reverse(); bpts.extend(raw);
                        if !add_poly(&mut pcb, &bpts, 0.10, PcbLayer::BCu, "P3_SRC", &hv) { continue; }
                        pcb.vias.push(Via { position: vp1, diameter: 0.35, drill: 0.15, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: "P3_SRC".into(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
                        let mut lpts = vec![vp1];
                        let mut gpts = Vec::new(); let mut gc = gh;
                        loop {
                            gpts.push(Vec2::new(gx0 + (gc % gnx) as f64 * gstep, gy0 + (gc / gnx) as f64 * gstep));
                            if gc == gsi { break; }
                            gc = gp[gc];
                        }
                        gpts.reverse(); lpts.extend(gpts); lpts.push(tgt);
                        add_poly(&mut pcb, &lpts, 0.10, lyr, "P3_SRC", &hv);
                        if lyr != PcbLayer::FCu {
                            pcb.vias.push(Via { position: vp2, diameter: 0.35, drill: 0.15, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: "P3_SRC".into(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
                            add_poly(&mut pcb, &[vp2, q23], 0.10, PcbLayer::FCu, "P3_SRC", &hv);
                        }
                        eprintln!("2c. P3_SRC CLOSED via VIA1({:.2},{:.2}) + {} ({} pts) -> {}!", vp1.x, vp1.y, layer_str(lyr), lpts.len(), if lyr == PcbLayer::FCu { "Q23.2" } else { "VIA2->Q23.2" });
                        closed2 = true;
                        break;
                    }
                }
                if closed2 { break; }
            }
            if !closed2 {
                let mut best: Vec<(f64, f64, f64, String)> = Vec::new();
                for iy in (0..ny).step_by(2) { for ix in (0..nx).step_by(2) {
                    if parent[iy*nx+ix] == usize::MAX { continue; }
                    let p = Vec2::new(x0 + ix as f64 * step, y0 + iy as f64 * step);
                    if let Some((def, msg)) = via_blame(&pcb, p, "P3_SRC", &hv) { best.push((def, p.x, p.y, msg)); }
                }}
                best.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                eprintln!("2c. P3_SRC best near-via spots:");
                for b in best.iter().take(6) { eprintln!("    def={:.3} @ ({:.2},{:.2}) blocked by {}", b.0, b.1, b.2, b.3); }
            }
        }
    }

    // 3. Probe PHY_VDDIO escape from (62.29, 12.70) -> (62.55, 13.70) -> (64.28, 13.70) -> UP to open space!
    // Check if (64.28, 13.70) -> (64.28, 12.50) -> (64.60, 12.10) or DOWN-LEFT works, AND scan for nearest free via!
    let mut vdd_closed = false;
    for &(ax, ay, bx, by, cx, cy) in &[
        // Go right under R37.2, then UP between R37.2 (63.70, 13.01) and VIN via (64.80, 13.80) -> open B.Cu at (64.30, 12.50)
        (62.55, 13.70, 64.28, 13.70, 64.28, 12.40),
        (62.55, 13.75, 64.25, 13.75, 64.25, 12.40),
        (62.55, 13.65, 64.25, 13.65, 64.25, 12.40),
        // Or go UP-LEFT between FB4.1 and VBUS48 via (62.62, 11.37)!
        (62.00, 11.80, 61.80, 11.40, 61.80, 10.90),
    ] {
        let p = [Vec2::new(62.29, 12.70), Vec2::new(ax, ay), Vec2::new(bx, by), Vec2::new(cx, cy)];
        if (0..3).all(|k| seg_ok(&pcb, p[k], p[k+1], 0.10, PcbLayer::BCu, "PHY_VDDIO", &hv)) {
            eprintln!("3. PHY_VDDIO escaped cleanly to ({:.2},{:.2})!", cx, cy);
            add_poly(&mut pcb, &p, 0.10, PcbLayer::BCu, "PHY_VDDIO", &hv);
            vdd_closed = true;
            break;
        }
    }
    if vdd_closed {
        // Print all PHY_VDDIO vias & nearest endpoints to (64.28, 12.40), then run 0.05mm B.Cu BFS to find a valid via + connect to In2.Cu!
        let mut vdd_vias: Vec<(f64, f64)> = pcb.vias.iter().filter(|v| v.net == "PHY_VDDIO").map(|v| (v.position.x, v.position.y)).collect();
        vdd_vias.sort_by(|a, b| ((a.0-64.28).hypot(a.1-12.40)).partial_cmp(&((b.0-64.28).hypot(b.1-12.40))).unwrap());
        eprintln!("  PHY_VDDIO existing vias (nearest 6): {:?}", &vdd_vias[..vdd_vias.len().min(6)]);
        let mut in2_pts: Vec<(f64, f64)> = Vec::new();
        for t in &pcb.traces {
            if t.net == "PHY_VDDIO" && t.layer == PcbLayer::In2Cu {
                in2_pts.push((t.start.x, t.start.y));
                in2_pts.push((t.end.x, t.end.y));
            }
        }
        in2_pts.sort_by(|a, b| ((a.0-64.28).hypot(a.1-12.40)).partial_cmp(&((b.0-64.28).hypot(b.1-12.40))).unwrap());
        eprintln!("  PHY_VDDIO nearest In2.Cu pts: {:?}", &in2_pts[..in2_pts.len().min(6)]);

        // Check 0.35/0.15 micro-standard via too? No, check wider 0.05mm B.Cu BFS AND check moving VIA[HS_INP_G]@(65.01,11.37) or nudging 0.04mm!
        // First let's check wider B.Cu BFS at 0.05mm across x=54..72, y=4..22!
        let (x0, y0, step, nx, ny) = (54.0_f64, 4.0_f64, 0.05_f64, 360usize, 360usize);
        let mut parent = vec![usize::MAX; nx * ny];
        let mut q = std::collections::VecDeque::new();
        let sx = ((64.28 - x0) / step).round() as usize;
        let sy = ((12.40 - y0) / step).round() as usize;
        let start_i = sy * nx + sx;
        parent[start_i] = start_i;
        q.push_back((sx, sy));
        // Collect target PHY_VDDIO points on B.Cu (excluding FB4.2 island near 62.29,12.70) and on In2.Cu
        let mut bcu_targets: Vec<Vec2> = Vec::new();
        for fp in &pcb.footprints {
            if fp.reference == "FB4" { continue; }
            for pad in &fp.pads {
                if pad.net.as_deref() == Some("PHY_VDDIO") && (!fp.front || matches!(pad.pad_type, PadType::THT)) {
                    bcu_targets.push(fp_pad_world(fp, pad));
                }
            }
        }
        for v in &pcb.vias { if v.net == "PHY_VDDIO" { bcu_targets.push(v.position); } }
        let mut direct_bcu: Option<(usize, Vec2)> = None;
        let mut via_spots: Vec<(usize, Vec2)> = Vec::new();
        while let Some((ix, iy)) = q.pop_front() {
            let p = Vec2::new(x0 + ix as f64 * step, y0 + iy as f64 * step);
            for &tgt in &bcu_targets {
                if (p.x - tgt.x).hypot(p.y - tgt.y) < 0.8 && seg_ok(&pcb, p, tgt, 0.10, PcbLayer::BCu, "PHY_VDDIO", &hv) {
                    direct_bcu = Some((iy * nx + ix, tgt));
                    break;
                }
            }
            if direct_bcu.is_some() { break; }
            if via_spots.len() < 40 && via_ok(&pcb, p, "PHY_VDDIO", &hv) {
                via_spots.push((iy * nx + ix, p));
            }
            for &(dx, dy) in &[(1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)] {
                let nx_i = ix as isize + dx; let ny_i = iy as isize + dy;
                if nx_i < 0 || ny_i < 0 || nx_i >= nx as isize || ny_i >= ny as isize { continue; }
                let ni = ny_i as usize * nx + nx_i as usize;
                if parent[ni] != usize::MAX { continue; }
                let np = Vec2::new(x0 + nx_i as f64 * step, y0 + ny_i as f64 * step);
                if seg_ok(&pcb, p, np, 0.10, PcbLayer::BCu, "PHY_VDDIO", &hv) {
                    parent[ni] = iy * nx + ix;
                    q.push_back((nx_i as usize, ny_i as usize));
                }
            }
        }
        let mut rcnt = 0; let (mut rminx, mut rmaxx, mut rminy, mut rmaxy) = (99.0_f64, 0.0_f64, 99.0_f64, 0.0_f64);
        for iy in 0..ny { for ix in 0..nx { if parent[iy*nx+ix] != usize::MAX {
            rcnt += 1; let px = x0 + ix as f64 * step; let py = y0 + iy as f64 * step;
            rminx = rminx.min(px); rmaxx = rmaxx.max(px); rminy = rminy.min(py); rmaxy = rmaxy.max(py);
        }}}
        eprintln!("3a. PHY_VDDIO B.Cu BFS reached {} cells box=[{:.2}..{:.2}]x[{:.2}..{:.2}], via_spots={}", rcnt, rminx, rmaxx, rminy, rmaxy, via_spots.len());
        if let Some((goal_i, tgt)) = direct_bcu {
            let mut pts = Vec::new(); let mut cur = goal_i;
            loop {
                pts.push(Vec2::new(x0 + (cur % nx) as f64 * step, y0 + (cur / nx) as f64 * step));
                if cur == start_i { break; }
                cur = parent[cur];
            }
            pts.reverse(); pts.push(tgt);
            add_poly(&mut pcb, &pts, 0.10, PcbLayer::BCu, "PHY_VDDIO", &hv);
            eprintln!("3b. PHY_VDDIO CLOSED directly on B.Cu ({} pts) -> ({:.2},{:.2})!", pts.len(), tgt.x, tgt.y);
        } else {
            eprintln!("3b. PHY_VDDIO B.Cu BFS found {} via spots ({:?}); running 0.05mm 2D BFS on In2/In5/In6/F.Cu!", via_spots.len(), via_spots.iter().take(5).map(|(_,p)| (p.x,p.y)).collect::<Vec<_>>());
            let mut bridged = false;
            for &(gi, vp) in via_spots.iter().take(15) {
                for &lyr in &[PcbLayer::In2Cu, PcbLayer::In5Cu, PcbLayer::In6Cu, PcbLayer::FCu, PcbLayer::In4Cu] {
                    let mut tgts: Vec<Vec2> = pcb.vias.iter().filter(|v| v.net == "PHY_VDDIO").map(|v| v.position).collect();
                    for t in &pcb.traces {
                        if t.net == "PHY_VDDIO" && t.layer == lyr { tgts.push(t.start); tgts.push(t.end); }
                    }
                    if tgts.is_empty() { continue; }
                    let (gx0, gy0, gstep, gnx, gny) = (58.0_f64, 7.0_f64, 0.05_f64, 240usize, 260usize);
                    let mut gp = vec![usize::MAX; gnx * gny];
                    let mut gq = std::collections::VecDeque::new();
                    let gsx = ((vp.x - gx0) / gstep).round() as usize;
                    let gsy = ((vp.y - gy0) / gstep).round() as usize;
                    if gsx >= gnx || gsy >= gny { continue; }
                    let gsi = gsy * gnx + gsx; gp[gsi] = gsi; gq.push_back((gsx, gsy));
                    let mut hit: Option<(usize, Vec2)> = None;
                    while let Some((ix, iy)) = gq.pop_front() {
                        let p = Vec2::new(gx0 + ix as f64 * gstep, gy0 + iy as f64 * gstep);
                        for &tgt in &tgts {
                            if (p.x - tgt.x).hypot(p.y - tgt.y) < 0.35 && seg_ok(&pcb, p, tgt, 0.10, lyr, "PHY_VDDIO", &hv) {
                                hit = Some((iy * gnx + ix, tgt)); break;
                            }
                        }
                        if hit.is_some() { break; }
                        for &(dx, dy) in &[(1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)] {
                            let nxi = ix as isize + dx; let nyi = iy as isize + dy;
                            if nxi < 0 || nyi < 0 || nxi >= gnx as isize || nyi >= gny as isize { continue; }
                            let ni = nyi as usize * gnx + nxi as usize;
                            if gp[ni] != usize::MAX { continue; }
                            let np = Vec2::new(gx0 + nxi as f64 * gstep, gy0 + nyi as f64 * gstep);
                            if seg_ok(&pcb, p, np, 0.10, lyr, "PHY_VDDIO", &hv) {
                                gp[ni] = iy * gnx + ix; gq.push_back((nxi as usize, nyi as usize));
                            }
                        }
                    }
                    if let Some((gh, tgt)) = hit {
                        let mut pts = Vec::new(); let mut cur = gi;
                        loop {
                            pts.push(Vec2::new(x0 + (cur % nx) as f64 * step, y0 + (cur / nx) as f64 * step));
                            if cur == start_i { break; }
                            cur = parent[cur];
                        }
                        pts.reverse();
                        let mut bpts = vec![Vec2::new(64.28, 12.40)]; bpts.extend(pts);
                        add_poly(&mut pcb, &bpts, 0.10, PcbLayer::BCu, "PHY_VDDIO", &hv);
                        pcb.vias.push(Via { position: vp, diameter: 0.35, drill: 0.15, start_layer: PcbLayer::FCu, end_layer: PcbLayer::BCu, net: "PHY_VDDIO".into(), source: Some(CopperSource::Autoroute), via_type: Some(ViaType::Through) });
                        let mut lpts = vec![vp];
                        let mut gpts = Vec::new(); let mut gc = gh;
                        loop {
                            gpts.push(Vec2::new(gx0 + (gc % gnx) as f64 * gstep, gy0 + (gc / gnx) as f64 * gstep));
                            if gc == gsi { break; }
                            gc = gp[gc];
                        }
                        gpts.reverse(); lpts.extend(gpts); lpts.push(tgt);
                        add_poly(&mut pcb, &lpts, 0.10, lyr, "PHY_VDDIO", &hv);
                        eprintln!("3b. PHY_VDDIO CLOSED via VIA({:.2},{:.2}) + {} ({} pts) -> ({:.2},{:.2})!", vp.x, vp.y, layer_str(lyr), lpts.len(), tgt.x, tgt.y);
                        // Delete the 8-segment dead orphan In2.Cu stub (64.2..65.5, 12.6..17.5) with 0 vias & 0 pads
                        let b0 = pcb.traces.len();
                        pcb.traces.retain(|t| !(t.net == "PHY_VDDIO" && t.layer == PcbLayer::In2Cu
                            && t.start.x >= 64.15 && t.start.x <= 65.55 && t.end.x >= 64.15 && t.end.x <= 65.55
                            && t.start.y >= 12.55 && t.start.y <= 17.55 && t.end.y >= 12.55 && t.end.y <= 17.55
                            && (t.start.x - t.end.x).hypot(t.start.y - t.end.y) > 0.08));
                        eprintln!("3c. Removed {} dead orphan PHY_VDDIO In2.Cu stub segments!", b0 - pcb.traces.len());
                        bridged = true;
                        break;
                    }
                }
                if bridged { break; }
            }
            if !bridged {
                let mut best: Vec<(f64, f64, f64, String)> = Vec::new();
                for iy in (0..ny).step_by(2) { for ix in (0..nx).step_by(2) {
                    if parent[iy*nx+ix] == usize::MAX { continue; }
                    let p = Vec2::new(x0 + ix as f64 * step, y0 + iy as f64 * step);
                    if let Some((def, msg)) = via_blame(&pcb, p, "PHY_VDDIO", &hv) { best.push((def, p.x, p.y, msg)); }
                }}
                best.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                eprintln!("3b. PHY_VDDIO best near-via spots:");
                for b in best.iter().take(6) { eprintln!("    def={:.3} @ ({:.2},{:.2}) blocked by {}", b.0, b.1, b.2, b.3); }
            }
        }
    }
    if !vdd_closed {
        eprintln!("3. PHY_VDDIO trying B.Cu flood-fill search from (62.29, 12.70) at 0.05mm step...");
        // Quick 2D B.Cu BFS to see every point reachable from FB4.2 on B.Cu!
        let (x0, y0, step, nx, ny) = (59.5_f64, 9.5_f64, 0.05_f64, 150usize, 170usize);
        let mut vis = vec![false; nx * ny];
        let mut q = std::collections::VecDeque::new();
        let sx = ((62.29 - x0) / step).round() as usize;
        let sy = ((12.70 - y0) / step).round() as usize;
        vis[sy * nx + sx] = true; q.push_back((sx, sy));
        let (mut minx, mut maxx, mut miny, mut maxy) = (62.29_f64, 62.29_f64, 12.70_f64, 12.70_f64);
        let mut via_hits = Vec::new();
        while let Some((ix, iy)) = q.pop_front() {
            let p = Vec2::new(x0 + ix as f64 * step, y0 + iy as f64 * step);
            minx = minx.min(p.x); maxx = maxx.max(p.x); miny = miny.min(p.y); maxy = maxy.max(p.y);
            if via_hits.len() < 5 && via_ok(&pcb, p, "PHY_VDDIO", &hv) { via_hits.push((p.x, p.y)); }
            for &(dx, dy) in &[(1,0),(-1,0),(0,1),(0,-1)] {
                let nx_i = ix as isize + dx; let ny_i = iy as isize + dy;
                if nx_i < 0 || ny_i < 0 || nx_i >= nx as isize || ny_i >= ny as isize { continue; }
                let ni = ny_i as usize * nx + nx_i as usize;
                if vis[ni] { continue; }
                let np = Vec2::new(x0 + nx_i as f64 * step, y0 + ny_i as f64 * step);
                if seg_ok(&pcb, p, np, 0.10, PcbLayer::BCu, "PHY_VDDIO", &hv) {
                    vis[ni] = true; q.push_back((nx_i as usize, ny_i as usize));
                }
            }
        }
        eprintln!("  FB4.2 B.Cu reachable box: x=[{:.2}..{:.2}], y=[{:.2}..{:.2}], via_hits={:?}", minx, maxx, miny, maxy, via_hits);
    }

    fs::write("/tmp/nerv_a2_finished6.pcb.json", serde_json::to_string(&pcb)?)?;
    emit_nopour(&pcb, "/tmp/nerv_finished_nopour.kicad_pcb")?;
    Ok(())
}
