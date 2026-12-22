// Negotiated-congestion (PathFinder) grid router with exact clearance stamping.
use serde_json::{json, Value};
use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, HashSet}, fs};
const G: f64 = 0.05;
const RL: [usize; 6] = [0, 2, 4, 5, 6, 7];
const TW: f64 = 0.11; const WW: f64 = 0.30; const HW: f64 = 0.20; const VD: f64 = 0.35; const VH: f64 = 0.15; const EPS: f64 = 0.004;
type P = (f64, f64);
fn sd(p: P, a: P, b: P) -> f64 { let (dx, dy) = (b.0-a.0, b.1-a.1); let l = dx*dx+dy*dy;
  let t = if l > 0.0 { (((p.0-a.0)*dx+(p.1-a.1)*dy)/l).clamp(0.0,1.0) } else { 0.0 }; (p.0-a.0-t*dx).hypot(p.1-a.1-t*dy) }
struct Gr { w: usize, h: usize, x0: f64, y0: f64 }
impl Gr {
  fn near(&self, a: P, b: P, r: f64, f: &mut dyn FnMut(usize)) {
    let lo = |v: f64, o: f64| (((v-o)/G).floor().max(0.0)) as usize; let hi = |v: f64, o: f64, m: usize| (((v-o)/G).ceil().max(0.0) as usize).min(m-1);
    for y in lo(a.1.min(b.1)-r, self.y0)..=hi(a.1.max(b.1)+r, self.y0, self.h) { for x in lo(a.0.min(b.0)-r, self.x0)..=hi(a.0.max(b.0)+r, self.x0, self.w) {
      if sd(self.p(y*self.w+x), a, b) < r { f(y*self.w+x) } } } }
  fn p(&self, i: usize) -> P { (self.x0+(i%self.w) as f64*G, self.y0+(i/self.w) as f64*G) }
  fn fill(&self, rings: &[Vec<P>], f: &mut dyn FnMut(usize)) {
    let (mut a, mut b) = (f64::MAX, f64::MIN); for r in rings { for p in r { a = a.min(p.1); b = b.max(p.1) } }
    if a > b { return } let ya = ((a-self.y0)/G).ceil().max(0.0) as usize; let yb = (((b-self.y0)/G).floor().max(0.0) as usize).min(self.h-1);
    for y in ya..=yb { let yy = self.y0+y as f64*G; let mut xs = vec![];
      for r in rings { for i in 0..r.len() { let (p, q) = (r[i], r[(i+1)%r.len()]); if (p.1 <= yy) != (q.1 <= yy) { xs.push(p.0+(yy-p.1)/(q.1-p.1)*(q.0-p.0)) } } }
      xs.sort_by(|a,b| a.total_cmp(b));
      for c in xs.chunks(2) { if c.len() < 2 { continue } let s = ((c[0]-self.x0)/G).ceil().max(0.0) as usize; let e = ((c[1]-self.x0)/G).floor(); if e < 0.0 { continue }
        for x in s..=(e as usize).min(self.w-1) { f(y*self.w+x) } } } }
  fn poly(&self, rings: &[Vec<P>], r: f64, f: &mut dyn FnMut(usize)) { self.fill(rings, f); for q in rings { for i in 0..q.len() { self.near(q[i], q[(i+1)%q.len()], r, f) } } }
}
fn rings(v: &Value) -> Vec<Vec<P>> { v.as_array().unwrap().iter().map(|r| r.as_array().unwrap().iter().map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap())).collect()).collect() }
fn own(b: &mut i16, n: i16) { *b = if *b == 0 || *b == n { n } else { -1 } }
struct Net { wide: bool, hv: bool, name: String, id: i16, plane: bool, tn: Vec<String>, terms: Vec<Vec<u32>> }
#[derive(Default, Clone)] struct Rt { tracks: Vec<(usize, usize, usize)>, vias: Vec<usize>, st: [Vec<u32>; 2], ok: bool }
fn main() {
  let a: Vec<String> = std::env::args().collect(); let d: Value = serde_json::from_str(&fs::read_to_string(&a[1]).unwrap()).unwrap();
  let iters: usize = a[3].parse().unwrap(); let growth: f32 = a[4].parse().unwrap(); let in4: f32 = a[5].parse().unwrap(); let lim: u64 = a[6].parse().unwrap(); let t0 = std::time::Instant::now(); let bb: Vec<f64> = d["bbox"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
  let g = Gr { x0: (bb[0]/G).floor()*G, y0: (bb[1]/G).floor()*G, w: ((bb[2]-bb[0])/G) as usize+3, h: ((bb[3]-bb[1])/G) as usize+3 };
  let n2 = g.w*g.h; let nl = RL.len(); let li = |l: usize| RL.iter().position(|&x| x == l);
  let mut bt = vec![0i16; n2*nl]; let mut bv = vec![0i16; n2]; let mut bth = vec![0i16; n2*nl]; let mut bvh = vec![0i16; n2]; let mut btw = vec![0i16; n2*nl]; let mut vs = vec![0f32; n2]; let mut hardv = vec![false; n2]; let mut epok = vec![0i16; n2];
  for it in d["items"].as_array().unwrap() {
    let r = rings(&it["rings"]); let l = it["l"].as_u64().unwrap() as usize; let n = it["n"].as_i64().unwrap() as i16; let c = it["c"].as_f64().unwrap(); let k = it["k"].as_str().unwrap();
    if let Some(j) = li(l) { g.poly(&r, TW/2.0+c+EPS, &mut |i| own(&mut bt[j*n2+i], n)) }
    if let Some(j) = li(l) { g.poly(&r, WW/2.0+c+EPS, &mut |i| own(&mut btw[j*n2+i], n)) }
    if let Some(j) = li(l) { g.poly(&r, HW/2.0+0.2+EPS, &mut |i| own(&mut bth[j*n2+i], n)) } if k != "zone" { g.poly(&r, VD/2.0+0.2+EPS, &mut |i| own(&mut bvh[i], n)) }
    if k == "zone" { g.poly(&r, 0.2, &mut |i| vs[i] = 60.0) } else { g.poly(&r, VD/2.0+c+EPS, &mut |i| own(&mut bv[i], n)) }
    if k == "smd" { g.poly(&r, VD/2.0+0.05, &mut |i| hardv[i] = true) }
    if k == "ep" { let mut ins = HashSet::new(); g.fill(&r, &mut |i| { ins.insert(i); }); for q in &r { for m in 0..q.len() { g.near(q[m], q[(m+1)%q.len()], VD/2.0+0.02, &mut |i| { ins.remove(&i); }) } } for i in ins { epok[i] = n } }
  }
  for h in d["holes"].as_array().unwrap() { let p = (h[0].as_f64().unwrap(), h[1].as_f64().unwrap()); let q = (h[4].as_f64().unwrap(), h[5].as_f64().unwrap()); let r = h[2].as_f64().unwrap(); let n = h[3].as_i64().unwrap() as i16;
    for j in 0..nl { g.near(p, q, r+0.19+TW/2.0+EPS, &mut |i| { own(&mut bt[j*n2+i], n) }); g.near(p, q, r+0.19+HW/2.0+EPS, &mut |i| own(&mut bth[j*n2+i], n)); g.near(p, q, r+0.19+WW/2.0+EPS, &mut |i| own(&mut btw[j*n2+i], n)) }
    g.near(p, q, (r+VH/2.0+0.254+EPS).max(0.0), &mut |i| hardv[i] = true); g.near(p, q, r+0.19+VD/2.0+EPS, &mut |i| own(&mut bv[i], n)) }
  { let e = rings(&d["edge"]); let mut ins = vec![false; n2]; g.fill(&e, &mut |i| ins[i] = true);
    for i in 0..n2 { if !ins[i] { for j in 0..nl { bt[j*n2+i] = -1 } hardv[i] = true } }
    for q in &e { for m in 0..q.len() { let (s, t) = (q[m], q[(m+1)%q.len()]); for j in 0..nl { g.near(s, t, 0.3+TW/2.0+0.02, &mut |i| bt[j*n2+i] = -1) } g.near(s, t, 0.3+VD/2.0+0.02, &mut |i| hardv[i] = true) } } }
  if let Some(ks) = d["keep"].as_array() { for k in ks { let v: Vec<f64> = k.as_array().unwrap().iter().map(|z| z.as_f64().unwrap()).collect();
    for i in 0..n2 { let p = g.p(i); if p.0 > v[1] && p.0 < v[3] && p.1 > v[2] && p.1 < v[4] { if let Some(j) = li(v[0] as usize) { bt[j*n2+i] = -1 } hardv[i] = true } } } }
  for i in 0..n2*nl { if bt[i] == -1 { bth[i] = -1; btw[i] = -1 } }
  if in4 <= 0.0 { for i in 0..n2 { bt[2*n2+i] = -1; bth[2*n2+i] = -1; btw[2*n2+i] = -1 } }
  let mut dirty: Vec<bool> = vec![];
  let mut planes: HashMap<i16, Vec<bool>> = HashMap::new();
  for p in d["planes"].as_array().unwrap() { let id = p["n"].as_i64().unwrap() as i16; let mut m = vec![false; n2]; let r: Vec<_> = p["polys"].as_array().unwrap().iter().map(rings).collect();
    for q in &r { g.fill(q, &mut |i| m[i] = true) } for q in &r { for s in q { for k in 0..s.len() { g.near(s[k], s[(k+1)%s.len()], 0.12, &mut |i| m[i] = false) } } } planes.insert(id, m); }
  let mut nets: Vec<Net> = vec![];
  for n in d["nets"].as_array().unwrap() { let mut ts = vec![];
    for t in n["terms"].as_array().unwrap() { let mut s: HashSet<u32> = HashSet::new();
      for q in t["polys"].as_array().unwrap() { let l = q["l"].as_u64().unwrap() as usize; if let Some(j) = li(l) { let r = rings(&q["rings"]); let mut z = HashSet::new(); g.fill(&r, &mut |i| { z.insert(i as u32); });
        let full = z.clone(); for e in &r { for k in 0..e.len() { g.near(e[k], e[(k+1)%e.len()], 0.05, &mut |i| { z.remove(&(i as u32)); }) } } if z.is_empty() { z = full } for i in z { s.insert((j*n2) as u32+i); } } }
      if s.is_empty() { println!("WARN empty term {} {}", n["name"], t["name"]) } let mut v: Vec<u32> = s.into_iter().collect(); v.sort(); ts.push(v) }
    nets.push(Net { wide: n["wide"].as_bool().unwrap_or(false), hv: n["hv"].as_bool().unwrap_or(false), name: n["name"].as_str().unwrap().into(), id: n["id"].as_i64().unwrap() as i16, plane: n["plane"].as_bool().unwrap(), tn: n["terms"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap_or("?").to_string()).collect(), terms: ts }) }
  println!("grid {}x{} nets {}", g.w, g.h, nets.len());
  let disk = |r: f64| { let k = (r/G).ceil() as i32; let mut v = vec![]; for y in -k..=k { for x in -k..=k { if ((x*x+y*y) as f64).sqrt()*G < r { v.push((y, x)) } } } v };
  let (dtt, dtv, dvv) = (disk(TW+0.1+EPS), disk(TW/2.0+VD/2.0+0.1+EPS), disk(VD+0.1+EPS)); let dhh = (disk(HW/2.0+TW/2.0+0.2+EPS), disk(HW/2.0+VD/2.0+0.2+EPS), disk(VD+0.2+EPS)); let dww = (disk(WW/2.0+TW/2.0+0.1+EPS), disk(WW/2.0+VD/2.0+0.1+EPS), disk(VD+0.1+EPS)); let dself = disk(VH+0.254+EPS);
  let mut oc = vec![0u8; n2*nl]; let mut ov = vec![0u8; n2]; let mut ht = vec![0f32; n2*nl]; let mut hv = vec![0f32; n2];
  let mut rts: Vec<Rt> = vec![Rt::default(); nets.len()]; let mut sc: Vec<(Vec<f32>, Vec<u32>, Vec<u8>, Vec<f32>)> = (0..6).map(|_| (vec![f32::MAX; n2*nl], vec![u32::MAX; n2*nl], vec![0u8; n2*nl], vec![0f32; n2])).collect(); let mut rng = 88172645463325252u64; let mut best = usize::MAX;
  let mut pres = 0.6f32;
  for it in 0..iters {
    dirty.resize(nets.len(), true);
    let mut todo: Vec<usize> = (0..nets.len()).filter(|&ni| !(it > 3 && it % 12 != 0 && !dirty[ni])).collect();
    for k in (1..todo.len()).rev() { rng ^= rng<<13; rng ^= rng>>7; rng ^= rng<<17; todo.swap(k, (rng%(k as u64+1)) as usize) }
    if it == 0 { todo.sort_by_key(|&k| !nets[k].hv && !nets[k].wide) }
    let mut nd = 0; for ch in todo.chunks(6) { nd += ch.len(); if it == 0 && nd % 30 == 0 { println!("  {}/{} nets {}s", nd, todo.len(), t0.elapsed().as_secs()) }
      for &ni in ch { for &i in &rts[ni].st[0] { oc[i as usize] -= 1 } for &i in &rts[ni].st[1] { ov[i as usize] -= 1 } }
      let out: Vec<(usize, Rt)> = { let (nets, oc, ov, ht, hv, bt0, bv0, bth, bvh, btw, hardv, epok, planes, g, vs, dself, dtt0, dtv0, dvv0, dhh, dww) = (&nets, &oc, &ov, &ht, &hv, &bt, &bv, &bth, &bvh, &btw, &hardv, &epok, &planes, &g, &vs, &dself, &dtt, &dtv, &dvv, &dhh, &dww);
        std::thread::scope(|sp| { let hs: Vec<_> = ch.iter().zip(sc.iter_mut()).map(|(&ni, (gs, par, tg, df))| sp.spawn(move || { let nt = &nets[ni]; let id = nt.id; let (bt, bv) = if nt.hv { (bth, bvh) } else if nt.wide { (btw, bv0) } else { (bt0, bv0) };
      let tn0 = std::time::Instant::now(); let mut pops = 0usize;
      let mut rt = Rt { ok: true, ..Default::default() }; let mut tree: Vec<u32> = vec![]; let mut tb = (usize::MAX, 0usize, usize::MAX, 0usize); let pl = planes.get(&id); let mut left: Vec<usize> = (0..nt.terms.len()).collect(); let mut sv: HashSet<usize> = HashSet::new();
      if !nt.plane { let f = left.remove(0); for &c in &nt.terms[f] { tg[c as usize] = 1; tree.push(c); let c = c as usize%n2; let (y, x) = (c/g.w, c%g.w); tb = (tb.0.min(x), tb.1.max(x), tb.2.min(y), tb.3.max(y)) } }
      while !left.is_empty() {
        let t = if nt.plane { left[0] } else { let step = (tree.len()/400).max(1); let xy = |c: u32| { let c = c as usize%n2; ((c%g.w) as f32, (c/g.w) as f32) };
          *left.iter().min_by_key(|&&t| { let v = &nt.terms[t]; if v.is_empty() { return 0 } let p = xy(v[v.len()/2]); tree.iter().step_by(step).map(|&c| { let q = xy(c); (p.0-q.0).hypot(p.1-q.1) as u32 }).min().unwrap_or(0) }).unwrap() };
        let mut src: Vec<u32> = nt.terms[t].clone(); src.sort_unstable();
        if !nt.plane { df.fill(1e9); for &c in &tree { df[c as usize%n2] = 0.0 } let w = g.w;
          for y in 0..g.h { for x in 0..w { let i = y*w+x; let mut v = df[i]; if x > 0 { v = v.min(df[i-1]+1.0) } if y > 0 { v = v.min(df[i-w]+1.0); if x > 0 { v = v.min(df[i-w-1]+1.4142) } if x+1 < w { v = v.min(df[i-w+1]+1.4142) } } df[i] = v } }
          for y in (0..g.h).rev() { for x in (0..w).rev() { let i = y*w+x; let mut v = df[i]; if x+1 < w { v = v.min(df[i+1]+1.0) } if y+1 < g.h { v = v.min(df[i+w]+1.0); if x > 0 { v = v.min(df[i+w-1]+1.4142) } if x+1 < w { v = v.min(df[i+w+1]+1.4142) } } df[i] = v } } }
        let dfr: &Vec<f32> = df; let hf = |i: usize| -> f32 { if nt.plane { 0.0 } else { dfr[i]*1.5 } };
        let mut touched: Vec<usize> = vec![]; let mut pq: BinaryHeap<Reverse<(u32, u32, u32)>> = BinaryHeap::new(); let q = |f: f32| (f*64.0) as u32;
        for &c in &src { let c = c as usize; gs[c] = 0.0; par[c] = u32::MAX; touched.push(c); pq.push(Reverse((q(hf(c%n2)), 0, c as u32))) }
        let vok = |i: usize| (bv[i] == 0 || bv[i] == id) && (!hardv[i] || epok[i] == id) && !sv.contains(&i);
        let mut end = None;
        while let Some(Reverse((_, gc, c))) = pq.pop() { pops += 1; let c = c as usize; if gc > q(gs[c]) { continue } let (j, i) = (c/n2, c%n2); let gg = gs[c];
          if tg[c] == 1 { end = Some(c); break }
          if nt.plane && pl.unwrap()[i] && vok(i) && ov[i] == 0 { end = Some(c); break }
          let (y, x) = ((i/g.w) as i32, (i%g.w) as i32);
          for (dy, dx, w) in [(-1,0,1.0f32),(1,0,1.0),(0,-1,1.0),(0,1,1.0),(-1,-1,1.4142),(-1,1,1.4142),(1,-1,1.4142),(1,1,1.4142)] { let (yy, xx) = (y+dy, x+dx); if yy < 0 || xx < 0 || yy >= g.h as i32 || xx >= g.w as i32 { continue }
            let k = j*n2+yy as usize*g.w+xx as usize; if bt[k] != 0 && bt[k] != id { continue } let ng = gg+w*(if j == 2 { in4 } else { 1.0 })*(1.0+ht[k])*(1.0+pres*oc[k] as f32); if ng < gs[k]-0.001 { if gs[k] == f32::MAX { touched.push(k) } gs[k] = ng; par[k] = c as u32; pq.push(Reverse((q(ng+hf(k%n2)), q(ng), k as u32))) } }
          if vok(i) { let vc = (16.0+vs[i])*(1.0+hv[i])*(1.0+pres*ov[i] as f32); for j2 in 0..nl { if j2 == j { continue } let k = j2*n2+i; if bt[k] != 0 && bt[k] != id { continue } let ng = gg+vc; if ng < gs[k]-0.001 { if gs[k] == f32::MAX { touched.push(k) } gs[k] = ng; par[k] = c as u32; pq.push(Reverse((q(ng+hf(i)), q(ng), k as u32))) } } } }
        if let Some(e) = end { let mut path = vec![e]; let mut c = e; while par[c] != u32::MAX { c = par[c] as usize; path.push(c) }
          for w in path.windows(2) { if w[0]/n2 != w[1]/n2 { let v = w[0]%n2; rt.vias.push(v); let (y, x) = ((v/g.w) as i32, (v%g.w) as i32); for &(a, b) in dself { sv.insert(((y+a)*g.w as i32+x+b) as usize); } } else { rt.tracks.push((w[0]/n2, w[0]%n2, w[1]%n2)) } if !nt.plane { for z in [w[0], w[1]] { if tg[z] == 0 { tg[z] = 1; tree.push(z as u32); let c = z%n2; let (y, x) = (c/g.w, c%g.w); tb = (tb.0.min(x), tb.1.max(x), tb.2.min(y), tb.3.max(y)) } } } }
          if nt.plane { let v = e%n2; rt.vias.push(v); let (y, x) = ((v/g.w) as i32, (v%g.w) as i32); for &(a, b) in dself { sv.insert(((y+a)*g.w as i32+x+b) as usize); } }
          else { for &c in &nt.terms[t] { if tg[c as usize] == 0 { tg[c as usize] = 1; tree.push(c); let c = c as usize%n2; let (y, x) = (c/g.w, c%g.w); tb = (tb.0.min(x), tb.1.max(x), tb.2.min(y), tb.3.max(y)) } } } left.retain(|&z| z != t)
        } else { rt.ok = false; if it == 0 { println!("  NO PATH {} term {} {} (of {} left)", nt.name, t, nt.tn[t], left.len()) } left.retain(|&z| z != t); }
        for c in touched { gs[c] = f32::MAX; par[c] = u32::MAX }
      }
      if it == 0 && pops > 2_000_000 { println!("  slow {} terms {} pops {}k {:.0}s", nt.name, nt.terms.len(), pops/1000, tn0.elapsed().as_secs_f32()) }
      for &c in &tree { tg[c as usize] = 0 }
      // stamp
      let (dtt, dtv, dvv) = if nt.hv { (&dhh.0, &dhh.1, &dhh.2) } else if nt.wide { (&dww.0, &dww.1, &dww.2) } else { (dtt0, dtv0, dvv0) }; let (mut s0, mut s1) = (HashSet::new(), HashSet::new()); let mut nd: HashSet<(usize, usize)> = HashSet::new(); for &(l, p, q) in &rt.tracks { nd.insert((l, p)); nd.insert((l, q)); }
      let at = |i: usize, o: (i32, i32)| { let (y, x) = ((i/g.w) as i32+o.0, (i%g.w) as i32+o.1); if y < 0 || x < 0 || y >= g.h as i32 || x >= g.w as i32 { None } else { Some(y as usize*g.w+x as usize) } };
      for &(l, i) in &nd { for &o in dtt { if let Some(k) = at(i, o) { s0.insert((l*n2+k) as u32); } } for &o in dtv { if let Some(k) = at(i, o) { s1.insert(k as u32); } } }
      for &i in &rt.vias { for &o in dtv { if let Some(k) = at(i, o) { for l in 0..nl { s0.insert((l*n2+k) as u32); } } } for &o in dvv { if let Some(k) = at(i, o) { s1.insert(k as u32); } } }
      rt.st = [s0.into_iter().collect(), s1.into_iter().collect()]; (ni, rt) })).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() }) };
      for (ni, rt) in out { for &i in &rt.st[0] { oc[i as usize] += 1 } for &i in &rt.st[1] { ov[i as usize] += 1 } rts[ni] = rt; } }
    let mut cp: Vec<Value> = vec![]; let mut conf = 0; let mut bad = HashSet::new();
    for (ni, r) in rts.iter().enumerate() { let mut nd = HashSet::new(); for &(l, p, q) in &r.tracks { nd.insert(l*n2+p); nd.insert(l*n2+q); }
      for k in nd { if oc[k] > 1 { let p = g.p(k%n2); cp.push(json!([RL[k/n2], p.0, p.1, nets[ni].name])); conf += 1; ht[k] += 0.4; bad.insert(ni); } } for &v in &r.vias { if ov[v] > 1 { let p = g.p(v); cp.push(json!([9, p.0, p.1, nets[ni].name])); conf += 1; hv[v] += 0.8; bad.insert(ni); } } }
    if it%5==0 { println!("t {}s", t0.elapsed().as_secs()); }
    for i in 0..nets.len() { dirty[i] = bad.contains(&i) }
    let fail: Vec<&str> = rts.iter().zip(&nets).filter(|x| !x.0.ok).map(|x| x.1.name.as_str()).collect();
    println!("iter {} conflicts {} badnets {} {:?} nopath {} {:?}", it, conf, bad.len(), if bad.len()<25 { bad.iter().map(|&i| nets[i].name.as_str()).collect::<Vec<_>>() } else { vec![] }, fail.len(), fail);
    if conf < best { best = conf; let mut tr = vec![]; let mut vi = vec![];
      for (r, n) in rts.iter().zip(&nets) { // merge collinear runs
        let mut cur: Option<(usize, usize, usize, i64)> = None; for &(l, p, q) in &r.tracks { let dir = q as i64-p as i64; cur = match cur { Some((cl, s, e, cd)) if cl == l && e == p && cd == dir => Some((l, s, q, dir)), o => { if let Some((cl, s, e, _)) = o { let (a, b) = (g.p(s), g.p(e)); tr.push(json!({"l":RL[cl],"s":[a.0,a.1],"e":[b.0,b.1],"n":n.name})) } Some((l, p, q, dir)) } } }
        if let Some((cl, s, e, _)) = cur { let (a, b) = (g.p(s), g.p(e)); tr.push(json!({"l":RL[cl],"s":[a.0,a.1],"e":[b.0,b.1],"n":n.name})) }
        for &v in &r.vias { let p = g.p(v); vi.push(json!({"p":[p.0,p.1],"n":n.name})) } }
      fs::write(&a[2], json!({"tracks":tr,"vias":vi,"conflicts":conf,"cp":cp,"nopath":fail}).to_string()).unwrap(); }
    if conf == 0 || t0.elapsed().as_secs() > lim { break } pres = (pres*growth).min(200.0);
  }
}
