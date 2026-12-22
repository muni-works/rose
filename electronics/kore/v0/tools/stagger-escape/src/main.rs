//! Paper check: can one LPDDR5 channel escape with staggered single-dielectric
//! microvias and through vias only?
//!
//!   stagger-escape board.kicad_pcb [tries] [both|both-2layer|dram|soc] [out.loon]
//!
//! Per field (SoC, DRAM) and layer (F.Cu, In2.Cu) it lays a lattice whose lines
//! are never closer than one track plus one clearance, removes what copper
//! blocks, and finds node-disjoint paths from the balls to the side facing the
//! other chip. A net counts only if it leaves BOTH chips on the same layer.
//!   F.Cu net:   ball, then track.
//!   In5.Cu net: short F.Cu dog-bone, through via, then track.
//!   In2.Cu net: microvia F-In1 in the ball pad, In1 dog-bone, microvia In1-In2
//!               in the gap between four balls, then track.
//!   Power ball: through via in the gap between four balls, shared by neighbours.
//!   GND ball:   microvia F-In1 in the pad.
//! It does not check byte order between the chips, length match or impedance.
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

const W: f64 = 0.09;
const C: f64 = 0.09;
const EPS: f64 = 1e-6;
const MICRO: f64 = 0.125;
const THRU: f64 = 0.2;
const LINK: f64 = 0.15; // power dog-bone width

type P = (f64, f64);
fn quoted(s: &str) -> Vec<&str> { s.split('"').skip(1).step_by(2).collect() }
fn numbers(s: &str) -> Vec<f64> { s.split(|c| " ()[]\n\t".contains(c)).filter_map(|t| t.parse().ok()).collect() }

/// Copper: a segment (or point) with radius `r`, or a box with half size `h`.
#[derive(Clone)]
struct Shape { net: String, a: P, b: P, r: f64, h: P }
fn pt_seg(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dx * dx + dy * dy;
    let t = if l == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l).clamp(0.0, 1.0) };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}
fn seg_seg(a: P, b: P, c: P, d: P) -> f64 {
    let o = |p: P, q: P, r: P| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
    if o(a, b, c) * o(a, b, d) < 0.0 && o(c, d, a) * o(c, d, b) < 0.0 { return 0.0; }
    pt_seg(a, c, d).min(pt_seg(b, c, d)).min(pt_seg(c, a, b)).min(pt_seg(d, a, b))
}
impl Shape {
    fn disc(net: &str, a: P, r: f64) -> Self { Shape { net: net.into(), a, b: a, r, h: (0.0, 0.0) } }
    fn track(net: &str, a: P, b: P, w: f64) -> Self { Shape { net: net.into(), a, b, r: w / 2.0, h: (0.0, 0.0) } }
    /// Edge distance from a centre line to this copper.
    fn gap(&self, a: P, b: P) -> f64 {
        if self.h == (0.0, 0.0) { return seg_seg(a, b, self.a, self.b) - self.r; }
        let (x, y, h) = (self.a.0, self.a.1, self.h);
        let c = [(x - h.0, y - h.1), (x + h.0, y - h.1), (x + h.0, y + h.1), (x - h.0, y + h.1)];
        if (a.0 - x).abs() <= h.0 && (a.1 - y).abs() <= h.1 { return 0.0; }
        (0..4).map(|i| seg_seg(a, b, c[i], c[(i + 1) % 4])).fold(f64::MAX, f64::min)
    }
}

