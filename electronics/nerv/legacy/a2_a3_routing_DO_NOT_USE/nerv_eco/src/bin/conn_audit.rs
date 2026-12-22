use std::fs;

#[derive(Debug, Clone)]
struct BBox { min_x: f64, min_y: f64, max_x: f64, max_y: f64 }
impl BBox {
    fn empty() -> Self { Self { min_x: 1e9, min_y: 1e9, max_x: -1e9, max_y: -1e9 } }
    fn valid(&self) -> bool { self.min_x <= self.max_x && self.min_y <= self.max_y }
    fn expand(&mut self, x: f64, y: f64) {
        self.min_x = self.min_x.min(x); self.max_x = self.max_x.max(x);
        self.min_y = self.min_y.min(y); self.max_y = self.max_y.max(y);
    }
    fn dist(&self, o: &BBox) -> f64 {
        let dx = (self.min_x - o.max_x).max(o.min_x - self.max_x).max(0.0);
        let dy = (self.min_y - o.max_y).max(o.min_y - self.max_y).max(0.0);
        if dx == 0.0 && dy == 0.0 {
            -((self.max_x.min(o.max_x) - self.min_x.max(o.min_x)).min(self.max_y.min(o.max_y) - self.min_y.max(o.min_y)))
        } else { (dx*dx + dy*dy).sqrt() }
    }
}

#[derive(Debug, Clone)]
struct Pad { bb: BBox, is_tht: bool, name: String }

#[derive(Debug, Clone)]
struct Fp {
    refdes: String, fp_name: String, side: String, x: f64, y: f64, rot: f64,
    crtyd: BBox, fab: BBox, pads: Vec<Pad>, silk_segs: Vec<BBox>,
}

fn transform(fx: f64, fy: f64, rot_deg: f64, lx: f64, ly: f64) -> (f64, f64) {
    let (s, c) = rot_deg.to_radians().sin_cos();
    (fx + lx * c + ly * s, fy - lx * s + ly * c)
}
fn extract_pair(line: &str, key: &str) -> Option<(f64, f64)> {
    let pat = format!("({} ", key);
    let idx = line.find(&pat)?;
    let rest = &line[idx + pat.len()..];
    let p: Vec<&str> = rest[..rest.find(')')?].split_whitespace().collect();
    if p.len() >= 2 { Some((p[0].parse().ok()?, p[1].parse().ok()?)) } else { None }
}
fn extract_triple(line: &str, key: &str) -> Option<(f64, f64, f64)> {
    let pat = format!("({} ", key);
    let idx = line.find(&pat)?;
    let rest = &line[idx + pat.len()..];
    let p: Vec<&str> = rest[..rest.find(')')?].split_whitespace().collect();
    if p.len() >= 3 { Some((p[0].parse().ok()?, p[1].parse().ok()?, p[2].parse().ok()?)) }
    else if p.len() == 2 { Some((p[0].parse().ok()?, p[1].parse().ok()?, 0.0)) } else { None }
}
fn extract_quoted(line: &str, prefix: &str) -> Option<String> {
    let idx = line.find(prefix)?;
    let rest = &line[idx + prefix.len()..];
    let q1 = rest.find('"')?;
    let r2 = &rest[q1 + 1..];
    Some(r2[..r2.find('"')?].to_string())
}

fn min_pad_dist(a: &[Pad], b: &[Pad], tht_only_a: bool, tht_only_b: bool) -> f64 {
    let mut best = 999.0_f64;
    for pa in a {
        if tht_only_a && !pa.is_tht { continue; }
        for pb in b {
            if tht_only_b && !pb.is_tht { continue; }
            best = best.min(pa.bb.dist(&pb.bb));
        }
    }
    best
}

