// DC resistance, heating bound and bare-metal spacing of the pack-current paths of a hart-bms-hv board.
//   power_path board.kicad_pcb [cell_mm=0.2]      (or ./build.sh power [board]); exits 1 on a FAIL
// Rasterises pours (minus clearance to other nets and thermal gaps), pads, tracks and vias on
// all four layers, adds the busbars, and solves one resistor mesh per path:
//   positive: J1 -> B_FUSED + BB1 -> CHG FETs -> FET_MID -> DSG FETs -> PACK_POS + BB2 -> J3
//   return:   J5.1 -> B_NEG + BB3 -> shunt(s) -> PACK_NEG + BB4 -> J5.2
// Copper and bar thicknesses come from the FAB1 / BBx value strings (written in the loon); bar outlines
// from the bar footprints' F.Fab. Lug current enters through the ring terminal (r 2.65-5 mm) on top of the
// bar eye, or on F.Cu if there is no bar. No solder is assumed under an eye, and SOLDER_FILL of the
// nominal solder elsewhere. Shunt current enters at the part's metal terminals, not the whole land.
// Not included: ring / clamp contact resistance, cables.
// Pass limit: hottest copper on a net at most dT = V^2 / (8 rho kappa) above its terminals (Kohlrausch's
// relation: no heat lost from the surface, steady state), LIMIT_K at continuous / peak current. It does
// not cover how hot the lugs, FETs and shunts themselves get.
#![allow(non_snake_case)]
use std::collections::HashMap;

const RHO: f64 = 1.724e-8 * (1.0 + 0.00393 * 60.0); // 80 C
const KAPPA: f64 = 385.0;
const LIMIT_K: [f64; 2] = [10.0, 20.0];
const SOLDER_FILL: f64 = 0.5;
const SPACING: f64 = 0.6; // bare metal, IPC-2221 table 6-1, 51-100 V, external uncoated
type Th = [f64; 5]; // F, In1, In2, B, bar (m)
const GAP: [f64; 3] = [0.21e-3, 1.065e-3, 0.21e-3]; // dielectric between copper layers
const PLATING: f64 = 18e-6;
const SOLDER: (f64, f64) = (1.3e-7, 0.1e-3); // SAC resistivity, joint thickness
const RDS: f64 = 1.5e-3;
const SHUNT: f64 = 1.0e-3;

