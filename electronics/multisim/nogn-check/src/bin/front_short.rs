//! nogn from 2ef54b34: U6 (+5V) or U7 (+3V3_M2) shorted from VIN to SW, or its coil shorted, with an eFuse (U45, U46) between the converter's capacitors and the rail.
//! rail=33: U8 behind U47 (from 9359c4f0), with +3V3_S2 behind U44 and R1052.
//! rail=5|3 fault=chip|coil in=V d=us (eFuse's delay) k1=, k2= share of the rail's and the second board's capacitors left, kf= tolerance of the three in front, lk= coil, i= A load, fet= ohm, ls= nH left when the coil is shorted.
//! fault=coil: on=ns limits each pulse (the chip's own current limit), on=0 leaves the upper switch on for good, the upper bound.
//! Capacitor sums and dividers come from the netlist. Predicted. Not modelled: the eFuse's own current limit (it would only help), ESR, the input's droop, the converter's lower switch turning on into the short.
#[path = "../../../hart-check/src/loon.rs"]
#[allow(dead_code)]
mod loon;
use loon::{number, pin};
use std::collections::BTreeMap;

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into())).expect("key=value")).collect();
    let known = ["loon", "rail", "fault", "in", "d", "k1", "k2", "kf", "lk", "i", "fet", "ls", "on", "fs", "ron", "dt", "bias"];
    for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let o = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap());
    let (parts, odd) = loon::read_all(&std::fs::read_to_string(&a["loon"]).unwrap());
    assert!(odd.is_empty(), "netlist: {odd:?}");
    let val = |r: &str| number(&parts.iter().find(|p| p.refdes == r).unwrap().value).unwrap();
    let five = o("rail", 5.0) == 5.0; let third = o("rail", 5.0) == 33.0; let two = five || third;
    let (buck, coil, fuse, front, main, v0, up, low, isat) = if five { ("U6", "L3", "U45", "P5_OUT", "+5V", 5.0, "R1045", "R1046", 12.0) } else if third { ("U8", "L5", "U47", "L33_OUT", "+3V3", 3.32, "R1055", "R1056", 3.5) } else { ("U7", "L4", "U46", "M2_OUT", "+3V3_M2", 3.33, "R1049", "R1050", 14.0) };
    let wired = |fuse: &str, a: &str, b: &str, up: &str, low: &str| pin(&parts, fuse, "5") == a && pin(&parts, fuse, "6") == b && pin(&parts, fuse, "2") == pin(&parts, low, "1") && pin(&parts, up, "1") == a && pin(&parts, up, "2") == pin(&parts, low, "1");
    assert!(wired(fuse, front, main, up, low) && (!five || wired("U43", "+5V", "+5V_S2", "R1028", "R1029")) && (!third || wired("U44", "+3V3", "S2_3V3A", "R1032", "R1033")), "an eFuse is wired differently");
    assert!(parts.iter().any(|p| p.refdes == buck) && pin(&parts, coil, "2") == front, "{coil} does not feed {front}");
    let sum = |net: &str| parts.iter().filter(|p| p.refdes.starts_with('C') && p.pins.values().any(|x| x == net) && p.pins.values().any(|x| x == "GND")).filter_map(|p| number(&p.value).or_else(|| p.value.split(' ').find_map(number))).sum::<f64>();
    let (nf, n1, n2) = (sum(front), sum(main), if five { sum("+5V_S2") } else if third { sum("+3V3_S2") + sum("S2_3V3A") } else { 0.0 });
    let (c1, c2) = (n1 * o("k1", 1.0), (n2 * o("k2", 1.0)).max(1e-9));
    // 25 V X5R 1210: about 0.8 left at 5 V, 0.45 at 12 V, 0.25 at 25 V, the same curve as in fault12.
    let cf = |v: f64| nf * o("kf", 1.0) * if o("bias", 1.0) > 0.0 { 0.15 + 0.85 / (1.0 + (v / 9.0).powi(2)) } else { 1.0 };
    let vov = 1.223 * (1.0 + val(up) / val(low)); let vo2 = if five { 1.223 * (1.0 + val("R1028") / val("R1029")) } else if third { 1.223 * (1.0 + val("R1032") / val("R1033")) } else { 1e9 }; let r2 = if third { val("R1052") } else { 0.0 };
    let shorted = a.get("fault").is_some_and(|x| x == "coil");
    let (l0, rs) = (if shorted { o("ls", 20.0) * 1e-9 } else { val(coil).max(1e-6) * o("lk", 1.0) }, o("fet", if shorted { 0.09 } else if third { 0.30 } else { 0.05 }));
    let (vin, d, load, ron, h) = (o("in", if third { 5.1 } else { 12.6 }), o("d", 1.2) * 1e-6, o("i", 0.0), o("ron", 0.028), o("dt", 0.2) * 1e-9);
    let (on, period) = (o("on", 0.0) * 1e-9, 1e6 / o("fs", 500.0) * 1e-9);
    let (mut i, mut f, mut v, mut w) = (load + 1.0, v0, v0, v0);
    let (mut t, mut over, mut open, mut open2, mut over2) = (0.0, None::<f64>, None::<f64>, None::<f64>, None::<f64>);
    let (mut mf, mut mv, mut mw, mut mi, mut ie) = (f, v, w, 0.0f64, 0.0f64);
    while t < 200e-6 {
        let l = if shorted || i < isat { l0 } else { l0 * (0.3 + 0.7 * (-(i - isat) / isat).exp()) };
        if f > vov { over.get_or_insert(t); } if v > vo2 { over2.get_or_insert(t); }
        if open.is_none() && over.is_some_and(|x| t >= x + d) { open = Some(t); } if open2.is_none() && over2.is_some_and(|x| t >= x + d) { open2 = Some(t); }
        let q = if open.is_none() { (f - v) / ron } else { 0.0 }; let q2 = if two && open2.is_none() { (v - w) / (ron + r2) } else { 0.0 };
        let high = !shorted || on == 0.0 || t % period < on;
        let sw = if high { vin - rs * i } else if i > 0.0 { -0.7 } else { f };
        i += (sw - f) / l * h; if !high && i < 0.0 { i = 0.0; }
        f += (i - q) / cf(f) * h; v += (q - q2 - load) / c1 * h; if two { w += q2 / c2 * h; }
        mf = mf.max(f); mv = mv.max(v); mw = mw.max(w); mi = mi.max(i); ie = ie.max(q); t += h;
    }
    let us = |x: Option<f64>| x.map_or("never".into(), |x| format!("{:.1} us", x * 1e6));
    println!("front {:.0} uF, {main} {:.1} of {:.1} uF{} | {fuse} over {vov:.2} V at {}, open at {} | {main} at most {mv:.2} V{} | in front {mf:.1} V | coil {mi:.0} A, eFuse {ie:.0} A", nf * 1e6, c1 * 1e6, n1 * 1e6, if two { format!(", second board {:.1} uF", c2 * 1e6) } else { String::new() }, us(over), us(open), if two { format!(", second board {mw:.2} V") } else { String::new() });
}
