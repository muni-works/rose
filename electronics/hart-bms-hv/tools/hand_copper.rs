// Is every via and trace laid by hand in the loon still in the routed board?
// `vcad route` (seen on 510680c3) takes the outer pours off before its clean-up and then deletes vias that only join two
// pours: 102 of 112 FET_MID heat vias were gone. KiCad's DRC can't see it, because the few left still connect the net.
// With KiCad's findings as well: everything it reports inside a keepout has to be copper laid by hand in the loon. The FET_MID heat
// vias are there on purpose, so KiCad always reports them; one more, added by the router, must not hide among them.
// With --rules: KiCad design rules that allow exactly the hand-laid vias in the keepouts, each by net and position, so that
// KiCad's own DRC is clean and one more via still shows. KiCad 10.0.9 takes such a rule for vias, not for traces.
// --rules also keeps the CAN bus side (`bus-side` and `bus-gap` in the loon) away from everything on the pack side, on every layer.
// usage: hand_copper board.loon board.kicad_pcb [drc.tsv] | hand_copper --rules board.loon   exits 1 if anything is missing or not allowed
use std::{collections::BTreeMap, env, fs, process::exit};

const TOL: f64 = 0.02; // mm
const KICAD_LIMIT: usize = 199; // KiCad lists no more findings than this of one type

struct Via { x: f64, y: f64, size: f64, drill: f64, net: String }
struct Seg { a: [f64; 4], width: f64, layer: String, net: String }

fn tokens(s: &str) -> Vec<String> { s.split(|c: char| c.is_whitespace() || "()[]\"".contains(c)).filter(|t| !t.is_empty()).map(Into::into).collect() }
fn nums(t: &[String]) -> Option<Vec<f64>> { t.iter().map(|x| x.parse().ok()).collect() }

fn declared(loon: &str) -> (Vec<Via>, Vec<Seg>) {
    let text: String = loon.lines().map(|l| l.split(';').next().unwrap_or("").to_string() + "\n").collect();
    let items = |head: &str| -> Vec<Vec<String>> {
        text.split(head).skip(1).map(|s| tokens(s.split(']').next().unwrap_or(""))).collect()
    };
    let vias = items("[EcadVia ").iter().map(|t| {
        let n = nums(&t[..4]).expect("EcadVia: numbers written out");
        Via { x: n[0], y: n[1], size: n[2], drill: n[3], net: t[4].clone() }
    }).collect();
    let segs = items("[EcadTrace ").iter().map(|t| {
        let n = nums(&t[..5]).expect("EcadTrace: numbers written out");
        Seg { a: [n[0], n[1], n[2], n[3]], width: n[4], layer: t[5].clone(), net: t[6].clone() }
    }).collect();
    (vias, segs)
}

/// Top-level `(kind ...)` items of a board, as nested text.
fn blocks<'a>(pcb: &'a str, kind: &str) -> Vec<&'a str> {
    let head = format!("({kind}");
    pcb.match_indices(&head).filter(|(i, _)| pcb[i + head.len()..].starts_with(char::is_whitespace)).map(|(i, _)| {
        let mut depth = 0;
        let end = pcb[i..].char_indices().find(|(_, c)| { depth += match c { '(' => 1, ')' => -1, _ => 0 }; depth == 0 });
        &pcb[i..i + end.expect("unbalanced board file").0]
    }).collect()
}
fn field(block: &str, name: &str) -> Vec<String> {
    let head = format!("({name} ");
    block.find(&head).map_or(vec![], |i| tokens(block[i + head.len()..].split(')').next().unwrap_or("")))
}

fn net_names(pcb: &str) -> BTreeMap<String, String> {
    blocks(pcb, "net").iter().map(|b| tokens(b)).filter(|t| t.len() == 3).map(|t| (t[1].clone(), t[2].clone())).collect()
}

fn routed(pcb: &str) -> (Vec<Via>, Vec<Seg>) {
    let names = net_names(pcb);
    let net = |b: &str| field(b, "net").last().map(|n| names.get(n).unwrap_or(n).clone()).unwrap_or_default();
    let n = |b: &str, f: &str| nums(&field(b, f)).unwrap_or_default();
    let vias = blocks(pcb, "via").iter().map(|b| Via { x: n(b, "at")[0], y: n(b, "at")[1], size: n(b, "size")[0], drill: n(b, "drill")[0], net: net(b) }).collect();
    let segs = blocks(pcb, "segment").iter().map(|b| {
        let (s, e) = (n(b, "start"), n(b, "end"));
        Seg { a: [s[0], s[1], e[0], e[1]], width: n(b, "width")[0], layer: field(b, "layer")[0].clone(), net: net(b) }
    }).collect();
    (vias, segs)
}

