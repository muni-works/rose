//! nerv brake for the mini, and a limb port opening into a short. Every number is predicted.
use std::collections::BTreeMap;
use vcad_ecad_sim::circuit::power::{ClampModel, MlccModel, PowerDevice, SwitchModel};
use vcad_ecad_sim::circuit::{Circuit, CircuitEnv, Device, MosfetModel, Polarity};

type A = BTreeMap<String, String>;

fn brake(n: &dyn Fn(&str, f64) -> f64) {
    let (regen, limbs) = (n("i", 14.0), n("limbs", 1.0) as usize);
    let (c, esr, lb, rb) = (n("c", 1000.0) * 1e-6, n("esr", 9.0) * 1e-3, n("lb", 0.2) * 1e-6, n("rb", 3.0) * 1e-3);
    let (cm, cp) = (n("cm", 20.0) * 1e-6, n("cp", 1.1) * 1e-6);
    let (on, band, delay, tau) = (n("on", 53.2), n("band", 0.6), n("delay", 2.0) * 1e-6, n("tau", 0.1) * 1e-6);
    let (res, lr, step, span) = (n("res", 1.65), n("lr", 0.0) * 1e-6, n("step", 20.0) * 1e-9, n("span", 4.0) * 1e-3);
    let (ceramic, spike) = (n("mlcc", 0.0) * 1e-6, n("spike", 0.0));
    let mut k = Circuit::new();
    let (q, b, x, d) = (k.node(), k.node(), k.node(), k.node());
    let mut charged = vec![];
    let mut ports = vec![];
    let v0 = on - band;
    for _ in 0..limbs {
        let (m, me, y, p) = (k.node(), k.node(), k.node(), k.node());
        k.add(Device::ISource { p: m, n: 0, i: regen / limbs as f64 });
        k.add(Device::Resistor { p: m, n: me, r: 5e-3 });
        charged.push((k.add(Device::Capacitor { p: me, n: 0, c: cm }), v0));
        k.add(Device::Inductor { p: m, n: y, l: n("lc", 0.8) * 1e-6 });
        k.add(Device::Resistor { p: y, n: p, r: 32e-3 });
        charged.push((k.add(Device::Capacitor { p, n: 0, c: cp }), v0));
        // FSV20100V: 0.66 V at 20 A.
        k.add(Device::Power(PowerDevice::Clamp { a: p, k: q, model: ClampModel::rectifier(0.42, 0.012) }));
        ports.push(p);
    }
    k.add(Device::Capacitor { p: q, n: 0, c: 1e-9 });
    let z = k.node();
    k.add(Device::Inductor { p: q, n: z, l: lb });
    k.add(Device::Resistor { p: z, n: b, r: rb });
    k.add(Device::Resistor { p: b, n: x, r: esr });
    charged.push((k.add(Device::Capacitor { p: x, n: 0, c }), v0 - 0.6));
    if ceramic > 0.0 { let w = k.node(); k.add(Device::Resistor { p: b, n: w, r: 3e-3 }); charged.push((k.add(Device::Capacitor { p: w, n: 0, c: ceramic }), v0 - 0.6)); }
    let mut hot = b;
    if lr > 0.0 { let w = k.node(); k.add(Device::Inductor { p: b, n: w, l: lr }); hot = w; k.add(Device::Power(PowerDevice::Clamp { a: d, k: b, model: ClampModel::rectifier(0.6, 0.02) })); }
    k.add(Device::Resistor { p: hot, n: d, r: res });
    let sw = k.add(Device::Power(PowerDevice::Switch { d, s: 0, model: SwitchModel { r_on_25: 0.01, alpha: 0.0, t_j: 25.0, r_off: 1e6, diode: ClampModel::rectifier(1e6, 1.0), on: false } }));
    let mut e = CircuitEnv::new(k, step);
    e.set_newton_tolerance(1e-6);
    for (id, v) in charged { e.precharge(id, v); }
    let (mut t, mut sense, mut want, mut is) = (0.0, v0, false, false);
    let mut queue: Vec<(f64, bool)> = vec![];
    let (mut hi, mut lo, mut edges, mut tb, mut last, mut shortest, mut cap2) = (f64::MIN, f64::MAX, 0u32, f64::MIN, 0.0, f64::MAX, 0.0);
    let (mut on_time, mut seen, mut edge_at) = (0.0, 0.0, -1.0);
    while t < span {
        let o = e.step();
        t += step;
        let v = ports.iter().map(|p| o.node_voltages[*p]).fold(f64::MIN, f64::max);
        // Pick-up on the sense wire for 100 ns after each switching edge.
        let noise = if t - edge_at < 100e-9 { spike * if is { -1.0 } else { 1.0 } } else { 0.0 };
        sense += (v + noise - sense) * (step / (tau + step));
        let w = if sense > on { true } else if sense < on - band { false } else { want };
        if w != want { want = w; queue.push((t + delay, w)); }
        while queue.first().is_some_and(|q| q.0 <= t) {
            let (_, w) = queue.remove(0);
            if w != is {
                is = w; e.set_value(sw, w as u8 as f64); e.mark_discontinuity();
                if t > span * 0.4 { edges += 1; if last > 0.0 { shortest = f64::min(shortest, t - last); } last = t; }
                edge_at = t;
            }
        }
        if t > span * 0.4 {
            seen += step; if is { on_time += step; }
            hi = hi.max(v); lo = lo.min(v); tb = tb.max(o.node_voltages[b]);
            let ic = (o.node_voltages[b] - o.node_voltages[x]) / esr; cap2 += ic * ic * step;
        }
    }
    println!("{:5.1} kHz  shortest pulse {:6.2} us  duty {:.2}  port {lo:.2}..{hi:.2} V ({:.2} p-p)  brake board max {tb:.2}  cap {:.1} A rms", edges as f64 / 2.0 / seen / 1e3, if shortest < 1.0 { shortest * 1e6 } else { f64::NAN }, on_time / seen, hi - lo, (cap2 / seen).sqrt());
}

