use anyhow::{anyhow, Context, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::Path;
use vcad_ecad_pcb::copper_pour::fill_zones;
use vcad_ecad_pcb::router::auto::{route_all_with_opts, RouteOptions};
use vcad_ir::ecad::{CopperSource, Net, PadType, Pcb, PcbLayer, ThermalReliefStyle, Trace, Via, ViaType, Zone};
use vcad_ir::Vec2;
use vcad_kernel_math::Point2;
use vcad_kernel_sheet::poly2d::{self, Poly};

// ---- S-expression minimal parser (exact substring preserving) ----

#[derive(Debug, Clone)]
struct SexpSpan {
    start: usize,
    end: usize,
    head: String,
}

fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && b[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

fn parse_sexp_end(b: &[u8], start: usize) -> Result<usize> {
    assert_eq!(b[start], b'(');
    let mut i = start + 1;
    let mut depth = 1usize;
    let mut in_str = false;
    while i < b.len() {
        let c = b[i];
        if in_str {
            if c == b'\\' {
                i += 2;
                continue;
            }
            if c == b'"' {
                in_str = false;
            }
        } else {
            if c == b'"' {
                in_str = true;
            } else if c == b'(' {
                depth += 1;
            } else if c == b')' {
                depth -= 1;
                if depth == 0 {
                    return Ok(i + 1);
                }
            }
        }
        i += 1;
    }
    Err(anyhow!("unterminated sexp at {}", start))
}

fn read_token(s: &str, mut i: usize) -> (String, usize) {
    let b = s.as_bytes();
    i = skip_ws(b, i);
    if i >= b.len() {
        return (String::new(), i);
    }
    if b[i] == b'"' {
        let mut out = String::new();
        i += 1;
        while i < b.len() {
            if b[i] == b'\\' && i + 1 < b.len() {
                out.push(b[i + 1] as char);
                i += 2;
            } else if b[i] == b'"' {
                i += 1;
                break;
            } else {
                out.push(b[i] as char);
                i += 1;
            }
        }
        (out, i)
    } else {
        let st = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'(' && b[i] != b')' {
            i += 1;
        }
        (s[st..i].to_string(), i)
    }
}

fn list_children(s: &str, list_start: usize, list_end: usize) -> Result<Vec<SexpSpan>> {
    let b = s.as_bytes();
    let mut i = list_start + 1;
    let (_, next) = read_token(s, i); // skip outer head
    i = next;
    let mut out = Vec::new();
    while i < list_end - 1 {
        i = skip_ws(b, i);
        if i >= list_end - 1 {
            break;
        }
        if b[i] == b'(' {
            let end = parse_sexp_end(b, i)?;
            let (head, _) = read_token(s, i + 1);
            out.push(SexpSpan {
                start: i,
                end,
                head,
            });
            i = end;
        } else {
            let (_, next) = read_token(s, i);
            i = next;
        }
    }
    Ok(out)
}

fn layer_to_kicad(l: PcbLayer) -> &'static str {
    match l {
        PcbLayer::FCu => "F.Cu",
        PcbLayer::In1Cu => "In1.Cu",
        PcbLayer::In2Cu => "In2.Cu",
        PcbLayer::In3Cu => "In3.Cu",
        PcbLayer::In4Cu => "In4.Cu",
        PcbLayer::In5Cu => "In5.Cu",
        PcbLayer::In6Cu => "In6.Cu",
        PcbLayer::BCu => "B.Cu",
        _ => "F.Cu",
    }
}

fn kicad_to_layer(s: &str) -> Option<PcbLayer> {
    match s {
        "F.Cu" => Some(PcbLayer::FCu),
        "In1.Cu" => Some(PcbLayer::In1Cu),
        "In2.Cu" => Some(PcbLayer::In2Cu),
        "In3.Cu" => Some(PcbLayer::In3Cu),
        "In4.Cu" => Some(PcbLayer::In4Cu),
        "In5.Cu" => Some(PcbLayer::In5Cu),
        "In6.Cu" => Some(PcbLayer::In6Cu),
        "B.Cu" => Some(PcbLayer::BCu),
        _ => None,
    }
}

fn all_copper_layers() -> Vec<PcbLayer> {
    vec![
        PcbLayer::FCu,
        PcbLayer::In1Cu,
        PcbLayer::In2Cu,
        PcbLayer::In3Cu,
        PcbLayer::In4Cu,
        PcbLayer::In5Cu,
        PcbLayer::In6Cu,
        PcbLayer::BCu,
    ]
}

// ---- Rounded rectangle inset board outline ----

fn rounded_rect_ring(x0: f64, y0: f64, x1: f64, y1: f64, r: f64, segs_per_corner: usize) -> Vec<Point2> {
    let mut pts = Vec::with_capacity(4 * (segs_per_corner + 1));
    let corners = [
        (x1 - r, y0 + r, -std::f64::consts::FRAC_PI_2, 0.0),
        (x1 - r, y1 - r, 0.0, std::f64::consts::FRAC_PI_2),
        (x0 + r, y1 - r, std::f64::consts::FRAC_PI_2, std::f64::consts::PI),
        (x0 + r, y0 + r, std::f64::consts::PI, 3.0 * std::f64::consts::FRAC_PI_2),
    ];
    for (cx, cy, a0, a1) in corners {
        for k in 0..=segs_per_corner {
            let a = a0 + (a1 - a0) * (k as f64) / (segs_per_corner as f64);
            pts.push(Point2::new(cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    if poly2d::signed_area_f(&pts) < 0.0 {
        pts.reverse();
    }
    pts
}

fn circle_ring_ccw(cx: f64, cy: f64, r: f64, segs: usize) -> Vec<Point2> {
    let mut pts = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = std::f64::consts::TAU * (i as f64) / (segs as f64);
        pts.push(Point2::new(cx + r * a.cos(), cy + r * a.sin()));
    }
    if poly2d::signed_area_f(&pts) < 0.0 {
        pts.reverse();
    }
    pts
}

fn capsule_poly(a: Vec2, b: Vec2, r: f64) -> Poly {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-9 {
        return Poly::new(circle_ring_ccw(a.x, a.y, r, 32));
    }
    let cap_seg = 10usize;
    let px = -dy / len * r;
    let py = dx / len * r;
    let base = py.atan2(px);
    let pi = std::f64::consts::PI;
    let mut pts = Vec::with_capacity(2 * cap_seg + 4);
    pts.push(Point2::new(a.x + px, a.y + py));
    pts.push(Point2::new(b.x + px, b.y + py));
    for k in 1..cap_seg {
        let t = base - pi * (k as f64) / (cap_seg as f64);
        pts.push(Point2::new(b.x + r * t.cos(), b.y + r * t.sin()));
    }
    pts.push(Point2::new(b.x - px, b.y - py));
    pts.push(Point2::new(a.x - px, a.y - py));
    for k in 1..cap_seg {
        let t = base + pi - pi * (k as f64) / (cap_seg as f64);
        pts.push(Point2::new(a.x + r * t.cos(), a.y + r * t.sin()));
    }
    if poly2d::signed_area_f(&pts) < 0.0 {
        pts.reverse();
    }
    Poly::new(pts)
}

fn oriented_rect_poly(c: Vec2, hw: f64, hh: f64, ang: f64) -> Poly {
    let (ca, sa) = (ang.cos(), ang.sin());
    let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)];
    let mut pts: Vec<Point2> = corners
        .iter()
        .map(|&(lx, ly)| Point2::new(c.x + lx * ca - ly * sa, c.y + lx * sa + ly * ca))
        .collect();
    if poly2d::signed_area_f(&pts) < 0.0 {
        pts.reverse();
    }
    Poly::new(pts)
}

// ---- Keyhole bridge: merge CW holes into CCW outer ring for KiCad 9 filled_polygon ----

fn point_in_triangle(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let sign = |p1: Vec2, p2: Vec2, p3: Vec2| (p1.x - p3.x) * (p2.y - p3.y) - (p2.x - p3.x) * (p1.y - p3.y);
    let d1 = sign(p, a, b);
    let d2 = sign(p, b, c);
    let d3 = sign(p, c, a);
    let has_neg = d1 < -1e-12 || d2 < -1e-12 || d3 < -1e-12;
    let has_pos = d1 > 1e-12 || d2 > 1e-12 || d3 > 1e-12;
    !(has_neg && has_pos)
}

fn clean_ring(pts: &[Vec2]) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::with_capacity(pts.len());
    for &p in pts {
        if let Some(&last) = out.last() {
            if (p.x - last.x).hypot(p.y - last.y) < 1e-6 {
                continue;
            }
        }
        out.push(p);
    }
    while out.len() >= 2 {
        let first = out[0];
        let last = *out.last().unwrap();
        if (first.x - last.x).hypot(first.y - last.y) < 1e-6 {
            out.pop();
        } else {
            break;
        }
    }
    out
}

fn ring_area(pts: &[Vec2]) -> f64 {
    let mut a = 0.0;
    let n = pts.len();
    for i in 0..n {
        let p = pts[i];
        let q = pts[(i + 1) % n];
        a += p.x * q.y - q.x * p.y;
    }
    0.5 * a
}

fn point_in_poly(p: Vec2, ring: &[Vec2]) -> bool {
    let mut inside = false;
    let n = ring.len();
    for i in 0..n {
        let a = ring[i];
        let b = ring[(i + 1) % n];
        if ((a.y > p.y) != (b.y > p.y))
            && (p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x)
        {
            inside = !inside;
        }
    }
    inside
}

/// Bridge a single CW hole into a CCW outer ring using an exact horizontal +x cut
/// `I -> M -> [hole loop] -> M -> I` where `I` is the nearest intersection on the
/// current outer boundary. Because `I` is the closest hit along ray +x, the open
/// segment `(M, I)` lies strictly inside solid copper and can NEVER cross any void.
fn bridge_hole_into_outer(outer: &mut Vec<Vec2>, hole: &[Vec2]) {
    if hole.len() < 3 || outer.len() < 3 {
        return;
    }
    // 1. Rightmost vertex M of the hole (tie-break by smallest y).
    let (m_idx, &m) = hole
        .iter()
        .enumerate()
        .max_by(|a, b| {
            a.1.x
                .total_cmp(&b.1.x)
                .then_with(|| b.1.y.total_cmp(&a.1.y))
        })
        .unwrap();

    // 2. Cast ray +x from M to find closest intersection I with outer edges.
    let n = outer.len();
    let mut best_ix = f64::INFINITY;
    let mut best_edge = None;
    let mut hit_vertex = None;
    for i in 0..n {
        let a = outer[i];
        let b = outer[(i + 1) % n];
        if (a.y - m.y).abs() < 1e-9 && a.x >= m.x - 1e-9 {
            if a.x < best_ix {
                best_ix = a.x;
                best_edge = Some(i);
                hit_vertex = Some(i);
            }
            continue;
        }
        if (a.y <= m.y && b.y > m.y) || (b.y <= m.y && a.y > m.y) {
            let t = (m.y - a.y) / (b.y - a.y);
            let ix = a.x + t * (b.x - a.x);
            if ix >= m.x - 1e-9 && ix < best_ix {
                best_ix = ix;
                best_edge = Some(i);
                hit_vertex = None;
            }
        }
    }

    let Some(edge_i) = best_edge else {
        return;
    };

    // 3. Splice horizontal bridge directly at hit vertex or inserted edge point I.
    let mut merged = Vec::with_capacity(outer.len() + hole.len() + 4);
    if let Some(vi) = hit_vertex {
        merged.extend_from_slice(&outer[..=vi]);
        for k in 0..=hole.len() {
            merged.push(hole[(m_idx + k) % hole.len()]);
        }
        merged.extend_from_slice(&outer[vi..]);
    } else {
        let i_pt = Vec2::new(best_ix, m.y);
        merged.extend_from_slice(&outer[..=edge_i]);
        merged.push(i_pt);
        for k in 0..=hole.len() {
            merged.push(hole[(m_idx + k) % hole.len()]);
        }
        merged.push(i_pt);
        merged.extend_from_slice(&outer[edge_i + 1..]);
    }
    *outer = merged;
}

/// Group FilledZone rings (CCW outers + CW holes) into KiCad bridged polygons.
fn rings_to_kicad_polygons(rings: &[Vec<Vec2>]) -> Vec<Vec<Vec2>> {
    let mut outers: Vec<(Vec<Vec2>, f64)> = Vec::new();
    let mut holes: Vec<Vec<Vec2>> = Vec::new();
    for r in rings {
        let c = clean_ring(r);
        if c.len() < 3 {
            continue;
        }
        let a = ring_area(&c);
        if a > 1e-5 {
            outers.push((c, a));
        } else if a < -1e-5 {
            holes.push(c);
        }
    }
    let mut assigned: Vec<Vec<Vec<Vec2>>> = vec![Vec::new(); outers.len()];
    for h in holes {
        let probe = h[0];
        // Pick smallest-area enclosing outer (handles island-inside-hole)
        let mut best: Option<(usize, f64)> = None;
        for (idx, (o, area)) in outers.iter().enumerate() {
            if point_in_poly(probe, o) {
                if best.map_or(true, |(_, ba)| *area < ba) {
                    best = Some((idx, *area));
                }
            }
        }
        if let Some((idx, _)) = best {
            assigned[idx].push(h);
        }
    }
    let mut result = Vec::with_capacity(outers.len());
    for (idx, (mut outer, _)) in outers.into_iter().enumerate() {
        let mut hs = std::mem::take(&mut assigned[idx]);
        // Sort holes by descending max_x so bridges never intersect subsequent holes
        hs.sort_by(|a, b| {
            let ma = a.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
            let mb = b.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
            mb.total_cmp(&ma)
        });
        for h in hs {
            bridge_hole_into_outer(&mut outer, &h);
        }
        result.push(outer);
    }
    result
}

// ---- Parse existing KiCad (filled_polygon (layer ...) (pts (xy x y)...)) ----

fn parse_zone_filled_polys(zone_sexp: &str) -> Result<Vec<Poly>> {
    let children = list_children(zone_sexp, 0, zone_sexp.len())?;
    let mut polys = Vec::new();
    for ch in children {
        if ch.head != "filled_polygon" {
            continue;
        }
        let sub = list_children(zone_sexp, ch.start, ch.end)?;
        for s in sub {
            if s.head != "pts" {
                continue;
            }
            let xys = list_children(zone_sexp, s.start, s.end)?;
            let mut pts = Vec::with_capacity(xys.len());
            for xy in xys {
                if xy.head != "xy" {
                    continue;
                }
                let inner = &zone_sexp[xy.start + 1..xy.end - 1];
                let mut it = inner.split_whitespace();
                let _ = it.next();
                if let (Some(xs), Some(ys)) = (it.next(), it.next()) {
                    if let (Ok(x), Ok(y)) = (xs.parse::<f64>(), ys.parse::<f64>()) {
                        pts.push(Point2::new(x, y));
                    }
                }
            }
            if pts.len() >= 3 {
                if poly2d::signed_area_f(&pts) < 0.0 {
                    pts.reverse();
                }
                polys.push(Poly::new(pts));
            }
        }
    }
    Ok(polys)
}

// ---- Transform a .kicad_mod file into an embedded KiCad 9 (footprint ...) ----

fn swap_layer_side(s: &str) -> String {
    s.replace("\"F.Cu\"", "\"__B_CU__\"")
        .replace("\"B.Cu\"", "\"F.Cu\"")
        .replace("\"__B_CU__\"", "\"B.Cu\"")
        .replace("\"F.Mask\"", "\"__B_MASK__\"")
        .replace("\"B.Mask\"", "\"F.Mask\"")
        .replace("\"__B_MASK__\"", "\"B.Mask\"")
        .replace("\"F.Paste\"", "\"__B_PASTE__\"")
        .replace("\"B.Paste\"", "\"F.Paste\"")
        .replace("\"__B_PASTE__\"", "\"B.Paste\"")
        .replace("\"F.SilkS\"", "\"__B_SILK__\"")
        .replace("\"B.SilkS\"", "\"F.SilkS\"")
        .replace("\"__B_SILK__\"", "\"B.SilkS\"")
        .replace("\"F.CrtYd\"", "\"__B_CRTYD__\"")
        .replace("\"B.CrtYd\"", "\"F.CrtYd\"")
        .replace("\"__B_CRTYD__\"", "\"B.CrtYd\"")
        .replace("\"F.Fab\"", "\"__B_FAB__\"")
        .replace("\"B.Fab\"", "\"F.Fab\"")
        .replace("\"__B_FAB__\"", "\"B.Fab\"")
}

/// Negate the Y coordinate inside `(at x y [rot])`, `(start x y)`, `(end x y)`, `(xy x y)`, `(mid x y)`, `(center x y)`.
fn mirror_y_in_sexp(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 32);
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'(' {
            let (head, after_head) = read_token(s, i + 1);
            if matches!(head.as_str(), "at" | "start" | "end" | "xy" | "mid" | "center") {
                if let Ok(end) = parse_sexp_end(b, i) {
                    let inner = &s[after_head..end - 1];
                    let toks: Vec<&str> = inner.split_whitespace().collect();
                    if toks.len() >= 2 {
                        if let (Ok(x), Ok(y)) = (toks[0].parse::<f64>(), toks[1].parse::<f64>()) {
                            out.push('(');
                            out.push_str(&head);
                            out.push_str(&format!(" {} {}", x, -y));
                            for extra in &toks[2..] {
                                out.push(' ');
                                out.push_str(extra);
                            }
                            out.push(')');
                            i = end;
                            continue;
                        }
                    }
                }
            }
        }
        out.push(b[i] as char);
        i += 1;
    }
    out
}

