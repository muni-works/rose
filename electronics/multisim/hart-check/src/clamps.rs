//! Which way round every diode sits, from its pin numbers and footprint, and what that does to the supplies.
//! Works on any board's loon file (`run=clamps`), not only hart's.
use crate::loon::{number, Part};
use std::collections::{BTreeMap, BTreeSet};
use vcad_ecad_sim::circuit::board::BoardBuilder;
use vcad_ecad_sim::circuit::power::{ClampModel, PowerDevice};
use vcad_ecad_sim::circuit::Device;

fn ground(n: &str) -> bool { n == "GND" || n == "B_NEG" || n == "PACK_NEG" || n == "0" || n.ends_with("_GND") || n.ends_with("GND_") || n == "PGND" || n == "AGND" }

enum Way { Both, One(Vec<(String, String)>), Unknown }
/// Anode and cathode nets. In KiCad's two-pad diode footprints pad 1 is the cathode, whatever the symbol shows:
/// `Device:D_TVS` draws a two-way part, but an SMBJ15A on D_SMB conducts forward from pad 2 to pad 1.
fn way(p: &Part) -> Way {
    let v = p.value.split_whitespace().next().unwrap_or("").to_uppercase();
    let at = |n: &str| p.pins.get(n).cloned().unwrap_or_else(|| format!("#open {}.{n}", p.refdes));
    if v.starts_with("PESD") || v.starts_with("USBLC") || (v.contains("SM") && v.trim_end_matches(|c: char| c == '-' || c == 'Q').ends_with("CA")) || p.value.contains("bidirectional") { return Way::Both }
    if v.starts_with("BAT54S") { return Way::One(vec![(at("1"), at("3")), (at("3"), at("2"))]) }
    if v.starts_with("BAT54C") { return Way::One(vec![(at("1"), at("3")), (at("2"), at("3"))]) }
    if v.starts_with("BAT54A") { return Way::One(vec![(at("3"), at("1")), (at("3"), at("2"))]) }
    // Small dual diodes in SOT-23.
    if v.starts_with("BAV70") { return Way::One(vec![(at("1"), at("3")), (at("2"), at("3"))]) }
    if v.starts_with("BAW56") { return Way::One(vec![(at("3"), at("1")), (at("3"), at("2"))]) }
    if v.starts_with("BAV99") { return Way::One(vec![(at("1"), at("3")), (at("3"), at("2"))]) }
    // TI's flat clamps, DRV package: 1 to 3 and the pad are ground, 4 to 6 the line (SLVSED4). One-way.
    if v.starts_with("TVS") && v.ends_with("DRVR") { return Way::One([("1", "4"), ("2", "5"), ("3", "6"), ("7", "4")].iter().map(|(a, k)| (at(a), at(k))).collect()) }
    // ST USB array: 2 ground, 5 supply, 1 and 3 the lines.
    if v.starts_with("USBLC6-2") { return Way::One(vec![(at("2"), at("5")), (at("2"), at("1")), (at("2"), at("3")), (at("1"), at("5")), (at("3"), at("5"))]) }
    // Three-pad Schottky, pads 1 and 2 anode, tab 3 cathode.
    if p.pins.len() == 3 && at("1") == at("2") && v.starts_with("FSV") { return Way::One(vec![(at("1"), at("3"))]) }
    let f = &p.foot;
    let known = f.starts_with("Diode_SMD:") || f.starts_with("LED_SMD:") || f.starts_with("Diode_THT:") || f.contains("SOD") || f.contains("SMA") || f.contains("SMB") || f.contains("SMC") || f.contains("SMF") || f.contains("DO-2") || f.contains("SMPC") || f.contains("TO-277") || f.contains("PSMF") || f.contains("DFN") || f.contains("ST_HU3PAK");
    if p.pins.len() == 2 && p.pins.contains_key("1") && p.pins.contains_key("2") && (known || f.is_empty()) { Way::One(vec![(at("2"), at("1"))]) } else { Way::Unknown }
}
/// A diode by its name, its schematic symbol or its footprint.
fn diode(p: &Part) -> bool {
    let named = p.refdes.starts_with('D') && p.refdes[1..].starts_with(|c: char| c.is_ascii_digit());
    named || p.symbol.starts_with("Device:D_") || p.symbol == "Device:D" || p.symbol.starts_with("Diode:") || p.symbol.starts_with("Device:LED") || p.value.starts_with("USBLC6-2") || (p.value.starts_with("TVS") && p.value.contains("DRVR")) || p.foot.starts_with("Diode_SMD:") || p.foot.starts_with("Diode_THT:") || p.foot.starts_with("LED_SMD:")
}
/// Protection parts whose direction this check does not judge: arrays and chips, and two-way clamps.
fn unjudged(parts: &[Part]) -> Vec<String> {
    let word = |p: &Part| { let t = format!("{} {} {}", p.value, p.symbol, p.foot).to_uppercase(); ["TVS", "ESD", "CLAMP", "USBLC", "TPD", "SURGE", "POWER_PROTECTION"].iter().any(|w| t.contains(w)) };
    parts.iter().filter(|p| !p.refdes.is_empty() && !p.refdes.starts_with(['R', 'C']) && !p.refdes.starts_with("FAB") && !p.refdes.starts_with("BB")).filter_map(|p| match (diode(p), way(p)) {
        (true, Way::Both) => Some(format!("{} {} (two-way or array)", p.refdes, p.value)),
        (false, _) if word(p) => Some(format!("{} {} (chip)", p.refdes, p.value)),
        _ => None,
    }).collect()
}
fn led(p: &Part) -> bool { p.foot.contains("LED") || p.value.contains("LED") || p.value.starts_with("green") }