/// The limb port's FETs open while feeding a short at the end of the cable.
fn port(n: &dyn Fn(&str, f64) -> f64) {
    let mut k = Circuit::new();
    let node: Vec<usize> = (0..8).map(|_| k.node()).collect();
    let (pack, up, out, bulk, port, y) = (node[0], node[1], node[2], node[3], node[4], node[5]);
    k.add(Device::VSource { p: pack, n: 0, v: 50.4 });
    k.add(Device::Inductor { p: pack, n: up, l: n("lup", 1.5) * 1e-6 });
    k.add(Device::Resistor { p: up, n: out, r: 0.045 });
    k.add(Device::Resistor { p: out, n: bulk, r: n("esr", 350.0) * 1e-3 });
    let c1 = k.add(Device::Capacitor { p: bulk, n: 0, c: n("bulk", 47.0) * 1e-6 });
    let c2 = k.add(Device::Capacitor { p: out, n: 0, c: 2e-6 });
    let diode = ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.02, v_f0: 1e6, r_f: 1.0 };
    let fet = k.add(Device::Power(PowerDevice::Switch { d: out, s: port, model: SwitchModel { r_on_25: 0.013, alpha: 0.0, t_j: 25.0, r_off: 1e6, diode, on: true } }));
    let c3 = k.add(Device::Capacitor { p: port, n: 0, c: n("cp", 1.1) * 1e-6 });
    // SMBJ58A: 64.4 V breakdown, 93.6 V at 6.4 A; forward 3.5 V maximum at 35 A.
    let tvs = k.add(Device::Power(PowerDevice::Clamp { a: 0, k: port, model: ClampModel { r_f: n("rf", 0.08), v_f0: 0.7, ..ClampModel::tvs(64.4, 1e-3, 93.6, 6.4) } }));
    let lead = k.add(Device::Inductor { p: port, n: y, l: n("l", 0.8) * 1e-6 });
    let bolt = k.add(Device::Resistor { p: y, n: 0, r: 1e5 });
    k.add(Device::Resistor { p: node[6], n: 0, r: 1.0 }); k.add(Device::Resistor { p: node[7], n: 0, r: 1.0 });
    let h = n("step", 2.0) * 1e-9;
    let mut e = CircuitEnv::new(k, h);
    e.set_newton_tolerance(1e-6);
    for c in [c1, c2, c3] { e.precharge(c, 50.4); }
    for _ in 0..1000 { e.step(); }
    e.set_value(bolt, n("r", 32.0) * 1e-3 + 1e-3); e.mark_discontinuity();
    let (trip, wait) = (n("trip", 50.0), n("wait", 2.2) * 1e-6);
    let (mut over, mut open, mut at, mut low, mut ip, mut i2, mut j) = (None, None, 0.0, 0.0f64, 0.0f64, 0.0, 0.0);
    for s in 0..(80e-6 / h) as usize {
        let t = s as f64 * h;
        let o = e.step();
        let i = o.device_currents[lead];
        if over.is_none() && i > trip { over = Some(t); }
        if open.is_none() && over.is_some_and(|x| t - x >= wait) { open = Some(t); at = i; e.set_value(fet, 0.0); e.mark_discontinuity(); }
        if open.is_some() { let d = o.device_currents[tvs].max(0.0); let v = o.node_voltages[port]; low = low.min(v); ip = ip.max(d); i2 += d * d * h; j += d * (-v).max(0.0) * h; }
    }
    println!("current at opening {at:.0} A, port lowest {low:.1} V, clamp peak {ip:.0} A, {i2:.4} A2s, {:.2} mJ", j * 1e3);
}

/// Three brake channels with their own thresholds; one may be failed open or shorted.
fn brake3(n: &dyn Fn(&str, f64) -> f64) {
    let (regen, c, esr) = (n("i", 28.9), n("c", 1880.0) * 1e-6, n("esr", 4.5) * 1e-3);
    let (on, stag, band, delay, tau) = (n("on", 52.56), n("stag", 0.0), n("band", 0.6), n("delay", 2.0) * 1e-6, n("tau", 1.0) * 1e-6);
    let (h, span, open, shorted) = (n("step", 20.0) * 1e-9, n("span", 10.0) * 1e-3, n("open", 0.0) as usize, n("shorted", 0.0) as usize);
    let mut k = Circuit::new();
    let (m, me, y, p, q, z, b, x) = (k.node(), k.node(), k.node(), k.node(), k.node(), k.node(), k.node(), k.node());
    let v0 = on - band;
    k.add(Device::ISource { p: m, n: 0, i: regen });
    k.add(Device::Resistor { p: m, n: me, r: 5e-3 });
    let c1 = k.add(Device::Capacitor { p: me, n: 0, c: n("cm", 20.0) * 1e-6 });
    // Two arms share the fall, so two cables and two diodes in parallel.
    k.add(Device::Inductor { p: m, n: y, l: 0.4e-6 });
    k.add(Device::Resistor { p: y, n: p, r: 21e-3 });
    let c2 = k.add(Device::Capacitor { p, n: 0, c: 2.2e-6 });
    k.add(Device::Power(PowerDevice::Clamp { a: p, k: q, model: ClampModel::rectifier(0.42, 0.006) }));
    k.add(Device::Capacitor { p: q, n: 0, c: 1e-9 });
    k.add(Device::Inductor { p: q, n: z, l: n("lb", 0.2) * 1e-6 });
    k.add(Device::Resistor { p: z, n: b, r: 3e-3 });
    k.add(Device::Resistor { p: b, n: x, r: esr });
    let c3 = k.add(Device::Capacitor { p: x, n: 0, c });
    let sw: Vec<usize> = (1..=3).map(|j| {
        let d = k.node();
        k.add(Device::Resistor { p: b, n: d, r: if j == open { 1e6 } else { n("res", 2.625) } });
        k.add(Device::Power(PowerDevice::Switch { d, s: 0, model: SwitchModel { r_on_25: 0.01, alpha: 0.0, t_j: 25.0, r_off: 1e6, diode: ClampModel::rectifier(1e6, 1.0), on: j == shorted } }))
    }).collect();
    let mut e = CircuitEnv::new(k, h);
    e.set_newton_tolerance(1e-6);
    for (id, v) in [(c1, v0), (c2, v0), (c3, v0 - 0.6)] { e.precharge(id, v); }
    let (mut t, mut sense, mut hi, mut lo, mut i2, mut seen) = (0.0, v0, f64::MIN, f64::MAX, 0.0, 0.0);
    let (mut want, mut is, mut on_t, mut edges, mut last, mut shortest) = ([false; 3], [false; 3], [0.0; 3], [0u32; 3], [0.0f64; 3], f64::MAX);
    let mut queue: Vec<(f64, usize, bool)> = vec![];
    let mut peak = f64::MIN;
    while t < span {
        let o = e.step(); t += h;
        let v = o.node_voltages[p];
        sense += (v - sense) * h / (tau + h);
        for j in 0..3 {
            let th = on + stag * j as f64;
            let w = if sense > th { true } else if sense < th - band { false } else { want[j] };
            if w != want[j] { want[j] = w; queue.push((t + delay, j, w)); }
        }
        while queue.first().is_some_and(|q| q.0 <= t) {
            let (_, j, w) = queue.remove(0);
            if w != is[j] && j + 1 != shorted { is[j] = w; e.set_value(sw[j], w as u8 as f64); e.mark_discontinuity(); if t > 0.3 * span { edges[j] += 1; shortest = shortest.min(t - last[j]); } last[j] = t; }
        }
        peak = peak.max(v);
        if t > 0.3 * span { seen += h; hi = hi.max(v); lo = lo.min(v); let ic = (o.node_voltages[b] - o.node_voltages[x]) / esr; i2 += ic * ic * h; for j in 0..3 { if is[j] { on_t[j] += h; } } }
    }
    println!("port {lo:.2}..{hi:.2} V (first peak {peak:.2})  on-time {:?} %  {:?} kHz  shortest {:.1} us  cap {:.1} A rms", on_t.map(|x| (x / seen * 100.0).round()), edges.map(|x| (x as f64 / 2.0 / seen / 100.0).round() / 10.0), shortest * 1e6, (i2 / seen).sqrt());
}