enum S { A(String), L(Vec<S>) }
impl S {
    fn l(&self) -> &[S] { if let S::L(v) = self { v } else { &[] } }
    fn a(&self) -> &str { if let S::A(s) = self { s } else { "" } }
    fn tag(&self) -> &str { self.l().first().map_or("", |s| s.a()) }
    fn get(&self, t: &str) -> Option<&S> { self.l().iter().find(|s| s.tag() == t) }
    fn n(&self, i: usize) -> f64 { self.l().get(i).and_then(|s| s.a().parse().ok()).unwrap_or(0.0) }
    fn s(&self, i: usize) -> &str { self.l().get(i).map_or("", |s| s.a()) }
}
fn parse(t: &str) -> S {
    let b = t.as_bytes();
    let (mut st, mut i): (Vec<Vec<S>>, usize) = (vec![vec![]], 0);
    while i < b.len() {
        match b[i] {
            b'(' => { st.push(vec![]); i += 1; }
            b')' => { let v = st.pop().unwrap(); st.last_mut().unwrap().push(S::L(v)); i += 1; }
            b'"' => {
                let s = i + 1; i = s;
                while b[i] != b'"' { if b[i] == b'\\' { i += 1; } i += 1; }
                st.last_mut().unwrap().push(S::A(t[s..i].into())); i += 1;
            }
            c if c.is_ascii_whitespace() => i += 1,
            _ => {
                let s = i;
                while i < b.len() && !b" \t\r\n()".contains(&b[i]) { i += 1; }
                st.last_mut().unwrap().push(S::A(t[s..i].into()));
            }
        }
    }
    st.pop().unwrap().pop().unwrap()
}
fn layer(n: &str) -> Option<usize> { ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"].iter().position(|l| *l == n) }

// copper item: rects/circles/capsules in world mm
#[derive(Clone)]
enum G { Rect(f64, f64, f64, f64), Disc(f64, f64, f64), Cap(f64, f64, f64, f64, f64) }
impl G {
    fn dist(&self, x: f64, y: f64) -> f64 {
        match *self {
            G::Rect(cx, cy, hx, hy) => ((x - cx).abs() - hx).max(0.0).hypot(((y - cy).abs() - hy).max(0.0)),
            G::Disc(cx, cy, r) => ((x - cx).hypot(y - cy) - r).max(0.0),
            G::Cap(a, b, c, d, r) => {
                let (dx, dy) = (c - a, d - b);
                let l = dx * dx + dy * dy;
                let u = if l > 0.0 { (((x - a) * dx + (y - b) * dy) / l).clamp(0.0, 1.0) } else { 0.0 };
                ((x - a - u * dx).hypot(y - b - u * dy) - r).max(0.0)
            }
        }
    }
    fn bbox(&self) -> (f64, f64, f64, f64) {
        match *self {
            G::Rect(x, y, a, b) => (x - a, y - b, x + a, y + b),
            G::Disc(x, y, r) => (x - r, y - r, x + r, y + r),
            G::Cap(a, b, c, d, r) => (a.min(c) - r, b.min(d) - r, a.max(c) + r, b.max(d) + r),
        }
    }
}
struct Item { net: String, on: [bool; 4], g: Vec<G>, at: (f64, f64), drill: f64, name: String, fp: String, value: String, tf: (f64, f64, f64, f64), fab: Vec<G>, via: bool, solid: bool }
struct Zone { net: String, layer: usize, pts: Vec<(f64, f64)>, clr: f64, solid: bool, gap: f64, spoke: f64 }

fn load(path: &str) -> (Vec<Item>, Vec<Zone>) {
    let root = parse(&std::fs::read_to_string(path).expect("read board"));
    let mut nets: HashMap<String, String> = HashMap::new();
    let (mut items, mut zones) = (vec![], vec![]);
    for e in root.l() { if e.tag() == "net" { nets.insert(e.s(1).into(), e.s(2).into()); } }
    let net = |e: &S| e.get("net").map_or(String::new(), |n| nets.get(n.s(1)).cloned().unwrap_or_default());
    for e in root.l() {
        match e.tag() {
            "segment" => {
                let (a, b) = (e.get("start").unwrap(), e.get("end").unwrap());
                let mut on = [false; 4];
                if let Some(l) = layer(e.get("layer").unwrap().s(1)) { on[l] = true; }
                items.push(Item { net: net(e), on, g: vec![G::Cap(a.n(1), a.n(2), b.n(1), b.n(2), e.get("width").unwrap().n(1) / 2.0)],
                    at: (a.n(1), a.n(2)), drill: 0.0, name: "seg".into(), fp: String::new(), value: String::new(), tf: (0.0, 0.0, 0.0, 1.0), fab: vec![], via: false, solid: true });
            }
            "via" => {
                let a = e.get("at").unwrap();
                items.push(Item { net: net(e), on: [true; 4], g: vec![G::Disc(a.n(1), a.n(2), e.get("size").unwrap().n(1) / 2.0)],
                    at: (a.n(1), a.n(2)), drill: e.get("drill").unwrap().n(1), name: "via".into(), fp: String::new(), value: String::new(), tf: (0.0, 0.0, 0.0, 1.0), fab: vec![], via: true, solid: true });
            }
            "zone" => {
                let (Some(l), Some(cp)) = (e.get("layer").and_then(|l| layer(l.s(1))), e.get("connect_pads")) else { continue };
                let f = e.get("fill");
                let v = |t: &str| f.and_then(|f| f.get(t)).map_or(0.5, |g| g.n(1));
                zones.push(Zone { net: net(e), layer: l, clr: cp.get("clearance").map_or(0.2, |c| c.n(1)), solid: cp.s(1) == "yes",
                    gap: v("thermal_gap"), spoke: v("thermal_bridge_width"),
                    pts: e.get("polygon").unwrap().get("pts").unwrap().l()[1..].iter().map(|p| (p.n(1), p.n(2))).collect() });
            }
            "footprint" => {
                let at = e.get("at").unwrap();
                let rf = e.l().iter().find(|p| p.tag() == "property" && p.s(1) == "Reference").map_or("", |p| p.s(2));
                let (s, c) = (-at.n(3).to_radians()).sin_cos();
                let val = e.l().iter().find(|p| p.tag() == "property" && p.s(1) == "Value").map_or("", |p| p.s(2));
                if rf.starts_with("FAB") { items.push(Item { net: String::new(), on: [false; 4], g: vec![], at: (0.0, 0.0), drill: 0.0, name: rf.into(), fp: String::new(), value: val.into(), tf: (0.0, 0.0, 0.0, 1.0), fab: vec![], via: false, solid: true }); }
                // bar cut profile (bars are placed unrotated)
                let fab: Vec<G> = if !rf.starts_with("BB") { vec![] } else { e.l().iter().filter(|q| q.get("layer").map_or(false, |l| l.s(1) == "F.Fab")).filter_map(|q| match q.tag() {
                    "fp_rect" => { let (a, b) = (q.get("start").unwrap(), q.get("end").unwrap());
                        Some(G::Rect(at.n(1) + (a.n(1) + b.n(1)) / 2.0, at.n(2) + (a.n(2) + b.n(2)) / 2.0, (a.n(1) - b.n(1)).abs() / 2.0, (a.n(2) - b.n(2)).abs() / 2.0)) }
                    "fp_circle" => { let (a, b) = (q.get("center").unwrap(), q.get("end").unwrap());
                        Some(G::Disc(at.n(1) + a.n(1), at.n(2) + a.n(2), (a.n(1) - b.n(1)).hypot(a.n(2) - b.n(2)))) }
                    _ => None }).collect() };
                for p in e.l().iter().filter(|p| p.tag() == "pad") {
                    let mut on = [false; 4];
                    for l in &p.get("layers").unwrap().l()[1..] {
                        if l.a() == "*.Cu" { on = [true; 4]; } else if let Some(k) = layer(l.a()) { on[k] = true; }
                    }
                    if on == [false; 4] { continue; }
                    let (pa, sz) = (p.get("at").unwrap(), p.get("size").unwrap());
                    let (x, y) = (at.n(1) + pa.n(1) * c - pa.n(2) * s, at.n(2) + pa.n(1) * s + pa.n(2) * c);
                    let (ps, pc) = (-pa.n(3).to_radians()).sin_cos();
                    let rect = |x0: f64, y0: f64, x1: f64, y1: f64| {
                        let (mx, my, hx, hy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0, (y1 - y0) / 2.0);
                        G::Rect(x + mx * pc - my * ps, y + mx * ps + my * pc, (hx * pc).abs() + (hy * ps).abs(), (hx * ps).abs() + (hy * pc).abs())
                    };
                    let mut g = vec![if p.s(3) == "circle" { G::Disc(x, y, sz.n(1) / 2.0) }
                        else { rect(-sz.n(1) / 2.0, -sz.n(2) / 2.0, sz.n(1) / 2.0, sz.n(2) / 2.0) }];
                    for q in p.get("primitives").map_or(&[][..], |q| q.l()).iter().filter(|q| q.tag() == "gr_poly") {
                        let b = q.get("pts").unwrap().l()[1..].iter().fold((9e9, 9e9, -9e9, -9e9), |b: (f64, f64, f64, f64), p|
                            (b.0.min(p.n(1)), b.1.min(p.n(2)), b.2.max(p.n(1)), b.3.max(p.n(2))));
                        g.push(rect(b.0, b.1, b.2, b.3));
                    }
                    items.push(Item { net: net(p), on, g, at: (x, y), drill: p.get("drill").map_or(0.0, |d| d.n(1)),
                        name: format!("{}.{}", rf, p.s(1)), fp: e.s(1).into(), value: val.into(), tf: (at.n(1), at.n(2), s, c), fab: fab.clone(), via: false, solid: p.get("zone_connect").map_or(false, |z| z.n(1) == 2.0) });
                }
            }
            _ => {}
        }
    }
    (items, zones)
}

const NX: f64 = 110.0;
const NY: f64 = 66.0;
struct Grid { h: f64, w: usize, n: usize }
impl Grid {
    fn xy(&self, i: usize) -> (f64, f64) { (((i % self.w) as f64 + 0.5) * self.h, ((i / self.w) as f64 + 0.5) * self.h) }
    fn at(&self, x: f64, y: f64) -> usize { (y / self.h) as usize * self.w + (x / self.h) as usize }
    fn near(&self, g: &G, d: f64, mut f: impl FnMut(usize, f64)) {
        let b = g.bbox();
        let c = |v: f64, m: f64| (v / self.h).floor().clamp(0.0, m / self.h - 1.0) as usize;
        for iy in c(b.1 - d, NY)..=c(b.3 + d, NY) { for ix in c(b.0 - d, NX)..=c(b.2 + d, NX) {
            let i = iy * self.w + ix;
            let (x, y) = self.xy(i);
            let r = g.dist(x, y);
            if r <= d { f(i, r); }
        } }
    }
}
fn inside(p: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut c = false;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 { c = !c; }
    }
    c
}

