// slices of the smooth head, in planes along the sloping underside, each a fixed depth under the skin. rustc -O --edition 2021 slices.rs && ./slices OUTDIR
#[allow(dead_code)] mod head;
use head::*;
const N: usize = 160; const O: V = [5.0, 0.0, 1590.0];
fn main() {
  let out = std::env::args().nth(1).unwrap(); let h = Sp::new(&HEADS[0]); let k = (1.0f64 + 0.22 * 0.22).sqrt(); let (un, up) = ([0.22 / k, 0.0, 1.0 / k], [1.0 / k, 0.0, -0.22 / k]);
  // depth under the skin, as a true distance near it
  let sk0 = |p: V| { let p = [p[0] + O[0], p[1], p[2] + O[2]]; let d = h.skin(p); let e = 0.3; let g: V = std::array::from_fn(|i| { let (mut a, mut b) = (p, p); a[i] += e; b[i] -= e; (h.skin(a) - h.skin(b)) / (2.0 * e) }); let l = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt(); if d.abs() > 14.0 { d } else { d / l.clamp(0.6, 6.0) } };
  let at = |c: f64, t: f64, u: f64, v: f64| -> V { std::array::from_fn(|i| un[i] * t + up[i] * (c + u) + if i == 1 { v } else { 0.0 }) };
  let full = |p: V, lip: bool| { let mut d = sk0(p); if lip { for k in 1..4 { d = d.max(sk0([p[0] + 2.0 * k as f64, p[1], p[2]])); } } d };
  let top = |c: f64, w: f64, lip: bool| { let (mut a, mut b) = (120.0, 260.0); for _ in 0..40 { let m = (a + b) / 2.0; if full(at(c, m, 0.0, 0.0), lip) + w < 0.0 { a = m } else { b = m } } a };
  let c = (-900..300).map(|i| i as f64 * 0.1).max_by(|a, b| top(*a, 0.0, false).total_cmp(&top(*b, 0.0, false))).unwrap(); println!("middle line {c:.1}, top {:.2}", top(c, 0.0, false));
  let bot = |w: f64, lip: bool| { let (mut a, mut b) = (120.0, -20.0); for _ in 0..40 { let m = (a + b) / 2.0; if full(at(c, m, 0.0, 0.0), lip) + w < 0.0 { a = m } else { b = m } } a };
  std::thread::scope(|s| { for (name, w) in [("skin", 0.0), ("groove", 0.9), ("mid", 1.7), ("cav", 2.5), ("lipout", 2.72), ("lipin", 4.5), ("eyeback", 2.8)] { let lip = name.starts_with("lip"); let (full, at, top, bot, out) = (&full, &at, &top, &bot, &out); s.spawn(move || {
    let ray = |t: f64, th: f64| { let f = |r: f64| { let p = at(c, t, r * th.cos(), r * th.sin()); full(p, lip) + w }; if f(0.03) > 0.0 { return 0.02; } let (mut a, mut b) = (0.03, 0.03); while f(b) < 0.0 && b < 160.0 { a = b; b += 1.0; } for _ in 0..34 { let m = (a + b) / 2.0; if f(m) < 0.0 { a = m } else { b = m } } (a + b) / 2.0 };
    let ring = |t: f64| -> Vec<f64> { (0..N).map(|i| ray(t, i as f64 / N as f64 * std::f64::consts::TAU)).collect() };
    let (t0, t1) = (bot(w, lip) + 0.01, top(c, w, lip) - 0.01); let mut ts = vec![t0]; let mut t = t0; let mut r = ring(t0); while t < t1 - 0.004 { let mut st = 3.0; loop { let z = (t + st).min(t1); let q = ring(z); let m = r.iter().zip(&q).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max); if m < 3.0 || st < 0.008 { t = z; r = q; ts.push(z); break; } st *= 0.7; } }
    let mut o = format!("; written by slices.rs, {w} mm under the skin. #[height along the slope's normal #[points]]\n[pub let {} #[\n", name.to_uppercase()); for t in &ts { let r = ring(*t); o += &format!("  #[{t:.3} #["); for (i, q) in r.iter().enumerate() { let a = i as f64 / N as f64 * std::f64::consts::TAU; let z = |v: f64| { let s = format!("{v:.3}"); if s == "-0.000" { "0.000".into() } else { s } }; o += &format!("{}{} {}", if i > 0 { " " } else { "" }, z(c + q * a.cos()), z(q * a.sin())); } o += "]]\n"; } o += "]]\n"; std::fs::write(format!("{out}/{name}.loon"), o).unwrap(); println!("{name}: {} slices, {:.2} to {:.2}", ts.len(), t0, t1); }); } });
}
