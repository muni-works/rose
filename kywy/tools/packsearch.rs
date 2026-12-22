// Exhaustive packing search: can these boxes share the egg with the solids exported from Loon?
//   vcad export loon/pack-inside.loon /tmp/in.stl && vcad export loon/pack-solids.loon /tmp/solids.stl
//   rustc --edition 2021 -O tools/packsearch.rs -o /tmp/packsearch
//   /tmp/packsearch --step 4 --clear 2 --in /tmp/in.stl --not /tmp/solids.stl --item battery=96,88,37 ...
// Voxelises the STLs at 2 mm, then tries every axis-aligned rotation and grid position of each item.
// --clear is the gap kept to every solid. Sizes round to the nearest voxel, so confirm a hit with
// vcad booleans. Prints per-item position counts, then a layout or "NO LAYOUT".
type V3 = [f64; 3];
const H: f64 = 2.0;

struct Grid { o: V3, d: [usize; 3] }
impl Grid {
    fn id(&self, x: usize, y: usize, z: usize) -> usize { (z * self.d[1] + y) * self.d[0] + x }
}

fn load(p: &str) -> Vec<[V3; 3]> {
    let b = std::fs::read(p).unwrap_or_else(|e| panic!("{p}: {e}"));
    let n = u32::from_le_bytes(b[80..84].try_into().unwrap()) as usize;
    let f = |o: usize| f32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as f64;
    (0..n).map(|t| [0, 1, 2].map(|j| [0, 1, 2].map(|k| f(96 + 50 * t + 12 * j + 4 * k)))).collect()
}

fn voxelise(g: &Grid, tris: &[[V3; 3]]) -> Vec<bool> {
    // Signed crossings, so overlapping solids in one STL still count as solid.
    let mut cols: Vec<Vec<(f64, i32)>> = vec![vec![]; g.d[0] * g.d[1]];
    for [p, q, w] in tris {
        let den = (q[1] - w[1]) * (p[0] - w[0]) + (w[0] - q[0]) * (p[1] - w[1]);
        if den.abs() < 1e-12 { continue; }
        let r = |k: usize| {
            let (a, b) = (p[k].min(q[k]).min(w[k]), p[k].max(q[k]).max(w[k]));
            ((((a - g.o[k]) / H).floor().max(0.0)) as usize, (((b - g.o[k]) / H).ceil().max(0.0) as usize).min(g.d[k] - 1))
        };
        let ((x0, x1), (y0, y1)) = (r(0), r(1));
        for y in y0..=y1 { for x in x0..=x1 {
            let (px, py) = (g.o[0] + x as f64 * H + 0.0137, g.o[1] + y as f64 * H + 0.0071);
            let a = ((q[1] - w[1]) * (px - w[0]) + (w[0] - q[0]) * (py - w[1])) / den;
            let c = ((w[1] - p[1]) * (px - w[0]) + (p[0] - w[0]) * (py - w[1])) / den;
            if a >= 0.0 && c >= 0.0 && a + c <= 1.0 { cols[y * g.d[0] + x].push((a * p[2] + c * q[2] + (1.0 - a - c) * w[2], if den > 0.0 { -1 } else { 1 })); }
        } }
    }
    let mut s = vec![false; g.d[0] * g.d[1] * g.d[2]];
    for y in 0..g.d[1] { for x in 0..g.d[0] {
        let c = &mut cols[y * g.d[0] + x];
        c.sort_by(|a, b| a.0.total_cmp(&b.0));
        for z in 0..g.d[2] {
            let h = g.o[2] + z as f64 * H;
            s[g.id(x, y, z)] = c.iter().take_while(|t| t.0 <= h).map(|t| t.1).sum::<i32>() > 0;
        }
    } }
    s
}

#[derive(Clone, Copy)]
struct B { lo: [usize; 3], n: [usize; 3] }
fn hit(a: &B, b: &B) -> bool { (0..3).all(|k| a.lo[k] < b.lo[k] + b.n[k] && b.lo[k] < a.lo[k] + a.n[k]) }

