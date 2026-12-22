//! Speed and force when a neck motor's program goes wrong and the slip clutch is stuck. By hand figures, nothing measured.
//! rustc -O -o /tmp/cutoff tools/desk_cutoff_model.rs && /tmp/cutoff   (about 25 s of CPU)
//! Question (audit, 2026-12-22): does it stay under 40 N if the torque is gone 1.5 ms after the trip speed, instead of 3?
//! Worst program found among these, not proven to be the worst of all: holds the head just under the trip speed against the finger for as long as it likes, then asks for one constant torque.
//! `Whole`: full torque up to the end of the time, then nothing. Finger: a spring. Gears lose nothing. The rotor's own 0.00094 kg m^2 left out.
//! Copper: 3.2 W per (Nm)^2, the best motor (desk_neck_model.rs). Capacitors at 20 V, usable down to 0 V.
//! Winding: 0.813 mH / 2.72 ohm between two wires, 0.3 ms (RobStride's EL05 sheet).
const BEST: f64 = 7.0 / 1.1 / 1.393 * 0.9 * 0.941 / 1.21;
const TOP: f64 = 5.5; const DEG: f64 = std::f64::consts::PI / 180.0;
#[derive(Clone, Copy)] struct Axis { j: f64, r: f64, trip: f64, p: f64, g: f64, most: f64 }
/// How the torque ends after the trip: `Whole(t)`, or noticed after `.0`, supply emptied with `.1`, winding with `.2` (s).
#[derive(Clone, Copy)] enum End { Whole(f64), Real(f64, f64, f64) }
/// (top speed deg/s, top force N) of one program: touches at `gap` rad after the burst starts, or presses with `f0` N when it starts, asks for `t` Nm.
fn one(a: Axis, uf: f64, k: f64, end: End, gap: f64, f0: f64, t: f64) -> (f64, f64) {
    let dt = 5e-6; let (mut x, mut w, mut e) = (f0 / k / a.r - gap, 0.999 * a.trip * DEG, 0.5e-6 * uf * 400.0);
    let e0 = e; // pressing up to f0 at the trip speed: what the supply can't give comes out of the capacitors
    let speed = a.trip * DEG; let mut y = a.p / BEST; y = (y.sqrt() + a.g).min(a.most) / a.r / k / a.r;
    while f0 > 0.0 && y < x { let m = (k * y * a.r * a.r - a.g).max(0.0); if m > a.most { return (0.0, 0.0); } e -= (BEST * m * m + m * speed - a.p).max(0.0) * dt; y += speed * dt; if e <= 0.0 { return (0.0, 0.0); } }
    e = e.min(e0); let (mut top, mut f, mut since, mut amp) = (w, f0, -1.0f64, 1.0f64);
    for _ in 0..12000 {
        if since < 0.0 && w >= speed { since = 0.0 } else if since >= 0.0 { since += dt }
        let (on, lim) = match end { End::Whole(d) => (since < d, 1.0), End::Real(d, cap, wind) => { let on = since < d;
            if !on { e -= 2.0 * e / cap * dt; let give = (e.max(0.0) / e0).sqrt().min(1.0) * TOP / t; amp += (give.min(1.0) - amp) / wind * dt; } (on || amp > 1e-3, amp) } };
        let live = match end { End::Whole(d) => since < d, End::Real(d, ..) => since < d };
        let p = if live { a.p } else { 0.0 };
        let steady = ((w * w + 4.0 * BEST * p).sqrt() - w) / (2.0 * BEST);
        let m = if !on { 0.0 } else if !live { t * lim } else if e > 0.0 { e -= (BEST * t * t + t * w - p) * dt; e = e.min(e0); t } else { steady };
        let force = (k * x * a.r).max(0.0);
        w += (m.min(a.most) + a.g - force * a.r) / a.j * dt; x += w * dt; top = top.max(w); f = f.max(k * x * a.r);
        if w <= 0.0 { break; }
    }
    (top / DEG, f)
}
fn worst(a: Axis, uf: f64, end: End) -> (f64, f64, f64) {
    let mut o = (0.0f64, 0.0f64, 0.0f64);
    for i in 1..=55 { let t = 0.1 * i as f64;
        for (n, &k) in [20e3, 75e3].iter().enumerate() {
            let mut hit = |gap: f64, f0: f64| { let (v, f) = one(a, uf, k, end, gap, f0, t); o.0 = o.0.max(v); if n == 0 { o.1 = o.1.max(f) } else { o.2 = o.2.max(f) } };
            for g in 0..=24 { hit(0.0005 * g as f64, 0.0); } hit(3e-2, 0.0); for f in 1..=20 { hit(0.0, 2.0 * f as f64); } } }
    o
}
fn main() {
    let free = 99.0; let turn = |j, most| Axis { j, r: 0.074, trip: 30.0, p: 1.23, g: 0.0, most }; let nod = |j, r| Axis { j, r, trip: 25.0, p: 1.5, g: 0.1, most: free };
    let axes = [("turn 0.0026, 74 mm, stuck", turn(0.0026, free)), ("turn 0.0041, 74 mm, stuck", turn(0.0041, free)), ("turn 0.0026, clutch 0.63", turn(0.0026, 0.63)), ("turn 0.0041, clutch 0.63", turn(0.0041, 0.63)),
        ("nod 0.0056, 40 mm, stuck", nod(0.0056, 0.04)), ("nod 0.01, 40 mm, stuck", nod(0.01, 0.04)), ("nod 0.0056, crown 100 mm, stuck", nod(0.0056, 0.1)), ("nod 0.01, crown 100 mm, stuck", nod(0.01, 0.1))];
    let caps_only = std::env::args().nth(1).is_some(); // any argument: only the two short tables at the end
    for uf in [300.0, 100.0] { if caps_only { break; } println!("{uf} uF at 20 V. deg/s, N on a finger of 20 / 75 N per mm. Torque whole for 1.5 / 2 / 3 ms, then the parts below:");
        for (n, a) in axes { print!("  {n}:"); for d in [1.5e-3, 2e-3, 3e-3] { let o = worst(a, uf, End::Whole(d)); print!("  {:.0}, {:.0}/{:.0} |", o.0, o.1, o.2); }
            for d in [0.4e-3, 0.8e-3, 1.3e-3] { let o = worst(a, uf, End::Real(d, 1e-4, 3e-4)); print!("  noticed {} ms: {:.0}, {:.0}/{:.0} |", d * 1e3, o.0, o.1, o.2); } println!(); } }
    println!("how large may the motor's capacitors be, clutch stuck, torque whole for 1.5 ms? N on 75 N per mm at 300 / 250 / 200 / 150 / 100 uF, then the same at 16 V:");
    for (n, a) in [axes[0], axes[1], axes[4], axes[5]] { print!("  {n}:"); for v in [20.0f64, 16.0] { for uf in [300.0, 250.0, 200.0, 150.0, 100.0] { print!(" {:.0}", worst(a, uf * v * v / 400.0, End::Whole(1.5e-3)).2); } print!(" |"); } println!(); }
    println!("nothing trips at all, no burst, 300 uF: only pressing at under the trip speed, N:"); for (n, a) in axes { let mut m = [0.0f64; 2]; for (i, &k) in [20e3, 75e3].iter().enumerate() { for f in 1..=60 { if one(a, 300.0, k, End::Whole(0.0), 0.0, f as f64, 0.1).1 > 0.0 { m[i] = f as f64; } } } println!("  {n}: {:.0} / {:.0}", m[0], m[1]); }
}