/// Clamps by nature: a cathode on ground is wrong. Signal and Schottky diodes may sit that way in a charge pump.
fn clamp(p: &Part) -> bool { let v = p.value.to_uppercase(); v.contains("TVS") || v.starts_with("SM") || v.starts_with("BZ") || v.starts_with("5.0SM") || v.contains("ZENER") || p.symbol.contains("TVS") || p.symbol.contains("ener") }
fn negative(n: &str) -> bool { let n = n.to_uppercase(); n.contains("VGL") || n.contains("VEE") || n.contains("NEG") || n.starts_with('-') }

/// One-way diodes with neither end on ground or a supply: nothing here can say whether they are right.
fn undecided(parts: &[Part]) -> Vec<String> {
    let rails = rails(parts);
    let sup = |n: &str| ground(n) || rails.contains(n) && !negative(n);
    parts.iter().filter(|p| diode(p)).filter_map(|p| match way(p) { Way::One(l) if !l.iter().any(|(a, k)| ground(k) && clamp(p) || sup(a) && !ground(a) || ground(a) || ground(k) && led(p)) => Some(format!("{} {} ({})", p.refdes, p.value.split_whitespace().next().unwrap_or(""), l.iter().map(|(a, k)| format!("{a} to {k}")).collect::<Vec<_>>().join(", "))), _ => None }).collect()
}

/// Flagged nets, and nets with 100 nF or more to ground.
fn rails(parts: &[Part]) -> BTreeSet<String> {
    let mut rails: BTreeSet<String> = parts.iter().filter(|p| p.value.contains("PWR_FLAG") || p.refdes.starts_with("PF")).flat_map(|p| p.pins.values().cloned()).collect();
    for p in parts.iter().filter(|p| p.refdes.starts_with('C') && p.pins.len() == 2 && number(&p.value).is_some_and(|c| c >= 90e-9)) { let n: Vec<&String> = p.pins.values().collect(); if ground(n[0]) { rails.insert(n[1].clone()); } else if ground(n[1]) { rails.insert(n[0].clone()); } }
    rails.retain(|n| !ground(n));
    rails
}