fn build_footprint_from_mod(
    lib_id: &str,
    mod_path: &Path,
    ref_des: &str,
    value: &str,
    pos: Vec2,
    rot_deg: f64,
    back_side: bool,
    pad_nets: &HashMap<String, (u32, String)>,
    uuid_seed: usize,
) -> Result<String> {
    let raw = fs::read_to_string(mod_path)
        .with_context(|| format!("reading {}", mod_path.display()))?;
    let raw = raw.trim();
    let children = list_children(raw, 0, raw.len())?;

    let side_layer = if back_side { "B.Cu" } else { "F.Cu" };
    let fab_layer = if back_side { "B.Fab" } else { "F.Fab" };
    let mut out = String::new();
    out.push_str(&format!("\t(footprint \"{}\"\n", lib_id));
    out.push_str(&format!("\t\t(layer \"{}\")\n", side_layer));
    out.push_str(&format!(
        "\t\t(uuid \"a2000000-0000-4000-8000-{:012x}\")\n",
        uuid_seed * 16 + 1
    ));
    if rot_deg.abs() > 1e-6 {
        // KiCad rotation is CCW in Y-down coords; vcad_ir is CW -> negate angle.
        let krot = (-rot_deg).rem_euclid(360.0);
        out.push_str(&format!("\t\t(at {:.4} {:.4} {:.4})\n", pos.x, pos.y, krot));
    } else {
        out.push_str(&format!("\t\t(at {:.4} {:.4})\n", pos.x, pos.y));
    }
    // Hidden/Fab Reference & Value properties matching rev A1 style
    let mirror_tag = if back_side { "\n\t\t\t\t(justify mirror)" } else { "" };
    out.push_str(&format!(
        "\t\t(property \"Reference\" \"{}\"\n\t\t\t(at 0 0 0)\n\t\t\t(layer \"{}\")\n\t\t\t(uuid \"a2000000-0000-4000-8000-{:012x}\")\n\t\t\t(effects\n\t\t\t\t(font (size 0.8 0.8) (thickness 0.12)){}\n\t\t\t)\n\t\t)\n",
        ref_des, fab_layer, uuid_seed * 16 + 2, mirror_tag
    ));
    out.push_str(&format!(
        "\t\t(property \"Value\" \"{}\"\n\t\t\t(at 0 0 0)\n\t\t\t(layer \"{}\")\n\t\t\t(uuid \"a2000000-0000-4000-8000-{:012x}\")\n\t\t\t(effects\n\t\t\t\t(font (size 0.8 0.8) (thickness 0.12)){}\n\t\t\t)\n\t\t)\n",
        value.replace('"', "'"), fab_layer, uuid_seed * 16 + 3, mirror_tag
    ));

    for ch in children {
        if matches!(
            ch.head.as_str(),
            "version" | "generator" | "generator_version" | "layer" | "property"
        ) {
            continue;
        }
        let mut snippet = raw[ch.start..ch.end].to_string();
        if back_side && ch.head != "model" {
            snippet = swap_layer_side(&snippet);
            snippet = mirror_y_in_sexp(&snippet);
        }
        if ch.head == "pad" {
            // Extract pad number
            let (pad_num, _) = read_token(&snippet, 4);
            if let Some((nid, nname)) = pad_nets.get(&pad_num) {
                if *nid > 0 {
                    // Insert (net N "NAME") right before closing ')'
                    let pos_close = snippet.rfind(')').unwrap();
                    let extra = if ref_des == "D2" && pad_num == "2" {
                        // Direct solid thermal connection to B.Cu GND for 500mW Zener heatsinking
                        " (zone_connect 2)"
                    } else {
                        ""
                    };
                    snippet.insert_str(pos_close, &format!(" (net {} \"{}\"){}", nid, nname, extra));
                }
            }
        }
        // Indent nicely
        for line in snippet.lines() {
            out.push_str("\t\t");
            out.push_str(line.trim_start());
            out.push('\n');
        }
    }
    out.push_str("\t)\n");
    Ok(out)
}

