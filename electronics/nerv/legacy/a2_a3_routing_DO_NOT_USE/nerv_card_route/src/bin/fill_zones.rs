use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::single::SingleFloatOverlay;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use std::fs;

#[derive(Deserialize)]
struct VcadDoc {
    #[serde(default)]
    pcb: Option<Pcb>,
    #[serde(default)]
    footprints: Option<Vec<Footprint>>,
}

#[derive(Deserialize)]
struct Pcb {
    footprints: Vec<Footprint>,
}

#[derive(Deserialize)]
struct Footprint {
    #[serde(rename = "ref")]
    _ref_des: String,
    position: Vec2,
    rotation: f64,
    pads: Vec<Pad>,
}

#[derive(Deserialize)]
struct Vec2 {
    x: f64,
    y: f64,
}

#[derive(Deserialize)]
struct Pad {
    #[serde(rename = "padType")]
    pad_type: String,
    shape: PadShape,
    position: Vec2,
    rotation: f64,
    #[serde(default)]
    drill: Option<Drill>,
    net: Option<String>,
    layers: Vec<String>,
}

#[derive(Deserialize)]
struct Drill {
    diameter: f64,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum PadShape {
    Circle { diameter: f64 },
    Rect { width: f64, height: f64 },
    Oval { width: f64, height: f64 },
    RoundRect { width: f64, height: f64 },
    #[serde(other)]
    Other,
}

struct WorldPad {
    x: f64,
    y: f64,
    cos_a: f64,
    sin_a: f64,
    hw: f64,
    hh: f64,
    is_circle: bool,
    r: f64,
    drill_r: f64,
    is_thru: bool,
    is_npth: bool,
    layers: HashSet<String>,
    net: String,
}

struct Seg {
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    hw: f64,
    layer: String,
    net: String,
}

struct Via {
    x: f64,
    y: f64,
    r: f64,
    drill_r: f64,
    net: String,
}

fn norm_layer(l: &str) -> String {
    match l {
        "FCu" | "F.Cu" => "F.Cu".into(),
        "BCu" | "B.Cu" => "B.Cu".into(),
        "In1Cu" | "In1.Cu" => "In1.Cu".into(),
        "In2Cu" | "In2.Cu" => "In2.Cu".into(),
        "In3Cu" | "In3.Cu" => "In3.Cu".into(),
        "In4Cu" | "In4.Cu" => "In4.Cu".into(),
        "In5Cu" | "In5.Cu" => "In5.Cu".into(),
        "In6Cu" | "In6.Cu" => "In6.Cu".into(),
        other => other.into(),
    }
}

fn parse_f64_after(s: &str, key: &str) -> Option<(f64, f64)> {
    let idx = s.find(key)?;
    let rest = &s[idx + key.len()..];
    let end = rest.find(')')?;
    let mut it = rest[..end].split_whitespace();
    let a = it.next()?.parse::<f64>().ok()?;
    let b = it.next()?.parse::<f64>().ok()?;
    Some((a, b))
}

fn parse_one_f64(s: &str, key: &str) -> Option<f64> {
    let idx = s.find(key)?;
    let rest = &s[idx + key.len()..];
    let end = rest.find(')')?;
    rest[..end].trim().parse::<f64>().ok()
}

fn parse_str_after(s: &str, key: &str) -> Option<String> {
    let idx = s.find(key)?;
    let rest = &s[idx + key.len()..];
    let end = rest.find(')')?;
    Some(rest[..end].trim().trim_matches('"').to_string())
}

fn circle_poly(cx: f64, cy: f64, r: f64, n: usize) -> Vec<[f64; 2]> {
    // inflate slightly so inscribed polygon covers circle? Use circumradius r / cos(pi/n)
    let rc = r / (PI / n as f64).cos();
    (0..n)
        .map(|i| {
            let a = 2.0 * PI * (i as f64) / (n as f64);
            [cx + rc * a.cos(), cy + rc * a.sin()]
        })
        .collect()
}

fn rect_poly(cx: f64, cy: f64, cos_a: f64, sin_a: f64, hw: f64, hh: f64) -> Vec<[f64; 2]> {
    let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)];
    corners
        .iter()
        .map(|&(lx, ly)| [cx + lx * cos_a - ly * sin_a, cy + lx * sin_a + ly * cos_a])
        .collect()
}

fn capsule_poly(x1: f64, y1: f64, x2: f64, y2: f64, r: f64) -> Vec<[f64; 2]> {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = dx.hypot(dy);
    if len < 1e-6 {
        return circle_poly(x1, y1, r, 12);
    }
    let ux = dx / len;
    let uy = dy / len;
    let ang = uy.atan2(ux);
    let rc = r / (PI / 12.0).cos();
    let mut pts = Vec::with_capacity(14);
    for i in 0..=6 {
        let a = ang - PI * 0.5 + PI * (i as f64) / 6.0;
        pts.push([x2 + rc * a.cos(), y2 + rc * a.sin()]);
    }
    for i in 0..=6 {
        let a = ang + PI * 0.5 + PI * (i as f64) / 6.0;
        pts.push([x1 + rc * a.cos(), y1 + rc * a.sin()]);
    }
    pts
}

