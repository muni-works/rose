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
#[derive(Clone)] struct BB { x0: f64, y0: f64, x1: f64, y1: f64 }
impl BB {
    fn empty() -> Self { Self { x0: 1e9, y0: 1e9, x1: -1e9, y1: -1e9 } }
    fn valid(&self) -> bool { self.x0 <= self.x1 && self.y0 <= self.y1 }
    fn pt(&mut self, x: f64, y: f64) { self.x0 = self.x0.min(x); self.x1 = self.x1.max(x); self.y0 = self.y0.min(y); self.y1 = self.y1.max(y); }
    fn dist(&self, o: &BB) -> f64 {
        let dx = (self.x0 - o.x1).max(o.x0 - self.x1);
        let dy = (self.y0 - o.y1).max(o.y0 - self.y1);
        if dx <= 0.0 && dy <= 0.0 { dx.max(dy) } else if dx > 0.0 && dy > 0.0 { dx.hypot(dy) } else { dx.max(dy) }
    }
}
fn main() {
    let s = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap();
    let root = parse_sexpr(&s);
    let board = match &root[0] { SExpr::List(l) => l, _ => panic!() };
    let mut fps = vec![];
    for item in board {
        let l = match item { SExpr::List(v) => v, _ => continue };
        if l.first().and_then(atom) != Some("footprint") { continue; }
        let side = if child(l, "layer").and_then(|v| atom(&v[1])) == Some("B.Cu") { 'B' } else { 'F' };
        let at = child(l, "at").unwrap();
        let (x, y) = (fnum(&at[1]).unwrap(), fnum(&at[2]).unwrap());
        let rot = at.get(3).and_then(fnum).unwrap_or(0.0);
        let mut r = String::new(); let (mut fab, mut crtyd, mut pads) = (BB::empty(), BB::empty(), BB::empty());
        for ch in l {
            let cl = match ch { SExpr::List(v) => v, _ => continue };
            let t = cl.first().and_then(atom).unwrap_or("");
            if t == "property" && cl.get(1).and_then(atom) == Some("Reference") { r = cl.get(2).and_then(atom).unwrap_or("").to_string(); }
            else if t == "fp_rect" || t == "fp_line" {
                let lay = child(cl, "layer").and_then(|v| atom(&v[1])).unwrap_or("");
                if !lay.ends_with(".Fab") && !lay.ends_with(".CrtYd") { continue; }
                if let (Some(a), Some(b)) = (child(cl, "start"), child(cl, "end")) {
                    let (x1,y1,x2,y2) = (fnum(&a[1]).unwrap(),fnum(&a[2]).unwrap(),fnum(&b[1]).unwrap(),fnum(&b[2]).unwrap());
                    for (px,py) in [(x1,y1),(x2,y1),(x2,y2),(x1,y2)] {
                        let (wx,wy) = xf(x,y,rot,px,py);
                        if lay.ends_with(".Fab") { fab.pt(wx,wy); }
                        if lay.ends_with(".CrtYd") { crtyd.pt(wx,wy); }
                    }
                }
            } else if t == "pad" {
                let pat = child(cl, "at").unwrap(); let (px,py) = (fnum(&pat[1]).unwrap(), fnum(&pat[2]).unwrap());
                let pr = pat.get(3).and_then(fnum).unwrap_or(0.0);
                let sz = child(cl, "size").unwrap(); let (w,h) = (fnum(&sz[1]).unwrap(), fnum(&sz[2]).unwrap());
                let (wx,wy) = xf(x,y,rot,px,py);
                let (ew,eh) = if (pr.abs() % 180.0 - 90.0).abs() < 1.0 { (h*0.5,w*0.5) } else { (w*0.5,h*0.5) };
                pads.pt(wx-ew,wy-eh); pads.pt(wx+ew,wy+eh);
            }
        }
        if pads.valid() {
            if ["J13","J14","C25","C69","C70","C87"].contains(&r.as_str()) {
                fab.y0 += 3.0; fab.y1 += 3.0; pads.y0 += 3.0; pads.y1 += 3.0; crtyd.y0 += 3.0; crtyd.y1 += 3.0;
            }
            if ["J11","J12","J13","J14"].contains(&r.as_str()) {
                crtyd = BB { x0: fab.x0 - 0.25, x1: fab.x1 + 0.25, y0: fab.y0 - 0.25, y1: fab.y1 + 0.25 };
            }
            fps.push((r, side, fab, crtyd, pads));
        }
    }
    let mut best = vec![];
    for rot in [0.0_f64, 90.0] {
        let (hx, hy) = if rot == 0.0 { (1.48, 0.73) } else { (0.73, 1.48) };
        let mut x = 58.0;
        while x <= 83.0 {
            let mut y = 14.0;
            while y <= 46.0 {
                let nb = BB { x0: x-hx, x1: x+hx, y0: y-hy, y1: y+hy };
                let mut ok = true;
                for (r, side, fab, crtyd, pads) in &fps {
                    if *side != 'F' || r == "C504" { continue; }
                    let oc = if crtyd.valid() { crtyd } else { pads };
                    if nb.dist(oc) < 0.05 || nb.dist(pads) < 0.35 { ok = false; break; }
                    if r.starts_with('J') && nb.dist(fab) < 0.85 { ok = false; break; }
                }
                if ok { best.push(((x-70.0).hypot(y-26.0), x, y, rot)); }
                y += 0.25;
            }
            x += 0.25;
        }
    }
    best.sort_by(|a,b| a.0.partial_cmp(&b.0).unwrap());
    for (d, x, y, rot) in best.iter().take(8) {
        println!("C504 spot: ({:.2}, {:.2}, rot={:.0}°) d_to_P3={:.2}", x, y, rot, d);
    }
}
