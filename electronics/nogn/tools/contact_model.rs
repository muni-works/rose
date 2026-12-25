//! Can the head see the battery contacts wear without a measuring chip? Pack frame (cell voltages, current) against the latch chip's own reading of VBAT.
//! Path resistance = change of (sum of cells - VBAT) / change of current, over hart's four load steps at start-up (8 readings).
//! Run: rustc -O -o /tmp/contact_model tools/contact_model.rs && /tmp/contact_model
struct Rng(u64);
impl Rng { fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn pm(&mut self, a: f64) -> f64 { (self.u() * 2.0 - 1.0) * a } }

const LSB: f64 = 2.5 / 4096.0 * 6.0; // V at VBAT for one count: 2.5 V reference, 1M over 200k
/// One board: INL inside TI's +-2 LSB as three waves of random phase, gain +-3 % (dividers, reference), offset (pin leakage through the divider).
struct Adc { w: [(f64, f64, f64); 3], gain: f64, off: f64 }
impl Adc { fn new(r: &mut Rng, inl: f64) -> Self { let w = [2000.0, 250.0, 40.0].map(|p: f64| (inl / 3.0, p * (1.0 + r.pm(0.3)), r.u() * 6.283)); Adc { w, gain: 1.0 + r.pm(0.03), off: r.pm(0.1) } }
    /// Mean of 125 ms: hundreds of samples with noise of about a count, so rounding disappears.
    fn read(&self, v: f64) -> f64 { let c = (v * self.gain + self.off) / LSB; (c + self.w.iter().map(|(a, p, f)| a * (c / p * 6.283 + f).sin()).sum::<f64>()) * LSB } }

/// 8 readings at one charge level. Returns the path resistance in mOhm.
fn measure(r: &mut Rng, a: &Adc, ocv: f64, watts: f64, cell: f64, path: f64) -> f64 {
    let level = |r: &mut Rng, p: f64| { let i = p / (ocv - 0.3); // steady, five frames in the last 1.2 s
        let (mut s, mut im) = (0.0, 0.0); for _ in 0..5 { for _ in 0..3 { s += ((ocv / 3.0 - i * cell) * 1e3 + r.pm(2.0)).round() / 1e3 } im += i + r.pm(0.02) }
        let drift = r.pm(0.75e-3); // cells still settling, 5 mV/s, and up to 0.15 s between the two clocks
        (s / 5.0, im / 5.0, a.read(ocv - i * (3.0 * cell + path) + drift)) };
    let mut sum = 0.0; for _ in 0..4 { let lo = level(r, 6.0); let hi = level(r, 6.0 + watts); let lo2 = level(r, 6.0);
        for l in [lo, lo2] { sum += ((hi.0 - l.0) - (hi.2 - l.2)) / (hi.1 - l.1) } } sum / 8.0 * 1e3 }

fn main() {
    println!("error of the change since the first reading, in mOhm, 4000 boards each. Cells 45 mOhm, path 27 mOhm when new\n");
    println!("{:<44} {:>8} {:>8} {:>8}", "", "typical", "1 in 100", "worst");
    let mut r = Rng(0x9E3779B97F4A7C15);
    for (n, inl, watts, levels) in [("ideal ADC, 15 W steps", 0.0, 15.0, 1), ("ADC at TI's limit, 15 W steps", 2.0, 15.0, 1), ("ADC at TI's limit, 20 W steps", 2.0, 20.0, 1), ("the same, mean of 4 starts", 2.0, 20.0, 4), ("the same, mean of 8 starts", 2.0, 20.0, 8)] {
        let mut e: Vec<f64> = (0..4000).map(|_| { let a = Adc::new(&mut r, inl);
            let m = |r: &mut Rng, add: f64| (0..levels).map(|_| { let v = 10.8 + r.u() * 1.7; measure(r, &a, v, watts, 0.045, 0.027 + add) }).sum::<f64>() / levels as f64;
            let first = m(&mut r, 0.0); (m(&mut r, 0.010) - first - 10.0).abs() }).collect();
        e.sort_by(|a, b| a.total_cmp(b)); println!("{:<44} {:>8.1} {:>8.1} {:>8.1}", n, e[2000], e[3960], e[3999]);
    }
    println!("\nnot from the ADC, so a measuring chip has it too:");
    for dt in [20.0, 40.0] { println!("  pack {} C warmer: copper and FETs add about {:.1} mOhm to the 27 (0.4 % per C)", dt, 27.0 * 0.004 * dt) }
}
