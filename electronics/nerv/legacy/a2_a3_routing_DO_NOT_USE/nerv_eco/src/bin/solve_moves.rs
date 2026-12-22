use std::collections::HashMap;
use std::fs;

#[derive(Clone)] enum SExpr { Atom(String), List(Vec<SExpr>) }
fn parse_sexpr(s: &str) -> Vec<SExpr> {
    let mut st: Vec<Vec<SExpr>> = vec![vec![]]; let b = s.as_bytes(); let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() { i += 1; continue; }
        if c == b'(' { st.push(vec![]); i += 1; continue; }
        if c == b')' { let l = st.pop().unwrap(); st.last_mut().unwrap().push(SExpr::List(l)); i += 1; continue; }
        if c == b'"' { i += 1; let mut o = String::new(); while i < b.len() && b[i] != b'"' { if b[i] == b'\\' && i+1 < b.len() { i += 1; } o.push(b[i] as char); i += 1; } i += 1; st.last_mut().unwrap().push(SExpr::Atom(o)); continue; }
        let s0 = i; while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'(' && b[i] != b')' { i += 1; }
        st.last_mut().unwrap().push(SExpr::Atom(s[s0..i].to_string()));
    }
    st.pop().unwrap()
}
fn atom(e: &SExpr) -> Option<&str> { if let SExpr::Atom(a) = e { Some(a) } else { None } }
fn fnum(e: &SExpr) -> Option<f64> { atom(e)?.parse().ok() }
fn child<'a>(v: &'a [SExpr], n: &str) -> Option<&'a [SExpr]> {
    v.iter().find_map(|c| if let SExpr::List(l) = c { if l.first().and_then(atom) == Some(n) { Some(l.as_slice()) } else { None } } else { None })
}
fn xf(fx: f64, fy: f64, r: f64, lx: f64, ly: f64) -> (f64, f64) {
    let t = r.to_radians(); let (c, s) = (t.cos(), t.sin()); (fx + lx*c + ly*s, fy - lx*s + ly*c)
}

#[derive(Clone, Debug)] struct BB { x0: f64, y0: f64, x1: f64, y1: f64 }
impl BB {
    fn empty() -> Self { Self { x0: 1e9, y0: 1e9, x1: -1e9, y1: -1e9 } }
    fn valid(&self) -> bool { self.x0 <= self.x1 && self.y0 <= self.y1 }
    fn pt(&mut self, x: f64, y: f64) { self.x0 = self.x0.min(x); self.x1 = self.x1.max(x); self.y0 = self.y0.min(y); self.y1 = self.y1.max(y); }
    fn dist(&self, o: &BB) -> f64 {
        let dx = (self.x0 - o.x1).max(o.x0 - self.x1);
        let dy = (self.y0 - o.y1).max(o.y0 - self.y1);
        if dx <= 0.0 && dy <= 0.0 { dx.max(dy) } else if dx > 0.0 && dy > 0.0 { dx.hypot(dy) } else { dx.max(dy) }
    }
    fn shift(&self, dx: f64, dy: f64) -> Self { Self { x0: self.x0+dx, y0: self.y0+dy, x1: self.x1+dx, y1: self.y1+dy } }
}

#[derive(Clone)]
struct Fp { r: String, side: char, x: f64, y: f64, rot: f64, fab: BB, pads: BB, thts: Vec<BB>, has_pads: bool }