fn rounded_board_inset(w: f64, h: f64, cr: f64, inset: f64) -> Vec<[f64; 2]> {
    let r = (cr - inset).max(0.2);
    let x0 = inset;
    let y0 = inset;
    let x1 = w - inset;
    let y1 = h - inset;
    let mut pts = Vec::new();
    let corners = [
        (x1 - r, y0 + r, -PI * 0.5, 0.0),
        (x1 - r, y1 - r, 0.0, PI * 0.5),
        (x0 + r, y1 - r, PI * 0.5, PI),
        (x0 + r, y0 + r, PI, PI * 1.5),
    ];
    for &(cx, cy, a0, a1) in &corners {
        for i in 0..=6 {
            let a = a0 + (a1 - a0) * (i as f64) / 6.0;
            pts.push([cx + r * a.cos(), cy + r * a.sin()]);
        }
    }
    pts
}

fn ensure_ccw(mut pts: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    if poly_area(&pts) < 0.0 {
        pts.reverse();
    }
    pts
}

fn poly_area(pts: &[[f64; 2]]) -> f64 {
    let mut a = 0.0;
    let n = pts.len();
    for i in 0..n {
        let p = pts[i];
        let q = pts[(i + 1) % n];
        a += p[0] * q[1] - q[0] * p[1];
    }
    a * 0.5
}

