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
        let mut r = String::new(); let (mut fab, mut pads) = (BB::empty(), BB::empty());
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
                let pat = child(cl, "at").unwrap(); let (px,py) = (fnum(&pat[1]).unwrap(), fnum(&pat[2]).unwrap());
                let pr = pat.get(3).and_then(fnum).unwrap_or(0.0);
                let sz = child(cl, "size").unwrap(); let (w,h) = (fnum(&sz[1]).unwrap(), fnum(&sz[2]).unwrap());
                let (wx,wy) = xf(x,y,rot,px,py);
                let (ew,eh) = if (pr.abs() % 180.0 - 90.0).abs() < 1.0 { (h*0.5,w*0.5) } else { (w*0.5,h*0.5) };
                pads.pt(wx-ew,wy-eh); pads.pt(wx+ew,wy+eh);
            }
        }
        if pads.valid() { fps.push((r, side, fab, pads)); }
    }
    // Check ALL F.Cu grid points (x=5..80, y=2..54) and find the top 15 with LARGEST min_F (ignoring B.Cu first!)
    let mut best = vec![];
    for rot in [0.0_f64, 90.0] {
        let mut x = 6.0;
        while x <= 80.0 {
            let mut y = 2.5;
            while y <= 53.0 {
                let mut jb = BB::empty();
                for (lx,ly) in [(-3.04,-1.52),(3.04,-1.52),(3.04,1.52),(-3.04,1.52)] { let (wx,wy) = xf(x,y,rot,lx,ly); jb.pt(wx,wy); }
                if jb.x0 < 1.5 || jb.x1 > 83.5 || jb.y0 < 1.2 || jb.y1 > 54.8 { y += 1.0; continue; }
                let (mut mf, mut bf) = (999.0_f64, String::new());
                for (r, side, fab, pads) in &fps {
                    if r == "J6" || *side != 'F' { continue; }
                    let mut ob = if fab.valid() { fab.clone() } else { pads.clone() };
                    let mut op = pads.clone();
                    if r == "J13" || r == "J14" { ob.y0 += 3.0; ob.y1 += 3.0; op.y0 += 3.0; op.y1 += 3.0; }
                    let d = jb.dist(&ob).min(jb.dist(&op));
                    if d < mf { mf = d; bf = r.clone(); }
                }
                if mf > 0.0 { best.push((mf, x, y, rot, bf)); }
                y += 1.0;
            }
            x += 1.0;
        }
    }
    best.sort_by(|a,b| b.0.partial_cmp(&a.0).unwrap());
    let mut shown: Vec<(f64,f64)> = vec![];
    for (mf,x,y,rot,bf) in best {
        if shown.iter().any(|&(sx,sy)| (sx-x).hypot(sy-y) < 3.5) { continue; }
        shown.push((x,y));
        println!("F.Cu open spot ({:5.1},{:5.1}, rot={:2.0}°) | min_F={:+.2} (nearest {})", x, y, rot, mf, bf);
        if shown.len() >= 15 { break; }
    }
}
