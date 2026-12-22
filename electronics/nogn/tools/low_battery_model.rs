//! When does the head start its clean shutdown on the pack alone? The rule from SAFETY_LATCH.md against warm, cold, aged and wrongly measured packs.
//! Run: rustc -O -o /tmp/low_battery_model tools/low_battery_model.rs && /tmp/low_battery_model
//! Cell resistance: hart, 2026-12-22 (new: read off Molicel's curves; aged: x1.5, a guess). Rest-voltage curve: a typical NCA cell, a guess.

const CUT: f64 = 2.985; // V, any cell, for 1 s (hart's pack)
const STEP_W: f64 = 47.0; // worst case for the mini (skul, through hart)
const I_STEP: f64 = STEP_W / (3.0 * CUT); // 5.25 A
const I_TOP: f64 = 7.8; // A, highest possible with the 20 W mode not read back, or already above I_STEP (hart, 2026-12-22)
const TOP_W: f64 = 70.0; // the load behind it
const FRAMES: u32 = 3; // low frames in a row, one every 0.1 s, before the shutdown starts
const RESERVE: f64 = 0.10; // V per cell on top of the cut after a step
const CAP_AH: f64 = 2.7;
const STOP_S: f64 = 80.0; // sit, shut down, spare
const MIN_UPDATES: u32 = 8; // four load steps, two readings each (coordinator); and only from a frame that starts with 0xA7; 0xA6 counts as 0 measurements
const R_WARM: f64 = 0.045;
const R_FALLBACK: f64 = (3.6 - CUT - RESERVE) / I_STEP; // gives 3.6 V per cell at rest
const DT: f64 = 0.1;

fn lerp(t: &[(f64, f64)], x: f64) -> f64 {
    if x <= t[0].0 { return t[0].1 }
    for w in t.windows(2) { if x <= w[1].0 { return w[0].1 + (w[1].1 - w[0].1) * (x - w[0].0) / (w[1].0 - w[0].0) } }
    t[t.len() - 1].1
}
fn aged(temp: f64) -> f64 { lerp(&[(-20.0, 0.190), (0.0, 0.090), (23.0, R_WARM)], temp) }
/// Rest voltage against charge left. Typical shape, not measured.
fn rest(soc: f64) -> f64 { lerp(&[(0.0, 2.6), (0.02, 2.9), (0.05, 3.1), (0.10, 3.28), (0.20, 3.45), (0.30, 3.55), (0.40, 3.62), (0.60, 3.80), (0.80, 4.0), (1.0, 4.18)], soc) }
fn soc_at(v: f64) -> f64 { let (mut a, mut b) = (0.0, 1.0); for _ in 0..50 { let m = (a + b) / 2.0; if rest(m) < v { a = m } else { b = m } } b }

/// What the pack's frame says. None: missing, stale or failed its check.
#[derive(Clone, Copy)]
struct Frame { v: [f64; 3], i: f64, r: [f64; 3], updates: u32, temp: Option<f64>, mode_ok: bool }

/// Resistance the rule uses for one cell.
fn r_used(f: &Frame, k: usize) -> f64 {
    let cold = match f.temp { Some(t) if t < 5.0 => 1.33 * aged(t), _ => 0.0 };
    match f.temp {
        Some(t) if f.updates >= MIN_UPDATES && (0.010..0.249).contains(&f.r[k]) => f.r[k].max(aged(t)).max(cold),
        _ => R_FALLBACK.max(cold),
    }
}
/// Limit for one cell at rest.
fn limit(f: &Frame, k: usize) -> f64 { CUT + RESERVE + I_STEP * r_used(f, k) }
/// Highest current the head can still reach without asking, peaks included.
fn top(f: &Frame) -> f64 { if f.mode_ok && f.i <= I_STEP { I_STEP } else { I_TOP } }
/// Low if any cell, corrected for current, is at its limit. A step up to `top` must still fit.
fn stop(f: &Frame) -> bool { (0..3).any(|k| f.v[k] < CUT + RESERVE + (top(f) - f.i).max(0.0) * r_used(f, k)) }

