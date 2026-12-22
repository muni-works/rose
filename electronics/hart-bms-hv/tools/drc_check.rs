use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;

const BOARD_W: f64 = 110.0;
const BOARD_H: f64 = 66.0;

#[derive(Clone, Debug)]
enum Sexp {
    Atom(String),
    List(Vec<Sexp>),
}
impl Sexp {
    fn as_atom(&self) -> Option<&str> {
        match self { Sexp::Atom(s) => Some(s), _ => None }
    }
    fn as_list(&self) -> Option<&[Sexp]> {
        match self { Sexp::List(v) => Some(v), _ => None }
    }
    fn tag(&self) -> Option<&str> {
        self.as_list()?.first()?.as_atom()
    }
    fn find(&self, name: &str) -> Option<&[Sexp]> {
        for item in self.as_list()? {
            if item.tag() == Some(name) { return item.as_list(); }
        }
        None
    }
}

fn parse_sexp(input: &str) -> Sexp {
    let bytes = input.as_bytes();
    let mut i = 0;
    fn skip_ws(b: &[u8], i: &mut usize) {
        while *i < b.len() && b[*i].is_ascii_whitespace() { *i += 1; }
    }
    fn parse_one(b: &[u8], i: &mut usize) -> Sexp {
        skip_ws(b, i);
        if *i >= b.len() { return Sexp::Atom(String::new()); }
        if b[*i] == b'(' {
            *i += 1;
            let mut list = Vec::new();
            loop {
                skip_ws(b, i);
                if *i >= b.len() || b[*i] == b')' {
                    if *i < b.len() { *i += 1; }
                    break;
                }
                list.push(parse_one(b, i));
            }
            Sexp::List(list)
        } else if b[*i] == b'"' {
            *i += 1;
            let mut s = String::new();
            while *i < b.len() && b[*i] != b'"' {
                if b[*i] == b'\\' && *i + 1 < b.len() { *i += 1; }
                s.push(b[*i] as char);
                *i += 1;
            }
            if *i < b.len() { *i += 1; }
            Sexp::Atom(s)
        } else {
            let st = *i;
            while *i < b.len() && !b[*i].is_ascii_whitespace() && b[*i] != b'(' && b[*i] != b')' { *i += 1; }
            Sexp::Atom(String::from_utf8_lossy(&b[st..*i]).into_owned())
        }
    }
    parse_one(bytes, &mut i)
}

fn f64_at(l: &[Sexp], i: usize) -> f64 {
    l.get(i).and_then(|e| e.as_atom()).and_then(|s| s.parse().ok()).unwrap_or(0.0)
}
fn usize_at(l: &[Sexp], i: usize) -> usize {
    l.get(i).and_then(|e| e.as_atom()).and_then(|s| s.parse().ok()).unwrap_or(0)
}

struct Pad {
    x: f64, y: f64, hx: f64, hy: f64, net: usize, layers: [bool; 4], drill: f64,
    // Real copper: round pads are a circle; custom pads are the union of their
    // primitive bboxes (world frame). Empty `parts` + no `radius` = the rect above with
    // `corner`-rounded corners (oval, roundrect).
    radius: Option<f64>,
    corner: f64,
    parts: Vec<(f64, f64, f64, f64)>,
    fp: usize,
}
struct Seg {
    x1: f64, y1: f64, x2: f64, y2: f64, width: f64, layer: usize, net: usize,
    // index among every (segment ...) item in file order, for DRC_SNAP rewrites
    ord: usize,
}
struct Via {
    x: f64, y: f64, size: f64, drill: f64, net: usize,
    // copper layers the via spans (micro/blind vias do not reach every layer)
    layers: [bool; 4],
    micro: bool,
}
struct Zone {
    net: usize, layer: usize, prio: usize, pts: Vec<(f64, f64)>, fills: Vec<(f64, f64, f64, f64)>,
}

fn dist_pt_seg(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let l2 = dx * dx + dy * dy;
    if l2 < 1e-12 { return (px - x1).hypot(py - y1); }
    let t = (((px - x1) * dx + (py - y1) * dy) / l2).clamp(0.0, 1.0);
    (px - (x1 + t * dx)).hypot(py - (y1 + t * dy))
}

fn segs_intersect(a1: (f64, f64), a2: (f64, f64), b1: (f64, f64), b2: (f64, f64)) -> bool {
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let d1 = cross(b1, b2, a1);
    let d2 = cross(b1, b2, a2);
    let d3 = cross(a1, a2, b1);
    let d4 = cross(a1, a2, b2);
    ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0)) && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0))
}

fn dist_seg_seg(a: &Seg, b: &Seg) -> f64 {
    if segs_intersect((a.x1, a.y1), (a.x2, a.y2), (b.x1, b.y1), (b.x2, b.y2)) {
        return 0.0;
    }
    dist_pt_seg(a.x1, a.y1, b.x1, b.y1, b.x2, b.y2)
        .min(dist_pt_seg(a.x2, a.y2, b.x1, b.y1, b.x2, b.y2))
        .min(dist_pt_seg(b.x1, b.y1, a.x1, a.y1, a.x2, a.y2))
        .min(dist_pt_seg(b.x2, b.y2, a.x1, a.y1, a.x2, a.y2))
}

fn dist_pt_rect(px: f64, py: f64, rx: f64, ry: f64, hx: f64, hy: f64) -> f64 {
    let dx = (px - rx).abs() - hx;
    let dy = (py - ry).abs() - hy;
    dx.max(0.0).hypot(dy.max(0.0))
}

