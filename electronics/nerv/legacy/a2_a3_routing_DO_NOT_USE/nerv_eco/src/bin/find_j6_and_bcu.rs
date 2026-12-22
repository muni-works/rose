use std::fs;
#[derive(Clone, Debug)] enum SExpr { Atom(String), List(Vec<SExpr>) }
fn parse_sexpr(s: &str) -> Vec<SExpr> {
    let mut st: Vec<Vec<SExpr>> = vec![vec![]]; let b = s.as_bytes(); let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() { i += 1; continue; }
        if c == b'(' { st.push(vec![]); i += 1; continue; }
        if c == b')' { let l = st.pop().unwrap(); st.last_mut().unwrap().push(SExpr::List(l)); i += 1; continue; }
        if c == b'"' {
            i += 1; let mut o = String::new();
            while i < b.len() && b[i] != b'"' { if b[i] == b'\\' && i+1 < b.len() { i += 1; } o.push(b[i] as char); i += 1; }
            i += 1; st.last_mut().unwrap().push(SExpr::Atom(o)); continue;
        }
        let s0 = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'(' && b[i] != b')' { i += 1; }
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
struct Fp { r: String, n: String, side: char, x: f64, y: f64, rot: f64, fab: BB, pads: BB, thts: Vec<BB>, tall: bool }
fn main() {
    let s = fs::read_to_string("electronics/nerv/place/nerv_card_fin.kicad_pcb").unwrap();
    let root = parse_sexpr(&s);
    let board = match &root[0] { SExpr::List(l) => l, _ => panic!() };
    let mut fps = Vec::new();
    for item in board {
        let l = match item { SExpr::List(v) => v, _ => continue };
        if l.first().and_then(atom) != Some("footprint") { continue; }
        let n = atom(&l[1]).unwrap_or("").to_string();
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
        let tall = r.starts_with('J') || r == "F1" || r == "C1";
        fps.push(Fp { r, n, side, x, y, rot, fab, pads, thts, tall });
    }

    println!("=== F.Cu PARTS IN NORTH BAND x=38..85, y=0..15 ===");
    for f in &fps {
        if f.side == 'F' && f.x >= 38.0 && f.y <= 15.0 {
            let b = if f.fab.valid() { &f.fab } else { &f.pads };
            println!("  {:6} ({:24}) at ({:5.2},{:5.2},{:3.0}°) box=[{:.2}..{:.2}]x[{:.2}..{:.2}]",
                f.r, f.n.split(':').last().unwrap_or("").chars().take(24).collect::<String>(), f.x, f.y, f.rot, b.x0, b.x1, b.y0, b.y1);
        }
    }

    println!("\n=== TOP 15 J6 SPOTS (any side F.Cu, checking tall>=1.8mm, F_any>=0.5mm, B_npth>=0.3mm) ===");
    let npth_local = [(-2.54_f64, 0.0_f64), (2.54, -1.016), (2.54, 1.016)];
    let mut cands = vec![];
    for rot in [0.0_f64, 90.0, 180.0, 270.0] {
        let mut x = 6.0;
        while x <= 80.0 {
            let mut y = 2.5;
            while y <= 53.0 {
                let mut jb = BB::empty();
                for (lx,ly) in [(-3.04,-1.52),(3.04,-1.52),(3.04,1.52),(-3.04,1.52)] { let (wx,wy) = xf(x,y,rot,lx,ly); jb.pt(wx,wy); }
                if jb.x0 < 1.5 || jb.x1 > 83.5 || jb.y0 < 1.2 || jb.y1 > 54.8 { y += 0.5; continue; }
                let nhs: Vec<BB> = npth_local.iter().map(|&(lx,ly)| { let (wx,wy) = xf(x,y,rot,lx,ly); BB { x0: wx-0.5, x1: wx+0.5, y0: wy-0.5, y1: wy+0.5 } }).collect();
                let (mut mf, mut mt, mut mb) = (999.0_f64, 999.0_f64, 999.0_f64);
                for o in &fps {
                    if o.r == "J6" { continue; }
                    let mut ob = if o.fab.valid() { o.fab.clone() } else { o.pads.clone() };
                    let mut op = if o.pads.valid() { o.pads.clone() } else { ob.clone() };
                    if o.r == "J13" || o.r == "J14" { ob.y0 += 3.0; ob.y1 += 3.0; op.y0 += 3.0; op.y1 += 3.0; }
                    if o.side == 'F' || !o.thts.is_empty() {
                        let d = jb.dist(&ob).min(jb.dist(&op));
                        mf = mf.min(d);
                        if o.tall { mt = mt.min(d); }
                    }
                    if o.side == 'B' {
                        for nh in &nhs { mb = mb.min(nh.dist(&op)); }
                    }
                }
                if mf >= 0.4 && mt >= 1.8 && mb >= 0.3 {
                    let sc = mf.min(2.5)*2.0 + mt.min(4.0) + mb.min(1.5)*2.0;
                    cands.push((sc, x, y, rot, mf, mt, mb));
                }
                y += 0.5;
            }
            x += 0.5;
        }
    }
    cands.sort_by(|a,b| b.0.partial_cmp(&a.0).unwrap());
    let mut shown: Vec<(f64,f64)> = vec![];
    for (sc,x,y,rot,mf,mt,mb) in cands {
        if shown.iter().any(|&(sx,sy)| (sx-x).hypot(sy-y) < 3.5) { continue; }
        shown.push((x,y));
        println!("  ({:5.1},{:5.1}, rot={:3.0}°) | min_F={:+.2}  min_Tall={:+.2}  min_B_npth={:+.2}  sc={:.2}", x, y, rot, mf, mt, mb, sc);
        if shown.len() >= 15 { break; }
    }

    println!("\n=== C2 (0603, rot=0 or 90) & U13 (VSSOP-19) NUDGE CANDIDATES ===");
    for (target, rots) in [("C2", vec![0.0_f64, 90.0]), ("U13", vec![180.0]), ("C500", vec![270.0, 0.0])] {
        let fp = fps.iter().find(|f| f.r == target).unwrap();
        let w0 = fp.pads.x1 - fp.pads.x0; let h0 = fp.pads.y1 - fp.pads.y0;
        let mut best = vec![];
        for rot in rots {
            let (hw, hh) = if (rot - fp.rot).abs() % 180.0 > 45.0 { (h0*0.5, w0*0.5) } else { (w0*0.5, h0*0.5) };
            for dx in -20..=20 {
                for dy in -20..=20 {
                    let nx = fp.x + dx as f64 * 0.25; let ny = fp.y + dy as f64 * 0.25;
                    let nb = BB { x0: nx-hw, x1: nx+hw, y0: ny-hh, y1: ny+hh };
                    if nb.x0 < 1.5 || nb.x1 > 83.5 || nb.y0 < 1.2 || nb.y1 > 54.8 { continue; }
                    let (mut mt, mut mb) = (999.0_f64, 999.0_f64);
                    for o in &fps {
                        if o.r == target || o.r == "J6" { continue; }
                        let sy = if o.r == "J13" || o.r == "J14" { 3.0 } else { 0.0 };
                        for tp in &o.thts {
                            let mut t2 = tp.clone(); t2.y0 += sy; t2.y1 += sy;
                            mt = mt.min(nb.dist(&t2));
                        }
                        if o.side == 'B' {
                            let ob = if o.pads.valid() { &o.pads } else { &o.fab };
                            mb = mb.min(nb.dist(ob));
                        }
                    }
                    if mt >= 0.9 && mb >= 0.35 {
                        best.push(((nx-fp.x).hypot(ny-fp.y), nx, ny, rot, mt, mb));
                    }
                }
            }
        }
        best.sort_by(|a,b| a.0.partial_cmp(&b.0).unwrap());
        println!("  {} (was {:.2},{:.2},{:.0}°):", target, fp.x, fp.y, fp.rot);
        for (mv,nx,ny,rot,mt,mb) in best.iter().take(5) {
            println!("    -> ({:5.2},{:5.2}, rot={:3.0}°) [mv {:.2}mm] | min_THT={:+.2}  min_B={:+.2}", nx, ny, rot, mv, mt, mb);
        }
    }
}
