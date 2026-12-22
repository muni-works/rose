//! Does a short closing of Q44 show a shorted Q1? By hand, for every corner: Q44 is told to close for a few ms, V12 is read, before U32 lets the 12 V converter run.
//! Run: rustc -O -o /tmp/q1_probe tools/q1_probe_model.rs && /tmp/q1_probe
//! From TI's sheets [D]: LM5069 gate current 10 to 22 uA, UVLO 2.45 to 2.55 V, 55 us to GATE high; CSD19532Q5B threshold 2.2 to 3.2 V, 1 uA at 80 V. Everything else is from nogn.loon, tolerances are my estimate. Nothing measured.
// Up to six threads, about a minute.
#[path = "latch_rules.rs"] #[allow(dead_code)] mod latch_rules;
use latch_rules::*;

struct Part { v48: f64, ig: f64, c905: f64, vth: f64, cw: f64, c12: f64, csys: f64, plim: f64, tmr: f64, /** ohm from VWIDE to V12, Q1 or U3 shorted */ short: f64, /** ohm from VWIDE to ground, Q1 and Q2 shorted */ gnd: f64, /** the short to ground conducts only above this */ vb: f64, /** 48 V reads this much high, VWIDE as much low */ err: f64, /** go on after "good" until the 20 ms are over: 12 V never comes */ on: bool, /** Q76 is open: the converter starts as soon as U32 lets it */ q76: bool, /** A into V12 with everything good */ leak: f64, uv: f64 }
/// What came of one probe: result, highest V12 and VWIDE, energy in Q44 (J), smallest voltage left across Q44, times U32's timer opened it, rounds of closing, ms
struct Seen { good: bool, at: Q1At, /** least VWIDE after a clean closing, energy and highest power in a short to ground */ left: f64, spot: f64, watt: f64, v12: f64, wide: f64, j: f64, vds: f64, timer: u32, pulses: u32, ms: u32, least: f64, /** it got as far as the full closing */ full: bool }
fn probe(p: &Part, wide0: f64, v12_0: f64, step: f64) -> Seen {
    let (mut vw, mut v12, mut g, mut uv, mut adc, mut tm, mut off, mut late) = (wide0, v12_0, 0.0f64, 0.0f64, v12_0, 0.0f64, false, 0.0f64);
    let mut q = Q1Probe::new(); q.due(); let mut close = false; let mut s = Seen { good: false, at: Q1At::Due, left: 99.0, spot: 0.0, watt: 0.0, v12: 0.0, wide: 0.0, j: 0.0, vds: 99.0, timer: 0, pulses: 0, ms: 0, least: 99.0, full: false }; let (mut j, mut top, mut pw, mut wadc) = (0.0f64, 0.0f64, 0.0f64, 0.0f64); let mut free = 0.0f64;
    let mut noise = 1u32; let slope = p.ig / (p.c905 + 0.05e-9);
    for ms in 0..20_000u32 {
        let dt = if close || g > 0.0 { step } else { 50e-6 }; // Q44 open: only slow things happen
        for _ in 0..(1e-3 / dt + 0.5) as u32 {
            // SW_UV: 71.4k over 6.98k and C902. U32 opens in 11 us and forgets its fault when it is low
            let to = p.v48 * 6.98 / 78.38; uv = if close { uv + (to - uv) * dt / (6.36e3 * p.uv) } else { 0.0 }; if uv < 2.55 { late = 0.0; off = false; tm = 0.0 } else { late += dt }
            let on = late > 55e-6 && !off; g = if on { (g + slope * dt).min(p.v48 + 12.0) } else { (g - 2e-3 / 15e-9 * dt).max(0.0) };
            // Q44 as a follower, held by U32's power and current limits
            let vds = (p.v48 - vw).max(0.0); let over = (g - vw - p.vth).max(0.0); let gm = f64::min(20.0, 0.5 * p.cw / dt); /* never past its goal in one step */ let want = (gm * over).min(vds * 0.5 * p.cw / dt); /* fully on: VWIDE never over 48 V */ let lim = (p.plim / vds.max(1.0)).min(2.2); let i = want.min(lim); let limited = want >= 0.95 * lim; if limited { g = g.min(vw + p.vth + lim / gm) } // the limiter holds the gate
            tm = if limited { tm + dt } else { (tm - dt * 0.03).max(0.0) }; if tm > p.tmr && !off { off = true; s.timer += 1 }
            let c = p.c12 + if v12 > 0.5 { p.csys } else { 0.0 };
            // the short is stiff against dt: share the charge exactly
            let (a, b) = (p.cw, c); let end = (a * vw + b * v12) / (a + b); let k = (-dt / p.short * (1.0 / a + 1.0 / b)).exp(); vw = end + (vw - end) * k; v12 = end + (v12 - end) * k;
            vw += (i - vw / 102.0e3) * dt / p.cw; let kg = (-dt / p.gnd / a).exp(); let nw = if vw > p.vb { p.vb + (vw - p.vb) * kg } else { vw }; let e = 0.5 * a * (vw * vw - nw * nw); s.spot += e; pw += (e / dt - pw) * (dt / 20e-6).min(1.0); s.watt = s.watt.max(pw); vw = nw; wadc += (vw - wadc) * dt / 48e-6; v12 += (p.leak - v12 / 2000.0) * dt / c; if p.q76 { free = if close && p.v48 - vw < 2.5 { free + dt } else { 0.0 }; if free > 1e-3 { v12 = (v12 + 12.3 / 3.0e-3 * dt).min(12.3) } } adc += (v12 - adc) * dt / 1.67e-3; j += i * vds * dt; }
        if close && !q.done() { s.vds = s.vds.min(p.v48 - vw) } s.v12 = s.v12.max(v12); s.wide = s.wide.max(vw); top = top.max(adc);
        noise = noise.wrapping_mul(1_103_515_245).wrapping_add(12_345); let n = ((noise >> 16) % 61) as f64 / 1000.0 - 0.03;
        let was = close; close = q.ms(true, ((adc + n).max(0.0) * 1000.0) as u32, (p.v48 * (1.0 + p.err) * 1000.0) as u32, ((wadc * (1.0 - p.err) - 0.05).max(0.0) * 1000.0) as u32) && (p.on || !q.done()); if q.done() { s.full = true; s.left = s.left.min(wadc) } if close && !was { s.pulses += 1; if s.pulses > 1 { s.j = s.j.max(j) } j = 0.0; } if was && !close || ms == 0 { top = 0.0 } if q.at == Q1At::Empty && top > 0.0 { s.least = s.least.min(top); }
        if (q.done() && !p.on) || matches!(q.at, Q1At::Shorted | Q1At::Fed | Q1At::NoRail) { s.good = q.done(); s.at = q.at; s.j = s.j.max(j); s.ms = ms; return s } }
    s.ms = 20_000; s }

