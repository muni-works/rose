//! What hart's circuit needs around each function: which parts must sit between two nets, and in what range.
//! Ranges come from the datasheets and from hart's own sizing, wide enough for a sensible change of value.
//! A power run can pass with one of several parallel parts missing; these rules are what catches that.
use crate::loon::{number, pin, Part};

fn joins(p: &Part, a: &str, b: &str) -> bool {
    let n: Vec<&String> = p.pins.values().collect();
    n.len() == 2 && (n[0] == a && n[1] == b || n[0] == b && n[1] == a)
}
/// "16V", "C68" or "58V" in a diode's value.
fn zener(v: &str) -> Option<f64> {
    v.split([' ', '-', '(', ')']).find_map(|w| w.strip_suffix('V').or(w.strip_prefix('C')).and_then(|x| x.parse().ok()))
}

pub fn run(parts: &[Part], max: bool) -> Vec<String> {
    const G: &str = "B_NEG";
    let mut bad = vec![];
    let u = |r: &str, n: &str| pin(parts, r, n);
    let two = |k: char, a: &str, b: &str| -> Vec<&Part> { parts.iter().filter(|p| p.refdes.starts_with(k) && joins(p, a, b)).collect() };
    let banks = if max { 4 } else { 2 };
    let (chg, dsg) = (u("U1", "45"), u("U1", "43"));

    // ---- Resistors: the parallel value between two nets.
    let mut r: Vec<(String, String, String, f64, f64)> = vec![];
    let mut add = |what: &str, a: &str, b: &str, lo: f64, hi: f64| r.push((what.into(), a.into(), b.into(), lo, hi));
    for k in 1..=banks { add(&format!("charge FET {k} gate"), "CHG_GB", &format!("CHG_G{k}"), 10., 100.); add(&format!("discharge FET {k} gate"), "DSG_GB", &format!("DSG_G{k}"), 2., 10.); }
    add("charge gate bus bleed", "CHG_GB", "B_FUSED", 1e6, 22e6); add("discharge gate bus bleed", "DSG_GB", "PACK_POS", 200e3, 1e6);
    add("U1.45 to the charge driver", &chg, "CHG_DRV", 2.2e3, 10e3); add("Q21 to the discharge driver", "DSG_SW", "DSG_DRV", 470., 2.2e3);
    for (what, a, b) in [("charge latch-off base", "CHG_DRV", "CHG_OFF"), ("discharge latch-off base", "DSG_DRV", "DSG_OFF"), ("Q22 base", dsg.as_str(), "DSG_SWB"), ("Q16 base", "B_FUSED", "LAT_PB"), ("Q15 base", "LAT_B", G)] { add(what, a, b, 47e3, 220e3); }
    for (what, a, b) in [("charge latch-off pull", "CHG_OFF", "CHG_PD"), ("discharge latch-off pull", "DSG_OFF", "DSG_PD"), ("Q21 gate", "DSG_SWG", "PACK_POS"), ("Q22 pull", "DSG_SWB", "DSG_SWPD"), ("Q16 pull", "LAT_PB", "LAT_PD"), ("latch hold", "LAT_HOLD", "LAT_B"), ("latch sense, top", "LAT_HOLD", &u("Q24", "1"))] { add(what, a, b, 220e3, 1e6); }
    add("latch sense, bottom", &u("Q24", "1"), G, 47e3, 220e3); add("latch sense pull-up", &u("U3", "12"), "+3V3", 4.7e3, 22e3); add("backup trip pull-up", &u("U3", "10"), "+3V3", 4.7e3, 22e3); add("U3.46 supply filter", "+3V3", &u("U3", "46"), 10., 100.); add("latch set", "SEC_SET", "LAT_B", 22e3, 100e3);
    add("overvoltage divider, top", &u("U2", "22"), &u("U1", "29"), 10e3, 47e3); add("overvoltage divider, bottom", &u("U1", "29"), G, 10e3, 47e3); add("U2.24 TS", &u("U2", "24"), G, 4.7e3, 22e3);
    add("Q9 gate-source", "PDSG_G", "FET_MID", 470e3, 2.2e6); add("Q9 gate series", &u("U1", "39"), "PDSG_G", 47e3, 220e3); add("precharge", "PDSG_RES", "PACK_POS", 1e3, 2.2e3);
    add("I2C data pull-up", &u("U3", "2"), "+3V3", 2.2e3, 10e3); add("I2C clock pull-up", &u("U3", "3"), "+3V3", 2.2e3, 10e3); add("alert pull-up", &u("U3", "7"), "+3V3", 4.7e3, 47e3); add("AFE reset pull-down", &u("U3", "8"), G, 2.2e3, 10e3);
    add("flash select pull-up", &u("U3", "60"), "+3V3", 4.7e3, 22e3); add("RUN pull-up", &u("U3", "26"), "+3V3", 4.7e3, 47e3); add("interlock pull-up", &u("U3", "9"), "+3V3", 47e3, 220e3);
    add("interlock series", &u("J6", "3"), &u("Q23", "3"), 3.3e3, 22e3); add("button to U1.22", &u("U1", "22"), &u("SW1", "1"), 470., 2.2e3); add("button pull-up", &u("U3", "37"), "+3V3", 47e3, 220e3);
    add("CAN supply switch off", "+5V", &u("Q17", "1"), 47e3, 220e3); add("CAN supply switch on", &u("Q17", "1"), &u("Q18", "3"), 4.7e3, 22e3); add("CAN supply default off", &u("U3", "13"), G, 2.2e3, 10e3);
    add("CAN split, high", &u("U5", "19"), "CAN_SPLIT", 57., 63.); add("CAN split, low", &u("U5", "18"), "CAN_SPLIT", 57., 63.);
    add("U7 feedback, top", "+5V", &u("U7", "5"), 100e3, 500e3);
    for (what, a, b, lo, hi) in &r {
        let g: f64 = two('R', a, b).iter().map(|p| 1.0 / number(&p.value).unwrap_or(f64::NAN)).sum();
        if !(*lo..=*hi).contains(&(1.0 / g)) { bad.push(format!("FAIL {what} ({a} to {b}): {:.3e} ohm, needs {lo:.1e} to {hi:.1e}", 1.0 / g)) }
    }

    // ---- Capacitors: how many of each size a supply needs.
    for (net, gnd, lo, hi, n, why) in [
        ("+3V3", G, 80e-9, 220e-9, 5, "four at U3, one at U5"), ("+3V3", G, 0.7e-6, 2.2e-6, 1, "U1's REG1"), ("+3V3", G, 4e-6, 47e-6, 1, "U3's regulator input"), ("+1V1", G, 80e-9, 220e-9, 3, "U3's core pins"), ("+1V1", G, 4e-6, 10e-6, 2, "U3's core regulator and pin 23"), ("VREG_AVDD", G, 2e-6, 10e-6, 1, "U3.46"),
        ("+5V", G, 15e-6, 100e-6, 2, "the buck's output"), ("+5V", G, 0.4e-6, 4.7e-6, 1, "U1's REGIN"),
        ("+5V_CAN", G, 5e-9, 22e-9, 1, "U5.9"), ("+5V_CAN", G, 0.7e-6, 2.2e-6, 1, "U5.9"), ("+5V_CAN", G, 8e-6, 47e-6, 1, "U5.9"),
        ("+5V_ISO", "CAN_GND", 5e-9, 22e-9, 1, "U5.12"), ("+5V_ISO", "CAN_GND", 80e-9, 220e-9, 1, "U5.20"), ("+5V_ISO", "CAN_GND", 0.7e-6, 2.2e-6, 1, "U5.12"), ("+5V_ISO", "CAN_GND", 8e-6, 47e-6, 1, "U5.12"),
        ("LAT_B", G, 47e-9, 220e-9, 1, "the latch's noise filter"), ("BUCK_VIN", G, 1.5e-6, 10e-6, 2, "the buck's input"),
    ] {
        let k = two('C', net, gnd).iter().filter(|p| number(&p.value).is_some_and(|c| (lo..=hi).contains(&c))).count();
        if k < n { bad.push(format!("FAIL {net}: {k} capacitors of {lo:.1e} to {hi:.1e} F, needs {n} ({why})")) }
    }

    // ---- Diodes: cathode, anode, voltage range (none: a signal diode), how many.
    let mut d: Vec<(&str, String, String, Option<(f64, f64)>, usize)> = vec![
        ("charge gate clamp", "CHG_GB".into(), "B_FUSED".into(), Some((14., 18.)), 1), ("discharge gate clamp", "DSG_GB".into(), "PACK_POS".into(), Some((14., 18.)), 1), ("Q21 gate clamp", dsg.clone(), "DSG_SWG".into(), Some((12., 18.)), 1), ("Q9 gate clamp", "FET_MID".into(), "PDSG_G".into(), Some((12., 18.)), 1),
        ("U1.45 clamp", chg.clone(), G.into(), Some((55., 76.)), 1), ("U1.43 clamp", dsg.clone(), G.into(), Some((55., 76.)), 1), ("U1.42 clamp", u("U1", "42"), G.into(), Some((55., 76.)), 1), ("U1.41 clamp", u("U1", "41"), G.into(), Some((55., 76.)), 1),
        ("cell-side clamps", "B_FUSED".into(), G.into(), Some((50., 60.)), 6), ("output clamp", "PACK_POS".into(), "PACK_NEG".into(), Some((50., 60.)), 1),
    ];
    for (what, k, a) in [("charge gate-on", "CHG_GB", "CHG_DRV"), ("discharge gate-on", "DSG_GB", "DSG_DRV"), ("latch to charge", "LAT_N", "CHG_PD"), ("latch to discharge", "LAT_N", "DSG_PD"), ("latch to Q22", "LAT_N", "DSG_SWPD"), ("latch to Q16", "LAT_N", "LAT_PD"), ("BAT hold-up", "AFE_BAT_D", "B_FUSED"), ("buck feed", "BUCK_D", "B_FUSED")] { d.push((what, k.into(), a.into(), None, 1)); }
    d.push(("button to U3.37", u("SW1", "1"), u("U3", "37"), None, 1));
    d.push(("latch set", "SEC_SET".into(), u("U2", "22"), None, 1));
    for (what, k, a, v, n) in &d {
        let m = parts.iter().filter(|p| p.refdes.starts_with('D') && p.pins.get("1") == Some(k) && p.pins.get("2") == Some(a) && match v { Some((lo, hi)) => !p.value.contains("STPST") && zener(&p.value).is_some_and(|x| (*lo..=*hi).contains(&x)), None => ["1N4148", "BAS21", "BAS16", "ES1D"].iter().any(|t| p.value.contains(t)) }).count();
        if m < *n { bad.push(format!("FAIL {what} (cathode {k}, anode {a}): {m} diodes, needs {n}")) }
    }
    if !parts.iter().any(|p| p.value.contains("STPST80H100") && p.pins.get("1").is_some_and(|x| x == "PACK_POS") && p.pins.get("2").is_some_and(|x| x == "PACK_NEG")) { bad.push("FAIL freewheel diode: none from PACK_NEG to PACK_POS".into()) }
    if !parts.iter().any(|p| p.value.contains("BAT54S") && p.pins.get("1").is_some_and(|x| x == G) && p.pins.get("2").is_some_and(|x| x == "+3V3") && p.pins.get("3") == Some(&u("U3", "9"))) { bad.push("FAIL interlock clamp: no BAT54S at U3.9".into()) }

    // ---- Transistors: kind and gate or base, source or emitter, drain or collector.
    let q = |kind: &str, g: &str, s: &str, d: &str| parts.iter().filter(|p| p.refdes.starts_with('Q') && p.value.contains(kind) && [("1", g), ("2", s), ("3", d)].iter().all(|(n, x)| p.pins.get(*n).is_some_and(|y| y == x))).count();
    for k in 1..=banks {
        if q("IPT015", &format!("CHG_G{k}"), "B_FUSED", "FET_MID") < 1 { bad.push(format!("FAIL charge FET {k} of {banks} is missing or turned round")) }
        if q("IPT015", &format!("DSG_G{k}"), "PACK_POS", "FET_MID") < 1 { bad.push(format!("FAIL discharge FET {k} of {banks} is missing or turned round")) }
    }
    for (what, kind, g, s, d) in [("charge gate off", "PNP", "CHG_DRV", "CHG_GB", "B_FUSED"), ("discharge gate off", "PNP", "DSG_DRV", "DSG_GB", "PACK_POS"), ("charge latch-off", "PNP", "CHG_OFF", "CHG_DRV", "B_FUSED"), ("discharge latch-off", "PNP", "DSG_OFF", "DSG_DRV", "PACK_POS"),
        ("Q21 off", "PNP", "DSG_SWB", dsg.as_str(), "DSG_SWG"), ("latch lower half", "NPN", "LAT_B", G, "LAT_N"), ("latch upper half", "PNP", "LAT_PB", "B_FUSED", "LAT_HOLD"), ("discharge cut-off", "P-ch", "DSG_SWG", dsg.as_str(), "DSG_SW"), ("precharge", "P-ch", "PDSG_G", "FET_MID", "PDSG_RES"),
        ("latch state", "2N7002", &u("Q24", "1"), G, &u("U3", "12")), ("backup trip", "2N7002", &u("U2", "22"), G, &u("U3", "10")), ("CAN supply switch", "P-ch", "CAN_PG", "+5V", &u("U5", "9")), ("CAN supply on", "2N7002", &u("U3", "13"), G, "CAN_PGD"), ("interlock cut-off", "100V", "+3V3", &u("U3", "9"), &u("Q23", "3"))] {
        if q(kind, g, s, d) < 1 { bad.push(format!("FAIL {what}: no {kind} transistor on {g}, {s}, {d}")) }
    }

    // ---- Copper bars, lugs and the crystal's case.
    for (what, n) in [("Busbar B+", "B_FUSED"), ("Busbar P+", "PACK_POS"), ("Busbar B-", G), ("Busbar P-", "PACK_NEG"), ("lug B+", "B_FUSED"), ("lug P+", "PACK_POS")] {
        if !parts.iter().any(|p| p.value.contains(what) && p.pins.get("1").is_some_and(|x| x == n)) { bad.push(format!("FAIL {what}: not on {n}")) }
    }
    for (p, n) in [("1", G), ("2", "PACK_NEG")] { if u("J5", p) != n { bad.push(format!("FAIL J5.{p}: on {}, not {n}", u("J5", p))) } }
    for p in ["2", "4"] { if u("Y1", p) != G { bad.push(format!("FAIL Y1.{p}: the crystal's case is on {}, not {G}", u("Y1", p))) } }

    // ---- LEDs: the firmware counts them up from U3.33.
    for (n, level) in [("33", "25%"), ("34", "50%"), ("35", "75%"), ("36", "100%")] {
        let ok = parts.iter().any(|l| l.refdes.starts_with('D') && l.value.contains(level) && l.pins.get("1").is_some_and(|x| x == G) && l.pins.get("2").is_some_and(|a| two('R', &u("U3", n), a).iter().any(|p| number(&p.value).is_some_and(|x| (330.0..=3.3e3).contains(&x)))));
        if !ok { bad.push(format!("FAIL U3.{n}: does not reach the {level} LED through its resistor")) }
    }
    bad
}