/// Update `(net ...)` on all pads of an existing rev A1 footprint block,
/// and optionally update Value or Position.
fn patch_existing_footprint(
    fp_sexp: &str,
    pad_nets: &HashMap<String, (u32, String)>,
    new_value: Option<&str>,
    new_at: Option<(f64, f64)>,
) -> Result<String> {
    let children = list_children(fp_sexp, 0, fp_sexp.len())?;
    let mut edits: Vec<(usize, usize, String)> = Vec::new();

    for ch in children {
        if ch.head == "at" {
            if let Some((nx, ny)) = new_at {
                // Keep rotation if present
                let inner = &fp_sexp[ch.start + 1..ch.end - 1];
                let toks: Vec<&str> = inner.split_whitespace().collect();
                let repl = if toks.len() >= 4 {
                    format!("(at {:.4} {:.4} {})", nx, ny, toks[3])
                } else {
                    format!("(at {:.4} {:.4})", nx, ny)
                };
                edits.push((ch.start, ch.end, repl));
            }
        } else if ch.head == "property" {
            if let Some(val) = new_value {
                let (pname, after) = read_token(fp_sexp, ch.start + 1 + "property".len());
                if pname == "Value" {
                    let b = fp_sexp.as_bytes();
                    let val_start = skip_ws(b, after);
                    let (_, val_end) = read_token(fp_sexp, val_start);
                    edits.push((val_start, val_end, format!("\"{}\"", val)));
                }
            }
        } else if ch.head == "pad" {
            let (pad_num, _) = read_token(fp_sexp, ch.start + 1 + "pad".len());
            if let Some((nid, nname)) = pad_nets.get(&pad_num) {
                let sub = list_children(fp_sexp, ch.start, ch.end)?;
                let net_span = sub.iter().find(|s| s.head == "net");
                if let Some(ns) = net_span {
                    if *nid > 0 {
                        edits.push((ns.start, ns.end, format!("(net {} \"{}\")", nid, nname)));
                    } else {
                        edits.push((ns.start, ns.end, String::new()));
                    }
                } else if *nid > 0 {
                    edits.push((
                        ch.end - 1,
                        ch.end - 1,
                        format!(" (net {} \"{}\")", nid, nname),
                    ));
                }
            }
        }
    }

    edits.sort_by(|a, b| b.0.cmp(&a.0));
    let mut out = fp_sexp.to_string();
    for (s, e, rep) in edits {
        out.replace_range(s..e, &rep);
    }
    Ok(out)
}