fn off_line(x: f64, y: f64, a: &[f64; 4]) -> f64 {
    let (dx, dy) = (a[2] - a[0], a[3] - a[1]);
    let l = dx * dx + dy * dy;
    let t = if l == 0.0 { 0.0 } else { (((x - a[0]) * dx + (y - a[1]) * dy) / l).clamp(0.0, 1.0) };
    (x - a[0] - t * dx).hypot(y - a[1] - t * dy)
}

/// One line per problem, vias grouped by net.
fn missing(loon: &str, pcb: &str) -> Vec<String> {
    let ((dv, ds), (rv, rs)) = (declared(loon), routed(pcb));
    let mut by_net = BTreeMap::<&str, (usize, usize)>::new();
    for d in &dv {
        let kept = rv.iter().any(|r| r.net == d.net && (r.x - d.x).hypot(r.y - d.y) < TOL && r.size >= d.size - TOL && r.drill >= d.drill - TOL);
        let c = by_net.entry(&d.net).or_default();
        c.0 += kept as usize;
        c.1 += 1;
    }
    let vias = by_net.iter().filter(|(_, c)| c.0 < c.1).map(|(n, c)| format!("{n}: {} of {} hand-laid vias left", c.0, c.1));
    let gone = |d: &&Seg| !(0..=50).all(|i| {
        let t = i as f64 / 50.0;
        let (x, y) = (d.a[0] + t * (d.a[2] - d.a[0]), d.a[1] + t * (d.a[3] - d.a[1]));
        rs.iter().any(|r| r.net == d.net && r.layer == d.layer && r.width >= d.width - 0.001 && off_line(x, y, &r.a) < TOL)
    });
    vias.chain(ds.iter().filter(gone).map(|d| format!("{}: hand-laid trace {:?} on {} missing, shortened or thinner", d.net, d.a, d.layer))).collect()
}

/// KiCad's `items_not_allowed` whose copper isn't laid by hand: type, text, uuid, item text.
fn not_ours(loon: &str, pcb: &str, tsv: &str) -> (usize, Vec<String>) {
    let (dv, ds) = declared(loon);
    let found: Vec<Vec<&str>> = tsv.lines().map(|l| l.split('\t').collect()).filter(|c: &Vec<&str>| c[0] == "items_not_allowed").collect();
    let items: Vec<&str> = blocks(pcb, "via").into_iter().chain(blocks(pcb, "segment")).collect();
    let head: String = net_names(pcb).iter().map(|(n, name)| format!("(net {n} \"{name}\")")).collect();
    let ours = |uuid: &str| items.iter().find(|b| b.contains(&format!("\"{uuid}\""))).is_some_and(|b| {
        let (v, s) = routed(&format!("{head}{b})"));
        v.iter().all(|r| dv.iter().any(|d| r.net == d.net && (r.x - d.x).hypot(r.y - d.y) < TOL))
            && s.iter().all(|r| ds.iter().any(|d| r.net == d.net && r.layer == d.layer && off_line(r.a[0], r.a[1], &d.a) < TOL && off_line(r.a[2], r.a[3], &d.a) < TOL))
    });
    let mut bad: Vec<String> = found.iter().filter(|c| !c.get(2).is_some_and(|u| ours(u))).map(|c| format!("in a keepout, not laid by hand: {}", c[1..].join(" | "))).collect();
    if found.len() >= KICAD_LIMIT { bad.push(format!("{} findings inside keepouts: KiCad stops listing there, so there may be more", found.len())); }
    (found.len(), bad)
}

/// Positions with a tolerance: KiCad compares them as floating point, so an exact match misses some.
fn rules(loon: &str) -> String {
    let near = |axis: &str, v: f64| format!("A.Position_{axis} > {:.3}mm && A.Position_{axis} < {:.3}mm", v - 0.01, v + 0.01);
    let one = |d: &Via| format!("(rule \"hand-laid via {} {} {}\"\n  (severity ignore)\n  (condition \"A.Type == 'Via' && A.NetName == '{}' && {} && {}\")\n  (constraint disallow via))\n", d.net, d.x, d.y, d.net, near("X", d.x), near("Y", d.y));
    format!("(version 1)\n# Made from the loon by tools/hand_copper.rs --rules. Don't edit. Silences only keepouts, only for these vias.\n{}{}{}{}", declared(loon).0.iter().map(one).collect::<String>(), pads_rule(loon), close_rule(loon) + &coated_rule(loon), bus_rule(loon))
}