struct Pack { soc: f64, r: [f64; 3], temp: f64 }
impl Pack {
    fn amps(&self, w: f64) -> f64 { let mut i = w / 10.0; for _ in 0..30 { let v: f64 = self.r.iter().map(|r| rest(self.soc) - i * r).sum(); i = w / v.max(5.0) } i }
}
struct Out { tripped: bool, rest_at_stop: f64, soc: f64, min_v: f64 }
/// Discharge at `w` until the rule fires, then a worst-case step, 80 s at `stop_w`, and a second step at the end.
fn run(p: Pack, w: f64, stop_w: f64, shown: impl Fn(&Pack) -> (Option<[f64; 3]>, u32, Option<f64>)) -> Out { run_mode(p, w, stop_w, STEP_W, true, shown) }
fn run_mode(mut p: Pack, w: f64, stop_w: f64, step_w: f64, mode_ok: bool, shown: impl Fn(&Pack) -> (Option<[f64; 3]>, u32, Option<f64>)) -> Out {
    let (mut t_stop, mut low, mut min_v, mut at, mut frames) = (-1.0, 0.0, 9.9f64, (0.0, 0.0), 0);
    loop {
        let load = if t_stop < 0.0 { w } else if t_stop < 2.0 || t_stop > STOP_S - 2.0 { step_w } else { stop_w };
        let i = p.amps(load); let v = [0, 1, 2].map(|k| rest(p.soc) - i * p.r[k]);
        let m = v.iter().cloned().fold(9.9, f64::min); min_v = min_v.min(m);
        low = if m < CUT { low + DT } else { 0.0 };
        if low >= 1.0 { return Out { tripped: true, rest_at_stop: at.0, soc: at.1, min_v } }
        if t_stop < 0.0 {
            let (r, updates, temp) = shown(&p);
            let f = Frame { v, i, r: r.unwrap_or([0.0; 3]), updates: if r.is_some() { updates } else { 0 }, temp, mode_ok };
            frames = if stop(&f) { frames + 1 } else { 0 };
            if frames >= FRAMES { t_stop = 0.0; at = (rest(p.soc), p.soc); }
        } else { t_stop += DT; if t_stop >= STOP_S { return Out { tripped: false, rest_at_stop: at.0, soc: at.1, min_v } } }
        p.soc -= i * DT / 3600.0 / CAP_AH; if p.soc <= 0.0 { return Out { tripped: true, rest_at_stop: at.0, soc: at.1, min_v } }
    }
}

