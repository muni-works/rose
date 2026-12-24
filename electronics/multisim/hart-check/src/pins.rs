//! The whole board at rest, every chip pin by number: is each supply up, each input where the chip needs it, nothing over its rating.
//! Pin numbers and limits are from the datasheets (BQ76952 SLUSE13B, BQ77216 SLUSE36L, LM5164 SNVSAU4, RP2350, ISOW1044 SLLSFF7), never from the netlist.
use crate::loon::{self, number, pin, Part};
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::board::BoardBuilder;
use vcad_ecad_sim::circuit::power::{ClampModel, PowerDevice};
use vcad_ecad_sim::circuit::{BjtModel, Device, MosfetModel, Polarity};

const GND: &str = "B_NEG";

/// Ratings start at -0.3 V; an unused pin can't break one.
fn when_max(lo: f64) -> bool { lo == -0.3 }

/// Sum of the capacitors straight between two nets.
fn caps(parts: &[Part], a: &str, b: &str) -> f64 {
    between(parts, 'C', a, b).iter().filter_map(|p| number(&p.value)).sum()
}
fn between<'a>(parts: &'a [Part], kind: char, a: &str, b: &str) -> Vec<&'a Part> {
    parts.iter().filter(|p| p.refdes.starts_with(kind) && p.pins.len() == 2 && { let v: Vec<&String> = p.pins.values().collect(); v[0] == a && v[1] == b || v[0] == b && v[1] == a }).collect()
}
/// Resistance straight between two nets.
fn ohms(parts: &[Part], a: &str, b: &str) -> f64 {
    let g: f64 = between(parts, 'R', a, b).iter().filter_map(|p| number(&p.value)).map(|r| 1.0 / r).sum();
    if g > 0.0 { 1.0 / g } else { f64::INFINITY }
}
fn volts_rating(v: &str) -> Option<f64> { v.split_whitespace().find_map(|w| w.strip_suffix('V').and_then(|x| x.parse().ok())) }

