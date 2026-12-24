//! PACK_PLUG_CAN.md, case A: lasting pack voltage on the CAN lines in the pack plug, hart (U5 and its parts from the Loon) and nerv in two versions.
//! loon=FILE [v=58.1]. nerv=hgv: TCAN1042HGV-Q1, its ground is pack minus, a fuse per line, 120 ohm behind the fuses (assumed). nerv=iso: ISO1042 with hart's resistors. nerv=none: not plugged in.
//! A chip is one resistance per line to its own ground plus 2.5 V when powered. TI gives it for ±12 V (ISOW1044, 20 to 45 k) and ±30 V (the others, 15 to 40 k); beyond that it is unknown, so it is swept up to "draws nothing", which is also what an unpowered chip does (5 uA at 5 V).
//! Predicted, direct current only. Lead resistance is left out (milliohms against 60 ohm).
#[path = "../loon.rs"]
#[allow(dead_code)]
mod loon;
use loon::{number, pin};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Nerv { Hgv, Iso, None }
#[derive(Clone, Copy, Debug)]
struct Case { v: f64, h: bool, l: bool, nerv: Nerv, ht: bool, nt: bool, one: bool, fuse: u8, rh: f64, rn: f64, match_h: f64, on: bool, dom: u8, dead: Option<(u8, f64)> }
#[derive(Clone, Copy, Debug, Default)]
struct Out { hh: f64, hl: f64, hd: f64, nh: f64, nl: f64, nd: f64, gh: f64, r51: f64, rgnd: f64, r36: f64, fh: f64, fl: f64, pd: f64 }

struct Board { r51: f64, r52: f64, r136: f64, r137: f64 }

/// A sending chip's lower switch: 20 ohm, but no more than 115 mA (TI, short-circuit current while dominant), found by raising its resistance.
fn solve(b: &Board, c: &Case) -> Out {
    if c.dom == 0 { return at(b, c, 20.0).0 }
    let (mut lo, mut hi) = (20.0f64, 1e6f64); if at(b, c, lo).1 <= 0.115 { return at(b, c, lo).0 }
    for _ in 0..60 { let m = (lo * hi).sqrt(); if at(b, c, m).1 > 0.115 { lo = m } else { hi = m } }
    at(b, c, hi).0
}

