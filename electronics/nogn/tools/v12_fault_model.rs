//! 48 V on V12: Q1 shorted, or U3 shorted from VIN to SW, with U3's other functions dead (Q2 off). Does D39 hold, and does U32 open by itself and stay open?
//! No help from U36 or any firmware is counted. Values from nogn.loon, limits from TI SNVS452G (LM5069) and ST DS8598 (SMC30J16A).
//! Run: rustc -O -o /tmp/v12_fault tools/v12_fault_model.rs && /tmp/v12_fault peak & /tmp/v12_fault switch
use std::thread;
#[derive(Clone, Copy, Debug)]
struct K { rf: f64, watts: f64, drop: bool, cw: f64, cv: f64, l1: f64, isat: f64, knee: i32, vbr: f64, rd: f64, ilim: f64, icb: f64, plim: f64, tmr: f64, dz: f64, vbe: f64, slow: bool, vin: f64 }
#[derive(Clone, Copy, Debug, Default)]
struct O { down: f64, q44: f64, e44: f64, v: f64, i39: f64, e39: f64, i1: f64, open: f64, latched: bool, p39: f64, tail: f64, ov_latch: bool }
#[derive(PartialEq, Clone, Copy)] enum M { On, Limit, Latched }

fn run(k: &K, t_end: f64, h: f64) -> O {
     let (mut ll, mut v48, mut vw, mut i1, mut v) = (0.5, k.vin, k.vin, 0.0f64, 12.3f64);
    let mut vb = 0.0; // Q60's base
    let (mut m, mut t_over, mut t_lim, mut t_ov, mut tm, mut loaded) = (M::On, 0.0, 0.0, 0.0, 0.0, true);
    let mut o = O::default(); let (mut late, mut n) = (0.0, 0u64);
    let steps = (t_end / h) as u64;
    for s in 0..steps { let t = s as f64 * h;
        // source, 2 m of cable, L11 with R912 across it
        ll += (k.vin - v48 - 0.12 * ll) / 17e-6 * h; let feed = ll + (k.vin - v48) / 4.7;
        let g27 = if v48 > 60.0 { 20.0 } else { 0.0 };
        let mut iq; // Q44
        match m {
            M::On => { let g = 1.0 / 0.028; v48 = (v48 * 1e-7 / h + feed + g * vw + g27 * 60.0) / (1e-7 / h + g + g27); iq = (v48 - vw) * g }
            _ => { iq = match m { M::Limit => k.ilim.min(k.plim / (v48 - vw).max(1.0)).max(0.0), _ => 0.0 };
                if v48 <= vw { iq = 0.0 } v48 = (v48 * 1e-7 / h + feed - iq + g27 * 60.0) / (1e-7 / h + g27); }
        }
        let p = iq.max(0.0) * (v48 - vw).max(0.0); o.e44 += p * h; if t > t_end * 0.5 { o.q44 += p }
        vw += (iq - i1) / k.cw * h; if vw < -0.5 { vw = -0.5 }
        let l = k.l1 * (0.2 + 0.8 / (1.0 + (i1.abs() / k.isat).powi(k.knee)));
        let sw = vw - k.rf * i1; i1 = if sw < -0.8 { i1 + (-0.8 - v - 0.011 * i1) / l * h } else { (i1 * l / h + vw - v) / (l / h + k.rf + 0.011) };
        if k.drop && v > 13.5 { loaded = false }
        let il = if loaded && v > 4.0 { k.watts / v } else { 0.02 };
        let g = if v > k.vbr { 1.0 / k.rd } else { 0.0 };
        v = ((v * k.cv / h + i1 - il + g * k.vbr) / (k.cv / h + g)).max(0.0);
        let i39 = ((v - k.vbr) * g).max(0.0); o.e39 += i39 * v * h; if v > o.v { o.v = v } if v > 15.0 { o.down = t } o.i39 = o.i39.max(i39); o.i1 = o.i1.max(i1);
        // D40, D41 and R977 charge C934 against R978 until Q60 conducts. From there the two transistors hold each other
        vb += (((v - k.dz - 0.5 - vb) / 4.7e3).max(0.0) - vb / 10e3) / 10e-9 * h; if t_ov > 0.0 || vb > k.vbe { t_ov += h }
        // U32
        let slack = if k.slow { 1.0 } else { 0.4 };
        match m {
            M::On => { t_over = if iq > k.icb { t_over + h } else { 0.0 }; t_lim = if iq > k.ilim { t_lim + h } else { 0.0 };
                if t_over > 1.2e-6 * slack + 1e-6 || t_lim > 45e-6 * (1.0 + slack) { m = M::Limit; } }
            M::Limit => { let at = iq >= 0.98 * k.ilim.min(k.plim / (v48 - vw).max(1.0)) && iq > 0.0;
                if v48 - vw < 0.3 { m = M::On; t_over = 0.0; t_lim = 0.0 }
                tm = if at { tm + h } else { (tm - h / 30.0).max(0.0) }; if tm > k.tmr { m = M::Latched; o.latched = true; if o.open == 0.0 { o.open = t } } }
            M::Latched => {}
        }
        // 11 us delay, then 2 mA empties the gate: up to 60 us
        if t_ov > 11e-6 + 60e-6 * slack && m != M::Latched { m = M::Latched; o.ov_latch = true; if o.open == 0.0 { o.open = t } }
        if t > t_end * 0.5 { late += i39 * v; n += 1; o.tail = o.tail.max(v) }
    }
    o.p39 = late / n.max(1) as f64; o.q44 /= n.max(1) as f64; o
}