fn seg_hits_rect(s: &Seg, rx: f64, ry: f64, hx: f64, hy: f64) -> bool {
    // Liang-Barsky clip of the segment against the rect
    let (dx, dy) = (s.x2 - s.x1, s.y2 - s.y1);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [(-dx, s.x1 - (rx - hx)), (dx, (rx + hx) - s.x1), (-dy, s.y1 - (ry - hy)), (dy, (ry + hy) - s.y1)] {
        if p == 0.0 { if q < 0.0 { return false; } continue; }
        let r = q / p;
        if p < 0.0 { if r > t1 { return false; } t0 = t0.max(r); } else { if r < t0 { return false; } t1 = t1.min(r); }
    }
    true
}
fn dist_seg_box(s: &Seg, rx: f64, ry: f64, hx: f64, hy: f64) -> f64 {
    if seg_hits_rect(s, rx, ry, hx, hy) { return 0.0; }
    let mut best = dist_pt_rect(s.x1, s.y1, rx, ry, hx, hy).min(dist_pt_rect(s.x2, s.y2, rx, ry, hx, hy));
    for (cx, cy) in [(rx - hx, ry - hy), (rx + hx, ry - hy), (rx + hx, ry + hy), (rx - hx, ry + hy)] {
        best = best.min(dist_pt_seg(cx, cy, s.x1, s.y1, s.x2, s.y2));
    }
    best
}
// Exact distance from a segment centreline to a pad's real copper.
fn dist_seg_rect(s: &Seg, p: &Pad) -> f64 {
    if let Some(r) = p.radius { return (dist_pt_seg(p.x, p.y, s.x1, s.y1, s.x2, s.y2) - r).max(0.0); }
    if p.parts.is_empty() { return (dist_seg_box(s, p.x, p.y, p.hx - p.corner, p.hy - p.corner) - p.corner).max(0.0); }
    p.parts.iter().map(|&(x, y, hx, hy)| dist_seg_box(s, x, y, hx, hy)).fold(f64::MAX, f64::min)
}
// Axis-aligned box (centre, half sizes) of a zone outline.
fn zone_box(z: &Zone) -> (f64, f64, f64, f64) {
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for &(x, y) in &z.pts { x0 = x0.min(x); x1 = x1.max(x); y0 = y0.min(y); y1 = y1.max(y); }
    ((x0 + x1) * 0.5, (y0 + y1) * 0.5, (x1 - x0) * 0.5, (y1 - y0) * 0.5)
}
fn pad_boxes(p: &Pad) -> Vec<(f64, f64, f64, f64)> {
    if p.parts.is_empty() { vec![(p.x, p.y, p.hx, p.hy)] } else { p.parts.clone() }
}
// Edge-to-edge distance between two pads (round pads exact, others as their boxes).
fn pad_pad_dist(a: &Pad, b: &Pad) -> f64 {
    if let Some(r) = a.radius { return dist_pt_pad(a.x, a.y, b) - r; }
    if let Some(r) = b.radius { return dist_pt_pad(b.x, b.y, a) - r; }
    let mut best = f64::MAX;
    for (ax, ay, ahx, ahy) in pad_boxes(a) { for (bx, by, bhx, bhy) in pad_boxes(b) {
        let dx = ((ax - bx).abs() - ahx - bhx).max(0.0);
        let dy = ((ay - by).abs() - ahy - bhy).max(0.0);
        best = best.min(dx.hypot(dy));
    } }
    best
}
fn dist_pt_pad(px: f64, py: f64, p: &Pad) -> f64 {
    if let Some(r) = p.radius { return ((px - p.x).hypot(py - p.y) - r).max(0.0); }
    if p.parts.is_empty() { return (dist_pt_rect(px, py, p.x, p.y, p.hx - p.corner, p.hy - p.corner) - p.corner).max(0.0); }
    p.parts.iter().map(|&(x, y, hx, hy)| dist_pt_rect(px, py, x, y, hx, hy)).fold(f64::MAX, f64::min)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pcb_path = args.get(1).map(|s| s.as_str()).unwrap_or("electronics/hart-bms-hv/hart_bms_hv.kicad_pcb");
    let raw = fs::read_to_string(pcb_path).expect("read pcb");
    let root = parse_sexp(&raw);
    let top = root.as_list().expect("top");

    let mut net_names: HashMap<usize, String> = HashMap::new();
    let mut name_to_net: HashMap<String, usize> = HashMap::new();
    let mut pads: Vec<Pad> = Vec::new();
    let mut segs: Vec<Seg> = Vec::new();
    let mut vias: Vec<Via> = Vec::new();
    let mut zones: Vec<Zone> = Vec::new();
    let mut fp_idx = 0usize;
    let mut seg_ord = 0usize;

    for item in top {
        match item.tag() {
            Some("net") => {
                let l = item.as_list().unwrap();
                let id = usize_at(l, 1);
                let name = l.get(2).and_then(|e| e.as_atom()).unwrap_or("").to_string();
                net_names.insert(id, name.clone());
                name_to_net.insert(name, id);
            }
            Some("footprint") => {
                fp_idx += 1;
                let l = item.as_list().unwrap();
                let fp_at = item.find("at").unwrap();
                let fx = f64_at(fp_at, 1);
                let fy = f64_at(fp_at, 2);
                let frot = f64_at(fp_at, 3);
                let rad = -frot.to_radians();
                let (sin_r, cos_r) = rad.sin_cos();
                for sub in l {
                    if sub.tag() != Some("pad") { continue; }
                    let pat = match sub.find("at") { Some(v) => v, None => continue };
                    let lx = f64_at(pat, 1);
                    let ly = f64_at(pat, 2);
                    let prot = f64_at(pat, 3);
                    let bx = fx + lx * cos_r - ly * sin_r;
                    let by = fy + lx * sin_r + ly * cos_r;
                    let psize = match sub.find("size") { Some(v) => v, None => continue };
                    let sw = f64_at(psize, 1);
                    let sh = f64_at(psize, 2);
                    let eff_rot = prot.rem_euclid(180.0);
                    let (hx, hy) = if (eff_rot - 90.0).abs() < 45.0 { (sh * 0.5, sw * 0.5) } else { (sw * 0.5, sh * 0.5) };
                    let mut layers = [false; 4];
                    if let Some(ll) = sub.find("layers") {
                        for tok in &ll[1..] {
                            match tok.as_atom() {
                                Some("F.Cu") => layers[0] = true,
                                Some("In1.Cu") => layers[1] = true,
                                Some("In2.Cu") => layers[2] = true,
                                Some("B.Cu") => layers[3] = true,
                                Some("*.Cu") => layers = [true; 4],
                                _ => {}
                            }
                        }
                    }
                    if !layers.iter().any(|&b| b) { continue; }
                    let drill = sub.find("drill").map(|d| f64_at(d, 1)).unwrap_or(0.0);
                    let net = sub.find("net").map(|n| usize_at(n, 1)).unwrap_or(0);
                    let shape = sub.as_list().unwrap().get(3).and_then(|e| e.as_atom()).unwrap_or("");
                    let radius = if shape == "circle" || (shape == "oval" && sw == sh) { Some(sw.max(sh) * 0.5) } else { None };
                    let corner = match shape {
                        "oval" => sw.min(sh) * 0.5,
                        "roundrect" => sub.find("roundrect_rratio").map(|r| f64_at(r, 1)).unwrap_or(0.25) * sw.min(sh),
                        _ => 0.0,
                    };
                    let mut parts = Vec::new();
                    if shape == "custom" {
                        // anchor + every gr_poly primitive, as bboxes rotated into the world frame
                        let (ps, pc) = (-prot.to_radians()).sin_cos();
                        let swap = (eff_rot - 90.0).abs() < 45.0;
                        let mut push_local = |x0: f64, y0: f64, x1: f64, y1: f64| {
                            let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
                            let (lhx, lhy) = ((x1 - x0).abs() * 0.5, (y1 - y0).abs() * 0.5);
                            let (wx, wy) = (bx + cx * pc - cy * ps, by + cx * ps + cy * pc);
                            parts.push(if swap { (wx, wy, lhy, lhx) } else { (wx, wy, lhx, lhy) });
                        };
                        push_local(-sw * 0.5, -sh * 0.5, sw * 0.5, sh * 0.5);
                        if let Some(prims) = sub.find("primitives") {
                            for prim in &prims[1..] {
                                if prim.tag() != Some("gr_poly") { continue; }
                                let Some(pts) = prim.find("pts") else { continue };
                                let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
                                for pt in &pts[1..] {
                                    let Some(pl) = pt.as_list() else { continue };
                                    let (x, y) = (f64_at(pl, 1), f64_at(pl, 2));
                                    x0 = x0.min(x); x1 = x1.max(x); y0 = y0.min(y); y1 = y1.max(y);
                                }
                                if x0 <= x1 { push_local(x0, y0, x1, y1); }
                            }
                        }
                    }
                    pads.push(Pad { x: bx, y: by, hx, hy, net, layers, drill, radius, corner, parts, fp: fp_idx });
                }
            }
            Some("segment") => {
                let ord = seg_ord;
                seg_ord += 1;
                let st = item.find("start").unwrap();
                let en = item.find("end").unwrap();
                let w = f64_at(item.find("width").unwrap(), 1);
                let lyr = item.find("layer").unwrap()[1].as_atom().unwrap();
                let layer = match lyr { "F.Cu" => 0, "In1.Cu" => 1, "In2.Cu" => 2, "B.Cu" => 3, _ => continue };
                let net = usize_at(item.find("net").unwrap(), 1);
                segs.push(Seg { x1: f64_at(st, 1), y1: f64_at(st, 2), x2: f64_at(en, 1), y2: f64_at(en, 2), width: w, layer, net, ord });
            }
            Some("via") => {
                let at = item.find("at").unwrap();
                let size = f64_at(item.find("size").unwrap(), 1);
                let drill = f64_at(item.find("drill").unwrap(), 1);
                let net = usize_at(item.find("net").unwrap(), 1);
                let l = item.as_list().unwrap();
                let micro = l.iter().any(|e| e.as_atom() == Some("micro") || e.as_atom() == Some("blind"));
                let idx = |n: &str| match n { "F.Cu" => Some(0), "In1.Cu" => Some(1), "In2.Cu" => Some(2), "B.Cu" => Some(3), _ => None };
                let mut layers = [true; 4];
                if let Some(ll) = item.find("layers") {
                    let ends: Vec<usize> = ll[1..].iter().filter_map(|e| e.as_atom()).filter_map(idx).collect();
                    if let (Some(&a), Some(&b)) = (ends.iter().min(), ends.iter().max()) {
                        layers = [false; 4];
                        for k in a..=b { layers[k] = true; }
                    }
                }
                vias.push(Via { x: f64_at(at, 1), y: f64_at(at, 2), size, drill, net, layers, micro });
            }
            Some("zone") => {
                let net = item.find("net").map(|n| usize_at(n, 1)).unwrap_or(0);
                let lyr = item.find("layer").and_then(|l| l.get(1)).and_then(|e| e.as_atom()).unwrap_or("");
                let layer = match lyr { "F.Cu" => 0, "In1.Cu" => 1, "In2.Cu" => 2, "B.Cu" => 3, _ => continue };
                let mut pts = Vec::new();
                if let Some(poly) = item.find("polygon") {
                    for sub in poly {
                        if sub.tag() == Some("pts") {
                            for pt in sub.as_list().unwrap() {
                                if pt.tag() == Some("xy") {
                                    let pl = pt.as_list().unwrap();
                                    pts.push((f64_at(pl, 1), f64_at(pl, 2)));
                                }
                            }
                        }
                    }
                }
                let mut fills = Vec::new();
                for sub in item.as_list().unwrap() {
                    if sub.tag() == Some("filled_polygon") {
                        if let Some(pts_node) = sub.find("pts") {
                            let mut fx0 = f64::MAX; let mut fx1 = f64::MIN;
                            let mut fy0 = f64::MAX; let mut fy1 = f64::MIN;
                            let mut cnt = 0usize;
                            for pt in pts_node {
                                if pt.tag() == Some("xy") {
                                    let pl = pt.as_list().unwrap();
                                    let x = f64_at(pl, 1);
                                    let y = f64_at(pl, 2);
                                    fx0 = fx0.min(x); fx1 = fx1.max(x);
                                    fy0 = fy0.min(y); fy1 = fy1.max(y);
                                    cnt += 1;
                                }
                            }
                            if cnt >= 3 { fills.push((fx0, fy0, fx1, fy1)); }
                        }
                    }
                }
                let prio = item.find("priority").map(|p| usize_at(p, 1)).unwrap_or(0);
                zones.push(Zone { net, layer, prio, pts, fills });
            }
            _ => {}
        }
    }

    // HV board: the plane (ground-reference) net is B_NEG. Override with argv[2].
    let gnd_name = args.get(2).map(|s| s.as_str()).unwrap_or("B_NEG");
    // A board without that net has no plane to skip.
    let gnd_net = name_to_net.get(gnd_name).copied().unwrap_or(usize::MAX);
    // KiCad 10 writes nets by name only; this parser would read them all as net 0 and find nothing.
    if !pads.iter().any(|p| p.net != 0) {
        eprintln!("drc_check: no pad has a net number. Boards saved by KiCad 10 are not supported: check the board vcad wrote.");
        std::process::exit(2);
    }
    println!("Parsed: {} pads, {} segs, {} vias, {} zones", pads.len(), segs.len(), vias.len(), zones.len());
    let n_micro = vias.iter().filter(|v| v.micro).count();
    if n_micro > 0 {
        println!("  [FAB] {} micro/blind vias (HDI) - not on a standard through-via 4L stackup", n_micro);
    }

    // Two nets' pours on one layer at the same priority: which one gets the copper is undefined,
    // and KiCad can break up either (seen with a router-made +3V3 pour over the pack pours).
    let rival = |a: &Zone, b: &Zone, tie: bool| {
        let ((ax, ay, ahx, ahy), (bx, by, bhx, bhy)) = (zone_box(a), zone_box(b));
        a.net != 0 && b.net != 0 && a.net != b.net && a.layer == b.layer && (if tie { a.prio == b.prio } else { a.prio <= b.prio })
            && (ax - bx).abs() < ahx + bhx && (ay - by).abs() < ahy + bhy
    };
    let mut pour_fights = 0usize;
    for i in 0..zones.len() { for j in (i + 1)..zones.len() {
        if rival(&zones[i], &zones[j], true) {
            println!("  [POUR FIGHT] {} and {} pours overlap on L{} at priority {}", net_names[&zones[i].net], net_names[&zones[j].net], zones[i].layer, zones[i].prio);
            pour_fights += 1;
        }
    } }
    println!("DRC Pours of different nets overlapping at equal priority: {}", pour_fights);

    // A zone only counts as connecting copper if no other-net track or via sits inside it.
    // This tool does not compute fills, so a pour that routing cuts up may be in pieces.
    let solid: Vec<bool> = zones.iter().map(|z| {
        if z.pts.len() < 3 { return false; }
        let (cx, cy, hx, hy) = zone_box(z);
        let ok = !segs.iter().any(|s| s.layer == z.layer && s.net != z.net && dist_seg_box(s, cx, cy, hx, hy) < s.width * 0.5)
            && !vias.iter().any(|v| v.layers[z.layer] && v.net != z.net && dist_pt_rect(v.x, v.y, cx, cy, hx, hy) < v.size * 0.5)
            && !zones.iter().any(|o| rival(z, o, false));
        if !ok && z.net != gnd_net {
            println!("  [NOTE] {} pour on L{} is cut by other nets: not counted as a connection", net_names.get(&z.net).map(|s| s.as_str()).unwrap_or("?"), z.layer);
        }
        ok
    }).collect();

    // 1. Connectivity check on all non-GND nets
    let mut nets_with_pads: HashSet<usize> = HashSet::new();
    for p in &pads {
        if p.net != 0 && p.net != gnd_net { nets_with_pads.insert(p.net); }
    }
    let mut unconn_links = 0usize;
    for &net in &nets_with_pads {
        let npads: Vec<usize> = pads.iter().enumerate().filter(|(_, p)| p.net == net).map(|(i, _)| i).collect();
        if npads.len() <= 1 { continue; }
        let nsegs: Vec<usize> = segs.iter().enumerate().filter(|(_, s)| s.net == net).map(|(i, _)| i).collect();
        let nvias: Vec<usize> = vias.iter().enumerate().filter(|(_, v)| v.net == net).map(|(i, _)| i).collect();
        let np = npads.len();
        let ns = nsegs.len();
        let nv = nvias.len();
        // Same-net zones (rule-area outlines; the fill is assumed whole, see the fragment check).
        let nzones: Vec<usize> = zones.iter().enumerate().filter(|(i, z)| z.net == net && solid[*i]).map(|(i, _)| i).collect();
        let nz = nzones.len();
        let mut uf: Vec<usize> = (0..(np + ns + nv + nz)).collect();
        fn find(uf: &mut [usize], mut x: usize) -> usize {
            while uf[x] != x { uf[x] = uf[uf[x]]; x = uf[x]; }
            x
        }
        let union = |uf: &mut [usize], a: usize, b: usize| {
            let ra = find(uf, a); let rb = find(uf, b);
            if ra != rb { uf[ra] = rb; }
        };
        for i in 0..ns {
            let s = &segs[nsegs[i]];
            for j in (i + 1)..ns {
                let s2 = &segs[nsegs[j]];
                // KiCad anchors: an end of one track inside the other track's copper (mid-span
                // crossings do not connect in KiCad)
                let end_on = |a: &Seg, b: &Seg| [(a.x1, a.y1), (a.x2, a.y2)].iter().any(|&(x, y)| dist_pt_seg(x, y, b.x1, b.y1, b.x2, b.y2) <= b.width * 0.5 + 0.0005);
                if s.layer == s2.layer && (end_on(s, s2) || end_on(s2, s)) {
                    union(&mut uf, np + i, np + j);
                }
            }
            for p in 0..np {
                let pad = &pads[npads[p]];
                // copper overlap, as KiCad 10 does; marginal overlaps still show up as dangling ends
                if pad.layers[s.layer] && dist_seg_rect(s, pad) <= s.width * 0.5 {
                    union(&mut uf, p, np + i);
                }
            }
            for v in 0..nv {
                let via = &vias[nvias[v]];
                // KiCad anchors: the via centre on the track, or a track end inside the via
                let end_in = (s.x1 - via.x).hypot(s.y1 - via.y).min((s.x2 - via.x).hypot(s.y2 - via.y)) <= via.size * 0.5;
                if via.layers[s.layer] && (end_in || dist_pt_seg(via.x, via.y, s.x1, s.y1, s.x2, s.y2) <= s.width * 0.5) {
                    union(&mut uf, np + i, np + ns + v);
                }
            }
        }
        for v in 0..nv {
            let via = &vias[nvias[v]];
            for p in 0..np {
                let pad = &pads[npads[p]];
                if (0..4).any(|k| via.layers[k] && pad.layers[k]) && dist_pt_pad(via.x, via.y, pad) <= via.size * 0.5 {
                    union(&mut uf, p, np + ns + v);
                }
            }
        }
        for zi in 0..nz {
            let z = &zones[nzones[zi]];
            let (cx, cy, hx, hy) = zone_box(z);
            let zn = np + ns + nv + zi;
            for p in 0..np {
                let pad = &pads[npads[p]];
                if pad.layers[z.layer] && pad_boxes(pad).iter().any(|&(x, y, ph, pv)| (x - cx).abs() <= ph + hx && (y - cy).abs() <= pv + hy) { union(&mut uf, p, zn); }
            }
            for i in 0..ns {
                let s = &segs[nsegs[i]];
                if s.layer == z.layer && dist_seg_box(s, cx, cy, hx, hy) <= s.width * 0.5 { union(&mut uf, np + i, zn); }
            }
            for v in 0..nv {
                let via = &vias[nvias[v]];
                if via.layers[z.layer] && dist_pt_rect(via.x, via.y, cx, cy, hx, hy) <= via.size * 0.5 { union(&mut uf, np + ns + v, zn); }
            }
            for zj in (zi + 1)..nz {
                let z2 = &zones[nzones[zj]];
                let (c2x, c2y, h2x, h2y) = zone_box(z2);
                if z2.layer == z.layer && (cx - c2x).abs() < hx + h2x - 0.1 && (cy - c2y).abs() < hy + h2y - 0.1 { union(&mut uf, zn, np + ns + nv + zj); }
            }
        }
        let mut roots: HashSet<usize> = HashSet::new();
        for p in 0..np { roots.insert(find(&mut uf, p)); }
        if roots.len() > 1 {
            println!("  [UNCONNECTED] {} ({} islands)", net_names[&net], roots.len());
            if std::env::var_os("DRC_VERBOSE").is_some() {
                let mut by_root: HashMap<usize, Vec<String>> = HashMap::new();
                for p in 0..np {
                    let pad = &pads[npads[p]];
                    by_root.entry(find(&mut uf, p)).or_default().push(format!("({:.2},{:.2})", pad.x, pad.y));
                }
                for (k, v) in by_root.values().enumerate() { println!("      island {}: {}", k, v.join(" ")); }
            }
            unconn_links += roots.len() - 1;
        }
    }
    println!("DRC Connectivity: {} unconnected non-GND ratsnest links", unconn_links);

    // 1b. Dangling ends: a track end must land on same-net copper on its own layer
    // (another track, a pad, or a via spanning that layer). Catches layer changes
    // written without a via.
    let mut dangling: HashMap<usize, usize> = HashMap::new();
    // DRC_SNAP=<out.kicad_pcb>: move each dangling end whose round cap already overlaps
    // same-net copper on its layer (miss < half its width) onto that copper, and write the
    // board out. That only fixes the anchor point KiCad's connectivity reads; no copper
    // moves by more than a track half-width. Re-run the checker on the output for clearances.
    let snap_out = std::env::var("DRC_SNAP").ok();
    let mut snaps: Vec<(usize, bool, f64, f64)> = Vec::new(); // (seg ord, is_start, x, y)
    for (i, s) in segs.iter().enumerate() {
        for (end_i, (ex, ey)) in [(s.x1, s.y1), (s.x2, s.y2)].into_iter().enumerate() {
            // KiCad semantics: the end point itself must sit on the other copper.
            let tol = 0.0005; // KiCad works in nm; allow half a micron of float noise
            let on_seg = segs.iter().enumerate().any(|(j, t)| j != i && t.net == s.net && t.layer == s.layer
                && dist_pt_seg(ex, ey, t.x1, t.y1, t.x2, t.y2) <= tol + t.width * 0.5);
            let on_pad = pads.iter().any(|p| p.net == s.net && p.layers[s.layer] && dist_pt_pad(ex, ey, p) <= tol);
            let on_via = vias.iter().any(|v| v.net == s.net && v.layers[s.layer] && (v.x - ex).hypot(v.y - ey) <= v.size * 0.5 + 0.01);
            let on_zone = zones.iter().zip(&solid).any(|(z, &ok)| ok && z.net == s.net && z.layer == s.layer && { let (cx, cy, hx, hy) = zone_box(z); dist_pt_rect(ex, ey, cx, cy, hx, hy) <= tol });
            if !(on_seg || on_pad || on_via || on_zone) && snap_out.is_some() {
                // nearest same-net copper on this layer: (miss, point just inside it)
                let inset = 0.01;
                let mut best: Option<(f64, f64, f64)> = None;
                let mut take = |miss: f64, x: f64, y: f64| if best.map_or(true, |b| miss < b.0) { best = Some((miss, x, y)); };
                for (j, t) in segs.iter().enumerate() {
                    if j == i || t.net != s.net || t.layer != s.layer { continue; }
                    let (dx, dy) = (t.x2 - t.x1, t.y2 - t.y1);
                    let l2 = dx * dx + dy * dy;
                    let u = if l2 > 0.0 { (((ex - t.x1) * dx + (ey - t.y1) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
                    take(dist_pt_seg(ex, ey, t.x1, t.y1, t.x2, t.y2) - t.width * 0.5, t.x1 + u * dx, t.y1 + u * dy);
                }
                for p in pads.iter().filter(|p| p.net == s.net && p.layers[s.layer]) {
                    if let Some(r) = p.radius {
                        let d = (ex - p.x).hypot(ey - p.y).max(1e-9);
                        let k = ((r - inset) / d).min(1.0);
                        take(d - r, p.x + (ex - p.x) * k, p.y + (ey - p.y) * k);
                    } else {
                        for (x, y, hx, hy) in pad_boxes(p) {
                            let cx = ex.clamp(x - hx + inset, x + hx - inset);
                            let cy = ey.clamp(y - hy + inset, y + hy - inset);
                            take(dist_pt_rect(ex, ey, x, y, hx, hy), cx, cy);
                        }
                    }
                }
                for v in vias.iter().filter(|v| v.net == s.net && v.layers[s.layer]) {
                    let d = (ex - v.x).hypot(ey - v.y).max(1e-9);
                    let k = ((v.size * 0.5 - inset) / d).min(1.0);
                    take(d - v.size * 0.5, v.x + (ex - v.x) * k, v.y + (ey - v.y) * k);
                }
                if let Some((miss, x, y)) = best {
                    if miss < s.width * 0.5 {
                        snaps.push((s.ord, end_i == 0, x, y));
                        continue;
                    }
                }
                // overshoot: the track already runs over a same-net via (via centre inside the
                // track) and carries on to a dead end - pull the end back to that via
                let (ox, oy) = if end_i == 0 { (s.x2, s.y2) } else { (s.x1, s.y1) };
                let (dx, dy) = (ex - ox, ey - oy);
                let l2 = dx * dx + dy * dy;
                // (or crosses a same-net track mid-span: pull back to the crossing)
                let crossings = segs.iter().enumerate()
                    .filter(|(j, t)| *j != i && t.net == s.net && t.layer == s.layer
                        && segs_intersect((s.x1, s.y1), (s.x2, s.y2), (t.x1, t.y1), (t.x2, t.y2)))
                    .filter_map(|(_, t)| {
                        let (tx, ty) = (t.x2 - t.x1, t.y2 - t.y1);
                        let den = dx * ty - dy * tx;
                        if den.abs() < 1e-12 { return None; }
                        Some((((t.x1 - ox) * ty - (t.y1 - oy) * tx) / den).clamp(0.0, 1.0))
                    });
                let trim = vias.iter().filter(|v| v.net == s.net && v.layers[s.layer]
                        && dist_pt_seg(v.x, v.y, s.x1, s.y1, s.x2, s.y2) <= s.width * 0.5)
                    .map(|v| if l2 > 0.0 { (((v.x - ox) * dx + (v.y - oy) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 })
                    .chain(crossings)
                    .map(|u| (u, ox + u * dx, oy + u * dy))
                    .filter(|&(u, _, _)| u > 0.0)
                    .fold(None, |a: Option<(f64, f64, f64)>, b| if a.map_or(true, |a| b.0 > a.0) { Some(b) } else { a });
                if let Some((_, x, y)) = trim {
                    snaps.push((s.ord, end_i == 0, x, y));
                    continue;
                }
            }
            if !(on_seg || on_pad || on_via || on_zone) {
                *dangling.entry(s.net).or_default() += 1;
                if std::env::var_os("DRC_VERBOSE").is_some() {
                    // how far the end misses the nearest same-net copper on its layer
                    let miss = segs.iter().enumerate().filter(|(j, t)| *j != i && t.net == s.net && t.layer == s.layer)
                        .map(|(_, t)| dist_pt_seg(ex, ey, t.x1, t.y1, t.x2, t.y2) - t.width * 0.5)
                        .chain(pads.iter().filter(|p| p.net == s.net && p.layers[s.layer]).map(|p| dist_pt_pad(ex, ey, p)))
                        .chain(vias.iter().filter(|v| v.net == s.net && v.layers[s.layer]).map(|v| (v.x - ex).hypot(v.y - ey) - v.size * 0.5))
                        .fold(f64::INFINITY, f64::min);
                    println!("      dangling {} L{} at ({:.3},{:.3}) misses by {:.3}", net_names.get(&s.net).map(|x| x.as_str()).unwrap_or("?"), s.layer, ex, ey, miss);
                }
            }
        }
    }
    let mut dl: Vec<_> = dangling.iter().map(|(n, c)| (net_names.get(n).cloned().unwrap_or_default(), *c)).collect();
    dl.sort();
    for (n, c) in &dl { println!("  [DANGLING] {} x{}", n, c); }
    println!("DRC Dangling track ends: {} across {} nets", dl.iter().map(|x| x.1).sum::<usize>(), dl.len());
    if let Some(out) = &snap_out {
        // rewrite the k-th "(segment" block's start/end in place
        let mut text = raw.clone();
        let mut starts: Vec<usize> = text.match_indices("(segment").map(|(i, _)| i).collect();
        snaps.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1))); // back to front keeps offsets valid
        for &(ord, is_start, x, y) in &snaps {
            let Some(&b) = starts.get(ord) else { continue };
            let key = if is_start { "(start " } else { "(end " };
            let Some(rel) = text[b..].find(key) else { continue };
            let k0 = b + rel;
            let k1 = k0 + text[k0..].find(')').unwrap() + 1;
            let fmt = |v: f64| { let s = format!("{:.4}", v); s.trim_end_matches('0').trim_end_matches('.').to_string() };
            text.replace_range(k0..k1, &format!("{}{} {})", key, fmt(x), fmt(y)));
        }
        starts.clear();
        fs::write(out, text).expect("write snapped pcb");
        println!("DRC snapped {} track ends -> {}", snaps.len(), out);
    }

    // 2. Clearance & shorting checks (JLCPCB 4-layer: 0.09 mm clearance)
    let mut seg_seg_err = 0usize;
    let mut seg_pad_err = 0usize;
    let mut via_seg_err = 0usize;
    let mut via_pad_err = 0usize;
    let mut via_via_err = 0usize;
    let mut shorts = 0usize;
    let min_clr = 0.088; // allow 0.002 mm rounding tolerance against 0.090 mm rule

    for i in 0..segs.len() {
        let a = &segs[i];
        for j in (i + 1)..segs.len() {
            let b = &segs[j];
            if a.layer != b.layer || a.net == b.net { continue; }
            let gap = dist_seg_seg(a, b) - (a.width + b.width) * 0.5;
            if gap <= 0.0 {
                shorts += 1;
                if shorts <= 10 {
                    println!("  [SHORT seg-seg] L{} {} vs {} gap={:.4}", a.layer, net_names[&a.net], net_names[&b.net], gap);
                }
            } else if gap < min_clr {
                seg_seg_err += 1;
                if seg_seg_err <= 10 {
                    println!("  [CLR seg-seg] L{} {} vs {} gap={:.4}", a.layer, net_names[&a.net], net_names[&b.net], gap);
                }
            }
        }
        for p in &pads {
            if p.net == a.net || !p.layers[a.layer] { continue; }
            let gap = dist_seg_rect(a, p) - a.width * 0.5;
            if gap <= 0.0 {
                shorts += 1;
                if shorts <= 10 {
                    println!("  [SHORT seg-pad] L{} {} vs {} gap={:.4} at ({:.2},{:.2})", a.layer, net_names[&a.net], net_names.get(&p.net).map(|s| s.as_str()).unwrap_or("?"), gap, p.x, p.y);
                }
            } else if gap < min_clr {
                seg_pad_err += 1;
                if seg_pad_err <= 10 {
                    println!("  [CLR seg-pad] L{} {} vs {} gap={:.4} at ({:.2},{:.2})", a.layer, net_names[&a.net], net_names.get(&p.net).map(|s| s.as_str()).unwrap_or("?"), gap, p.x, p.y);
                }
            }
        }
    }
    for (vi, v) in vias.iter().enumerate() {
        for s in &segs {
            if s.net == v.net || !v.layers[s.layer] { continue; }
            let gap = dist_pt_seg(v.x, v.y, s.x1, s.y1, s.x2, s.y2) - (v.size + s.width) * 0.5;
            if gap <= 0.0 {
                shorts += 1;
                if shorts <= 10 {
                    println!("  [SHORT via-seg] L{} via={} vs seg={} gap={:.4} at ({:.2},{:.2})", s.layer, net_names.get(&v.net).map(|s| s.as_str()).unwrap_or("?"), net_names.get(&s.net).map(|s| s.as_str()).unwrap_or("?"), gap, v.x, v.y);
                }
            } else if gap < min_clr { via_seg_err += 1; }
        }
        for p in &pads {
            if p.net == v.net || !(0..4).any(|k| v.layers[k] && p.layers[k]) { continue; }
            let gap = dist_pt_pad(v.x, v.y, p) - v.size * 0.5;
            if gap <= 0.0 {
                shorts += 1;
                if shorts <= 10 {
                    println!("  [SHORT via-pad] via={} vs pad={} gap={:.4} at ({:.2},{:.2})", net_names.get(&v.net).map(|s| s.as_str()).unwrap_or("?"), net_names.get(&p.net).map(|s| s.as_str()).unwrap_or("?"), gap, v.x, v.y);
                }
            } else if gap < min_clr { via_pad_err += 1; }
        }
        for v2 in &vias[(vi + 1)..] {
            if v2.net == v.net || !(0..4).any(|k| v.layers[k] && v2.layers[k]) { continue; }
            let gap = (v.x - v2.x).hypot(v.y - v2.y) - (v.size + v2.size) * 0.5;
            if gap <= 0.0 { shorts += 1; } else if gap < min_clr { via_via_err += 1; }
        }
    }

    // Pad-to-pad clearance between different nets on a shared copper layer, within one footprint too.
    let mut pad_pad_err = 0usize;
    for i in 0..pads.len() {
        for j in (i + 1)..pads.len() {
            let (a, b) = (&pads[i], &pads[j]);
            if a.net == b.net || !(0..4).any(|k| a.layers[k] && b.layers[k]) { continue; }
            if (a.x - b.x).abs() > a.hx + b.hx + 1.0 || (a.y - b.y).abs() > a.hy + b.hy + 1.0 { continue; }
            let gap = pad_pad_dist(a, b);
            if gap <= 0.0 { shorts += 1; println!("  [SHORT pad-pad] {} vs {} at ({:.2},{:.2})", net_names.get(&a.net).map(|s| s.as_str()).unwrap_or("?"), net_names.get(&b.net).map(|s| s.as_str()).unwrap_or("?"), a.x, a.y); }
            else if gap < min_clr { pad_pad_err += 1; println!("  [CLR pad-pad] {} vs {} gap={:.4} at ({:.2},{:.2})", net_names.get(&a.net).map(|s| s.as_str()).unwrap_or("?"), net_names.get(&b.net).map(|s| s.as_str()).unwrap_or("?"), gap, a.x, a.y); }
        }
    }
    println!("DRC Pad-pad clearance violations: {}", pad_pad_err);
    println!(
        "DRC Clearances: shorts={}, seg-seg={}, seg-pad={}, via-seg={}, via-pad={}, via-via={}",
        shorts, seg_seg_err, seg_pad_err, via_seg_err, via_pad_err, via_via_err
    );
    // Drill-to-drill spacing, any net. JLCPCB minimums (capabilities page, read 2026-12-22):
    // 0.20 mm hole edge to hole edge for vias, 0.45 mm between component pad holes.
    let mut hole_err = 0usize;
    let holes: Vec<(f64, f64, f64, Option<usize>)> = vias.iter().map(|v| (v.x, v.y, v.drill, None))
        .chain(pads.iter().filter(|p| p.drill > 0.0).map(|p| (p.x, p.y, p.drill, Some(p.fp)))).collect();
    for (i, a) in holes.iter().enumerate() {
        for b in &holes[i + 1..] {
            if a.3.is_some() && a.3 == b.3 { continue; } // same footprint: the part maker's pattern
            let min = if a.3.is_some() && b.3.is_some() { 0.45 } else { 0.20 };
            let gap = (a.0 - b.0).hypot(a.1 - b.1) - (a.2 + b.2) * 0.5;
            if gap < min - 0.0005 {
                hole_err += 1;
                println!("  [HOLE] ({:.3},{:.3}) vs ({:.3},{:.3}) gap={:.3} < {:.2}", a.0, a.1, b.0, b.1, gap, min);
            }
        }
    }
    println!("DRC Hole-to-hole violations: {}", hole_err);
    // Zone fragmentation risk: other-net tracks or vias inside a partial (non-plane) zone
    // outline cut its fill. Whole-board planes are skipped (vias there just get antipads).
    let mut frag = 0usize;
    for z in zones.iter().filter(|z| z.pts.len() >= 3) {
        let (cx, cy, hx, hy) = zone_box(z);
        if hx * hy * 4.0 > 0.5 * BOARD_W * BOARD_H { continue; }
        let s_in = segs.iter().filter(|s| s.layer == z.layer && s.net != z.net && dist_seg_box(s, cx, cy, hx, hy) < s.width * 0.5).count();
        let v_in = vias.iter().filter(|v| v.layers[z.layer] && v.net != z.net && dist_pt_rect(v.x, v.y, cx, cy, hx, hy) < v.size * 0.5).count();
        if s_in + v_in > 0 {
            frag += s_in + v_in;
            println!("  [ZONE-CUT] {} L{} box ({:.2},{:.2})-({:.2},{:.2}): {} foreign tracks, {} foreign vias", net_names.get(&z.net).map(|s| s.as_str()).unwrap_or("?"), z.layer, cx - hx, cy - hy, cx + hx, cy + hy, s_in, v_in);
        }
    }
    println!("DRC Zone cuts (foreign copper inside partial pours): {}", frag);
    let in1_segs = segs.iter().filter(|s| s.layer == 1).count();
    let fcu_segs = segs.iter().filter(|s| s.layer == 0).count();
    let in2_segs = segs.iter().filter(|s| s.layer == 2).count();
    let bcu_segs = segs.iter().filter(|s| s.layer == 3).count();
    println!("Layer breakdown: F.Cu={}, In1.Cu={}, In2.Cu={}, B.Cu={}", fcu_segs, in1_segs, in2_segs, bcu_segs);

    // 3. Render Front & Back high-res PPM images (40 px/mm -> 2720 x 880 with 1mm border)
    let ppm = 40.0f64;
    let margin = 1.0f64;
    let img_w = ((BOARD_W + 2.0 * margin) * ppm) as usize;
    let img_h = ((BOARD_H + 2.0 * margin) * ppm) as usize;

    let render_side = |is_back: bool, path: &str| {
        let mut buf = vec![24u8; img_w * img_h * 3];
        let set_px = |buf: &mut [u8], x: isize, y: isize, r: u8, g: u8, b: u8, alpha: f64| {
            if x < 0 || y < 0 || x >= img_w as isize || y >= img_h as isize { return; }
            let idx = (y as usize * img_w + x as usize) * 3;
            buf[idx] = ((buf[idx] as f64) * (1.0 - alpha) + (r as f64) * alpha) as u8;
            buf[idx + 1] = ((buf[idx + 1] as f64) * (1.0 - alpha) + (g as f64) * alpha) as u8;
            buf[idx + 2] = ((buf[idx + 2] as f64) * (1.0 - alpha) + (b as f64) * alpha) as u8;
        };
        let to_px = |bx: f64, by: f64| -> (f64, f64) {
            let x = if is_back { BOARD_W - bx } else { bx };
            ((x + margin) * ppm, (by + margin) * ppm)
        };
        let draw_rect = |buf: &mut [u8], x1: f64, y1: f64, x2: f64, y2: f64, col: (u8, u8, u8), alpha: f64| {
            let (px1, py1) = to_px(x1, y1);
            let (px2, py2) = to_px(x2, y2);
            let ix0 = px1.min(px2).floor() as isize;
            let ix1 = px1.max(px2).ceil() as isize;
            let iy0 = py1.min(py2).floor() as isize;
            let iy1 = py1.max(py2).ceil() as isize;
            for y in iy0..=iy1 {
                for x in ix0..=ix1 {
                    set_px(buf, x, y, col.0, col.1, col.2, alpha);
                }
            }
        };
        let draw_seg = |buf: &mut [u8], s: &Seg, col: (u8, u8, u8), alpha: f64| {
            let (ax, ay) = to_px(s.x1, s.y1);
            let (bx, by) = to_px(s.x2, s.y2);
            let rad = (s.width * 0.5 * ppm).max(1.2);
            let ix0 = (ax.min(bx) - rad - 1.0).floor() as isize;
            let ix1 = (ax.max(bx) + rad + 1.0).ceil() as isize;
            let iy0 = (ay.min(by) - rad - 1.0).floor() as isize;
            let iy1 = (ay.max(by) + rad + 1.0).ceil() as isize;
            for y in iy0..=iy1 {
                for x in ix0..=ix1 {
                    if dist_pt_seg(x as f64, y as f64, ax, ay, bx, by) <= rad {
                        set_px(buf, x, y, col.0, col.1, col.2, alpha);
                    }
                }
            }
        };
        let draw_circ = |buf: &mut [u8], bx: f64, by: f64, r_mm: f64, col: (u8, u8, u8), alpha: f64| {
            let (cx, cy) = to_px(bx, by);
            let r = (r_mm * ppm).max(1.0);
            let ix0 = (cx - r - 1.0).floor() as isize;
            let ix1 = (cx + r + 1.0).ceil() as isize;
            let iy0 = (cy - r - 1.0).floor() as isize;
            let iy1 = (cy + r + 1.0).ceil() as isize;
            for y in iy0..=iy1 {
                for x in ix0..=ix1 {
                    if (x as f64 - cx).hypot(y as f64 - cy) <= r {
                        set_px(buf, x, y, col.0, col.1, col.2, alpha);
                    }
                }
            }
        };

        // Board substrate (dark solder-mask green-slate)
        draw_rect(&mut buf, 0.0, 0.0, BOARD_W, BOARD_H, (18, 42, 34), 1.0);
        // Board outline
        draw_rect(&mut buf, 0.0, 0.0, BOARD_W, 0.12, (220, 210, 120), 0.9);
        draw_rect(&mut buf, 0.0, BOARD_H - 0.12, BOARD_W, BOARD_H, (220, 210, 120), 0.9);
        draw_rect(&mut buf, 0.0, 0.0, 0.12, BOARD_H, (220, 210, 120), 0.9);
        draw_rect(&mut buf, BOARD_W - 0.12, 0.0, BOARD_W, BOARD_H, (220, 210, 120), 0.9);

        let outer_layer = if is_back { 3 } else { 0 };
        let outer_col = if is_back { (74, 158, 235) } else { (225, 82, 72) };
        let pour_col = if is_back { (45, 115, 195) } else { (185, 58, 52) };

        // High-current outer copper pours (actual clearance-respecting filled polygons)
        for z in &zones {
            if z.layer != outer_layer || z.pts.len() < 4 { continue; }
            let mut minx = f64::MAX; let mut maxx = f64::MIN;
            let mut miny = f64::MAX; let mut maxy = f64::MIN;
            for &(x, y) in &z.pts {
                minx = minx.min(x); maxx = maxx.max(x);
                miny = miny.min(y); maxy = maxy.max(y);
            }
            if z.fills.is_empty() {
                draw_rect(&mut buf, minx, miny, maxx, maxy, pour_col, 0.32);
            } else {
                for &(fx0, fy0, fx1, fy1) in &z.fills {
                    draw_rect(&mut buf, fx0, fy0, fx1, fy1, pour_col, 0.45);
                }
            }
            // Zone outline
            draw_rect(&mut buf, minx, miny, maxx, miny + 0.08, pour_col, 0.9);
            draw_rect(&mut buf, minx, maxy - 0.08, maxx, maxy, pour_col, 0.9);
            draw_rect(&mut buf, minx, miny, minx + 0.08, maxy, pour_col, 0.9);
            draw_rect(&mut buf, maxx - 0.08, miny, maxx, maxy, pour_col, 0.9);
        }

        // In2.Cu traces (amber/gold)
        for s in &segs {
            if s.layer == 2 { draw_seg(&mut buf, s, (230, 175, 55), 0.65); }
        }
        // In1.Cu short jumpers (purple/magenta)
        for s in &segs {
            if s.layer == 1 { draw_seg(&mut buf, s, (195, 95, 225), 0.80); }
        }
        // Outer layer traces
        for s in &segs {
            if s.layer == outer_layer { draw_seg(&mut buf, s, outer_col, 0.92); }
        }
        // Outer layer pads (bright copper / ENIG gold)
        for p in &pads {
            if p.layers[outer_layer] {
                let col = if p.drill > 0.0 { (235, 195, 90) } else { (245, 210, 115) };
                draw_rect(&mut buf, p.x - p.hx, p.y - p.hy, p.x + p.hx, p.y + p.hy, col, 0.95);
                if p.drill > 0.0 {
                    draw_circ(&mut buf, p.x, p.y, p.drill * 0.5, (18, 22, 24), 1.0);
                }
            }
        }
        // Vias (silver annular ring + dark drill)
        for v in &vias {
            draw_circ(&mut buf, v.x, v.y, v.size * 0.5, (215, 220, 225), 0.95);
            draw_circ(&mut buf, v.x, v.y, v.drill * 0.5, (18, 22, 24), 1.0);
        }

        let mut f = fs::File::create(path).expect("create ppm");
        write!(f, "P6\n{} {}\n255\n", img_w, img_h).unwrap();
        f.write_all(&buf).unwrap();
    };

    render_side(false, "/tmp/hart_bms_hv_final_front.ppm");
    render_side(true, "/tmp/hart_bms_hv_final_back.ppm");
    println!("Rendered Front & Back PPMs ({}x{})", img_w, img_h);
    // Exit 1 on any finding so build.sh can gate on it. A DRC_SNAP run reports on its input, so it never fails.
    let findings = pour_fights + unconn_links + dl.iter().map(|x| x.1).sum::<usize>() + pad_pad_err + shorts + seg_seg_err + seg_pad_err
        + via_seg_err + via_pad_err + via_via_err + hole_err + frag + n_micro;
    println!("DRC RESULT: {} ({} findings)", if findings == 0 { "PASS" } else { "FAIL" }, findings);
    if findings > 0 && snap_out.is_none() { std::process::exit(1); }
}
