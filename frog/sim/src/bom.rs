//! frog line costed BOM (mini / pro / max) at q1 and q10, and margin at candidate prices, by the lymb line's
//! method: motors at US landed retail, net of 3 % payment fees and a 3 % warranty reserve, labour at $50/h.
//! Paid 100 % up front once priced (Cam, 2026-12-16), so no financing cost. Nothing here is a quote.
//! Ported 1:1 from the deleted `frog/bom.py`; the frozen `frog/BOM.csv` and `frog/out/bom.json` are its baselines.
//! Tags: [kp] kinepedia list price; [lymb] lymb-line-spec.md section 9; [est] estimate, no quote.
use crate::sizing::{landed_usd, list_usd, VARIANTS};
use serde_json::{json, Map, Value};
use std::fmt::Write as _;

const FEES: f64 = 0.06;
const LABOUR: f64 = 50.0;
const HEADLESS_OFF: i64 = 1500; // proposed headless discount

/// proposed list (Cam decides)
fn price(v: &str) -> i64 {
    match v {
        "mini" => 6999,
        "pro" => 8999,
        "max" => 12999,
        _ => panic!("unknown variant {v}"),
    }
}

/// [est] build + bring-up hours (q1, q10)
fn hours(v: &str) -> (f64, f64) {
    match v {
        "mini" => (18.0, 9.0),
        "pro" => (20.0, 10.0),
        "max" => (26.0, 13.0),
        _ => panic!("unknown variant {v}"),
    }
}

/// (item, qty, unit q1, unit q10, source)
pub type Item = (String, i64, i64, i64, String);

/// one variant's rows, from its sizing.json entry (motors, mass.struct)
pub fn rows(v: &str, sz: &Value) -> Vec<Item> {
    let s = &sz[v];
    let motors: Vec<&str> = s["motors"].as_array().unwrap().iter().map(|m| m.as_str().unwrap()).collect();
    let plate_kg = s["mass"]["struct"].as_f64().unwrap();
    let k = plate_kg / 4.2; // v1 plates 4.2 kg -> $450 / $270 [est]
    let big = v == "max";
    let b = |a: i64, c: i64| if big { a } else { c };
    let mut out: Vec<Item> = Vec::new();
    // motor counts, first-seen order
    let mut mot: Vec<(&str, i64)> = Vec::new();
    for m in &motors {
        match mot.iter_mut().find(|x| x.0 == *m) {
            Some(x) => x.1 += 4,
            None => mot.push((m, 4)),
        }
    }
    for (m, q) in mot {
        let l = landed_usd(m) as i64;
        out.push((format!("RobStride {m}"), q, l, l, format!("[lymb]/[est] landed; list ${} [kp]", list_usd(m))));
    }
    let it = |n: &str, a: i64, c: i64, src: &str| (n.to_string(), 1, a, c, src.to_string());
    out.push(it(
        "5052 plates (thighs, shins, yokes, walls, decks, neck)",
        (450.0 * k).round_ties_even() as i64,
        (270.0 * k).round_ties_even() as i64,
        &format!("[est] scaled by structure mass {plate_kg:.1} kg; needs a SendCutSend quote"),
    ));
    out.push(it("printed skin, leg covers, caps (PETG) + TPU paws", b(140, 90), b(95, 60), "[est]"));
    out.push(it(
        "fasteners, shoulder-bolt pins + axles, 8 rod ends, knee bushings, angle brackets, PEM standoffs",
        b(240, 180),
        b(170, 130),
        "[est] frog/fab/<v>/mechanical.csv; lymb fasteners 70/45 [lymb] + linkage hardware",
    ));
    out.push(it(
        "nerv spinal-cord board (one, provisional; Orin is on the nogn head)",
        180,
        110,
        "[est] prototype PCBA; retail target $249 (nerv-ecosystem.md)",
    ));
    out.push(it(
        if big { "hart max 12S2P 432 Wh brick" } else { "hart pro 12S1P 216 Wh brick" },
        b(400, 275),
        b(329, 225),
        "[est] rose battery/BOM.csv: ~$329 / ~$225 at q100 incl. UN38.3; q1 marked up [est]",
    ));
    out.push(it("charger 50.4 V", b(90, 60), b(65, 45), "[est]"));
    out.push(it("cortex head (Orin NX 16 GB, cameras, face, audio, shell)", 1150, 1000, "[est] body/fab/BOM.csv cortex rows NOT PRICED"));
    out.push(it("IMU", 25, 20, "[est]"));
    out.push(it("ELRS wireless e-stop (stop latch is on nerv)", 45, 35, "[est] ELRS remote + receiver"));
    out.push(it("harness", b(120, 90), b(85, 60), "[est] from lymb 85/60 [lymb]"));
    out.push(it("packaging / crate", b(110, 60), b(80, 40), "[est]"));
    out
}

