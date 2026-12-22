// Second, independent calculation of the bus peaks: written from brake.loon, not from chatter.ts. Searches corners instead of random sets,
// and counts from the first turn-on. Calculated, nothing measured. Run: node peaks.ts [seed] [tries per row] [row] [cable nH] [port uF]
// With a cable: the motors feed a capacitor at nerv's port, and only the cable (Lk, Rk 5 to 15 mohm, one way because of the port diode) leads to
// this board. The current already flows at the start. The peak is then counted at the port. Cable and capacitor values are assumed.
type P = { P: number, n: number, c: number, esr: number, Lw: number, Cb: number, rb: number, Rch: number[], Lc: number, on: number[], hy: number[], dly: number, cs: number, kr: number, kc: number, v0: number, Lk?: number, Rk?: number, Cm?: number }
const RT = 400e3, RB = 41675, RF = 9.1e6, VO = 12.09
export const sim = (p: P, T = 1.5e-3, h = 25e-9) => {
  const C = p.n * 470e-6 * p.c, esr = .033 / p.n * p.esr, L = p.Lw / p.n
  let vm = p.v0, ik2 = p.Lk ? p.P / p.v0 : 0, vc = p.v0, il = 0, vq = p.v0, v = p.v0, hi = 0, first = 0, lo = 99, sw = 0
  const ic = [0, 0], G = 1 / RT + 1 / RB + 1 / RF
  // per decider: vs = sense pin, vk = voltage across the 22p, out, pending
  const d = [0, 1, 2, 3].map(i => ({ s: p.v0 / RT / G, k: 0, o: 0, w: 0, at: 1, sw: 0 }))
  const hold = [-1, -1], y = [0, 0]
  for (let t = 0; t < T; t += h) {
    d.forEach((q, i) => {
      const vo = q.o ? VO : 0
      const ik = (vo - q.s - q.k) / (1.3e6 * p.kr); q.k += ik * h / (22e-12 * p.kc)
      q.s += (v / RT + vo / RF + ik - q.s * G) * h / (100e-12 * p.cs)
      // thresholds on the pin, from the quiet bus voltage where it switches
      const up = p.on[i] / RT / G, dn = (p.on[i] - p.hy[i]) / RT / G + VO / RF / G
      const w = q.s > up ? 1 : q.s < dn ? 0 : q.w
      if (w !== q.w) { q.w = w; q.at = t + p.dly + (i % 2 ? 0 : w ? 1.5e-6 : 0) }
      if (t >= q.at) q.o = q.w })
    let out = 0
    for (let c = 0; c < 2; c++) { if (p.Rch[c] > 1e6) continue
      if (d[2 * c].o) hold[c] = t + 1.3e-3
      const g = hold[c] > t && d[2 * c + 1].o ? 1 : 0; if (g !== y[c]) { y[c] = g; sw++ }
      if (g) { ic[c] += (v - p.Rch[c] * ic[c]) / p.Lc * h; out += ic[c] } else ic[c] = Math.max(0, ic[c] - (1.4 + p.Rch[c] * ic[c]) / p.Lc * h) }
    let im = p.P / Math.max(45, p.Lk ? vm : v)
    if (p.Lk) { ik2 = Math.max(0, ik2 + (vm - v - p.Rk! * ik2) / p.Lk * h); vm += (im - ik2) / p.Cm! * h; im = ik2 }
    v = vq + (im - il - out) * p.rb; vq += (v - vq) / p.rb / p.Cb * h
    il += (v - vc - esr * il) / L * h; vc += il / C * h
    const top = p.Lk ? Math.max(v, vm) : v
    if (top > hi) hi = top; if (t < .3e-3 && top > first) first = top; if (t > .3e-3 && v < lo) lo = v }
  return { hi, first, lo, kHz: sw / 2 / p.Rch.filter(r => r < 1e6).length / T / 1e3 } }
if (process.argv[1]?.endsWith("peaks.ts")) {
  let seed = Number(process.argv[2] ?? 1); const N = Number(process.argv[3] ?? 700), u = () => (seed = seed * 16807 % 2147483647) / 2147483647
  const pick = (a: number, b: number) => { const q = u(); return q < .35 ? a : q < .7 ? b : a + (b - a) * u() }
  const rows: [string, number, number, number, number, number[]][] = [ // name, capacitors, resistance factor low/high, capacity low, choke uH, capacitance high
    ["four, new, 20 C", 4, .7, 1.2, .8, [.7, 1.2]], ["four, old, -10 C", 4, 3.6, 8.8, .8, [.7, 1.2]], ["one open, old, -10 C", 3, 3.6, 8.8, .8, [.7, 1.2]],
    ["one open, old, -10 C, capacity -45 %", 3, 3.6, 8.8, .55, [.7, 1.2]], ["one open, old, -10 C, choke 0.2-0.25 uH", 3, 3.6, 8.8, .8, [.2, .25]], ["four, new, 20 C, choke 0.2-0.25 uH", 4, .7, 1.2, .8, [.2, .25]]]
  const make: ((p: P, r: typeof rows[0]) => void)[] = [
    p => { p.P = pick(200, 1000) }, (p, r) => { p.c = pick(r[4], 1.2) }, (p, r) => { p.esr = pick(r[2], r[3]) }, p => { p.Lw = pick(20e-9, 60e-9) }, p => { p.Cb = pick(5e-6, 10e-6) },
    p => { p.rb = pick(.05, .065) }, p => { p.Rch = [pick(2.12, 2.87) + .06, u() < .4 ? 1e9 : pick(2.12, 2.87) + .06] }, (p, r) => { p.Lc = pick(r[5][0], r[5][1]) * 1e-6 },
    p => { p.on = [0, 0, 0, 0].map(() => pick(52.76, 53.81)) }, p => { p.hy = [0, 0, 0, 0].map(() => pick(.45, .8)) }, p => { p.dly = pick(.6e-6, 1.6e-6) }, p => { p.cs = pick(.93, 1.12) }, p => { p.kr = pick(.98, 1.02) }, p => { p.kc = pick(.92, 1.08) }, p => { p.v0 = pick(46, 51.5) }]
  const nH = Number(process.argv[5] ?? 0), uF = Number(process.argv[6] ?? 2.2)
  if (nH) make.push(p => { p.Lk = nH * 1e-9; p.Cm = uF * 1e-6 }, p => { p.Rk = pick(.005, .015) })
  const only = process.argv[4]
  rows.forEach((r, no) => { if (only && Number(only) !== no) return
    let best: P | undefined, top = 0, f = 0, ft = 0, lo = 99
    for (let i = 0; i < N; i++) { const p = (i < N * .4 || !best ? {} : structuredClone(best)) as P; p.n = r[1]
      if (i < N * .4 || !best) make.forEach(m => m(p, r)); else for (let k = 0; k < 1 + (i % 3); k++) make[Math.floor(u() * make.length)](p, r)
      const x = sim(p); f = Math.max(f, x.kHz); ft = Math.max(ft, x.first); lo = Math.min(lo, x.lo); if (x.hi > top) { top = x.hi; best = p } }
    console.log(`${r[0].padEnd(42)} bus up to ${top.toFixed(1)} V, ports ${(top + .75).toFixed(1)} V | first 0.3 ms ${(ft).toFixed(1)} V | down to ${lo.toFixed(1)} V | up to ${f.toFixed(0)} kHz | ${JSON.stringify(best, (k, v) => typeof v === "number" ? Number(v.toPrecision(3)) : v)}`) }) }
