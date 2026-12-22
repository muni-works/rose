//! PACK_PLUG_CAN.md, cases B (spikes), C (normal bus) and D (static): hart's U5 and U6 with their parts from the Loon, nerv in two versions, the pigtail between them.
//! loon=FILE run=bus|close|spike|esd nerv=hgv|iso|none (hart is the ISO1042 with a UCC12050). minus=open: half plugged, nerv's load= ohm pulls its ground up. s4=pack|robot: which side of the lead hart's CAN ground wire is joined to minus on.
//! A chip: TI's input resistance and capacitances per line to its own ground, 2.5 V recessive bias; a driver as 4.3 V and 0.7 V behind one resistance per line, set for TI's lowest or highest output at 60 ohm. The isolated supply is a square wave through the isolation capacitance.
//! Not modelled: the chip's receiver filter and RXD delay, current beyond the sheet's input range, a driver's current limit, ferrites, radiated pickup, layout beyond the inductances named here.
#[path = "../loon.rs"]
#[allow(dead_code)]
mod loon;
use loon::{number, pin};
use vcad_ecad_sim::circuit::power::{ClampModel, PowerDevice};
use vcad_ecad_sim::circuit::{Circuit, CircuitEnv, Device};

#[derive(Clone, Copy)]
struct Chip { rin: f64, ci: f64, cid: f64, cio: f64 }

