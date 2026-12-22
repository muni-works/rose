// Mesh check for exported STLs: open edges, non-manifold edges, separate bodies, sealed voids.
// `vcad eval-json` reports a part as ok even when its mesh has open edges, so run this on exports.
//   rustc --edition 2021 -O tools/stlcheck.rs -o /tmp/stlcheck && /tmp/stlcheck part.stl ...
// Every kywy part should be one closed body. Exits 1 if any file is not. Binary STL only.
use std::collections::HashMap;

type P = [f32; 3];

fn find(par: &mut [usize], mut x: usize) -> usize {
    while par[x] != x {
        par[x] = par[par[x]];
        x = par[x];
    }
    x
}

fn check(path: &str) -> Result<bool, String> {
    let b = std::fs::read(path).map_err(|e| e.to_string())?;
    if b.len() < 84 {
        return Err("too short for a binary STL".into());
    }
    let n = u32::from_le_bytes(b[80..84].try_into().unwrap()) as usize;
    if n == 0 || b.len() != 84 + 50 * n {
        return Err("empty, or not a binary STL".into());
    }
    let f = |o: usize| f32::from_le_bytes(b[o..o + 4].try_into().unwrap()) + 0.0; // -0 -> 0

    let mut ids: HashMap<[u32; 3], usize> = HashMap::new();
    let mut par: Vec<usize> = vec![];
    let mut edges: HashMap<(usize, usize), (u32, u32)> = HashMap::new();
    let mut tris: Vec<(usize, f64)> = vec![];
    for t in 0..n {
        let v: Vec<P> = (0..3)
            .map(|j| {
                let o = 96 + 50 * t + 12 * j;
                [f(o), f(o + 4), f(o + 8)]
            })
            .collect();
        let i: Vec<usize> = v
            .iter()
            .map(|p| {
                let next = par.len();
                let id = *ids.entry(p.map(f32::to_bits)).or_insert(next);
                if id == next {
                    par.push(next);
                }
                id
            })
            .collect();
        let [a, c, d] = [v[0], v[1], v[2]].map(|p| p.map(f64::from));
        let vol = (a[0] * (c[1] * d[2] - c[2] * d[1]) - a[1] * (c[0] * d[2] - c[2] * d[0])
            + a[2] * (c[0] * d[1] - c[1] * d[0]))
            / 6.0;
        tris.push((i[0], vol));
        if i[0] == i[1] || i[1] == i[2] || i[0] == i[2] {
            continue;
        }
        for j in 0..3 {
            let (x, y) = (i[j], i[(j + 1) % 3]);
            let (rx, ry) = (find(&mut par, x), find(&mut par, y));
            par[rx] = ry;
            let e = edges.entry((x.min(y), x.max(y))).or_default();
            if x < y { e.0 += 1 } else { e.1 += 1 }
        }
    }
    let open = edges.values().filter(|e| e.0 + e.1 == 1).count();
    let nonman = edges.values().filter(|e| e.0 + e.1 > 2).count();
    let flipped = edges.values().filter(|e| e.0 + e.1 == 2 && e.0 != 1).count();
    // Inward-facing closed surfaces have negative volume: they are voids, not bodies.
    let mut vols: HashMap<usize, f64> = HashMap::new();
    for (i, v) in &tris {
        *vols.entry(find(&mut par, *i)).or_default() += v;
    }
    let bodies = vols.values().filter(|v| **v > 0.0).count();
    let voids = vols.values().filter(|v| **v < 0.0).count();
    let ok = open == 0 && nonman == 0 && flipped == 0 && bodies == 1 && voids == 0;
    println!(
        "{} {path}: open {open}, non-manifold {nonman}, flipped {flipped}, bodies {bodies}, voids {voids}, {:.2} cm3",
        if ok { "ok  " } else { "FAIL" },
        tris.iter().map(|t| t.1).sum::<f64>() / 1000.0
    );
    Ok(ok)
}

fn main() {
    let files: Vec<String> = std::env::args().skip(1).collect();
    let mut ok = !files.is_empty();
    if !ok {
        eprintln!("usage: stlcheck part.stl ...");
    }
    for p in &files {
        ok &= check(p).unwrap_or_else(|e| {
            println!("FAIL {p}: {e}");
            false
        });
    }
    std::process::exit(if ok { 0 } else { 1 });
}
