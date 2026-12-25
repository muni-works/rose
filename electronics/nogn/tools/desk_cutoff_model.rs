//! Speed and force when a neck motor's program goes wrong and the slip clutch is stuck. By hand figures, nothing measured.
//! rustc -O -o /tmp/cutoff tools/desk_cutoff_model.rs && /tmp/cutoff   (about 25 s of CPU; `any`: turning with any program, about 15 s; `nod`: blocked nod clutch with large capacitors, a few minutes of CPU, `nod 300` for one size only; `knobs`: what helps the nod at 16 V; `desk`: the values agreed on 2026-12-23; `c`: only the capacitors)
//! Question (audit, 2026-12-22): does it stay under 40 N if the torque is gone 1.5 ms after the trip speed, instead of 3?
//! Worst program found among these, not proven to be the worst of all: holds the head just under the trip speed against the finger for as long as it likes, then asks for one constant torque.
//! `Whole`: full torque up to the end of the time, then nothing. Finger: a spring. Gears lose nothing. The rotor's own 0.00094 kg m^2 left out.
//! Copper: 3.2 W per (Nm)^2, the best motor (desk_neck_model.rs). Capacitors at 20 V, usable down to 0 V.
//! Winding: 0.813 mH / 2.72 ohm between two wires, 0.3 ms (RobStride's EL05 sheet).
const BEST: f64 = 7.0 / 1.1 / 1.393 * 0.9 * 0.941 / 1.21;
const TOP: f64 = 5.5; const DEG: f64 = std::f64::consts::PI / 180.0;
/// `uv`: also cut off, for good, when less than this share of the capacitors' first energy is left (undervoltage). 0 = no such cut-off.
#[derive(Clone, Copy)] struct Axis { j: f64, r: f64, trip: f64, p: f64, g: f64, most: f64, uv: f64 }
/// How the torque ends after the trip: `Whole(t)`, or noticed after `.0`, supply emptied with `.1`, winding with `.2` (s).
#[derive(Clone, Copy)] enum End { Whole(f64), Real(f64, f64, f64) }
/// (top speed deg/s, top force N) of one program: touches at `gap` rad after the burst starts, or presses with `f0` N when it starts, asks for `t` Nm.
fn one(a: Axis, uf: f64, k: f64, end: End, gap: f64, f0: f64, t: f64) -> (f64, f64) {
    let dt = 5e-6; let (mut x, mut w, mut e) = (f0 / k / a.r - gap, 0.999 * a.trip * DEG, 0.5e-6 * uf * 400.0);
    let e0 = e; // pressing up to f0 at the trip speed: what the supply can't give comes out of the capacitors
    let speed = a.trip * DEG; let mut y = a.p / BEST; y = (y.sqrt() + a.g).min(a.most) / a.r / k / a.r;
    while f0 > 0.0 && y < x { let m = (k * y * a.r * a.r - a.g).max(0.0); if m > a.most { return (0.0, 0.0); } e -= (BEST * m * m + m * speed - a.p).max(0.0) * dt; y += speed * dt; if e <= a.uv * e0 { return (0.0, 0.0); } }
    e = e.min(e0); let (mut top, mut f, mut since, mut amp) = (w, f0, -1.0f64, 1.0f64);
    for _ in 0..12000 {
        if since < 0.0 && (w >= speed || e < a.uv * e0) { since = 0.0 } else if since >= 0.0 { since += dt }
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
            for g in 0..=24 { hit(0.0005 * g as f64, 0.0); } hit(3e-2, 0.0); for f in 1..=60 { hit(0.0, 2.0 * f as f64); } } }
    o
}
/// Any program: 16 pieces of torque with their own lengths, both directions, start speed and distance to the finger free. Clutch stuck.
/// The trip counts in both directions. After `d` s torque and supply are gone for good.
/// `falls`: the leftover weight keeps pulling after the cut-off. Otherwise friction holds it, as required (without power the head does not fall).
/// Gives (highest force, of those: force when touched while the motor still pushes after the trip).
fn play(a: Axis, uf: f64, k: f64, d: f64, g: &[f64; 34], dt: f64, end: f64, falls: bool) -> (f64, f64) {
    let e0 = 0.5e-6 * uf * 400.0; let speed = a.trip * DEG;
    let (mut x, mut w, mut e, mut s, mut since) = (-g[33].abs(), g[32].max(-1.0).min(0.999) * speed, e0, 0.0f64, -1.0f64);
    let (mut i, mut left, mut f, mut touched, mut late) = (0usize, g[16].abs(), 0.0f64, false, false);
    while s < end { s += dt; left -= dt; while left <= 0.0 && i < 15 { i += 1; left += g[16 + i].abs() + 1e-6; }
        if since < 0.0 && (w.abs() >= speed || e < a.uv * e0) { since = 0.0 } else if since >= 0.0 { since += dt }
        let on = since < d; let mut t = g[i].max(-TOP.min(a.most)).min(TOP.min(a.most));
        if !on { t = 0.0 } else { let need = BEST * t * t + t * w; if (need - a.p) * dt > e { let m = ((w * w + 4.0 * BEST * a.p).sqrt() - w) / (2.0 * BEST); t = t.min(m).max(-m); } e = (e - (BEST * t * t + t * w - a.p) * dt).min(e0).max(0.0); }
        let n = k * x.max(0.0) * a.r; if n > 0.0 && !touched { touched = true; late = since >= 0.0 && on; } if n <= 0.0 { touched = false; }
        w += (t + if on || falls { a.g } else { 0.0 } - n * a.r) / a.j * dt; x += w * dt; f = f.max(n); if !on && w <= 0.0 { break; } }
    (f, if late { f } else { 0.0 })
}
/// Random search with small steps from several starts. Finds bad programs, proves nothing.
fn search(a: Axis, uf: f64, k: f64, d: f64, must_be_late: bool, end: f64, falls: bool, seed: u64) -> f64 {
    let mut z = 88172645463325252u64 ^ seed.wrapping_mul(0x9E3779B97F4A7C15); let mut rnd = || { z ^= z << 13; z ^= z >> 7; z ^= z << 17; (z >> 11) as f64 / (1u64 << 53) as f64 };
    let mut best = 0.0f64;
    for n in 0..12 { let mut g = [0.0; 34]; for i in 0..16 { g[i] = 3.0 * rnd() * if n % 3 == 2 && i % 2 == 1 { -1.0 } else { 1.0 }; g[16 + i] = 3e-3 * rnd(); } g[32] = 0.99; g[33] = if n % 2 == 0 { 0.0 } else { 0.01 * rnd() };
        if n >= 4 { let all = 6e-3 + 1.8e-3 * end / 0.06 * (n - 4) as f64; for i in 0..16 { g[i] = (k * a.r * a.r * 0.93 * a.trip * DEG * all * (i as f64 + 0.5) / 16.0).min(TOP); g[16 + i] = all / 16.0; } g[32] = 0.93; g[33] = 0.0; } // slow press
        let score = |g: &[f64; 34], dt: f64| { let (f, l) = play(a, uf, k, d, g, dt, end, falls); if must_be_late { l } else { f } };
        let mut now = score(&g, 1e-5);
        for step in 0..2500 { let mut h = g; let size = if step < 1200 { 1.0 } else { 0.2 }; for _ in 0..1 + (rnd() * 4.0) as usize { let i = (rnd() * 34.0) as usize; let u = (2.0 * rnd() - 1.0) * size; h[i] += u * if i < 16 { 1.5 } else if i < 32 { 1.5e-3 } else if i == 32 { 0.5 } else { 3e-3 }; }
            let v = score(&h, 1e-5); if v >= now { now = v; g = h; } }
        best = best.max(score(&g, 2.5e-6)); }
    best
}
fn main() {
    if std::env::args().nth(1).map_or(false, |x| x == "any") { let case = |j, r| Axis { j, r, trip: 30.0, p: 1.23, g: 0.0, most: 99.0, uv: 0.0 };
        println!("turning, clutch stuck, 300 uF at 20 V, any program, 75 N per mm. N: gone after 1.5 / 2 / 3 ms; 1.5 ms and touched between trip and cut-off; 1.5 ms at 20 N per mm:");
        let hands: Vec<_> = [(0.0026, 0.074), (0.0041, 0.074), (0.0026, 0.045), (0.0041, 0.045)].iter().map(|&(j, r)| std::thread::spawn(move || { let a = case(j, r); let q = |k, d, l| search(a, 300.0, k, d, l, 0.06, false, 0);
            format!("  {j}, {:.0} mm: {:.0} / {:.0} / {:.0}; {:.0}; {:.0}", r * 1e3, q(75e3, 1.5e-3, false), q(75e3, 2e-3, false), q(75e3, 3e-3, false), q(75e3, 1.5e-3, true), q(20e3, 1.5e-3, false)) })).collect();
        for h in hands { println!("{}", h.join().unwrap()); }
        println!("the simple programs, 1.5 ms, 20 / 75 N per mm; slow pressing alone:"); for (j, r) in [(0.0026, 0.074), (0.0041, 0.074), (0.0026, 0.045), (0.0041, 0.045)] { let a = case(j, r); let o = worst(a, 300.0, End::Whole(1.5e-3)); let mut m = 0.0; for f in 1..=60 { if one(a, 300.0, 75e3, End::Whole(0.0), 0.0, f as f64, 0.1).1 > 0.0 { m = f as f64; } } println!("  {j}, {:.0} mm: {:.0} / {:.0}; {:.0}", r * 1e3, o.1, o.2, m); }
        return; }
    if std::env::args().nth(1).map_or(false, |x| x == "nod") {
        println!("clutch stuck, torque whole for 1.5 ms, 75 N per mm, capacitors at the clamp's voltage. N: slow press alone / simple programs / any program, best of 4 searches / one search, and the weight falls on after the cut-off");
        let only: Option<f64> = std::env::args().nth(2).and_then(|x| x.parse().ok()); let mut cases = vec![]; for v in [22.0, 18.0] { for uf in [1.0, 100.0, 150.0, 300.0, 500.0, 1000.0] { for r in [0.04, 0.046] { for j in [0.0056, 0.01] { cases.push(("nod", v, uf, Axis { j, r, trip: 25.0, p: 1.5, g: 0.1, most: 99.0, uv: 0.0 })); } } } }
        for r in [0.074, 0.055] { for j in [0.0026, 0.0041] { cases.push(("turn", 22.0, 300.0, Axis { j, r, trip: 30.0, p: 1.23, g: 0.0, most: 99.0, uv: 0.0 })); } }
        cases.retain(|c| only.map_or(true, |u| c.2 == u)); let next = std::sync::atomic::AtomicUsize::new(0); let out = std::sync::Mutex::new(vec![]);
        std::thread::scope(|s| { for _ in 0..4 { s.spawn(|| loop { let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if n >= cases.len() { break; } let (name, v, uf, a) = cases[n]; let c = uf * v * v / 400.0;
            let mut m = 0.0; for f in 1..=120 { if one(a, c, 75e3, End::Whole(0.0), 0.0, f as f64, 0.1).1 > 0.0 { m = f as f64; } }
            let any = |falls: bool| (0..if falls { 1 } else { 4 }).map(|q| search(a, c, 75e3, 1.5e-3, false, 0.12, falls, q)).fold(0.0, f64::max);
            out.lock().unwrap().push((n, format!("  {name} {v} V, {uf} uF, {:.0} mm, {} kg m2: {m:.0} / {:.0} / {:.0} / {:.0}", a.r * 1e3, a.j, worst(a, c, End::Whole(1.5e-3)).2, any(false), any(true)))); }); } });
        let mut o = out.into_inner().unwrap(); o.sort(); for l in o { println!("{}", l.1); } return; }
    if std::env::args().nth(1).map_or(false, |x| x == "knobs") {
        println!("nod, clutch stuck, 16 V supply, capacitors at 18 V, 75 N per mm, 1.5 ms. N, simple programs, 300 / 500 / 1000 uF. Undervoltage cut-off at 15.3 V: also any program, best of 2");
        let u = (15.3f64 / 18.0).powi(2); let base = |r, j| Axis { j, r, trip: 25.0, p: 1.5, g: 0.1, most: 99.0, uv: 0.0 };
        let sets: [(&str, fn(Axis, f64) -> Axis); 9] = [("as it is", |a, _| a), ("trip at 15 deg/s", |a, _| Axis { trip: 15.0, ..a }), ("trip at 10", |a, _| Axis { trip: 10.0, ..a }), ("1.0 W", |a, _| Axis { p: 1.0, ..a }), ("0.5 W", |a, _| Axis { p: 0.5, ..a }), ("undervoltage", |a, u| Axis { uv: u, ..a }), ("undervoltage, 1.0 W", |a, u| Axis { uv: u, p: 1.0, ..a }), ("undervoltage, trip 15", |a, u| Axis { uv: u, trip: 15.0, ..a }), ("undervoltage, 15.3 of 16 V", |a, _| Axis { uv: 0.914, ..a })];
        let out = std::sync::Mutex::new(vec![]); std::thread::scope(|s| { for (n, set) in sets.iter().enumerate() { let out = &out; s.spawn(move || { let mut t = format!("  {}:", set.0);
            for r in [0.04, 0.046] { t += &format!("  {:.0} mm", r * 1e3); for j in [0.0056, 0.01] { let a = (set.1)(base(r, j), u); t += &format!(" {j}:"); for uf in [300.0, 500.0, 1000.0] { let v = if n == 8 { 16.0 } else { 18.0 }; let c = uf * v * v / 400.0; t += &format!(" {:.0}", worst(a, c, End::Whole(1.5e-3)).2); if a.uv > 0.0 { t += &format!("({:.0})", (0..2).map(|q| search(a, c, 75e3, 1.5e-3, false, 0.12, false, q)).fold(0.0, f64::max)); } } t += " |"; } }
            out.lock().unwrap().push((n, t)); }); } }); let mut o = out.into_inner().unwrap(); o.sort(); for l in o { println!("{}", l.1); } return; }
    if std::env::args().nth(1).map_or(false, |x| x == "desk") {
        println!("desk, clutch stuck, 500 uF, undervoltage cut-off at 15.15 V, 75 N per mm. N: simple programs / any program (best of 3). Torque gone 1.5 ms after either trip, then 2.0 and 2.5 ms");
        let mut cases = vec![]; for v in [17.35f64, 18.6] { let u = (15.15 / v).powi(2);
            for j in [0.0056, 0.01] { cases.push(("nod", v, Axis { j, r: 0.04, trip: 15.0, p: 1.5, g: 0.1, most: 99.0, uv: u })); cases.push(("nod, 0.05 Nm of weight", v, Axis { j, r: 0.04, trip: 15.0, p: 1.5, g: 0.05, most: 99.0, uv: u })); }
            for (name, most) in [("nod, clutch stuck", 99.0), ("nod, clutch works at 0.60 Nm", 0.6)] { for trip in [15.0, 12.0, 10.0] { for g in [0.05, 0.1] { for j in [0.0056, 0.01] { if most > 1.0 || trip > 14.0 { cases.push((if g > 0.07 { if most > 1.0 { "nod, clutch stuck, 0.1 Nm of weight" } else { "nod, clutch works at 0.60 Nm, 0.1 Nm of weight" } } else { name }, v, Axis { j, r: 0.033, trip, p: 1.5, g, most, uv: u })); } } } } }
            for trip in [30.0, 25.0, 20.0] { for r in [0.055, 0.074] { for j in [0.0026, 0.0041] { cases.push(("turn", v, Axis { j, r, trip, p: 1.23, g: 0.0, most: 99.0, uv: u })); } } } }
        let next = std::sync::atomic::AtomicUsize::new(0); let out = std::sync::Mutex::new(vec![]);
        std::thread::scope(|s| { for _ in 0..8 { s.spawn(|| loop { let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if n >= cases.len() { break; } let (name, v, a) = cases[n]; let c = 500.0 * v * v / 400.0;
            let mut t = format!("  {v} V, {name}, {:.0} mm, {} kg m2, trip {}:", a.r * 1e3, a.j, a.trip);
            for d in [1.5e-3, 2.0e-3, 2.5e-3] { t += &format!(" {:.1}", worst(a, c, End::Whole(d)).2); if d < 1.6e-3 { t += &format!(" / {:.1} |", (0..3).map(|q| search(a, c, 75e3, d, false, 0.12, false, q)).fold(0.0, f64::max)); } }
            out.lock().unwrap().push((n, t)); }); } }); let mut o = out.into_inner().unwrap(); o.sort(); for l in o { println!("{}", l.1); } return; }
    if std::env::args().nth(1).map_or(false, |x| x == "usb") {
        println!("head on a 20 V charger, clutch stuck, 500 uF, 75 N per mm, torque gone 1.5 ms after a trip. V at the motors, cut-off below: simple programs / any program (best of 2)");
        let mut cases = vec![]; for (v, uv) in [(18.6f64, 15.15), (21.0, 15.15), (21.0, 16.8)] { let u = (uv / v).powi(2);
            for (n, r, trip, p, g, js) in [("nod", 0.04, 15.0, 1.5, 0.05, [0.0056, 0.01]), ("nod", 0.033, 15.0, 1.5, 0.05, [0.0056, 0.01]), ("turn", 0.055, 25.0, 1.23, 0.0, [0.0026, 0.0041]), ("turn", 0.074, 25.0, 1.23, 0.0, [0.0026, 0.0041])] { for j in js { cases.push((n, v, uv, Axis { j, r, trip, p, g, most: 99.0, uv: u })); } } }
        let next = std::sync::atomic::AtomicUsize::new(0); let out = std::sync::Mutex::new(vec![]);
        std::thread::scope(|s| { for _ in 0..8 { s.spawn(|| loop { let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if n >= cases.len() { break; } let (name, v, uv, a) = cases[n]; let c = 500.0 * v * v / 400.0;
            let t = format!("  {v} V, off under {uv}: {name}, {:.0} mm, {} kg m2: {:.1} / {:.1}", a.r * 1e3, a.j, worst(a, c, End::Whole(1.5e-3)).2, (0..2).map(|q| search(a, c, 75e3, 1.5e-3, false, 0.12, false, q)).fold(0.0, f64::max)); out.lock().unwrap().push((n, t)); }); } });
        let mut o = out.into_inner().unwrap(); o.sort(); for l in o { println!("{}", l.1); } return; }
    let free = 99.0; let turn = |j, most| Axis { j, r: 0.074, trip: 30.0, p: 1.23, g: 0.0, most, uv: 0.0 }; let nod = |j, r| Axis { j, r, trip: 25.0, p: 1.5, g: 0.1, most: free, uv: 0.0 };
    let axes = [("turn 0.0026, 74 mm, stuck", turn(0.0026, free)), ("turn 0.0041, 74 mm, stuck", turn(0.0041, free)), ("turn 0.0026, clutch 0.63", turn(0.0026, 0.63)), ("turn 0.0041, clutch 0.63", turn(0.0041, 0.63)),
        ("nod 0.0056, 40 mm, stuck", nod(0.0056, 0.04)), ("nod 0.01, 40 mm, stuck", nod(0.01, 0.04)), ("nod 0.0056, crown 100 mm, stuck", nod(0.0056, 0.1)), ("nod 0.01, crown 100 mm, stuck", nod(0.01, 0.1))];
    let caps_only = std::env::args().nth(1).is_some(); // any argument: only the two short tables at the end
    for uf in [300.0, 100.0] { if caps_only { break; } println!("{uf} uF at 20 V. deg/s, N on a finger of 20 / 75 N per mm. Torque whole for 1.5 / 2 / 3 ms, then the parts below:");
        for (n, a) in axes { print!("  {n}:"); for d in [1.5e-3, 2e-3, 3e-3] { let o = worst(a, uf, End::Whole(d)); print!("  {:.0}, {:.0}/{:.0} |", o.0, o.1, o.2); }
            for d in [0.4e-3, 0.8e-3, 1.3e-3] { let o = worst(a, uf, End::Real(d, 1e-4, 3e-4)); print!("  noticed {} ms: {:.0}, {:.0}/{:.0} |", d * 1e3, o.0, o.1, o.2); } println!(); } }
    println!("how large may the motor's capacitors be, clutch stuck, torque whole for 1.5 ms? N on 75 N per mm at 300 / 250 / 200 / 150 / 100 uF, then the same at 16 V:");
    for (n, a) in [axes[0], axes[1], axes[4], axes[5], ("turn 0.0026, 45 mm, stuck", Axis { r: 0.045, ..axes[0].1 }), ("turn 0.0041, 45 mm, stuck", Axis { r: 0.045, ..axes[1].1 })] { print!("  {n}:"); for v in [20.0f64, 16.0] { for uf in [300.0, 250.0, 200.0, 150.0, 100.0] { print!(" {:.0}", worst(a, uf * v * v / 400.0, End::Whole(1.5e-3)).2); } print!(" |"); } println!(); }
    println!("nothing trips at all, no burst, 300 uF: only pressing at under the trip speed, N:"); for (n, a) in axes { let mut m = [0.0f64; 2]; for (i, &k) in [20e3, 75e3].iter().enumerate() { for f in 1..=60 { if one(a, 300.0, k, End::Whole(0.0), 0.0, f as f64, 0.1).1 > 0.0 { m[i] = f as f64; } } } println!("  {n}: {:.0} / {:.0}", m[0], m[1]); }
}
