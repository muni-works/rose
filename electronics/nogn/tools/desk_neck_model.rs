//! What a power limit on the neck motors' supply guarantees on the desk. By hand figures, nothing measured.
//! rustc -O -o /tmp/desk tools/desk_neck_model.rs && /tmp/desk
//! Winding: 7 W per (Nm)^2 at 125 C and 10 % high, from 2.72 ohm between two wires (RobStride, by gryp, #234) [D/C].
//! Head 0.01 kg m^2 and finger 20 N per mm are hart's guesses (HEAD_LFP.md 6b) [E]. Capacitors 300 uF per motor assumed [E].
//! Worst program: any constant torque up to 5.5 Nm for as long as the energy lasts. The motor uses its capacitors down to 0 V.
const NOM: f64 = 7.0 / 1.1 / 1.393; // 25 C, nominal
const COLD: f64 = NOM * 0.9 * 0.941; // 10 C and 10 % low: most torque per watt
const BEST: f64 = COLD / 1.21; // and 10 % more torque per ampere than listed: assumed [E]
const WARM: f64 = NOM * 1.1 * 1.138; // 60 C and 10 % high: what a real move needs
const J: f64 = 0.01; const FINGER: f64 = 20e3; const TOP: f64 = 5.5;
fn stall(p: f64) -> f64 { (p / BEST).sqrt().min(TOP) }
/// Highest force on a finger at `r`, touched at `w0` rad/s. `e` J in the capacitors, `p` W from the supply, `g` Nm of the head's own weight pushing the same way.
fn peak(p: f64, e: f64, w0: f64, r: f64, g: f64) -> f64 {
    let mut worst: f64 = 0.0;
    for i in 0..=110 {
        let want = stall(p).max(0.05 * i as f64);
        let (mut x, mut w, mut e, dt) = (0.0, w0, e, 1e-5);
        while w > 0.0 {
            let need = BEST * want * want + want * w;
            let t = if e > 0.0 { e -= (need - p).max(0.0) * dt; want } else { let b = w; ((b * b + 4.0 * BEST * p).sqrt() - b) / (2.0 * BEST) };
            w += (t + g - FINGER * x * r) / J * dt; x += w * r * dt; worst = worst.max(FINGER * x);
        }
    }
    worst
}
/// Highest speed after the cut-off has opened the supply, only from the capacitors, nothing in the way. `tau` s: how fast a resistor empties them, 0 = none.
fn after(e0: f64, w0: f64, tau: f64) -> f64 {
    (1..=110).map(|i| { let t = 0.05 * i as f64; let (mut w, mut e, dt) = (w0, e0, 1e-5);
        while e > e0 * 1e-4 { e -= (BEST * t * t + t * w) * dt + if tau > 0.0 { 2.0 * e / tau * dt } else { 0.0 }; w += t / J * dt; } w }).fold(0.0, f64::max)
}
/// Highest speed when a program that has gone wrong pushes from the trip speed on: `late` s until the cut-off acts, then the capacitors are emptied with 0.1 ms (hart: 0.3 ohm on 300 uF). `most` Nm: what gets through to the head (a clutch).
fn late(e0: f64, p: f64, w0: f64, late: f64, j: f64, most: f64, g: f64) -> f64 {
    (1..=550).map(|i| { let t = 0.01 * i as f64; let (mut w, mut e, mut s, dt) = (w0, e0, 0.0, 1e-5);
        while s < late + 5e-3 { let on = s < late; let need = BEST * t * t + t * w; let have = if on { p } else { 0.0 };
            let got = if e > 0.0 { e -= ((need - have).max(0.0) + if on { 0.0 } else { 2.0 * e / 1e-4 }) * dt; t } else { ((w * w + 4.0 * BEST * have).sqrt() - w) / (2.0 * BEST) };
            w += (got.min(most) + g) / j * dt; s += dt; if !on && e <= 0.0 { break; } } w }).fold(0.0, f64::max)
}
fn main() {
    let deg = std::f64::consts::PI / 180.0; let cap = |uf: f64, v: f64| 0.5e-6 * uf * v * v; let w = 40.0 * deg;
    println!("W per (Nm)^2: cold {COLD:.1}, warm {WARM:.1}");
    println!("standing still, at most, cold:"); for p in [1.0, 1.5, 2.0, 3.0, 5.0, 6.0, 15.0, 45.0] { println!("  {p:>4} W  {:.2} Nm", stall(p)); }
    println!("needed at the winding, warm, 40 deg/s, and what that power can do cold and standing still:");
    for (n, t) in [("turn 0.35 Nm", 0.35), ("nod up, 0.32 weight + 0.1", 0.42), ("nod up, half the weight balanced", 0.26), ("nod up with a 0.4 Nm ring", 0.82)] { let p = WARM * t * t + t * w; println!("  {n}: {p:.1} W -> {:.2} Nm; with 0.5 W of uncertainty in the electronics {:.2}", stall(p), stall(p + 0.5)); }
    println!("turn, touched at 40 deg/s. N steady / peak at 100 and 60 mm:");
    for p in [1.5, 3.0] { for (uf, v) in [(0.0, 20.0), (300.0, 20.0), (300.0, 48.0)] { let e = cap(uf, v); println!("  {p} W, {uf} uF {v} V: {:.0}/{:.0}  {:.0}/{:.0}", stall(p) / 0.1, peak(p, e, w, 0.1, 0.0), stall(p) / 0.06, peak(p, e, w, 0.06, 0.0)); } }
    println!("nod down, weight 0.32 Nm helps. N steady / peak at 80 and 55 mm:");
    for p in [1.0, 1.5, 2.0, 5.0] { for (uf, v) in [(0.0, 20.0), (300.0, 20.0), (300.0, 48.0)] { let e = cap(uf, v); let s = stall(p) + 0.32; println!("  {p} W, {uf} uF {v} V: {:.0}/{:.0}  {:.0}/{:.0}", s / 0.08, peak(p, e, w, 0.08, 0.32), s / 0.055, peak(p, e, w, 0.055, 0.32)); } }
    let at = |p: f64, w: f64| (-w + (w * w + 4.0 * BEST * p).sqrt()) / (2.0 * BEST);
    println!("best motor, {BEST:.1} W per (Nm)^2. Nm at most: pushed back at 40 deg/s / standing / 10 / 20 / 40 deg/s:"); for p in [0.6, 1.0, 1.3, 2.0, 2.5, 3.0, 6.0] { println!("  {p} W: {:.2} / {:.2} / {:.2} / {:.2} / {:.2}", at(p, -w), at(p, 0.0), at(p, 10.0 * deg), at(p, 20.0 * deg), at(p, w)); }
    println!("one motor gets the whole base limit, 20 V and its own 300 uF: steady / peak N"); for p in [2.5, 6.0] { println!("  {p} W: turn 60 mm {:.0}/{:.0}, turn 100 mm {:.0}/{:.0}, nod balanced 53 mm {:.0}/{:.0}", stall(p) / 0.06, peak(p, cap(300.0, 20.0), w, 0.06, 0.0), stall(p) / 0.1, peak(p, cap(300.0, 20.0), w, 0.1, 0.0), stall(p) / 0.053, peak(p, cap(300.0, 20.0), w, 0.053, 0.0)); }
    println!("nod, 20 V, 300 uF: steady / peak N at 40 and 53 mm"); for (n, p, g) in [("fully balanced", 1.0, 0.0), ("half balanced", 1.0, 0.16), ("not balanced", 1.3, 0.32)] { println!("  {n}, {p} W: {:.0}/{:.0}  {:.0}/{:.0}", (at(p, 0.0) + g) / 0.04, peak(p, cap(300.0, 20.0), w, 0.04, g), (at(p, 0.0) + g) / 0.053, peak(p, cap(300.0, 20.0), w, 0.053, g)); }
    println!("how long 300 uF at 20 V hold a torque, standing, ms:"); for x in [0.6, 1.0, 2.0, 5.5] { println!("  {x} Nm: {:.1}", cap(300.0, 20.0) / (BEST * x * x) * 1e3); }
    println!("speed after a cut-off at 40 deg/s, from the motor's own 300 uF, deg/s:"); for v in [20.0, 48.0] { println!("  {v} V: nothing empties them {:.0}, emptied with 1 ms {:.0}, 3 ms {:.0}", after(cap(300.0, v), w, 0.0) / deg, after(cap(300.0, v), w, 1e-3) / deg, after(cap(300.0, v), w, 3e-3) / deg); }
    println!("speed reached, deg/s, own 300 uF at 20 V, program pushes from the trip speed on, cut off after 1 / 2 / 2.7 / 5 ms:");
    for (n, p, trip, most, g) in [("nod 1 W, trip 25, no clutch", 1.0, 25.0, 99.0, 0.1), ("nod 1 W, trip 25, clutch 0.5 Nm", 1.0, 25.0, 0.5, 0.1), ("turn 2.5 W, trip 30, no clutch", 2.5, 30.0, 99.0, 0.0), ("turn 2.5 W, trip 30, clutch 0.7 Nm", 2.5, 30.0, 0.7, 0.0)] {
        for j in [0.01, 0.0056] { let f = |d: f64| late(cap(300.0, 20.0), p, trip * deg, d, j, most, g) / deg; println!("  {n}, {j} kg m2: {:.0} / {:.0} / {:.0} / {:.0}", f(1e-3), f(2e-3), f(2.7e-3), f(5e-3)); } }
    println!("gryp's nod, 0.34 Nm at the winding, warm. W at 20 / 40 deg/s, and Nm cold and stuck (with 0.5 W of doubt):");
    for v in [20.0, 40.0] { let q = WARM * 0.34 * 0.34 + 0.34 * v * deg; println!("  {v}: {q:.2} W -> {:.2} ({:.2})", stall(q), stall(q + 0.5)); }
    println!("turn at the audit's 0.62 Nm (1.23 W), 0.0026 and 0.0041 kg m2 (gryp), own capacitors at 20 V, trip 30, cut off after 2.7 ms, deg/s, no clutch:");
    let p = BEST * 0.62 * 0.62; for uf in [0.0, 10.0, 30.0, 100.0, 300.0] { let f = |j: f64| late(cap(uf, 20.0), p, 30.0 * deg, 2.7e-3, j, 99.0, 0.0) / deg; println!("  {uf} uF: {:.0} / {:.0}", f(0.0026), f(0.0041)); }
    println!("warm, 0.35 Nm at 40 deg/s needs {:.2} W; {p:.2} W give {:.2} Nm warm and standing", WARM * 0.35 * 0.35 + 0.35 * w, (p / WARM).sqrt());
    println!("turn, 0.62 Nm limit, trip 30, 2.7 ms, 300 uF at 20 V. deg/s, and N at 74 mm on a finger of 20 / 75 N per mm, touched at the top speed while the clutch still passes its full torque:");
    for clutch in [0.5, 0.62, 0.7, 99.0] { for j in [0.0026, 0.0041] { let v = late(cap(300.0, 20.0), p, 30.0 * deg, 2.7e-3, j, clutch, 0.0);
        let t: f64 = if clutch > 9.0 { 0.62 } else { clutch } / 0.074; let hit = |k: f64| t + (t * t + j / 0.074f64.powi(2) * (v * 0.074).powi(2) * k).sqrt();
        println!("  clutch {clutch}, {j}: {:.0} deg/s, {:.0} / {:.0} N", v / deg, hit(20e3), hit(75e3)); } }
}
