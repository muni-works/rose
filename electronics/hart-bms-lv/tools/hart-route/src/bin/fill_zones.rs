use std::collections::HashMap;
use std::fs;

const BOARD_W: f64 = 66.0;
const BOARD_H: f64 = 20.0;
const STEP: f64 = 0.10; // 0.10 mm grid (661 x 201)
const NX: usize = 660;
const NY: usize = 200;

#[derive(Debug, Clone)]
enum Sexp {
    Atom(String),
    List(Vec<Sexp>),
}

impl Sexp {
    fn as_atom(&self) -> Option<&str> {
        match self { Sexp::Atom(s) => Some(s.as_str()), _ => None }
    }
    fn as_list(&self) -> Option<&[Sexp]> {
        match self { Sexp::List(v) => Some(v.as_slice()), _ => None }
    }
    fn tag(&self) -> Option<&str> {
        self.as_list()?.first()?.as_atom()
    }
    fn find(&self, key: &str) -> Option<&[Sexp]> {
        for c in self.as_list()? {
            if c.tag() == Some(key) { return c.as_list(); }
        }
        None
    }
}

fn parse_sexp(input: &str) -> Sexp {
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut stack: Vec<Vec<Sexp>> = vec![Vec::new()];
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() { i += 1; continue; }
        if b == b'(' {
            stack.push(Vec::new());
            i += 1;
        } else if b == b')' {
            let list = stack.pop().expect("unmatched )");
            stack.last_mut().unwrap().push(Sexp::List(list));
            i += 1;
        } else if b == b'"' {
            i += 1;
            let mut s = String::new();
            while i < bytes.len() && bytes[i] != b'"' {
                if bytes[i] == b'\\' && i + 1 < bytes.len() { i += 1; }
                s.push(bytes[i] as char);
                i += 1;
            }
            i += 1;
            stack.last_mut().unwrap().push(Sexp::Atom(s));
        } else {
            let start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'(' && bytes[i] != b')' {
                i += 1;
            }
            stack.last_mut().unwrap().push(Sexp::Atom(input[start..i].to_string()));
        }
    }
    stack.pop().unwrap().into_iter().next().unwrap()
}

fn f64_at(list: &[Sexp], idx: usize) -> f64 {
    list[idx].as_atom().unwrap().parse().unwrap()
}
fn usize_at(list: &[Sexp], idx: usize) -> usize {
    list[idx].as_atom().unwrap().parse().unwrap()
}

struct Pad {
    x: f64, y: f64, hx: f64, hy: f64, net: usize, layers: [bool; 4], drill: f64,
}
struct Seg {
    x1: f64, y1: f64, x2: f64, y2: f64, width: f64, layer: usize, net: usize,
}
struct Via {
    x: f64, y: f64, size: f64, drill: f64, net: usize,
}
struct ZoneSpec {
    uuid: String,
    net: usize,
    net_name: String,
    layer: usize,
    layer_name: String,
    clearance: f64,
    pts: Vec<(f64, f64)>,
}

fn dist_pt_seg_sq(px: f64, py: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len2 = dx * dx + dy * dy;
    if len2 < 1e-12 { return (px - x1).powi(2) + (py - y1).powi(2); }
    let t = (((px - x1) * dx + (py - y1) * dy) / len2).clamp(0.0, 1.0);
    let qx = x1 + t * dx;
    let qy = y1 + t * dy;
    (px - qx).powi(2) + (py - qy).powi(2)
}

fn dist_pt_rect(px: f64, py: f64, rx: f64, ry: f64, hx: f64, hy: f64) -> f64 {
    let dx = (px - rx).abs() - hx;
    let dy = (py - ry).abs() - hy;
    dx.max(0.0).hypot(dy.max(0.0))
}

