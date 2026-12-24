//! nogn: a buck converter's upper switch stays on (U8 for 3.3 V, U6 for 5 V); how far the second board's rail gets before its eFuse (U44, U43) opens.
//! Capacitor sums, coil and threshold divider come from the netlist. Predicted. Not modelled: the eFuse's own current limit (it would only help), capacitor ESR and trace inductance, the feeding rail's own droop.
//! rail=3|5 in=V n2=uF for C958+C959 together (rail=5: uF more behind U43) k1=, k2= share of the other capacitors left, d=us delay, i1=, i2= A load, r2= ohm behind the eFuse, add= uF more on the main rail, ron= eFuse, fet= upper switch.
#[path = "../../../hart-check/src/loon.rs"]
#[allow(dead_code)]
mod loon;
use loon::{number, pin};
use std::collections::BTreeMap;

fn main() {
    let a: BTreeMap<String, String> = std::env::args().skip(1).map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into())).expect("key=value")).collect();
    let known = ["loon", "rail", "in", "n2", "k1", "k2", "d", "i1", "i2", "r2", "add", "ron", "fet", "vov", "isat", "lk", "dt"];
    for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let o = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap());
    let (parts, odd) = loon::read_all(&std::fs::read_to_string(&a["loon"]).unwrap());
    assert!(odd.is_empty(), "netlist: {odd:?}");
    let val = |r: &str| number(&parts.iter().find(|p| p.refdes == r).unwrap().value).unwrap();
    let five = o("rail", 3.0) == 5.0;
    let (buck, coil, fuse, main, second, v0, up, low) = if five { ("U6", "L3", "U43", "+5V", "+5V_S2", 5.0, "R1028", "R1029") } else { ("U8", "L5", "U44", "+3V3", "+3V3_S2", 3.3, "R1032", "R1033") };
    // The wiring this stands on: eFuse between the rails, its OVLO divider on the main rail.
    assert!(pin(&parts, fuse, "5") == main && pin(&parts, fuse, "6") == second && pin(&parts, fuse, "2") == pin(&parts, low, "1") && pin(&parts, up, "1") == main, "{fuse} is wired differently");
    assert!(parts.iter().any(|p| p.refdes == buck) && [pin(&parts, coil, "1"), pin(&parts, coil, "2")].contains(&main.to_string()), "{coil} does not feed {main}");
    let sum = |net: &str| parts.iter().filter(|p| p.refdes.starts_with('C') && !["C958", "C959"].contains(&p.refdes.as_str()) && p.pins.values().any(|x| x == net) && p.pins.values().any(|x| x == "GND")).filter_map(|p| number(&p.value).or_else(|| p.value.split(' ').find_map(number))).sum::<f64>();
    let (n1, n2) = (sum(main), sum(second));
    let c1 = n1 * o("k1", 1.0) + o("add", 0.0) * 1e-6;
    let c2 = n2 * o("k2", 1.0) + o("n2", if five { 0.0 } else { 30.0 }) * 1e-6;
    // TPS25947: OVLO rises at 1.2 V, 1.18 to 1.22 V. TPS629210 upper switch 250 mOhm, DFE252012PD-2R2M 84 mOhm; LMR51440 and XAL6030-332 about 100 mOhm in all.
    let vov = o("vov", 1.22 * (1.0 + val(up) / val(low)));
    let (l0, rs, isat) = (val(coil).max(1e-6) * o("lk", 1.0), o("fet", if five { 0.10 } else { 0.30 }), o("isat", if five { 12.0 } else { 3.5 }));
    let (vin, d, i1, i2, ron, r2, h) = (o("in", if five { 12.6 } else { 5.0 }), o("d", 1.2) * 1e-6, o("i1", 0.0), o("i2", 0.0), o("ron", 0.028), o("r2", 0.0), o("dt", 0.5) * 1e-9);
    // Ripple peak at the start: about 0.3 A over the load at 3.3 V, 1 A at 5 V.
    let (mut i, mut v, mut w) = (i1 + i2 + if five { 1.0 } else { 0.3 }, v0, v0 - i2 * (ron + r2));
    let (mut t, mut over, mut open, mut top, mut most) = (0.0, None::<f64>, None::<f64>, w, v);
    while t < 200e-6 {
        let l = if i < isat { l0 } else { l0 * (0.3 + 0.7 * (-(i - isat) / isat).exp()) };
        if v > vov { over.get_or_insert(t); }
        if open.is_none() && over.is_some_and(|x| t >= x + d) { open = Some(t); }
        let f = if open.is_none() { (v - w) / (ron + r2) } else { 0.0 };
        i += (vin - v - rs * i) / l * h; v += (i - i1 - f) / c1 * h; if w > 0.5 || f > i2 { w += (f - i2) / c2 * h; }
        top = top.max(w); most = most.max(v); t += h;
    }
    println!("{main} {:.1} of {:.1} uF, {second} {:.1} uF, opens over {vov:.2} V | over at {:.1} us, open at {:.1} us | {second} at most {top:.2} V, {main} itself {most:.1} V", c1 * 1e6, n1 * 1e6, c2 * 1e6, over.unwrap_or(f64::NAN) * 1e6, open.unwrap_or(f64::NAN) * 1e6);
}
