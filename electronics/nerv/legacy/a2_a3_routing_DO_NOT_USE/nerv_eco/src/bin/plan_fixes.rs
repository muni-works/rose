use std::fs;

#[derive(Clone, Debug)]
enum SExpr { Atom(String), List(Vec<SExpr>) }

fn parse_sexpr(s: &str) -> Vec<SExpr> {
    let mut stack: Vec<Vec<SExpr>> = vec![Vec::new()];
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c.is_ascii_whitespace() { i += 1; continue; }
        if c == b'(' { stack.push(Vec::new()); i += 1; continue; }
        if c == b')' {
            let list = stack.pop().unwrap();
            stack.last_mut().unwrap().push(SExpr::List(list));
            i += 1; continue;
        }
        if c == b'"' {
            i += 1;
            let mut out = String::new();
            while i < bytes.len() && bytes[i] != b'"' {
                if bytes[i] == b'\\' && i + 1 < bytes.len() { i += 1; }
                out.push(bytes[i] as char);
                i += 1;
            }
            i += 1;
            stack.last_mut().unwrap().push(SExpr::Atom(out));
            continue;
        }
        let start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'(' && bytes[i] != b')' { i += 1; }
        stack.last_mut().unwrap().push(SExpr::Atom(s[start..i].to_string()));
    }
    stack.pop().unwrap()
}

fn tag(e: &SExpr) -> Option<&str> {
    if let SExpr::List(v) = e { if let Some(SExpr::Atom(a)) = v.first() { return Some(a); } }
    None
}
fn atom(e: &SExpr) -> Option<&str> { if let SExpr::Atom(a) = e { Some(a) } else { None } }
fn fnum(e: &SExpr) -> Option<f64> { atom(e)?.parse().ok() }
fn find_child<'a>(v: &'a [SExpr], name: &str) -> Option<&'a [SExpr]> {
    for c in v { if let SExpr::List(l) = c { if l.first().and_then(atom) == Some(name) { return Some(l); } } }
    None
}

#[derive(Clone, Debug)]
struct BBox { min_x: f64, min_y: f64, max_x: f64, max_y: f64 }
impl BBox {
    fn empty() -> Self { Self { min_x: 1e9, min_y: 1e9, max_x: -1e9, max_y: -1e9 } }
    fn valid(&self) -> bool { self.min_x <= self.max_x && self.min_y <= self.max_y }
    fn add_pt(&mut self, x: f64, y: f64) {
        self.min_x = self.min_x.min(x); self.max_x = self.max_x.max(x);
        self.min_y = self.min_y.min(y); self.max_y = self.max_y.max(y);
    }
    fn expand(&self, m: f64) -> Self {
        Self { min_x: self.min_x - m, min_y: self.min_y - m, max_x: self.max_x + m, max_y: self.max_y + m }
    }
    fn dist(&self, o: &BBox) -> f64 {
        let dx = (self.min_x - o.max_x).max(o.min_x - self.max_x);
        let dy = (self.min_y - o.max_y).max(o.min_y - self.max_y);
        if dx <= 0.0 && dy <= 0.0 { dx.max(dy) }
        else if dx > 0.0 && dy > 0.0 { (dx*dx + dy*dy).sqrt() }
        else { dx.max(dy) }
    }
}

#[derive(Clone, Debug)]
struct Fp {
    refdes: String,
    fp_name: String,
    side: char,
    x: f64, y: f64, rot: f64,
    fab: BBox,
    crtyd: BBox,
    pads_all: BBox,
    tht_pads: Vec<BBox>,
}

fn xform(fx: f64, fy: f64, rot_deg: f64, lx: f64, ly: f64) -> (f64, f64) {
    let th = rot_deg.to_radians();
    let (c, s) = (th.cos(), th.sin());
    (fx + lx * c + ly * s, fy - lx * s + ly * c)
}