struct Pad { refdes: String, net: String, at: P, shape: Shape, front: bool, back: bool }
fn pads(board: &str) -> Vec<Pad> {
    let mut out = vec![];
    for f in board.split("\n\t(footprint ").skip(1) {
        let f = f.split("\n\t)").next().unwrap();
        let refdes = f.lines().find(|l| l.contains("(property \"Reference\"")).map(|l| quoted(l)[1]).unwrap_or("");
        let at = numbers(f.lines().find(|l| l.starts_with("\t\t(at ")).unwrap());
        let (s, c) = at.get(2).copied().unwrap_or(0.0).to_radians().sin_cos();
        for p in f.split("\n\t\t(pad ").skip(1) {
            let p = p.split("\n\t\t(").next().unwrap();
            let get = |k: &str| p.split(&format!("({k} ")).nth(1).map(|s| s.split(')').next().unwrap());
            let (a, size) = (numbers(get("at").unwrap()), numbers(get("size").unwrap()));
            let net = get("net").and_then(|n| quoted(n).last().copied()).unwrap_or("");
            let layers = get("layers").unwrap_or("");
            let xy = (at[0] + a[0] * c + a[1] * s, at[1] + a[1] * c - a[0] * s);
            let net = if net.is_empty() { format!("nc@{:.3},{:.3}", xy.0, xy.1) } else { net.to_string() };
            let shape = if p.lines().next().unwrap().contains(" circle") { Shape::disc(&net, xy, size[0] / 2.0) } else {
                let (s, c) = a.get(2).copied().unwrap_or(0.0).to_radians().sin_cos();
                let h = ((size[0] * c).abs() / 2.0 + (size[1] * s).abs() / 2.0, (size[0] * s).abs() / 2.0 + (size[1] * c).abs() / 2.0);
                Shape { net: net.clone(), a: xy, b: xy, r: 0.0, h }
            };
            let all = layers.contains("*.Cu");
            out.push(Pad { refdes: refdes.into(), net, at: xy, shape, front: all || layers.contains("F.Cu"), back: all || layers.contains("B.Cu") });
        }
    }
    out
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
}

/// Node-disjoint paths on a lattice. Vertex v splits into 2v (in) and 2v+1 (out).
#[derive(Clone)]
struct Flow { pts: Vec<P>, adj: Vec<Vec<usize>>, to: Vec<usize>, cap: Vec<u8>, exit: Vec<bool>, done: Vec<bool>, src: HashMap<String, usize> }
impl Flow {
    fn edge(&mut self, u: usize, v: usize) {
        self.adj[u].push(self.to.len()); self.to.push(v); self.cap.push(1);
        self.adj[v].push(self.to.len()); self.to.push(u); self.cap.push(0);
    }
    /// `sources`: net -> start point, which must be a lattice point.
    fn new(xs: &[f64], ys: &[f64], obst: &[Shape], sources: &BTreeMap<String, P>, exit: impl Fn(P) -> bool) -> Flow {
        let need = C + W / 2.0 - EPS;
        let mut grid: HashMap<(i32, i32), Vec<&Shape>> = HashMap::new();
        let cell = |v: f64| v.floor() as i32;
        for o in obst {
            let (hx, hy) = (o.h.0 + o.r + 0.6, o.h.1 + o.r + 0.6);
            for i in cell(o.a.0.min(o.b.0) - hx)..=cell(o.a.0.max(o.b.0) + hx) { for j in cell(o.a.1.min(o.b.1) - hy)..=cell(o.a.1.max(o.b.1) + hy) { grid.entry((i, j)).or_default().push(o); } }
        }
        // who blocks this centre line: None = free, Some(net) = only that net, Some("") = several
        let who = |a: P, b: P| {
            let mut w: Option<&str> = None;
            for o in grid.get(&(cell((a.0 + b.0) / 2.0), cell((a.1 + b.1) / 2.0))).into_iter().flatten() {
                if o.gap(a, b) >= need { continue; }
                match w { None => w = Some(&o.net), Some(n) if n == o.net => {}, _ => return Some("") }
            }
            w
        };
        let id = |i: usize, j: usize| i * ys.len() + j;
        let pts: Vec<P> = xs.iter().flat_map(|x| ys.iter().map(move |y| (*x, *y))).collect();
        let own: Vec<Option<&str>> = pts.iter().map(|p| who(*p, *p)).collect();
        let n = pts.len();
        let mut f = Flow { adj: vec![vec![]; 2 * n], to: vec![], cap: vec![], exit: pts.iter().map(|p| exit(*p)).collect(), done: vec![false; n], src: HashMap::new(), pts };
        for v in 0..n { if own[v] != Some("") { f.edge(2 * v, 2 * v + 1); } }
        for i in 0..xs.len() { for j in 0..ys.len() {
            for (a, b) in [(i + 1, j), (i, j + 1)] {
                if a >= xs.len() || b >= ys.len() { continue; }
                let (u, v) = (id(i, j), id(a, b));
                let e = who(f.pts[u], f.pts[v]);
                for (u, v) in [(u, v), (v, u)] {
                    let ok = match own[u] { Some("") => false, None => own[v].is_none() && e.is_none(), n => (own[v].is_none() || own[v] == n) && (e.is_none() || e == n) };
                    if ok { f.edge(2 * u + 1, 2 * v); }
                }
            }
        } }
        for (net, p) in sources {
            let v = f.pts.iter().position(|q| (q.0 - p.0).hypot(q.1 - p.1) < 2e-3).unwrap_or_else(|| panic!("{net} {p:?} off lattice"));
            f.src.insert(net.clone(), v);
        }
        f
    }
    /// Add one net; false (and unchanged) if it cannot get out.
    fn add(&mut self, net: &str) -> bool {
        let Some(&s) = self.src.get(net) else { return false };
        let mut prev = vec![usize::MAX; self.adj.len()];
        let (start, mut q) = (2 * s, VecDeque::from([2 * s]));
        prev[start] = usize::MAX - 1;
        while let Some(u) = q.pop_front() {
            if u % 2 == 1 && self.exit[u / 2] && !self.done[u / 2] {
                self.done[u / 2] = true;
                let mut v = u;
                while v != start { let e = prev[v]; self.cap[e] -= 1; self.cap[e ^ 1] += 1; v = self.to[e ^ 1]; }
                return true;
            }
            for &e in &self.adj[u] { let v = self.to[e]; if self.cap[e] > 0 && prev[v] == usize::MAX { prev[v] = e; q.push_back(v); } }
        }
        false
    }
    fn path(&self, net: &str) -> Vec<P> {
        let (mut v, mut out) = (self.src[net], vec![]);
        loop {
            out.push(self.pts[v]);
            let next = self.adj[2 * v + 1].iter().find(|e| *e % 2 == 0 && self.cap[**e] == 0);
            match next { Some(&e) => v = self.to[e] / 2, None => return out }
        }
    }
}