fn point_in_poly(pt: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let xi = poly[i][0];
        let yi = poly[i][1];
        let xj = poly[j][0];
        let yj = poly[j][1];
        if ((yi > pt[1]) != (yj > pt[1]))
            && (pt[0] < (xj - xi) * (pt[1] - yi) / (yj - yi + 1e-18) + xi)
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn point_in_shape(pt: [f64; 2], shape: &[Vec<[f64; 2]>]) -> bool {
    if shape.is_empty() || !point_in_poly(pt, &shape[0]) {
        return false;
    }
    for hole in &shape[1..] {
        if point_in_poly(pt, hole) {
            return false;
        }
    }
    true
}

fn seg_intersect_strict(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let cross = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    let d1 = cross(a, b, c);
    let d2 = cross(a, b, d);
    let d3 = cross(c, d, a);
    let d4 = cross(c, d, b);
    ((d1 > 1e-9 && d2 < -1e-9) || (d1 < -1e-9 && d2 > 1e-9))
        && ((d3 > 1e-9 && d4 < -1e-9) || (d3 < -1e-9 && d4 > 1e-9))
}

/// Bridge all holes into the outer contour via guaranteed-non-crossing horizontal +X ray-cast slits.
fn bridge_holes(shape: &[Vec<[f64; 2]>]) -> Vec<[f64; 2]> {
    let mut outer = shape[0].clone();
    if poly_area(&outer) < 0.0 {
        outer.reverse();
    }
    if shape.len() == 1 {
        return outer;
    }
    let mut holes: Vec<Vec<[f64; 2]>> = shape[1..]
        .iter()
        .map(|h| {
            let mut hh = h.clone();
            if poly_area(&hh) > 0.0 {
                hh.reverse();
            }
            hh
        })
        .collect();

    // Sort holes by rightmost X descending so every hole to the right of hp is already merged into outer!
    holes.sort_by(|a, b| {
        let ma = a.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        let mb = b.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        mb.partial_cmp(&ma).unwrap()
    });

    for hole in holes {
        let (hi, &hp) = hole
            .iter()
            .enumerate()
            .max_by(|a, b| a.1[0].partial_cmp(&b.1[0]).unwrap())
            .unwrap();

        // Cast horizontal ray +X from hp = (hx, hy) to find nearest intersection on outer
        let (hx, hy) = (hp[0], hp[1]);
        let mut best_edge = None;
        let mut best_x = f64::INFINITY;
        let on = outer.len();
        for k in 0..on {
            let a = outer[k];
            let b = outer[(k + 1) % on];
            // Check if edge spans hy (half-open to avoid double-counting vertices, with exact vertex fallback)
            let ymin = a[1].min(b[1]);
            let ymax = a[1].max(b[1]);
            if hy < ymin - 1e-9 || hy > ymax + 1e-9 {
                continue;
            }
            let dy = b[1] - a[1];
            if dy.abs() < 1e-12 {
                // Horizontal edge at y = hy
                let ex = if a[0] >= hx - 1e-9 && b[0] >= hx - 1e-9 {
                    a[0].min(b[0])
                } else if a[0] >= hx - 1e-9 {
                    a[0]
                } else if b[0] >= hx - 1e-9 {
                    b[0]
                } else {
                    continue;
                };
                if ex < best_x {
                    best_x = ex;
                    best_edge = Some((k, [ex, hy]));
                }
            } else {
                let t = (hy - a[1]) / dy;
                if t >= -1e-9 && t <= 1.0 + 1e-9 {
                    let ix = a[0] + t.clamp(0.0, 1.0) * (b[0] - a[0]);
                    if ix >= hx - 1e-9 && ix < best_x {
                        best_x = ix;
                        best_edge = Some((k, [ix, hy]));
                    }
                }
            }
        }

        if let Some((edge_k, mp)) = best_edge {
            let mut merged = Vec::with_capacity(outer.len() + hole.len() + 3);
            merged.extend_from_slice(&outer[..=edge_k]);
            merged.push(mp);
            for k in 0..hole.len() {
                merged.push(hole[(hi + k) % hole.len()]);
            }
            merged.push(hp);
            merged.push(mp);
            merged.extend_from_slice(&outer[edge_k + 1..]);
            outer = merged;
        }
    }
    outer
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let vcad_path = &args[1];
    let kicad_in = &args[2];
    let kicad_out = &args[3];

    let doc: VcadDoc = serde_json::from_str(&fs::read_to_string(vcad_path).unwrap()).unwrap();
    let fps = if let Some(p) = doc.pcb {
        p.footprints
    } else {
        doc.footprints.unwrap()
    };

    let mut pads: Vec<WorldPad> = Vec::new();
    for fp in &fps {
        let fr = fp.rotation * PI / 180.0;
        let fc = fr.cos();
        let fs_ = fr.sin();
        for p in &fp.pads {
            let wx = fp.position.x + p.position.x * fc - p.position.y * fs_;
            let wy = fp.position.y + p.position.x * fs_ + p.position.y * fc;
            let pr = (fp.rotation + p.rotation) * PI / 180.0;
            let (hw, hh, is_circle, r) = match p.shape {
                PadShape::Circle { diameter } => (diameter * 0.5, diameter * 0.5, true, diameter * 0.5),
                PadShape::Rect { width, height }
                | PadShape::Oval { width, height }
                | PadShape::RoundRect { width, height } => {
                    (width * 0.5, height * 0.5, false, (width * 0.5).max(height * 0.5))
                }
                PadShape::Other => (0.2, 0.2, true, 0.2),
            };
            let drill_r = p.drill.as_ref().map(|d| d.diameter * 0.5).unwrap_or(0.0);
            let is_npth = p.pad_type.eq_ignore_ascii_case("NPTH") || p.pad_type.eq_ignore_ascii_case("np_thru_hole");
            let is_thru = drill_r > 0.0 || p.pad_type.eq_ignore_ascii_case("THT") || is_npth;
            let layers: HashSet<String> = p.layers.iter().map(|l| norm_layer(l)).collect();
            pads.push(WorldPad {
                x: wx,
                y: wy,
                cos_a: pr.cos(),
                sin_a: pr.sin(),
                hw,
                hh,
                is_circle,
                r,
                drill_r,
                is_thru,
                is_npth,
                layers,
                net: p.net.clone().unwrap_or_default(),
            });
        }
    }

    let kicad_src = fs::read_to_string(kicad_in).unwrap();
    let mut num_to_net: HashMap<usize, String> = HashMap::new();
    for line in kicad_src.lines() {
        let t = line.trim();
        if t.starts_with("(net ") && t.ends_with(')') {
            let inner = &t[5..t.len() - 1];
            if let Some(sp) = inner.find(' ') {
                if let Ok(n) = inner[..sp].parse::<usize>() {
                    let name = inner[sp + 1..].trim().trim_matches('"').to_string();
                    num_to_net.insert(n, name);
                }
            }
        }
    }

    // Also parse `smd custom` pads from kicad_src so MOSFET drain tabs are respected as obstacles!
    {
        let klines: Vec<&str> = kicad_src.lines().collect();
        let mut fp_x = 0.0f64;
        let mut fp_y = 0.0f64;
        let mut fp_rot = 0.0f64;
        let mut in_fp = false;
        let mut ki = 0usize;
        while ki < klines.len() {
            let t = klines[ki].trim();
            if t.starts_with("(footprint ") {
                in_fp = true;
                fp_x = 0.0; fp_y = 0.0; fp_rot = 0.0;
            } else if in_fp && t.starts_with("(at ") && klines[ki].starts_with("\t\t(at ") {
                let parts: Vec<&str> = t.trim_start_matches("(at ").trim_end_matches(')').split_whitespace().collect();
                if parts.len() >= 2 {
                    fp_x = parts[0].parse().unwrap_or(0.0);
                    fp_y = parts[1].parse().unwrap_or(0.0);
                    fp_rot = parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.0);
                }
            } else if in_fp && t.starts_with("(pad ") && t.contains("thru_hole") {
                let mut depth = 0i32;
                let mut j = ki;
                let mut blk = String::new();
                while j < klines.len() {
                    let lt = klines[j].trim();
                    blk.push_str(lt);
                    blk.push(' ');
                    for ch in lt.chars() { if ch == '(' { depth += 1; } else if ch == ')' { depth -= 1; } }
                    if depth <= 0 { break; }
                    j += 1;
                }
                let mut px = 0.0f64; let mut py = 0.0f64;
                if let Some(pos) = blk.find("(at ") {
                    let rest = &blk[pos + 4..];
                    if let Some(e) = rest.find(')') {
                        let p: Vec<&str> = rest[..e].split_whitespace().collect();
                        if p.len() >= 2 { px = p[0].parse().unwrap_or(0.0); py = p[1].parse().unwrap_or(0.0); }
                    }
                }
                let mut sx = 1.7f64; let mut sy = 1.7f64;
                if let Some(pos) = blk.find("(size ") {
                    let rest = &blk[pos + 6..];
                    if let Some(e) = rest.find(')') {
                        let p: Vec<&str> = rest[..e].split_whitespace().collect();
                        if p.len() >= 2 { sx = p[0].parse().unwrap_or(1.7); sy = p[1].parse().unwrap_or(1.7); }
                    }
                }
                let drill = parse_one_f64(&blk, "(drill ").unwrap_or(1.0);
                let mut net = String::new();
                if let Some(pos) = blk.find("(net ") {
                    let rest = &blk[pos + 5..];
                    if let Some(e) = rest.find(')') {
                        let ns = &rest[..e];
                        if let (Some(a), Some(b)) = (ns.find('"'), ns.rfind('"')) {
                            if b > a { net = ns[a + 1..b].to_string(); }
                        }
                    }
                }
                let fr = -fp_rot * PI / 180.0;
                let wx = fp_x + px * fr.cos() - py * fr.sin();
                let wy = fp_y + px * fr.sin() + py * fr.cos();
                let hw = sx * 0.5;
                let hh = sy * 0.5;
                let mut layers = HashSet::new();
                layers.insert("F.Cu".to_string());
                layers.insert("B.Cu".to_string());
                pads.push(WorldPad {
                    x: wx, y: wy,
                    cos_a: 1.0, sin_a: 0.0,
                    hw, hh, is_circle: blk.contains("circle"), r: hw.hypot(hh),
                    drill_r: drill * 0.5, is_thru: true, is_npth: blk.contains("np_thru_hole"),
                    layers, net,
                });
                ki = j;
            } else if in_fp && t.contains("smd custom") {
                let mut depth = 0i32;
                let mut j = ki;
                let mut blk = String::new();
                while j < klines.len() {
                    let lt = klines[j].trim();
                    blk.push_str(lt);
                    blk.push(' ');
                    for ch in lt.chars() {
                        if ch == '(' { depth += 1; } else if ch == ')' { depth -= 1; }
                    }
                    if depth <= 0 { break; }
                    j += 1;
                }
                let mut px = 0.0f64; let mut py = 0.0f64; let mut prot = 0.0f64;
                if let Some(pos) = blk.find("(at ") {
                    let rest = &blk[pos + 4..];
                    if let Some(end) = rest.find(')') {
                        let parts: Vec<&str> = rest[..end].split_whitespace().collect();
                        if parts.len() >= 2 {
                            px = parts[0].parse().unwrap_or(0.0);
                            py = parts[1].parse().unwrap_or(0.0);
                            prot = parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.0);
                        }
                    }
                }
                let mut sx = 0.0f64; let mut sy = 0.0f64;
                if let Some(pos) = blk.find("(size ") {
                    let rest = &blk[pos + 6..];
                    if let Some(end) = rest.find(')') {
                        let parts: Vec<&str> = rest[..end].split_whitespace().collect();
                        if parts.len() >= 2 {
                            sx = parts[0].parse().unwrap_or(0.0);
                            sy = parts[1].parse().unwrap_or(0.0);
                        }
                    }
                }
                let mut layers = HashSet::new();
                if let Some(pos) = blk.find("(layers ") {
                    let rest = &blk[pos + 8..];
                    if let Some(end) = rest.find(')') {
                        if rest[..end].contains("F.Cu") { layers.insert("F.Cu".to_string()); }
                        if rest[..end].contains("B.Cu") { layers.insert("B.Cu".to_string()); }
                    }
                }
                let mut net = String::new();
                if let Some(pos) = blk.find("(net ") {
                    let rest = &blk[pos + 5..];
                    if let Some(end) = rest.find(')') {
                        let ns = &rest[..end];
                        if let (Some(a), Some(b)) = (ns.find('"'), ns.rfind('"')) {
                            if b > a { net = ns[a + 1..b].to_string(); }
                        }
                    }
                }
                let mut min_x = -sx * 0.5; let mut max_x = sx * 0.5;
                let mut min_y = -sy * 0.5; let mut max_y = sy * 0.5;
                let mut rest = blk.as_str();
                while let Some(pos) = rest.find("(xy ") {
                    rest = &rest[pos + 4..];
                    if let Some(end) = rest.find(')') {
                        let coords: Vec<&str> = rest[..end].split_whitespace().collect();
                        if coords.len() >= 2 {
                            if let (Ok(x), Ok(y)) = (coords[0].parse::<f64>(), coords[1].parse::<f64>()) {
                                min_x = min_x.min(x); max_x = max_x.max(x);
                                min_y = min_y.min(y); max_y = max_y.max(y);
                            }
                        }
                        rest = &rest[end + 1..];
                    } else { break; }
                }
                if max_x > min_x && max_y > min_y && !layers.is_empty() {
                    let fr = -fp_rot * PI / 180.0;
                    let pr = -prot * PI / 180.0;
                    let cx_loc = (min_x + max_x) * 0.5;
                    let cy_loc = (min_y + max_y) * 0.5;
                    let hw = (max_x - min_x) * 0.5;
                    let hh = (max_y - min_y) * 0.5;
                    let wx_pad = fp_x + px * fr.cos() - py * fr.sin();
                    let wy_pad = fp_y + px * fr.sin() + py * fr.cos();
                    let wx = wx_pad + cx_loc * pr.cos() - cy_loc * pr.sin();
                    let wy = wy_pad + cx_loc * pr.sin() + cy_loc * pr.cos();
                    pads.push(WorldPad {
                        x: wx, y: wy,
                        cos_a: pr.cos(), sin_a: pr.sin(),
                        hw, hh, is_circle: false, r: hw.hypot(hh),
                        drill_r: 0.0, is_thru: false, is_npth: false,
                        layers, net,
                    });
                }
                ki = j;
            }
            ki += 1;
        }
    }

    let mut segs: Vec<Seg> = Vec::new();
    let mut vias: Vec<Via> = Vec::new();
    let all_lines: Vec<&str> = kicad_src.lines().collect();
    let mut li = 0usize;
    while li < all_lines.len() {
        let t = all_lines[li].trim();
        if t.starts_with("(segment") || t.starts_with("(via") {
            let is_seg = t.starts_with("(segment");
            let mut depth = 0i32;
            let start_l = li;
            while li < all_lines.len() {
                for ch in all_lines[li].chars() {
                    if ch == '(' { depth += 1; }
                    else if ch == ')' { depth -= 1; }
                }
                if depth <= 0 { break; }
                li += 1;
            }
            let end_l = li.min(all_lines.len() - 1);
            let blk = all_lines[start_l..=end_l].join(" ");
            if is_seg {
                if let (Some((x1, y1)), Some((x2, y2)), Some(w), Some(layer), Some(nn)) = (
                    parse_f64_after(&blk, "(start "),
                    parse_f64_after(&blk, "(end "),
                    parse_one_f64(&blk, "(width "),
                    parse_str_after(&blk, "(layer "),
                    parse_one_f64(&blk, "(net "),
                ) {
                    let net = num_to_net.get(&(nn as usize)).cloned().unwrap_or_default();
                    segs.push(Seg { x1, y1, x2, y2, hw: w * 0.5, layer, net });
                }
            } else if let (Some((x, y)), Some(sz), Some(dr), Some(nn)) = (
                parse_f64_after(&blk, "(at "),
                parse_one_f64(&blk, "(size "),
                parse_one_f64(&blk, "(drill "),
                parse_one_f64(&blk, "(net "),
            ) {
                let net = num_to_net.get(&(nn as usize)).cloned().unwrap_or_default();
                vias.push(Via { x, y, r: sz * 0.5, drill_r: dr * 0.5, net });
            }
        }
        li += 1;
    }
    println!("Parsed {} pads, {} segs, {} vias", pads.len(), segs.len(), vias.len());

    // Parse top-level (zone ...) blocks at depth 1 (indented with single tab `\t(zone`)
    let lines: Vec<&str> = kicad_src.lines().collect();
    let board_inset = rounded_board_inset(85.0, 56.0, 2.0, 0.35);

    let mut out_lines: Vec<String> = Vec::with_capacity(lines.len() + 2000);
    let mut seen_zones: HashSet<(String, String)> = HashSet::new();
    let mut emitted_outer: Vec<(String, Vec<[f64; 2]>)> = Vec::new();
    let net_to_num: HashMap<String, usize> = num_to_net.iter().map(|(&k, v)| (v.clone(), k)).collect();
    let mut i = 0;
    let mut zones_filled = 0usize;
    while i < lines.len() {
        if lines[i] == "\t(zone" {
            // Find matching closing `\t)`
            let start = i;
            let mut depth = 0i32;
            let mut end = i;
            while end < lines.len() {
                for ch in lines[end].chars() {
                    if ch == '(' { depth += 1; }
                    else if ch == ')' { depth -= 1; }
                }
                if depth == 0 { break; }
                end += 1;
            }
            let block = lines[start..=end].join("\n");
            let net_name = parse_str_after(&block, "(net_name ").unwrap_or_default();
            let layer = parse_str_after(&block, "(layer ").unwrap_or_default();
            seen_zones.insert((net_name.clone(), layer.clone()));
            let is_outer = layer == "F.Cu" || layer == "B.Cu";
            let clr = parse_one_f64(&block, "(clearance ").unwrap_or(0.20).max(if is_outer { 0.52 } else if layer == "In4.Cu" { 0.26 } else { 0.23 });
            // Skip redundant B.Cu GND pour (In1.Cu is the dedicated GND plane)
            let skip_pour = net_name == "GND" && layer == "B.Cu";

            // Extract zone polygon pts (supports both single-line and multi-line)
            let mut poly: Vec<[f64; 2]> = Vec::new();
            let mut in_poly = false;
            for l in &lines[start..=end] {
                let t = l.trim();
                if t.starts_with("(polygon") { in_poly = true; }
                else if t.starts_with("(filled_polygon") { in_poly = false; }
                if in_poly {
                    let mut rest = t;
                    while let Some(pos) = rest.find("(xy ") {
                        rest = &rest[pos + 4..];
                        if let Some(ep) = rest.find(')') {
                            let mut it = rest[..ep].split_whitespace();
                            if let (Some(xs), Some(ys)) = (it.next(), it.next()) {
                                if let (Ok(x), Ok(y)) = (xs.parse::<f64>(), ys.parse::<f64>()) {
                                    poly.push([x, y]);
                                }
                            }
                            rest = &rest[ep + 1..];
                        } else { break; }
                    }
                }
            }

            // Clip zone polygon against board_inset
            let poly = ensure_ccw(poly);
            let board_ccw = ensure_ccw(board_inset.clone());
            let clipped = poly.overlay(&board_ccw, OverlayRule::Intersect, FillRule::NonZero);
            let mut obs: Vec<Vec<[f64; 2]>> = Vec::new();

            // Add obstacles on this layer
            for p in &pads {
                let on_layer = p.is_thru || p.layers.contains(&layer);
                if !on_layer { continue; }
                if !p.is_npth && p.net == net_name { continue; }
                let pad_clr = if p.is_npth { 0.30 } else { clr + 0.02 };
                if p.is_thru && !p.layers.contains(&layer) {
                    // Inner plane antipad around THT pad/drill
                    let ar = (p.r + pad_clr).max(p.drill_r + 0.28);
                    obs.push(ensure_ccw(circle_poly(p.x, p.y, ar, 8)));
                } else if p.is_circle {
                    let ar = (p.r + pad_clr).max(p.drill_r + 0.28);
                    obs.push(ensure_ccw(circle_poly(p.x, p.y, ar, 8)));
                } else {
                    obs.push(ensure_ccw(rect_poly(p.x, p.y, p.cos_a, p.sin_a, p.hw + pad_clr, p.hh + pad_clr)));
                    if p.drill_r > 0.0 {
                        obs.push(ensure_ccw(circle_poly(p.x, p.y, p.drill_r + 0.28, 8)));
                    }
                }
            }
            for v in &vias {
                if v.net == net_name { continue; }
                let ar = (v.r + clr + 0.02).max(v.drill_r + 0.28);
                obs.push(ensure_ccw(circle_poly(v.x, v.y, ar, 8)));
            }
            for s in &segs {
                if s.layer != layer || s.net == net_name { continue; }
                obs.push(ensure_ccw(capsule_poly(s.x1, s.y1, s.x2, s.y2, s.hw + clr + 0.02)));
            }

            let filled = if skip_pour {
                Vec::new()
            } else {
                clipped.overlay(&obs, OverlayRule::Difference, FillRule::NonZero)
            };

            // Emit zone block WITHOUT any old filled_polygon, then append new filled_polygon(s)
            let mut skip_filled = false;
            let mut skip_depth = 0i32;
            for l in &lines[start..end] {
                if l.trim().starts_with("(filled_polygon") {
                    skip_filled = true;
                    skip_depth = 0;
                }
                if skip_filled {
                    for ch in l.chars() {
                        if ch == '(' { skip_depth += 1; }
                        else if ch == ')' { skip_depth -= 1; }
                    }
                    if skip_depth <= 0 { skip_filled = false; }
                    continue;
                }
                out_lines.push((*l).to_string());
            }

            let mut kept = 0usize;
            let mut valid_shapes: Vec<&Vec<Vec<[f64; 2]>>> = filled
                .iter()
                .filter(|shape| {
                    if shape.is_empty() || poly_area(&shape[0]).abs() < 0.20 {
                        return false;
                    }
                    pads.iter().any(|p| {
                        p.net == net_name
                            && (p.is_thru || p.layers.contains(&layer))
                            && point_in_shape([p.x, p.y], shape)
                    }) || vias
                        .iter()
                        .any(|v| v.net == net_name && point_in_shape([v.x, v.y], shape))
                })
                .collect();
            // Sort by area descending; on outer layers keep only the single largest island so a pour never splits!
            valid_shapes.sort_by(|a, b| {
                poly_area(&b[0])
                    .abs()
                    .partial_cmp(&poly_area(&a[0]).abs())
                    .unwrap()
            });
            if is_outer && valid_shapes.len() > 1 {
                valid_shapes.truncate(1);
            }
            for shape in valid_shapes {
                let ring = bridge_holes(shape);
                if is_outer {
                    emitted_outer.push((layer.clone(), ring.clone()));
                }
                out_lines.push("\t\t(filled_polygon".to_string());
                out_lines.push(format!("\t\t\t(layer \"{}\")", layer));
                out_lines.push("\t\t\t(pts".to_string());
                for pt in &ring {
                    out_lines.push(format!("\t\t\t\t(xy {:.4} {:.4})", pt[0], pt[1]));
                }
                out_lines.push("\t\t\t)".to_string());
                out_lines.push("\t\t)".to_string());
                kept += 1;
            }
            out_lines.push(lines[end].to_string());
            println!("Filled zone {:10} on {:6}: {} island(s)", net_name, layer, kept);
            zones_filled += 1;
            i = end + 1;
        } else {
            out_lines.push(lines[i].to_string());
            i += 1;
        }
    }

    // Auto-add missing high-current HV copper pours before final closing ')'
    let hv_pours: &[(&str, &str)] = &[
        ("VIN_RAW", "F.Cu"),
        ("VIN_F", "F.Cu"),
        ("VIN", "F.Cu"),
        ("VIN_S", "F.Cu"),
        ("P1_OUT", "F.Cu"),
        ("P2_OUT", "F.Cu"),
        ("P3_OUT", "F.Cu"),
        ("P4_OUT", "F.Cu"),
        ("P5_OUT", "F.Cu"),
        ("P1_SRC", "F.Cu"),
        ("P2_SRC", "F.Cu"),
        ("P3_SRC", "F.Cu"),
        ("P4_SRC", "F.Cu"),
        ("P5_SRC", "F.Cu"),
        ("P2_SH", "F.Cu"),
        ("P3_SH", "F.Cu"),
        ("P5_SH", "F.Cu"),
        ("P5_SH", "B.Cu"),
    ];
    let mut hv_lines: Vec<String> = Vec::new();
    let board_ccw = ensure_ccw(board_inset.clone());
    for (idx_hv, &(hv_net, hv_layer)) in hv_pours.iter().enumerate() {
        if seen_zones.contains(&(hv_net.to_string(), hv_layer.to_string())) {
            continue;
        }
        let Some(&net_num) = net_to_num.get(hv_net) else { continue; };
        let net_pads: Vec<&WorldPad> = pads.iter().filter(|p| p.net == hv_net && (p.is_thru || p.layers.contains(hv_layer))).collect();
        if net_pads.is_empty() { continue; }
        let mut x0 = f64::INFINITY; let mut y0 = f64::INFINITY;
        let mut x1 = f64::NEG_INFINITY; let mut y1 = f64::NEG_INFINITY;
        for p in &net_pads {
            x0 = x0.min(p.x - p.r - 1.2); y0 = y0.min(p.y - p.r - 1.2);
            x1 = x1.max(p.x + p.r + 1.2); y1 = y1.max(p.y + p.r + 1.2);
        }
        x0 = x0.max(0.5); y0 = y0.max(0.5); x1 = x1.min(84.5); y1 = y1.min(55.5);
        let poly = ensure_ccw(vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]);
        let clipped = poly.overlay(&board_ccw, OverlayRule::Intersect, FillRule::NonZero);
        let clr = 0.52;
        let mut obs: Vec<Vec<[f64; 2]>> = Vec::new();
        for p in &pads {
            let on_layer = p.is_thru || p.layers.contains(hv_layer);
            if !on_layer || (!p.is_npth && p.net == hv_net) { continue; }
            let pad_clr = if p.is_npth { 0.30 } else { clr + 0.02 };
            if p.is_circle {
                obs.push(ensure_ccw(circle_poly(p.x, p.y, (p.r + pad_clr).max(p.drill_r + 0.28), 8)));
            } else {
                obs.push(ensure_ccw(rect_poly(p.x, p.y, p.cos_a, p.sin_a, p.hw + pad_clr, p.hh + pad_clr)));
                if p.drill_r > 0.0 {
                    obs.push(ensure_ccw(circle_poly(p.x, p.y, p.drill_r + 0.28, 8)));
                }
            }
        }
        for v in &vias {
            if v.net == hv_net { continue; }
            obs.push(ensure_ccw(circle_poly(v.x, v.y, (v.r + clr + 0.02).max(v.drill_r + 0.28), 8)));
        }
        for s in &segs {
            if s.layer != hv_layer || s.net == hv_net { continue; }
            obs.push(ensure_ccw(capsule_poly(s.x1, s.y1, s.x2, s.y2, s.hw + clr + 0.02)));
        }
        for (ol, oring) in &emitted_outer {
            if ol != hv_layer { continue; }
            obs.push(ensure_ccw(oring.clone()));
            for w in 0..oring.len() {
                let a = oring[w];
                let b = oring[(w + 1) % oring.len()];
                if (a[0] - b[0]).hypot(a[1] - b[1]) > 0.01 {
                    obs.push(ensure_ccw(capsule_poly(a[0], a[1], b[0], b[1], clr + 0.04)));
                }
            }
        }
        let filled = clipped.overlay(&obs, OverlayRule::Difference, FillRule::NonZero);
        let mut valid: Vec<&Vec<Vec<[f64; 2]>>> = filled.iter().filter(|shape| {
            !shape.is_empty() && poly_area(&shape[0]).abs() >= 0.50 &&
            net_pads.iter().any(|p| point_in_shape([p.x, p.y], shape))
        }).collect();
        valid.sort_by(|a, b| poly_area(&b[0]).abs().partial_cmp(&poly_area(&a[0]).abs()).unwrap());
        if valid.is_empty() { continue; }
        valid.truncate(1);
        let ring = bridge_holes(valid[0]);
        emitted_outer.push((hv_layer.to_string(), ring.clone()));
        hv_lines.push("\t(zone".to_string());
        hv_lines.push(format!("\t\t(net {})", net_num));
        hv_lines.push(format!("\t\t(net_name \"{}\")", hv_net));
        hv_lines.push(format!("\t\t(layer \"{}\")", hv_layer));
        hv_lines.push(format!("\t\t(uuid \"bbbb0001-0000-4000-8000-{:012x}\")", idx_hv + 1));
        hv_lines.push("\t\t(hatch edge 0.5)".to_string());
        hv_lines.push("\t\t(priority 1)".to_string());
        hv_lines.push("\t\t(connect_pads yes (clearance 0.3))".to_string());
        hv_lines.push("\t\t(min_thickness 0.25)".to_string());
        hv_lines.push("\t\t(filled_areas_thickness no)".to_string());
        hv_lines.push("\t\t(fill yes (thermal_gap 0.3) (thermal_bridge_width 0.5))".to_string());
        hv_lines.push("\t\t(polygon".to_string());
        hv_lines.push("\t\t\t(pts".to_string());
        hv_lines.push(format!("\t\t\t\t(xy {:.4} {:.4}) (xy {:.4} {:.4}) (xy {:.4} {:.4}) (xy {:.4} {:.4})", x0, y0, x1, y0, x1, y1, x0, y1));
        hv_lines.push("\t\t\t)".to_string());
        hv_lines.push("\t\t)".to_string());
        hv_lines.push("\t\t(filled_polygon".to_string());
        hv_lines.push(format!("\t\t\t(layer \"{}\")", hv_layer));
        hv_lines.push("\t\t\t(pts".to_string());
        for pt in &ring {
            hv_lines.push(format!("\t\t\t\t(xy {:.4} {:.4})", pt[0], pt[1]));
        }
        hv_lines.push("\t\t\t)".to_string());
        hv_lines.push("\t\t)".to_string());
        hv_lines.push("\t)".to_string());
        println!("Added HV pour {:10} on {:6}: 1 island (area {:.1} mm2)", hv_net, hv_layer, poly_area(&valid[0][0]).abs());
        zones_filled += 1;
    }
    if !hv_lines.is_empty() {
        // Insert right before the final closing ')'
        if let Some(pos) = out_lines.iter().rposition(|l| l.trim() == ")") {
            out_lines.splice(pos..pos, hv_lines);
        }
    }

    fs::write(kicad_out, out_lines.join("\n") + "\n").unwrap();
    println!("Wrote {} ({} zones filled)", kicad_out, zones_filled);
}