fn main() {
    let mut fails = 0; let mut ok = |n: &str, p: bool| { println!("{} {n}", if p { "ok  " } else { "FAIL" }); if !p { fails += 1 } };
    let mut parts = vec![]; for v48 in [32.0, 40.0, 48.0, 61.0] { for ig in [10e-6, 16e-6, 22e-6] { for c905 in [8e-9, 11.5e-9] { for vth in [1.8, 3.5] { for (cw, c12, csys) in [(9e-6, 90e-6, 35e-6), (19e-6, 162e-6, 75e-6), (9e-6, 162e-6, 75e-6)] { for (plim, tmr) in [(15.0, 0.31e-3), (28.0, 0.82e-3)] { for uv in [12e-9, 18e-9] { parts.push((v48, ig, c905, vth, cw, c12, csys, plim, tmr, uv)) } } } } } } }
    let at = |x: &(f64, f64, f64, f64, f64, f64, f64, f64, f64, f64), short: f64, leak: f64| Part { v48: x.0, ig: x.1, c905: x.2, vth: x.3, cw: x.4, c12: x.5, csys: x.6, plim: x.7, tmr: x.8, uv: x.9, short, leak, gnd: 1e12, vb: 0.0, err: 0.005, on: false, q76: false };
    println!("{} corners each. Closed for {PULSE} ms at most, V12 has to rise by {RISE_MV} mV", parts.len());
    let (mut good, mut vds, mut wide, mut v12, mut ms, mut left, mut most) = (true, 99.0f64, 0.0f64, 0.0f64, 0, 99.0f64, 0); for x in &parts { for (w, leak, err) in [(0.0, 0.0, 0.005), (0.0, 100e-6, -0.005), (x.0 - 3.0, 100e-6, 0.005)] { let mut c = at(x, 1e9, leak); c.err = err; let s = probe(&c, w, 0.0, 4e-6); good &= s.good && s.pulses <= 16; most = most.max(s.pulses); if w == 0.0 { vds = vds.min(s.vds); wide = wide.max(s.wide) } left = left.min(s.left); v12 = v12.max(s.v12); ms = ms.max(s.ms) } }
    println!("Q1 good: VWIDE up to {wide:.1} V, down to {vds:.1} V across Q44 (Q76 holds the converter off), V12 {:.0} mV, {ms} ms, VWIDE at the end of the watch at least {left:.1} V ({} needed)", v12 * 1000.0, WIDE_MV as f64 / 1000.0); ok(&format!("Q1 good: passes without a repeat, {most} closings at most, the converter never gets free"), good && left > 2.3 && v12 < 0.4);
    println!("ohm, found in, V12 at most, reading at least, Q44's energy per closing at most, U32's timer opened, longest");
    let (parts, at) = (&parts, &at); let one = move |r: f64| { let (mut f, mut v, mut j, mut t, mut ms, mut p, mut l) = (0, 0.0f64, 0.0f64, 0, 0, 0, 99.0f64); for x in parts { let s = probe(&at(x, r, 0.0), 0.0, 0.0, 2e-6); f += !s.good as u32; v = v.max(s.v12); j = j.max(s.j); t += (s.timer > 0) as u32; ms = ms.max(s.ms); p = p.max(s.pulses); l = l.min(s.least) } (r, f, v, j, t, ms, p, l) };
    let mut all: Vec<_> = std::thread::scope(|sc| { let h: Vec<_> = [[0.002, 10.0, 100.0], [0.1, 30.0, 300.0], [1.0, 50.0, 1000.0]].into_iter().map(|g| sc.spawn(move || g.map(|r| one(r)))).collect(); h.into_iter().flat_map(|x| x.join().unwrap()).collect() }); all.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (r, f, v, j, t, ms, p, l) in all {
        println!("{r:>7} {f:>4} of {} {v:>6.2} V {l:>6.2} V {:>7.2} mJ {t:>5} {ms:>6} ms, {p} closings", parts.len(), j * 1000.0);
        if r <= 30.0 { ok(&format!("Q1 or U3 shorted with {r} ohm: always found, V12 under 7 V (trip 13.27)"), f == parts.len() as u32 && v < 7.0 && p <= Q1_MOST as u32) } }
    println!("\nQ1 and Q2 shorted, ohm from VWIDE to ground: refused in, closings, energy in the short per start, highest power there, Q44's energy per closing. If it passes: power at 61 V");
    for r in [0.005, 0.5, 5.0, 15.0, 26.0, 60.0, 200.0, 600.0, 1000.0, 2000.0, 5000.0] { let (mut f, mut p, mut e, mut w, mut j) = (0, 0, 0.0f64, 0.0f64, 0.0f64); for x in parts { let mut c = at(x, 1e9, 0.0); c.gnd = r; let s = probe(&c, 0.0, 0.0, 4e-6); f += (s.at == Q1At::NoRail) as usize; p = p.max(s.pulses); e = e.max(s.spot); w = w.max(s.watt); j = j.max(s.j) }
        println!("{r:>7} {f:>4} of {} {p} {:>7.1} mJ {w:>6.1} W {:>6.1} mJ   {:.1} W", parts.len(), e * 1000.0, j * 1000.0, if f < parts.len() { 61.0 * 61.0 / r } else { 0.0 }); if r <= 600.0 { ok(&format!("{r} ohm to ground: never closed for good"), f == parts.len() && e < 0.5 && j < 0.15) } }
    println!("\nQ1 and Q2 shorted, conducting only above V, then R ohm. Whole start, up to the end of the 20 ms: refused before the full closing in, energy in the short, highest power, Q44's energy per closing");
    let few: Vec<_> = parts.iter().filter(|x| x.0 >= 48.0).step_by(11).collect(); let few = &few; let row = move |vb: f64| { let mut o = (0, 0, 0.0f64, 0.0, 0.0f64, 0.0f64, true); for r in [0.5, 2.0, 5.0, 8.0, 13.0, 20.0, 35.0, 80.0] { for x in few.iter() { if vb >= x.0 { continue } let mut c = at(x, 1e9, 0.0); c.gnd = r; c.vb = vb; c.on = true; let b = probe(&c, 0.0, 0.0, 4e-6); o.0 += !b.full as u32; o.1 += 1; if b.spot > o.2 { o.2 = b.spot; o.3 = r } o.4 = o.4.max(b.watt); o.5 = o.5.max(b.j); o.6 &= b.at == Q1At::NoRail } } (vb, o) };
    let vbs = [10.0, 18.0, 22.0, 26.0, 30.0, 34.0, 38.0, 42.0, 45.0, 48.0, 51.0, 54.0, 57.0, 59.5, 60.5]; let mut rows: Vec<_> = std::thread::scope(|sc| { let h: Vec<_> = (0..6).map(|k| sc.spawn(move || vbs.iter().skip(k).step_by(6).map(|&v| row(v)).collect::<Vec<_>>())).collect(); h.into_iter().flat_map(|h| h.join().unwrap()).collect() }); rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    { let (mut all, mut v, mut j) = (true, 0.0f64, 0.0f64); for x in parts.iter().step_by(5) { let mut c = at(x, 1e9, 0.0); c.q76 = true; let s = probe(&c, 0.0, 0.0, 4e-6); all &= s.at == Q1At::Shorted; v = v.max(s.v12); j = j.max(s.j) } ok(&format!("Q76 open, everything else good: found, stays off, V12 {v:.1} V at most, {:.0} mJ in Q44", j * 1000.0), all && v < 12.4); }
    let mut never = true; for (vb, o) in rows { never &= o.6; println!("{vb:>5} V {:>4} of {} {:>7.2} J at {} ohm {:>6.0} W {:>6.0} mJ", o.0, o.1, o.2, o.3, o.4, o.5 * 1000.0) } ok("such a short always ends as a failed start", never);
    let top = |step: f64| [0.1, 1.0, 30.0].iter().flat_map(|&r| parts.iter().step_by(7).map(move |x| probe(&at(x, r, 0.0), 0.0, 0.0, step).v12)).fold(0.0f64, f64::max); let (a, b) = (top(2e-6), top(0.5e-6)); ok(&format!("a time step four times finer: highest V12 {b:.2} instead of {a:.2} V"), (a - b).abs() < 0.3);
    println!("\n{fails} failed"); if fails > 0 { std::process::exit(1) }
}
