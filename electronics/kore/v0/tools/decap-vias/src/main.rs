//! Re-plan the back-side decap vias in kore.loon that break clearance.
//!
//! fanout.py picks each cap pad's via with an approximate check: distance to
//! pad centres only, no stub against stub, no via against via. This pass finds
//! the pins whose via or B.Cu stub breaks a rule and moves only those. Run it
//! after fanout.py; it rewrites the `B.Cu` lines of the fanout block in place.
//!
//!   decap-vias kore.loon board.kicad_pcb [--write]
//!
//! `board.kicad_pcb` is any vcad export of the same placement (pad geometry).
use geo::{Distance, Euclidean, Intersects, Line, LineString, Point, Polygon};
use std::collections::BTreeMap;

const CU: [&str; 10] = ["F.Cu", "In1.Cu", "In2.Cu", "In3.Cu", "In4.Cu", "In5.Cu", "In6.Cu", "In7.Cu", "In8.Cu", "B.Cu"];
const VIA_R: f64 = 0.125;
const DRILL_R: f64 = 0.05;
const STUB_R: f64 = 0.075;
const CLEAR: f64 = 0.092; // rule 0.09, plus rounding
const HOLE_TO_HOLE: f64 = 0.152; // rule 0.15, plus rounding
const REACH: f64 = 2.0; // longest stub, as in fanout.py
const BEGIN: &str = ";; ---- fanout (fanout.py)";
const END: &str = ";; ---- end fanout";

fn layer(s: &str) -> usize { CU.iter().position(|c| *c == s).unwrap_or_else(|| panic!("layer {s}")) }
fn quoted(s: &str) -> Vec<&str> { s.split('"').skip(1).step_by(2).collect() }
fn numbers(s: &str) -> Vec<f64> { s.split(|c| " ()[]".contains(c)).filter_map(|t| t.parse().ok()).collect() }

struct Pad { refdes: String, net: String, c: Point, poly: Polygon, back: bool, front: bool }
/// Round-ended copper: a via (zero-length) or a track.
#[derive(Clone)]
struct Cu { net: String, lo: usize, hi: usize, line: Line, r: f64, via: bool }
#[derive(Clone)]
struct Plan { via: Point, stub: bool }
struct Pin { pad: usize, net: String, to: usize, plan: Plan }

fn seg_gap(a: &Line, b: &Line) -> f64 { if a.intersects(b) { 0.0 } else { Euclidean.distance(a, b) } }

impl Cu {
    /// Why `self` and `o` cannot both exist, if they can't.
    fn clash(&self, o: &Cu) -> Option<String> {
        let d = seg_gap(&self.line, &o.line);
        let layers = self.lo.max(o.lo) <= self.hi.min(o.hi);
        if self.net != o.net && layers && d - self.r - o.r < CLEAR {
            return Some(format!("{:.3} mm to {} {}", d - self.r - o.r, o.net, if o.via { "via" } else { "track" }));
        }
        // co-located same-net vias are one drill position; anything else close is not
        if self.via && o.via && layers && d > 1e-3 && d - 2.0 * DRILL_R < HOLE_TO_HOLE {
            return Some(format!("holes {:.3} mm apart ({})", d - 2.0 * DRILL_R, o.net));
        }
        None
    }
    fn clash_pad(&self, p: &Pad) -> Option<String> {
        let on = (p.back && self.hi == 9) || (p.front && self.lo == 0);
        if self.net == p.net || !on { return None; }
        let d = if self.line.intersects(&p.poly) { 0.0 } else { Euclidean.distance(&self.line, &p.poly) } - self.r;
        (d < CLEAR).then(|| format!("{d:.3} mm to {} pad of {}", p.net, p.refdes))
    }
}

fn pads(board: &str) -> Vec<Pad> {
    let mut out = vec![];
    for f in board.split("\n\t(footprint ").skip(1) {
        let f = f.split("\n\t)").next().unwrap();
        let at = numbers(f.lines().find(|l| l.starts_with("\t\t(at ")).unwrap());
        let turn = at.get(2).copied().unwrap_or(0.0).to_radians();
        let refdes = f.lines().find(|l| l.contains("(property \"Reference\"")).map(|l| quoted(l)[1].to_string()).unwrap_or_default();
        for p in f.split("\n\t\t(pad ").skip(1) {
            // vcad writes a pad on one line, KiCad over several
            let p = p.split("\n\t\t(").next().unwrap();
            let get = |k: &str| p.split(&format!("({k} ")).nth(1).map(|s| s.split(')').next().unwrap());
            let (Some(net), Some(a), Some(size), Some(layers)) = (get("net"), get("at"), get("size"), get("layers")) else { continue };
            let Some(net) = quoted(net).last().copied() else { continue };
            let (a, size) = (numbers(a), numbers(size));
            let (s, c) = turn.sin_cos();
            let (x, y) = (at[0] + a[0] * c + a[1] * s, at[1] + a[1] * c - a[0] * s);
            let (s, c) = a.get(2).copied().unwrap_or(0.0).to_radians().sin_cos();
            let ring: Vec<_> = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
                .iter().map(|(u, v)| (u * size[0], v * size[1]))
                .map(|(u, v)| (x + u * c + v * s, y + v * c - u * s)).collect();
            let all = layers.contains("*.Cu");
            out.push(Pad { refdes: refdes.clone(), net: net.into(), c: Point::new(x, y), poly: Polygon::new(LineString::from(ring), vec![]), back: all || layers.contains("B.Cu"), front: all || layers.contains("F.Cu") });
        }
    }
    out
}