fn parse_fps(path: &str) -> Vec<Fp> {
    let s = fs::read_to_string(path).unwrap();
    let root = parse_sexpr(&s);
    let board = match &root[0] { SExpr::List(l) => l, _ => panic!() };
    let mut fps = Vec::new();
    for item in board {
        if tag(item) != Some("footprint") { continue; }
        let l = match item { SExpr::List(v) => v, _ => continue };
        let fp_name = atom(&l[1]).unwrap_or("").to_string();
        let side = if find_child(l, "layer").and_then(|v| atom(&v[1])) == Some("B.Cu") { 'B' } else { 'F' };
        let at = find_child(l, "at").unwrap();
        let x = fnum(&at[1]).unwrap();
        let y = fnum(&at[2]).unwrap();
        let rot = at.get(3).and_then(fnum).unwrap_or(0.0);
        let mut refdes = String::new();
        let mut fab = BBox::empty();
        let mut crtyd = BBox::empty();
        let mut pads_all = BBox::empty();
        let mut tht_pads = Vec::new();
        for ch in l {
            let cl = match ch { SExpr::List(v) => v, _ => continue };
            let t = cl.first().and_then(atom).unwrap_or("");
            if t == "property" && cl.get(1).and_then(atom) == Some("Reference") {
                refdes = cl.get(2).and_then(atom).unwrap_or("").to_string();
            } else if t == "fp_rect" || t == "fp_line" {
                let lay = find_child(cl, "layer").and_then(|v| atom(&v[1])).unwrap_or("");
                let st = find_child(cl, "start"); let en = find_child(cl, "end");
                if let (Some(st), Some(en)) = (st, en) {
                    let (x1, y1) = (fnum(&st[1]).unwrap(), fnum(&st[2]).unwrap());
                    let (x2, y2) = (fnum(&en[1]).unwrap(), fnum(&en[2]).unwrap());
                    let pts = if t == "fp_rect" { vec![(x1,y1),(x2,y1),(x2,y2),(x1,y2)] } else { vec![(x1,y1),(x2,y2)] };
                    for (px, py) in pts {
                        let (wx, wy) = xform(x, y, rot, px, py);
                        if lay.ends_with(".Fab") { fab.add_pt(wx, wy); }
                        if lay.ends_with(".CrtYd") { crtyd.add_pt(wx, wy); }
                    }
                }
            } else if t == "pad" {
                let ptype = cl.get(2).and_then(atom).unwrap_or("");
                let pat = find_child(cl, "at").unwrap();
                let (px, py) = (fnum(&pat[1]).unwrap(), fnum(&pat[2]).unwrap());
                let prot = pat.get(3).and_then(fnum).unwrap_or(0.0);
                let psz = find_child(cl, "size").unwrap();
                let (w, h) = (fnum(&psz[1]).unwrap(), fnum(&psz[2]).unwrap());
                let (wx, wy) = xform(x, y, rot, px, py);
                let (ew, eh) = if ((prot).abs() % 180.0 - 90.0).abs() < 1.0 { (h*0.5, w*0.5) } else { (w*0.5, h*0.5) };
                let mut bb = BBox::empty();
                bb.add_pt(wx - ew, wy - eh); bb.add_pt(wx + ew, wy + eh);
                pads_all.add_pt(wx - ew, wy - eh); pads_all.add_pt(wx + ew, wy + eh);
                if ptype == "thru_hole" || ptype == "np_thru_hole" { tht_pads.push(bb); }
            }
        }
        fps.push(Fp { refdes, fp_name, side, x, y, rot, fab, crtyd, pads_all, tht_pads });
    }
    fps
}