struct Elem { a: &'static str, b: &'static str, r: f64 }
struct Case { title: String, nets: &'static [&'static str], src: &'static str, dst: &'static str, elems: Vec<Elem>, amps: [f64; 2] }

fn solve(items: &[Item], zones: &[Zone], h: f64, c: &Case, T: Th) -> (String, bool) {
    let g = Grid { h, w: (NX / h).round() as usize, n: (NX / h).round() as usize * (NY / h).round() as usize };
    let hm = h * 1e-3;
    let mut own = vec![0u8; 5 * g.n]; // 1 + net index
    for (ni, net) in c.nets.iter().enumerate() {
        let id = ni as u8 + 1;
        for z in zones.iter().filter(|z| z.net == *net) {
            let mut m = vec![false; g.n];
            for i in 0..g.n { let (x, y) = g.xy(i); m[i] = inside(&z.pts, x, y); }
            for it in items.iter().filter(|it| it.on[z.layer]) {
                if it.net != *net {
                    for q in &it.g { g.near(q, z.clr, |i, _| m[i] = false); }
                } else if !z.solid && !it.solid {
                    for q in &it.g { g.near(q, z.gap, |i, _| {
                        let (x, y) = g.xy(i);
                        if (x - it.at.0).abs() > z.spoke / 2.0 && (y - it.at.1).abs() > z.spoke / 2.0 { m[i] = false; }
                    }); }
                }
            }
            for i in 0..g.n { if m[i] { own[z.layer * g.n + i] = id; } }
        }
        for it in items.iter().filter(|it| it.net == *net) {
            for l in 0..4 { if it.on[l] { for q in &it.g { g.near(q, 0.0, |i, _| own[l * g.n + i] = id); } } }
            if it.fp.contains("Busbar") {
                for q in bar_shape(it) { g.near(&q.0, 0.0, |i, _| own[4 * g.n + i] = if q.1 { id } else { 0 }); }
            }
        }
    }
    for it in items.iter().filter(|it| !it.via && it.drill > 1.0) {
        g.near(&G::Disc(it.at.0, it.at.1, it.drill / 2.0), 0.0, |i, _| for l in 0..4 { own[l * g.n + i] = 0; });
    }
    let mut soldered = vec![false; g.n];
    for it in items.iter().filter(|it| it.fp.contains("Busbar")) { for q in &it.g { g.near(q, 0.0, |i, _| soldered[i] = true); } }
    // equipotential terminals
    let mut names: Vec<&str> = vec![c.src, c.dst];
    for e in &c.elems { names.push(e.a); names.push(e.b); }
    let ns = names.len();
    let mut id: Vec<u32> = (0..5 * g.n).map(|i| (ns + i) as u32).collect();
    for (k, nm) in names.iter().enumerate() {
        let its: Vec<&Item> = items.iter().filter(|it| it.name == *nm && !it.net.is_empty()).collect();
        assert!(!its.is_empty(), "no pad {}", nm);
        for it in its {
            if nm.starts_with('J') { // ring terminal: on the bar eye if there is one
                let mut top = false;
                g.near(&G::Disc(it.at.0, it.at.1, 5.0), 0.0, |i, _| {
                    let (x, y) = g.xy(i);
                    if own[4 * g.n + i] > 0 && (x - it.at.0).hypot(y - it.at.1) > 2.65 { id[4 * g.n + i] = k as u32; top = true; }
                });
                if top { continue; }
            }
            let shunt = nm.starts_with('R');
            for q in &it.g { g.near(q, 0.0, |i, _| {
                let (x, y) = g.xy(i);
                let along = ((x - it.tf.0) * it.tf.3 + (y - it.tf.1) * it.tf.2).abs();
                if own[i] > 0 && (!shunt || (along > 2.4 && along < 3.15)) { id[i] = k as u32; }
            }); }
        }
    }
    // edges: (node, node, conductance, kind) kind 0..4 = sheet on that layer, 5 via, 6 solder, 7 element, 8 lug barrel
    let mut e: Vec<(u32, u32, f64, u8, u8)> = vec![];
    for l in 0..5 { for i in 0..g.n {
        let a = l * g.n + i;
        if own[a] == 0 { continue; }
        for b in [if i % g.w + 1 < g.w { a + 1 } else { a }, if i + g.w < g.n { a + g.w } else { a }] {
            if b != a && own[b] == own[a] && id[a] != id[b] { e.push((id[a], id[b], T[l] / RHO, l as u8, own[a])); }
        }
        if l == 4 && own[i] == own[a] && soldered[i] && id[a] != id[i] { e.push((id[a], id[i], SOLDER_FILL * hm * hm / (SOLDER.0 * SOLDER.1), 6, own[a])); }
    } }
    let mut via_edges: Vec<(usize, (f64, f64))> = vec![];
    for it in items.iter().filter(|it| it.drill > 0.0) {
        let Some(ni) = c.nets.iter().position(|n| *n == it.net) else { continue };
        let ring: Vec<usize> = if it.via { vec![g.at(it.at.0, it.at.1)] } else {
            let mut v = vec![];
            g.near(&G::Disc(it.at.0, it.at.1, it.drill / 2.0), 1.5 * h, |i, r| if r > 0.0 { v.push(i); });
            v
        };
        let area = std::f64::consts::PI * it.drill * 1e-3 * PLATING / ring.len() as f64;
        for i in ring {
            let ls: Vec<usize> = (0..4).filter(|l| own[l * g.n + i] == ni as u8 + 1).collect();
            for w in ls.windows(2) {
                let len: f64 = GAP[w[0]..w[1]].iter().sum();
                if it.via { via_edges.push((e.len(), it.at)); }
                e.push((id[w[0] * g.n + i], id[w[1] * g.n + i], area / (RHO * len), if it.via { 5 } else { 8 }, ni as u8 + 1));
            }
        }
    }
    for (k, el) in c.elems.iter().enumerate() { e.push((2 + 2 * k as u32, 3 + 2 * k as u32, 1.0 / el.r, 7, 0)); }
    // keep what the source reaches, renumber
    let tot = ns + 5 * g.n;
    let mut uf: Vec<u32> = (0..tot as u32).collect();
    fn find(u: &mut [u32], mut x: u32) -> u32 { while u[x as usize] != x { u[x as usize] = u[u[x as usize] as usize]; x = u[x as usize]; } x }
    for q in &e { let (a, b) = (find(&mut uf, q.0), find(&mut uf, q.1)); uf[a as usize] = b; }
    let r0 = find(&mut uf, 0);
    if find(&mut uf, 1) != r0 { return (format!("### {}\nOPEN: {} does not reach {}\n", c.title, c.src, c.dst), false); }
    let mut map = vec![u32::MAX; tot];
    let mut n = 0u32;
    for i in 0..tot { if find(&mut uf, i as u32) == r0 { map[i] = n; n += 1; } }
    let live: Vec<usize> = (0..e.len()).filter(|&k| map[e[k].0 as usize] != u32::MAX).collect();
    let n = n as usize;
    let (src, dst) = (map[0] as usize, map[1] as usize);
    // CSR + Jacobi CG, dst grounded, 1 A in at src
    let mut ptr = vec![0usize; n + 1];
    let ends: Vec<(usize, usize, f64)> = live.iter().map(|&k| (map[e[k].0 as usize] as usize, map[e[k].1 as usize] as usize, e[k].2)).collect();
    for q in &ends { ptr[q.0 + 1] += 1; ptr[q.1 + 1] += 1; }
    for i in 0..n { ptr[i + 1] += ptr[i]; }
    let (mut fill, mut col, mut val, mut dg) = (ptr.clone(), vec![0u32; 2 * ends.len()], vec![0f64; 2 * ends.len()], vec![0f64; n]);
    for &(a, b, w) in &ends { for (p, q) in [(a, b), (b, a)] { col[fill[p]] = q as u32; val[fill[p]] = w; fill[p] += 1; dg[p] += w; } }
    let (mut v, mut r, mut p, mut ap) = (vec![0f64; n], vec![0f64; n], vec![0f64; n], vec![0f64; n]);
    r[src] = 1.0;
    let mut rz = 1.0 / dg[src];
    p[src] = rz;
    let (rz0, mut its) = (rz, 0);
    while rz > rz0 * 1e-15 && its < 60000 {
        let mut pap = 0.0;
        for i in 0..n {
            if i == dst { ap[i] = 0.0; continue; }
            let mut s = dg[i] * p[i];
            for k in ptr[i]..ptr[i + 1] { s -= val[k] * p[col[k] as usize]; }
            ap[i] = s; pap += s * p[i];
        }
        let a = rz / pap;
        let mut nz = 0.0;
        for i in 0..n { v[i] += a * p[i]; r[i] -= a * ap[i]; if i != dst { nz += r[i] * r[i] / dg[i]; } }
        let b = nz / rz; rz = nz; its += 1;
        for i in 0..n { p[i] = if i == dst { 0.0 } else { r[i] / dg[i] + b * p[i] }; }
    }
    let vn = |x: u32| v[map[x as usize] as usize];
    // loss at 1 A per (net, kind) = resistance contribution
    let mut loss: HashMap<(u8, u8), f64> = HashMap::new();
    for &k in &live { let q = &e[k]; *loss.entry((q.4, q.3)).or_default() += q.2 * (vn(q.0) - vn(q.1)).powi(2); }
    let total: f64 = loss.values().sum();
    let mut o = format!("### {}\ntotal R = {:.4} mOhm (energy check {:.4}), {} nodes, {} iterations\n", c.title, v[src] * 1e3, total * 1e3, n, its);
    o += "net | R copper mOhm (F/In1/In2/B/bar/solder/via/lug) | drop mV @cont/@peak | W @cont/@peak | neck mm2 | = mm of 1 oz | A/mm2 @cont/@peak | neck at | peak A/mm2 over 1 mm square @cont | max via A @cont | V mV @cont/@peak | dT bound K @cont/@peak\n";
    let mut ok = true;
    for (ni, net) in c.nets.iter().enumerate() {
        let k = ni as u8 + 1;
        let part = |t: u8| loss.get(&(k, t)).copied().unwrap_or(0.0);
        let rs: f64 = (0..=8).map(part).sum();
        // worst neck: min cut (copper area, mm2) between the terminals where current enters and leaves this net
        let term = |x: &str| items.iter().find(|it| it.name == x && !it.net.is_empty()).map_or(false, |it| it.net == *net);
        let mut nin: Vec<u32> = c.elems.iter().enumerate().filter(|(_, el)| term(el.b)).map(|(k, _)| 3 + 2 * k as u32).collect();
        let mut nout: Vec<u32> = c.elems.iter().enumerate().filter(|(_, el)| term(el.a)).map(|(k, _)| 2 + 2 * k as u32).collect();
        if term(c.src) { nin.push(0); }
        if term(c.dst) { nout.push(1); }
        let caps: Vec<(usize, usize, i64)> = live.iter().filter(|&&j| e[j].4 == k).map(|&j| {
            let q = &e[j];
            let mm2 = match q.3 { 5 => std::f64::consts::PI * 0.2 * PLATING * 1e3, 8 => q.2 * RHO * GAP[0] * 1e6, 6 => h * h * SOLDER_FILL, l => T[l as usize] * 1e3 * h };
            (map[q.0 as usize] as usize, map[q.1 as usize] as usize, (mm2 * 1e7) as i64)
        }).collect();
        let (cut, side) = min_cut(n, &caps, &nin.iter().map(|&x| map[x as usize] as usize).collect::<Vec<_>>(), &nout.iter().map(|&x| map[x as usize] as usize).collect::<Vec<_>>());
        let mm2 = cut as f64 * 1e-7;
        let volts = |xs: &[u32]| xs.iter().map(|&x| vn(x)).fold((f64::MAX, f64::MIN), |a, b| (a.0.min(b), a.1.max(b)));
        let dv = volts(&nin).1 - volts(&nout).0;
        let mut w = (1e-30, 0.0, 0.0, [0.0; 5]);
        // local density: |J| averaged over 1 mm squares of copper, worst square
        let mut sq: HashMap<(usize, usize, usize), (f64, f64)> = HashMap::new();
        for l in 0..5 { for i in 0..g.n {
            let a = l * g.n + i;
            if own[a] != k || map[id[a] as usize] == u32::MAX { continue; }
            let va = vn(id[a]);
            let (x, y) = g.xy(i);
            let mut s2 = 0.0;
            for (ok, b) in [(i % g.w + 1 < g.w, a + 1), (i % g.w > 0, a.wrapping_sub(1)), (i + g.w < g.n, a + g.w), (i >= g.w, a.wrapping_sub(g.w))] {
                if ok && own[b] == k {
                    s2 += (vn(id[b]) - va).powi(2) / 2.0;
                    if side[map[id[a] as usize] as usize] && !side[map[id[b] as usize] as usize] {
                        let m = T[l] * 1e3 * h; w.0 += m; w.1 += m * x; w.2 += m * y; w.3[l] += m;
                    }
                }
            }
            let s = sq.entry((l, x as usize, y as usize)).or_default();
            s.0 += s2.sqrt() / hm / RHO * 1e-6; s.1 += 1.0;
        } }
        let full = 0.5 / (h * h);
        let pk = sq.iter().filter(|(_, s)| s.1 > full).map(|(q, s)| (s.0 / s.1, *q)).fold((0.0, (0, 0, 0)), |a, b| if b.0 > a.0 { b } else { a });
        let mv = via_edges.iter().filter(|(q, _)| e[*q].4 == k && map[e[*q].0 as usize] != u32::MAX)
            .map(|(q, at)| (e[*q].2 * (vn(e[*q].0) - vn(e[*q].1)).abs(), *at)).fold((0.0, (0.0, 0.0)), |a: (f64, (f64, f64)), b| if b.0 > a.0 { b } else { a });
        let [ic, ip] = c.amps;
        let dt = [ic, ip].map(|i| (dv * i).powi(2) / (8.0 * RHO * KAPPA));
        let pass = dt[0] <= LIMIT_K[0] && dt[1] <= LIMIT_K[1];
        ok &= pass;
        o += &format!("{} | {:.4} ({}) | {:.1}/{:.1} | {:.2}/{:.2} | {:.3} | {:.1} | {:.0}/{:.0} | ({:.1},{:.1}) F{:.0}% bar{:.0}% | {:.0} at L{} ({},{}) | {:.2} at ({:.1},{:.1}) | {:.1}/{:.1} | {:.1}/{:.1} {}\n",
            net, rs * 1e3, [0u8, 1, 2, 3, 4, 6, 5, 8].iter().map(|&t| format!("{:.4}", part(t) * 1e3)).collect::<Vec<_>>().join("/"),
            rs * ic * 1e3, rs * ip * 1e3, rs * ic * ic, rs * ip * ip, mm2, mm2 / 0.035, ic / mm2, ip / mm2,
            w.1 / w.0, w.2 / w.0, w.3[0] / w.0 * 100.0, w.3[4] / w.0 * 100.0, pk.0 * ic, pk.1 .0, pk.1 .1, pk.1 .2, mv.0 * ic, mv.1 .0, mv.1 .1, dv * ic * 1e3, dv * ip * 1e3, dt[0], dt[1], if pass { "ok" } else { "FAIL" });
    }
    let share: Vec<String> = c.elems.iter().enumerate().map(|(k, el)| {
        let i = (vn(2 + 2 * k as u32) - vn(3 + 2 * k as u32)).abs() / el.r;
        format!("{} {:.1}%", el.a, i * 100.0)
    }).collect();
    (o + &format!("parts: {:.4} mOhm, {:.2}/{:.2} W; sharing: {}\n", loss.get(&(0, 7)).unwrap_or(&0.0) * 1e3,
        loss.get(&(0, 7)).unwrap_or(&0.0) * c.amps[0].powi(2), loss.get(&(0, 7)).unwrap_or(&0.0) * c.amps[1].powi(2), share.join(", ")), ok)
}