/// Pack, nerv's input breaker and limb port in one circuit, with a short on a limb (default) or on nerv's bus.
fn chain(n: &dyn Fn(&str, f64) -> f64, bus_short: bool) {
    let (rp, lp) = (n("rp", 84.0) * 1e-3, n("lp", 0.6) * 1e-6);
    let mut k = Circuit::new();
    let nn: Vec<usize> = (0..8).map(|_| k.node()).collect();
    let (pack, a, inp, bus, bulk, port, y, cer) = (nn[0], nn[1], nn[2], nn[3], nn[4], nn[5], nn[6], nn[7]);
    let bus_n = bus;
    k.add(Device::VSource { p: pack, n: 0, v: n("vpack", 50.4) });
    let l1 = k.add(Device::Inductor { p: pack, n: a, l: lp });
    k.add(Device::Resistor { p: a, n: inp, r: rp });
    let c0 = k.add(Device::Capacitor { p: inp, n: 0, c: n("cin", 1.0) * 1e-6 });
    let d1 = k.add(Device::Power(PowerDevice::Clamp { a: 0, k: inp, model: ClampModel::tvs(n("dvbr", 64.4), 1e-3, 93.6, n("dipp", 53.0)) }));
    let fet = |r: f64| SwitchModel { r_on_25: r, alpha: 0.0, t_j: 25.0, r_off: 1e6, diode: ClampModel { v_br: 100.0, i_test: 1e-3, r_br: 0.02, v_f0: 1e6, r_f: 1.0 }, on: true };
    // The input breaker's shunt and FETs. ls=nH: the loop's real inductance, so the first jump of current is a slope and not a step.
    let drain = k.node();
    let sl = n("ls", 0.0) * 1e-9;
    let l0 = if sl > 0.0 { Some(k.add(Device::Inductor { p: inp, n: drain, l: sl })) } else { k.add(Device::Resistor { p: inp, n: drain, r: 1e-6 }); None };
    let s1 = k.add(Device::Power(PowerDevice::Switch { d: drain, s: bus, model: fet(4e-3) }));
    k.add(Device::Resistor { p: bus, n: bulk, r: n("esr", 350.0) * 1e-3 });
    let c1 = k.add(Device::Capacitor { p: bulk, n: 0, c: 47e-6 });
    k.add(Device::Resistor { p: bus, n: cer, r: 5e-3 });
    let c2 = k.add(Device::Capacitor { p: cer, n: 0, c: n("mlcc", 2.2) * 1e-6 });
    let freewheel = |k: &mut Circuit, x| { k.add(Device::Power(PowerDevice::Clamp { a: 0, k: x, model: ClampModel { r_f: 0.03, v_f0: 0.8, ..ClampModel::tvs(64.4, 1e-3, 93.6, 16.0) } })) };
    freewheel(&mut k, bus); freewheel(&mut k, port);
    let s2 = k.add(Device::Power(PowerDevice::Switch { d: bus, s: port, model: fet(13e-3) }));
    let c3 = k.add(Device::Capacitor { p: port, n: 0, c: 1.1e-6 });
    let l2 = k.add(Device::Inductor { p: port, n: y, l: n("l", 0.8) * 1e-6 });
    let bolt = k.add(Device::Resistor { p: y, n: 0, r: 1e5 });
    let bolt2 = k.add(Device::Resistor { p: bus, n: 0, r: 1e5 });
    // The head on port 5: fuse, Schottky, 2.2 uF (half left), shunt and FETs, cable, 2.2 uF and a clamp, 40 W.
    let hn: Vec<usize> = (0..4).map(|_| k.node()).collect();
    k.add(Device::Resistor { p: inp, n: hn[0], r: 0.025 });
    k.add(Device::Power(PowerDevice::Clamp { a: hn[0], k: hn[1], model: ClampModel::rectifier(0.45, 0.02) }));
    let ch1 = k.add(Device::Capacitor { p: hn[1], n: 0, c: 1.0e-6 });
    k.add(Device::Resistor { p: hn[1], n: hn[2], r: 0.0542 });
    k.add(Device::Inductor { p: hn[2], n: hn[3], l: n("lh", 0.3) * 1e-6 });
    let ch2 = k.add(Device::Capacitor { p: hn[3], n: 0, c: n("ch", 1.0) * 1e-6 });
    k.add(Device::Power(PowerDevice::Clamp { a: 0, k: hn[3], model: ClampModel::tvs(n("hvbr", 64.4), 1e-3, 93.6, 53.0) }));
    k.add(Device::Resistor { p: hn[3], n: 0, r: 60.0 });
    // Load already flowing when the short lands.
    let base = n("base", 0.0);
    let rb = n("vpack", 50.4) / base.max(1e-3) - rp;
    let load = k.add(Device::Resistor { p: bus, n: 0, r: rb });
    let h = n("step", 2.0) * 1e-9;
    let mut e = CircuitEnv::new(k, h);
    e.set_newton_tolerance(1e-6);
    for c in [c0, c1, c2, c3, ch1, ch2] { e.precharge(c, n("vpack", 50.4)); }
    for _ in 0..if base > 0.0 { (200e-6 / h) as usize } else { 500 } { e.step(); }
    let dump = n("dump", 0.0) * 1e-3;
    if dump > 0.0 {} else if bus_short { e.set_value(bolt2, 2e-3); } else { e.set_value(bolt, 33e-3); }
    e.mark_discontinuity();
    let (ptrip, pwait) = (n("ptrip", 50.0), n("pwait", 2.2) * 1e-6);
    let (itrip, iwait, itau) = (n("itrip", 70.0), n("iwait", 1.8) * 1e-6, n("itau", 4.64) * 1e-6);
    let (atrip, atau, aq) = (n("atrip", 136.0), n("atau", 15.0) * 1e-6, n("aq", 15e-9)); // V.s of overdrive on 0.5 mohm
    let (mut pov, mut pop, mut iov, mut iop, mut fi, mut fa, mut acc, mut at) = (None, None, None, None, if base > 0.0 { base } else { 0.0 }, if base > 0.0 { base } else { 0.0 }, 0.0f64, None);
    let (mut pk, mut fam, mut fim, mut ipo, mut iio, mut t_pk, mut im) = (0.0f64, 0.0f64, 0.0f64, 0.0, 0.0, 0.0, 0.0f64);
    let mut was = (0.0, 0.0);
    let mut hw: std::collections::VecDeque<f64> = Default::default(); let mut bw = hw.clone();
    let (mut trough, mut top, mut jump, mut fast, mut slow, mut swing) = (1e9f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, (0.0f64, 0.0f64, 1e9f64, 0.0f64));
    let (mut dp, mut dv, mut de, mut dt, mut fv, mut fe) = (0.0f64, 0.0f64, 0.0, 0.0, 0.0f64, 0.0);
    for s in 0..(n("span", 150.0) * 1e-6 / h) as usize {
        let t = s as f64 * h;
        if dump > 0.0 && s % 500 == 0 { let x = 1.0 - (t / dump).min(1.0); e.set_value(load, if x > 1e-3 { rb / x } else { 1e6 }); }
        let o = e.step();
        let i = o.device_currents[l1];
        { let x = o.node_voltages[hn[3]]; trough = trough.min(x); top = top.max(x); jump = jump.max(x - trough); hw.push_back(x); let m = (10e-6 / h) as usize; if hw.len() > m { let w = hw.pop_front().unwrap(); slow = slow.max((x - w) / 10.0); } let u = (1e-6 / h) as usize; if hw.len() > u { fast = fast.max(x - hw[hw.len() - u - 1]); }
          let x = o.node_voltages[bus_n]; bw.push_back(x); if bw.len() > (20e-9 / h) as usize { let w = bw.pop_front().unwrap(); let r = (x - w) / 0.02; swing.0 = swing.0.min(r); swing.1 = swing.1.max(r); } swing.2 = swing.2.min(x); swing.3 = swing.3.max(x); }
        let vi = l0.map_or((o.node_voltages[inp] - o.node_voltages[bus]) / 4e-3, |l| o.device_currents[l]);
        let ii = if iop.is_none() { vi } else { 0.0 };
        if i > pk { pk = i; t_pk = t; }
        // Inductance in a sense loop adds (L/R) di/dt to what the chip's filter sees.
        let lead = |now: f64, was: f64, k: &str| now + n(k, 0.0) * 1e-6 * (now - was) / h;
        let (isee, asee) = if s == 0 { (ii, i) } else { (lead(ii, was.0, "ilr"), lead(i, was.1, "alr")) };
        was = (ii, i);
        fa += (asee - fa) * h / (atau + h); fam = fam.max(fa);
        fi += (isee - fi) * h / (itau + h); fim = fim.max(fi); im = im.max(ii);
        acc = (acc + (fa - atrip) * 0.5e-3 * h).max(0.0);
        if at.is_none() && acc >= aq { at = Some((t, i)); }
        if iop.is_some() { let (c, v) = (-o.device_currents[d1], o.node_voltages[inp]); dp = dp.max(c); dv = dv.max(v); de += c * v * h; let q = o.device_currents[s1]; let w = v - o.node_voltages[bus]; fv = fv.max(w); fe += q * w * h; if c > 1.0 { dt += h; } }
        let ip = o.device_currents[l2];
        if pov.is_none() && ip > ptrip { pov = Some(t); }
        if pop.is_none() && pov.is_some_and(|x| t - x >= pwait) { pop = Some(t); ipo = ip; e.set_value(s2, 0.0); e.mark_discontinuity(); }
        if fi > itrip { iov = iov.or(Some(t)); } else { iov = None; }
        if iop.is_none() && iov.is_some_and(|x| t - x >= iwait) { iop = Some(t); iio = ii; e.set_value(s1, 0.0); e.mark_discontinuity(); }
    }
    println!("head plug: {trough:.1} to {top:.1} V, largest rise {jump:.1} V, steepest {fast:.2} V in 1 us, {slow:.3} V/us over 10 us | bus {:.1} to {:.1} V, slew {:.0} to {:.0} V/us", swing.2, swing.3, swing.0, swing.1);
    if bus_short { println!("input clamp: peak {dp:.0} A, {dv:.1} V, {:.0} mJ in {:.1} us; input FETs {fv:.1} V, {:.1} mJ", de * 1e3, dt * 1e6, fe * 1e3); }
    let us = |x: Option<f64>| x.map_or("stays".into(), |t| format!("{:.1} us", t * 1e6));
    println!("port {} ({ipo:.0} A) | input {} ({iio:.0} A; peak {im:.0}, filtered {fim:.0} A) | pack peak {pk:.0} A at {:.1} us, filtered {fam:.0} A = {:.0} % of trip, {}", us(pop), us(iop), t_pk * 1e6, fam / atrip * 100.0, at.map_or("STAYS ON".into(), |(t, i): (f64, f64)| format!("PACK TRIPS {:.1} us at {i:.0} A", t * 1e6)));
}