fn main() {
    // "low": two SMC30J13A side by side and a trip point set by a 1 % reference, 13.7 to 14.3 V, instead of D39 and D40
    let low = std::env::args().any(|a| a == "low");
    let mut ks = vec![];
    for rf in [0.005, 0.05, 0.2, 0.5, 1.0, 3.0, 10.0, 30.0, 100.0, 300.0] { for (watts, drop) in [(0.2, false), (3.0, false), (7.0, false), (15.0, false), (76.0, false), (76.0, true)] { for cw in [6e-6, 10e-6, 17.6e-6] { for cv in [50e-6, 90e-6, 190e-6] {
        for (l1, isat) in [(8e-6, 5.5), (10e-6, 7.0), (12e-6, 9.0)] { for knee in [2, 6] { for (vbr, rd) in if low { [(14.3, 0.018), (17.0, 0.022)] } else { [(17.6, 0.05), (21.0, 0.065)] } { for u in 0..4u32 {
            let (ilim, icb, plim, tmr) = if u & 1 == 0 { (2.2, 3.6, 14.0, 0.31e-3) } else { (2.8, 5.9, 30.0, 0.82e-3) }; let (dz, vbe) = match (low, u & 2 == 0) { (false, true) => (11.8, 0.45), (false, false) => (14.1, 0.75), (true, true) => (12.6, 0.45), (true, false) => (12.75, 0.75) };
            ks.push(K { rf, watts, drop, cw, cv, l1, isat, knee, vbr, rd, ilim, icb, plim, tmr, dz, vbe, slow: u & 1 == 1, vin: 53.0 });
        } } } } } } } }
    let go = |ks: &[K], t: f64, h: f64| -> Vec<(K, O)> { let n = 6; thread::scope(|s| { let hs: Vec<_> = (0..n).map(|j| s.spawn(move || ks.iter().skip(j).step_by(n).map(|k| (*k, run(k, t, h))).collect::<Vec<_>>())).collect(); hs.into_iter().flat_map(|h| h.join().unwrap()).collect() }) };
    let part = std::env::args().nth(1).unwrap_or_default();
    if part != "switch" { // every combination for 0.15 ms catches the peak; the switch's behaviour needs longer, on fewer
    let ks: Vec<K> = ks.iter().filter(|k| k.watts != 3.0 && k.watts != 7.0).cloned().collect(); let a = go(&ks, 0.15e-3, 2e-8);
    println!("{} cases, 53 V in, first 0.15 ms\n{:>9} {:>10} {:>10} {:>10} {:>8}", ks.len(), "fault ohm", "V12 worst", "D39 A", "D39 mJ", "L1 A");
    for rf in [0.005, 0.05, 0.2, 0.5, 1.0, 3.0, 10.0, 30.0, 100.0, 300.0] { let f = |g: fn(&O) -> f64| a.iter().filter(|x| x.0.rf == rf).map(|x| g(&x.1)).fold(0.0, f64::max);
        println!("{:>9} {:>10.1} {:>10.0} {:>10.1} {:>8.0}", rf, f(|o| o.v), f(|o| o.i39), f(|o| o.e39) * 1e3, f(|o| o.i1)); }
    for (n, w, d) in [("lightest load, 0.2 W", 0.2, false), ("76 W, U24 opens at 13.5 V", 76.0, true), ("76 W, stays on", 76.0, false)] { let b = a.iter().filter(|x| x.0.watts == w && x.0.drop == d).max_by(|p, q| p.1.v.total_cmp(&q.1.v)).unwrap(); println!("{n}: worst V12 {:.1} V at {:?}", b.1.v, b.0) }
    }
    if part == "peak" { return }
    let few: Vec<K> = ks.iter().filter(|k| k.cw == 10e-6 && k.cv == 90e-6 && k.l1 == 10e-6 && k.knee == 2).cloned().collect();
    let b = go(&few, 6e-3, 1e-7);
    println!("\n{} cases for 6 ms, U36 not counted\n{:>9} {:>6} | {:>14} {:>9} {:>9} {:>9} {:>12} {:>11} {:>19} {:>8} {:>11}", few.len(), "fault ohm", "load", "first open ms", "latched", "by D40", "never", "V12 after 3", "D39 mean W", "over 15 V until ms", "Q44 mJ", "Q44 mean W");
    for rf in [0.005, 0.2, 1.0, 3.0, 10.0, 30.0, 100.0, 300.0] { for w in [0.2, 3.0, 7.0, 15.0, 76.0] { let x: Vec<_> = b.iter().filter(|x| x.0.rf == rf && x.0.watts == w).collect(); let mx = |g: &dyn Fn(&O) -> f64| x.iter().map(|x| g(&x.1)).fold(0.0, f64::max);
        println!("{:>9} {:>6} | {:>14.2} {:>9} {:>9} {:>9} {:>12.1} {:>11.2} {:>19.1} {:>8.0} {:>11.1}", rf, w, mx(&|o| o.open) * 1e3, format!("{}/{}", x.iter().filter(|x| x.1.latched || x.1.ov_latch).count(), x.len()), x.iter().filter(|x| x.1.ov_latch).count(), x.iter().filter(|x| x.1.open == 0.0).count(), mx(&|o| o.tail), mx(&|o| o.p39), mx(&|o| o.down) * 1e3, mx(&|o| o.e44) * 1e3, mx(&|o| o.q44)); } }
}