fn copper(pin: &Pin, plan: &Plan, pads: &[Pad]) -> Vec<Cu> {
    let mut v = vec![Cu { net: pin.net.clone(), lo: pin.to, hi: 9, line: Line::new(plan.via, plan.via), r: VIA_R, via: true }];
    if plan.stub {
        v.push(Cu { net: pin.net.clone(), lo: 9, hi: 9, line: Line::new(pads[pin.pad].c, plan.via), r: STUB_R, via: false });
    }
    v
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let write = args.iter().any(|a| a == "--write");
    let src = std::fs::read_to_string(&args[0]).expect("loon");
    let pads = pads(&std::fs::read_to_string(&args[1]).expect("board"));
    let (b, e) = (src.find(BEGIN).expect("fanout block"), src.find(END).expect("fanout end"));

    // Split the block: decap copper (touches B.Cu) is ours, the rest is fixed.
    let (mut fixed, mut vias, mut stubs, mut kept) = (vec![], vec![], vec![], vec![]);
    let mut slot = None;
    for l in src[b..e].lines() {
        let (n, q) = (numbers(l), quoted(l));
        if l.starts_with("[EcadViaSpan") {
            let (lo, hi) = (layer(q[1]).min(layer(q[2])), layer(q[1]).max(layer(q[2])));
            if hi == 9 { slot.get_or_insert(kept.len()); vias.push((Point::new(n[0], n[1]), q[0].to_string(), lo)); continue; }
            let p = Point::new(n[0], n[1]);
            fixed.push(Cu { net: q[0].into(), lo, hi, line: Line::new(p, p), r: n[2] / 2.0, via: true });
        } else if l.starts_with("[EcadTrace") {
            let line = Line::new((n[0], n[1]), (n[2], n[3]));
            if q[0] == "B.Cu" { slot.get_or_insert(kept.len()); stubs.push((line, q[1].to_string())); continue; }
            fixed.push(Cu { net: q[1].into(), lo: layer(q[0]), hi: layer(q[0]), line, r: n[4] / 2.0, via: false });
        }
        kept.push(l);
    }

    // One pin per decap pad: a stub's start, or a via sitting in a pad.
    let near = |p: Point, net: &str| pads.iter().position(|q| q.back && q.net == net && Euclidean.distance(&q.c, &p) < 2e-3);
    let mut pins = vec![];
    for (l, net) in &stubs {
        let pad = near(l.start_point(), net).unwrap_or_else(|| panic!("no {net} pad at stub start {:?}", l.start));
        let to = vias.iter().find(|v| v.1 == *net && Euclidean.distance(&v.0, &l.end_point()) < 2e-3).expect("stub without via").2;
        pins.push(Pin { pad, net: net.clone(), to, plan: Plan { via: l.end_point(), stub: true } });
    }
    for (p, net, to) in &vias {
        if stubs.iter().any(|s| s.1 == *net && Euclidean.distance(&s.0.end_point(), p) < 2e-3) { continue; }
        let pad = near(*p, net).unwrap_or_else(|| panic!("{net} via at {p:?} is in no pad"));
        pins.push(Pin { pad, net: net.clone(), to: *to, plan: Plan { via: *p, stub: false } });
    }
    let balls: Vec<(Point, &str)> = pads.iter().filter(|p| p.front && !p.back && p.refdes.starts_with("U_")).map(|p| (p.c, p.net.as_str())).collect();
    println!("{} pads, {} fixed fanout items, {} decap pins ({} with a stub)", pads.len(), fixed.len(), pins.len(), stubs.len());

    let against_fixed = |c: &[Cu]| c.iter().find_map(|c| pads.iter().find_map(|p| c.clash_pad(p)).or_else(|| fixed.iter().find_map(|f| c.clash(f))));
    let against_pins = |i: usize, c: &[Cu], pins: &[Pin]| pins.iter().enumerate().filter(|(j, _)| *j != i).find_map(|(j, o)| {
        let oc = copper(o, &o.plan, &pads);
        c.iter().find_map(|c| oc.iter().find_map(|k| c.clash(k))).map(|w| (j, w))
    });
    let bad = |pins: &[Pin]| -> Vec<(usize, String)> { (0..pins.len()).filter_map(|i| {
        let c = copper(&pins[i], &pins[i].plan, &pads);
        against_fixed(&c).or_else(|| against_pins(i, &c, pins).map(|w| w.1)).map(|w| (i, w))
    }).collect() };

    let first = bad(&pins);
    println!("pins breaking a rule before: {}", first.len());
    let mut moved: BTreeMap<usize, String> = BTreeMap::new();
    // Pins that clash with fixed copper move first; a pair of clashing pins
    // then usually needs only one of the two to move.
    let mut order: Vec<_> = first.into_iter().map(|(i, w)| (against_fixed(&copper(&pins[i], &pins[i].plan, &pads)).is_none(), i, w)).collect();
    order.sort_by_key(|o| (o.0, o.1));
    for (_, i, why) in order {
        let now = copper(&pins[i], &pins[i].plan, &pads);
        if against_fixed(&now).is_none() && against_pins(i, &now, &pins).is_none() { continue; }
        let c = pads[pins[i].pad].c;
        // same-net ball positions (never an escape lane), nearest first; then
        // the pad itself; then off-centre in the pad; then open ground nearby
        let mut cand: Vec<Plan> = {
            let mut b: Vec<_> = balls.iter().filter(|b| b.1 == pins[i].net).map(|b| (Euclidean.distance(&b.0, &c), b.0)).filter(|b| b.0 <= REACH).collect();
            b.sort_by(|a, b| a.0.total_cmp(&b.0));
            b.into_iter().map(|(_, via)| Plan { via, stub: true }).collect()
        };
        cand.push(Plan { via: c, stub: false });
        for ring in 1..=20 { for k in 0..24 {
            let (r, t) = (ring as f64 * 0.05, k as f64 * std::f64::consts::TAU / 24.0);
            let via = Point::new(((c.x() + r * t.cos()) * 1e4).round() / 1e4, ((c.y() + r * t.sin()) * 1e4).round() / 1e4);
            cand.push(Plan { via, stub: true });
        } }
        let ok = cand.into_iter().find(|p| { let cu = copper(&pins[i], p, &pads); against_fixed(&cu).is_none() && against_pins(i, &cu, &pins).is_none() });
        let Some(p) = ok else { continue };
        let ball = balls.iter().any(|b| b.1 == pins[i].net && Euclidean.distance(&b.0, &p.via) < 1e-3);
        moved.insert(i, format!("{:<5} {:<16} {why}: via ({:.3},{:.3}) -> ({:.3},{:.3}) {}", pads[pins[i].pad].refdes, pins[i].net, pins[i].plan.via.x(), pins[i].plan.via.y(), p.via.x(), p.via.y(), if ball { "on a ball" } else if p.stub { "off ball" } else { "in pad" }));
        pins[i].plan = p;
    }
    for m in moved.values() { println!("  {m}"); }
    let left = bad(&pins);
    println!("moved {}; pins breaking a rule after: {}", moved.len(), left.len());
    for (i, w) in &left { println!("  UNFIXED {} {} at ({:.3},{:.3}): {w}", pads[pins[*i].pad].refdes, pins[*i].net, pads[pins[*i].pad].c.x(), pads[pins[*i].pad].c.y()); }

    if write {
        let mut lines = vec![];
        let mut used: Vec<(Point, String)> = vec![];
        for p in &pins {
            if !used.iter().any(|u| u.1 == p.net && Euclidean.distance(&u.0, &p.plan.via) < 2e-3) {
                lines.push(format!("[EcadViaSpan {:.4} {:.4} 0.25 0.1 \"{}\" \"B.Cu\" \"{}\"]", p.plan.via.x(), p.plan.via.y(), p.net, CU[p.to]));
                used.push((p.plan.via, p.net.clone()));
            }
            if p.plan.stub {
                let c = pads[p.pad].c;
                lines.push(format!("[EcadTrace {:.4} {:.4} {:.4} {:.4} 0.15 \"B.Cu\" \"{}\"]", c.x(), c.y(), p.plan.via.x(), p.plan.via.y(), p.net));
            }
        }
        let at = slot.expect("no decap copper");
        let mut all: Vec<String> = kept.iter().map(|s| s.to_string()).collect();
        all.splice(at..at, lines);
        std::fs::write(&args[0], format!("{}{}\n{}", &src[..b], all.join("\n"), &src[e..])).unwrap();
        println!("wrote {}", args[0]);
    }
    if !left.is_empty() { std::process::exit(1); }
}