fn main() {
    let s = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap();
    let root = parse_sexpr(&s);
    let board = match &root[0] { SExpr::List(l) => l, _ => panic!() };
    let mut fps: Vec<Fp> = vec![];
    for item in board {
        let l = match item { SExpr::List(v) => v, _ => continue };
        if l.first().and_then(atom) != Some("footprint") { continue; }
        let side = if child(l, "layer").and_then(|v| atom(&v[1])) == Some("B.Cu") { 'B' } else { 'F' };
        let at = child(l, "at").unwrap();
        let (x, y) = (fnum(&at[1]).unwrap(), fnum(&at[2]).unwrap());
        let rot = at.get(3).and_then(fnum).unwrap_or(0.0);
        let mut r = String::new(); let (mut fab, mut pads) = (BB::empty(), BB::empty()); let mut thts = vec![];
        for ch in l {
            let cl = match ch { SExpr::List(v) => v, _ => continue };
            let t = cl.first().and_then(atom).unwrap_or("");
            if t == "property" && cl.get(1).and_then(atom) == Some("Reference") { r = cl.get(2).and_then(atom).unwrap_or("").to_string(); }
            else if t == "fp_rect" || t == "fp_line" {
                let lay = child(cl, "layer").and_then(|v| atom(&v[1])).unwrap_or("");
                if !lay.ends_with(".Fab") { continue; }
                if let (Some(a), Some(b)) = (child(cl, "start"), child(cl, "end")) {
                    let (x1,y1,x2,y2) = (fnum(&a[1]).unwrap(),fnum(&a[2]).unwrap(),fnum(&b[1]).unwrap(),fnum(&b[2]).unwrap());
                    for (px,py) in [(x1,y1),(x2,y1),(x2,y2),(x1,y2)] { let (wx,wy) = xf(x,y,rot,px,py); fab.pt(wx,wy); }
                }
            } else if t == "pad" {
                let pt = cl.get(2).and_then(atom).unwrap_or("");
                let pat = child(cl, "at").unwrap(); let (px,py) = (fnum(&pat[1]).unwrap(), fnum(&pat[2]).unwrap());
                let pr = pat.get(3).and_then(fnum).unwrap_or(0.0);
                let sz = child(cl, "size").unwrap(); let (w,h) = (fnum(&sz[1]).unwrap(), fnum(&sz[2]).unwrap());
                let (wx,wy) = xf(x,y,rot,px,py);
                let (ew,eh) = if (pr.abs() % 180.0 - 90.0).abs() < 1.0 { (h*0.5,w*0.5) } else { (w*0.5,h*0.5) };
                let mut bb = BB::empty(); bb.pt(wx-ew,wy-eh); bb.pt(wx+ew,wy+eh);
                pads.pt(wx-ew,wy-eh); pads.pt(wx+ew,wy+eh);
                if pt == "thru_hole" || pt == "np_thru_hole" { thts.push(bb); }
            }
        }
        let has_pads = pads.valid();
        fps.push(Fp { r, side, x, y, rot, fab, pads, thts, has_pads });
    }

    // Apply primary connector moves:
    // J13 -> +3.00 Y (26.25), J14 -> +3.00 Y (44.25), J6 -> (71.50, 2.75)
    let mut shifts: HashMap<String, (f64, f64)> = HashMap::new();
    shifts.insert("J13".into(), (0.0, 3.0));
    shifts.insert("J14".into(), (0.0, 3.0));
    shifts.insert("J6".into(), (0.0, -2.75)); // 71.50, 2.75 -> bottom edge 4.26, 3.47mm clear of J7 wall (7.73)!
    // Channel caps move +3.00 Y with J13/J14:
    for c in ["C25","C69","C70","C87"] { shifts.insert(c.into(), (0.0, 3.0)); }

    let apply_shift = |fps: &[Fp], sh: &HashMap<String, (f64, f64)>| -> Vec<Fp> {
        fps.iter().map(|f| {
            let mut g = f.clone();
            if let Some(&(dx, dy)) = sh.get(&f.r) {
                g.x += dx; g.y += dy;
                g.fab = g.fab.shift(dx, dy);
                g.pads = g.pads.shift(dx, dy);
                g.thts = g.thts.iter().map(|b| b.shift(dx, dy)).collect();
            }
            g
        }).collect()
    };

    // Inspect EVERY conflict after primary connector moves!
    let moved = apply_shift(&fps, &shifts);
    println!("=== CONFLICTS AFTER PRIMARY MOVES (J13/J14 +3.0Y, J6 -> 71.50,2.75) ===");
    for f in &moved {
        if !f.has_pads { continue; }
        let is_conn = f.r.starts_with('J') || f.r.starts_with('H');
        if !is_conn { continue; }
        let fb = if f.fab.valid() { &f.fab } else { &f.pads };
        for o in &moved {
            if !o.has_pads || o.r == f.r { continue; }
            if o.side == f.side {
                let ob = if o.fab.valid() { &o.fab } else { &o.pads };
                let d = fb.dist(ob).min(fb.dist(&o.pads));
                if d < 0.95 {
                    println!("  SAME {:4} vs {:6} ({:5.2},{:5.2}) | dist = {:+.2} mm", f.r, o.r, o.x, o.y, d);
                }
            } else if !f.thts.is_empty() {
                let mut d = 999.0_f64;
                for tp in &f.thts { d = d.min(tp.dist(&o.pads)); }
                if d < 0.85 {
                    println!("  THT  {:4} vs {:6} [{}] ({:5.2},{:5.2}) | tht-pad = {:+.2} mm", f.r, o.r, o.side, o.x, o.y, d);
                }
            }
        }
    }
    // Also check C25/C69/C70/C87 against other F.Cu parts!
    for c in ["C25","C69","C70","C87"] {
        let cf = moved.iter().find(|f| f.r == c).unwrap();
        for o in &moved {
            if !o.has_pads || o.side != 'F' || o.r == c || ["J13","J14","C25","C69","C70","C87"].contains(&o.r.as_str()) { continue; }
            let d = cf.pads.dist(&o.pads);
            if d < 0.6 {
                println!("  CAP  {:4} vs {:6} ({:5.2},{:5.2}) | pad-pad = {:+.2} mm", c, o.r, o.x, o.y, d);
            }
        }
    }
}