fn at(b: &Board, c: &Case, low: f64) -> (Out, f64) {
    // 0 pack minus, 1 H, 2 L, 3 hart's CAN ground, 4 nerv H, 5 nerv L, 6 nerv CAN ground, 7 plus
    let mut g = [[0.0f64; 8]; 8]; let mut src = [0.0f64; 8];
    let r = |g: &mut [[f64; 8]; 8], a: usize, b: usize, r: f64| { let y = 1.0 / r; g[a][a] += y; g[b][b] += y; g[a][b] -= y; g[b][a] -= y; };
    let through = |g: &mut [[f64; 8]; 8], s: &mut [f64; 8], a: usize, gnd: usize, ohm: f64, bias: f64| { let y = 1.0 / ohm; g[a][a] += y; g[gnd][gnd] += y; g[a][gnd] -= y; g[gnd][a] -= y; s[a] += y * bias; s[gnd] -= y * bias; };
    for n in 1..8 { g[n][n] += 1e-12; }
    if c.h { r(&mut g, 1, 7, 1e-3); } if c.l { r(&mut g, 2, 7, 1e-3); }
    if c.ht { r(&mut g, 1, 2, b.r51 + b.r52); }
    let rg = if c.one { b.r136 } else { b.r136 + b.r137 }; r(&mut g, 3, 0, rg);
    let bias = if c.on { 2.5 } else { 0.0 };
    through(&mut g, &mut src, 1, 3, c.rh * c.match_h, bias); through(&mut g, &mut src, 2, 3, c.rh / c.match_h, bias);
    if c.dom == 1 { r(&mut g, 2, 3, low); } // hart sending: its lower switch pulls CAN_L to its ground
    if c.nerv != Nerv::None {
        r(&mut g, 1, 4, if c.fuse == 1 { 1e12 } else { 1e-2 }); r(&mut g, 2, 5, if c.fuse == 2 { 1e12 } else { 1e-2 });
        if c.nt { r(&mut g, 4, 5, 120.0); }
        r(&mut g, 6, 0, if c.nerv == Nerv::Hgv { 1e-3 } else { rg });
        through(&mut g, &mut src, 4, 6, c.rn * c.match_h, bias); through(&mut g, &mut src, 5, 6, c.rn / c.match_h, bias);
        if c.dom == 2 { r(&mut g, 5, 6, low); }
    } else { for n in 4..7 { g[n][n] += 1.0; } }
    // A dead chip: 0 hart H to ground, 1 hart L to ground, 2 hart line to line, 3 to 5 the same at nerv.
    if let Some((k, ohm)) = c.dead { let (x, y) = [(1, 3), (2, 3), (1, 2), (4, 6), (5, 6), (4, 5)][k as usize]; r(&mut g, x, y, ohm); }
    g[7][7] += 1e6; src[7] += 1e6 * c.v;
    // Gauss with pivoting, node 0 held at zero.
    let mut m = vec![vec![0.0; 8]; 7]; for i in 0..7 { for j in 0..7 { m[i][j] = g[i + 1][j + 1]; } m[i][7] = src[i + 1]; }
    for i in 0..7 { let p = (i..7).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs())).unwrap(); m.swap(i, p); for k in 0..7 { if k != i { let f = m[k][i] / m[i][i]; for j in i..8 { m[k][j] -= f * m[i][j]; } } } }
    let v: Vec<f64> = std::iter::once(0.0).chain((0..7).map(|i| m[i][7] / m[i][i])).collect();
    let has = c.nerv != Nerv::None;
    let i51 = if c.ht { (v[1] - v[2]) / (b.r51 + b.r52) } else { 0.0 }; let i36 = if has && c.nt { (v[4] - v[5]) / 120.0 } else { 0.0 };
    let f = |on: bool, x: f64| if has && on { (x / 1e-2).abs() } else { 0.0 };
    let pd = c.dead.map_or(0.0, |(k, ohm)| { let (x, y) = [(1usize, 3usize), (2, 3), (1, 2), (4, 6), (5, 6), (4, 5)][k as usize]; (v[x] - v[y]).powi(2) / ohm });
    let sink = if c.dom == 1 { v[2] - v[3] } else { v[5] - v[6] } / low;
    (Out { hh: v[1] - v[3], hl: v[2] - v[3], hd: v[1] - v[2], nh: if has { v[4] - v[6] } else { 0.0 }, nl: if has { v[5] - v[6] } else { 0.0 }, nd: if has { v[4] - v[5] } else { 0.0 }, gh: v[3], r51: i51 * i51 * b.r51, rgnd: v[3] * v[3] / rg, r36: i36 * i36 * 120.0, fh: f(c.fuse != 1, v[1] - v[4]), fl: f(c.fuse != 2, v[2] - v[5]), pd }, sink)
}

