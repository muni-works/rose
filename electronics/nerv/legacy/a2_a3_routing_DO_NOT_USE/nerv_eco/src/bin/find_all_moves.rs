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
        if c == b')' { let l = stack.pop().unwrap(); stack.last_mut().unwrap().push(SExpr::List(l)); i += 1; continue; }
        if c == b'"' {
            i += 1; let mut out = String::new();
            while i < bytes.len() && bytes[i] != b'"' { if bytes[i] == b'\\' && i+1 < bytes.len() { i += 1; } out.push(bytes[i] as char); i += 1; }
            i += 1; stack.last_mut().unwrap().push(SExpr::Atom(out)); continue;
        }
        let st = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'(' && bytes[i] != b')' { i += 1; }
        stack.last_mut().unwrap().push(SExpr::Atom(s[st..i].to_string()));
    }
    stack.pop().unwrap()
}
fn atom(e: &SExpr) -> Option<&str> { if let SExpr::Atom(a) = e { Some(a) } else { None } }
fn fnum(e: &SExpr) -> Option<f64> { atom(e)?.parse().ok() }
fn find_child<'a>(v: &'a [SExpr], name: &str) -> Option<&'a [SExpr]> {
    for c in v { if let SExpr::List(l) = c { if l.first().and_then(atom) == Some(name) { return Some(l); } } }
    None
}
fn xform(fx: f64, fy: f64, rot_deg: f64, lx: f64, ly: f64) -> (f64, f64) {
    let th = rot_deg.to_radians(); let (c, s) = (th.cos(), th.sin());
    (fx + lx*c + ly*s, fy - lx*s + ly*c)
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
    fn dist(&self, o: &BBox) -> f64 {
        let dx = (self.min_x - o.max_x).max(o.min_x - self.max_x);
        let dy = (self.min_y - o.max_y).max(o.min_y - self.max_y);
        if dx <= 0.0 && dy <= 0.0 { dx.max(dy) }
        else if dx > 0.0 && dy > 0.0 { (dx*dx + dy*dy).sqrt() }
        else { dx.max(dy) }
    }
    fn shift(&self, dx: f64, dy: f64) -> Self {
        Self { min_x: self.min_x + dx, max_x: self.max_x + dx, min_y: self.min_y + dy, max_y: self.max_y + dy }
    }
}

#[derive(Clone, Debug)]
struct Fp {
    refdes: String, fp_name: String, side: char, x: f64, y: f64, rot: f64,
    fab: BBox, pads: BBox, tht_pads: Vec<BBox>, is_tall: bool,
}

