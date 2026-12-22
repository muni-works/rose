//! Paper check: can one LPDDR5 channel be untangled between the SoC and the DRAM?
//!
//!   order-check board.kicad_pcb escape.loon <none|byte> <extra gap mm> <layers 3|4> <rounds> [out.csv] [out.loon]
//!
//! Routes every D0 net ball to ball with negotiated congestion on a 0.05 mm grid:
//! F.Cu, In2.Cu (two staggered microvias at the ball), In5.Cu and optionally In8.Cu
//! (through via at the ball, or in the gap between the chips). Power copper comes
//! from the staggered escape and stays fixed. `byte` lets DQ bits swap inside a
//! byte, which Rockchip does not allow; it is only there to show what a swap would buy.
//! Not a board router: it knows nothing of impedance, pairs or length tuning.
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};
type P = (f64, f64);
const G: f64 = 0.05;
const W: f64 = 0.09;
const C: f64 = 0.09;
const MICRO: f64 = 0.125;
const THRU: f64 = 0.2;
const EPS: f64 = 1e-6;
const FREE: u16 = u16::MAX;
const WALL: u16 = u16::MAX - 1;

fn quoted(s: &str) -> Vec<&str> { s.split('"').skip(1).step_by(2).collect() }
fn numbers(s: &str) -> Vec<f64> { s.split(|c| " ()[]\n\t".contains(c)).filter_map(|t| t.parse().ok()).collect() }
fn seg(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = dx * dx + dy * dy;
    let t = if l == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l).clamp(0.0, 1.0) };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}
struct Pad { refdes: String, net: String, at: P, h: P, round: bool }
/// Front pads.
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
            let l = get("layers").unwrap_or("");
            if !l.contains("F.Cu") && !l.contains("*.Cu") { continue; }
            let (a, z) = (numbers(get("at").unwrap()), numbers(get("size").unwrap()));
            let (ps, pc) = a.get(2).copied().unwrap_or(0.0).to_radians().sin_cos();
            out.push(Pad { refdes: refdes.into(), net: get("net").and_then(|n| quoted(n).last().copied()).unwrap_or("").into(),
                at: (at[0] + a[0] * c + a[1] * s, at[1] + a[1] * c - a[0] * s),
                h: (((z[0] * pc).abs() + (z[1] * ps).abs()) / 2.0, ((z[0] * ps).abs() + (z[1] * pc).abs()) / 2.0),
                round: p.lines().next().unwrap().contains(" circle") });
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq)]
struct Q(f32, u32);
impl Eq for Q {}
impl Ord for Q { fn cmp(&self, o: &Self) -> Ordering { o.0.total_cmp(&self.0).then(o.1.cmp(&self.1)) } }
impl PartialOrd for Q { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }

/// A via: which layers its barrel or pad occupies, and its copper radius there.
#[derive(Clone, Copy)]
struct Via { at: P, thru: bool }
#[derive(Clone, Default)]
struct Route { runs: Vec<(usize, usize)>, vias: Vec<Via>, stubs: Vec<(P, P, bool)>, end: usize, len: f64 }

struct Board { nx: usize, ny: usize, nl: usize, o: P, own: Vec<u16>, gap: P }
impl Board {
    fn at(&self, c: usize) -> P { (self.o.0 + (c % self.nx) as f64 * G, self.o.1 + (c / self.nx) as f64 * G) }
    fn cell(&self, p: P) -> usize { let i = ((p.0 - self.o.0) / G).round() as usize; let j = ((p.1 - self.o.1) / G).round() as usize; j * self.nx + i }
    fn near(&self, a: P, b: P, r: f64, mut f: impl FnMut(usize, P)) {
        let lo = |v: f64, o: f64| ((v - r - o) / G).floor().max(0.0) as usize;
        let hi = |v: f64, o: f64, n: usize| (((v + r - o) / G).ceil().max(0.0) as usize).min(n - 1);
        for j in lo(a.1.min(b.1), self.o.1)..=hi(a.1.max(b.1), self.o.1, self.ny) { for i in lo(a.0.min(b.0), self.o.0)..=hi(a.0.max(b.0), self.o.0, self.nx) {
            let c = j * self.nx + i; let p = self.at(c);
            if seg(p, a, b) < r - EPS { f(c, p); }
        } }
    }
}