fn footprint_ref(fp_sexp: &str) -> Result<String> {
    let children = list_children(fp_sexp, 0, fp_sexp.len())?;
    for ch in children {
        if ch.head == "property" {
            let (pname, after) = read_token(fp_sexp, ch.start + 1 + "property".len());
            if pname == "Reference" {
                let (r, _) = read_token(fp_sexp, after);
                return Ok(r);
            }
        }
        if ch.head == "fp_text" {
            let (kind, after) = read_token(fp_sexp, ch.start + 1 + "fp_text".len());
            if kind == "reference" {
                let (r, _) = read_token(fp_sexp, after);
                return Ok(r);
            }
        }
    }
    Ok(String::new())
}

fn mod_path_for_lib(lib_id: &str) -> Result<std::path::PathBuf> {
    let (lib, name) = lib_id
        .split_once(':')
        .ok_or_else(|| anyhow!("bad footprint id: {}", lib_id))?;
    if lib == "nerv" {
        return Ok(Path::new("electronics/nerv/nerv.pretty").join(format!("{}.kicad_mod", name)));
    }
    Ok(Path::new("/tmp/kicad9_share/footprints")
        .join(format!("{}.pretty", lib))
        .join(format!("{}.kicad_mod", name)))
}

fn main() -> Result<()> {
    let pcb_json = fs::read_to_string("/tmp/nerv_eco_routed.pcb.json")?;
    let mut pcb: Pcb = serde_json::from_str(&pcb_json)?;
    println!(
        "Loaded routed A2 PCB: {} fps, {} traces, {} vias, {} zones",
        pcb.footprints.len(),
        pcb.traces.len(),
        pcb.vias.len(),
        pcb.zones.len()
    );

    // 0. Drop blind/micro power_stitch vias (JLC08161H-3313 uses standard through-vias only);
    //    rev A1 footprints already have through GND vias, and we place clean all-layer-clear
    //    through GND vias for the 7 new Rev A2 F.Cu GND pads below.
    let before_v = pcb.vias.len();
    pcb.vias.retain(|v| !matches!(v.via_type, Some(ViaType::Blind) | Some(ViaType::Micro)));
    println!("Dropped {} blind/micro vias -> {} through-vias kept", before_v - pcb.vias.len(), pcb.vias.len());

    // Place clean all-layer-clear through GND vias for the 7 new Rev A2 F.Cu GND pads
    let seg_dist = |p: Vec2, a: Vec2, b: Vec2| -> f64 {
        let abx = b.x - a.x;
        let aby = b.y - a.y;
        let l2 = abx * abx + aby * aby;
        if l2 < 1e-12 {
            return (p.x - a.x).hypot(p.y - a.y);
        }
        let t = (((p.x - a.x) * abx + (p.y - a.y) * aby) / l2).clamp(0.0, 1.0);
        (p.x - (a.x + t * abx)).hypot(p.y - (a.y + t * aby))
    };
    let is_clean_through_via = |pcb: &Pcb, pos: Vec2, net: &str| -> bool {
        let vr = 0.175; // 0.35mm dia / 2
        let dr = 0.075; // 0.15mm drill / 2
        if pos.x < 0.8 || pos.x > 84.2 || pos.y < 0.8 || pos.y > 55.2 {
            return false;
        }
        for tr in &pcb.traces {
            if tr.net == net {
                continue;
            }
            let d = seg_dist(pos, tr.start, tr.end);
            if d < vr + tr.width / 2.0 + 0.14 || d < dr + tr.width / 2.0 + 0.22 {
                return false;
            }
        }
        for v in &pcb.vias {
            let d = (pos.x - v.position.x).hypot(pos.y - v.position.y);
            if v.net == net {
                if d < 0.45 {
                    return false;
                }
                continue;
            }
            if d < vr + v.diameter / 2.0 + 0.15 || d < dr + v.drill / 2.0 + 0.28 {
                return false;
            }
        }
        for fp in &pcb.footprints {
            for p in &fp.pads {
                let w = vcad_ecad_pcb::geometry::pad_world_position(fp, p);
                let (hw, hh) = match p.shape {
                    vcad_ir::ecad::PadShape::Circle { diameter } => (diameter / 2.0, diameter / 2.0),
                    vcad_ir::ecad::PadShape::Rect { width, height }
                    | vcad_ir::ecad::PadShape::Oval { width, height }
                    | vcad_ir::ecad::PadShape::RoundRect { width, height, .. } => (width / 2.0, height / 2.0),
                    vcad_ir::ecad::PadShape::Custom { .. } => (0.5, 0.5),
                };
                let pr = hw.hypot(hh);
                let d = (pos.x - w.x).hypot(pos.y - w.y);
                if p.pad_type == PadType::NPTH {
                    let ndr = p.drill.as_ref().map(|x| x.diameter / 2.0).unwrap_or(0.5);
                    if d < vr + ndr + 0.25 {
                        return false;
                    }
                    continue;
                }
                if p.net.as_deref() == Some(net) {
                    continue;
                }
                if d < vr + pr + 0.22 {
                    return false;
                }
            }
        }
        true
    };
    let fcu_gnd_new = ["C404", "C504", "C604", "R76", "R77", "R86", "U28"];
    for r in fcu_gnd_new {
        let mut pad_pos = None;
        for fp in &pcb.footprints {
            if fp.reference == r {
                for p in &fp.pads {
                    if p.net.as_deref() == Some("GND") {
                        pad_pos = Some(vcad_ecad_pcb::geometry::pad_world_position(fp, p));
                        break;
                    }
                }
            }
        }
        if let Some(pp) = pad_pos {
            // Search concentric rings around pp for a 100% clean through-via spot + clear F.Cu stub
            let mut found = None;
            'search: for dist_i in 4..=24 {
                let dist = dist_i as f64 * 0.10;
                for ang_i in 0..36 {
                    let a = std::f64::consts::TAU * (ang_i as f64) / 36.0;
                    let cand = Vec2::new((pp.x + dist * a.cos()) * 20.0, (pp.y + dist * a.sin()) * 20.0);
                    let cand = Vec2::new(cand.x.round() / 20.0, cand.y.round() / 20.0);
                    if !is_clean_through_via(&pcb, cand, "GND") {
                        continue;
                    }
                    // Also check F.Cu stub pp -> cand doesn't cross any non-GND F.Cu trace/pad/via
                    let mut stub_ok = true;
                    for tr in &pcb.traces {
                        if tr.layer == PcbLayer::FCu && tr.net != "GND" {
                            // sample 8 points along stub
                            for k in 1..=8 {
                                let t = k as f64 / 8.0;
                                let q = Vec2::new(pp.x + t * (cand.x - pp.x), pp.y + t * (cand.y - pp.y));
                                if seg_dist(q, tr.start, tr.end) < 0.075 + tr.width / 2.0 + 0.12 {
                                    stub_ok = false;
                                    break;
                                }
                            }
                            if !stub_ok {
                                break;
                            }
                        }
                    }
                    if stub_ok {
                        found = Some(cand);
                        break 'search;
                    }
                }
            }
            if let Some(vp) = found {
                println!("  GND through-via for {} ({:.2},{:.2}) -> ({:.2},{:.2})", r, pp.x, pp.y, vp.x, vp.y);
                pcb.traces.push(Trace {
                    start: pp,
                    end: vp,
                    width: 0.15,
                    layer: PcbLayer::FCu,
                    net: "GND".to_string(),
                    source: Some(CopperSource::Autoroute),
                });
                pcb.vias.push(Via {
                    position: vp,
                    diameter: 0.35,
                    drill: 0.15,
                    start_layer: PcbLayer::FCu,
                    end_layer: PcbLayer::BCu,
                    net: "GND".to_string(),
                    source: Some(CopperSource::Autoroute),
                    via_type: Some(ViaType::Through),
                });
            } else {
                println!("  [warn] no clean through GND via found near {}", r);
            }
        }
    }

    // 1. Finish routing +5V_BK around U28 (SOT-583-8 0.50mm pitch) strictly off power planes (In1/In3/In4)
    {
        let mut opts = RouteOptions {
            through_vias_only: true,
            effort: 3.0,
            no_route_layers: vec![PcbLayer::In1Cu, PcbLayer::In3Cu, PcbLayer::In4Cu],
            ..Default::default()
        };
        opts.pour_policy.pour_power_rails = false;
        let res = route_all_with_opts(&pcb, 0.12, &["+5V_BK".to_string()], &opts);
        println!(
            "Pass +5V_BK @ 0.12mm: {:.1}%, +{}t/+{}v, unrouted={:?}",
            res.routability * 100.0,
            res.traces.len(),
            res.vias.len(),
            res.unrouted_nets
        );
        let snap = pcb.clone();
        for t in &res.traces {
            pcb.traces.push(Trace {
                start: t.start,
                end: t.end,
                width: t.width,
                layer: t.layer,
                net: t.net.clone(),
                source: Some(CopperSource::Autoroute),
            });
        }
        for v in &res.vias {
            let mut bv = v.to_board_via(&snap, Some(CopperSource::Autoroute));
            bv.start_layer = PcbLayer::FCu;
            bv.end_layer = PcbLayer::BCu;
            bv.via_type = Some(ViaType::Through);
            pcb.vias.push(bv);
        }
        // Snap any +5V_BK pad within 0.08mm of an autorouted +5V_BK trace endpoint directly to pad center
        for fp in &pcb.footprints {
            for p in &fp.pads {
                if p.net.as_deref() != Some("+5V_BK") {
                    continue;
                }
                let w = vcad_ecad_pcb::geometry::pad_world_position(fp, p);
                let pl = if fp.front { PcbLayer::FCu } else { PcbLayer::BCu };
                let mut best: Option<(f64, Vec2)> = None;
                for tr in &pcb.traces {
                    if tr.net == "+5V_BK" && tr.layer == pl {
                        for ep in [tr.start, tr.end] {
                            let d = (ep.x - w.x).hypot(ep.y - w.y);
                            if d > 1e-4 && d < 0.15 && best.map_or(true, |(bd, _)| d < bd) {
                                best = Some((d, ep));
                            }
                        }
                    }
                }
                if let Some((_, ep)) = best {
                    pcb.traces.push(Trace {
                        start: w,
                        end: ep,
                        width: 0.12,
                        layer: pl,
                        net: "+5V_BK".to_string(),
                        source: Some(CopperSource::Autoroute),
                    });
                }
            }
        }
    }
    // Connect R85.2 (10.00, 50.01) to PMUX_PR1 trace end (10.36, 50.05) on F.Cu
    pcb.traces.push(Trace {
        start: Vec2::new(10.00, 50.01),
        end: Vec2::new(10.36, 50.05),
        width: 0.10,
        layer: PcbLayer::FCu,
        net: "PMUX_PR1".to_string(),
        source: Some(CopperSource::Autoroute),
    });

    // Remove orphan stub from dropped U28.1 micro-via at (12.085, 48.75), then route U28.1 -> GND via (11.1185, 47.1444)
    pcb.traces.retain(|t| {
        !(t.net == "GND"
            && t.layer == PcbLayer::FCu
            && ((t.start.x - 11.76).hypot(t.start.y - 48.75) < 0.05
                && (t.end.x - 12.085).hypot(t.end.y - 48.75) < 0.05))
    });
    {
        let mut tmp = pcb.clone();
        let tag = "U28_GND_FIX".to_string();
        tmp.nets.push(Net {
            id: "9999".to_string(),
            name: tag.clone(),
        });
        for fp in &mut tmp.footprints {
            if fp.reference == "U28" {
                for p in &mut fp.pads {
                    if p.number == "1" {
                        p.net = Some(tag.clone());
                    }
                }
            }
        }
        // Relabel existing GND via at (11.1185, 47.1444) and its F.Cu stub to tag so router can enter it cleanly
        for v in &mut tmp.vias {
            if v.net == "GND" && (v.position.x - 11.1185).hypot(v.position.y - 47.1444) < 0.05 {
                v.net = tag.clone();
            }
        }
        for tr in &mut tmp.traces {
            if tr.net == "GND"
                && ((tr.start.x - 11.1185).hypot(tr.start.y - 47.1444) < 0.05
                    || (tr.end.x - 11.1185).hypot(tr.end.y - 47.1444) < 0.05)
            {
                tr.net = tag.clone();
            }
        }
        tmp.footprints.push(vcad_ir::ecad::Footprint {
            reference: "U28_GND_TGT".to_string(),
            value: String::new(),
            footprint_name: "via_tgt".to_string(),
            position: Vec2::new(11.1185, 47.1444),
            rotation: 0.0,
            front: true,
            pads: vec![vcad_ir::ecad::Pad {
                number: "1".to_string(),
                pad_type: PadType::SMD,
                shape: vcad_ir::ecad::PadShape::Circle { diameter: 0.35 },
                position: Vec2::new(0.0, 0.0),
                rotation: 0.0,
                drill: None,
                net: Some(tag.clone()),
                layers: vec![PcbLayer::FCu],
            }],
            graphics: vec![],
            model_3d: None,
            properties: Default::default(),
        });
        let mut opts_g = RouteOptions {
            through_vias_only: true,
            effort: 3.0,
            no_route_layers: vec![PcbLayer::In1Cu, PcbLayer::In3Cu, PcbLayer::In4Cu],
            ..Default::default()
        };
        opts_g.pour_policy.pour_power_rails = false;
        let rg = route_all_with_opts(&tmp, 0.12, &[tag.clone()], &opts_g);
        println!(
            "Pass U28.1 GND -> via (11.12,47.14): {:.1}%, +{}t/+{}v, unrouted={:?}",
            rg.routability * 100.0,
            rg.traces.len(),
            rg.vias.len(),
            rg.unrouted_nets
        );
        for d in &rg.diagnostics {
            println!("  u28 diag: {:?}", d);
        }
        let snap = pcb.clone();
        for t in &rg.traces {
            pcb.traces.push(Trace {
                start: t.start,
                end: t.end,
                width: t.width,
                layer: t.layer,
                net: "GND".to_string(),
                source: Some(CopperSource::Autoroute),
            });
        }
        for v in &rg.vias {
            let mut bv = v.to_board_via(&snap, Some(CopperSource::Autoroute));
            bv.net = "GND".to_string();
            bv.start_layer = PcbLayer::FCu;
            bv.end_layer = PcbLayer::BCu;
            bv.via_type = Some(ViaType::Through);
            pcb.vias.push(bv);
        }
        // Snap endpoints to exact U28.1 (11.76, 48.75) and target via (11.1185, 47.1444)
        for target_pt in [Vec2::new(11.76, 48.75), Vec2::new(11.1185, 47.1444)] {
            let mut best: Option<(f64, Vec2, PcbLayer)> = None;
            for t in &rg.traces {
                for ep in [t.start, t.end] {
                    let d = (ep.x - target_pt.x).hypot(ep.y - target_pt.y);
                    if d > 1e-4 && d < 0.20 && best.map_or(true, |(bd, _, _)| d < bd) {
                        best = Some((d, ep, t.layer));
                    }
                }
            }
            if let Some((_, ep, lay)) = best {
                pcb.traces.push(Trace {
                    start: target_pt,
                    end: ep,
                    width: 0.12,
                    layer: lay,
                    net: "GND".to_string(),
                    source: Some(CopperSource::Autoroute),
                });
            }
        }
    }

    // 2. Ensure every PTH pad lists all 8 copper layers & collect NPTH keepout holes for copper pour
    for fp in &mut pcb.footprints {
        for pad in &mut fp.pads {
            if pad.pad_type == PadType::THT {
                pad.layers = all_copper_layers();
            }
        }
    }
    let mut npth_cutouts: Vec<Vec<Vec2>> = Vec::new();
    for fp in &pcb.footprints {
        for pad in &fp.pads {
            if pad.pad_type == PadType::NPTH {
                let drill = pad.drill.as_ref().map(|d| d.diameter).unwrap_or(1.0);
                let r = drill / 2.0 + 0.25; // > 0.19 mm min_hole_clearance + chord margin
                let world = vcad_ecad_pcb::geometry::pad_world_position(fp, pad);
                let ring: Vec<Vec2> = circle_ring_ccw(world.x, world.y, r, 32)
                    .into_iter()
                    .map(|p| Vec2::new(p.x, p.y))
                    .collect();
                npth_cutouts.push(ring);
            }
        }
    }
    println!("Collected {} NPTH drill keepouts for vcad copper_pour", npth_cutouts.len());

    // 3. Build complete sorted Rev A2 net table
    let mut net_names: HashSet<String> = HashSet::new();
    for n in &pcb.nets {
        if !n.name.is_empty() {
            net_names.insert(n.name.clone());
        }
    }
    for fp in &pcb.footprints {
        for p in &fp.pads {
            if let Some(ref nn) = p.net {
                if !nn.is_empty() {
                    net_names.insert(nn.clone());
                }
            }
        }
    }
    for t in &pcb.traces {
        if !t.net.is_empty() {
            net_names.insert(t.net.clone());
        }
    }
    for v in &pcb.vias {
        if !v.net.is_empty() {
            net_names.insert(v.net.clone());
        }
    }
    let mut sorted_nets: Vec<String> = net_names.into_iter().collect();
    sorted_nets.sort();
    let mut net_id_map: BTreeMap<String, u32> = BTreeMap::new();
    net_id_map.insert(String::new(), 0);
    for (idx, name) in sorted_nets.iter().enumerate() {
        net_id_map.insert(name.clone(), (idx + 1) as u32);
    }
    pcb.nets = sorted_nets
        .iter()
        .enumerate()
        .map(|(i, name)| Net {
            id: format!("{}", i + 1),
            name: name.clone(),
        })
        .collect();

    // Map footprint ref -> pad net map + metadata
    let mut fp_pad_nets: HashMap<String, HashMap<String, (u32, String)>> = HashMap::new();
    let mut fp_by_ref: HashMap<String, &vcad_ir::ecad::Footprint> = HashMap::new();
    for fp in &pcb.footprints {
        let mut m = HashMap::new();
        for p in &fp.pads {
            let nname = p.net.clone().unwrap_or_default();
            let nid = *net_id_map.get(&nname).unwrap_or(&0);
            m.insert(p.number.clone(), (nid, nname));
        }
        fp_pad_nets.insert(fp.reference.clone(), m);
        fp_by_ref.insert(fp.reference.clone(), fp);
    }

    // 4. Parse rev A1 baseline KiCad PCB
    let a1_raw = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb")?;
    let root_start = a1_raw.find('(').ok_or_else(|| anyhow!("no root sexp"))?;
    let root_end = parse_sexp_end(a1_raw.as_bytes(), root_start)?;
    let top_items = list_children(&a1_raw, root_start, root_end)?;

    // Parse existing A1 zones for local power-stage fills & metadata
    let mut a1_zones: Vec<(String, String, String)> = Vec::new(); // (net, layer, sexp)
    let mut bcu_high_prio_polys: Vec<Poly> = Vec::new();
    for it in &top_items {
        if it.head == "zone" {
            let zs = &a1_raw[it.start..it.end];
            let zch = list_children(zs, 0, zs.len())?;
            let mut znet = String::new();
            let mut zlayer = String::new();
            for c in zch {
                if c.head == "net_name" {
                    let (v, _) = read_token(zs, c.start + 1 + "net_name".len());
                    znet = v;
                } else if c.head == "layer" {
                    let (v, _) = read_token(zs, c.start + 1 + "layer".len());
                    zlayer = v;
                }
            }
            if zlayer == "B.Cu" && znet != "GND" {
                // Collect B.Cu high-priority shunt pours (P2_SH, P5_SH) so B.Cu GND steps back
                if let Ok(ps) = parse_zone_filled_polys(zs) {
                    bcu_high_prio_polys.extend(ps);
                }
            }
            a1_zones.push((znet, zlayer, zs.to_string()));
        }
    }
    println!(
        "Parsed {} rev A1 zones ({} B.Cu high-prio polygons)",
        a1_zones.len(),
        bcu_high_prio_polys.len()
    );

    // 5. Refill the 4 full-board planes using vcad_ecad_pcb::copper_pour::fill_zones!
    let board_inset_ring = rounded_rect_ring(0.35, 0.35, 84.65, 55.65, 1.65, 8);
    let board_inset_vec2: Vec<Vec2> = board_inset_ring
        .iter()
        .map(|p| Vec2::new(p.x, p.y))
        .collect();

    // Build expanded B.Cu high-priority keepout holes for B.Cu GND zone
    let mut bcu_gnd_holes: Vec<Vec<Vec2>> = Vec::new();
    for zp in &a1_zones {
        if zp.1 == "B.Cu" && zp.0 != "GND" {
            // Find zone polygon bbox and expand by 0.28 mm
            let zs = &zp.2;
            let zch = list_children(zs, 0, zs.len())?;
            for c in zch {
                if c.head == "polygon" {
                    let sub = list_children(zs, c.start, c.end)?;
                    for s in sub {
                        if s.head == "pts" {
                            let xys = list_children(zs, s.start, s.end)?;
                            let (mut x0, mut y0, mut x1, mut y1) =
                                (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                            for xy in xys {
                                let inner = &zs[xy.start + 1..xy.end - 1];
                                let mut it = inner.split_whitespace();
                                let _ = it.next();
                                if let (Some(xs), Some(ys)) = (it.next(), it.next()) {
                                    if let (Ok(x), Ok(y)) = (xs.parse::<f64>(), ys.parse::<f64>()) {
                                        x0 = x0.min(x);
                                        y0 = y0.min(y);
                                        x1 = x1.max(x);
                                        y1 = y1.max(y);
                                    }
                                }
                            }
                            if x0.is_finite() {
                                let m = 0.38;
                                bcu_gnd_holes.push(vec![
                                    Vec2::new(x0 - m, y0 - m),
                                    Vec2::new(x0 - m, y1 + m),
                                    Vec2::new(x1 + m, y1 + m),
                                    Vec2::new(x1 + m, y0 - m),
                                ]);
                            }
                        }
                    }
                }
            }
        }
    }

    let mut pour_pcb = pcb.clone();
    pour_pcb.outline.cutouts = npth_cutouts.clone();
    pour_pcb.zones = vec![
        Zone {
            outline: board_inset_vec2.clone(),
            holes: vec![],
            net: "GND".to_string(),
            layer: PcbLayer::In1Cu,
            clearance: 0.22,
            min_area: 0.05,
            fill_type: vcad_ir::ecad::ZoneFillType::Solid,
            thermal_relief: ThermalReliefStyle::Direct,
            thermal_gap: Some(0.30),
            thermal_spoke_width: Some(0.40),
            priority: 0,
        },
        Zone {
            outline: board_inset_vec2.clone(),
            holes: vec![],
            net: "VBUS48".to_string(),
            layer: PcbLayer::In3Cu,
            clearance: 0.22,
            min_area: 0.05,
            fill_type: vcad_ir::ecad::ZoneFillType::Solid,
            thermal_relief: ThermalReliefStyle::Relief,
            thermal_gap: Some(0.30),
            thermal_spoke_width: Some(0.40),
            priority: 0,
        },
        Zone {
            outline: board_inset_vec2.clone(),
            holes: vec![],
            net: "+3V3".to_string(),
            layer: PcbLayer::In4Cu,
            clearance: 0.22,
            min_area: 0.05,
            fill_type: vcad_ir::ecad::ZoneFillType::Solid,
            thermal_relief: ThermalReliefStyle::Direct,
            thermal_gap: Some(0.30),
            thermal_spoke_width: Some(0.40),
            priority: 4,
        },
        Zone {
            outline: board_inset_vec2.clone(),
            holes: bcu_gnd_holes,
            net: "GND".to_string(),
            layer: PcbLayer::BCu,
            clearance: 0.25,
            min_area: 0.10,
            fill_type: vcad_ir::ecad::ZoneFillType::Solid,
            thermal_relief: ThermalReliefStyle::Relief,
            thermal_gap: Some(0.30),
            thermal_spoke_width: Some(0.40),
            priority: 0,
        },
    ];

    println!("Running vcad_ecad_pcb::copper_pour::fill_zones on 4 full-board planes...");
    let t0 = std::time::Instant::now();
    let filled_planes = fill_zones(&pour_pcb);
    println!(
        "vcad fill_zones completed in {:.2}s:",
        t0.elapsed().as_secs_f64()
    );
    let mut plane_kicad_polys: HashMap<(String, String), Vec<Vec<Vec2>>> = HashMap::new();
    for fz in &filled_planes {
        let bridged = rings_to_kicad_polygons(&fz.polygons);
        println!(
            "  {} on {}: {} raw rings -> {} KiCad bridged polygons",
            fz.net,
            layer_to_kicad(fz.layer),
            fz.polygons.len(),
            bridged.len()
        );
        plane_kicad_polys.insert(
            (fz.net.clone(), layer_to_kicad(fz.layer).to_string()),
            bridged,
        );
    }

    // 6. Clip the 21 local power-stage zones against ALL Rev A2 other-net copper & NPTH using vcad poly2d
    let clip_local_zone = |znet: &str, zlayer_str: &str, zs: &str| -> Result<Vec<Vec<Vec2>>> {
        let zlayer = kicad_to_layer(zlayer_str).ok_or_else(|| anyhow!("bad layer"))?;
        let base_polys = parse_zone_filled_polys(zs)?;
        if base_polys.is_empty() {
            return Ok(vec![]);
        }
        // Parse actual zone clearance from KiCad S-exp (e.g. 0.30 for priority-1 power pours, 0.20 otherwise)
        let mut z_clr = 0.20f64;
        if let Some(pos) = zs.find("(clearance ") {
            let rest = &zs[pos + "(clearance ".len()..];
            if let Some(end) = rest.find(')') {
                if let Ok(v) = rest[..end].trim().parse::<f64>() {
                    z_clr = v;
                }
            }
        }
        let clr = z_clr + 0.03; // +0.03mm chord margin for 32-gon circle voids
        let (mut zminx, mut zminy, mut zmaxx, mut zmaxy) =
            (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in &base_polys {
            for pt in &p.outer {
                zminx = zminx.min(pt.x);
                zminy = zminy.min(pt.y);
                zmaxx = zmaxx.max(pt.x);
                zmaxy = zmaxy.max(pt.y);
            }
        }
        let mut clips: Vec<Poly> = Vec::new();
        // Other-net traces on same layer
        for tr in &pour_pcb.traces {
            if tr.net == znet || tr.layer != zlayer {
                continue;
            }
            let r = tr.width / 2.0 + clr;
            if tr.start.x.max(tr.end.x) + r < zminx
                || tr.start.x.min(tr.end.x) - r > zmaxx
                || tr.start.y.max(tr.end.y) + r < zminy
                || tr.start.y.min(tr.end.y) - r > zmaxy
            {
                continue;
            }
            clips.push(capsule_poly(tr.start, tr.end, r));
        }
        // Other-net vias
        for v in &pour_pcb.vias {
            if v.net == znet {
                continue;
            }
            let r = v.diameter / 2.0 + clr;
            if v.position.x + r < zminx
                || v.position.x - r > zmaxx
                || v.position.y + r < zminy
                || v.position.y - r > zmaxy
            {
                continue;
            }
            clips.push(Poly::new(circle_ring_ccw(v.position.x, v.position.y, r, 32)));
        }
        // Other-net pads on same layer
        for fp in &pour_pcb.footprints {
            let fr = fp.rotation.to_radians();
            for pad in &fp.pads {
                if pad.net.as_deref() == Some(znet) || !pad.layers.contains(&zlayer) {
                    continue;
                }
                let w = vcad_ecad_pcb::geometry::pad_world_position(fp, pad);
                let (hw, hh) = match pad.shape {
                    vcad_ir::ecad::PadShape::Circle { diameter } => (diameter / 2.0, diameter / 2.0),
                    vcad_ir::ecad::PadShape::Rect { width, height }
                    | vcad_ir::ecad::PadShape::Oval { width, height }
                    | vcad_ir::ecad::PadShape::RoundRect { width, height, .. } => {
                        (width / 2.0, height / 2.0)
                    }
                    vcad_ir::ecad::PadShape::Custom { .. } => (0.5, 0.5),
                };
                let reach = hw.max(hh) + clr;
                if w.x + reach < zminx
                    || w.x - reach > zmaxx
                    || w.y + reach < zminy
                    || w.y - reach > zmaxy
                {
                    continue;
                }
                clips.push(oriented_rect_poly(w, hw + clr, hh + clr, fr + pad.rotation.to_radians()));
            }
        }
        // NPTH cutouts
        for cut in &npth_cutouts {
            let pts: Vec<Point2> = cut.iter().map(|v| Point2::new(v.x, v.y)).collect();
            clips.push(Poly::new(pts));
        }

        let res = if clips.is_empty() {
            base_polys
        } else {
            poly2d::difference(&base_polys, &clips)
        };
        let mut rings: Vec<Vec<Vec2>> = Vec::new();
        for p in res {
            if p.area() < 0.02 {
                continue;
            }
            rings.push(p.outer.into_iter().map(|q| Vec2::new(q.x, q.y)).collect());
            for h in p.holes {
                rings.push(h.into_iter().map(|q| Vec2::new(q.x, q.y)).collect());
            }
        }
        Ok(rings_to_kicad_polygons(&rings))
    };

    // 7. Assemble final Rev A2 KiCad 9 PCB file
    let mut out = String::with_capacity(a1_raw.len() + 1_000_000);
    out.push_str("(kicad_pcb\n");

    let replace_refs: HashSet<&str> = [
        "D2", "D4", "D5", "U28", "C304", "C404", "C504", "C604", "C704", "R76", "R77", "R84",
        "R85", "R86", "C89", "C90",
    ]
    .into_iter()
    .collect();

    let mut emitted_nets = false;
    let mut kept_fp_count = 0usize;

    for it in &top_items {
        match it.head.as_str() {
            "version" | "generator" | "generator_version" | "general" | "paper" | "layers"
            | "setup" | "gr_line" | "gr_arc" | "gr_rect" | "gr_circle" | "gr_poly" | "gr_text" => {
                out.push('\t');
                out.push_str(&a1_raw[it.start..it.end]);
                out.push('\n');
            }
            "net" => {
                if !emitted_nets {
                    emitted_nets = true;
                    out.push_str("\t(net 0 \"\")\n");
                    for (name, id) in &net_id_map {
                        if *id > 0 {
                            out.push_str(&format!("\t(net {} \"{}\")\n", id, name));
                        }
                    }
                }
            }
            "footprint" => {
                let fp_s = &a1_raw[it.start..it.end];
                let r = footprint_ref(fp_s)?;
                if replace_refs.contains(r.as_str()) {
                    continue;
                }
                if r == "NERV_SILK_FRONT" || r == "NERV_SILK_BACK" {
                    out.push('\t');
                    out.push_str(fp_s);
                    out.push('\n');
                    continue;
                }
                if let Some(pmap) = fp_pad_nets.get(&r) {
                    let new_val = match r.as_str() {
                        "C5" => Some("0.47u 25V X7R"),
                        "R304" | "R404" | "R504" | "R604" | "R704" => Some("10k (slew)"),
                        _ => None,
                    };
                    let new_at = if r == "U13" {
                        fp_by_ref.get("U13").map(|f| (f.position.x, f.position.y))
                    } else {
                        None
                    };
                    let mut patched = patch_existing_footprint(fp_s, pmap, new_val, new_at)?;
                    // Sync AMASS_XT30PW22_M courtyard y_max with updated nerv.pretty/AMASS_XT30PW22_M.kicad_mod (10.100)
                    if fp_s.contains("AMASS_XT30PW22_M") {
                        patched = patched.replace("(end 1.050 12.250)", "(end 1.050 10.100)");
                    }
                    out.push('\t');
                    out.push_str(&patched);
                    out.push('\n');
                    kept_fp_count += 1;
                } else {
                    println!("  [warn] dropping unknown rev A1 footprint {}", r);
                }
            }
            "segment" | "via" | "zone" => {
                // Re-emitted cleanly below
            }
            other => {
                println!("  [keep] top-level {}", other);
                out.push('\t');
                out.push_str(&a1_raw[it.start..it.end]);
                out.push('\n');
            }
        }
    }

    // Insert 14 Rev A2 new/replaced footprints from official KiCad 9 .kicad_mod files
    let new_refs = [
        "D2", "U28", "C304", "C404", "C504", "C604", "C704", "R76", "R77", "R84", "R85", "R86",
        "C89", "C90",
    ];
    for (idx, r) in new_refs.iter().enumerate() {
        let fp = fp_by_ref
            .get(*r)
            .ok_or_else(|| anyhow!("missing {} in A2 PCB", r))?;
        let pmap = fp_pad_nets
            .get(*r)
            .ok_or_else(|| anyhow!("missing pad nets for {}", r))?;
        let mod_path = mod_path_for_lib(&fp.footprint_name)?;
        let back_side = fp.front == false;
        let block = build_footprint_from_mod(
            &fp.footprint_name,
            &mod_path,
            &fp.reference,
            &fp.value,
            fp.position,
            fp.rotation,
            back_side,
            pmap,
            idx + 1,
        )?;
        out.push_str(&block);
    }
    println!(
        "Emitted {} kept A1 footprints + {} new/replaced A2 footprints",
        kept_fp_count,
        new_refs.len()
    );

    // Emit all Rev A2 traces
    for (idx, tr) in pcb.traces.iter().enumerate() {
        let nid = *net_id_map.get(&tr.net).unwrap_or(&0);
        out.push_str(&format!(
            "\t(segment (start {:.4} {:.4}) (end {:.4} {:.4}) (width {:.4}) (layer \"{}\") (net {}) (uuid \"a2100000-0000-4000-8000-{:012x}\"))\n",
            tr.start.x,
            tr.start.y,
            tr.end.x,
            tr.end.y,
            tr.width,
            layer_to_kicad(tr.layer),
            nid,
            idx + 1
        ));
    }

    // Emit all Rev A2 vias as standard through-vias (JLC08161H-3313 8-layer standard stackup, no HDI blind/micro vias)
    for (idx, v) in pcb.vias.iter().enumerate() {
        let nid = *net_id_map.get(&v.net).unwrap_or(&0);
        out.push_str(&format!(
            "\t(via (at {:.4} {:.4}) (size {:.4}) (drill {:.4}) (layers \"F.Cu\" \"B.Cu\") (net {}) (uuid \"a2200000-0000-4000-8000-{:012x}\"))\n",
            v.position.x,
            v.position.y,
            v.diameter,
            v.drill,
            nid,
            idx + 1
        ));
    }

    // Emit all 25 zones with updated net IDs and vcad-computed (filled_polygon ...)
    for (znet, zlayer, zs) in &a1_zones {
        let nid = *net_id_map.get(znet).unwrap_or(&0);
        let zch = list_children(zs, 0, zs.len())?;
        let mut z_out = String::new();
        z_out.push_str("\t(zone\n");
        for c in &zch {
            if c.head == "filled_polygon" {
                continue;
            } else if c.head == "net" {
                z_out.push_str(&format!("\t\t(net {})\n", nid));
            } else if c.head == "polygon" && zlayer == "In4.Cu" && znet == "+3V3" {
                // Clean up oversized 119.6x74.6 outline to actual 85x56 board
                z_out.push_str("\t\t(polygon (pts");
                for p in &board_inset_vec2 {
                    z_out.push_str(&format!(" (xy {:.4} {:.4})", p.x, p.y));
                }
                z_out.push_str("))\n");
            } else {
                z_out.push_str("\t\t");
                z_out.push_str(&zs[c.start..c.end]);
                z_out.push('\n');
            }
        }

        let filled_polys = if let Some(p) = plane_kicad_polys.get(&(znet.clone(), zlayer.clone())) {
            p.clone()
        } else {
            let p = clip_local_zone(znet, zlayer, zs)?;
            println!("  local {} on {}: {} bridged polygons", znet, zlayer, p.len());
            p
        };

        for poly in filled_polys {
            z_out.push_str(&format!("\t\t(filled_polygon\n\t\t\t(layer \"{}\")\n\t\t\t(pts\n", zlayer));
            for pt in poly {
                z_out.push_str(&format!("\t\t\t\t(xy {:.4} {:.4})\n", pt.x, pt.y));
            }
            z_out.push_str("\t\t\t)\n\t\t)\n");
        }
        z_out.push_str("\t)\n");
        out.push_str(&z_out);
    }

    out.push_str(")\n");

    let out_path = "/tmp/nerv_a2_assembled.kicad_pcb";
    fs::write(out_path, &out)?;
    println!("Wrote {} ({} bytes)", out_path, out.len());

    // Save updated PCB JSON too
    fs::write("/tmp/nerv_a2_assembled.pcb.json", serde_json::to_string(&pcb)?)?;
    Ok(())
}