/// The words after `head`, up to the next `]`.
fn after(loon: &str, head: &str) -> Option<Vec<String>> {
    loon.split_once(head).map(|(_, r)| tokens(r.split(']').next().unwrap_or("")))
}

/// `[let bare-pads 0.5]` and `[let bare-pads-classes #["HV" ...]]`: at least that gap between two pads when one of them is in such a class.
/// Pads of one part count too: a part with closer pads needs its own signed rule. Goes before the bus rule, because KiCad takes the last one that fits.
fn pads_rule(loon: &str) -> String {
    let (Some(gap), Some(classes)) = (after(loon, "\n[let bare-pads "), after(loon, "\n[let bare-pads-classes ")) else { return String::new() };
    let gap: f64 = gap[0].parse().expect("bare-pads: a number in mm");
    let any = classes.iter().filter(|c| *c != "#").map(|c| format!("A.NetClass == '{c}' || B.NetClass == '{c}'")).collect::<Vec<_>>().join(" || ");
    assert!(!any.is_empty(), "bare-pads-classes: no classes");
    format!("(rule \"bare pads\"\n  (condition \"A.Type == 'Pad' && B.Type == 'Pad' && ({any})\")\n  (constraint clearance (min {gap}mm)))\n")
}

/// `[let close-pads 0.4]`: that gap is enough between the two pads of one part named in `close-pads-parts`, and between the parts
/// of `close-nets-parts` where their nets stand side by side in `close-nets` (pairs). Goes after "bare pads", because KiCad takes the last rule that fits.
fn close_rule(loon: &str) -> String {
    let Some(gap) = after(loon, "\n[let close-pads ") else { return String::new() };
    let gap: f64 = gap[0].parse().expect("close-pads: a number in mm");
    let list = |head: &str| after(loon, head).unwrap_or_default().into_iter().filter(|c| c != "#").collect::<Vec<_>>();
    let (parts, nets) = (list("\n[let close-pads-parts "), list("\n[let close-nets "));
    let beside = list("\n[let close-nets-parts ");
    assert!(!parts.is_empty() && nets.len() % 2 == 0 && nets.is_empty() == beside.is_empty(), "close-pads: no parts, or a net without its partner");
    let rule = |name: String, cond: String| format!("(rule \"{name}\"\n  (condition \"A.Type == 'Pad' && B.Type == 'Pad' && {cond}\")\n  (constraint clearance (min {gap}mm)))\n");
    let any = |i: &str, l: &[String]| format!("({})", l.iter().map(|p| format!("{i}.memberOfFootprint('{p}')")).collect::<Vec<_>>().join(" || "));
    rule("close pads, one part".into(), format!("A.Parent == B.Parent && {}", any("A", &parts)))
        + &nets.chunks(2).map(|n| rule(format!("close pads {} {}", n[0], n[1]), format!("{} && {} && ((A.NetName == '{2}' && B.NetName == '{3}') || (A.NetName == '{3}' && B.NetName == '{2}'))", any("A", &beside), any("B", &beside), n[0], n[1]))).collect::<String>()
}

/// `[let coated-pads #["U1" "0.19" ...]]`: part and gap in mm. That gap is enough between the part's own pads, because the board gets coated there.
fn coated_rule(loon: &str) -> String {
    let l: Vec<String> = after(loon, "\n[let coated-pads ").unwrap_or_default().into_iter().filter(|c| c != "#").collect();
    assert!(l.len() % 2 == 0, "coated-pads: a part without its gap");
    l.chunks(2).map(|p| {
        let gap: f64 = p[1].parse().expect("coated-pads: a number in mm");
        assert!(gap >= 0.13, "coated-pads: {} under 0.13 mm", p[0]);
        format!("(rule \"coated pads {0}\"\n  (condition \"A.Type == 'Pad' && B.Type == 'Pad' && A.Parent == B.Parent && A.memberOfFootprint('{0}')\")\n  (constraint clearance (min {gap}mm)))\n", p[0])
    }).collect()
}

/// `[let bus-gap 1.4]` and `[let bus-side #["CAN_H" ...]]`: at least that gap between those nets and all others. Two pads of one
/// part are left out: the part sets their distance.
fn bus_rule(loon: &str) -> String {
    let (Some(gap), Some(nets)) = (after(loon, "\n[let bus-gap "), after(loon, "\n[let bus-side ")) else { return String::new() };
    let gap: f64 = gap[0].trim_start_matches('#').parse().expect("bus-gap: a number in mm");
    let nets: Vec<&String> = nets.iter().filter(|n| *n != "#").collect();
    assert!(!nets.is_empty(), "bus-side: no nets");
    let side = |i: &str, op: &str, join: &str| nets.iter().map(|n| format!("{i}.NetName {op} '{n}'")).collect::<Vec<_>>().join(join);
    format!("(rule \"bus side to pack side\"\n  (condition \"({}) && {} && B.NetName != '' && !(A.Type == 'Pad' && B.Type == 'Pad' && A.Parent == B.Parent)\")\n  (constraint clearance (min {gap}mm)))\n", side("A", "==", " || "), side("B", "!=", " && "))
}