// Bar cut profile: (shape, metal?) in paint order. Boards from before the eye bars: a 4 mm bar on the land.
fn bar_shape(it: &Item) -> Vec<(G, bool)> {
    if it.fab.len() >= 3 { return it.fab.iter().enumerate().map(|(k, q)| (q.clone(), k < 2)).collect(); }
    if let G::Rect(x, y, hx, _) = it.g[0] { vec![(G::Rect(x, y, hx, 2.0), true)] } else { vec![] }
}

// Closest exposed copper (component and lug pads, F.Cu) of another net to each bar and ring terminal.
fn spacing(items: &[Item]) -> (String, bool) {
    let (mut o, mut ok) = (String::from("### bare-metal spacing on the top side, mm\n"), true);
    let mut metal: Vec<(String, String, Vec<G>)> = vec![];
    for it in items.iter().filter(|it| it.fp.contains("Busbar")) { metal.push((it.name.replace(".1", ""), it.net.clone(), bar_shape(it).into_iter().filter(|q| q.1).map(|q| q.0).collect())); }
    for it in items.iter().filter(|it| it.fp.contains("M5_Lug")) { metal.push((format!("ring {} OD10", it.name), it.net.clone(), vec![G::Disc(it.at.0, it.at.1, 5.0)])); }
    let gap = |a: &[G], b: &[G]| { let mut m = f64::MAX; for p in a { let q = p.bbox(); let (nx, ny) = (((q.2 - q.0) / 0.05) as i32, ((q.3 - q.1) / 0.05) as i32);
        for i in 0..=nx { for j in 0..=ny { if i > 0 && i < nx && j > 0 && j < ny && matches!(p, G::Rect(..)) { continue; }
            let (x, y) = (q.0 + i as f64 * 0.05, q.1 + j as f64 * 0.05);
            if p.dist(x, y) > 0.0 { continue; }
            for r in b { m = m.min(r.dist(x, y)); } } } } m };
    for (n, net, g) in &metal {
        let mut v: Vec<(f64, String)> = items.iter().filter(|p| p.on[0] && !p.via && p.name != "seg" && p.net != *net && !p.net.is_empty()).map(|p| (gap(g, &p.g), format!("{} {}", p.name, p.net))).collect();
        v.extend(metal.iter().filter(|m| m.1 != *net).map(|m| (gap(g, &m.2), format!("{} {}", m.0, m.1))));
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        // gate pads sit within the gate-source voltage (< 20 V) of the bar; shunt sense pads within millivolts of theirs
        let low = |s: &str| s.contains("_G") && !s.contains("CAN_GND") || s.contains(" SH");
        let worst = v.iter().find(|q| !low(&q.1)).unwrap();
        let pass = worst.0 >= SPACING; ok &= pass;
        o += &format!("{} {} | {:.2} to {} {} | low-voltage: {:.2} to {}\n", n, net, worst.0, worst.1, if pass { "ok" } else { "FAIL" }, v.iter().find(|q| low(&q.1)).unwrap().0, v.iter().find(|q| low(&q.1)).unwrap().1);
    }
    (o, ok)
}