/// A fall feeding constant power into every joint at once, with 4.7 ohm channels at staggered thresholds.
fn fall(n: &dyn Fn(&str, f64) -> f64) {
    let (p0, joules, ramp, tt) = (n("p", 1910.0), n("j", 170.0), n("ramp", 0.0) * 1e-3, n("tt", 0.0));
    let (np, res, h) = (n("ports", 4.0), n("res", 4.7 * 1.05), n("step", 100.0) * 1e-9);
    let (on, stag, band, delay, tau) = (n("on", 53.2 * 1.012), n("stag", 0.4), n("band", 0.6), n("delay", 2.0) * 1e-6, n("tau", 1.0) * 1e-6);
    let (esr, open, pack, v0) = (n("esr", 9.0) * 1e-3, n("open", 0.0) as usize, n("pack", 0.0) > 0.0, n("v0", n("vpack", 50.4)));
    // turn 0: each threshold owns a channel; 1: channels take turns; stag=0 switches them together. cut: feed stops cut ms after 56 V.
    let (ch, turn, cut) = (n("ch", 3.0) as usize, n("turn", 0.0) > 0.0, n("cut", 0.0) * 1e-3);
    let mut k = Circuit::new();
    let (m, me, y, p, q, b, x, nb, nx, u, src) = (k.node(), k.node(), k.node(), k.node(), k.node(), k.node(), k.node(), k.node(), k.node(), k.node(), k.node());
    let feed = k.add(Device::ISource { p: m, n: 0, i: 0.0 });
    k.add(Device::Resistor { p: m, n: me, r: 5e-3 / np });
    let mut caps = vec![(k.add(Device::Capacitor { p: me, n: 0, c: 20e-6 * np }), v0)];
    k.add(Device::Inductor { p: m, n: y, l: 0.8e-6 / np });
    k.add(Device::Resistor { p: y, n: p, r: 32e-3 / np });
    caps.push((k.add(Device::Capacitor { p, n: 0, c: 1.1e-6 * np }), v0));
    // SMBJ58A: 64.4 V (lowest) or 71.2 V (highest) breakdown, 93.6 V at 6.4 A.
    let one = ClampModel::tvs(n("vbr", 64.4), 1e-3, 93.6, 6.4);
    let port = k.add(Device::Power(PowerDevice::Clamp { a: 0, k: p, model: ClampModel { r_br: one.r_br / np, i_test: 1e-3 * np, ..one } }));
    k.add(Device::Power(PowerDevice::Clamp { a: p, k: q, model: ClampModel::rectifier(0.42, 0.012 / np) }));
    k.add(Device::Capacitor { p: q, n: 0, c: 10e-9 });
    k.add(Device::Resistor { p: q, n: b, r: 3e-3 });
    k.add(Device::Resistor { p: b, n: x, r: esr });
    caps.push((k.add(Device::Capacitor { p: x, n: 0, c: n("c", 470.0) * 1e-6 }), v0 - 0.4));
    // nerv's own bus behind the port FETs, with its bulk capacitor, clamp and the pack.
    k.add(Device::Resistor { p, n: nb, r: 18e-3 / np });
    k.add(Device::Resistor { p: nb, n: nx, r: 0.35 });
    caps.push((k.add(Device::Capacitor { p: nx, n: 0, c: 47e-6 }), v0));
    caps.push((k.add(Device::Capacitor { p: nb, n: 0, c: 4.4e-6 }), v0));
    let bus = k.add(Device::Power(PowerDevice::Clamp { a: 0, k: nb, model: one }));
    k.add(Device::Inductor { p: nb, n: u, l: 0.6e-6 });
    let feedback = k.add(Device::Resistor { p: u, n: src, r: if pack { n("rp", 84.0) * 1e-3 } else { 1e6 } });
    k.add(Device::VSource { p: src, n: 0, v: v0 });
    let sw: Vec<(usize, usize)> = (1..=ch).map(|j| {
        let d = k.node();
        let r = k.add(Device::Resistor { p: b, n: d, r: if j == open { 1e7 } else { res } });
        (r, k.add(Device::Power(PowerDevice::Switch { d, s: 0, model: SwitchModel { r_on_25: 0.01, alpha: 0.0, t_j: 25.0, r_off: 1e6, diode: ClampModel::rectifier(1e6, 1.0), on: false } })))
    }).collect();
    let mut e = CircuitEnv::new(k, h);
    e.set_newton_tolerance(1e-6);
    for (id, v) in caps { e.precharge(id, v); }
    let (mut t, mut sense, mut vm, mut fed) = (0.0, v0, v0, 0.0);
    let (mut want, mut is, mut ej, mut ppk) = ([false; 4], [false; 4], [0.0; 4], [0.0f64; 4]);
    let (mut hm, mut hn, mut hb, mut over58, mut over60, mut over56) = (0.0f64, 0.0f64, 0.0f64, 0.0, 0.0, 0.0);
    let (mut e_port, mut e_bus, mut i_port, mut e_pack, mut i_pack) = (0.0, 0.0, 0.0f64, 0.0, 0.0f64);
    let mut queue: Vec<(f64, usize, bool)> = vec![];
    let mut avg = (0.0, 0.0);
    let (mut c2, mut cpk, mut swaps, mut fifo, mut nxt, mut over, mut ripple) = (0.0, 0.0f64, [0u32; 4], Vec::<usize>::new(), 0usize, None, (f64::MAX, f64::MIN));
    while fed < joules * 0.985 && t < n("span", 1000.0) * 1e-3 {
        let shape = if tt > 0.0 { (-2.0 * t / tt).exp() } else { 1.0 } * if ramp > 0.0 { (t / ramp).min(1.0) } else { 1.0 };
        if over.is_none() && cut > 0.0 && vm > 56.0 { over = Some(t); }
        let i = if over.is_some_and(|x| t > x + cut) { 0.0 } else { p0 * shape / vm };
        e.set_value(feed, i);
        let o = e.step(); t += h;
        if !o.converged { println!("ABORTED: did not converge at {:.3} ms", t * 1e3); std::process::exit(2); }
        let v = &o.node_voltages;
        fed += i * v[m] * h;
        vm = v[m];
        sense += (v[p] - sense) * h / (tau + h);
        for j in 0..ch {
            let th = on + stag * j as f64;
            let w = if sense > th { true } else if sense < th - band { false } else { want[j] };
            if w != want[j] { want[j] = w; queue.push((t + delay, j, w)); }
        }
        while queue.first().is_some_and(|q| q.0 <= t) {
            let (_, j, w) = queue.remove(0);
            let j = if !turn { j } else if w { while is[nxt % ch] { nxt += 1; } nxt += 1; fifo.push((nxt - 1) % ch); (nxt - 1) % ch } else { fifo.remove(0) };
            if w != is[j] { is[j] = w; e.set_value(sw[j].1, w as u8 as f64); e.mark_discontinuity(); swaps[j] += 1; }
        }
        for j in 0..ch { let c = o.device_currents[sw[j].0]; let w = c * c * if j + 1 == open { 0.0 } else { res }; ej[j] += w * h; ppk[j] = ppk[j].max(w); }
        let ic = (v[b] - v[x]) / esr; if t > 3e-3 { c2 += ic * ic * h; ripple = (ripple.0.min(vm), ripple.1.max(vm)); } cpk = cpk.max(ic.abs());
        hm = hm.max(vm); hn = hn.max(v[p]); hb = hb.max(v[b]);
        if vm > 58.0 { over58 += h; } if vm > 60.0 { over60 += h; } if v[p].max(v[nb]) > 56.0 { over56 += h; }
        if t > 5e-3 { avg = (avg.0 + vm * h, avg.1 + h); }
        let (cp, cb) = (-o.device_currents[port], -o.device_currents[bus]);
        e_port += cp * v[p] / np * h; e_bus += cb * v[nb] * h; i_port = i_port.max(cp / np);
        let ip = o.device_currents[feedback]; e_pack += ip * v0 * h; i_pack = i_pack.max(ip);
    }
    let r = |a: [f64; 4], d: f64| a.map(|x| (x * d).round() / d);
    println!("cap {:.1} A rms, {cpk:.0} A peak; ripple at motors {:.2} V; switching {:?} kHz; channel {:.1} A", (c2 / (t - 3e-3)).sqrt(), ripple.1 - ripple.0, swaps.map(|x| (x as f64 / 2.0 / t / 100.0).round() / 10.0), hb / res);
    println!("motors {hm:.2} V (mean {:.2}), nerv port {hn:.2}, brake bus {hb:.2} | over 58 V {:.2} ms, over 60 V {:.2} ms, port over 56 V {:.2} ms | {:.0} J in {:.0} ms | resistors {:?} J, peak {:?} W | port clamp {e_port:.2} J {i_port:.2} A each, bus clamp {e_bus:.2} J | pack {:.0} J, {i_pack:.0} A  {}",
        avg.0 / avg.1, over58 * 1e3, over60 * 1e3, over56 * 1e3, fed, t * 1e3, r(ej, 10.0), r(ppk, 1.0), if pack { e_pack } else { 0.0 }, if hm > 58.0 { "OVER 58" } else { "under 58" });
}