fn pt_in_poly(x: f64, y: f64, poly: &[(f64, f64)]) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 { return false; }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn fill_zone(z: &ZoneSpec, pads: &[Pad], segs: &[Seg], vias: &[Via]) -> (Vec<(f64, f64, f64, f64)>, f64) {
    let mut mask = vec![0u8; NX * NY];
    let edge_clr = 0.25;
    let half_cell = STEP * 0.5;
    let margin = z.clearance + half_cell;

    // 1. Rasterize zone boundary polygon
    let mut min_x = BOARD_W;
    let mut max_x = 0.0f64;
    let mut min_y = BOARD_H;
    let mut max_y = 0.0f64;
    for &(px, py) in &z.pts {
        min_x = min_x.min(px); max_x = max_x.max(px);
        min_y = min_y.min(py); max_y = max_y.max(py);
    }
    let gx0 = ((min_x / STEP).floor().max(0.0) as usize).min(NX - 1);
    let gx1 = ((max_x / STEP).ceil() as usize).min(NX - 1);
    let gy0 = ((min_y / STEP).floor().max(0.0) as usize).min(NY - 1);
    let gy1 = ((max_y / STEP).ceil() as usize).min(NY - 1);

    for gy in gy0..=gy1 {
        let cy = (gy as f64 + 0.5) * STEP;
        if cy < edge_clr || cy > BOARD_H - edge_clr { continue; }
        for gx in gx0..=gx1 {
            let cx = (gx as f64 + 0.5) * STEP;
            if cx < edge_clr || cx > BOARD_W - edge_clr { continue; }
            if pt_in_poly(cx, cy, &z.pts) {
                mask[gy * NX + gx] = 1;
            }
        }
    }

    // 2. Subtract opposite-net pads, segments, and vias
    let box_range = |x0: f64, x1: f64, y0: f64, y1: f64| -> (usize, usize, usize, usize) {
        let ix0 = (x0 / STEP).floor().max(0.0) as usize;
        let ix1 = ((x1 / STEP).ceil() as usize).min(NX - 1);
        let iy0 = (y0 / STEP).floor().max(0.0) as usize;
        let iy1 = ((y1 / STEP).ceil() as usize).min(NY - 1);
        (ix0, ix1, iy0, iy1)
    };

    for p in pads {
        if p.net == z.net { continue; }
        let hole_r = if p.drill > 0.0 { p.drill * 0.5 + margin + 0.05 } else { 0.0 };
        if !p.layers[z.layer] && hole_r == 0.0 { continue; }
        let rmax = (p.hx.max(p.hy) + margin).max(hole_r);
        let (ix0, ix1, iy0, iy1) = box_range(p.x - rmax, p.x + rmax, p.y - rmax, p.y + rmax);
        for gy in iy0..=iy1 {
            let cy = (gy as f64 + 0.5) * STEP;
            for gx in ix0..=ix1 {
                if mask[gy * NX + gx] == 0 { continue; }
                let cx = (gx as f64 + 0.5) * STEP;
                if (p.layers[z.layer] && dist_pt_rect(cx, cy, p.x, p.y, p.hx, p.hy) < margin)
                    || (hole_r > 0.0 && (cx - p.x).hypot(cy - p.y) < hole_r)
                {
                    mask[gy * NX + gx] = 0;
                }
            }
        }
    }

    for s in segs {
        if s.net == z.net || s.layer != z.layer { continue; }
        let r = s.width * 0.5 + margin;
        let r2 = r * r;
        let (ix0, ix1, iy0, iy1) = box_range(
            s.x1.min(s.x2) - r, s.x1.max(s.x2) + r,
            s.y1.min(s.y2) - r, s.y1.max(s.y2) + r,
        );
        for gy in iy0..=iy1 {
            let cy = (gy as f64 + 0.5) * STEP;
            for gx in ix0..=ix1 {
                if mask[gy * NX + gx] == 0 { continue; }
                let cx = (gx as f64 + 0.5) * STEP;
                if dist_pt_seg_sq(cx, cy, s.x1, s.y1, s.x2, s.y2) < r2 {
                    mask[gy * NX + gx] = 0;
                }
            }
        }
    }

    for v in vias {
        if v.net == z.net { continue; }
        let r = (v.size * 0.5 + margin).max(v.drill * 0.5 + margin + 0.05);
        let (ix0, ix1, iy0, iy1) = box_range(v.x - r, v.x + r, v.y - r, v.y + r);
        for gy in iy0..=iy1 {
            let cy = (gy as f64 + 0.5) * STEP;
            for gx in ix0..=ix1 {
                if mask[gy * NX + gx] == 0 { continue; }
                let cx = (gx as f64 + 0.5) * STEP;
                if (cx - v.x).hypot(cy - v.y) < r {
                    mask[gy * NX + gx] = 0;
                }
            }
        }
    }

    // 3. Remove disconnected (dead/floating) copper islands via BFS from same-net anchors
    let mut visited = vec![0u8; NX * NY];
    let mut queue: Vec<(usize, usize)> = Vec::new();

    let mut seed_cell = |gx: usize, gy: usize, visited: &mut [u8], queue: &mut Vec<(usize, usize)>| {
        if gx < NX && gy < NY && mask[gy * NX + gx] == 1 && visited[gy * NX + gx] == 0 {
            visited[gy * NX + gx] = 1;
            queue.push((gx, gy));
        }
    };

    for p in pads {
        if p.net != z.net || !p.layers[z.layer] { continue; }
        let (ix0, ix1, iy0, iy1) = box_range(p.x - p.hx - STEP, p.x + p.hx + STEP, p.y - p.hy - STEP, p.y + p.hy + STEP);
        for gy in iy0..=iy1 {
            for gx in ix0..=ix1 {
                seed_cell(gx, gy, &mut visited, &mut queue);
            }
        }
    }
    for v in vias {
        if v.net != z.net { continue; }
        let r = v.size * 0.5 + STEP;
        let (ix0, ix1, iy0, iy1) = box_range(v.x - r, v.x + r, v.y - r, v.y + r);
        for gy in iy0..=iy1 {
            for gx in ix0..=ix1 {
                seed_cell(gx, gy, &mut visited, &mut queue);
            }
        }
    }
    for s in segs {
        if s.net != z.net || s.layer != z.layer { continue; }
        let r = s.width * 0.5 + STEP;
        let (ix0, ix1, iy0, iy1) = box_range(s.x1.min(s.x2) - r, s.x1.max(s.x2) + r, s.y1.min(s.y2) - r, s.y1.max(s.y2) + r);
        for gy in iy0..=iy1 {
            let cy = (gy as f64 + 0.5) * STEP;
            for gx in ix0..=ix1 {
                let cx = (gx as f64 + 0.5) * STEP;
                if dist_pt_seg_sq(cx, cy, s.x1, s.y1, s.x2, s.y2) <= r * r {
                    seed_cell(gx, gy, &mut visited, &mut queue);
                }
            }
        }
    }

    let mut head = 0;
    while head < queue.len() {
        let (gx, gy) = queue[head];
        head += 1;
        for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
            let nx = gx as isize + dx;
            let ny = gy as isize + dy;
            if nx >= 0 && nx < NX as isize && ny >= 0 && ny < NY as isize {
                let ux = nx as usize;
                let uy = ny as usize;
                if mask[uy * NX + ux] == 1 && visited[uy * NX + ux] == 0 {
                    visited[uy * NX + ux] = 1;
                    queue.push((ux, uy));
                }
            }
        }
    }

    // 4. Decompose surviving mask into vertically-merged horizontal rectangles (x0, y0, x1, y1)
    let mut filled_cells = 0usize;
    let mut active: HashMap<(usize, usize), usize> = HashMap::new(); // (gx0, gx1) -> rect index
    let mut rects: Vec<(usize, usize, usize, usize)> = Vec::new(); // (gx0, gy0, gx1, gy1)

    for gy in gy0..=gy1 {
        let mut row_spans: Vec<(usize, usize)> = Vec::new();
        let mut gx = gx0;
        while gx <= gx1 {
            if visited[gy * NX + gx] == 1 {
                let start = gx;
                while gx <= gx1 && visited[gy * NX + gx] == 1 {
                    filled_cells += 1;
                    gx += 1;
                }
                row_spans.push((start, gx));
            } else {
                gx += 1;
            }
        }
        let mut next_active: HashMap<(usize, usize), usize> = HashMap::new();
        for span in row_spans {
            if let Some(&ri) = active.get(&span) {
                rects[ri].3 = gy + 1;
                next_active.insert(span, ri);
            } else {
                let ri = rects.len();
                rects.push((span.0, gy, span.1, gy + 1));
                next_active.insert(span, ri);
            }
        }
        active = next_active;
    }

    let area_mm2 = filled_cells as f64 * STEP * STEP;
    let world_rects = rects
        .into_iter()
        .map(|(x0, y0, x1, y1)| (x0 as f64 * STEP, y0 as f64 * STEP, x1 as f64 * STEP, y1 as f64 * STEP))
        .collect();
    (world_rects, area_mm2)
}

