// surface of a shape as triangles (surface nets), STL in and out
use crate::shape::V;
use std::collections::HashMap;
#[derive(Clone)]
pub struct T { pub p: [V; 3], pub n: [V; 3], pub c: [f64; 3] }
pub fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn dot(a: V, b: V) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn unit(a: V) -> V { let l = dot(a, a).sqrt().max(1e-12); [a[0] / l, a[1] / l, a[2] / l] }
pub fn grad(f: &dyn Fn(V) -> f64, p: V) -> V { let e = 0.2; let g = |k: usize| { let (mut a, mut b) = (p, p); a[k] += e; b[k] -= e; (f(a) - f(b)) / (2.0 * e) }; [g(0), g(1), g(2)] }
pub fn surf(f: &dyn Fn(V) -> f64, lo: V, hi: V, h: f64, c: [f64; 3]) -> Vec<T> {
    let n = [0, 1, 2].map(|k| ((hi[k] - lo[k]) / h) as usize + 2); let id = |i: usize, j: usize, k: usize| i + n[0] * (j + n[1] * k);
    let pt = |i: usize, j: usize, k: usize| [lo[0] + h * i as f64, lo[1] + h * j as f64, lo[2] + h * k as f64];
    let mut v = vec![0.0f64; n[0] * n[1] * n[2]];
    for k in 0..n[2] { for j in 0..n[1] { for i in 0..n[0] { v[id(i, j, k)] = f(pt(i, j, k)); } } }
    let mut vert: HashMap<usize, (V, V)> = HashMap::new();
    for k in 0..n[2] - 1 { for j in 0..n[1] - 1 { for i in 0..n[0] - 1 {
        let c = |a: usize| [i + (a & 1), j + (a >> 1 & 1), k + (a >> 2)]; let g = |a: usize| { let q = c(a); v[id(q[0], q[1], q[2])] };
        let (mut s, mut m) = ([0.0; 3], 0.0);
        for a in 0..8usize { for b in [1, 2, 4] { if a & b == 0 { let (x, y) = (g(a), g(a | b)); if (x < 0.0) != (y < 0.0) { let t = x / (x - y); let (p, q) = (c(a), c(a | b)); let (p, q) = (pt(p[0], p[1], p[2]), pt(q[0], q[1], q[2])); for d in 0..3 { s[d] += p[d] + t * (q[d] - p[d]); } m += 1.0; } } } }
        if m > 0.0 { let mut p = s.map(|x| x / m); for _ in 0..4 { let g = grad(f, p); let l = dot(g, g).max(1e-6); let s = (f(p) / l).clamp(-h / 2.0, h / 2.0); for d in 0..3 { p[d] -= s * g[d]; } } vert.insert(id(i, j, k), (p, unit(grad(f, p)))); }
    } } }
    let mut o = vec![];
    for k in 1..n[2] - 1 { for j in 1..n[1] - 1 { for i in 1..n[0] - 1 { let a = v[id(i, j, k)];
        for d in 0..3 { let b = v[match d { 0 => id(i + 1, j, k), 1 => id(i, j + 1, k), _ => id(i, j, k + 1) }]; if (a < 0.0) == (b < 0.0) { continue; }
            let w = match d { 0 => [id(i, j - 1, k - 1), id(i, j, k - 1), id(i, j, k), id(i, j - 1, k)], 1 => [id(i - 1, j, k - 1), id(i - 1, j, k), id(i, j, k), id(i, j, k - 1)], _ => [id(i - 1, j - 1, k), id(i, j - 1, k), id(i, j, k), id(i - 1, j, k)] };
            let mut q: Vec<(V, V)> = w.iter().filter_map(|x| vert.get(x).copied()).collect(); if q.len() < 4 { continue; } if a > 0.0 { q.reverse(); }
            for t in [[0, 1, 2], [0, 2, 3]] { o.push(T { p: t.map(|x| q[x].0), n: t.map(|x| q[x].1), c }); } } } } }
    o
}
pub fn mirror(t: &[T]) -> Vec<T> { let m = |p: V| [p[0], -p[1], p[2]]; t.iter().map(|t| T { p: [m(t.p[0]), m(t.p[2]), m(t.p[1])], n: [m(t.n[0]), m(t.n[2]), m(t.n[1])], c: t.c }).collect() }
pub fn read(f: &str, c: [f64; 3]) -> Vec<T> {
    let b = std::fs::read(f).unwrap_or_else(|_| panic!("missing {f}")); let n = u32::from_le_bytes(b[80..84].try_into().unwrap()) as usize;
    let g = |o: usize| f32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as f64;
    let p: Vec<[V; 3]> = (0..n).map(|i| [0, 1, 2].map(|k| [0, 1, 2].map(|d| g(84 + 50 * i + 12 + 12 * k + 4 * d)))).collect();
    let fl: Vec<V> = p.iter().map(|t| cross(sub(t[1], t[0]), sub(t[2], t[0]))).collect(); let key = |p: V| p.map(|x| (x * 20.0).round() as i64);
    let mut at: HashMap<[i64; 3], Vec<usize>> = HashMap::new(); for (i, t) in p.iter().enumerate() { for q in t { at.entry(key(*q)).or_default().push(i); } }
    p.iter().enumerate().map(|(i, t)| T { p: *t, c, n: t.map(|q| { let mut s = [0.0; 3]; for &j in &at[&key(q)] { if dot(unit(fl[i]), unit(fl[j])) > 0.82 { for d in 0..3 { s[d] += fl[j][d]; } } } unit(s) }) }).collect()
}
pub fn write(f: &str, t: &[T]) { let mut b = vec![0u8; 80]; b.extend((t.len() as u32).to_le_bytes()); for q in t { b.extend([0u8; 12]); for p in q.p { for v in p { b.extend((v as f32).to_le_bytes()); } } b.extend([0u8; 2]); } std::fs::write(f, b).unwrap(); }
