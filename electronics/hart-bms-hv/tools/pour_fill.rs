// Gate on a board KiCad 10 has filled and checked (./build.sh fill [board]).
//   pour_fill filled.kicad_pcb [drc.tsv]
// drc.tsv: one KiCad finding per line, "type, description, then uuid and text of each item". Any finding
// fails unless it is in WARN, or is a pack net's own track or via inside that net's own pour: the KO1
// keepouts cover the pack pours and KiCad cannot exempt the net that owns one.
//
// Per net and layer: area of the outlines, area KiCad filled, and the number of separate pieces.
// Fails if a pack pour (priority >= 100, see hart_bms_hv.loon) is in more than one piece or lost more
// than 15 % of its outline, if a router pour outranks one, or if two nets' pours tie on a layer.
use std::collections::BTreeMap;

enum S { A(String), L(Vec<S>) }
impl S {
    fn l(&self) -> &[S] { if let S::L(v) = self { v } else { &[] } }
    fn a(&self) -> &str { if let S::A(s) = self { s } else { "" } }
    fn tag(&self) -> &str { self.l().first().map_or("", |s| s.a()) }
    fn get(&self, t: &str) -> Option<&S> { self.l().iter().find(|s| s.tag() == t) }
    fn s(&self, i: usize) -> &str { self.l().get(i).map_or("", |s| s.a()) }
    fn pts(&self) -> Vec<(f64, f64)> {
        self.get("pts").map_or(vec![], |p| p.l()[1..].iter().filter(|q| q.tag() == "xy").map(|q| (q.s(1).parse().unwrap(), q.s(2).parse().unwrap())).collect())
    }
}
fn parse(t: &str) -> S {
    let b = t.as_bytes();
    let (mut st, mut i): (Vec<Vec<S>>, usize) = (vec![vec![]], 0);
    while i < b.len() {
        match b[i] {
            b'(' => { st.push(vec![]); i += 1; }
            b')' => { let v = st.pop().unwrap(); st.last_mut().unwrap().push(S::L(v)); i += 1; }
            b'"' => { let s = i + 1; i = s; while b[i] != b'"' { if b[i] == b'\\' { i += 1; } i += 1; } st.last_mut().unwrap().push(S::A(t[s..i].into())); i += 1; }
            c if c.is_ascii_whitespace() => i += 1,
            _ => { let s = i; while i < b.len() && !b" \t\r\n()".contains(&b[i]) { i += 1; } st.last_mut().unwrap().push(S::A(t[s..i].into())); }
        }
    }
    st.pop().unwrap().pop().unwrap()
}

const H: f64 = 0.1;
const W: usize = 1100;
const N: usize = 660;
// scanline fill of cell centres
fn paint(p: &[(f64, f64)], m: &mut [bool]) {
    for iy in 0..N {
        let y = (iy as f64 + 0.5) * H;
        let mut x: Vec<f64> = (0..p.len()).filter_map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); ((a.1 > y) != (b.1 > y)).then(|| (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0) }).collect();
        x.sort_by(|a, b| a.total_cmp(b));
        for q in x.chunks_exact(2) { for ix in 0..W { let c = (ix as f64 + 0.5) * H; if c > q[0] && c < q[1] { m[iy * W + ix] = true; } } }
    }
}

const WARN: [&str; 9] = ["lib_footprint_issues", "lib_footprint_mismatch", "silk_overlap", "silk_over_copper", "silk_edge_clearance", "text_thickness", "courtyards_overlap", "track_dangling", "via_dangling"];

struct Z { net: String, layer: String, prio: u32, out: Vec<bool>, fill: Vec<bool> }

