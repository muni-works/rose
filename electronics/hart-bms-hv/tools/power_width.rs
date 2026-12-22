// Every power net wide enough for its current, all the way between the pads that carry it.
//   power_width board.loon board.kicad_pcb      (or ./build.sh width / fill) exits 1 on a FAIL. Zones must be filled in the board file.
// The loon says which nets carry current:
//   [let power-copper-oz #[2.0 1.0 1.0 2.0]]                  F.Cu, In1.Cu, In2.Cu, B.Cu
//   [let power-nets #[ #["NET" amps "J3.1" "Q2.1"] ... ]]     every pad listed must be joined by wide copper
//   [let not-power  #["NET" ...]]                             looked at, and carries no real current
// Any net on a fuse, inductor, busbar, transistor, connector or shunt-size resistor must be in one of the two
// lists, so a new power net can't be forgotten.
//
// Width comes from IPC-2221 at RISE kelvin, per layer. Copper narrower than that is removed (what is left is
// where a disc of that width fits), then the pads must still be joined. Layers join through vias, one per
// AMPS_PER_VIA. Thin taps to a chip on the same net are fine: they just don't count.
use std::collections::{BTreeMap, BTreeSet};

const RISE: f64 = 30.0;
const AMPS_PER_VIA: f64 = 1.0;
const H: f64 = 0.05; // raster cell, mm
const LAYERS: [&str; 4] = ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"];
const POWER_REFS: [&str; 5] = ["F", "L", "BB", "Q", "J"];

enum S { A(String), L(Vec<S>) }
impl S {
    fn l(&self) -> &[S] { if let S::L(v) = self { v } else { &[] } }
    fn a(&self) -> &str { if let S::A(s) = self { s } else { "" } }
    fn tag(&self) -> &str { self.l().first().map_or("", |s| s.a()) }
    fn get(&self, t: &str) -> Option<&S> { self.l().iter().find(|s| s.tag() == t) }
    fn all<'a>(&'a self, t: &'a str) -> impl Iterator<Item = &'a S> { self.l().iter().filter(move |s| s.tag() == t) }
    fn s(&self, i: usize) -> &str { self.l().get(i).map_or("", |s| s.a()) }
    fn n(&self, i: usize) -> f64 { self.s(i).parse().unwrap_or(0.0) }
}
/// KiCad files and the loon alike: brackets of any kind nest, `;` starts a comment in the loon only.
fn parse(t: &str, loon: bool) -> S {
    let b = t.as_bytes();
    let (mut st, mut i): (Vec<Vec<S>>, usize) = (vec![vec![]], 0);
    while i < b.len() {
        match b[i] {
            b'(' | b'[' => { st.push(vec![]); i += 1; }
            b')' | b']' => { let v = st.pop().expect("brackets"); st.last_mut().expect("brackets").push(S::L(v)); i += 1; }
            b';' if loon => while i < b.len() && b[i] != b'\n' { i += 1; },
            b'#' if loon => i += 1,
            b'"' => { let s = i + 1; i = s; while b[i] != b'"' { if b[i] == b'\\' { i += 1; } i += 1; } st.last_mut().unwrap().push(S::A(t[s..i].into())); i += 1; }
            c if c.is_ascii_whitespace() => i += 1,
            _ => { let s = i; while i < b.len() && !b" \t\r\n()[]\"".contains(&b[i]) { i += 1; } st.last_mut().unwrap().push(S::A(t[s..i].into())); }
        }
    }
    S::L(st.pop().unwrap())
}

/// Width in mm that carries `amps` on a layer (IPC-2221: I = k dT^0.44 A^0.725, A in square mils).
fn width(amps: f64, oz: f64, outer: bool) -> f64 {
    let k = if outer { 0.048 } else { 0.024 };
    (amps / (k * RISE.powf(0.44))).powf(1.0 / 0.725) / (oz * 1.378) * 0.0254
}

struct Pad { name: String, net: String, layers: [bool; 4], x: f64, y: f64, w: f64, h: f64, rot: f64, round: bool }
impl Pad {
    fn has(&self, x: f64, y: f64) -> bool {
        let (dx, dy, (s, c)) = (x - self.x, y - self.y, self.rot.to_radians().sin_cos());
        let (u, v) = (dx * c - dy * s, dx * s + dy * c);
        if self.round { u.hypot(v) <= self.w / 2.0 } else { u.abs() <= self.w / 2.0 && v.abs() <= self.h / 2.0 }
    }
}

