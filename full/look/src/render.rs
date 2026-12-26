// picture on the processor: straight view, soft light from a big sky and one lamp, shadow on the floor
use crate::{mesh::*, shape::V};
use std::sync::atomic::{AtomicUsize, Ordering};
struct N { lo: V, hi: V, a: usize, b: usize, leaf: bool }
pub struct Scene { t: Vec<T>, n: Vec<N> }
impl Scene {
    pub fn new(mut t: Vec<T>) -> Self { let mut n = vec![]; let l = t.len(); Self::build(&mut t, 0, l, &mut n); Scene { t, n } }
    fn build(t: &mut [T], s: usize, e: usize, n: &mut Vec<N>) -> usize {
        let (mut lo, mut hi) = ([1e9; 3], [-1e9; 3]); for q in &t[s..e] { for p in q.p { for k in 0..3 { lo[k] = f64::min(lo[k], p[k]); hi[k] = f64::max(hi[k], p[k]); } } }
        let i = n.len(); n.push(N { lo, hi, a: s, b: e, leaf: true }); if e - s <= 6 { return i; }
        let k = (0..3).max_by(|&a, &b| (hi[a] - lo[a]).total_cmp(&(hi[b] - lo[b]))).unwrap(); let m = (s + e) / 2;
        t[s..e].select_nth_unstable_by(m - s, |a, b| (a.p[0][k] + a.p[1][k] + a.p[2][k]).total_cmp(&(b.p[0][k] + b.p[1][k] + b.p[2][k])));
        let a = Self::build(t, s, m, n); let b = Self::build(t, m, e, n); n[i].a = a; n[i].b = b; n[i].leaf = false; i
    }
    fn hit(&self, o: V, d: V, mut best: f64, any: bool) -> Option<(f64, usize, f64, f64)> {
        let inv = d.map(|x| 1.0 / if x.abs() < 1e-12 { 1e-12 } else { x }); let (mut st, mut sp, mut r) = ([0usize; 64], 1, None);
        while sp > 0 { sp -= 1; let n = &self.n[st[sp]]; let (mut a, mut b) = (0.0f64, best);
            for k in 0..3 { let (x, y) = ((n.lo[k] - o[k]) * inv[k], (n.hi[k] - o[k]) * inv[k]); a = a.max(x.min(y)); b = b.min(x.max(y)); } if a > b { continue; }
            if !n.leaf { st[sp] = n.a; st[sp + 1] = n.b; sp += 2; continue; }
            for i in n.a..n.b { let p = &self.t[i].p; let (e1, e2) = (sub(p[1], p[0]), sub(p[2], p[0])); let h = cross(d, e2); let q = dot(e1, h); if q.abs() < 1e-12 { continue; } let s = sub(o, p[0]); let u = dot(s, h) / q; if !(0.0..=1.0).contains(&u) { continue; } let c = cross(s, e1); let v = dot(d, c) / q; if v < 0.0 || u + v > 1.0 { continue; } let t = dot(e2, c) / q; if t > 1e-3 && t < best { best = t; r = Some((t, i, u, v)); if any { return r; } } } }
        r
    }
    /// az: 0 = from the front, 90 = from its left. px per mm. RGB, white floor and background
    pub fn shot(&self, az: f64, el: f64, w: usize, h: usize, s: f64, mid: f64, samples: usize, threads: usize) -> Vec<u8> {
        let (a, e) = (az.to_radians(), el.to_radians()); let back = [a.cos() * e.cos(), a.sin() * e.cos(), e.sin()]; let right = [-a.sin(), a.cos(), 0.0]; let up = cross(back, right);
        let l = unit([back[0] * 0.55 - right[0] * 0.65, back[1] * 0.55 - right[1] * 0.65, 0.95]); let next = AtomicUsize::new(0); let bg = 0.955; let aa = 3;
        let rows: Vec<(usize, Vec<u8>)> = std::thread::scope(|sc| { let hs: Vec<_> = (0..threads).map(|_| sc.spawn(|| { let mut out = vec![]; loop { let y = next.fetch_add(1, Ordering::Relaxed); if y >= h { return out; } let mut row = vec![];
            let mut seed = (y as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15); let mut rnd = || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed >> 11) as f64 / (1u64 << 53) as f64 };
            for x in 0..w { let mut c = [0.0; 3]; for ay in 0..aa { for ax in 0..aa {
                let (px, py) = ((x as f64 + (ax as f64 + 0.5) / aa as f64 - w as f64 / 2.0) / s, (h as f64 / 2.0 - y as f64 - (ay as f64 + 0.5) / aa as f64) / s);
                let o = [0, 1, 2].map(|k| right[k] * px + up[k] * py + back[k] * 4000.0 + if k == 2 { mid } else { 0.0 }); let d = back.map(|v| -v);
                let r = self.hit(o, d, 1e9, false); let floor = if d[2] < -1e-6 { -o[2] / d[2] } else { 1e9 };
                let (p, n, col, fl) = match r { Some((t, i, u, v)) if t < floor => { let q = &self.t[i]; let mut n = unit([0, 1, 2].map(|k| q.n[0][k] * (1.0 - u - v) + q.n[1][k] * u + q.n[2][k] * v)); let g = unit(cross(sub(q.p[1], q.p[0]), sub(q.p[2], q.p[0]))); let g = if dot(g, back) < 0.0 { g.map(|v| -v) } else { g }; if dot(n, g) < 0.0 { n = n.map(|v| -v); } ([0, 1, 2].map(|k| o[k] + d[k] * t + g[k] * 0.4), n, q.c, false) }
                    _ if floor < 1e8 => ([0, 1, 2].map(|k| o[k] + d[k] * floor + if k == 2 { 0.05 } else { 0.0 }), [0., 0., 1.], [bg; 3], true), _ => { for k in 0..3 { c[k] += bg; } continue; } };
                let (mut sky, mut lamp) = (0.0, 0.0); let t = if n[0].abs() > 0.7 { unit(cross(n, [0., 1., 0.])) } else { unit(cross(n, [1., 0., 0.])) }; let b = cross(n, t);
                for _ in 0..samples { let (r1, r2) = (rnd(), rnd() * std::f64::consts::TAU); let (sr, cz) = (r1.sqrt(), (1.0 - r1).sqrt()); let v = [0, 1, 2].map(|k| t[k] * sr * r2.cos() + b[k] * sr * r2.sin() + n[k] * cz);
                    let hit = self.hit(p, v, 1200.0, true).is_some(); sky += if hit { 0.18 } else { 0.72 + 0.28 * v[2] };
                    let j = unit([0, 1, 2].map(|k| l[k] + 0.35 * (rnd() - 0.5))); let nl = dot(n, j); if nl > 0.0 && self.hit(p, j, 1e9, true).is_none() { lamp += nl; } }
                let m = samples as f64; let (sky, lamp) = (sky / m, lamp / m);
                for k in 0..3 { c[k] += if fl { bg * (0.66 * sky / 0.907 + 0.34 * lamp / l[2]).min(1.0) } else { (col[k] * (0.62 * sky + 0.56 * lamp)).min(1.0) }; } } }
                for k in 0..3 { row.push(((c[k] / (aa * aa) as f64).clamp(0.0, 1.0).powf(1.0 / 1.25) * 255.0) as u8); } }
            out.push((y, row)); } })).collect(); hs.into_iter().flat_map(|h| h.join().unwrap()).collect() });
        let mut o = vec![0; w * h * 3]; for (y, r) in rows { o[y * w * 3..(y + 1) * w * 3].copy_from_slice(&r); } o
    }
}