// Dinic, undirected edges; returns the cut value and the source side
fn min_cut(n: usize, caps: &[(usize, usize, i64)], src: &[usize], dst: &[usize]) -> (i64, Vec<bool>) {
    let (s, t, m) = (n, n + 1, n + 2);
    let mut es: Vec<(usize, usize, i64)> = caps.to_vec();
    es.extend(src.iter().map(|&x| (s, x, i64::MAX / 8)));
    es.extend(dst.iter().map(|&x| (x, t, i64::MAX / 8)));
    let mut ptr = vec![0usize; m + 1];
    for q in &es { ptr[q.0 + 1] += 1; ptr[q.1 + 1] += 1; }
    for i in 0..m { ptr[i + 1] += ptr[i]; }
    let (mut f, mut to, mut cap, mut rev) = (ptr.clone(), vec![0usize; 2 * es.len()], vec![0i64; 2 * es.len()], vec![0usize; 2 * es.len()]);
    for &(a, b, c) in &es { let (i, j) = (f[a], f[b] + (a == b) as usize); f[a] += 1; f[b] += 1; to[i] = b; to[j] = a; cap[i] = c; cap[j] = c; rev[i] = j; rev[j] = i; }
    let mut flow = 0;
    loop {
        let mut lv = vec![u32::MAX; m];
        lv[s] = 0;
        let mut q = std::collections::VecDeque::from([s]);
        while let Some(u) = q.pop_front() { for k in ptr[u]..ptr[u + 1] { if cap[k] > 0 && lv[to[k]] == u32::MAX { lv[to[k]] = lv[u] + 1; q.push_back(to[k]); } } }
        if lv[t] == u32::MAX { return (flow, lv[..n].iter().map(|&l| l != u32::MAX).collect()); }
        let mut it = ptr.clone();
        let mut path: Vec<usize> = vec![];
        let mut u = s;
        loop {
            if u == t {
                let d = path.iter().map(|&k| cap[k]).min().unwrap();
                for &k in &path { cap[k] -= d; cap[rev[k]] += d; }
                flow += d;
                let z = path.iter().position(|&k| cap[k] == 0).unwrap();
                u = to[rev[path[z]]];
                path.truncate(z);
                continue;
            }
            while it[u] < ptr[u + 1] && !(cap[it[u]] > 0 && lv[to[it[u]]] == lv[u].wrapping_add(1)) { it[u] += 1; }
            if it[u] < ptr[u + 1] { path.push(it[u]); u = to[it[u]]; }
            else if let Some(k) = path.pop() { u = to[rev[k]]; it[u] += 1; }
            else { break; }
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let h: f64 = a.get(2).map_or(0.1, |s| s.parse().unwrap());
    let (items, zones) = load(&a[1]);
    let num = |s: &str, k: &str| s.split(k).nth(1).and_then(|r| r.split(|c: char| !(c.is_ascii_digit() || c == '.')).next()).and_then(|r| r.parse::<f64>().ok());
    let val = |n: &str| items.iter().find(|it| it.name == n).map(|it| it.value.clone()).unwrap_or_default();
    let (fab, bb) = (val("FAB1"), val("BB1.1"));
    let known = !fab.is_empty();
    let t = |k: &str, d: f64| if known { num(&fab, k).unwrap_or_else(|| panic!("FAB1 has no {}", k)) } else { d } * 1e-6;
    let th: Th = [t("F.Cu=", 35.0), t("In1.Cu=", 70.0), t("In2.Cu=", 70.0), t("B.Cu=", 35.0), num(&bb, "t=").unwrap_or(2.0) * 1e-3];
    println!("{} | cell {} mm | copper 80 C | um {:?}{} | bar {} mm | solder fill {} | limit dT {:?} K", a[1], h, [0, 1, 2, 3].map(|k| (th[k] * 1e6).round()), if known { "" } else { " (defaults: board states none)" }, th[4] * 1e3, SOLDER_FILL, LIMIT_K);
    let f = |a, b| Elem { a, b, r: RDS };
    let s = |a, b| Elem { a, b, r: SHUNT };
    const POS: &[&str] = &["B_FUSED", "FET_MID", "PACK_POS"];
    let sh = |n: &str| -> &'static str { let four = items.iter().any(|it| it.name == format!("{}.4", n)); match (n, four) { ("R2", true) => "R2.4", ("R2", false) => "R2.2", (_, true) => "R3.4", _ => "R3.2" } };
    const NEG: &[&str] = &["B_NEG", "PACK_NEG"];
    let case = |t: &str, nets, src, dst, elems, amps: [f64; 2]| Case { title: format!("{} {} A / {} A", t, amps[0], amps[1]), nets, src, dst, elems, amps };
    let cases = vec![
        case("max positive", POS, "J1.1", "J3.1", vec![f("Q1.2", "Q1.3"), f("Q2.2", "Q2.3"), f("Q3.2", "Q3.3"), f("Q4.2", "Q4.3"),
            f("Q5.3", "Q5.2"), f("Q6.3", "Q6.2"), f("Q7.3", "Q7.2"), f("Q8.3", "Q8.2")], [100.0, 250.0]),
        case("max return", NEG, "J5.1", "J5.2", vec![s("R2.1", sh("R2")), s("R3.1", sh("R3"))], [100.0, 250.0]),
        case("pro positive", POS, "J1.1", "J3.1", vec![f("Q1.2", "Q1.3"), f("Q2.2", "Q2.3"), f("Q5.3", "Q5.2"), f("Q6.3", "Q6.2")], [60.0, 150.0]),
        case("pro return", NEG, "J5.1", "J5.2", vec![s("R2.1", sh("R2")), s("R3.1", sh("R3"))], [60.0, 150.0]),
    ];
    let out: Vec<(String, bool)> = std::thread::scope(|sc| {
        let hs: Vec<_> = cases.iter().map(|c| { let (i, z) = (&items, &zones); sc.spawn(move || solve(i, z, h, c, th)) }).collect();
        hs.into_iter().map(|t| t.join().unwrap()).collect()
    });
    let sp = spacing(&items);
    let ok = out.iter().all(|t| t.1) && sp.1;
    for t in out.iter().chain([&sp]) { println!("\n{}", t.0); }
    println!("POWER RESULT: {}", if ok { "PASS" } else { "FAIL" });
    if !ok { std::process::exit(1); }
}