fn main() {
    let s = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap();
    let root = parse_sexpr(&s);
    let board = match &root[0] { SExpr::List(l) => l, _ => panic!() };
    let mut fps = Vec::new();
    for item in board {
        let l = match item { SExpr::List(v) => v, _ => continue };
        if l.first().and_then(atom) != Some("footprint") { continue; }
        let fp_name = atom(&l[1]).unwrap_or("").to_string();
        let side = if find_child(l, "layer").and_then(|v| atom(&v[1])) == Some("B.Cu") { 'B' } else { 'F' };
        let at = find_child(l, "at").unwrap();
        let (x, y) = (fnum(&at[1]).unwrap(), fnum(&at[2]).unwrap());
        let rot = at.get(3).and_then(fnum).unwrap_or(0.0);
        let mut refdes = String::new();
        let (mut fab, mut pads) = (BBox::empty(), BBox::empty());
        let mut tht_pads = Vec::new();
        for ch in l {
            let cl = match ch { SExpr::List(v) => v, _ => continue };
            let t = cl.first().and_then(atom).unwrap_or("");
            if t == "property" && cl.get(1).and_then(atom) == Some("Reference") {
                refdes = cl.get(2).and_then(atom).unwrap_or("").to_string();
            } else if t == "fp_rect" || t == "fp_line" {
                let lay = find_child(cl, "layer").and_then(|v| atom(&v[1])).unwrap_or("");
                if !lay.ends_with(".Fab") { continue; }
                if let (Some(st), Some(en)) = (find_child(cl, "start"), find_child(cl, "end")) {
                    let (x1,y1,x2,y2) = (fnum(&st[1]).unwrap(),fnum(&st[2]).unwrap(),fnum(&en[1]).unwrap(),fnum(&en[2]).unwrap());
                    for (px,py) in [(x1,y1),(x2,y1),(x2,y2),(x1,y2)] {
                        let (wx,wy) = xform(x,y,rot,px,py); fab.add_pt(wx,wy);
                    }
                }
            } else if t == "pad" {
                let ptype = cl.get(2).and_then(atom).unwrap_or("");
                let pat = find_child(cl, "at").unwrap();
                let (px,py) = (fnum(&pat[1]).unwrap(), fnum(&pat[2]).unwrap());
                let prot = pat.get(3).and_then(fnum).unwrap_or(0.0);
                let psz = find_child(cl, "size").unwrap();
                let (w,h) = (fnum(&psz[1]).unwrap(), fnum(&psz[2]).unwrap());
                let (wx,wy) = xform(x,y,rot,px,py);
                let (ew,eh) = if (prot.abs() % 180.0 - 90.0).abs() < 1.0 { (h*0.5,w*0.5) } else { (w*0.5,h*0.5) };
                let mut bb = BBox::empty(); bb.add_pt(wx-ew,wy-eh); bb.add_pt(wx+ew,wy+eh);
                pads.add_pt(wx-ew,wy-eh); pads.add_pt(wx+ew,wy+eh);
                if ptype == "thru_hole" || ptype == "np_thru_hole" { tht_pads.push(bb); }
            }
        }
        let is_tall = refdes.starts_with('J') || refdes == "F1" || refdes == "C1" || refdes.starts_with('L');
        fps.push(Fp { refdes, fp_name, side, x, y, rot, fab, pads, tht_pads, is_tall });
    }

    // Check J6 candidates using EXACT 3 NPTH pins on B.Cu + full F.Cu clearance (especially from tall parts >= 2.5mm!)
    println!("=== BEST J6 (TC2030-IDC-NL) SPOTS ON F.Cu ===");
    let npth_local = [(-2.54_f64, 0.0_f64), (2.54, -1.016), (2.54, 1.016)];
    let mut cands = Vec::new();
    for rot in [0.0_f64, 90.0, 180.0, 270.0] {
        let mut x = 6.0;
        while x <= 78.0 {
            let mut y = 3.0;
            while y <= 52.0 {
                // J6 F.Cu body bbox
                let mut j6_f = BBox::empty();
                for (lx, ly) in [(-3.04,-1.52),(3.04,-1.52),(3.04,1.52),(-3.04,1.52)] {
                    let (wx, wy) = xform(x, y, rot, lx, ly); j6_f.add_pt(wx, wy);
                }
                if j6_f.min_x < 2.0 || j6_f.max_x > 83.0 || j6_f.min_y < 1.5 || j6_f.max_y > 54.5 { y += 0.5; continue; }
                let j6_npths: Vec<BBox> = npth_local.iter().map(|&(lx,ly)| {
                    let (wx,wy) = xform(x,y,rot,lx,ly);
                    BBox { min_x: wx-0.5, max_x: wx+0.5, min_y: wy-0.5, max_y: wy+0.5 }
                }).collect();
                let mut min_f_any = 999.0_f64;
                let mut min_f_tall = 999.0_f64;
                let mut min_b_npth = 999.0_f64;
                for o in &fps {
                    if o.refdes == "J6" { continue; }
                    let mut ob = if o.fab.valid() { o.fab.clone() } else { o.pads.clone() };
                    let mut op = if o.pads.valid() { o.pads.clone() } else { ob.clone() };
                    // Account for J13/J14 shifted +3.0 in Y
                    if o.refdes == "J13" || o.refdes == "J14" { ob = ob.shift(0.0, 3.0); op = op.shift(0.0, 3.0); }
                    if o.side == 'F' || !o.tht_pads.is_empty() {
                        let d = j6_f.dist(&ob).min(j6_f.dist(&op));
                        min_f_any = min_f_any.min(d);
                        if o.is_tall { min_f_tall = min_f_tall.min(d); }
                    }
                    if o.side == 'B' {
                        for nh in &j6_npths { min_b_npth = min_b_npth.min(nh.dist(&op)); }
                    }
                }
                if min_f_any >= 0.3 min_f_any >= 0.8 && min_f_tall >= 2.2 && min_b_npth >= 0.6min_f_any >= 0.8 && min_f_tall >= 2.2 && min_b_npth >= 0.6 min_f_tall >= 1.2 min_f_any >= 0.8 && min_f_tall >= 2.2 && min_b_npth >= 0.6min_f_any >= 0.8 && min_f_tall >= 2.2 && min_b_npth >= 0.6 min_b_npth >= 0.25 {
                    // Prefer near STM32 (U1 at ~(53,26) or north edge near y<15)
                    let d_mcu = ((x - 56.0).powi(2) + (y - 14.0).powi(2)).sqrt();
                    let score = min_f_any.min(2.5)*2.0 + min_f_tall.min(4.0) + min_b_npth.min(1.5)*2.0 - d_mcu*0.08;
                    cands.push((score, x, y, rot, min_f_any, min_f_tall, min_b_npth));
                }
                y += 0.5;
            }
            x += 0.5;
        }
    }
    cands.sort_by(|a,b| b.0.partial_cmp(&a.0).unwrap());
    // Deduplicate within 3mm
    let mut shown: Vec<(f64,f64)> = Vec::new();
    for (sc, x, y, rot, mf, mt, mb) in cands {
        if shown.iter().any(|&(sx,sy)| (sx-x).hypot(sy-y) < 3.5) { continue; }
        shown.push((x,y));
        println!("  ({:5.1}, {:5.1}, rot={:3.0}°) | min_F={:+.2}  min_Tall={:+.2}  min_B_npth={:+.2}  score={:.2}", x, y, rot, mf, mt, mb, sc);
        if shown.len() >= 15 { break; }
    }

    // Also check clean spots for U13, C500, C2 on B.Cu!
    println!("\n=== CLEAN B.Cu NUDGE SPOTS FOR U13, C500, C2 ===");
    for target in ["U13", "C500", "C2"] {
        let fp = fps.iter().find(|f| f.refdes == target).unwrap();
        let hw = (fp.pads.max_x - fp.pads.min_x)*0.5;
        let hh = (fp.pads.max_y - fp.pads.min_y)*0.5;
        let mut best: Vec<(f64, f64, f64, f64, f64)> = Vec::new();
        for dx_i in -16..=16 {
            for dy_i in -16..=16 {
                let nx = fp.x + dx_i as f64 * 0.25;
                let ny = fp.y + dy_i as f64 * 0.25;
                let nbb = BBox { min_x: nx - hw, max_x: nx + hw, min_y: ny - hh, max_y: ny + hh };
                if nbb.min_x < 1.5 || nbb.max_x > 83.5 || nbb.min_y < 1.5 || nbb.max_y > 54.5 { continue; }
                let mut min_tht = 999.0_f64;
                let mut min_b = 999.0_f64;
                for o in &fps {
                    if o.refdes == target { continue; }
                    let shift_y = if o.refdes == "J13" || o.refdes == "J14" { 3.0 } else { 0.0 };
                    for tp in &o.tht_pads {
                        min_tht = min_tht.min(nbb.dist(&tp.shift(0.0, shift_y)));
                    }
                    if o.side == 'B' {
                        let ob = if o.pads.valid() { &o.pads } else { &o.fab };
                        min_b = min_b.min(nbb.dist(ob));
                    }
                }
                if min_tht >= 0.8 if min_tht >= 1.0 && min_b >= 0.45if min_tht >= 1.0 && min_b >= 0.45 min_b >= 0.25 {
                    let mv = (nx - fp.x).hypot(ny - fp.y);
                    best.push((mv, nx, ny, min_tht, min_b));
                }
            }
        }
        best.sort_by(|a,b| a.0.partial_cmp(&b.0).unwrap());
        println!("  {} (was {:.2},{:.2}):", target, fp.x, fp.y);
        for (mv, nx, ny, mt, mb) in best.iter().take(5) {
            println!("    -> ({:5.2}, {:5.2}) [move {:.2}mm] | min_THT={:+.2}  min_B={:+.2}", nx, ny, mv, mt, mb);
        }
    }
}