fn main() {
    let a: Vec<String> = env::args().collect();
    if a.len() == 3 && a[1] == "--rules" {
        print!("{}", rules(&fs::read_to_string(&a[2]).unwrap_or_else(|e| { eprintln!("{}: {e}", a[2]); exit(2) })));
        return;
    }
    if !(3..=4).contains(&a.len()) { eprintln!("usage: hand_copper board.loon board.kicad_pcb [drc.tsv]"); exit(2) }
    let read = |p: &String| fs::read_to_string(p).unwrap_or_else(|e| { eprintln!("{p}: {e}"); exit(2) });
    let (loon, pcb) = (read(&a[1]), read(&a[2]));
    let (v, s) = declared(&loon);
    let mut bad = missing(&loon, &pcb);
    if let Some(tsv) = a.get(3) {
        let (n, extra) = not_ours(&loon, &pcb, &read(tsv));
        println!("KiCad findings inside keepouts: {n}, of which laid by hand: {}", n.saturating_sub(extra.len()));
        bad.extend(extra);
    }
    bad.iter().for_each(|b| println!("FAIL {b}"));
    println!("hand-laid copper: {} vias, {} traces declared, {} problems", v.len(), s.len(), bad.len());
    exit(!bad.is_empty() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    const LOON: &str = "[EcadVia 1.0 2.0 0.40 0.20 \"M\"]\n; [EcadVia 9 9 1 1 \"M\"]\n[EcadTrace 0.0 0.0 4.0 0.0 0.20 \"F.Cu\" \"S\"]";
    const NETS: &str = "(net 1 \"M\") (net 2 \"S\")";
    fn via(x: f64, net: u8) -> String { format!("(via (at {x} 2) (size 0.4) (drill 0.2) (layers \"F.Cu\" \"B.Cu\") (net {net}))") }
    fn seg(a: f64, b: f64, w: f64, l: &str) -> String { format!("(segment (start {a} 0) (end {b} 0) (width {w}) (layer \"{l}\") (net 2))") }
    fn count(body: String) -> usize { missing(LOON, &format!("(kicad_pcb {NETS} {body})")).len() }

    #[test]
    fn coated_pads_loosen_only_that_part() {
        let r = rules("\n[let bare-pads 0.5]\n[let bare-pads-classes #[\"P\"]]\n[let coated-pads #[\"U1\" \"0.19\"]]\n");
        assert!(r.contains("A.Parent == B.Parent && A.memberOfFootprint('U1')\")\n  (constraint clearance (min 0.19mm))"), "{r}");
        assert!(r.find("bare pads") < r.find("coated pads"), "KiCad takes the last rule that fits");
        assert!(std::panic::catch_unwind(|| rules("\n[let coated-pads #[\"U1\" \"0.1\"]]\n")).is_err());
    }

    #[test]
    fn whole_board_passes() { assert_eq!(count(via(1.0, 1) + &seg(0.0, 4.0, 0.2, "F.Cu")), 0) }
    #[test]
    fn trace_in_two_pieces_passes() { assert_eq!(count(via(1.0, 1) + &seg(4.0, 1.5, 0.2, "F.Cu") + &seg(0.0, 1.5, 0.25, "F.Cu")), 0) }
    #[test]
    fn missing_moved_or_wrong_net_via_fails() {
        for v in [String::new(), via(1.1, 1), via(1.0, 2)] { assert_eq!(count(v + &seg(0.0, 4.0, 0.2, "F.Cu")), 1) }
    }
    #[test]
    fn missing_short_thin_or_wrong_layer_trace_fails() {
        for s in [String::new(), seg(0.0, 3.0, 0.2, "F.Cu"), seg(0.0, 4.0, 0.09, "F.Cu"), seg(0.0, 4.0, 0.2, "B.Cu")] { assert_eq!(count(via(1.0, 1) + &s), 1) }
    }
    #[test]
    fn net_written_by_name_works() {
        let b = "(kicad_pcb (via (at 1 2) (size 0.4) (drill 0.2) (net \"M\")) (segment (start 0 0) (end 4 0) (width 0.2) (layer \"F.Cu\") (net \"S\")))";
        assert!(missing(LOON, b).is_empty());
    }

    #[test]
    fn only_hand_laid_copper_may_be_in_a_keepout() {
        let id = |b: String, u: &str| b.replacen(" (net", &format!(" (uuid \"{u}\") (net"), 1);
        let pcb = format!("(kicad_pcb {NETS} {}{}{}{}{})", id(via(1.0, 1), "a"), id(via(1.5, 1), "b"), id(via(1.0, 2), "c"), id(seg(1.0, 3.0, 0.2, "F.Cu"), "d"), id(seg(3.0, 5.0, 0.2, "F.Cu"), "e"));
        let bad = |u: &str| not_ours(LOON, &pcb, &format!("items_not_allowed\ttext\t{u}\titem\nclearance\tx\tb\ty")).1.len();
        assert_eq!([bad("a"), bad("d")], [0, 0], "the via and a piece of the trace from the loon");
        assert_eq!([bad("b"), bad("c"), bad("e"), bad("not in the file")], [1; 4], "elsewhere, other net, past the end, unknown");
        assert_eq!(not_ours(LOON, &pcb, "items_not_allowed\ttext").1.len(), 1, "no item named");
        let many = |n: usize| not_ours(LOON, &pcb, &"items_not_allowed\ttext\ta\titem\n".repeat(n)).1.len();
        assert_eq!([many(198), many(199)], [0, 1], "a full list may hide more");
    }

    #[test]
    fn one_rule_per_hand_laid_via_with_its_net_and_position() {
        let r = rules(LOON);
        assert_eq!(r.matches("(rule ").count(), 1, "comments don't count");
        assert!(r.contains("A.NetName == 'M' && A.Position_X > 0.990mm && A.Position_X < 1.010mm && A.Position_Y > 1.990mm && A.Position_Y < 2.010mm"));
        assert_eq!(r.matches('(').count(), r.matches(')').count());
        assert!(!r.contains("clearance"), "no bus side in this loon");
    }

    #[test]
    fn close_pads_only_loosen_what_is_named() {
        let l = "\n[let bare-pads 0.5]\n[let bare-pads-classes #[\"P\"]]\n[let close-pads 0.4]\n[let close-pads-parts #[\"R1\" \"Q2\"]]\n[let close-nets-parts #[\"R7\" \"R8\"]]\n[let close-nets #[\"A\" \"B\"]]\n[let bus-gap 1.4]\n[let bus-side #[\"H\"]]\n";
        let r = rules(l);
        assert!(r.contains("A.Parent == B.Parent && (A.memberOfFootprint('R1') || A.memberOfFootprint('Q2'))\")\n  (constraint clearance (min 0.4mm))"), "{r}");
        assert!(r.contains("(B.memberOfFootprint('R7') || B.memberOfFootprint('R8')) && ((A.NetName == 'A' && B.NetName == 'B') || (A.NetName == 'B' && B.NetName == 'A'))"), "{r}");
        assert!(r.find("bare pads") < r.find("close pads") && r.rfind("close pads") < r.find("bus side"), "KiCad takes the last rule that fits");
        assert_eq!(r.matches('(').count(), r.matches(')').count());
        assert!(!rules("\n[let bare-pads 0.5]\n[let bare-pads-classes #[\"P\"]]\n").contains("close pads"));
    }

    #[test]
    fn bare_pads_get_their_own_gap_before_the_bus_rule() {
        let r = rules("\n[let bus-gap 1.4]\n[let bus-side #[\"H\"]]\n[let bare-pads 0.5]\n[let bare-pads-classes #[\"P\" \"Q\"]]\n");
        assert!(r.contains("A.Type == 'Pad' && B.Type == 'Pad' && (A.NetClass == 'P' || B.NetClass == 'P' || A.NetClass == 'Q' || B.NetClass == 'Q')"), "{r}");
        assert!(r.contains("(constraint clearance (min 0.5mm))"));
        assert!(r.find("bare pads") < r.find("bus side"), "KiCad takes the last rule that fits");
        assert_eq!(r.matches('(').count(), r.matches(')').count());
    }

    #[test]
    fn bus_side_keeps_its_gap() {
        let r = rules("\n[let bus-gap 1.4]\n[let bus-side #[\"H\" \"L\"]]\n");
        assert!(r.contains("(A.NetName == 'H' || A.NetName == 'L') && B.NetName != 'H' && B.NetName != 'L' && "), "{r}");
        assert!(r.contains("(constraint clearance (min 1.4mm))"));
        assert_eq!(r.matches('(').count(), r.matches(')').count());
    }
}
