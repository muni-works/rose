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
struct Fp { r: String, side: char, x: f64, y: f64, fab: BB, crtyd: BB, pads: BB, thts: Vec<BB>, has_pads: bool }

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
        let mut r = String::new();
        let (mut fab, mut crtyd, mut pads) = (BB::empty(), BB::empty(), BB::empty());
        let mut thts = vec![];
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
        if ["J11","J12","J13","J14"].contains(&r.as_str()) {
            crtyd = BB { x0: fab.x0 - 0.25, x1: fab.x1 + 0.25, y0: fab.y0 - 0.25, y1: fab.y1 + 0.25 };
        }
        let has_pads = pads.valid();
        fps.push(Fp { r, side, x, y, fab, crtyd, pads, thts, has_pads });
    }

    let idx = |fps: &[Fp], name: &str| fps.iter().position(|f| f.r == name).unwrap();
    let do_shift = |fps: &mut Vec<Fp>, name: &str, dx: f64, dy: f64| {
        let i = idx(fps, name);
        fps[i].x += dx; fps[i].y += dy;
        fps[i].fab = fps[i].fab.shift(dx, dy);
        fps[i].crtyd = fps[i].crtyd.shift(dx, dy);
        fps[i].pads = fps[i].pads.shift(dx, dy);
        for t in &mut fps[i].thts { *t = t.shift(dx, dy); }
    };

    let mut orig: HashMap<String, (f64, f64)> = HashMap::new();
    for f in &fps { orig.insert(f.r.clone(), (f.x, f.y)); }

    // Locked connector shifts:
    do_shift(&mut fps, "J13", 0.0, 3.0);
    do_shift(&mut fps, "J14", 0.0, 3.0);
    do_shift(&mut fps, "J6", 0.0, -2.75); // -> (71.50, 2.75)
    for c in ["C25","C69","C70","C87"] { do_shift(&mut fps, c, 0.0, 3.0); }

    // Park temporary blockers out of the way so big parts (U13, C500, Q35, C702) pick their cleanest spots first!
    let mut parked: Vec<(&str, f64, f64)> = vec![
        ("R506", 1.0, 1.0), ("R37", 1.0, 1.0), ("R504", 0.9, 0.9),
        ("Q33", 0.9, 0.9), ("C500", 1.0, 1.0), ("C2", 1.0, 1.0),
        ("C404", 1.0, 1.0), ("R86", 1.0, 1.0), ("C504", 1.0, 1.0),
        ("Q35", 1.0, 1.0), ("R82", 1.0, 1.0), ("R80", 1.0, 1.0),
        ("R63", 1.0, 1.0), ("C42", 1.0, 1.0), ("C29", 1.0, 1.0),
        ("Q34", 0.9, 0.9), ("D25", 0.9, 0.9), ("C702", 0.9, 0.9),
        ("C46", 0.9, 0.9), ("C48", 0.9, 0.9), ("CY5A", 0.9, 0.9),
        ("R35", 0.9, 0.9), ("R505", 0.9, 0.9), ("R601", 0.9, 0.9),
        ("R40", 0.9, 0.9), ("C83", 0.9, 0.9), ("R500", 0.9, 0.9),
        ("R501", 0.9, 0.9), ("R3", 0.9, 0.9),
    ];
    // Add U13 at the VERY FRONT (biggest IC!), and park all of them far away during sequential placement!
    parked.insert(0, ("U13", 1.0, 1.0));
    let mut solve_order = parked;
    // Move all parts in solve_order to (-500, -500) temporarily so they don't mutually deadlock!
    for &(name, _, _) in &solve_order {
        let i = idx(&fps, name);
        let (dx, dy) = (-500.0 - fps[i].x, -500.0 - fps[i].y);
        do_shift(&mut fps, name, dx, dy);
    }

    println!("=== SOLVING EXACT COLLISION-FREE PLACEMENTS ===");
    for &(name, req_tht, req_conn) in &solve_order {
        let i = idx(&fps, name);
        let (ox, oy) = orig[name];
        // Restore to orig temporarily to compute relative boxes
        let (rdx, rdy) = (ox - fps[i].x, oy - fps[i].y);
        do_shift(&mut fps, name, rdx, rdy);
        let me = fps[i].clone();

        let mut best: Option<(f64, f64, f64)> = None;
        let max_r = 9.0_f64;
        let steps = (max_r / 0.25) as i32;
        for dxi in -steps..=steps {
            for dyi in -steps..=steps {
                let dx = dxi as f64 * 0.25;
                let dy = dyi as f64 * 0.25;
                let nx = me.x + dx; let ny = me.y + dy;
                let npads = me.pads.shift(dx, dy);
                let ncrtyd = if me.crtyd.valid() { me.crtyd.shift(dx, dy) } else { npads.clone() };
                let nfab = if me.fab.valid() { me.fab.shift(dx, dy) } else { npads.clone() };
                if npads.x0 < 1.2 || npads.x1 > 83.8 || npads.y0 < 1.2 || npads.y1 > 54.8 { continue; }

                let mut ok = true;
                for &(hx, hy) in &[(3.5_f64,3.5_f64),(81.5,3.5),(3.5,52.5),(81.5,52.5)] {
                    let cx = hx.clamp(nfab.x0, nfab.x1); let cy = hy.clamp(nfab.y0, nfab.y1);
                    if (hx - cx).hypot(hy - cy) < 3.05 { ok = false; break; }
                }
                if !ok { continue; }

                for (j, o) in fps.iter().enumerate() {
                    if j == i || !o.has_pads || o.x < -100.0 { continue; }
                    let is_conn = o.r.starts_with('J') || o.r.starts_with('H');
                    if o.side == me.side {
                        let oc = if o.crtyd.valid() { &o.crtyd } else { &o.pads };
                        if ncrtyd.dist(oc) < 0.02 || npads.dist(&o.pads) < 0.35 { ok = false; break; }
                        if is_conn {
                            let ob = if o.fab.valid() { &o.fab } else { &o.pads };
                            if nfab.dist(ob) < req_conn || npads.dist(ob) < req_conn { ok = false; break; }
                        }
                    } else if !o.thts.is_empty() {
                        for tp in &o.thts {
                            if npads.dist(tp) < req_tht { ok = false; break; }
                        }
                        if !ok { break; }
                    }
                }
                if !ok { continue; }
                let mv = (nx - ox).hypot(ny - oy);
                if best.is_none() || mv < best.unwrap().0 {
                    best = Some((mv, dx, dy));
                }
            }
        }
        if let Some((mv, dx, dy)) = best {
            do_shift(&mut fps, name, dx, dy);
            println!("  (\"{}\", {:.2}, {:.2}), // was ({:.2}, {:.2}) [{} d={:.2}mm]",
                name, fps[i].x, fps[i].y, ox, oy, fps[i].side, mv);
        } else {
            println!("  FAILED: {} [{}]!", name, fps[i].side);
        }
    }

    println!("\n=== POST-FIX CONNECTOR CLEARANCE CHECK ===");
    let mut bad = 0;
    for f in &fps {
        if !f.has_pads || !(f.r.starts_with('J') || f.r.starts_with('H')) { continue; }
        let fb = if f.fab.valid() { &f.fab } else { &f.pads };
        for o in &fps {
            if !o.has_pads || o.r == f.r { continue; }
            if o.side == f.side {
                let ob = if o.fab.valid() { &o.fab } else { &o.pads };
                let d = fb.dist(ob).min(fb.dist(&o.pads));
                let dc = if f.crtyd.valid() && o.crtyd.valid() { f.crtyd.dist(&o.crtyd) } else { 999.0 };
                if d < 0.85 || dc < 0.0 {
                    println!("  WARN SAME {:4} vs {:6} | body/pad={:+.2} crtyd={:+.2}", f.r, o.r, d, dc);
                    bad += 1;
                }
            } else if !f.thts.is_empty() {
                let mut d = 999.0_f64;
                for tp in &f.thts { d = d.min(tp.dist(&o.pads)); }
                if d < 0.50 {
                    println!("  WARN THT  {:4} vs {:6} [{}] | tht-pad={:+.2}", f.r, o.r, o.side, d);
                    bad += 1;
                }
            }
        }
    }
    println!("Total remaining warnings: {}", bad);
}