fn main() {
    let text = fs::read_to_string(std::env::args().nth(1).unwrap_or_else(|| "<rose>/electronics/nerv/place/nerv_card_fin.kicad_pcb".into())).unwrap();
    let mut fps: Vec<Fp> = Vec::new();
    let mut cur: Option<Fp> = None;
    let (mut got_layer, mut got_at) = (false, false);

    for line in text.lines() {
        if line.starts_with("\t(footprint ") {
            cur = Some(Fp {
                refdes: String::new(),
                fp_name: extract_quoted(line, "(footprint ").unwrap_or_default(),
                side: "F".into(), x: 0.0, y: 0.0, rot: 0.0,
                crtyd: BBox::empty(), fab: BBox::empty(), pads: Vec::new(), silk_segs: Vec::new(),
            });
            got_layer = false; got_at = false;
            continue;
        }
        if line == "\t)" {
            if let Some(fp) = cur.take() {
                if !fp.refdes.is_empty() && !fp.refdes.starts_with("NERV_SILK") && !fp.refdes.starts_with("ART_") {
                    fps.push(fp);
                }
            }
            continue;
        }
        if let Some(fp) = cur.as_mut() {
            if !got_layer && line.starts_with("\t\t(layer ") {
                if line.contains("\"B.Cu\"") { fp.side = "B".into(); }
                got_layer = true;
            } else if !got_at && line.starts_with("\t\t(at ") {
                if let Some((x, y, r)) = extract_triple(line, "at") { fp.x = x; fp.y = y; fp.rot = r; got_at = true; }
            } else if line.contains("(property \"Reference\"") {
                if let Some(r) = extract_quoted(line, "(property \"Reference\" ") { fp.refdes = r; }
            } else if line.contains("(fp_line ") || line.contains("(fp_rect ") {
                if let (Some((x1, y1)), Some((x2, y2))) = (extract_pair(line, "start"), extract_pair(line, "end")) {
                    let mut seg = BBox::empty();
                    let pts: Vec<(f64, f64)> = if line.contains("(fp_rect ") {
                        vec![(x1,y1),(x2,y2),(x1,y2),(x2,y1)]
                    } else { vec![(x1,y1),(x2,y2)] };
                    for (lx, ly) in pts {
                        let (gx, gy) = transform(fp.x, fp.y, fp.rot, lx, ly);
                        seg.expand(gx, gy);
                        if line.contains("CrtYd") { fp.crtyd.expand(gx, gy); }
                        else if line.contains("Fab") { fp.fab.expand(gx, gy); }
                    }
                    if line.contains("SilkS") { fp.silk_segs.push(seg); }
                }
            } else if line.contains("(pad ") {
                let is_tht = line.contains("thru_hole") || line.contains("np_thru_hole");
                let pname = extract_quoted(line, "(pad ").unwrap_or_default();
                if let (Some((lx, ly, pad_rot)), Some((sx, sy))) = (extract_triple(line, "at"), extract_pair(line, "size")) {
                    let (gx, gy) = transform(fp.x, fp.y, fp.rot, lx, ly);
                    let (s, c) = pad_rot.to_radians().sin_cos();
                    let (hw, hh) = (sx * 0.5, sy * 0.5);
                    let mut bb = BBox::empty();
                    for &(dx, dy) in &[(-hw,-hh),(hw,-hh),(hw,hh),(-hw,hh)] {
                        bb.expand(gx + dx*c + dy*s, gy - dx*s + dy*c);
                    }
                    fp.pads.push(Pad { bb, is_tht, name: pname });
                }
            }
        }
    }

    println!("=== CONNECTOR-BY-CONNECTOR EXACT CLEARANCE AUDIT ===\n");
    for c in fps.iter().filter(|f| f.refdes.starts_with('J')) {
        let c_body = if c.fab.valid() { c.fab.clone() } else {
            let mut b = BBox::empty(); for p in &c.pads { b.expand(p.bb.min_x, p.bb.min_y); b.expand(p.bb.max_x, p.bb.max_y); } b
        };
        let c_crt = if c.crtyd.valid() { c.crtyd.clone() } else { c_body.clone() };
        println!("### {} ({}) [{}] at ({:.2}, {:.2}, {:.0}°)", c.refdes, c.fp_name.split(':').last().unwrap_or(""), c.side, c.x, c.y, c.rot);
        let mut hits: Vec<(f64, String)> = Vec::new();
        for o in &fps {
            if o.refdes == c.refdes { continue; }
            let same_side = o.side == c.side;
            let o_body = if o.fab.valid() { o.fab.clone() } else {
                let mut b = BBox::empty(); for p in &o.pads { b.expand(p.bb.min_x, p.bb.min_y); b.expand(p.bb.max_x, p.bb.max_y); } b
            };
            let o_crt = if o.crtyd.valid() { o.crtyd.clone() } else { o_body.clone() };

            if same_side {
                let d_pad = min_pad_dist(&c.pads, &o.pads, false, false);
                let d_body_body = c_body.dist(&o_body);
                let mut d_body_opad = 999.0_f64;
                for op in &o.pads { d_body_opad = d_body_opad.min(c_body.dist(&op.bb)); }
                let d_crt = c_crt.dist(&o_crt);
                let mut d_silk_opad = 999.0_f64;
                for ss in &c.silk_segs { for op in &o.pads { d_silk_opad = d_silk_opad.min(ss.dist(&op.bb)); } }
                let worst = d_pad.min(d_body_body).min(d_body_opad).min(d_silk_opad);
                if worst < 1.0 || d_crt < 0.0 {
                    hits.push((worst, format!(
                        "  SAME {:6} ({:24}) at ({:5.2},{:5.2},{:3.0}°) | pad={:+.2} body-body={:+.2} body-pad={:+.2} crtyd={:+.2} silk-pad={:+.2}",
                        o.refdes, o.fp_name.split(':').last().unwrap_or("").chars().take(24).collect::<String>(),
                        o.x, o.y, o.rot, d_pad, d_body_body, d_body_opad, d_crt, d_silk_opad
                    )));
                }
            } else {
                // Opposite side: only THT pins of c vs pads/body of o (or THT pins of o vs c)
                let d_tht_pad = min_pad_dist(&c.pads, &o.pads, true, false);
                let mut d_tht_obody = 999.0_f64;
                for cp in &c.pads { if cp.is_tht { d_tht_obody = d_tht_obody.min(cp.bb.dist(&o_body)); } }
                let worst = d_tht_pad.min(d_tht_obody);
                if worst < 0.8 {
                    hits.push((worst, format!(
                        "  OPP  {:6} ({:24}) at ({:5.2},{:5.2},{:3.0}°) [{}] | tht-pad={:+.2} tht-body={:+.2}",
                        o.refdes, o.fp_name.split(':').last().unwrap_or("").chars().take(24).collect::<String>(),
                        o.x, o.y, o.rot, o.side, d_tht_pad, d_tht_obody
                    )));
                }
            }
        }
        hits.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        if hits.is_empty() { println!("  (all neighbors >= 1.0 mm clear!)"); }
        for (_, s) in hits.iter().take(12) { println!("{}", s); }
        println!();
    }

    println!("=== MOUNTING HOLES H1..H4 (M3 screw head radius 2.75 mm / 5.5 mm OD) ===\n");
    for h in fps.iter().filter(|f| f.refdes.starts_with('H')) {
        println!("### {} at ({:.2}, {:.2})", h.refdes, h.x, h.y);
        for o in &fps {
            if o.refdes == h.refdes { continue; }
            let o_body = if o.fab.valid() { o.fab.clone() } else { continue; };
            let cx = h.x.clamp(o_body.min_x, o_body.max_x);
            let cy = h.y.clamp(o_body.min_y, o_body.max_y);
            let d = ((h.x - cx).powi(2) + (h.y - cy).powi(2)).sqrt();
            if d < 3.2 {
                println!("  {:6} ({:24}) [{}] at ({:5.2},{:5.2}) | dist from hole center = {:.2} mm (gap to 5.5mm head = {:+.2} mm)",
                    o.refdes, o.fp_name.split(':').last().unwrap_or("").chars().take(24).collect::<String>(),
                    o.side, o.x, o.y, d, d - 2.75);
            }
        }
    }
}