/// One FAIL per supply that its own clamp or diode holds near ground, one per clamp with its cathode on ground.
pub fn backwards(parts: &[Part]) -> Vec<String> {
    let mut bad = vec![];
    let mut two: Vec<(String, String, String, bool)> = vec![]; // refdes, anode, cathode, light-emitting
    for p in parts.iter().filter(|p| diode(p)) {
        match way(p) { Way::Both => {}, Way::One(l) => two.extend(l.into_iter().map(|(a, k)| (p.refdes.clone(), a, k, led(p)))), Way::Unknown => bad.push(format!("FAIL {}: direction not known for \"{}\" on {}", p.refdes, p.value, p.foot)) }
    }
    for (r, a, k, led) in &two { if ground(k) && !ground(a) && !led && parts.iter().any(|p| p.refdes == *r && clamp(p)) && !parts.iter().any(|p| p.refdes == *r && p.value.contains("BAT54")) && !a.contains("GND") { let v = &parts.iter().find(|p| p.refdes == *r).unwrap().value; bad.push(format!("FAIL {r} ({v}): cathode on {k}, anode on {a}: it conducts forward as soon as {a} rises")); } }
    for (r, a, k, led) in &two { if *led && (ground(a) || k.starts_with('+')) { bad.push(format!("FAIL {r}: a light-emitting diode with its anode on {a} and cathode on {k} never lights")) } }
    // A supply: a flagged net, or one with 100 nF or more to ground.
    let mut rails = rails(parts);
    for p in parts.iter().filter(|p| p.pins.len() == 2 && p.refdes.starts_with('J')) { rails.extend(p.pins.values().filter(|n| !ground(n) && n.starts_with('V')).cloned()); }
    // Each supply on its own, 24 V behind 1 kOhm; every one-way diode in its real direction, resistors, fuses and coils as they are.
    let mut b = BoardBuilder::new(&[], vec![], "0").unwrap();
    let mut at = BTreeMap::<String, usize>::new();
    let mut node = |b: &mut BoardBuilder, n: &str| if ground(n) { 0 } else { *at.entry(n.to_string()).or_insert_with(|| b.net(n)) };
    let mut dio = vec![];
    for (r, a, k, led) in &two { let (x, y) = (node(&mut b, a), node(&mut b, k)); if x == y { continue } let id = b.add(Device::Power(PowerDevice::Clamp { a: x, k: y, model: ClampModel::rectifier(if *led { 1.8 } else { 0.65 }, 0.05) })); if !led { dio.push((r, id)); } }
    for p in parts.iter().filter(|p| p.pins.len() == 2) {
        let n: Vec<String> = p.pins.values().cloned().collect();
        let o = match p.refdes.as_bytes().first().copied().unwrap_or(0) { b'R' => number(&p.value).unwrap_or(1.0).max(0.01), b'L' | b'F' => 0.05, _ => continue };
        let (x, y) = (node(&mut b, &n[0]), node(&mut b, &n[1])); if x != y { b.add(Device::Resistor { p: x, n: y, r: o }); }
    }
    let feeds: Vec<(String, usize, usize)> = rails.iter().map(|n| { let (x, s) = (node(&mut b, n), b.net(&format!("#feed {n}"))); b.add(Device::VSource { p: s, n: 0, v: 24.0 }); (n.clone(), x, b.add(Device::Resistor { p: s, n: x, r: 1e12 })) }).collect();
    let mut s = b.build(1e-3);
    for (n, _, id) in &feeds {
        s.env().set_value(*id, 1e3); s.env().mark_discontinuity();
        let mut ok = Ok(()); for _ in 0..3 { ok = s.step(1e-3).map_err(|e| e.to_string()); if ok.is_err() { break } }
        if let Err(e) = ok { bad.push(format!("FAIL {n}: the solver gave up: {e}")); s.env().set_value(*id, 1e12); continue }
        let v = s.volts(n).unwrap_or(f64::NAN);
        let o = s.env().observe();
        if v < 1.5 && !negative(n) { let by: Vec<String> = dio.iter().filter(|(_, d)| o.device_currents[*d].abs() > 1e-3).map(|(r, _)| r.to_string()).collect(); if !by.is_empty() { bad.push(format!("FAIL supply {n}: held at {v:.2} V by {}", by.join(", "))) } }
        s.env().set_value(*id, 1e12);
    }
    bad
}

pub fn run(parts: &[Part]) -> Result<(), String> {
    let bad = backwards(parts);
    for x in &bad { println!("  {x}"); }
    println!("  {} diodes looked at, found by name, symbol or footprint, on {} parts", parts.iter().filter(|p| diode(p)).count(), parts.len());
    let no = unjudged(parts);
    println!("  NOT CHECKED here ({}): {}", no.len(), if no.is_empty() { "none".into() } else { no.join("; ") });
    let un = undecided(parts);
    println!("  NOT DECIDED ({}), neither end tells which way is right, a person must read them: {}", un.len(), if un.is_empty() { "none".into() } else { un.join("; ") });
    println!("  polarised capacitors, LEDs on signals, clamp chips and one-way parts on two-way symbols: shared/polarity-check (rose#113), run it too");
    println!("  also not checked: FET body diodes, diodes inside other chips, whether a clamp's voltage suits its net");
    if bad.is_empty() { println!("  PASS for diode direction"); Ok(()) } else { Err(format!("{} limits failed", bad.len())) }
}