/// IPT015N10N5 single-pulse Zth(jc), maximum curve, as five RC stages (same as hart-check).
const ZTH: [(f64, f64); 5] = [(4.4e-3, 3e-6), (10e-3, 30e-6), (40e-3, 300e-6), (150e-3, 3e-3), (195e-3, 30e-3)];
/// IPT015N10N5 current limit (A) for a pulse of `t` seconds at `v` volts, 25 C case, log-log between the 1, 10 and 100 us lines.
fn soa(t: f64, v: f64) -> f64 {
    let at = |p: &[(f64, f64)]| { let k = p.windows(2).position(|w| v <= w[1].0).unwrap_or(p.len() - 2); let (a, b) = (p[k], p[k + 1]); let x = (v.max(a.0) / a.0).ln() / (b.0 / a.0).ln(); (a.1.ln() + x * (b.1 / a.1).ln()).exp() };
    let l = [at(&[(0.1, 1412.), (72., 1412.), (100., 1000.)]), at(&[(0.1, 1412.), (14., 1412.), (70., 290.), (100., 150.)]), at(&[(0.1, 1412.), (4., 1300.), (20., 270.), (100., 10.)])];
    let x = (t.max(1e-6) / 1e-6).log10().min(2.0);
    let k = (x as usize).min(1);
    (l[k].ln() + (x - k as f64) * (l[k + 1] / l[k]).ln()).exp()
}