struct Field { name: &'static str, x: Vec<f64>, y: Vec<f64>, px: f64, balls: Vec<(P, String)>, front: Vec<Shape>, back: Vec<Shape>, out: f64, east: bool, yr: (f64, f64), xr: (f64, f64), street: bool }
impl Field {
    fn exits(&self, p: P) -> bool { if self.east { p.0 >= self.out } else { p.0 <= self.out } }
    /// Lines at `origin + k*pitch + offs`, inside the window.
    fn lines(o: f64, pitch: f64, offs: &[f64], r: (f64, f64)) -> Vec<f64> {
        let mut v: Vec<f64> = (-60..60).flat_map(|k| offs.iter().map(move |d| o + k as f64 * pitch + d)).filter(|v| *v >= r.0 && *v <= r.1).collect();
        v.sort_by(f64::total_cmp); v
    }
    fn tiles(&self, b: P, phase: usize) -> Vec<P> {
        let (a, c) = (self.px / 2.0, 0.325);
        let t = [(b.0 + a, b.1 - c), (b.0 + a, b.1 + c), (b.0 - a, b.1 - c), (b.0 - a, b.1 + c)];
        t.into_iter().filter(|t| !self.street || row(self, *t) % 2 == phase).collect()
    }
}
fn key(p: P) -> (i64, i64) { ((p.0 * 1000.0).round() as i64, (p.1 * 1000.0).round() as i64) }

#[derive(Clone, Default)]
struct Power { vias: Vec<(P, String)>, links: Vec<(P, P, String)>, unserved: Vec<(P, String)> }
/// Through vias so each power ball touches one. `cost` is a price per gap row,
/// so the search can line vias up and keep other rows clear for signals.
/// A via that would hit another net's bottom pad is allowed at a price: that cap has to move.
fn power(f: &Field, cost: &[f64], phase: usize, kept: &BTreeSet<(i64, i64)>, deep: &BTreeSet<(i64, i64)>) -> Power {
    let mut open: BTreeSet<usize> = (0..f.balls.len()).filter(|i| f.balls[*i].1.starts_with('V')).collect();
    let (mut out, mut used) = (Power::default(), BTreeSet::new());
    let mut cand: BTreeMap<((i64, i64), &str), (P, f64, Vec<usize>)> = BTreeMap::new();
    for &i in &open { let (b, n) = &f.balls[i]; for t in f.tiles(*b, phase) {
        if kept.contains(&key(t)) || f.front.iter().any(|s| s.net != *n && s.gap(t, t) - THRU < C - EPS) { continue; }
        let hits = f.back.iter().filter(|s| s.net != *n && s.gap(t, t) - THRU < C - EPS).count();
        let price = cost[row(f, t)] + 0.3 * hits as f64;
        cand.entry((key(t), n)).or_insert((t, price, vec![])).2.push(i);
    } }
    loop {
        let mut best: Option<(f64, ((i64, i64), &str))> = None;
        for (k, c) in &cand {
            if used.contains(&k.0) { continue; }
            let m = c.2.iter().filter(|i| open.contains(i)).count();
            if m == 0 { continue; }
            let s = m as f64 - c.1;
            if best.map_or(true, |b| s > b.0 + 1e-9) { best = Some((s, *k)); }
        }
        let Some((_, k)) = best else { break };
        let (t, _, who) = &cand[&k];
        used.insert(k.0); out.vias.push((*t, k.1.to_string()));
        for i in who { if open.remove(i) { out.links.push((f.balls[*i].0, *t, k.1.to_string())); } }
    }
    // a ball with no via of its own joins a same-net neighbour on F.Cu
    loop {
        let hop = open.iter().find_map(|&i| { let (b, n) = &f.balls[i]; (0..f.balls.len()).find(|&j| { let (c, m) = &f.balls[j]; let (dx, dy) = ((b.0 - c.0).abs(), (b.1 - c.1).abs()); m == n && !open.contains(&j) && {
            let (side, up) = ((dx - f.px).abs() < 0.01, (dy - 0.65).abs() < 0.01);
            // straight or diagonal, if it clears every other net's through via
            let clear = |at: P| Shape::disc("", at, THRU).gap(*b, *c) - LINK / 2.0 >= C - EPS;
            ((dx < 0.01 && up) || (dy < 0.01 && side) || (side && up))
                && deep.iter().all(|d| clear((d.0 as f64 / 1000.0, d.1 as f64 / 1000.0))) && out.vias.iter().all(|v| v.1 == *n || clear(v.0)) } }).map(|j| (i, j)) });
        let Some((i, j)) = hop else { break };
        open.remove(&i); out.links.push((f.balls[i].0, f.balls[j].0, f.balls[i].1.clone()));
    }
    out.unserved = open.iter().map(|i| f.balls[*i].clone()).collect();
    out
}
fn row(f: &Field, t: P) -> usize { (((t.1 - f.y[0]) / 0.65 - 0.5).round() + 4.0) as usize }
/// Bottom pads of other nets under the through vias.
fn caps_hit(f: &Field, p: &Power) -> usize { f.back.iter().filter(|s| p.vias.iter().any(|v| s.net != v.1 && s.gap(v.0, v.0) - THRU < C - EPS)).count() }

struct Sol { f: Vec<String>, i2: Vec<String>, i5: Vec<String>, left: Vec<String>, site: [BTreeMap<String, P>; 2], pw: [Power; 2], flows: [[Flow; 3]; 2] }

/// `thru[k]`: net k goes down a through via to In5.Cu instead of using F.Cu or In2.Cu.
fn attempt(fields: &[Field; 2], nets: &[String], g: &Gene, need: [bool; 2]) -> Sol {
    let balls: Vec<BTreeMap<String, P>> = fields.iter().map(|f| f.balls.iter().filter(|b| nets.contains(&b.1)).map(|b| (b.1.clone(), b.0)).collect()).collect();
    // every net gets a via site before power does: bipartite matching, exit side first, `bias` flips the choice
    let sites: Vec<BTreeMap<String, P>> = (0..2).map(|i| { let f = &fields[i];
        let want: Vec<Vec<P>> = (0..nets.len()).map(|k| { let n = &nets[k];
            let mut t = f.tiles(balls[i][n], g.phase);
            t.retain(|p| !g.thru[k] || !f.front.iter().any(|s| s.net != *n && s.gap(*p, *p) - THRU < C - EPS));
            t.sort_by(|a, b| if f.east { b.0.total_cmp(&a.0) } else { a.0.total_cmp(&b.0) });
            let z = (g.bias[k] >> (8 * i)) & 7;
            if z & 1 == 1 && t.len() > 2 { t.swap(0, 1); } if z >= 6 { t.reverse(); }
            t }).collect();
        let mut held: BTreeMap<(i64, i64), (usize, P)> = BTreeMap::new();
        fn seat(k: usize, want: &[Vec<P>], held: &mut BTreeMap<(i64, i64), (usize, P)>, seen: &mut BTreeSet<(i64, i64)>) -> bool {
            for p in &want[k] { if !seen.insert(key(*p)) { continue; }
                let other = held.get(&key(*p)).map(|h| h.0);
                if other.map_or(true, |o| seat(o, want, held, seen)) { held.insert(key(*p), (k, *p)); return true; } }
            false
        }
        for &k in g.order.iter().filter(|k| !g.flat[**k]) { seat(k, &want, &mut held, &mut BTreeSet::new()); }
        held.values().map(|(k, p)| (nets[*k].clone(), *p)).collect() }).collect();
    let pw = [0, 1].map(|i| power(&fields[i], &g.cost[i], g.phase, &sites[i].values().map(|p| key(*p)).collect(), &sites[i].iter().filter(|s| g.thru[nets.iter().position(|n| n == s.0).unwrap()]).map(|s| key(*s.1)).collect()));
    let mut site = [BTreeMap::new(), BTreeMap::new()];
    let place = |i: usize, k: usize, site: &mut [BTreeMap<String, P>; 2]| { if let Some(p) = sites[i].get(&nets[k]) { site[i].insert(nets[k].clone(), *p); } };
    let deep: Vec<usize> = g.order.iter().copied().filter(|k| g.thru[*k]).collect();
    for i in 0..2 { for &k in &deep { place(i, k, &mut site); } }
    let barrels: Vec<Vec<Shape>> = (0..2).map(|i| pw[i].vias.iter().map(|v| Shape::disc(&v.1, v.0, THRU)).chain(site[i].iter().map(|(n, p)| Shape::disc(n, *p, THRU))).collect()).collect();
    let top = |i: usize| { let f = &fields[i];
        let mut o = f.front.clone();
        o.extend(barrels[i].iter().cloned());
        o.extend(pw[i].links.iter().map(|l| Shape::track(&l.2, l.0, l.1, LINK)));
        o.extend(site[i].iter().map(|(n, p)| Shape::track(n, balls[i][n], *p, W)));
        let ox: &[f64] = if f.px > 0.7 { &[0.0, 0.3, 0.5] } else { &[0.0, 0.325] };
        let shallow: BTreeMap<String, P> = balls[i].iter().filter(|b| !site[i].contains_key(b.0)).map(|b| (b.0.clone(), *b.1)).collect();
        Flow::new(&Field::lines(f.x[0], f.px, ox, f.xr), &Field::lines(f.y[0], 0.65, &[0.0, 0.325], f.yr), &o, &shallow, |p| f.exits(p)) };
    let both = |fl: &mut [Flow; 2], n: &str| { let keep = fl[0].clone(); if need[0] && !fl[0].add(n) { return false; } if !need[1] || fl[1].add(n) { return true; } fl[0] = keep; false };
    let mut ft = [top(0), top(1)];
    let (mut on_f, mut rest) = (vec![], vec![]);
    for &k in g.order.iter().filter(|k| !g.thru[**k]) { if both(&mut ft, &nets[k]) { on_f.push(nets[k].clone()) } else { rest.push(k) } }
    let deep_site = site.clone();
    for i in 0..2 { for &k in &rest { place(i, k, &mut site); } }
    let inner = |i: usize, src: &BTreeMap<String, P>, micro: bool| { let f = &fields[i];
        let mut o = barrels[i].clone();
        if micro { o.extend(src.iter().map(|(n, p)| Shape::disc(n, *p, MICRO))); }
        let ox: &[f64] = if f.px > 0.7 { &[0.0, 0.4] } else { &[0.0, 0.325] };
        let xs = Field::lines(f.x[0] + f.px / 2.0, f.px, ox, f.xr);
        // vias sit in every other gap row, so four tracks fit in the 1.3 mm between them
        let ys = if f.street { Field::lines(f.y[0] + 0.325 + if g.phase == 1 { 0.65 } else { 0.0 }, 1.3, &[0.0, 0.336, 0.545, 0.755, 0.964], f.yr) } else { Field::lines(f.y[0] + 0.325, 0.65, &[0.0, 0.325], f.yr) };
        Flow::new(&xs, &ys, &o, src, |p| f.exits(p)) };
    let only: Vec<BTreeMap<String, P>> = (0..2).map(|i| site[i].iter().filter(|s| !deep_site[i].contains_key(s.0)).map(|s| (s.0.clone(), *s.1)).collect()).collect();
    let mut f2 = [inner(0, &only[0], true), inner(1, &only[1], true)];
    let mut f5 = [inner(0, &deep_site[0], false), inner(1, &deep_site[1], false)];
    let (mut i2, mut i5, mut left) = (vec![], vec![], vec![]);
    for k in rest { if both(&mut f2, &nets[k]) { i2.push(nets[k].clone()) } else { left.push(nets[k].clone()) } }
    for k in deep { if both(&mut f5, &nets[k]) { i5.push(nets[k].clone()) } else { left.push(nets[k].clone()) } }
    let ([a0, a1], [b0, b1], [c0, c1]) = (ft, f2, f5);
    Sol { f: on_f, i2, i5, left, site, pw, flows: [[a0, b0, c0], [a1, b1, c1]] }
}

#[derive(Clone)]
struct Gene { order: Vec<usize>, bias: Vec<u64>, thru: Vec<bool>, flat: Vec<bool>, cost: [Vec<f64>; 2], phase: usize }
fn climb(fields: &[Field; 2], nets: &[String], need: [bool; 2], in5: bool, tries: usize, seed: u64) -> Sol {
    let mut rng = Rng(seed);
    let n = nets.len();
    let mut g = Gene { order: (0..n).collect(), bias: vec![0; n], thru: vec![false; n], flat: vec![false; n], cost: [vec![0.0; 80], vec![0.0; 80]], phase: rng.below(2) };
    for i in (1..n).rev() { g.order.swap(i, rng.below(i + 1)); }
    // fewer nets left first, then unserved power balls, then through vias spent on signals
    let score = |s: &Sol| -(100 * s.left.len() as i64 + 100 * (s.pw[0].unserved.len() + s.pw[1].unserved.len()) as i64 + 3 * s.i5.len() as i64 + (s.pw[0].vias.len() + s.pw[1].vias.len()) as i64);
    let mut cur = attempt(fields, nets, &g, need);
    // start by sending every stuck net down to In5
    for _ in 0..if in5 { 6 } else { 0 } {
        if cur.left.is_empty() { break; }
        let mut m = g.clone();
        for l in &cur.left { let k = nets.iter().position(|x| x == l).unwrap(); if m.thru[k] { m.bias[k] = rng.next(); } m.thru[k] = true; }
        let s = attempt(fields, nets, &m, need);
        if s.left.len() <= cur.left.len() { cur = s; g = m; }
    }
    for _ in 0..tries {
        let mut m = g.clone();
        // nets that already leave on F.Cu give their via site back to power
        if rng.below(3) == 0 { for k in 0..n { m.flat[k] = cur.f.contains(&nets[k]); } }
        else if rng.below(4) == 0 { let k = rng.below(n); m.flat[k] = false; }
        match rng.below(10) {
            0 => { let i = rng.below(2); let r = rng.below(30); m.cost[i][r] = [0.0, 0.7, 1.5, 3.0][rng.below(4)]; }
            1..=3 if !cur.left.is_empty() => { let l = &cur.left[rng.below(cur.left.len())]; let k = nets.iter().position(|x| x == l).unwrap(); let i = m.order.iter().position(|x| *x == k).unwrap(); let v = m.order.remove(i); m.order.insert(rng.below(i + 1), v); }
            4..=6 if in5 => { let k = if cur.left.is_empty() || rng.below(2) == 0 { rng.below(n) } else { let l = &cur.left[rng.below(cur.left.len())]; nets.iter().position(|x| x == l).unwrap() }; m.thru[k] = !m.thru[k]; }
            _ => for _ in 0..1 + rng.below(3) { let k = rng.below(n); m.bias[k] = rng.next(); },
        }
        let s = attempt(fields, nets, &m, need);
        if score(&s) >= score(&cur) { cur = s; g = m; }
    }
    cur
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let all = pads(&std::fs::read_to_string(&a[0]).expect("board"));
    let tries: usize = a.get(1).map_or(200, |s| s.parse().unwrap());
    let mode = a.get(2).map(|s| s.as_str()).unwrap_or("both");
    let (need, in5, street) = ([!mode.contains("soc"), !mode.contains("dram")], !mode.contains("2layer"), !mode.contains("free"));
    let field = |name: &'static str, px: f64, out: f64, east: bool, xr: (f64, f64), yr: (f64, f64)| {
        let inside = |p: P, m: f64| p.0 > xr.0 - m && p.0 < xr.1 + m && p.1 > yr.0 - m && p.1 < yr.1 + m;
        let balls: Vec<(P, String)> = all.iter().filter(|p| p.refdes == name && inside(p.at, 0.0)).map(|p| (p.at, p.net.clone())).collect();
        let uniq = |g: fn(P) -> f64| { let mut v: Vec<f64> = balls.iter().map(|b| g(b.0)).collect(); v.sort_by(f64::total_cmp); v.dedup_by(|a, b| (*a - *b).abs() < 1e-3); v };
        let (x, y) = (uniq(|p| p.0), uniq(|p| p.1));
        let pick = |front: bool| all.iter().filter(|p| (if front { p.front } else { p.back }) && inside(p.at, 2.0)).map(|p| p.shape.clone()).collect();
        Field { name, x, y, px, front: pick(true), back: pick(false), balls, out, east, xr, yr, street: street && east }
    };
    let fields = [field("U_DRAM0", 0.8, 22.5, true, (9.9, 22.9), (12.6, 27.8)), field("U_SOC", 0.65, 23.5, false, (23.1, 33.0), (8.6, 25.6))];
    let nets: Vec<String> = fields[0].balls.iter().map(|b| b.1.clone()).filter(|n| n.starts_with("D0")).collect::<BTreeSet<_>>().into_iter().collect();
    println!("{} D0 nets; must leave: DRAM {}, SoC {}", nets.len(), need[0], need[1]);
    let sols: Vec<Sol> = std::thread::scope(|sc| {
        let h: Vec<_> = (1..=3u64).map(|k| { let (f, n) = (&fields, &nets); sc.spawn(move || climb(f, n, need, in5, tries, 0x9e3779b97f4a7c15u64.wrapping_mul(2 * k + 1))) }).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    println!("three searches (F, In2, In5, power balls without a via): {:?}", sols.iter().map(|s| (s.f.len(), s.i2.len(), s.i5.len(), s.pw[0].unserved.len() + s.pw[1].unserved.len())).collect::<Vec<_>>());
    let s = sols.into_iter().min_by_key(|s| (s.left.len(), s.pw[0].unserved.len() + s.pw[1].unserved.len(), s.i5.len())).unwrap();
    println!("BEST {}/{}: F.Cu {}, In2.Cu {}, In5.Cu {}, left {:?}", nets.len() - s.left.len(), nets.len(), s.f.len(), s.i2.len(), s.i5.len(), s.left);
    println!("  no via site at the DRAM: {:?}; at the SoC: {:?}", s.left.iter().filter(|n| need[0] && !s.site[0].contains_key(*n)).collect::<Vec<_>>(), s.left.iter().filter(|n| need[1] && !s.site[1].contains_key(*n)).collect::<Vec<_>>());
    for i in 0..2 {
        let pb = fields[i].balls.iter().filter(|b| b.1.starts_with('V')).count();
        println!("{}: {} power balls in window, {} through vias, {} bottom pads in the way, no via: {:?}", fields[i].name, pb, s.pw[i].vias.len(), caps_hit(&fields[i], &s.pw[i]), s.pw[i].unserved.iter().map(|u| format!("{} {:.2},{:.2}", u.1, u.0 .0, u.0 .1)).collect::<Vec<_>>());
    }
    let Some(out) = a.get(3) else { return };
    let mut l = vec![];
    let mut via = |p: P, sz: f64, dr: f64, n: &str, a: &str, b: &str| l.push(format!("[EcadViaSpan {:.4} {:.4} {sz} {dr} \"{n}\" \"{a}\" \"{b}\"]", p.0, p.1));
    for i in 0..2 {
        for v in &s.pw[i].vias { via(v.0, 0.4, 0.2, &v.1, "F.Cu", "B.Cu"); }
        for n in &s.i5 { via(s.site[i][n], 0.4, 0.2, n, "F.Cu", "B.Cu"); }
        for b in &fields[i].balls { if b.1 == "GND" || s.i2.contains(&b.1) { via(b.0, 0.25, 0.1, &b.1, "F.Cu", "In1.Cu"); } }
        for n in &s.i2 { via(s.site[i][n], 0.25, 0.1, n, "In1.Cu", "In2.Cu"); }
    }
    let mut tr = |a: P, b: P, w: f64, ly: &str, n: &str| l.push(format!("[EcadTrace {:.4} {:.4} {:.4} {:.4} {w} \"{ly}\" \"{n}\"]", a.0, a.1, b.0, b.1));
    for i in 0..2 {
        for k in &s.pw[i].links { tr(k.0, k.1, LINK, "F.Cu", &k.2); }
        for n in &s.i2 { let b = fields[i].balls.iter().find(|b| b.1 == *n).unwrap().0; tr(b, s.site[i][n], W, "In1.Cu", n); }
        // neighbouring GND balls joined on In1, so none is cut off when dog-bones surround it
        let gnd: Vec<P> = fields[i].balls.iter().filter(|b| b.1 == "GND").map(|b| b.0).collect();
        let barrels: Vec<P> = s.pw[i].vias.iter().map(|v| v.0).chain(s.i5.iter().map(|n| s.site[i][n])).collect();
        for a in &gnd { for b in [(a.0 + fields[i].px, a.1), (a.0, a.1 + 0.65)] {
            let Some(b) = gnd.iter().find(|g| (g.0 - b.0).hypot(g.1 - b.1) < 0.01) else { continue };
            if barrels.iter().all(|v| pt_seg(*v, *a, *b) - THRU - W / 2.0 >= C - EPS) { tr(*a, *b, W, "In1.Cu", "GND"); }
        } }
        for n in &s.i5 { let b = fields[i].balls.iter().find(|b| b.1 == *n).unwrap().0; tr(b, s.site[i][n], W, "F.Cu", n); }
        for (ly, set, name) in [(0, &s.f, "F.Cu"), (1, &s.i2, "In2.Cu"), (2, &s.i5, "In5.Cu")] { for n in set { if !need[i] { continue; } for w in s.flows[i][ly].path(n).windows(2) { tr(w[0], w[1], W, name, n); } } }
    }
    std::fs::write(out, l.join("\n") + "\n").unwrap();
    println!("wrote {} lines to {out}", l.len());
}