struct Grid { x0: f64, y0: f64, w: usize, h: usize }
impl Grid {
    fn at(&self, i: usize) -> (f64, f64) { (self.x0 + ((i % self.w) as f64 + 0.5) * H, self.y0 + ((i / self.w) as f64 + 0.5) * H) }
    fn cells(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> impl Iterator<Item = usize> + '_ {
        let c = |v: f64, o: f64, n: usize| (((v - o) / H).floor().max(0.0) as usize).min(n - 1);
        let (a, b, p, q) = (c(x0, self.x0, self.w), c(x1, self.x0, self.w), c(y0, self.y0, self.h), c(y1, self.y0, self.h));
        (p..=q).flat_map(move |y| (a..=b).map(move |x| y * self.w + x))
    }
    fn poly(&self, p: &[(f64, f64)], m: &mut [bool]) {
        for iy in 0..self.h {
            let y = self.y0 + (iy as f64 + 0.5) * H;
            let mut x: Vec<f64> = (0..p.len()).filter_map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); ((a.1 > y) != (b.1 > y)).then(|| (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0) }).collect();
            x.sort_by(|a, b| a.total_cmp(b));
            for q in x.chunks_exact(2) {
                let (a, b) = ((((q[0] - self.x0) / H - 0.5).ceil().max(0.0)) as usize, ((q[1] - self.x0) / H - 0.5).floor());
                if b >= 0.0 { for ix in a..=(b as usize).min(self.w - 1) { m[iy * self.w + ix] = true; } }
            }
        }
    }
    /// Distance in cells from each cell to the nearest one where `m` equals `to` (Felzenszwalb, exact).
    fn dist2(&self, m: &[bool], to: bool) -> Vec<f64> {
        let mut d: Vec<f64> = m.iter().map(|&v| if v == to { 0.0 } else { 1e12 }).collect();
        let pass = |d: &mut [f64], start: usize, step: usize, n: usize| {
            let f: Vec<f64> = (0..n).map(|i| d[start + i * step]).collect();
            let (mut v, mut z, mut k) = (vec![0usize; n], vec![0.0; n + 1], 0usize);
            z[0] = f64::NEG_INFINITY; z[1] = f64::INFINITY;
            for q in 1..n {
                loop {
                    let p = v[k];
                    let s = ((f[q] + (q * q) as f64) - (f[p] + (p * p) as f64)) / (2 * (q - p)) as f64;
                    if s <= z[k] && k > 0 { k -= 1; continue; }
                    k += 1; v[k] = q; z[k] = s; z[k + 1] = f64::INFINITY;
                    break;
                }
            }
            k = 0;
            for q in 0..n { while z[k + 1] < q as f64 { k += 1; } let p = v[k]; d[start + q * step] = (q as f64 - p as f64).powi(2) + f[p]; }
        };
        for x in 0..self.w { pass(&mut d, x, self.w, self.h); }
        for y in 0..self.h { pass(&mut d, y * self.w, 1, self.w); }
        d
    }
    /// Keep only the copper a disc of `mm` diameter can reach.
    fn open(&self, m: &[bool], mm: f64) -> Vec<bool> {
        let r = (mm / 2.0 / H - 1.0).max(0.0); // one cell of slack for the raster
        let core: Vec<bool> = self.dist2(m, false).iter().map(|&d| d > r * r).collect();
        if !core.iter().any(|&c| c) { return core; }
        self.dist2(&core, true).iter().zip(m).map(|(&d, &c)| c && d <= (r + 1.0) * (r + 1.0)).collect()
    }
}

fn root(p: &mut [usize], mut i: usize) -> usize { while p[i] != i { p[i] = p[p[i]]; i = p[i]; } i }

fn main() {
    let read = |i| { let f = std::env::args().nth(i).expect("usage: power_width board.loon board.kicad_pcb"); std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("{f}: {e}")) };
    let bad = check(&read(1), &read(2));
    println!("WIDTH RESULT: {} ({bad} findings)", if bad == 0 { "PASS" } else { "FAIL" });
    if bad > 0 { std::process::exit(1); }
}