/// nerv's input FETs open into a short on nerv's bus, with a TVS and diode from their drains to the shared gate node.
fn gate(n: &dyn Fn(&str, f64) -> f64) {
    let (rp, lp, io, tj) = (n("rp", 84.0) * 1e-3, n("lp", 0.3) * 1e-6, n("io", 521.0), n("tj", 25.0));
    let mut k = Circuit::new();
    let nq = n("fets", 2.0) as usize; // three: Q59 fitted
    let mut nd = || k.node();
    let (pack, a, vin, vs, g, src, bst, pc, mid, plug, hs) = (nd(), nd(), nd(), nd(), nd(), nd(), nd(), nd(), nd(), nd(), nd());
    let q: Vec<[usize; 3]> = (0..nq).map(|_| [nd(), nd(), nd()]).collect();
    let v0 = n("vin", 50.4);
    k.add(Device::VSource { p: pack, n: 0, v: v0 });
    let l1 = k.add(Device::Inductor { p: pack, n: a, l: lp });
    k.add(Device::Resistor { p: a, n: vin, r: rp });
    // C1 with its own 5 mohm and 1 nH left out.
    k.add(Device::Resistor { p: vin, n: pc, r: 5e-3 });
    let c1 = k.add(Device::Capacitor { p: pc, n: 0, c: n("cin", 1.0) * 1e-6 });
    let hot = 1.0 + 0.001 * (n("tz", 25.0) - 25.0);
    // ld=nH: the inductance of the pads and lead of each clamp.
    let lead = |k: &mut Circuit| { let l = n("ld", 0.0) * 1e-9; if l > 0.0 { let x = k.node(); k.add(Device::Inductor { p: vin, n: x, l }); x } else { vin } };
    let (kd1, kd79) = (lead(&mut k), lead(&mut k));
    let d1 = k.add(Device::Power(PowerDevice::Clamp { a: 0, k: kd1, model: ClampModel { r_br: n("dr", 0.55), ..ClampModel::tvs(n("dvbr", 64.4) * hot, 1e-3, 93.6 * hot, 53.0) } }));
    let d79 = k.add(Device::Power(PowerDevice::Clamp { a: 0, k: kd79, model: ClampModel { r_br: n("dr", 0.55), ..ClampModel::tvs(n("dvbr2", 1e6) * hot, 1e-3, 2e6, 53.0) } }));
    k.add(Device::Resistor { p: vin, n: vs, r: 1e-3 });
    let mut ids = vec![];
    let mut heat = vec![];
    for (j, x) in q.iter().enumerate() {
        let vt0 = n(["vt1", "vt2", "vt3"][j], 3.0) - 6e-3 * (tj - 25.0);
        let warm = 1.0 + 0.006 * (tj - 25.0);
        let [gi, di, rg] = *x;
        k.add(Device::Resistor { p: g, n: rg, r: 2.2 }); k.add(Device::Resistor { p: rg, n: gi, r: 1.4 });
        // Self-heating: the threshold falls 6 mV per kelvin of junction rise, here as a source in the gate.
        let gt = k.node(); heat.push(k.add(Device::VSource { p: gt, n: gi, v: 0.0 }));
        k.add(Device::Resistor { p: vs, n: di, r: 0.9e-3 * warm });
        let ch = k.add(Device::Mosfet { d: di, g: gt, s: src, model: MosfetModel { kp: 392.0 / warm, vt0, lambda: 0.0, polarity: Polarity::N } });
        let av = k.add(Device::Power(PowerDevice::Clamp { a: src, k: di, model: ClampModel { v_br: n("bv", 100.0), i_test: 1e-3, r_br: 0.01, v_f0: 0.75, r_f: 1e-3 } }));
        k.add(Device::Capacitor { p: gi, n: src, c: 12e-9 });
        let c0 = (34e-9 - 80e-12 * 50.0) / (8.0 * (50.0f64 / 8.0).atan());
        k.add(Device::Power(PowerDevice::Mlcc { p: di, n: gi, model: MlccModel { c0: c0 + 80e-12, c_inf: 80e-12, v_half: 8.0 } }));
        k.add(Device::Power(PowerDevice::Mlcc { p: di, n: src, model: MlccModel { c0: 1e-8, c_inf: 1.5e-9, v_half: 10.0 } }));
        ids.push((ch, av));
    }
    // The clamp: SMAJ54A, 4.5 ohm on the sheet's 10/1000 us line, and a series diode.
    let z = if n("clamp", 1.0) > 0.0 { let v = n("vz", 60.0) * hot; Some(k.add(Device::Power(PowerDevice::Clamp { a: g, k: vs, model: ClampModel { v_br: v + 0.7, i_test: 1e-3, r_br: n("rz", 4.5) + 0.3, v_f0: 1e6, r_f: 1.0 } }))) } else { None };
    // Gate driver: 12 V over the source through R6, or pulled to the source through R7 and the chip's 0.7 to 1.3 ohm.
    k.add(Device::VSource { p: bst, n: src, v: 12.0 });
    let close = n("close", 0.0) > 0.0; // switching on onto a short that is already there
    let ideal = |r: f64, on| SwitchModel { r_on_25: r, alpha: 0.0, t_j: 25.0, r_off: 1e8, diode: ClampModel::rectifier(1e6, 1.0), on };
    let up = k.add(Device::Power(PowerDevice::Switch { d: bst, s: g, model: ideal(11.0, !close) }));
    let dn = k.add(Device::Power(PowerDevice::Switch { d: g, s: src, model: ideal(n("r7", 10.0) + n("rpd", 1.0), close) }));
    // The bus: shorted, with what is left of its bulk behind the short.
    let lbus = k.add(Device::Inductor { p: src, n: mid, l: n("ls", 20.0) * 1e-9 });
    let bolt = k.add(Device::Resistor { p: mid, n: 0, r: 1e3 });
    let cb = k.add(Device::Capacitor { p: src, n: 0, c: 4e-6 });
    let fw = k.add(Device::Power(PowerDevice::Clamp { a: 0, k: src, model: ClampModel { r_f: n("fwr", 0.03), v_f0: if n("d3", 1.0) > 0.0 { 0.8 } else { 1e6 }, ..ClampModel::tvs(64.4, 1e-3, 93.6, 16.0) } }));
    // nogn's port: fuse, Schottky, 2.2 uF (half left at voltage), shunt and two FETs, cable, 2.2 uF and SMBJ58A at the plug.
    let x1 = k.node();
    k.add(Device::Resistor { p: vin, n: x1, r: n("rfuse", 25.0) * 1e-3 });
    k.add(Device::Power(PowerDevice::Clamp { a: x1, k: hs, model: ClampModel::rectifier(0.45, 0.02) }));
    let ch1 = k.add(Device::Capacitor { p: hs, n: 0, c: 1.0e-6 });
    let x2 = k.node();
    k.add(Device::Resistor { p: hs, n: x2, r: 0.025 + 2.0 * 0.0146 });
    let lc = k.add(Device::Inductor { p: x2, n: plug, l: n("lh", 0.3) * 1e-6 });
    let ch2 = k.add(Device::Capacitor { p: plug, n: 0, c: 1.0e-6 });
    let dh = k.add(Device::Power(PowerDevice::Clamp { a: 0, k: plug, model: ClampModel::tvs(n("hvbr", 71.2), 1e-3, 93.6, n("hipp", 53.0)) }));
    k.add(Device::Resistor { p: plug, n: 0, r: 60.0 });
    let h = n("step", 0.5) * 1e-9;
    let mut e = CircuitEnv::new(k, h);
    e.set_newton_tolerance(1e-5);
    for c in [c1, ch1, ch2, cb] { e.precharge(c, if close && c == cb { 0.0 } else { v0 - 0.4 }); }
    if close { e.set_value(bolt, n("bolt", 2.0) * 1e-3); }
    for _ in 0..20000 { e.step(); }
    if close { e.set_value(dn, 0.0); e.set_value(up, 1.0); } else { e.set_value(bolt, n("bolt", 2.0) * 1e-3); } e.mark_discontinuity();
    let (mut t, mut off, mut end) = (0.0, None, None);
    let mut last = None::<f64>;
    let (mut pk, mut pkh, mut up_s, mut dn_s, mut i_max, mut iz, mut id1, mut vgs, mut over60, mut fall) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0, 0.0f64);
    let mut f = [[0.0f64; 5]; 3]; let mut log: Vec<(f64, [(f64, f64); 3])> = vec![]; let mut en = [0.0f64; 3];
    let mut rise = [0.0f64; 3];
    let mut dw = (0.0f64, 0.0f64, 0.0, 0.0);
    let mut above = (0.0, 0.0); let mut over80 = 0.0;
    let mut fo = [[0.0f64; 5]; 3];
    let mut win: std::collections::VecDeque<f64> = Default::default();
    const RC: [f64; 5] = [0.1e-6, 0.3e-6, 1e-6, 2e-6, 4e-6]; let mut pins = [(f64::NAN, 1e9f64, 0.0f64); 5];
    let mut dneg = (0.0f64, f64::NAN, f64::NAN);
    let mut dlow = 1e9f64; // the drain side: VS, CS+, CS-, ISCP
    let mut bw: std::collections::VecDeque<f64> = Default::default(); let mut bus = (0.0f64, 0.0, 0.0f64, 0.0f64);
    let every = n("trace", 0.0) * 1e-6;
    let mut nx = 0.0;
    while t < n("span", 60.0) * 1e-6 {
        let o = match e.try_step() { Ok(o) => o, Err(x) => { println!("FAIL: the solver gave up at {:.2} us: {x}", t * 1e6); std::process::exit(1) } };
        t += h;
        let v = &o.node_voltages; let c = &o.device_currents;
        let i = c[l1];
        // Slew over 20 ns, what a supply pin at VIN sees.
        win.push_back(v[vin]); if win.len() > (20e-9 / h) as usize { let w = win.pop_front().unwrap(); let s = (v[vin] - w) / 20e-9 * 1e-6; if off.is_some() { up_s = up_s.max(s); dn_s = dn_s.min(s); if s.abs() > 60.0 { over60 += h; } } else { fall = fall.min(s); } }
        bw.push_back(v[src]); if bw.len() > (20e-9 / h) as usize { let w = bw.pop_front().unwrap(); if off.is_some() { let s = (v[src] - w) / 20e-9 * 1e-6; bus.2 = bus.2.min(s); bus.3 = bus.3.max(s); } }
        dlow = dlow.min(v[vin]).min(v[vs]);
        if v[vs] < -1.0 { dneg.0 += h; if dneg.1.is_nan() { dneg.1 = t; } dneg.2 = t; }
        // The same node behind a resistor and a capacitor to ground, for four time constants.
        for (x, tau) in pins.iter_mut().zip(RC) { if x.0.is_nan() { x.0 = v[vs]; } let d = (v[vs] - x.0) / tau; x.0 += d * h; x.1 = x.1.min(x.0); x.2 = x.2.max(d.abs() * 1e-6); }
        if off.is_some() { bus.0 = bus.0.min(v[src]); if v[src] < -1.0 { bus.1 += h; } }
        if off.is_none() && i >= io { off = Some(t); e.set_value(up, 0.0); e.set_value(dn, 1.0); e.mark_discontinuity(); }
        if off.is_some() || close {
            pk = pk.max(v[vin]); pkh = pkh.max(v[plug]); i_max = i_max.max(i);
            if let Some(z) = z { iz = iz.max(-c[z]); } id1 = id1.max(-c[d1]);
            let mut now = [(0.0, 0.0); 3];
            for j in 0..nq {
                let (vds, i) = (v[q[j][1]] - v[src], c[ids[j].0]); let av = -c[ids[j].1];
                let w = (vds * (i + av)).max(0.0);
                en[j] += w * h; now[j] = (en[j], vds);
                f[j][0] = f[j][0].max(i + av); f[j][1] = f[j][1].max(vds);
                if vds > 5.0 { f[j][2] += w * h; f[j][3] += av.max(0.0) * vds * h; }
                let mut r = 0.0; for (x, (rr, tau)) in fo[j].iter_mut().zip(ZTH) { *x += h * (w * rr - *x) / tau; r += *x; }
                f[j][4] = f[j][4].max(r); rise[j] = r;
                vgs = vgs.max((v[q[j][0]] - v[src]).abs());
            }
            log.push((t, now));
        }
        if n("heat", 1.0) > 0.0 { for j in 0..nq { e.set_value(heat[j], 6e-3 * rise[j]); } }
        let id = -c[d79]; { let (w1, w2) = (-c[d1] * v[vin], id * v[vin]); dw = (dw.0.max(w1), dw.1.max(w2), dw.2 + w1.max(0.0) * h, dw.3 + w2.max(0.0) * h); }
        if v[plug] > 60.0 { above.0 += h; } if v[vin] > 60.0 { above.1 += h; } if v[vin] > 80.0 { over80 += h; }
        if every > 0.0 && t >= nx { nx = t + every; println!("   {:7.3} us  I {i:5.0}  VIN {:5.1}  G-S {:5.2}  Q2 {:4.0} Q3 {:4.0}  clamp {:.2} D1 {:.1} plug {:.1}", t * 1e6, v[vin], v[g] - v[src], c[ids[0].0], c[ids[1].0], z.map_or(0.0, |z| -c[z]), -c[d1], v[plug]); }
        if off.is_some() && end.is_none() && i < 5.0 { end = Some(t); }
        if end.is_some_and(|x| t > x + n("tail", 5.0) * 1e-6) { break }
        last = Some(i);
    }
    let _ = (last, lbus, fw, lc, dh);
    println!("pins behind an RC: {}", pins.iter().zip(RC).map(|(x, t)| format!("{:.1} us: {:.2} V, {:.0} V/us", t * 1e6, x.1, x.2)).collect::<Vec<_>>().join("; "));
    println!("sense side below -1 V for {:.2} us, from {:.2} to {:.2} us", dneg.0 * 1e6, dneg.1 * 1e6, dneg.2 * 1e6);
    println!("drain side: lowest {dlow:.2} V; bus: lowest {:.1} V, below -1 V for {:.2} us, slew {:.0} to {:.0} V/us over 20 ns", bus.0, bus.1 * 1e6, bus.2, bus.3);
    let Some(x) = off else { println!("FAIL: the current never reached {io:.0} A (it got to {:.0})", last.unwrap_or(0.0)); std::process::exit(1) };
    // Share of the SOA line for a rectangular pulse of the same peak power and energy, scaled to the start temperature.
    let mut out = String::new();
    for (j, y) in f.iter().take(nq).enumerate() { let p = y[0] * y[1]; let tp = y[2] / p.max(1.0); let s = y[0] / soa(tp, y[1]) / ((175.0 - tj) / 150.0); out += &format!(" | Q{}: {:.0} A, {:.0} mJ, avalanche {:.0} mJ, +{:.0} C, SOA {s:.2} ({:.1} us)", j + 2, y[0], y[2] * 1e3, y[3] * 1e3, y[4], tp * 1e6); }
    // The same share over every window of the pulse, from 0.1 us (held against the 1 us line): mean power at the window's mean voltage.
    let m = log.len(); let stride = (m / 500).max(1); let mut run = [(0.0f64, 0.0, 0.0, 0.0); 3];
    for j in 0..nq { for a in (0..m).step_by(stride) { let mut vs = 0.0; let mut c = 0.0; for b in (a..m).step_by(stride) { vs += log[b].1[j].1.max(0.0); c += 1.0; let w = log[b].0 - log[a].0; if w < 0.1e-6 { continue } let q = (log[b].1[j].0 - log[a].1[j].0) / w; let v = (vs / c as f64).max(5.0); if q < 1.0 { continue } let s = q / v / soa(w, v) / ((175.0 - tj) / 150.0); if s > run[j].0 { run[j] = (s, w, v, q / v); } } } }
    println!("running share: {}", run.iter().take(nq).enumerate().map(|(j, x)| format!("Q{} {:.2} ({:.0} A at {:.0} V for {:.1} us)", ["2", "3", "59"][j], x.0, x.3, x.2, x.1 * 1e6)).collect::<Vec<_>>().join(", "));
    println!("VIN peak {pk:.1} V, plug {pkh:.1} V; current at command {io:.0} A, highest {i_max:.0} A, gone in {}; slew up {up_s:.0}, down {dn_s:.0} V/us, over 60 for {:.2} us (at the short itself {fall:.0}); clamp {iz:.2} A, D1 {id1:.0} A, gate {vgs:.1} V{out} | D1 {:.1} kW {:.0} mJ, D79 {:.1} kW {:.0} mJ | above 60 V: plug {:.1} us, VIN {:.1} us; above 80 V: VIN {:.2} us", end.map_or("NEVER".into(), |e| format!("{:.2} us", (e - x) * 1e6)), over60 * 1e6, dw.0 / 1e3, dw.2 * 1e3, dw.1 / 1e3, dw.3 * 1e3, above.0 * 1e6, above.1 * 1e6, over80 * 1e6);
}

fn main() {
    let a: A = std::env::args().skip(1).map(|x| { let (k, v) = x.split_once('=').expect("key=value"); (k.into(), v.into()) }).collect();
    let n = |k: &str, d: f64| a.get(k).map_or(d, |v| v.parse().unwrap());
    if a.contains_key("gate") { gate(&n) } else if a.contains_key("fall") { fall(&n) } else if a.contains_key("three") { brake3(&n) } else if a.contains_key("limb") { chain(&n, false) } else if a.contains_key("bus") { chain(&n, true) } else if a.contains_key("port") { port(&n) } else { brake(&n) }
}