struct World { b: Board, occ: Vec<u16>, cen: Vec<u16>, hist: Vec<f32>, routes: Vec<Route>, sites: BTreeMap<(i64, i64), u16>, stamp: Vec<u32>, tick: u32 }
fn key(p: P) -> (i64, i64) { ((p.0 * 1000.0).round() as i64, (p.1 * 1000.0).round() as i64) }
impl World {
    fn n(&self) -> usize { self.b.nx * self.b.ny }
    /// Add (+1) or remove (-1) a net's copper. `occ`: centre lines here would be too close. `cen`: copper centre lines.
    fn mark(&mut self, k: usize, add: bool) {
        let r = std::mem::take(&mut self.routes[k]);
        let n = self.n();
        let mut hit = |w: &mut World, i: usize| { if w.stamp[i] != w.tick { w.stamp[i] = w.tick; if add { w.occ[i] += 1 } else { w.occ[i] -= 1 } } };
        self.tick += 1;
        let b = Board { nx: self.b.nx, ny: self.b.ny, nl: self.b.nl, o: self.b.o, own: vec![], gap: self.b.gap };
        for &(l, c) in &r.runs { let p = b.at(c); b.near(p, p, W + C + 0.0035, |c, _| hit(self, l * n + c)); }
        for v in &r.vias {
            if v.thru { for l in 0..b.nl { b.near(v.at, v.at, THRU + C + W / 2.0, |c, _| hit(self, l * n + c)); } }
            else { b.near(v.at, v.at, MICRO + C + W / 2.0, |c, _| hit(self, n + c)); }
            let e = self.sites.entry(key(v.at)).or_insert(0); if add { *e += 1 } else { *e -= 1 }
        }
        for s in r.stubs.iter().filter(|s| s.2) { b.near(s.0, s.1, W + C, |c, _| hit(self, c)); }
        for &(l, c) in &r.runs { let i = l * n + c; if add { self.cen[i] += 1 } else { self.cen[i] -= 1 } }
        self.routes[k] = r;
    }
    /// Tracks of other nets a via (and its F.Cu stub) would hit. None = fixed copper in the way.
    fn via_hits(&self, k: u16, v: Via, stub: Option<P>) -> Option<u32> {
        let (n, mut hits, mut wall) = (self.n(), 0u32, false);
        let (r, ls) = if v.thru { (THRU, 0..self.b.nl) } else { (MICRO, 1..2) };
        for l in ls {
            let c = self.b.cell(v.at); let o = self.b.own[l * n + c];
            // `own` is computed for a track centre; a via needs r - W/2 more room
            if v.thru { self.b.near(v.at, v.at, r - W / 2.0 + 0.001, |c, _| { let o = self.b.own[l * n + c]; if o != FREE && o != k { wall = true; } }); }
            else if o != FREE && o != k { wall = true; }
            self.b.near(v.at, v.at, r + C + W / 2.0, |c, _| hits += self.cen[l * n + c] as u32);
        }
        if let (Some(a), true) = (stub, v.thru) { self.b.near(a, v.at, W + C, |c, _| hits += self.cen[c] as u32); }
        let s = self.sites.iter().filter(|(q, n)| **n > 0 && ((q.0 as f64 / 1000.0 - v.at.0).hypot(q.1 as f64 / 1000.0 - v.at.1) < if v.thru { 2.0 * THRU + C - EPS } else { 0.3 })).map(|s| *s.1 as u32).sum::<u32>();
        if wall { None } else { Some(hits.min(6) + 4 * s) }
    }
}