fn main() {
    let mut fails = 0;
    let true_r = |p: &Pack| (Some(p.r), 20, Some(p.temp));
    let full = |r: [f64; 3], temp: f64| Pack { soc: 1.0, r, temp };
    println!("I_STEP {:.2} A, fallback {:.0} mOhm", I_STEP, R_FALLBACK * 1000.0);
    let mut show = |n: &str, o: Out, want_ok: bool| { let good = o.tripped != want_ok; if !good { fails += 1 }
        println!("{} {:<66} stops at {:.2} V per cell, {:>2.0} % left, lowest cell {:.2} V{}", if good { "ok  " } else { "FAIL" }, n, o.rest_at_stop, o.soc * 100.0, o.min_v, if o.tripped { "  PACK CUTS OFF" } else { "" }) };
    for (wn, w) in [("20 W", 20.0), ("30 W", 30.0), ("10 W", 10.0)] {
        show(&format!("{wn}, new, warm"), run(full([0.030; 3], 23.0), w, 30.0, true_r), true);
        show(&format!("{wn}, aged, warm"), run(full([0.045; 3], 23.0), w, 30.0, true_r), true);
        show(&format!("{wn}, aged, warm, one weak cell 90 mOhm"), run(full([0.045, 0.045, 0.090], 23.0), w, 30.0, true_r), true);
        show(&format!("{wn}, aged, 0 C, 90 mOhm"), run(full([0.090; 3], 0.0), w, 30.0, true_r), true);
        show(&format!("{wn}, aged, 0 C, first minutes, 120 mOhm"), run(full([0.120; 3], 0.0), w, 30.0, true_r), true);
        show(&format!("{wn}, aged, -10 C, 187 mOhm"), run(full([0.187; 3], -10.0), w, 30.0, true_r), true);
    }
    let s = 20.0;
    show("no frame values, aged, warm", run(full([0.045; 3], 23.0), s, 30.0, |_| (None, 0, None)), true);
    show("no frame values, aged, 0 C, 90 mOhm", run(full([0.090; 3], 0.0), s, 30.0, |_| (None, 0, None)), true);
    show("not measured yet, 0 C, 120 mOhm", run(full([0.120; 3], 0.0), s, 30.0, |p| (Some([0.015; 3]), 0, Some(p.temp))), true);
    show("temperature missing, 0 C, 90 mOhm", run(full([0.090; 3], 0.0), s, 30.0, |p| (Some(p.r), 20, None)), true);
    show("resistance reads 15 mOhm, really 45, warm", run(full([0.045; 3], 23.0), s, 30.0, |p| (Some([0.015; 3]), 20, Some(p.temp))), true);
    show("resistance reads 15 mOhm, really 120, 0 C", run(full([0.120; 3], 0.0), s, 30.0, |p| (Some([0.015; 3]), 20, Some(p.temp))), true);
    show("resistance reads double", run(full([0.045; 3], 23.0), s, 30.0, |p| (Some([0.090; 3]), 20, Some(p.temp))), true);
    show("resistance reads 250 (hart's upper clamp), refused", run(full([0.045; 3], 23.0), s, 30.0, |p| (Some([0.250; 3]), 20, Some(p.temp))), true);
    show("old firmware (0xA6), weak pack 90 mOhm reads 34, warm", run(full([0.090; 3], 23.0), s, 30.0, |p| (Some([0.034; 3]), 0, Some(p.temp))), true);
    show("new firmware, 8 measurements, weak pack 90 mOhm, warm", run(full([0.090; 3], 23.0), s, 30.0, |p| (Some(p.r), 8, Some(p.temp))), true);
    show("new firmware, reads 10 % low, weak pack 90 mOhm, warm", run(full([0.090; 3], 23.0), s, 30.0, |_| (Some([0.081; 3]), 8, Some(23.0))), true);
    show("new firmware, only 7 measurements, reads 15, weak pack 90 mOhm", run(full([0.090; 3], 23.0), s, 30.0, |p| (Some([0.015; 3]), 7, Some(p.temp))), true);
    println!("mode not read back, steps to 70 W, shutdown at 58 W:");
    for (wn, w) in [("20 W", 20.0), ("36 W", 36.0), ("58 W", 58.0)] {
        for (pn, r, temp) in [("aged, warm", 0.045, 23.0), ("aged, 10 C", 0.071, 10.0), ("aged, 0 C, first minutes", 0.120, 0.0), ("aged, -10 C", 0.187, -10.0), ("aged, -20 C", 0.253, -20.0)] {
            show(&format!("{wn}, {pn}, {:.0} mOhm", r * 1000.0), run_mode(full([r; 3], temp), w, 58.0, TOP_W, false, true_r), temp > -5.0); // colder: a full aged pack can't carry 70 W, no level helps, only the lowest mode from boot
        }
    }
    println!("known limits, expected to fail:");
    show("weak pack 90 mOhm, warm, reads 15 with a high count", run(full([0.090; 3], 23.0), s, 30.0, |p| (Some([0.015; 3]), 20, Some(p.temp))), false);
    show("temperature reads 23 C, really 0 C, resistance reads 15, really 120", run(full([0.120; 3], 0.0), s, 30.0, |_| (Some([0.015; 3]), 20, Some(23.0))), false);
    println!("limit at rest, lowest cell: warm aged {:.2}, 0 C {:.2}, -10 C {:.2}, unknown 3.60 V; 3.30 V is {:.0} % left, 3.60 V {:.0} %",
        CUT + RESERVE + I_STEP * R_WARM, limit(&Frame { v: [0.0; 3], i: 0.0, r: [0.09; 3], updates: 9, temp: Some(0.0), mode_ok: true }, 0),
        limit(&Frame { v: [0.0; 3], i: 0.0, r: [0.14; 3], updates: 9, temp: Some(-10.0), mode_ok: true }, 0), soc_at(3.30) * 100.0, soc_at(3.6) * 100.0);
    println!("\n{fails} unexpected"); std::process::exit((fails > 0) as i32);
}