fn cost(rs: &[Item], h: (f64, f64), headless: bool) -> (f64, f64) {
    let rs: Vec<&Item> = rs.iter().filter(|r| !(headless && r.0.starts_with("cortex"))).collect();
    let dh = if headless { 2.0 } else { 0.0 };
    (
        rs.iter().map(|r| (r.1 * r.2) as f64).sum::<f64>() + (h.0 - dh) * LABOUR,
        rs.iter().map(|r| (r.1 * r.3) as f64).sum::<f64>() + (h.1 - dh / 2.0) * LABOUR,
    )
}

fn margin(price: i64, c: f64) -> f64 {
    (price as f64 * (1.0 - FEES) - c) / price as f64
}

/// a CSV field, quoted like Python's csv module (QUOTE_MINIMAL)
fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// a float the way Python's str() writes the whole-dollar labour figures ("900.0")
fn py_float(x: f64) -> String {
    if x.fract() == 0.0 && x.abs() < 1e16 {
        format!("{x:.1}")
    } else {
        format!("{x}")
    }
}

/// `+21%`: Python's `{:+.0%}`
fn pct(x: f64) -> String {
    format!("{:+.0}%", x * 100.0)
}

/// `$8,999`: Python's `{:,}` / `{:,.0f}` for dollars
fn usd(x: f64) -> String {
    let s = format!("{:.0}", x.abs());
    let mut o = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push(',');
        }
        o.push(ch);
    }
    format!("{}${o}", if x < 0.0 { "-" } else { "" })
}

pub struct Bom {
    pub csv: String,
    pub json: Value,
    pub report: String,
}

/// from a sizing.json document
pub fn run(sz: &Value) -> Bom {
    let mut csv = String::from("variant,item,qty,unit q1 USD,unit q10 USD,ext q1,ext q10,source\r\n");
    let mut res = Map::new();
    let mut rep = String::new();
    for v in VARIANTS {
        let rs = rows(v, sz);
        for (n, q, a, b, src) in &rs {
            write!(csv, "{v},{},{q},{a},{b},{},{},{}\r\n", csv_field(n), q * a, q * b, csv_field(src)).unwrap();
        }
        let h = hours(v);
        write!(
            csv,
            "{v},labour at $50/h,{},,,{},{},[est]\r\n",
            csv_field(&format!("{:.0} h / {:.0} h", h.0, h.1)),
            py_float(h.0 * LABOUR),
            py_float(h.1 * LABOUR)
        )
        .unwrap();
        let (full, hl) = (cost(&rs, h, false), cost(&rs, h, true));
        let mot: i64 = rs.iter().filter(|r| r.0.starts_with("RobStride")).map(|r| r.1 * r.2).sum();
        let (p, ph) = (price(v), price(v) - HEADLESS_OFF);
        res.insert(
            v.into(),
            json!({"cost_q1": full.0, "cost_q10": full.1, "headless_q1": hl.0, "headless_q10": hl.1, "motors": mot,
                   "price": p, "price_headless": ph, "margin_q1": margin(p, full.0), "margin_q10": margin(p, full.1),
                   "margin_headless_q1": margin(ph, hl.0), "margin_headless_q10": margin(ph, hl.1)}),
        );
        writeln!(
            rep,
            "\nfrog {v}: cost q1 {} / q10 {}  (motors {} = {:.0}%);  headless {} / {}",
            usd(full.0), usd(full.1), usd(mot as f64), mot as f64 / full.0 * 100.0, usd(hl.0), usd(hl.1)
        )
        .unwrap();
        for pp in [p - 2000, p - 1000, p, p + 1000, p + 2000] {
            let pph = pp - HEADLESS_OFF;
            writeln!(
                rep,
                "  {}: {} / {}   headless {}: {} / {}",
                usd(pp as f64), pct(margin(pp, full.0)), pct(margin(pp, full.1)), usd(pph as f64), pct(margin(pph, hl.0)), pct(margin(pph, hl.1))
            )
            .unwrap();
        }
    }
    Bom { csv, json: Value::Object(res), report: rep }
}