fn strip_existing_filled_polygons(zone_text: &str) -> String {
    let mut out = String::with_capacity(zone_text.len());
    let bytes = zone_text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if zone_text[i..].starts_with("(filled_polygon") {
            let mut depth = 0i32;
            while i < bytes.len() {
                if bytes[i] == b'(' { depth += 1; }
                else if bytes[i] == b')' {
                    depth -= 1;
                    if depth == 0 { i += 1; break; }
                }
                i += 1;
            }
            while i < bytes.len() && (bytes[i] == b'\n' || bytes[i] == b'\r' || bytes[i] == b'\t' || bytes[i] == b' ') {
                i += 1;
            }
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

fn main() {
    let pcb_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "electronics/hart-bms-lv/hart_bms_lv.kicad_pcb".to_string());
    let raw = fs::read_to_string(&pcb_path).expect("read pcb");
    let root = parse_sexp(&raw);
    let top = root.as_list().expect("top");

    let mut pads = Vec::new();
    let mut segs = Vec::new();
    let mut vias = Vec::new();
    let mut zones = Vec::new();

    for item in top {
        match item.tag() {
            Some("footprint") => {
                let at = item.find("at").unwrap();
                let fx = f64_at(at, 1);
                let fy = f64_at(at, 2);
                let frot = if at.len() >= 4 { f64_at(at, 3) } else { 0.0 };
                let rad = -frot.to_radians();
                let (cs, sn) = (rad.cos(), rad.sin());
                for sub in item.as_list().unwrap() {
                    if sub.tag() != Some("pad") { continue; }
                    let pat = sub.find("at").unwrap();
                    let px = f64_at(pat, 1);
                    let py = f64_at(pat, 2);
                    let prot = if pat.len() >= 4 { f64_at(pat, 3) } else { frot };
                    let bx = fx + px * cs - py * sn;
                    let by = fy + px * sn + py * cs;
                    let psize = sub.find("size").unwrap();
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
                    pads.push(Pad { x: bx, y: by, hx, hy, net, layers, drill });
                }
            }
            Some("segment") => {
                let st = item.find("start").unwrap();
                let en = item.find("end").unwrap();
                let w = f64_at(item.find("width").unwrap(), 1);
                let lyr = item.find("layer").unwrap()[1].as_atom().unwrap();
                let layer = match lyr { "F.Cu" => 0, "In1.Cu" => 1, "In2.Cu" => 2, "B.Cu" => 3, _ => continue };
                let net = usize_at(item.find("net").unwrap(), 1);
                segs.push(Seg { x1: f64_at(st, 1), y1: f64_at(st, 2), x2: f64_at(en, 1), y2: f64_at(en, 2), width: w, layer, net });
            }
            Some("via") => {
                let at = item.find("at").unwrap();
                let size = f64_at(item.find("size").unwrap(), 1);
                let drill = f64_at(item.find("drill").unwrap(), 1);
                let net = usize_at(item.find("net").unwrap(), 1);
                vias.push(Via { x: f64_at(at, 1), y: f64_at(at, 2), size, drill, net });
            }
            Some("zone") => {
                let net = item.find("net").map(|n| usize_at(n, 1)).unwrap_or(0);
                let net_name = item.find("net_name").and_then(|n| n.get(1)).and_then(|e| e.as_atom()).unwrap_or("").to_string();
                let layer_name = item.find("layer").and_then(|l| l.get(1)).and_then(|e| e.as_atom()).unwrap_or("").to_string();
                let layer = match layer_name.as_str() { "F.Cu" => 0, "In1.Cu" => 1, "In2.Cu" => 2, "B.Cu" => 3, _ => continue };
                let uuid = item.find("uuid").and_then(|u| u.get(1)).and_then(|e| e.as_atom()).unwrap_or("").to_string();
                let clearance = item
                    .find("connect_pads")
                    .and_then(|cp| cp.iter().find(|c| c.tag() == Some("clearance")))
                    .and_then(|c| c.as_list())
                    .map(|c| f64_at(c, 1))
                    .unwrap_or(0.15);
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
                zones.push(ZoneSpec { uuid, net, net_name, layer, layer_name, clearance, pts });
            }
            _ => {}
        }
    }

    let mut fills: HashMap<String, String> = HashMap::new();
    let mut total_polys = 0usize;
    let mut total_area = 0.0f64;

    for z in &zones {
        let (rects, area) = fill_zone(z, &pads, &segs, &vias);
        total_polys += rects.len();
        total_area += area;
        println!(
            "  [FILL] {:<10} {:<6} clr={:.2}mm -> {:4} polys, {:6.2} mm^2",
            z.net_name, z.layer_name, z.clearance, rects.len(), area
        );
        let mut block = String::new();
        for (x0, y0, x1, y1) in rects {
            block.push_str(&format!(
                "\t\t(filled_polygon (layer \"{}\") (pts (xy {:.2} {:.2}) (xy {:.2} {:.2}) (xy {:.2} {:.2}) (xy {:.2} {:.2})))\n",
                z.layer_name, x0, y0, x1, y0, x1, y1, x0, y1
            ));
        }
        fills.insert(z.uuid.clone(), block);
    }

    // Rewrite each (zone ...) block in-place with fresh (filled_polygon ...) children
    let mut out = String::with_capacity(raw.len() + total_polys * 96);
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if raw[i..].starts_with("(zone") && (i == 0 || bytes[i - 1].is_ascii_whitespace()) {
            let start = i;
            let mut depth = 0i32;
            let mut in_str = false;
            while i < bytes.len() {
                let b = bytes[i];
                if b == b'"' && (i == 0 || bytes[i - 1] != b'\\') { in_str = !in_str; }
                else if !in_str {
                    if b == b'(' { depth += 1; }
                    else if b == b')' {
                        depth -= 1;
                        if depth == 0 { i += 1; break; }
                    }
                }
                i += 1;
            }
            let zone_str = strip_existing_filled_polygons(&raw[start..i]);
            // Find uuid inside zone_str
            let mut injected = zone_str.clone();
            if let Some(pos) = zone_str.find("(uuid \"") {
                let rest = &zone_str[pos + 7..];
                if let Some(endq) = rest.find('"') {
                    let uid = &rest[..endq];
                    if let Some(fill_block) = fills.get(uid) {
                        if let Some(close_pos) = zone_str.rfind(')') {
                            injected = format!(
                                "{}\n{}\t)",
                                zone_str[..close_pos].trim_end(),
                                fill_block
                            );
                        }
                    }
                }
            }
            out.push_str(&injected);
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }

    fs::write(&pcb_path, &out).expect("write pcb");
    println!(
        "Refilled {} zones ({} filled polygons, {:.2} mm^2 total copper) -> {}",
        zones.len(), total_polys, total_area, pcb_path
    );
}