fn main() {
    let a: std::collections::BTreeMap<String, String> = std::env::args().skip(1).map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into())).expect("key=value")).collect();
    for k in a.keys() { assert!(["loon", "v"].contains(&k.as_str()), "unknown option {k}"); }
    let (parts, odd) = loon::read_all(&std::fs::read_to_string(&a["loon"]).unwrap()); assert!(odd.is_empty(), "netlist: {odd:?}");
    let val = |r: &str| number(&parts.iter().find(|p| p.refdes == r).unwrap_or_else(|| panic!("{r} is not in the netlist")).value).unwrap();
    let p = |r: &str, n: &str| pin(&parts, r, n);
    assert!(parts.iter().any(|x| x.refdes == "U5" && x.value.contains("ISOW1044")) && p("U5", "19") == "CAN_H" && p("U5", "18") == "CAN_L" && p("U5", "11") == "CAN_GND", "U5 is wired differently");
    assert!(p("R51", "1") == "CAN_H" && p("R52", "2") == "CAN_L" && p("R51", "2") == p("R52", "1") && p("R136", "1") == p("J6", "4") && p("R136", "2") == p("R137", "1") && p("R137", "2") == "CAN_GND", "hart's CAN parts are wired differently");
    let on_gnd: Vec<_> = parts.iter().filter(|x| x.pins.values().any(|n| n == "CAN_GND")).map(|x| x.refdes.as_str()).collect(); println!("on CAN_GND in the netlist: {}", on_gnd.join(" "));
    let b0 = Board { r51: val("R51"), r52: val("R52"), r136: val("R136"), r137: val("R137") };
    let lo = Board { r51: b0.r51 * 0.99, r52: b0.r52 * 0.99, r136: b0.r136 * 0.99, r137: b0.r137 * 0.99 };
    let volts: Vec<f64> = a.get("v").map_or(vec![36.0, 50.4, 58.1], |v| vec![v.parse().unwrap()]);
    let base = Case { v: 0.0, h: true, l: false, nerv: Nerv::Hgv, ht: true, nt: true, one: false, fuse: 0, rh: 45e3, rn: 15e3, match_h: 1.0, on: false, dom: 0, dead: None };
    // Every corner for a given set of faults; `wide` also lets the chips draw nothing.
    let sweep = |c0: Case, wide: bool| -> (Out, Case, Case, Case, Case) {
        let mut w = Out::default(); let (mut cd, mut cp, mut nd, mut np) = (c0, c0, c0, c0);
        let hs: &[f64] = if wide { &[20e3, 45e3, 1e6, 1e9] } else { &[20e3, 45e3] }; let ns: &[f64] = if wide { &[15e3, 40e3, 1e6, 1e9] } else { &[15e3, 40e3] };
        for (h, l) in [(true, false), (false, true), (true, true)] { for &rh in hs { for &rn in ns { for on in [false, true] { for m in [0.99, 1.01] { for dom in 0..3u8 {
            if dom == 1 && (rh > 1e5 || !on) || dom == 2 && (rn > 1e5 || !on || c0.nerv == Nerv::None) { continue }
            let c = Case { h, l, rh, rn, on, match_h: m, dom, ..c0 }; let o = solve(&lo, &c);
            if o.hd.abs() > w.hd { w.hd = o.hd.abs(); cd = c; } let x = o.hh.abs().max(o.hl.abs()); if x > w.hh { w.hh = x; cp = c; }
            if o.nd.abs() > w.nd { w.nd = o.nd.abs(); nd = c; } let x = o.nh.abs().max(o.nl.abs()); if x > w.nh { w.nh = x; np = c; }
            w.r51 = w.r51.max(o.r51); w.r36 = w.r36.max(o.r36); w.rgnd = w.rgnd.max(o.rgnd); w.fh = w.fh.max(o.fh).max(o.fl);
        } } } } } }
        (w, cd, cp, nd, np)
    };
    let how = |c: &Case| format!("{}{}, chips {:.0}/{:.0} k, {}{}", if c.h { "H" } else { "" }, if c.l { "L" } else { "" }, c.rh / 1e3, c.rn / 1e3, if c.on { "powered" } else { "off" }, ["", ", hart sending", ", nerv sending"][c.dom as usize]);
    for &v in &volts {
        println!("\n== {v} V lasting. hart limits 58 per line, 45 between; nerv 70 and 70");
        for (wide, name) in [(false, "chip resistance inside TI's range"), (true, "chip resistance from TI's range up to 'draws nothing'")] {
            println!("-- {name}");
            for nerv in [Nerv::Hgv, Nerv::Iso, Nerv::None] { for (ht, nt) in [(true, true), (false, true), (true, false), (false, false)] { if nerv == Nerv::None && !nt { continue } for one in [false, true] {
                let (w, cd, cp, _, _) = sweep(Case { v, nerv, ht, nt, one, ..base }, wide);
                println!("{nerv:?} {}{}{} | hart: line {:.1} V{}, between {:.1} V{} [{}]{} | nerv: line {:.1}, between {:.1} | R51 {:.2} W, R36 {:.2} W, 15k pair {:.3} W, fuse {:.0} mA", if ht { "" } else { "R51/52 OPEN " }, if nt { "" } else { "R36 OPEN " }, if one { "one 15k SHORTED" } else { "" }, w.hh, if w.hh > 58.0 { " OVER" } else { "" }, w.hd, if w.hd > 45.0 { " OVER" } else { "" }, how(&cd), if w.hh > 58.0 { format!(" (line: {})", how(&cp)) } else { String::new() }, w.nh, w.nd, w.r51, w.r36, w.rgnd, w.fh * 1e3);
            } } }
        }
        println!("-- one chip dead (A5), the rest intact, before a fuse opens");
        for nerv in [Nerv::Hgv, Nerv::Iso] { for k in 0..6u8 { let mut best = (0.0f64, 0.0f64); let mut sh = Out::default(); let mut hotfuse = 0.0f64;
            for l in [false, true] { for e in 0..=140 { let ohm = 10f64.powf(e as f64 / 20.0); let o = solve(&lo, &Case { v, nerv, h: !l, l, on: true, dead: Some((k, ohm)), ..base }); if o.pd > best.0 { best = (o.pd, ohm); hotfuse = o.fh.max(o.fl); }
                if e == 0 { sh.hd = sh.hd.max(o.hd.abs()); sh.hh = sh.hh.max(o.hh.abs()).max(o.hl.abs()); sh.nd = sh.nd.max(o.nd.abs()); sh.r51 = sh.r51.max(o.r51); sh.r36 = sh.r36.max(o.r36); sh.fh = sh.fh.max(o.fh).max(o.fl); } } }
            println!("{nerv:?} {}: shorted (1 ohm): hart line {:.1}, between {:.1} V{}; nerv between {:.1} V; R51 {:.1} W, R36 {:.1} W, fuse {:.2} A | most heat in the chip {:.2} W at {:.0} ohm, fuse then {:.3} A", ["hart H-gnd", "hart L-gnd", "hart H-L", "nerv H-gnd", "nerv L-gnd", "nerv H-L"][k as usize], sh.hh, sh.hd, if sh.hd > 45.0 { " OVER" } else { "" }, sh.nd, sh.r51, sh.r36, sh.fh, best.0, best.1, hotfuse); } }
    }
    // How much current the chip must not fall short of, for the terminator-open case.
    println!("\n== hart's terminator open, 58.1 V on CAN_H: volts between the lines against the chip's resistance per line, bias off");
    for (nerv, rn, name) in [(Nerv::None, 1e9, "nerv not plugged in"), (Nerv::Hgv, 15e3, "nerv HGV 15 k, R36 open"), (Nerv::Hgv, 40e3, "nerv HGV 40 k, R36 open"), (Nerv::Iso, 15e3, "nerv iso 15 k, R36 open"), (Nerv::Iso, 40e3, "nerv iso 40 k, R36 open")] {
        println!("{name}: {}", [10e3, 20e3, 30e3, 45e3, 60e3, 100e3, 200e3, 1e6].iter().map(|r| { let o = |one| solve(&lo, &Case { v: 58.1, nerv, ht: false, nt: false, one, rh: *r, rn, ..base }).hd; format!("{:.0}k {:.1}/{:.1}", r / 1e3, o(false), o(true)) }).collect::<Vec<_>>().join("  ")); }
    println!("(second figure: one 15 k shorted)");
}
