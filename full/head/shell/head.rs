// the full head's agreed outside, without holes. The whole robot's frame: mm, x forward, y left, z up from the floor, top at 1820
pub type V = [f64; 3];
pub fn smax(a: f64, b: f64, k: f64) -> f64 { let h = (k - (a - b).abs()).max(0.0) / k; a.max(b) + h * h * h * k / 6.0 }
fn smin(a: f64, b: f64, k: f64) -> f64 { -smax(-a, -b, k) }
fn ss(a: f64, b: f64, x: f64) -> f64 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
const TOP: f64 = 1820.0; const LOW: f64 = 1560.0;
/// sections: z, front x, rear x, half width, squareness front, squareness rear
pub type R = [f64; 6];
pub struct Head { pub n: &'static str, pub pole: f64, pub rows: &'static [R], pub chin: f64, pub slope: f64, pub under: f64, pub eye: [f64; 2], pub er: f64, pub mouth: f64, pub ear: [f64; 2], pub seam: [f64; 2], pub sock: [f64; 2], pub chine: f64, pub neck: &'static [[f64; 2]], pub nx: f64, pub cut: f64, pub ms: f64 }
pub const HEADS: [Head; 1] = [
  Head { n: "E", pole: -4.0, rows: &[[1812., 50., -57.12, 44.8, 2.5, 2.4], [1795., 77., -80.58, 64.4, 2.7, 2.6], [1768., 88.5, -91.8, 76.4, 2.95, 2.75], [1738., 91., -94.35, 80., 3.1, 2.85], [1709., 92.5, -91.8, 79.6, 3.1, 2.85], [1683., 93.5, -85.68, 77.2, 3.05, 2.8], [1657., 94., -77.52, 72.8, 2.95, 2.7], [1631., 93., -69.36, 67.2, 2.85, 2.6], [1607., 90.5, -63.24, 61.2, 2.8, 2.6], [1583., 87., -59.16, 56., 2.8, 2.6]],
    chin: 1599., slope: 0.22, under: 30., eye: [36.5, 1725.], er: 11., mouth: 1658., ear: [-16., 1719.], seam: [26., 0.12], sock: [0., 1.], chine: 110.57, neck: &[[1518., 61.8], [1530., 59.], [1550., 53.5], [1575., 48.5], [1605., 46.], [1640., 47.], [1690., 51.]], nx: 0., cut: 0.055, ms: 1.12 },
];
fn th(z: f64) -> f64 { (1.0 - 2.0 * (TOP - z.clamp(LOW, TOP)) / (TOP - LOW)).clamp(-1.0, 1.0).acos() }
/// natural cubic spline, once per head
pub struct Sp { t: Vec<f64>, v: Vec<[f64; 5]>, m: Vec<[f64; 5]>, pub h: &'static Head }
impl Sp {
  pub fn new(h: &'static Head) -> Sp {
    let mut t = vec![0.0]; let mut v = vec![[h.pole, h.pole, 0.0, 2.0, 2.0]]; for r in h.rows { t.push(th(r[0])); v.push([r[1], r[2], r[3], r[4], r[5]]); }
    let n = t.len(); let mut m = vec![[0.0; 5]; n];
    for k in 0..5 { let (mut c, mut d) = (vec![0.0; n], vec![0.0; n]); for i in 1..n - 1 { let (a, b) = (t[i] - t[i - 1], t[i + 1] - t[i]); let r = 6.0 * ((v[i + 1][k] - v[i][k]) / b - (v[i][k] - v[i - 1][k]) / a); let p = 2.0 * (a + b) - a * c[i - 1]; c[i] = b / p; d[i] = (r - a * d[i - 1]) / p; } for i in (1..n - 1).rev() { m[i][k] = d[i] - c[i] * m[i + 1][k]; } }
    Sp { t, v, m, h }
  }
  fn at(&self, z: f64) -> [f64; 5] { let x = th(z).clamp(0.0, *self.t.last().unwrap()); let i = (1..self.t.len() - 1).find(|&i| x < self.t[i]).unwrap_or(self.t.len() - 1) - 1; let h = self.t[i + 1] - self.t[i]; let (a, b) = ((self.t[i + 1] - x) / h, (x - self.t[i]) / h);
    std::array::from_fn(|k| a * self.v[i][k] + b * self.v[i + 1][k] + ((a * a * a - a) * self.m[i][k] + (b * b * b - b) * self.m[i + 1][k]) * h * h / 6.0) }
  /// bare outside, no holes
  pub fn skin(&self, p: V) -> f64 {
    let h = self.h; let q = self.at(p[2]); let c = (q[0] + q[1]) / 2.0 - 0.10 * (q[0] - q[1]); let front = p[0] > c; let a = if front { q[0] - c } else { c - q[1] }.max(0.5); let w = q[2].max(0.5); let n = if front { q[3] } else { q[4] };
    let (u, v) = (((p[0] - c) / a).abs(), (p[1] / w).abs()); let r = (u.powf(n) + v.powf(n)).powf(1.0 / n);
    let mut d = (r - 1.0) * a.min(w); d = smax(d, p[2] - TOP + 0.9, 5.0);
    // shallow soft hollows round the eyes
    if h.sock[0] > 0.0 && p[0] > 20.0 { let (y, z) = ((p[1].abs() - h.eye[0] - 1.0) / (h.sock[1] * 1.05), (p[2] - h.eye[1] + 1.0) / (h.sock[1] * 0.72)); d += h.sock[0] * (-(y * y + z * z)).exp() * ss(30.0, 70.0, p[0]); }
    // one soft edge plane from temple to jaw, as on the mini
    if h.chine > 0.0 && p[0] > 0.0 { let (a, b) = ((1725.0 - p[2]).max(0.0), (p[2] - 1725.0).max(0.0)); let c = h.chine - h.cut * a * a / (a + 25.0) - 0.0011 * b * b; d = smax(d, 0.78 * p[0] + 0.626 * p[1].abs() - c, 9.0); }
    // under the jaw: rises toward the nape
    let lift = if h.cut < 0.09 { 0.0011 * p[1] * p[1] * ss(-10.0, 60.0, p[0]) } else { 0.0 }; let cut = (h.chin + lift + h.slope * (84.0 - p[0]) - p[2]) / (1.0 + h.slope * h.slope).sqrt(); smax(d, cut, h.under)
  }
}