fn main() {
    let fps = parse_fps("electronics/nerv/place/nerv_card_fin.kicad_pcb");

    // 1) Check what happens if J13 shifts +3.0 in Y -> (73.27, 26.25) and J14 shifts +3.0 -> (73.27, 44.25)
    // and C25, C69, C70, C87 shift +3.0 -> y=31.00
    println!("=== 1) SHIFT J13 (+3.0 -> y=26.25) & J14 (+3.0 -> y=44.25) COLLISION CHECK ===");
    for (name, new_y) in [("J13", 26.25_f64), ("J14", 44.25_f64)] {
        let fp = fps.iter().find(|f| f.refdes == name).unwrap();
        let dy = new_y - fp.y;
        // True XT30 body at rot=180: X=[72.47..85.00], Y=[new_y-12.00..new_y+3.50]
        let new_fab = BBox { min_x: 72.47, max_x: 85.00, min_y: new_y - 12.00, max_y: new_y + 3.50 };
        let new_tht: Vec<BBox> = fp.tht_pads.iter().map(|b| BBox { min_x: b.min_x, max_x: b.max_x, min_y: b.min_y + dy, max_y: b.max_y + dy }).collect();
        println!("{} shifted to y={:.2} (body Y=[{:.2}..{:.2}]):", name, new_y, new_fab.min_y, new_fab.max_y);
        for o in &fps {
            if o.refdes == name { continue; }
            if o.side == 'F' {
                let ob = if o.fab.valid() { &o.fab } else { &o.pads_all };
                let d = new_fab.dist(ob);
                if d < 1.2 {
                    println!("  F.Cu neighbor {:6} at ({:5.2},{:5.2}) | body dist = {:+.2} mm", o.refdes, o.x, o.y, d);
                }
            } else {
                let ob = if o.pads_all.valid() { &o.pads_all } else { &o.fab };
                let mut d = 999.0_f64;
                for tp in &new_tht { d = d.min(tp.dist(ob)); }
                if d < 1.0 {
                    println!("  B.Cu THT hit  {:6} ({:20}) at ({:5.2},{:5.2}) | tht-pad dist = {:+.2} mm", o.refdes, o.fp_name.split(':').last().unwrap_or("").chars().take(20).collect::<String>(), o.x, o.y, d);
                }
            }
        }
    }

    // 2) Check C25, C69, C70, C87 shifted +3.0 -> y=31.00
    println!("\n=== 2) CAPS C25/C69/C70/C87 SHIFTED TO y=31.00 ===");
    for cap in ["C25", "C69", "C70", "C87"] {
        let fp = fps.iter().find(|f| f.refdes == cap).unwrap();
        let bb = BBox { min_x: fp.fab.min_x, max_x: fp.fab.max_x, min_y: fp.fab.min_y + 3.0, max_y: fp.fab.max_y + 3.0 };
        for o in &fps {
            if o.side != 'F' || ["C25","C69","C70","C87","J13","J14"].contains(&o.refdes.as_str()) { continue; }
            let d = bb.dist(if o.fab.valid() { &o.fab } else { &o.pads_all });
            if d < 1.0 {
                println!("  {} -> y=31.00 hits F.Cu {} at ({:.2},{:.2}) dist={:+.2}", cap, o.refdes, o.x, o.y, d);
            }
        }
    }

    // 3) Check B.Cu parts near U13 (69.75, 13.24), C500 (71.60, 8.20), C2 (21.80, 1.85), Q5 (79.50, 14.80)
    println!("\n=== 3) B.Cu NEIGHBORS AROUND U13, C500, C2 ===");
    for (label, cx, cy, rad) in [("around U13/C500/J7", 71.0, 11.0, 9.0), ("around C2/J3", 20.0, 3.0, 7.0)] {
        println!("--- {} ---", label);
        for o in &fps {
            if (o.x - cx).abs() < rad && (o.y - cy).abs() < rad && (o.side == 'B' || !o.tht_pads.is_empty()) {
                let bb = if o.pads_all.valid() { &o.pads_all } else { &o.fab };
                println!("  {:6} [{}] ({:22}) at ({:5.2},{:5.2},{:3.0}°) pads=[{:.2}..{:.2}]x[{:.2}..{:.2}]",
                    o.refdes, o.side, o.fp_name.split(':').last().unwrap_or("").chars().take(22).collect::<String>(),
                    o.x, o.y, o.rot, bb.min_x, bb.max_x, bb.min_y, bb.max_y);
            }
        }
    }

    // 4) Search open board spots for J6 (TC2030-IDC-NL: local bbox ~[-3.6..3.6] x [-1.8..1.8], plus 2.5mm F.Cu boot clearance, 1.0mm B.Cu NPTH clearance)
    println!("\n=== 4) BEST OPEN SPOTS FOR J6 (Tag-Connect TC2030-IDC-NL) ===");
    // Prefer north/east side (near STM32H743 U1 SWD pins!)
    let mut cands = Vec::new();
    for rot in [0.0_f64, 90.0] {
        let (hx, hy) = if rot == 0.0 { (3.6, 1.8) } else { (1.8, 3.6) };
        let mut x = 6.0;
        while x <= 79.0 {
            let mut y = 4.0;
            while y <= 52.0 {
                let f_bb = BBox { min_x: x - hx, max_x: x + hx, min_y: y - hy, max_y: y + hy };
                // Check min dist to ALL F.Cu parts and ALL B.Cu parts
                let mut min_f = 999.0_f64;
                let mut min_b = 999.0_f64;
                for o in &fps {
                    if o.refdes == "J6" { continue; }
                    // Use shifted J13/J14!
                    let mut ob = if o.fab.valid() { o.fab.clone() } else { o.pads_all.clone() };
                    if o.refdes == "J13" { ob = BBox { min_x: 72.47, max_x: 85.00, min_y: 14.25, max_y: 29.75 }; }
                    if o.refdes == "J14" { ob = BBox { min_x: 72.47, max_x: 85.00, min_y: 32.25, max_y: 47.75 }; }
                    if o.side == 'F' || !o.tht_pads.is_empty() {
                        min_f = min_f.min(f_bb.dist(&ob));
                    }
                    if o.side == 'B' {
                        let obp = if o.pads_all.valid() { &o.pads_all } else { &o.fab };
                        min_b = min_b.min(f_bb.dist(obp));
                    }
                }
                if min_f >= 1.5 && min_b >= 0.6 {
                    // Distance to STM32 SWD area (~(55, 22)) and J7
                    let dist_mcu = ((x - 58.0).powi(2) + (y - 14.0).powi(2)).sqrt();
                    cands.push((min_f.min(3.5) * 2.0 + min_b.min(2.0) - dist_mcu * 0.05, x, y, rot, min_f, min_b));
                }
                y += 1.0;
            }
            x += 1.0;
        }
    }
    cands.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    for (sc, x, y, rot, mf, mb) in cands.iter().take(20) {
        println!("  ({:5.1}, {:5.1}, rot={:2.0}°) | min_F={:+.2} mm  min_B={:+.2} mm  score={:.2}", x, y, rot, mf, mb, sc);
    }
}