/// Number of findings.
fn check(loon: &str, pcb: &str) -> usize {
    let loon = parse(loon, true);
    let pcb = parse(pcb, false);
    let pcb = &pcb.l()[0];
    let decl = |name: &str| loon.all("let").find(|l| l.s(1) == name).and_then(|l| l.l().get(2)).unwrap_or_else(|| panic!("no [let {name} ...] in the loon"));
    let oz: Vec<f64> = decl("power-copper-oz").l().iter().map(|v| v.a().parse().expect("oz")).collect();
    let power = decl("power-nets").l();
    let quiet: BTreeSet<&str> = decl("not-power").l().iter().map(|v| v.a()).collect();

    let ids: BTreeMap<&str, &str> = pcb.all("net").map(|e| (e.s(1), e.s(2))).collect();
    let net = |e: &S| e.get("net").map_or(String::new(), |n| if n.l().len() > 2 { n.s(2).into() } else { ids.get(n.s(1)).unwrap_or(&n.s(1)).to_string() });
    let on = |e: &S| { let mut r = [false; 4]; for l in e.get("layers").or(e.get("layer")).map_or(&[][..], |l| &l.l()[1..]) { for k in 0..4 { r[k] |= l.a() == LAYERS[k] || l.a() == "*.Cu"; } } r };

    let mut pads = vec![];
    for f in pcb.all("footprint") {
        let r = f.all("property").find(|p| p.s(1) == "Reference").map_or("?", |p| p.s(2));
        let a = f.get("at").expect("at");
        let (s, c) = a.n(3).to_radians().sin_cos();
        for p in f.all("pad") {
            let (q, z) = (p.get("at").expect("pad at"), p.get("size").expect("pad size"));
            pads.push(Pad { name: format!("{r}.{}", p.s(1)), net: net(p), layers: on(p), x: a.n(1) + q.n(1) * c + q.n(2) * s, y: a.n(2) - q.n(1) * s + q.n(2) * c, w: z.n(1), h: z.n(2), rot: q.n(3), round: p.s(3) == "circle" });
        }
    }
    let mut bad = 0;

    // 1. every net that could carry power has been looked at
    let mut seen = BTreeMap::<&str, BTreeSet<&str>>::new();
    for p in &pads {
        let r = p.name.split('.').next().unwrap();
        let kind = r.trim_end_matches(|c: char| c.is_ascii_digit());
        let shunt = kind == "R" && p.w.min(p.h) >= 1.0 && p.w.max(p.h) >= 1.7;
        if !p.net.is_empty() && (POWER_REFS.contains(&kind) || shunt) { seen.entry(&p.net).or_default().insert(&p.name); }
    }
    let listed: BTreeSet<&str> = power.iter().map(|p| p.s(0)).collect();
    for (n, on) in &seen {
        if !listed.contains(n) && !quiet.contains(n) { println!("FAIL {n}: in neither power-nets nor not-power (on {on:?})"); bad += 1; }
        if listed.contains(n) && quiet.contains(n) { println!("FAIL {n}: in both lists"); bad += 1; }
    }

    // 2. each one is wide enough between its pads
    let pts: Vec<(f64, f64)> = pads.iter().map(|p| (p.x, p.y)).collect();
    let lim = |f: fn(f64, f64) -> f64, k: fn(&(f64, f64)) -> f64, o: f64| pts.iter().map(k).fold(o, f);
    let (x0, y0) = (lim(f64::min, |p| p.0, 1e9) - 8.0, lim(f64::min, |p| p.1, 1e9) - 8.0);
    let g = Grid { x0, y0, w: ((lim(f64::max, |p| p.0, -1e9) + 8.0 - x0) / H) as usize, h: ((lim(f64::max, |p| p.1, -1e9) + 8.0 - y0) / H) as usize };
    println!("net | A | mm needed F/In1/In2/B | thinnest track | result");
    for d in power {
        let (name, amps) = (d.s(0), d.n(1));
        let want: Vec<&str> = d.l()[2..].iter().map(|p| p.a()).collect();
        let need: Vec<f64> = (0..4).map(|k| width(amps, oz[k], k == 0 || k == 3)).collect();
        let mine: Vec<&Pad> = pads.iter().filter(|p| p.net == name).collect();
        let mut cu = vec![vec![false; g.w * g.h]; 4];
        let mut thin = f64::INFINITY;
        for t in pcb.all("segment").filter(|t| net(t) == name) {
            let (a, b, r) = (t.get("start").unwrap(), t.get("end").unwrap(), t.get("width").unwrap().n(1) / 2.0);
            thin = thin.min(2.0 * r);
            let (ax, ay, dx, dy) = (a.n(1), a.n(2), b.n(1) - a.n(1), b.n(2) - a.n(2));
            let l2 = dx * dx + dy * dy;
            for k in (0..4).filter(|&k| on(t)[k]) {
                for i in g.cells(ax.min(ax + dx) - r, ay.min(ay + dy) - r, ax.max(ax + dx) + r, ay.max(ay + dy) + r) {
                    let (x, y) = g.at(i);
                    let u = if l2 > 0.0 { (((x - ax) * dx + (y - ay) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
                    if (x - ax - u * dx).hypot(y - ay - u * dy) <= r { cu[k][i] = true; }
                }
            }
        }
        for z in pcb.all("zone").filter(|z| z.get("keepout").is_none() && (net(z) == name || z.get("net_name").is_some_and(|n| n.s(1) == name))) {
            for f in z.all("filled_polygon") {
                let p: Vec<(f64, f64)> = f.get("pts").unwrap().all("xy").map(|q| (q.n(1), q.n(2))).collect();
                for k in 0..4 { if f.get("layer").is_some_and(|l| l.s(1) == LAYERS[k]) { g.poly(&p, &mut cu[k]); } }
            }
        }
        let area = |p: &Pad| { let r = p.w.hypot(p.h) / 2.0; g.cells(p.x - r, p.y - r, p.x + r, p.y + r).filter(|&i| { let (x, y) = g.at(i); p.has(x, y) }).collect::<Vec<_>>() };
        for p in &mine { for k in (0..4).filter(|&k| p.layers[k]) { for i in area(p) { cu[k][i] = true; } } }
        // wide copper, plus every pad as it is: a pad may be narrower than the copper that feeds it
        let wide: Vec<Vec<bool>> = (0..4).map(|k| {
            let mut w = g.open(&cu[k], need[k]);
            for p in mine.iter().filter(|p| p.layers[k]) { for i in area(p) { w[i] = true; } }
            w
        }).collect();
        let n = g.w * g.h;
        let mut id = vec![usize::MAX; 4 * n];
        let mut parts = 0;
        for s in 0..4 * n {
            if !wide[s / n][s % n] || id[s] != usize::MAX { continue; }
            let mut st = vec![s];
            id[s] = parts;
            while let Some(i) = st.pop() {
                let (k, x, y) = (i / n, i % n % g.w, i % n / g.w);
                for (ok, j) in [(x > 0, i.wrapping_sub(1)), (x + 1 < g.w, i + 1), (y > 0, i.wrapping_sub(g.w)), (y + 1 < g.h, i + g.w)] { if ok && wide[k][j % n] && id[j] == usize::MAX { id[j] = parts; st.push(j); } }
            }
            parts += 1;
        }
        let mut up: Vec<usize> = (0..parts).collect();
        // a through pad joins every layer by itself
        for p in mine.iter().filter(|p| p.layers == [true; 4]) {
            if let Some(&i) = area(p).first() { for k in 1..4 { let (a, b) = (root(&mut up, id[i]), root(&mut up, id[k * n + i])); up[a] = b; } }
        }
        let mut vias = BTreeMap::<(usize, usize), usize>::new();
        for v in pcb.all("via").filter(|v| net(v) == name) {
            let (a, r) = (v.get("at").unwrap(), v.get("size").unwrap().n(1) / 2.0);
            let hit: BTreeSet<usize> = (0..4).flat_map(|k| g.cells(a.n(1) - r, a.n(2) - r, a.n(1) + r, a.n(2) + r).map(move |i| k * n + i)).map(|i| id[i]).filter(|&i| i != usize::MAX).collect();
            for &a in &hit { for &b in hit.range(a + 1..) { *vias.entry((a, b)).or_default() += 1; } }
        }
        for (&(a, b), &c) in &vias { if c as f64 * AMPS_PER_VIA >= amps { let (a, b) = (root(&mut up, a), root(&mut up, b)); up[a] = b; } }
        let mut groups = BTreeMap::<usize, Vec<&str>>::new();
        let mut why = vec![];
        for w in &want {
            // pads with the same number (split thermal lands) count as one
            let ids: Vec<usize> = mine.iter().filter(|p| p.name == *w).filter_map(|p| { let k = (0..4).find(|&k| p.layers[k])?; area(p).first().map(|&i| id[k * n + i]) }).collect();
            match ids.first() { None => why.push(format!("no pad {w} on this net")), Some(&i) => groups.entry(root(&mut up, i)).or_default().push(w) }
        }
        if groups.len() > 1 { why.push(format!("not joined by wide copper: {}", groups.values().map(|v| v.join(" ")).collect::<Vec<_>>().join(" / "))); }
        if !why.is_empty() { bad += 1; }
        println!("{name} | {amps} | {} | {} | {}", need.iter().map(|w| format!("{w:.1}")).collect::<Vec<_>>().join("/"), if thin.is_finite() { format!("{thin:.2}") } else { "none".into() }, if why.is_empty() { "ok".into() } else { format!("FAIL {}", why.join("; ")) });
    }
    bad
}

// Planted faults: rustc --test, or ./build.sh width-test
#[cfg(test)]
mod tests {
    use super::*;

    const LOON: &str = r#"[let power-copper-oz #[1.0 1.0 1.0 1.0]] [let power-nets #[ #["P" 3.0 "F1.1" "J1.1"] ]] [let not-power #["SIG"]] ; "OTHER""#;

    /// F1 at x=0 and J1 at x=20, joined by `copper`.
    fn board(copper: &str) -> String {
        let part = |r: &str, x: i32, n: &str| format!(r#"(footprint "x" (at {x} 0) (property "Reference" "{r}") (pad "1" smd rect (at 0 0) (size 2 2) (layers "F.Cu") (net 1 "{n}")))"#);
        format!(r#"(kicad_pcb (net 1 "P") (net 2 "SIG") {} {} {copper})"#, part("F1", 0, "P"), part("J1", 20, "P"))
    }
    fn track(x0: f64, x1: f64, w: f64, l: &str) -> String { format!(r#"(segment (start {x0} 0) (end {x1} 0) (width {w}) (layer "{l}") (net 1))"#) }
    fn vias(x: f64, n: usize) -> String { (0..n).map(|k| format!(r#"(via (at {x} {}) (size 0.4) (layers "F.Cu" "B.Cu") (net 1))"#, k as f64 * 0.5 - 0.5)).collect() }

    #[test]
    fn wide_track_passes() { assert_eq!(check(LOON, &board(&track(0.0, 20.0, 1.5, "F.Cu"))), 0); }
    #[test]
    fn thin_track_fails() { assert_eq!(check(LOON, &board(&track(0.0, 20.0, 0.09, "F.Cu"))), 1); }
    #[test]
    fn one_thin_neck_in_a_wide_track_fails() {
        assert_eq!(check(LOON, &board(&(track(0.0, 9.0, 1.5, "F.Cu") + &track(9.0, 11.0, 0.3, "F.Cu") + &track(11.0, 20.0, 1.5, "F.Cu")))), 1);
    }
    #[test]
    fn thin_tap_beside_wide_copper_is_fine() { assert_eq!(check(LOON, &board(&(track(0.0, 20.0, 1.5, "F.Cu") + &track(20.0, 25.0, 0.09, "F.Cu")))), 0); }
    #[test]
    fn layer_change_needs_a_via_per_amp() {
        let hop = |n| board(&(track(0.0, 10.0, 1.5, "F.Cu") + &track(10.0, 20.0, 1.5, "B.Cu") + &vias(10.0, n) + &vias(20.0, 3)));
        assert_eq!((check(LOON, &hop(3)), check(LOON, &hop(2))), (0, 1));
    }
    #[test]
    fn forgotten_net_fails() {
        let b = board(&track(0.0, 20.0, 1.5, "F.Cu")).replace("(net 2 \"SIG\")", r#"(net 2 "NEW") (footprint "x" (at 0 9) (property "Reference" "Q1") (pad "1" smd rect (at 0 0) (size 1 1) (layers "F.Cu") (net 2 "NEW")))"#);
        assert_eq!(check(LOON, &b), 1);
    }
    #[test]
    fn pad_that_moved_to_another_net_fails() { assert_eq!(check(&LOON.replace("J1.1", "J1.2"), &board(&track(0.0, 20.0, 1.5, "F.Cu"))), 1); }
}
