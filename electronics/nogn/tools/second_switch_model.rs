//! Q1 and Q15 both shorted while running. How much does a second switch in the 48 V feed help, however fast it is? And one in the pack's path?
//! A hand model for comparing places, not proof: multisim's runs count. Predicted, nothing measured.
//! Run: rustc -O -o /tmp/second_switch tools/second_switch_model.rs && /tmp/second_switch
/// cw: input capacitors behind the switch, cv: on V12 and VSYS_OR, l1: the coil's lowest inductance, n: clamps working, lead and c17: hart's side
#[derive(Clone, Copy)] struct K { vin: f64, cw: f64, cv: f64, l1: f64, n: f64, lead: f64, c17: f64, t_off: f64, /** a good FET in the pack's path opens this long after the fault began */ cut: f64, /** or this long (s) after its reverse current passed that many A */ sense: Option<(f64, f64)> }
#[derive(Clone, Copy, Default)] struct O { contact: f64, hart: f64, rail: f64, clamp: f64, fed: f64, /** lowest at the contact */ low: f64, /** us over 15 V at the contact, when it opened */ over: f64, at: f64 }

fn run(k: &K) -> O {
    let (vbr, rd) = (15.8, 0.0407 / k.n); // SMC30J13A at worst tolerance, 85 degC (multisim)
    let h = 2e-10; let (mut vw, mut i1, mut v, mut il, mut vh, mut ll) = (k.vin, 5.0f64, 12.3f64, 0.0f64, 12.3f64, 1.0f64);
    let mut o = O { low: 99.0, ..O::default() }; let mut cut = k.cut;
    for s in 0..(120e-6 / h) as u64 { let t = s as f64 * h;
        // feed through L11, 15 uH -20 %, with R912 across it, 28 mOhm of switch and shunt. It never runs backwards into the source here
        let feed = if t < k.t_off { let d = (k.vin - vw).max(0.0); ll += d / 12e-6 * h; ll + d / 4.7 } else { 0.0 };
        o.fed += feed * h;
        vw += (feed - i1) / k.cw * h;
        if vw < -0.5 { vw = -0.5 } // Q2's body diode and D30
        i1 += (vw - v - (0.005 + 0.004 + 0.0175) * i1) / k.l1 * h; // short, capacitors and copper, coil
        let ic = ((v - vbr) / rd).max(0.0);
        v += (i1 - il - ic - 2.0) / k.cv * h;
        // the lead to the pack. Contact on this side of it, Q15's short 1 mOhm
        if let Some((a, d)) = k.sense { if cut == 1.0 && il > a { cut = t + d; o.at = cut * 1e6 } }
        if t >= cut { if il > 0.0 { o.low = o.low.min(-0.8); il = (il + (-0.8 - vh - 0.015 * il) / k.lead * h).max(0.0); vh += il / k.c17 * h; o.hart = o.hart.max(vh) } } // D17 carries the lead's current on
        else { il += (v - vh - 0.015 * il) / k.lead * h; vh += il / k.c17 * h; let c = v - 0.001 * il; o.contact = o.contact.max(c); o.low = o.low.min(c); if c > 15.0 { o.over += h * 1e6 } o.hart = o.hart.max(vh) }
        o.rail = o.rail.max(v); o.clamp = o.clamp.max(ic / k.n) }
    o
}
/// Worst over the capacitors and the lead
fn worst(vin: f64, l1: f64, n: f64, t_off: f64, cut: f64, sense: Option<(f64, f64)>) -> O {
    let mut w = O::default();
    for cw in [10e-6, 17.6e-6] { for cv in [70e-6, 130e-6] { for lead in [0.05e-6, 0.2e-6, 0.5e-6] { for c17 in [3e-6, 6e-6, 10e-6] {
        let o = run(&K { vin, cw, cv, l1, n, lead, c17, t_off, cut, sense });
        w.contact = w.contact.max(o.contact); w.hart = w.hart.max(o.hart); w.rail = w.rail.max(o.rail); w.clamp = w.clamp.max(o.clamp); w.fed = w.fed.max(o.fed); w.over = w.over.max(o.over); w.at = w.at.max(o.at) } } } }
    w
}
fn main() {
    println!("Against multisim (two clamps working, 58 V): contact / hart's output");
    let js: Vec<_> = [(0.05, "20.46 / 23.35"), (0.1, "20.10 / 22.97"), (0.3, "19.35 / 22.08"), (1.0, "18.63 / 21.06")].into_iter().map(|(l, m)| std::thread::spawn(move || (l, m, worst(58.0, l * 1e-6, 2.0, 5e-6, 1.0, None)))).collect();
    for j in js { let (l, m, o) = j.join().unwrap(); println!("  L1 {:4} uH: here {:.2} / {:.2}, multisim {}", l, o.contact, o.hart, m) }
    println!("Second switch in the 48 V feed, 58 V, L1 at 0.05 uH, two clamps working");
    let js: Vec<_> = [0.0, 0.5, 1.0, 2.0, 5.0, 20.0, 100.0].into_iter().map(|t| std::thread::spawn(move || (t, worst(58.0, 0.05e-6, 2.0, t * 1e-6, 1.0, None)))).collect();
    for j in js { let (t, o) = j.join().unwrap(); println!("  opens after {:5} us: contact {:.2}, hart {:.2}, rail {:.2}, per clamp {:.0} A, let through {:.0} uC", t, o.contact, o.hart, o.rail, o.clamp, o.fed * 1e6) }
    println!("Q15 shorted, a second FET in the pack's path opens. 58 V, one clamp working");
    let js: Vec<_> = [(0.05, 0.75), (0.05, 1.5), (0.05, 3.0), (0.1, 1.5), (0.3, 1.5), (1.0, 1.5), (1.0, 3.0)].into_iter().map(|(l, c)| std::thread::spawn(move || (l, c, worst(58.0, l * 1e-6, 1.0, 5e-6, c * 1e-6, None)))).collect();
    for j in js { let (l, c, o) = j.join().unwrap(); println!("  L1 {:4} uH, open after {:4} us: contact {:.2}, hart {:.2}", l, c, o.contact, o.hart) }
    // The LM74700 holds 13 to 29 mV over the FET at light load, so the FET is 2.6 mOhm or more at 5 A from the pack and about 10 at 1.3 A, whatever its lowest value
    // LM74700: reverse threshold -17 mV at worst, 0.75 us at most (SNOSD17), plus 0.1 us to empty the gate [E]
    println!("The same with an LM74700 that has to see the reverse current first: 17 mV over the FET, then 0.85 us");
    let mut js = vec![]; for (n, m) in [(1.0, 0.0026), (1.0, 0.01), (2.0, 0.0026), (2.0, 0.01)] { for l in [0.05, 0.1, 0.3, 1.0] { js.push(std::thread::spawn(move || (n, m, l, worst(58.0, l * 1e-6, n, 5e-6, 1.0, Some((0.017 / m, 0.85e-6)))))) } }
    for j in js { let (n, m, l, o) = j.join().unwrap(); println!("  {} clamps, {:4} mOhm, L1 {:4} uH: opens after {:.2} us at the latest, contact {:.2}, hart {:.2}, over 15 V for {:.1} us", n, m * 1e3, l, o.at, o.contact, o.hart, o.over) }
    println!("The 12 V rail alone, Q1 shorted, Q15 good");
    for (l, n) in [(0.05, 2.0), (0.05, 1.0), (1.0, 2.0), (1.0, 1.0)] { let o = worst(58.0, l * 1e-6, n, 5e-6, 0.0, None); println!("  L1 {:4} uH, {} clamps working: rail {:.2}", l, n, o.rail) }
    println!("  the input capacitors alone hold {:.0} uC at 58 V", 17.6 * 58.0);
}
