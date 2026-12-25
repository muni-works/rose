//! Fan timer: pulse-rate detector (C896, D26, R897, C900, U31) in front of the 43 s counter U29. Does it keep a running fan and catch a blocked, twitching one?
//! Run: rustc -O -o /tmp/fan_timer_model tools/fan_timer_model.rs && /tmp/fan_timer_model
//! Ideal parts with tolerance corners, nothing measured. A fan gives 2 pulses per turn.

const DT: f64 = 2.5e-4;
#[derive(Clone, Copy)]
struct Parts { c1: f64, r: f64, cs: f64, vth: f64, vd: f64, t: f64 }
const NOM: Parts = Parts { c1: 15e-9, r: 1.0e6, cs: 1.5e-6, vth: 1.25, vd: 0.55, t: 43.4 };
fn corners() -> Vec<Parts> {
    let mut v = vec![NOM];
    for m in 0..64u32 { let s = |k: u32, tol: f64| if m >> k & 1 == 1 { 1.0 + tol } else { 1.0 - tol };
        v.push(Parts { c1: 15e-9 * s(0, 0.06), r: 1e6 * s(1, 0.015), cs: 1.5e-6 * s(2, 0.25), vth: 1.25 * s(3, 0.02), vd: 0.55 * s(4, 0.27), t: if m >> 5 & 1 == 1 { 50.8 } else { 40.3 } }) }
    v
}
/// Runs `pulse(t)` (true at the instants a pulse ends) and returns the time at which the counter reports "stopped", if ever.
fn run(p: Parts, secs: f64, start_v: f64, mut pulse: impl FnMut(f64) -> bool) -> Option<f64> {
    let (mut v, mut count) = (start_v, 0.0);
    for k in 0..(secs / DT) as usize { let t = k as f64 * DT;
        if pulse(t) { let q = p.c1 * (5.0 - 2.0 * p.vd - v).max(0.0); v += q / (p.cs + p.c1) }
        v -= v / (p.r * p.cs) * DT;
        if v > p.vth { count = 0.0 } else { count += DT; if count >= p.t { return Some(t) } } }
    None
}
fn steady(hz: f64) -> impl FnMut(f64) -> bool { let mut n = 0.0; move |t| { if t * hz >= n + 1.0 { n += 1.0; true } else { false } } }
/// `n` pulses at `hz` every `every` s.
fn bursts(n: u32, hz: f64, every: f64) -> impl FnMut(f64) -> bool { let (mut last, mut cyc) = (0u32, 0u64);
    move |t| { let c = (t / every) as u64; if c != cyc { cyc = c; last = 0 } let k = ((t - c as f64 * every) * hz) as u32; if k > last && last < n { last += 1; true } else { false } } }

fn main() {
    let mut fails = 0; let cs = corners();
    let mut ok = |n: &str, p: bool| { println!("{} {}", if p { "ok  " } else { "FAIL" }, n); if !p { fails += 1 } };
    let never = |f: &dyn Fn() -> Box<dyn FnMut(f64) -> bool>| cs.iter().all(|p| run(*p, 120.0, 0.0, f()).is_none());
    let range = |f: &dyn Fn() -> Box<dyn FnMut(f64) -> bool>| { let r: Vec<_> = cs.iter().map(|p| run(*p, 120.0, 0.0, f())).collect(); if r.iter().any(|x| x.is_none()) { None } else { let r: Vec<f64> = r.into_iter().flatten().collect(); Some((r.iter().cloned().fold(1e9, f64::min), r.iter().cloned().fold(0.0, f64::max))) } };
    for hz in [45.0, 60.0, 100.0, 173.0, 250.0] { ok(&format!("running at {hz} Hz ({} rpm): never reported", hz * 30.0), never(&|| Box::new(steady(hz)))) }
    for hz in [5.0, 10.0, 20.0] { ok(&format!("only {hz} Hz ({} rpm): reported as stopped", hz * 30.0), range(&|| Box::new(steady(hz))).is_some()) }
    for (n, every) in [(2, 2.0), (6, 2.0), (12, 2.0), (6, 5.0), (12, 5.0), (12, 10.0), (20, 10.0)] { for hz in [30.0, 100.0, 200.0] {
        ok(&format!("blocked, {n} pulses at {hz} Hz every {every} s: reported"), range(&|| Box::new(bursts(n, hz, every))).is_some_and(|r| r.1 < 54.0)) } }
    ok("power-up: C906 lifts the voltage, U29 is reset for at least 0.5 s", cs.iter().all(|p| p.r * p.cs * (5.0 * 0.55 / p.vth).ln() > 0.5)); // 1u / (1u + 470n), both +-10 %, is over 0.55
    ok("signal stuck: reported between 40 and 51 s", range(&|| Box::new(|_| false)).is_some_and(|r| r.0 >= 40.0 && r.1 <= 51.0));
    let (mut lo, mut hi) = (1e9f64, 0.0f64); for p in &cs { for hz in [45.0, 173.0, 250.0] { let mut s = steady(hz); if let Some(t) = run(*p, 120.0, 0.0, |t| t < 20.0 && s(t)) { lo = lo.min(t - 20.0); hi = hi.max(t - 20.0) } } }
    println!("     fan stops after running: reported {lo:.1} to {hi:.1} s later"); ok("that is 40 to 54 s", lo >= 40.0 && hi <= 54.0);
    // lowest rate that is always seen as running, highest that is never
    let mut f = 30.0; while !cs.iter().all(|p| run(*p, 60.0, 0.0, steady(f)).is_none()) { f += 1.0 } let mut g = f; while !cs.iter().all(|p| run(*p, 60.0, 0.0, steady(g)).is_some()) { g -= 1.0 }
    println!("     counted as stopped up to {g} Hz ({} rpm), as running from {f} Hz ({} rpm)", g * 30.0, f * 30.0);
    // most pulses in one burst that never reset it
    let mut n = 1; while cs.iter().all(|p| run(*p, 60.0, 0.0, bursts(n, 200.0, 10.0)).is_some()) { n += 1 } println!("     one burst every 10 s can hold {} pulses without resetting it", n - 1);
    println!("\n{fails} failed"); std::process::exit((fails > 0) as i32);
}