fn main() {
    let a: std::collections::BTreeMap<String, String> = std::env::args().skip(1).map(|s| s.split_once('=').map(|(k, v)| (k.into(), v.into())).expect("key=value")).collect();
    let known = ["loon", "run", "nerv", "minus", "load", "s4", "rin", "weak", "from", "len", "dc", "step", "edge", "every", "cioh", "cion", "vsw", "fsw", "tsw", "cg", "rg", "rt", "v", "peak", "wide", "rise", "lb", "rb", "on", "line", "kv", "lg", "bv", "mis", "cmis", "h", "trace"];
    for k in a.keys() { assert!(known.contains(&k.as_str()), "unknown option {k}"); }
    let o = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap_or_else(|_| panic!("{k}={v}")));
    let s = |k: &str, d: &str| a.get(k).cloned().unwrap_or(d.into());
    let (parts, odd) = loon::read_all(&std::fs::read_to_string(&a["loon"]).unwrap()); assert!(odd.is_empty(), "netlist: {odd:?}");
    let val = |r: &str| number(&parts.iter().find(|p| p.refdes == r).unwrap_or_else(|| panic!("{r} is not in the netlist")).value).unwrap();
    let p = |r: &str, n: &str| pin(&parts, r, n);
    for (r, n, net) in [("U5", "7", "CAN_H"), ("U5", "6", "CAN_L"), ("U5", "5", "CAN_GND"), ("U6", "9", "CAN_GND"), ("R51", "1", "CAN_H"), ("R51", "2", "CAN_SPLIT"), ("R52", "1", "CAN_SPLIT"), ("R52", "2", "CAN_L"), ("C35", "1", "CAN_SPLIT"), ("C35", "2", "CAN_GND"), ("C91", "1", "CAN_GND_PLUG"), ("C91", "2", "CAN_GND"), ("R136", "1", "CAN_GND_PLUG"), ("R137", "2", "CAN_GND"), ("J6", "4", "CAN_GND_PLUG")] { assert!(p(r, n) == net, "{r} pin {n} is on {}, expected {net}", p(r, n)); }
    for (r, x) in [("U5", "ISO1042"), ("U6", "UCC12050")] { assert!(parts.iter().any(|p| p.refdes == r && p.value.contains(x)), "{r} is not the {x}"); }
    let run = s("run", "bus"); let nerv = s("nerv", "hgv"); let from = s("from", "hart");
    let ohm = if o("weak", 1.0) > 0.0 { 42.0 } else { 6.0 };
    let iso = Chip { rin: 40e3, ci: 30e-12, cid: 15e-12, cio: 4.5e-12 };
    let mut hc = iso; let mut nc = iso; if a.contains_key("rin") { hc.rin = o("rin", 0.0); nc.rin = o("rin", 0.0).min(40e3); }
    hc.cio = o("cioh", hc.cio * 1e12) * 1e-12; nc.cio = o("cion", nc.cio * 1e12) * 1e-12;
    let has = nerv != "none"; let hgv = nerv == "hgv"; let len = o("len", 0.3);
    let mut k = Circuit::new(); let res = |k: &mut Circuit, p: usize, n: usize, r: f64| k.add(Device::Resistor { p, n, r }); let cap = |k: &mut Circuit, p: usize, n: usize, c: f64| k.add(Device::Capacitor { p, n, c });
    // Hart's pack minus is 0. nerv's ground differs from it by the drop in the lead.
    let nm = k.node(); let open = s("minus", "ok") == "open"; let vnm = { let y = k.node(); let v = k.add(Device::VSource { p: y, n: 0, v: 0.0 }); res(&mut k, y, nm, if open { 1e8 } else { 1e-4 }); v };
    let (h, l, sp, gh, gp) = (k.node(), k.node(), k.node(), k.node(), k.node());
    let rt = o("rt", 1.0); res(&mut k, h, sp, val("R51") * rt); res(&mut k, sp, l, val("R52") * rt); cap(&mut k, sp, gh, val("C35"));
    let cg = o("cg", 1.0); let e = k.node(); let c91 = cap(&mut k, gh, e, val("C91") * cg); let x = k.node(); k.add(Device::Inductor { p: e, n: x, l: o("lg", 5.0) * 1e-9 }); res(&mut k, x, gp, 0.02);
    let rg = val("R136") + val("R137"); let rg = o("rg", rg); res(&mut k, gh, gp, rg); let j = if s("s4", "pack") == "robot" { nm } else { 0 }; res(&mut k, gp, j, 0.01);
    let mis = o("mis", 1.0) * 1e-2; let cmis = o("cmis", 10.0) * 1e-2;
    let chip = |k: &mut Circuit, c: Chip, h: usize, l: usize, g: usize| -> [usize; 2] {
        let b = k.node(); k.add(Device::VSource { p: b, n: g, v: 2.5 * o("on", 1.0) });
        res(k, h, b, c.rin * (1.0 + mis)); res(k, l, b, c.rin * (1.0 - mis)); cap(k, h, g, c.ci * (1.0 + cmis)); cap(k, l, g, c.ci * (1.0 - cmis)); cap(k, h, l, c.cid);
        let (u, d) = (k.node(), k.node()); k.add(Device::VSource { p: u, n: g, v: 4.3 }); k.add(Device::VSource { p: d, n: g, v: 0.7 });
        [res(k, u, h, 1e9), res(k, d, l, 1e9)] };
    let dh = chip(&mut k, hc, h, l, gh);
    // The isolation: a square wave of the supply's switching from the logic side through its capacitance.
    let sw = k.node(); let vsw = k.add(Device::VSource { p: sw, n: 0, v: 0.0 }); cap(&mut k, sw, gh, hc.cio);
    let (nh, nl) = (k.node(), k.node()); let (mut gn, mut dn, mut vsn) = (nm, dh, None);
    if has {
        for (x, y) in [(h, nh), (l, nl)] { let m = k.node(); res(&mut k, x, m, 0.084 * len + 0.01); k.add(Device::Inductor { p: m, n: y, l: 0.5e-6 * len }); res(&mut k, x, y, 2e3); } cap(&mut k, nh, nl, 50e-12 * len);
        res(&mut k, nh, nl, 120.0 * rt);
        if !hgv { gn = k.node(); res(&mut k, gn, nm, rg); cap(&mut k, gn, nm, val("C91") * cg); let y = k.node(); vsn = Some(k.add(Device::VSource { p: y, n: nm, v: 0.0 })); cap(&mut k, y, gn, nc.cio); }
        dn = chip(&mut k, nc, nh, nl, gn);
    } else { res(&mut k, nh, 0, 1.0); res(&mut k, nl, 0, 1.0); }
    // Plug plus and the bridge to a line.
    let line = s("line", "h"); let (vp, br) = { let (q, m) = (k.node(), k.node()); let v = k.add(Device::VSource { p: q, n: if open { 0 } else { nm }, v: 0.0 }); k.add(Device::Inductor { p: q, n: m, l: o("lb", 20.0) * 1e-9 });
        let b: Vec<usize> = [("h", nh, h), ("l", nl, l)].iter().filter(|x| line.contains(x.0)).map(|x| res(&mut k, m, if has { x.1 } else { x.2 }, 1e9)).collect(); (v, b) };
    if open { let q = k.node(); let r = res(&mut k, q, nm, o("load", 10.0)); let _ = r; k.add(Device::VSource { p: q, n: 0, v: o("v", 58.1) }); }
    // Static: 150 pF behind 330 ohm. The chips' own protection breaks down at bv= V (assumed), both ways.
    let esd = run == "esd"; let mut c150 = None; let mut idis = 0;
    if esd { for (x, y, g) in [(h, l, gh), (nh, nl, gn)] { if g == nm && !has { continue } for w in [x, y] { let m = k.node(); for (a, c) in [(m, w), (m, g)] { k.add(Device::Power(PowerDevice::Clamp { a, k: c, model: ClampModel { v_br: o("bv", 80.0), i_test: 1e-3, r_br: 0.7, v_f0: 0.7, r_f: 0.3 } })); } res(&mut k, m, g, 1e7); } }
        let (c, m) = (k.node(), k.node()); c150 = Some(cap(&mut k, c, nm, 150e-12)); idis = res(&mut k, c, m, 330.0);
        let t = match line.as_str() { "h" => h, "l" => l, "g" => gp, _ => panic!("line=h|l|g") }; k.add(Device::Inductor { p: m, n: t, l: 100e-9 }); }
    let bus = run == "bus"; let dt = o("h", if bus { 2.0 } else { 0.1 }) * 1e-9; let mut e = CircuitEnv::new(k, dt); e.set_newton_tolerance(1e-6);
    e.precharge(c91, 0.0); if let Some(c) = c150 { e.precharge(c, o("kv", 8.0) * 1e3); }
    let mut chips = [[0.0f64; 3]; 2]; let mut late = [[0.0f64; 3]; 2]; let (mut dom, mut rec) = ([f64::MAX; 2], [f64::MIN; 2]); let mut cm = [[f64::MAX, f64::MIN]; 2]; let (mut up, mut down) = (0.0f64, 0.0f64); let mut vg = 0.0f64; let mut ig = 0.0f64; let mut over = [0.0f64; 2]; let mut settled = 0.0f64; let mut iso_v = 0.0f64;
    let (bit, bits, settle) = (4e-6, 40, 400e-6); let span = if bus { settle + bit * bits as f64 } else if esd { 2e-6 } else { 60e-6 };
    if bus { e.set_dt(200e-9); e.set_value(vnm, o("dc", 0.0)); for _ in 0..(3e-3 / 200e-9) as usize { e.step(); } e.set_dt(dt); }
    let (amp, edge, every) = (o("step", 0.0), o("edge", 100.0) * 1e-9, o("every", 4.7) * 1e-6);
    let square = |t: f64, per: f64, tr: f64| { let x = t.rem_euclid(per); if x < tr { x / tr } else if x < per / 2.0 { 1.0 } else if x < per / 2.0 + tr { 1.0 - (x - per / 2.0) / tr } else { 0.0 } };
    let (fsw, amps, tsw) = (o("fsw", 0.0) * 1e6, o("vsw", 0.0), o("tsw", 10.0) * 1e-9); let peak = o("peak", 0.0); let v = o("v", 58.1); let wide = o("wide", 10.0) * 1e-6; let rise = o("rise", 0.5) * 1e-6;
    let mut t = if bus { settle } else { 0.0 }; let mut last = 9; let mut changed = t; let mut seen = true; let mut next = t; let driver = if from == "hart" { dh } else { dn };
    let closes = !bus && !esd; let mut was = 0;
    while t < span {
        if bus { let u = t - settle; let b = (u / bit) as usize % 2; if b != last { if !seen && last != 9 { up = f64::INFINITY; } last = b; changed = t; seen = false; }
            let g = ((t - changed) / 50e-9).clamp(0.0, 1.0); let g = if b == 1 { g } else { 1.0 - g }; for r in driver { e.set_value(r, 1.0 / (1e-9 + g / ohm)); } // 50 ns edge
            e.set_value(vnm, o("dc", 0.0) + amp * square(u, every, edge)); }
        if fsw > 0.0 { let x = amps * square(t, 1.0 / fsw, tsw); e.set_value(vsw, x); if let Some(n) = vsn { e.set_value(n, x); } }
        if closes { let state = if run == "close" { if t < 1e-6 { 0 } else if t < 40e-6 { 1 } else { 2 } } else if t < 1e-6 { 0 } else { 1 };
            if state != was { was = state; for r in &br { e.set_value(*r, if state == 1 { o("rb", 10.0) * 1e-3 } else { 1e9 }); } e.mark_discontinuity(); }
            let x = if run == "spike" { let u = t - 5e-6; if u < 0.0 { 0.0 } else if u < rise { u / rise } else if u < rise + wide { 1.0 } else { (1.0 - (u - rise - wide) / rise).max(0.0) } } else { 0.0 };
            e.set_value(vp, v + (peak - v) * x * if run == "spike" { 1.0 } else { 0.0 }); }
        let ob = e.step(); assert!(ob.converged, "FAIL: the solver gave up at {t:.3e} s"); t += dt; let w = &ob.node_voltages;
        let d = [[w[h] - w[gh], w[l] - w[gh], w[h] - w[l]], if has { [w[nh] - w[gn], w[nl] - w[gn], w[nh] - w[nl]] } else { [0.0; 3] }];
        for c in 0..2 { for x in 0..3 { if d[c][x].abs() > chips[c][x].abs() { chips[c][x] = d[c][x]; } if t > 2e-6 && t < 39.9e-6 && d[c][x].abs() > late[c][x].abs() { late[c][x] = d[c][x]; } } }
        for c in 0..2 { if d[c].iter().any(|x| x.abs() > 70.0) { over[c] += dt; } } if t > 1e-6 { settled = settled.max((w[gh] - w[gp]).abs()); }
        vg = vg.max((w[gh] - w[gp]).abs()); iso_v = iso_v.max(w[gh].abs()); let q = (w[gh] - w[gp]).abs(); ig = ig.max(q * q / rg);
        if bus { let u = t - settle; let remote = if !has { 0 } else if from == "hart" { 1 } else { 0 };
            for c in 0..if has { 2 } else { 1 } { let m = (d[c][0] + d[c][1]) / 2.0; cm[c][0] = cm[c][0].min(m); cm[c][1] = cm[c][1].max(m); if t - changed > 0.5e-6 { if last == 1 { dom[c] = dom[c].min(d[c][2]); } else if u > bit { rec[c] = rec[c].max(d[c][2]); } } }
            if !seen && (last == 1 && d[remote][2] > 0.9 || last == 0 && d[remote][2] < 0.5) { seen = true; if last == 1 { up = up.max(t - changed); } else { down = down.max(t - changed); } } }
        let tr = o("trace", 0.0); if tr > 0.0 && t >= next { next = t + tr * 1e-9; println!("{:10.1} ns  hart {:7.2} {:7.2} {:7.2}  nerv {:7.2} {:7.2} {:7.2}  hart CAN ground {:7.2}  dis {:.1}", t * 1e9, d[0][0], d[0][1], d[0][2], d[1][0], d[1][1], d[1][2], w[gh], ob.device_currents[idis]); }
    }
    let n = if has { 2 } else { 1 }; let who = ["hart", "nerv"];
    if bus { let lim = [30.0, 30.0]; let mut bad = vec![];
        for c in 0..n { if dom[c] < 0.9 { bad.push(format!("{} dominant", who[c])); } if rec[c] > 0.5 { bad.push(format!("{} recessive", who[c])); } if cm[c][0] < -lim[c] || cm[c][1] > lim[c] { bad.push(format!("{} common mode", who[c])); } }
        if up > 0.5e-6 || down > 0.5e-6 { bad.push("bit timing".into()); }
        println!("{} | dominant after {:.0} ns, recessive after {:.0} ns at the far end | hart's CAN ground up to {vg:.2} V from its wire | {}", (0..n).map(|c| format!("{}: dominant {:.2}, recessive {:.2} V, common mode {:.1} to {:.1} V (limit {})", who[c], dom[c], rec[c], cm[c][0], cm[c][1], lim[c])).collect::<Vec<_>>().join("; "), up * 1e9, down * 1e9, if bad.is_empty() { "ok".into() } else { format!("FAIL: {}", bad.join(", ")) });
    } else { println!("{} | across C91 and its lead {vg:.1} V, after 1 us {settled:.1} V, hart's isolation {iso_v:.0} V, 15k pair at most {ig:.2} W for a moment", (0..n).map(|c| format!("{}: H {:.1}, L {:.1}, between {:.1} V, over 70 V for {:.0} ns (after the first us {:.1}, {:.1}, {:.1})", who[c], chips[c][0], chips[c][1], chips[c][2], over[c] * 1e9, late[c][0], late[c][1], late[c][2])).collect::<Vec<_>>().join("; ")); }
}