struct Ends { from: P, from_sites: Vec<P>, to: Vec<(usize, P, Vec<P>)> }
/// Cheapest path for one net under the present congestion price.
fn search(w: &World, k: usize, e: &Ends, taken: &[u16], pres: f32, dist: &mut Vec<f32>, prev: &mut Vec<u32>) -> Option<Route> {
    let (n, nx) = (w.n(), w.b.nx);
    dist.iter_mut().for_each(|d| *d = f32::MAX);
    let id = k as u16;
    let goal_x = e.to.iter().map(|t| t.1 .0).sum::<f64>() / e.to.len() as f64;
    let h = |c: usize| { let p = w.b.at(c); if e.to.len() == 1 { let t = e.to[0].1; ((p.0 - t.0).hypot(p.1 - t.1) - 0.6).max(0.0) as f32 } else { ((goal_x - p.0).abs() - 2.0).max(0.0) as f32 } };
    // price of ending at a target from (layer, cell)
    let mut goal: BTreeMap<usize, (f32, usize, Option<Via>)> = BTreeMap::new();
    let mut put = |i: usize, c: f32, t: usize, v: Option<Via>| { let g = goal.entry(i).or_insert((f32::MAX, t, v)); if c < g.0 { *g = (c, t, v); } };
    for (t, at, sites) in &e.to {
        let shared = pres * 6.0 * taken[*t] as f32;
        put(w.b.cell(*at), shared, *t, None);
        for s in sites { for l in 1..w.b.nl {
            let v = Via { at: *s, thru: l > 1 };
            if let Some(h) = w.via_hits(id, v, Some(*at)) { put(l * n + w.b.cell(*s), shared + if v.thru { 1.5 } else { 0.4 } + pres * h as f32, *t, Some(v)); }
        } }
    }
    let mut q = BinaryHeap::new();
    let s0 = w.b.cell(e.from);
    dist[s0] = 0.0; prev[s0] = u32::MAX; q.push(Q(h(s0), s0 as u32));
    let mut first: BTreeMap<usize, Via> = BTreeMap::new();
    for s in &e.from_sites { for l in 1..w.b.nl {
        let v = Via { at: *s, thru: l > 1 };
        if let Some(hits) = w.via_hits(id, v, Some(e.from)) {
            let (i, d) = (l * n + w.b.cell(*s), if v.thru { 1.5 } else { 0.4 } + pres * hits as f32);
            if d < dist[i] { dist[i] = d; prev[i] = u32::MAX; first.insert(i, v); q.push(Q(d + h(i % n), i as u32)); }
        }
    } }
    let (mut best, mut at) = (f32::MAX, usize::MAX);
    while let Some(Q(f, i)) = q.pop() {
        let i = i as usize;
        if f >= best { break; }
        let (l, c) = (i / n, i % n);
        let d = dist[i];
        if f > d + h(c) + 1e-4 { continue; }
        if let Some(g) = goal.get(&i) { if d + g.0 < best { best = d + g.0; at = i; } }
        let (x, y) = (c % nx, c / nx);
        if x == 0 || y == 0 || x + 1 == nx || y + 1 == w.b.ny { continue; }
        for (dc, s) in [(1i64, 1.0f32), (-1, 1.0), (nx as i64, 1.0), (-(nx as i64), 1.0), (nx as i64 + 1, 1.414), (nx as i64 - 1, 1.414), (1 - nx as i64, 1.414), (-1 - nx as i64, 1.414)] {
            let j = (i as i64 + dc) as usize;
            let o = w.b.own[j];
            if o != FREE && o != id { continue; }
            let nd = d + s * G as f32 * (1.0 + w.hist[j] + pres * 8.0 * w.occ[j] as f32);
            if nd < dist[j] { dist[j] = nd; prev[j] = i as u32; q.push(Q(nd + h(c.wrapping_add_signed(dc as isize)), j as u32)); }
        }
        // layer change between the chips, on a coarser raster
        let p = w.b.at(c);
        if p.0 > w.b.gap.0 && p.0 < w.b.gap.1 && x % 3 == 0 && y % 3 == 0 {
            if let Some(hits) = w.via_hits(id, Via { at: p, thru: true }, None) { for m in 0..w.b.nl { if m == l { continue; }
                let (j, nd) = (m * n + c, d + 2.5 + pres * hits as f32);
                if nd < dist[j] { dist[j] = nd; prev[j] = i as u32; q.push(Q(nd + h(c), j as u32)); }
            } }
        }
    }
    if at == usize::MAX { return None; }
    let mut r = Route::default();
    let (_, t, v) = goal[&at];
    r.end = t;
    if let Some(v) = v { let b = e.to.iter().find(|x| x.0 == t).unwrap().1; r.vias.push(v); r.stubs.push((v.at, b, v.thru)); }
    let mut i = at;
    loop {
        r.runs.push((i / n, i % n));
        let p = prev[i];
        if p == u32::MAX { break; }
        let p = p as usize;
        if p / n != i / n { r.vias.push(Via { at: w.b.at(i % n), thru: true }); } else { let (a, b) = (w.b.at(p % n), w.b.at(i % n)); r.len += (a.0 - b.0).hypot(a.1 - b.1); }
        i = p;
    }
    if let Some(v) = first.get(&i).filter(|_| i != s0) { r.vias.push(*v); r.stubs.push((e.from, v.at, v.thru)); }
    r.len += r.stubs.iter().map(|s| (s.0 .0 - s.1 .0).hypot(s.0 .1 - s.1 .1)).sum::<f64>();
    Some(r)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (swap, dx, nl, iters) = (a[2] == "byte", a[3].parse::<f64>().unwrap(), a[4].parse::<usize>().unwrap(), a[5].parse::<usize>().unwrap());
    let tag = format!("[swap {} gap+{} layers {}]", a[2], a[3], a[4]);
    let move_x = |p: P| if p.0 > 23.2 { (p.0 + dx, p.1) } else { p };
    let mut pads = pads(&std::fs::read_to_string(&a[0]).unwrap());
    for p in &mut pads { p.at = move_x(p.at); }
    let ball = |r: &str| -> BTreeMap<String, P> { pads.iter().filter(|p| p.refdes == r && p.net.starts_with("D0")).map(|p| (p.net.clone(), p.at)).collect() };
    let (dram, soc) = (ball("U_DRAM0"), ball("U_SOC"));
    let nets: Vec<String> = dram.keys().cloned().collect();
    let idx = |n: &str| nets.iter().position(|m| m == n).map_or(WALL, |i| i as u16);
    // street centres on the grid
    let o = (9.5, 14.015 - 0.05 * 104.0);
    let (nx, ny) = (((30.0 + dx - o.0) / G) as usize, ((28.0 - o.1) / G) as usize);
    let n = nx * ny;
    let mut b = Board { nx, ny, nl, o, own: vec![FREE; n * nl], gap: (22.75, 23.4 + dx) };
    let mut fixed: Vec<(usize, P, P, f64, u16)> = vec![];
    let mut taken_sites = vec![];
    for l in std::fs::read_to_string(&a[1]).unwrap().lines() {
        let (v, q) = (numbers(l), quoted(l));
        if l.starts_with("[EcadViaSpan") && v[2] == 0.4 && q[0].starts_with('V') { let p = move_x((v[0], v[1])); taken_sites.push(p); for k in 0..nl { fixed.push((k, p, p, THRU, WALL)); } }
        if l.starts_with("[EcadTrace") && q[0] == "F.Cu" && q[1].starts_with('V') { fixed.push((0, move_x((v[0], v[1])), move_x((v[2], v[3])), v[4] / 2.0, WALL)); }
    }
    let mut own = std::mem::take(&mut b.own);
    let set = |own: &mut Vec<u16>, i: usize, k: u16| own[i] = if own[i] == FREE || own[i] == k { k } else { WALL };
    for (l, p, q, r, k) in &fixed { b.near(*p, *q, r + C + W / 2.0, |c, _| set(&mut own, l * n + c, *k)); }
    for p in &pads {
        if p.at.0 < o.0 - 2.0 || p.at.0 > 32.0 + dx || p.at.1 < o.1 - 2.0 || p.at.1 > 30.0 { continue; }
        let k = if p.net.is_empty() { WALL } else { idx(&p.net) };
        if p.round { b.near(p.at, p.at, p.h.0 + C + W / 2.0, |c, _| set(&mut own, c, k)); }
        else { let m = p.h.0.hypot(p.h.1) + C + W / 2.0; b.near(p.at, p.at, m, |c, q| { let d = ((q.0 - p.at.0).abs() - p.h.0).max(0.0).hypot(((q.1 - p.at.1).abs() - p.h.1).max(0.0)); if d < C + W / 2.0 - EPS { set(&mut own, c, k); } }); }
    }
    b.own = own;
    let sites = |p: P, px: f64, street: bool| -> Vec<P> { [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].iter().map(|s| (p.0 + s.0 * px / 2.0, p.1 + s.1 * 0.325))
        .filter(|s| !street || (((s.1 - 14.015) / 0.65).round() as i64).rem_euclid(2) == street_phase(&taken_sites))
        .filter(|s| !taken_sites.iter().any(|t| (t.0 - s.0).hypot(t.1 - s.1) < 0.01)).collect() };
    let group = |n: &str| -> Option<(String, usize)> { let d: usize = n[3..].strip_prefix("_DQ")?.parse().ok()?; Some((n[..3].to_string(), d / 8)) };
    let ends: Vec<Ends> = nets.iter().map(|m| {
        let to: Vec<usize> = if swap && group(m).is_some() { (0..nets.len()).filter(|i| group(&nets[*i]) == group(m)).collect() } else { vec![idx(m) as usize] };
        Ends { from: dram[m], from_sites: sites(dram[m], 0.8, true), to: to.iter().map(|i| (*i, soc[&nets[*i]], sites(soc[&nets[*i]], 0.65, false))).collect() }
    }).collect();
    // with swaps a net may walk over its byte-mates' SoC pads; the target price settles who gets which
    if swap { eprintln!("{tag} swaps are hypothetical: Rockchip allows none"); }
    let z = n * nl;
    let mut w = World { b, occ: vec![0; z], cen: vec![0; z], hist: vec![0.0; z], routes: vec![Route::default(); nets.len()], sites: BTreeMap::new(), stamp: vec![0; z], tick: 0 };
    let (mut dist, mut prev) = (vec![0f32; z], vec![0u32; z]);
    let (mut taken, mut have) = (vec![0u16; nets.len()], vec![false; nets.len()]);
    let (mut pres, mut best, mut keep) = (0.15f32, usize::MAX, (vec![], vec![]));
    let grow: f32 = std::env::var("GROW").map_or(1.12, |s| s.parse().unwrap());
    let mut spots: BTreeMap<(usize, i64, i64), u32> = BTreeMap::new();
    let mut todo: Vec<usize> = (0..nets.len()).collect();
    for it in 0..iters {
        for &k in &todo {
            if have[k] { w.mark(k, false); taken[w.routes[k].end] -= 1; have[k] = false; }
            // a swapped net ends on a byte-mate's pad
            let own: Vec<(usize, u16)> = if swap { ends[k].to.iter().filter(|t| t.0 != k).flat_map(|t| { let mut v = vec![]; w.b.near(t.1, t.1, 0.15 + C + W / 2.0, |c, _| v.push(c)); v }).filter(|c| w.b.own[*c] != WALL).map(|c| (c, w.b.own[c])).collect() } else { vec![] };
            for (c, o) in &own { if *o != FREE { w.b.own[*c] = k as u16; } }
            let r = search(&w, k, &ends[k], &taken, pres, &mut dist, &mut prev);
            for (c, o) in own.iter().rev() { w.b.own[*c] = *o; }
            if let Some(r) = r { taken[r.end] += 1; w.routes[k] = r; w.mark(k, true); have[k] = true; }
        }
        let clash = |w: &World, k: usize, taken: &[u16]| -> Vec<usize> { let r = &w.routes[k];
            let mut v: Vec<usize> = r.runs.iter().map(|(l, c)| l * n + c).filter(|i| w.occ[*i] > 1).collect();
            let own: Vec<_> = r.vias.iter().map(|x| key(x.at)).collect();
            // another net's via on the same spot, or too close to a through via of this one
            let near = |x: &Via| w.sites.iter().any(|(q, c)| *c > 0 && !own.contains(q) && (q.0 as f64 / 1000.0 - x.at.0).hypot(q.1 as f64 / 1000.0 - x.at.1) < if x.thru { 2.0 * THRU + C - EPS } else { MICRO + THRU + C - EPS });
            if taken[r.end] > 1 || r.vias.iter().any(|x| w.sites[&key(x.at)] > 1 || near(x)) { v.push(r.runs[0].0 * n + r.runs[0].1); }
            v };
        let mut bad = vec![];
        for k in 0..nets.len() { if !have[k] { bad.push(k); continue; } let c = clash(&w, k, &taken); if !c.is_empty() { bad.push(k); for i in c { w.hist[i] += 0.6; if it + 10 >= iters { let p = w.b.at(i % n); *spots.entry((i / n, p.0.floor() as i64, p.1.floor() as i64)).or_insert(0) += 1; } } } }
        // legal subset: drop the net with most clashes until none are left
        let mut gone: Vec<usize> = (0..nets.len()).filter(|k| !have[*k]).collect();
        loop {
            let m = bad.iter().filter(|k| !gone.contains(k)).map(|k| (clash(&w, *k, &taken).len(), *k)).max();
            match m { Some((c, k)) if c > 0 => { w.mark(k, false); taken[w.routes[k].end] -= 1; gone.push(k); } _ => break }
        }
        if gone.len() < best { best = gone.len(); keep = (w.routes.clone(), gone.clone()); }
        for &k in &gone { if have[k] { w.mark(k, true); taken[w.routes[k].end] += 1; } }
        if it % 10 == 9 || bad.is_empty() { eprintln!("{tag} round {}: {} nets clash, legal {}/{} (best {})", it + 1, bad.len(), nets.len() - gone.len(), nets.len(), nets.len() - best); }
        if bad.is_empty() { break; }
        todo = bad; let turn = it % 7 % todo.len().max(1); todo.rotate_left(turn);
        if it % 12 == 11 { todo = (0..nets.len()).collect(); }
        pres = (pres * grow).min(4.0);
    }
    let (routes, gone) = keep;
    let ok: Vec<usize> = (0..nets.len()).filter(|k| !gone.contains(k)).collect();
    let layer = |r: &Route| { let mut c = vec![0; nl]; for (l, _) in &r.runs { c[*l] += 1; } (0..nl).max_by_key(|l| c[*l]).unwrap() };
    let count: Vec<usize> = (0..nl).map(|l| ok.iter().filter(|k| layer(&routes[**k]) == l).count()).collect();
    println!("{tag} RESULT {}/{} legal; main layer F/In2/In5/In8 {:?}; mid-gap layer changes {}; not routed: {}", ok.len(), nets.len(), count,
        ok.iter().map(|k| routes[*k].vias.iter().filter(|v| v.at.0 > w.b.gap.0 && v.at.0 < w.b.gap.1).count()).sum::<usize>(), gone.iter().map(|k| nets[*k].as_str()).collect::<Vec<_>>().join(" "));
    let mut area = [0u32; 3]; for ((_, x, _), c) in &spots { area[if *x < 22 { 0 } else if (*x as f64) < 23.5 + dx { 1 } else { 2 }] += c; }
    let mut top: Vec<_> = spots.iter().collect(); top.sort_by_key(|s| std::cmp::Reverse(*s.1)); top.truncate(8);
    println!("{tag}   clashes in the last 10 rounds: under the DRAM {}, in the gap {}, under the SoC {}; worst 1 mm squares (layer, x, y) {:?}", area[0], area[1], area[2], top);
    // length per group: DQ, DMI, RDQS and WCK by byte; CA, CS and CK by sub-channel
    let grp = |m: &str| { let s = &m[..3]; let t = &m[4..]; if let Some((_, b)) = group(m) { format!("{s} byte {b}") } else if t.starts_with("DMI") || t.starts_with("RDQS") || t.starts_with("WCK") { format!("{s} byte {}", t.chars().find(|c| c.is_ascii_digit()).unwrap()) } else { format!("{s} CA") } };
    let mut g: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for &k in &ok { g.entry(grp(&nets[k])).or_default().push(routes[k].len); }
    for (name, v) in &g { let (lo, hi) = (v.iter().copied().fold(f64::MAX, f64::min), v.iter().copied().fold(0.0, f64::max)); println!("{tag}   {name}: {} nets, {lo:.1} to {hi:.1} mm, spread {:.1} mm, added to match {:.0} mm", v.len(), hi - lo, v.iter().map(|x| hi - x).sum::<f64>()); }
    if swap { println!("{tag}   swaps: {}", ok.iter().filter(|k| routes[**k].end != **k).map(|k| format!("{}->{}", nets[*k], nets[routes[*k].end])).collect::<Vec<_>>().join(" ")); }
    if let Some(f) = a.get(6) { let mut s = String::from("net,layer,length_mm,legal\n"); for k in 0..nets.len() { s += &format!("{},{},{:.2},{}\n", nets[k], layer(&routes[k]), routes[k].len, !gone.contains(&k)); } std::fs::write(f, s).unwrap(); }
    // the least any routing could need: straight ball to ball, every net brought up to the longest in its group
    let mut st: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for m in &nets { let (p, q) = (dram[m], soc[m]); st.entry(grp(m)).or_default().push((p.0 - q.0).hypot(p.1 - q.1)); }
    for (name, v) in &st { let hi = v.iter().copied().fold(0.0, f64::max); println!("{tag}   straight {name}: {:.1} to {hi:.1} mm, least added {:.0} mm", v.iter().copied().fold(f64::MAX, f64::min), v.iter().map(|x| hi - x).sum::<f64>()); }
    if let Some(f) = a.get(7) {
        let names = ["F.Cu", "In2.Cu", "In5.Cu", "In8.Cu"];
        let mut s: String = std::fs::read_to_string(&a[1]).unwrap().lines().filter(|l| { let q = quoted(l); q.iter().any(|x| x.starts_with('V')) || (q.contains(&"GND") && l.starts_with("[EcadViaSpan")) }).map(|l| format!("{l}\n")).collect();
        for &k in &ok { let (r, m) = (&routes[k], &nets[k]);
            for v in &r.vias { if v.thru { s += &format!("[EcadViaSpan {:.4} {:.4} 0.4 0.2 \"{m}\" \"F.Cu\" \"B.Cu\"]\n", v.at.0, v.at.1) } else { s += &format!("[EcadViaSpan {:.4} {:.4} 0.25 0.1 \"{m}\" \"In1.Cu\" \"In2.Cu\"]\n", v.at.0, v.at.1) } }
            for t in &r.stubs { let ball = if (t.0 .0 - dram[m].0).hypot(t.0 .1 - dram[m].1) < 0.01 { t.0 } else { t.1 };
                if !t.2 { s += &format!("[EcadViaSpan {:.4} {:.4} 0.25 0.1 \"{m}\" \"F.Cu\" \"In1.Cu\"]\n", ball.0, ball.1); }
                s += &format!("[EcadTrace {:.4} {:.4} {:.4} {:.4} {W} \"{}\" \"{m}\"]\n", t.0 .0, t.0 .1, t.1 .0, t.1 .1, if t.2 { "F.Cu" } else { "In1.Cu" }); }
            let mut i = 0;
            while i + 1 < r.runs.len() { let (l, c) = r.runs[i]; let step = |j: usize| r.runs[j + 1].1 as i64 - r.runs[j].1 as i64;
                if r.runs[i + 1].0 != l { i += 1; continue; }
                let mut j = i + 1; while j + 1 < r.runs.len() && r.runs[j + 1].0 == l && step(j) == step(i) { j += 1; }
                let (p, q) = (w.b.at(c), w.b.at(r.runs[j].1));
                s += &format!("[EcadTrace {:.4} {:.4} {:.4} {:.4} {W} \"{}\" \"{m}\"]\n", p.0, p.1, q.0, q.1, names[l]); i = j; }
        }
        std::fs::write(f, s).unwrap();
    }
}
/// Which gap rows hold the DRAM's vias (every other one), read off the power vias.
fn street_phase(v: &[P]) -> i64 {
    let odd = v.iter().filter(|p| p.0 < 22.5).filter(|p| (((p.1 - 14.015) / 0.65).round() as i64).rem_euclid(2) == 1).count();
    (odd * 2 > v.iter().filter(|p| p.0 < 22.5).count()) as i64
}