pub fn run(parts: &[Part], pack: f64, max: bool) -> Result<(), String> {
    let mut bad: Vec<String> = crate::rules::run(parts, max);
    bad.extend(crate::clamps::backwards(parts));
    let mut seen: Vec<String> = vec![];
    let u = |r: &str, n: &str| pin(parts, r, n);
    // ---- 1. Rules on what sits next to a pin.
    let range = |bad: &mut Vec<String>, what: String, x: f64, lo: f64, hi: f64| if !(lo..=hi).contains(&x) { bad.push(format!("FAIL {what}: {x:.3e}, needs {lo:.2e} to {hi:.2e}")) };
    for (chip, pins, gnd) in [("U1", vec!["17"], GND), ("U2", vec!["21"], GND), ("U3", vec!["47", "61"], GND), ("U4", vec!["4"], GND), ("U7", vec!["1", "9"], GND), ("U5", vec!["2", "4", "6", "10"], GND), ("U5", vec!["11", "15", "16", "17"], "CAN_GND")] {
        for n in pins { let g = u(chip, n); if g != gnd { bad.push(format!("FAIL {chip}.{n}: a ground pin on {g}, not {gnd}")) } }
    }
    let cell = |k: usize| ["16", "15", "14", "13", "12", "11", "10", "9", "8", "7", "6", "5", "4", "3", "2", "1", "48"][k];
    let sec = |k: usize| ["", "20", "19", "18", "17", "14", "13", "12", "11", "10", "9", "8", "7", "6", "5", "4", "3"][k];
    let tap = |k: usize| u("J2", &(k + 1).to_string());
    let below = |k: usize| if k == 12 { u("U1", cell(16)) } else { u("U1", cell(k)) };
    for k in 0..=12usize {
        range(&mut bad, format!("U1 cell input {k}: series resistor"), ohms(parts, &below(k), &tap(k)), 15.0, 100.0);
        if k > 0 { range(&mut bad, format!("U1 cell input {k}: filter capacitor"), caps(parts, &below(k), &below(k - 1)), 100e-9, 470e-9); }
        if k > 0 {
            range(&mut bad, format!("U2 cell input {k}: series resistor (calibrated for 1 kOhm)"), ohms(parts, &u("U2", sec(k)), &tap(k)), 0.8e3, 1.2e3);
            let lo = if k == 1 { GND.into() } else { u("U2", sec(k - 1)) };
            range(&mut bad, format!("U2 cell input {k}: filter capacitor"), caps(parts, &u("U2", sec(k)), &lo), 50e-9, 220e-9);
        }
    }
    for (what, a, b, lo, hi) in [
        ("U1.47 BAT", u("U1", "47"), GND.to_string(), 0.1e-6, 10e-6), ("U1.46 charge pump to BAT", u("U1", "46"), u("U1", "47"), 100e-9, 2.2e-6), ("U1.24 REG18", u("U1", "24"), GND.into(), 1.8e-6, 22e-6),
        ("U1.35 REG1 and U3 supply", u("U1", "35"), GND.into(), 2e-6, 100e-6), ("U1.36 REGIN", u("U1", "36"), GND.into(), 0.5e-6, 200e-6), ("U2.2 VDD", u("U2", "2"), GND.into(), 50e-9, 1e-6), ("U7.2 VIN", u("U7", "2"), GND.into(), 4e-6, 100e-6),
        ("U7 BST to SW", u("U7", "7"), u("U7", "8"), 1.5e-9, 2.5e-9), ("U7 output", u("U1", "36"), GND.into(), 30e-6, 220e-6), ("U3 core supply", u("U3", "50"), GND.into(), 4.7e-6, 100e-6), ("U5.9 VDD", u("U5", "9"), GND.into(), 10e-6, 100e-6),
        ("U5.12 isolated output", u("U5", "12"), "CAN_GND".into(), 10e-6, 100e-6), ("U5.1 VIO", u("U5", "1"), GND.into(), 0.1e-6, 100e-6), ("U1 current-sense pins", u("U1", "18"), u("U1", "20"), 8e-9, 120e-9), ("U1.18 SRP", u("U1", "18"), GND.into(), 8e-9, 120e-9), ("U1.20 SRN", u("U1", "20"), GND.into(), 8e-9, 120e-9),
        ("U3.26 RUN", u("U3", "26"), GND.into(), 10e-9, 1e-6), ("crystal in", pin(parts, "Y1", "1"), GND.into(), 8e-12, 27e-12), ("crystal out", pin(parts, "Y1", "3"), GND.into(), 8e-12, 27e-12), ("Q17 slow start", u("Q17", "1"), u("Q17", "2"), 20e-9, 470e-9), ("CAN split", { let h = u("U5", "19"); parts.iter().find(|p| p.refdes.starts_with('R') && p.pins.values().any(|n| *n == h)).map_or("#none".into(), |p| p.pins.values().find(|n| **n != h).unwrap().clone()) }, "CAN_GND".into(), 1e-9, 100e-9),
    ] { range(&mut bad, format!("{what}: capacitance"), caps(parts, &a, &b), lo, hi); }
    range(&mut bad, "U7 frequency from RON (Hz)".into(), 5.0 * 2500e6 / ohms(parts, &u("U7", "4"), GND), 250e3, 400e3);
    range(&mut bad, "U7 inductor".into(), between(parts, 'L', &u("U7", "8"), &u("U1", "36")).iter().filter_map(|p| number(&p.value)).sum(), 33e-6, 100e-6);
    range(&mut bad, "U3 core inductor".into(), between(parts, 'L', &u("U3", "48"), &u("U3", "50")).iter().filter_map(|p| number(&p.value)).sum(), 2.2e-6, 4.7e-6);
    range(&mut bad, "crystal resistor".into(), ohms(parts, &u("U3", "22"), &pin(parts, "Y1", "3")), 100.0, 2.2e3);
    // Buck ripple injection, from the LM5164 sheet's sizing rules at 300 kHz.
    let hop = |a: &str, k: char| parts.iter().filter(|p| p.refdes.starts_with(k) && p.pins.len() == 2 && p.pins.values().any(|n| n == a)).filter_map(|p| p.pins.values().find(|n| *n != a).map(|n| (n.clone(), number(&p.value).unwrap_or(f64::NAN)))).collect::<Vec<_>>();
    let (vo, fb) = (u("U1", "36"), u("U7", "5"));
    let ra = hop(&u("U7", "8"), 'R').into_iter().find(|(n, _)| caps(parts, n, &vo) > 0.0);
    let (rn, rv) = ra.unwrap_or(("#none".into(), f64::INFINITY));
    range(&mut bad, "U7 ripple network, R x C (s)".into(), rv * caps(parts, &rn, &vo), 2e-4, 9e-4);
    range(&mut bad, "U7 ripple network, C to the output".into(), caps(parts, &rn, &vo), 440e-12, 10e-9);
    range(&mut bad, "U7 ripple network, C to feedback".into(), caps(parts, &rn, &fb), 50e-12, 1e-9);
    // Series resistors that filter a supply pin or limit the current into a pin.
    let ser = |net: &str| hop(net, 'R').into_iter().filter(|(n, _)| n != GND).map(|x| x.1).fold(f64::INFINITY, f64::min);
    for (what, net, lo, hi) in [("U1.47 BAT", u("U1", "47"), 50.0, 300.0), ("U1.42 PACK", u("U1", "42"), 5e3, 20e3), ("U1.41 LD", u("U1", "41"), 5e3, 20e3), ("U2.2 VDD", u("U2", "2"), 100.0, 1e3), ("U7.2 VIN damping", u("U7", "2"), 1.0, 20.0)] { range(&mut bad, format!("{what}: series resistor"), ser(&net), lo, hi); }
    // PACK and LD see the bus through 10 k and allow 85 V; the bus clamp lets 93.6 V through.
    for n in ["42", "41"] { let x = u("U1", n); if !parts.iter().any(|p| p.refdes.starts_with('D') && p.pins.get("1") == Some(&x) && p.pins.get("2").is_some_and(|g| g == GND)) { bad.push(format!("FAIL U1.{n}: no clamp to {GND}, and the bus can reach 93.6 V")) } }
    // REGIN wants its own small ceramic beside the buck's output capacitors.
    if !parts.iter().any(|p| p.refdes.starts_with('C') && number(&p.value).is_some_and(|c| (0.4e-6..=4.7e-6).contains(&c)) && p.pins.values().any(|n| *n == vo) && p.pins.values().any(|n| n == GND)) { bad.push("FAIL U1.36 REGIN: no 0.4 to 4.7 uF capacitor of its own".into()) }
    // Every sense shunt reaches both current-sense pins through 50 to 200 ohm.
    for p in parts.iter().filter(|p| p.refdes.starts_with('R') && p.pins.len() == 4) { for (tap, pin) in [("2", "18"), ("3", "20")] {
        let t = p.pins.get(tap).cloned().unwrap_or_default();
        let t = [t.clone(), p.pins.get(if tap == "2" { "3" } else { "2" }).cloned().unwrap_or_default()];
        let x = t.iter().map(|t| ohms(parts, t, &u("U1", pin))).fold(f64::INFINITY, f64::min);
        range(&mut bad, format!("{} to U1.{pin}: sense resistor", p.refdes), x, 50.0, 200.0);
    } }
    // Signals that must join exactly these pins, each on a net of its own.
    let links: Vec<(&str, Vec<(&str, &str)>)> = vec![
        ("I2C data", vec![("U3", "2"), ("U1", "27")]), ("I2C clock", vec![("U3", "3"), ("U1", "26")]), ("AFE alert", vec![("U3", "7"), ("U1", "25")]), ("AFE reset", vec![("U3", "8"), ("U1", "33")]), ("interlock", vec![("U3", "9"), ("U1", "30")]),
        ("CAN transmit", vec![("U3", "4"), ("U5", "3")]), ("CAN receive", vec![("U3", "5"), ("U5", "5")]), ("flash select", vec![("U3", "60"), ("U4", "1")]), ("flash clock", vec![("U3", "56"), ("U4", "6")]), ("flash 0", vec![("U3", "57"), ("U4", "5")]),
        ("flash 1", vec![("U3", "59"), ("U4", "2")]), ("flash 2", vec![("U3", "58"), ("U4", "3")]), ("flash 3", vec![("U3", "55"), ("U4", "7")]), ("CAN high", vec![("U5", "19"), ("J6", "1")]), ("CAN low", vec![("U5", "18"), ("J6", "2")]), ("CAN ground", vec![("U5", "11"), ("J6", "4")]),
        ("crystal in", vec![("U3", "21"), ("Y1", "1")]), ("debug clock", vec![("U3", "24"), ("J4", "3")]), ("debug data", vec![("U3", "25"), ("J4", "4")]), ("run", vec![("U3", "26"), ("J4", "5")]), ("boot select", vec![("U3", "60"), ("J4", "6")]), ("CAN supply switch", vec![("U3", "13"), ("Q18", "1")]), ("CAN supply", vec![("Q17", "3"), ("U5", "9")]),
        ("wake", vec![("U1", "22")]), ("button", vec![("U3", "37")]), ("isolated 5 V", vec![("U5", "12"), ("U5", "13"), ("U5", "20")]),
    ];
    let mut owner: BTreeMap<String, &str> = BTreeMap::new();
    for (what, pins) in &links {
        let nets: Vec<String> = pins.iter().map(|(c, n)| u(c, n)).collect();
        if nets.iter().any(|n| *n != nets[0]) { bad.push(format!("FAIL {what}: {} are on {}", pins.iter().map(|(c, n)| format!("{c}.{n}")).collect::<Vec<_>>().join(", "), nets.join(", "))) }
        if [GND, "+3V3", "+5V", "PACK_POS", "B_FUSED"].contains(&nets[0].as_str()) { bad.push(format!("FAIL {what}: on the supply net {}", nets[0])) }
        if let Some(o) = owner.insert(nets[0].clone(), what) { if o != *what && !(o == "flash select" && *what == "boot select") { bad.push(format!("FAIL {what}: shares {} with {o}", nets[0])) } }
    }

    // ---- 2. The board solved at rest.
    let mut b = BoardBuilder::new(&[], vec![], GND).unwrap();
    let mut lost: Vec<String> = vec![];
    for p in parts {
        let r = p.refdes.as_str();
        let q = |n: &str| p.pins.get(n).cloned().unwrap_or_else(|| format!("#open {r}.{n}"));
        let v = p.value.as_str();
        let clamp = |b: &mut BoardBuilder, a: String, k: String, m: ClampModel| { let (a, k) = (b.net(&a), b.net(&k)); b.add(Device::Power(PowerDevice::Clamp { a, k, model: m })); };
        let z = |v: f64| ClampModel { v_br: v, i_test: 2e-3, r_br: 10.0, v_f0: 0.7, r_f: 1.0 };
        let val = number(v);
        match r.as_bytes()[0] {
            b'R' if p.pins.len() == 4 => { let n = ["1", "2", "3", "4"].map(|x| b.net(&q(x))); b.add(Device::Resistor { p: n[0], n: n[3], r: val.unwrap_or(1e-3) }); b.add(Device::Resistor { p: n[0], n: n[1], r: 0.01 }); b.add(Device::Resistor { p: n[3], n: n[2], r: 0.01 }); }
            b'R' | b'T' if r.starts_with("TP") => {}
            b'R' | b'T' => { let (x, y) = (b.net(&q("1")), b.net(&q("2"))); match val { Some(o) => { b.add(Device::Resistor { p: x, n: y, r: o.max(1e-3) }); } None => bad.push(format!("FAIL {r}: no value in \"{v}\"")) } }
            b'L' => { let (x, y) = (b.net(&q("1")), b.net(&q("2"))); b.add(Device::Resistor { p: x, n: y, r: 0.1 }); }
            b'C' => { let (x, y) = (b.net(&q("1")), b.net(&q("2"))); b.add(Device::Capacitor { p: x, n: y, c: val.unwrap_or(1e-9) }); }
            b'D' if v.contains("BAT54S") => { let (a, k, c) = (q("1"), q("2"), q("3")); clamp(&mut b, a, c.clone(), ClampModel::rectifier(0.25, 1.0)); clamp(&mut b, c, k, ClampModel::rectifier(0.25, 1.0)); }
            b'D' => {
                let m = if v.contains("16V") { z(16.0) } else if v.contains("15V") { z(15.0) } else if v.contains("C75") { z(75.0) } else if v.contains("C68") { z(68.0) } else if v.contains("SMF60A") { z(66.7) } else if v.contains("SMDJ51A") { z(56.7) } else if v.contains("SMDJ58A") { z(67.8) }
                    else if v.contains("green") { ClampModel::rectifier(2.0, 10.0) } else if v.contains("STPST") { ClampModel::rectifier(0.45, 0.003) } else if v.contains("4148") || v.contains("BAS21") || v.contains("BAS16") || v.contains("ES1D") { ClampModel::rectifier(0.65, 0.5) } else { bad.push(format!("FAIL {r}: no model for \"{v}\"")); continue };
                clamp(&mut b, q("2"), q("1"), m);
            }
            b'Q' => {
                let (x, y, w) = (q("1"), q("2"), q("3"));
                let n = (b.net(&x), b.net(&y), b.net(&w));
                let fet = |kp, vt0, polarity| Device::Mosfet { d: n.2, g: n.0, s: n.1, model: MosfetModel { kp, vt0, lambda: 0.0, polarity } };
                let bjt = |polarity| Device::Bjt { c: n.2, b: n.0, e: n.1, model: BjtModel { is: 1e-14, beta_f: 80.0, beta_r: 2.0, polarity } };
                for (i, j, c) in [(n.0, n.1, 100e-12), (n.0, n.2, 30e-12), (n.2, n.1, 100e-12)] { b.add(Device::Capacitor { p: i, n: j, c }); }
                if v.contains("IPT0") { b.add(fet(200.0, 3.0, Polarity::N)); clamp(&mut b, y, w, ClampModel::rectifier(0.7, 0.002)); }
                else if v.contains("2N7002") || v.contains("BSS123") { b.add(fet(0.2, 2.0, Polarity::N)); clamp(&mut b, y, w, ClampModel::rectifier(0.7, 0.5)); }
                else if v.contains("ZXMP10A13F") { b.add(fet(0.14, -3.0, Polarity::P)); clamp(&mut b, w, y, ClampModel::rectifier(0.7, 0.3)); }
                else if v.contains("AO3401") { b.add(fet(10.0, -0.9, Polarity::P)); clamp(&mut b, w, y, ClampModel::rectifier(0.7, 0.1)); }
                else if v.contains("NPN") { b.add(bjt(Polarity::N)); } else if v.contains("PNP") { b.add(bjt(Polarity::P)); } else { bad.push(format!("FAIL {r}: no model for \"{v}\"")) }
            }
            b'U' | b'J' | b'Y' | b'S' | b'B' | b'F' | b'#' => {}
            b'P' => {}
            _ => lost.push(r.into()),
        }
    }
    // Sources behind a resistance: value set each step.
    let src = |b: &mut BoardBuilder, net: &str, v: f64, r: f64| { let x = b.net(&format!("#s {net} {r} {v}")); let n = b.net(net); let id = b.add(Device::VSource { p: x, n: 0, v }); (id, b.add(Device::Resistor { p: x, n, r })) };
    let vc = pack / 12.0;
    for k in 1..=12 { src(&mut b, &tap(k), vc * k as f64, 0.05); }
    src(&mut b, "B_FUSED", pack, 0.01);
    let load = { let (a, k) = (b.net("PACK_POS"), b.net("PACK_NEG")); b.add(Device::Resistor { p: a, n: k, r: 1e4 }) };
    // The robot-side plug joins the interlock and the CAN ground to P-.
    let s3 = { let (a, k) = (b.net(&u("J6", "3")), b.net("PACK_NEG")); b.add(Device::Resistor { p: a, n: k, r: 0.1 }) };
    let s3up = { let (a, k) = (b.net("B_FUSED"), b.net(&u("J6", "3"))); b.add(Device::Resistor { p: a, n: k, r: 1e9 }) };
    { let (a, k) = (b.net("CAN_GND"), b.net("PACK_NEG")); b.add(Device::Resistor { p: a, n: k, r: 0.1 }); }
    // Pack thermistors on the harness, 10 k at 25 C.
    for n in ["14", "15"] { let a = b.net(&u("J2", n)); b.add(Device::Resistor { p: a, n: 0, r: 10e3 }); }
    let btn = { let (a, k) = (b.net(&u("SW1", "1")), b.net(&u("SW1", "2"))); b.add(Device::Resistor { p: a, n: k, r: 1e9 }) };
    // U1. Outputs CHG and DSG 11 V over BAT; PDSG at BAT; thermistor pins pulled to 1.8 V by 18 k.
    for (n, v, r) in [("46", pack + 10.0, 5e3), ("45", pack + 10.0, 2500.0), ("43", pack + 10.0, 2500.0), ("39", pack - 0.7, 2000.0), ("24", 1.8, 5.0), ("21", 1.8, 18e3), ("23", 1.8, 18e3), ("31", 1.8, 18e3), ("22", 4.5, 5e5)] { src(&mut b, &u("U1", n), v, r); }
    let reg1 = src(&mut b, &u("U1", "35"), 0.0, 1.0).0;
    // A TPS709 3.3 V regulator between REG1 and +3V3: 1 OUT, 3 and 7 GND, 4 EN, 6 IN. It needs 2.7 V at IN plus its dropout and 0.9 V at EN.
    let ldo = parts.iter().find(|p| p.value.contains("TPS70933")).map(|p| p.refdes.clone());
    let ldo_src = ldo.as_ref().map(|r| {
        for n in ["3", "7"] { let g = u(r, n); if g != GND { bad.push(format!("FAIL {r}.{n}: a ground pin on {g}, not {GND}")) } }
        range(&mut bad, format!("{r} output: capacitance"), caps(parts, &u(r, "1"), GND), 2e-6, 100e-6);
        range(&mut bad, format!("{r} input: capacitance"), caps(parts, &u(r, "6"), GND), 0.9e-6, 220e-6);
        range(&mut bad, format!("{r}.4 EN: pull-down"), ohms(parts, &u(r, "4"), GND), 10e3, 1e6);
        if u(r, "4") != u("U1", "35") { bad.push(format!("FAIL {r}.4 EN: on {}, not on U1's REG1", u(r, "4"))) }
        src(&mut b, &u(r, "1"), 0.0, 0.5).0
    });
    let sw = src(&mut b, &u("U7", "8"), 0.0, 0.05).0;
    let lx = src(&mut b, &u("U3", "48"), 0.0, 0.05).0;
    let iso = src(&mut b, &u("U5", "12"), 0.0, 1.0).0;
    let cout = src(&mut b, &u("U2", "22"), 0.0, 1e3).0;
    let out = |b: &mut BoardBuilder, n: &str| src(b, &u("U3", n), 0.0, 40.0).0;
    let can_en = out(&mut b, "13");
    let leds = ["33", "34", "35", "36"].map(|n| out(&mut b, n));
    { let n = b.net(&u("U3", "37")); let x = b.net("#btn pull"); b.add(Device::VSource { p: x, n: 0, v: 3.3 }); b.add(Device::Resistor { p: x, n, r: 50e3 }); }
    // Currents drawn: MCU 60 mA, flash 15, CAN logic 5, core 50, CAN converter 100 mA, buck input 1.3 W.
    for (r, n, ohm) in [("U3", "1", 55.0), ("U4", "8", 220.0), ("U5", "1", 660.0), ("U3", "6", 22.0), ("U5", "9", 50.0), ("U7", "2", 1.8e3), ("U1", "47", 5e4), ("U2", "2", 5e6)] { let x = b.net(&u(r, n)); b.add(Device::Resistor { p: x, n: 0, r: ohm }); }
    for r in ["U1", "U2", "U3", "U4", "U5", "U7"] { let Some(p) = parts.iter().find(|p| p.refdes == r) else { bad.push(format!("FAIL {r} is missing")); continue }; for n in p.pins.values() { let x = b.net(n); b.add(Device::Resistor { p: x, n: 0, r: 2e7 }); } }
    let mut s = b.build(1e-3);
    s.env().set_newton_tolerance(1e-5);
    let g = pack + 10.0;
    let mut seeds: Vec<(String, f64)> = ["B_FUSED", "FET_MID", "PACK_POS", "AFE_BAT", "AFE_BAT_D", "BUCK_D", "BUCK_VIN", "LAT_N", "LAT_PB", "LAT_PD", "CHG_OFF", "CHG_PD", "DSG_OFF", "DSG_PD", "AFE_LD", "AFE_PACK", "PDSG_G", "SEC_VDD", "DSG_SWG"].iter().map(|n| (n.to_string(), pack)).collect();
    seeds.extend(["AFE_CHG", "AFE_DSG", "CHG_DRV", "DSG_DRV", "CHG_GB", "DSG_GB", "DSG_SW", "DSG_SWB", "DSG_SWPD", "CHG_G1", "CHG_G2", "CHG_G3", "CHG_G4", "DSG_G1", "DSG_G2", "DSG_G3", "DSG_G4"].iter().map(|n| (n.to_string(), g)));
    seeds.extend((1..=12).flat_map(|k| [(tap(k), vc * k as f64), (below(k), vc * k as f64), (u("U2", sec(k)), vc * k as f64)]));
    s.precharge(&seeds.iter().map(|(a, b)| (a.as_str(), *b)).collect::<Vec<_>>());
    let get = |s: &vcad_ecad_sim::circuit::board::Board, r: &str, n: &str| s.volts(&u(r, n)).unwrap_or(0.0);
    let (mut vsw, mut vlx) = (0.0f64, 0.0f64);
    // Chips that regulate: follow their own feedback pins.
    let mut solve = |s: &mut vcad_ecad_sim::circuit::board::Board, steps: usize| -> Result<(), String> {
        for k in 0..steps {
            let up = get(s, "U7", "2") > 6.0 && get(s, "U7", "3") > 1.5;
            vsw = if up { (vsw + (1.2 - get(s, "U7", "5")).clamp(-0.3, 0.3)).clamp(0.0, get(s, "U7", "2")) } else { 0.0 };
            let core = get(s, "U3", "49") > 2.7 && get(s, "U3", "26") > 1.0;
            vlx = if core { (vlx + 0.3 * (1.1 - get(s, "U3", "50"))).clamp(0.0, get(s, "U3", "49")) } else { 0.0 };
            let r1 = if get(s, "U1", "36") > 4.1 { 3.3 } else { (get(s, "U1", "36") - 0.3).max(0.0) };
            let vi = if get(s, "U5", "9") > 4.4 { 5.0 } else { 0.0 };
            if let (Some(r), Some(id)) = (&ldo, ldo_src) { let x = get(s, r, "6"); let v = if x > 2.7 && get(s, r, "4") > 0.9 { (x - 0.3).min(3.3) } else { 0.0 }; s.env().set_value(id, v); }
            for (id, v) in [(sw, vsw), (lx, vlx), (reg1, r1), (iso, vi)] { s.env().set_value(id, v); }
            s.env().mark_discontinuity();
            // At rest only the end point matters: a hiccup on the way is fine, one near the end is not.
            if let Err(e) = s.step(if k < 120 { 1e-7 * 1.12f64.powi(k as i32) } else { 0.1 }) { if k + 20 > steps { return Err(e.to_string()) } }
        }
        Ok(())
    };
    // Pin, lowest and highest voltage. Everything here must hold at rest, robot plugged in, CAN on.
    let mut want: Vec<(String, String, f64, f64)> = vec![];
    { let mut w = |r: &str, n: &str, lo: f64, hi: f64| want.push((format!("{r}.{n}"), u(r, n), lo, hi));
        // 12 cells: U1 has the top cell on VC16 with VC12 to VC15 joined to VC11; U2 has V13 to V16 joined to V12.
        for k in 0..=16usize { let v = vc * if k == 16 { 12 } else { k.min(11) } as f64; w("U1", cell(k), v - 0.03, v + 0.03); let v = vc * k.min(12) as f64; if k > 0 { w("U2", sec(k), v - 0.03, v + 0.03); } }
        for (r, n, lo, hi) in [("U1", "47", pack - 2.0, pack), ("U1", "36", 4.6, 5.4), ("U1", "37", 4.6, 5.4), ("U1", "35", 3.1, 3.5), ("U1", "24", 1.7, 1.9), ("U1", "21", 0.5, 0.8), ("U1", "23", 0.5, 0.8), ("U1", "31", 0.5, 0.8), ("U1", "18", -0.01, 0.01), ("U1", "20", -0.01, 0.01),
            ("U1", "29", -0.1, 0.4), ("U1", "30", -0.1, 0.5), ("U1", "33", -0.1, 0.4), ("U1", "28", -0.1, 0.4), ("U1", "32", -0.1, 0.4), ("U1", "25", 2.6, 3.5), ("U1", "26", 2.6, 3.5), ("U1", "27", 2.6, 3.5), ("U1", "22", 1.5, 5.0), ("U1", "41", pack - 2.0, pack), ("U1", "42", pack - 2.0, pack),
            ("U2", "2", pack - 1.0, pack), ("U2", "24", -0.1, 0.1), ("U7", "2", pack - 2.0, pack), ("U7", "3", 1.8, pack), ("U7", "5", 1.15, 1.25),
            ("U3", "44", 3.1, 3.5), ("U3", "46", 3.1, 3.5), ("U3", "49", 3.1, 3.5), ("U3", "53", 3.1, 3.5), ("U3", "54", 3.1, 3.5), ("U3", "6", 1.05, 1.15), ("U3", "23", 1.05, 1.15), ("U3", "39", 1.05, 1.15), ("U3", "50", 1.05, 1.15),
            ("U3", "26", 2.6, 3.5), ("U3", "60", 2.6, 3.5), ("U3", "9", -0.1, 0.5), ("U3", "10", 2.6, 3.5), ("U3", "12", 2.6, 3.5), ("U3", "8", -0.1, 0.4), ("U4", "8", 3.1, 3.5), ("U5", "1", 3.1, 3.5), ("U5", "9", 4.5, 5.4), ("U5", "12", 4.5, 5.4), ("U5", "20", 4.5, 5.4), ("U5", "13", 4.5, 5.4)] { w(r, n, lo, hi); }
        if let Some(r) = &ldo { for (n, lo, hi) in [("1", 3.15, 3.45), ("4", 2.9, 3.6), ("6", 3.6, 30.0)] { w(r, n, lo, hi); } }
        for n in ["1", "11", "20", "30", "38", "45"] { w("U3", n, 3.1, 3.5); }
    }
    let check = |s: &vcad_ecad_sim::circuit::board::Board, bad: &mut Vec<String>, when: &str, list: &[(String, String, f64, f64)]| for (p, net, lo, hi) in list {
        let v = s.volts(net).unwrap_or(f64::NAN);
        if net.starts_with("#open") && when_max(*lo) { continue }
        if !(*lo..=*hi).contains(&v) { bad.push(format!("FAIL {p} ({net}): {v:.2} V {when}, needs {lo:.2} to {hi:.2}")) }
    };
    // Absolute maximum, checked in every state.
    let mut most: Vec<(String, String, f64, f64)> = vec![];
    { let mut w = |r: &str, ns: &[&str], hi: f64| for n in ns { most.push((format!("{r}.{n}"), u(r, n), -0.3, hi)) };
        w("U1", &["25", "26", "27", "28", "29", "30", "33"], 5.5); w("U1", &["35", "36"], 6.0); w("U1", &["37"], 10.0); w("U1", &["24", "18", "20", "21", "23", "31"], 2.0); w("U1", &["22"], 5.5); w("U1", &["41", "42", "43", "45", "47", "39"], 85.0);
        w("U2", &["24"], 1.5); w("U2", &["2"], 85.0); w("U7", &["5"], 5.5); w("U7", &["2", "3"], 100.0);
        let io: Vec<String> = (2..=43).filter(|n| ![6, 11, 20, 21, 22, 23, 26, 30, 38, 39].contains(n)).map(|n: i32| n.to_string()).collect(); w("U3", &io.iter().map(|x| x.as_str()).collect::<Vec<_>>(), 3.8);
        w("U3", &["1", "26", "44", "53", "54"], 3.63); w("U3", &["6", "50"], 1.21); w("U4", &["1", "2", "3", "5", "6", "7", "8"], 3.8); w("U5", &["1", "9", "12", "20"], 6.0); }
    // Capacitors on what they see.
    let rated: Vec<(&Part, f64)> = parts.iter().filter(|p| p.refdes.starts_with('C')).filter_map(|p| volts_rating(&p.value).map(|v| (p, v))).collect();
    let limits = |s: &vcad_ecad_sim::circuit::board::Board, bad: &mut Vec<String>, when: &str| {
        check(s, bad, when, &most);
        for (p, r) in &rated { let v = s.volts(p.pins.values().next().unwrap()).unwrap_or(0.0) - s.volts(p.pins.values().nth(1).unwrap()).unwrap_or(0.0); if v.abs() > 0.8 * r { bad.push(format!("FAIL {}: {:.1} V {when} on a {r} V capacitor, limit 80 %", p.refdes, v.abs())) } }
    };
    s.env().set_value(can_en, 3.3); for l in leds { s.env().set_value(l, 3.3); }
    solve(&mut s, 320)?;
    if std::env::var("PINS").is_ok() { for p in parts.iter().filter(|p| p.refdes.starts_with('U')) { for (n, net) in &p.pins { println!("    {}.{n} {net} {:.3}", p.refdes, s.volts(net).unwrap_or(f64::NAN)); } } }
    check(&s, &mut bad, "at rest", &want); limits(&s, &mut bad, "at rest");
    for (n, l) in ["33", "34", "35", "36"].iter().zip(leds) { let i = { let o = s.env().observe(); -o.device_currents[l] }; if !(0.5e-3..=8e-3).contains(&i) { bad.push(format!("FAIL U3.{n}: LED current {:.2} mA, needs 0.5 to 8", i * 1e3)) } }
    let term = { let (h, l) = (u("U5", "19"), u("U5", "18")); let mid: Vec<String> = parts.iter().filter(|p| p.refdes.starts_with('R') && p.pins.values().any(|n| *n == h)).flat_map(|p| p.pins.values().filter(|n| **n != h).cloned().collect::<Vec<_>>()).collect(); mid.iter().map(|m| ohms(parts, &h, m) + ohms(parts, m, &l)).fold(f64::INFINITY, f64::min) };
    range(&mut bad, "CAN termination (ohm)".into(), term, 114.0, 126.0);
    let at = |r: &str, n: &str, lo: f64, hi: f64| vec![(format!("{r}.{n}"), u(r, n), lo, hi)];
    // Button pressed.
    s.env().set_value(btn, 0.1); solve(&mut s, 150)?;
    check(&s, &mut bad, "with the button pressed", &[at("U1", "22", -0.1, 0.4), at("U3", "37", -0.1, 0.8)].concat()); limits(&s, &mut bad, "with the button pressed"); s.env().set_value(btn, 1e9);
    // Interlock open, then its pin at pack voltage.
    s.env().set_value(s3, 1e9); solve(&mut s, 150)?;
    check(&s, &mut bad, "unplugged", &[at("U1", "30", 2.2, 5.5), at("U3", "9", 2.2, 3.8)].concat());
    s.env().set_value(s3up, 1.0); solve(&mut s, 150)?;
    check(&s, &mut bad, "with S3 at pack voltage", &[at("U1", "30", 2.2, 5.5), at("U3", "9", 2.2, 3.8)].concat());
    { let i = { s.volts("B_FUSED").unwrap_or(f64::NAN) - s.volts(&u("J6", "3")).unwrap_or(f64::NAN) }; if !(i.abs() <= 0.2e-3) { bad.push(format!("FAIL S3 at pack voltage feeds {:.1} mA towards +3V3, limit 0.2", i * 1e3)) } }
    s.env().set_value(s3up, 1e9); s.env().set_value(s3, 0.1);
    // CAN supply off.
    s.env().set_value(can_en, 0.0); solve(&mut s, 150)?;
    check(&s, &mut bad, "with CAN commanded off", &at("U5", "9", -0.1, 0.5)); s.env().set_value(can_en, 3.3);
    // U2 reports overvoltage, 6 V.
    s.env().set_value(cout, 6.5); solve(&mut s, 150)?;
    check(&s, &mut bad, "with U2 tripped", &[at("U1", "29", 2.0, 5.5), at("U3", "10", -0.1, 0.4), at("U3", "12", -0.1, 0.4)].concat()); limits(&s, &mut bad, "with U2 tripped");
    let _ = load;
    for x in &bad { println!("  {x}"); }
    seen.extend(["firmware settings", "what each chip does inside", "copper, footprints and placement"].map(String::from));
    if !lost.is_empty() { seen.push(format!("parts of unknown kind: {}", lost.join(" "))) }
    println!("  this run leaves out: {}", seen.join("; "));
    let _ = loon::number;
    if bad.is_empty() { println!("  PASS for the parts it models"); Ok(()) } else { Err(format!("{} limits failed", bad.len())) }
}