fn main() {
    let root = parse(&std::fs::read_to_string(std::env::args().nth(1).expect("board")).expect("read board"));
    let nets: BTreeMap<&str, &str> = root.l().iter().filter(|e| e.tag() == "net").map(|e| (e.s(1), e.s(2))).collect();
    let zones: Vec<Z> = root.l().iter().filter(|z| z.tag() == "zone" && z.get("keepout").is_none()).map(|z| {
        let id = z.get("net").map_or("", |n| n.s(1));
        let (mut out, mut fill) = (vec![false; W * N], vec![false; W * N]);
        paint(&z.get("polygon").expect("polygon").pts(), &mut out);
        for f in z.l().iter().filter(|f| f.tag() == "filled_polygon") { paint(&f.pts(), &mut fill); }
        Z { net: nets.get(id).unwrap_or(&id).to_string(), layer: z.get("layer").map_or("", |l| l.s(1)).into(), prio: z.get("priority").and_then(|p| p.s(1).parse().ok()).unwrap_or(0), out, fill }
    }).collect();
    let mut bad = 0;
    if let Some(tsv) = std::env::args().nth(2) {
        // uuid -> (net, layers, points along it)
        let mut copper: BTreeMap<&str, (String, Vec<&str>, Vec<(f64, f64)>)> = BTreeMap::new();
        let xy = |e: &S, t: &str| e.get(t).map_or((-1.0, -1.0), |p| (p.s(1).parse().unwrap_or(-1.0), p.s(2).parse().unwrap_or(-1.0)));
        for e in root.l().iter().filter(|e| e.tag() == "segment" || e.tag() == "via") {
            let id = e.get("net").map_or("", |n| n.s(1));
            let net = nets.get(id).unwrap_or(&id).to_string();
            let (a, b) = if e.tag() == "via" { (xy(e, "at"), xy(e, "at")) } else { (xy(e, "start"), xy(e, "end")) };
            let layers = if e.tag() == "via" { vec!["F.Cu", "B.Cu"] } else { vec![e.get("layer").map_or("", |l| l.s(1))] };
            let pts = (0..=50).map(|k| { let t = k as f64 / 50.0; (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t) }).collect();
            copper.insert(e.get("uuid").map_or("", |u| u.s(1)), (net, layers, pts));
        }
        // In the net's own pack pour, at least with one end, and nowhere in another net's, on a layer it touches.
        // Whether it was laid by hand, tools/hand_copper.rs checks: a router's trace doesn't pass there.
        let own = |uuid: &str| copper.get(uuid).map_or(false, |(net, layers, pts)| {
            let nets = |&(x, y): &(f64, f64)| {
                let i = (y / H) as usize * W + (x / H) as usize;
                zones.iter().filter(|z| layers.contains(&z.layer.as_str()) && z.prio >= 100 && z.out[i]).map(|z| &z.net).collect::<Vec<_>>()
            };
            [pts.first(), pts.last()].iter().flatten().any(|p| nets(p).contains(&net)) && pts.iter().all(|p| nets(p).iter().all(|n| *n == net))
        });
        let (mut count, mut owned): (BTreeMap<String, usize>, BTreeMap<String, usize>) = Default::default();
        for l in std::fs::read_to_string(&tsv).expect("read drc.tsv").lines() {
            let c: Vec<&str> = l.split('\t').collect();
            *count.entry(c[0].into()).or_default() += 1;
            if c[0] == "items_not_allowed" && own(c[2]) { *owned.entry(copper[c[2]].0.clone()).or_default() += 1; continue; }
            if WARN.contains(&c[0]) { if !c[0].starts_with("lib_") && !c[0].starts_with("silk") { println!("warn {}", l.replace('\t', " | ")); } continue; }
            println!("FAIL {}", l.replace('\t', " | "));
            bad += 1;
        }
        println!("KiCad findings by type: {:?}", count);
        println!("  items_not_allowed that are a net's own copper in or from its own pour: {:?}", owned);
    }
    for (i, a) in zones.iter().enumerate() { for b in &zones[i + 1..] {
        if a.layer == b.layer && a.net != b.net && a.prio == b.prio {
            let mm2 = a.out.iter().zip(&b.out).filter(|(p, q)| **p && **q).count() as f64 * H * H;
            if mm2 > 0.0 { println!("TIE {} / {} on {} at priority {}: {:.1} mm2", a.net, b.net, a.layer, a.prio, mm2); bad += 1; }
        }
    } }
    let mut by: BTreeMap<(String, String, bool), (Vec<bool>, Vec<bool>)> = BTreeMap::new();
    for z in &zones {
        let e = by.entry((z.net.clone(), z.layer.clone(), z.prio >= 100)).or_insert_with(|| (vec![false; W * N], vec![false; W * N]));
        for i in 0..W * N { e.0[i] |= z.out[i]; e.1[i] |= z.fill[i]; }
    }
    println!("net | layer | outline mm2 | filled mm2 | % | pieces");
    for ((net, layer, pack), (out, fill)) in by {
        let area = |m: &[bool]| m.iter().filter(|x| **x).count() as f64 * H * H;
        let (mut seen, mut pieces) = (vec![false; W * N], vec![]);
        for s in 0..W * N {
            if !fill[s] || seen[s] { continue; }
            let (mut st, mut n) = (vec![s], 0usize);
            seen[s] = true;
            while let Some(i) = st.pop() {
                n += 1;
                let (x, y) = (i % W, i / W);
                for (ok, j) in [(x > 0, i.wrapping_sub(1)), (x + 1 < W, i + 1), (y > 0, i.wrapping_sub(W)), (y + 1 < N, i + W)] { if ok && fill[j] && !seen[j] { seen[j] = true; st.push(j); } }
            }
            pieces.push(n as f64 * H * H);
        }
        let (o, f) = (area(&out), area(&fill));
        let fail = pack && (pieces.len() != 1 || f < 0.85 * o);
        if fail { bad += 1; }
        println!("{} | {} | {:.1} | {:.1} | {:.0} | {}{}", net, layer, o, f, 100.0 * f / o, pieces.len(), if fail { " FAIL" } else if pack { " ok" } else { " (not a pack pour)" });
        if pieces.len() > 1 { pieces.sort_by(|a, b| b.total_cmp(a)); println!("    pieces mm2: {:.1?}", &pieces[..pieces.len().min(8)]); }
    }
    println!("FILL RESULT: {} ({} findings)", if bad == 0 { "PASS" } else { "FAIL" }, bad);
    if bad > 0 { std::process::exit(1); }
}