fn place(items: &[(String, Vec<B>)], done: &mut Vec<B>) -> bool {
    let Some((_, ps)) = items.get(done.len()) else { return true };
    for p in ps {
        if done.iter().any(|q| hit(p, q)) { continue; }
        done.push(*p);
        if place(items, done) { return true; }
        done.pop();
    }
    false
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (mut step, mut clear, mut inside, mut nots, mut items) = (4.0, 2.0, String::new(), vec![], vec![]);
    let mut i = 0;
    while i + 1 < a.len() {
        let v = a[i + 1].clone();
        match a[i].as_str() {
            "--step" => step = v.parse().unwrap(),
            "--clear" => clear = v.parse().unwrap(),
            "--in" => inside = v,
            "--not" => nots.push(v),
            "--item" => {
                let (n, d) = v.split_once('=').expect("name=a,b,c");
                let d: Vec<f64> = d.split(',').map(|x| x.parse().unwrap()).collect();
                items.push((n.to_string(), [d[0], d[1], d[2]]));
            }
            o => panic!("unknown option {o}"),
        }
        i += 2;
    }
    let shell = load(&inside);
    let (mut lo, mut hi) = ([1e9f64; 3], [-1e9f64; 3]);
    for v in shell.iter().flatten() { for k in 0..3 { lo[k] = lo[k].min(v[k]); hi[k] = hi[k].max(v[k]); } }
    let pad = (clear / H).ceil() as usize + 1;
    let g = Grid {
        o: [0, 1, 2].map(|k| lo[k] - pad as f64 * H),
        d: [0, 1, 2].map(|k| ((hi[k] - lo[k]) / H).ceil() as usize + 2 * pad),
    };
    let mut bad: Vec<bool> = voxelise(&g, &shell).iter().map(|v| !v).collect();
    for n in &nots { for (b, v) in bad.iter_mut().zip(voxelise(&g, &load(n))) { *b |= v; } }
    let c = (clear / H).round() as i64;
    let grown: Vec<bool> = if c == 0 { bad } else {
        let mut out = bad.clone();
        for z in 0..g.d[2] { for y in 0..g.d[1] { for x in 0..g.d[0] {
            if !bad[g.id(x, y, z)] { continue; }
            for dz in -c..=c { for dy in -c..=c { for dx in -c..=c {
                if dx * dx + dy * dy + dz * dz > c * c { continue; }
                let q = [x as i64 + dx, y as i64 + dy, z as i64 + dz];
                if (0..3).all(|k| q[k] >= 0 && q[k] < g.d[k] as i64) { out[g.id(q[0] as usize, q[1] as usize, q[2] as usize)] = true; }
            } } }
        } } }
        out
    };
    println!("free volume {:.0} cm3", grown.iter().filter(|b| !**b).count() as f64 * H * H * H / 1000.0);
    // Summed volume table, for constant-time "is this box all free".
    let e = [g.d[0] + 1, g.d[1] + 1, g.d[2] + 1];
    let at = |x: usize, y: usize, z: usize| (z * e[1] + y) * e[0] + x;
    let mut s = vec![0i64; e[0] * e[1] * e[2]];
    for z in 1..e[2] { for y in 1..e[1] { for x in 1..e[0] {
        s[at(x, y, z)] = grown[g.id(x - 1, y - 1, z - 1)] as i64 + s[at(x - 1, y, z)] + s[at(x, y - 1, z)] + s[at(x, y, z - 1)]
            - s[at(x - 1, y - 1, z)] - s[at(x - 1, y, z - 1)] - s[at(x, y - 1, z - 1)] + s[at(x - 1, y - 1, z - 1)];
    } } }
    let st = ((step / H).round() as usize).max(1);
    let mut sets: Vec<(String, Vec<B>)> = vec![];
    for (name, d) in &items {
        let mut ps = vec![];
        let mut seen: Vec<[usize; 3]> = vec![];
        for p in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            let n = p.map(|k| (d[k] / H).round() as usize);
            if seen.contains(&n) || (0..3).any(|k| n[k] >= g.d[k]) { continue; }
            seen.push(n);
            for z in (0..=g.d[2] - n[2]).step_by(st) { for y in (0..=g.d[1] - n[1]).step_by(st) { for x in (0..=g.d[0] - n[0]).step_by(st) {
                let (x1, y1, z1) = (x + n[0], y + n[1], z + n[2]);
                let t = s[at(x1, y1, z1)] - s[at(x, y1, z1)] - s[at(x1, y, z1)] - s[at(x1, y1, z)] + s[at(x, y, z1)] + s[at(x, y1, z)] + s[at(x1, y, z)] - s[at(x, y, z)];
                if t == 0 { ps.push(B { lo: [x, y, z], n }); }
            } } }
        }
        println!("{name}: {} positions", ps.len());
        sets.push((name.clone(), ps));
    }
    sets.sort_by_key(|x| x.1.len());
    let mut done = vec![];
    if sets.iter().all(|x| !x.1.is_empty()) && place(&sets, &mut done) {
        println!("LAYOUT");
        for ((name, _), b) in sets.iter().zip(&done) {
            let ctr = [0, 1, 2].map(|k| g.o[k] + (b.lo[k] as f64 + b.n[k] as f64 / 2.0 - 0.5) * H);
            println!("  {name}: {:?} at {:.1} {:.1} {:.1}", b.n.map(|v| v as f64 * H), ctr[0], ctr[1], ctr[2]);
        }
    } else {
        println!("NO LAYOUT");
        std::process::exit(1);
    }
}
