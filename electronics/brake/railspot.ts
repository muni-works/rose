// How hot does the inside of the left rail get right behind a brake resistor, where the pack's two wires go up? Calculated, nothing measured. node railspot.ts
// Rail 90 x 122 x 3.2 mm aluminium (rose, a4d98487), starts at 50 C, gives nothing away. Four tight plates 32 x 28 mm, places ASSUMED: x -17 and 17, z 147 and 181.
// The heat goes straight into the rail under the plate, no delay in plate or grease: pessimistic. Aluminium 150 W/mK (assumed, typical for 6061 it's 167).
const h = 2e-3, NX = 45, NZ = 61, th = 3.2e-3, rc = 2.43e6, k = 150, C = rc * h * h * th, dt = .01, g = k * th * dt / C
const x = (i: number) => -45 + 2 * i, z = (j: number) => 85 + 2 * j, PL = [[-17, 147], [17, 147], [-17, 181], [17, 181]]
const cells = PL.map(([a, b]) => { const s: number[] = []; for (let j = 0; j < NZ; j++) for (let i = 0; i < NX; i++) if (Math.abs(x(i) - a) <= 16 && Math.abs(z(j) - b) <= 14) s.push(j * NX + i); return s })
type P = { t: number, d: number, J: number[] }
const run = (ps: P[], end: number, log?: number[]) => { let T = new Float64Array(NX * NZ).fill(50), hot = 0, wire = 0, over60 = 0, over70 = 0
  for (let t = 0; t < end; t += dt) { const N = T.slice()
    for (let j = 0; j < NZ; j++) for (let i = 0; i < NX; i++) { const q = j * NX + i, c = T[q]; N[q] += g * ((i ? T[q - 1] - c : 0) + (i < NX - 1 ? T[q + 1] - c : 0) + (j ? T[q - NX] - c : 0) + (j < NZ - 1 ? T[q + NX] - c : 0)) }
    for (const p of ps) if (t >= p.t && t < p.t + p.d) p.J.forEach((J, n) => { for (const q of cells[n]) N[q] += J * dt / p.d / cells[n].length / C })
    T = N; let w = 0; for (let j = 0; j < NZ; j++) for (let i = 0; i < NX; i++) { const v = T[j * NX + i]; if (v > hot) hot = v; if (x(i) >= -24 && x(i) <= -16 && z(j) >= 108 && z(j) <= 150 && v > w) w = v }
    log?.push(w); wire = Math.max(wire, w); if (w > 60) over60 += dt; if (w > 70) over70 += dt }
  return `behind the wires at most ${wire.toFixed(0)} C (over 70 C for ${over70.toFixed(1)} s), hottest spot ${hot.toFixed(0)} C, whole rail in the end ${(T.reduce((a, b) => a + b) / T.length).toFixed(0)} C` }
const falls = [0, 30, 60, 90, 120].map((t) => ({ t, d: .23, J: [42.5, 42.5, 42.5, 42.5] })), T0 = 121
console.log("5 falls, 170 J each, 30 s apart:                      " + run(falls, 150))
for (const [n, J] of [["touch at the far end, X stuck on, 0.89 s (490 J each in two)", [490, 490, 0, 0]], ["touch in the middle (1,010 J in the plate at the wires)", [1010, 190, 0, 0]], ["touch at 1/4 (1,770 J there)", [1770, 130, 0, 0]]] as [string, number[]][]) {
  console.log(n + ": " + run([{ t: 0, d: .89, J }], 60)); console.log("   the same 1 s after the 5th fall: " + run([...falls, { t: T0, d: .89, J }], T0 + 60)) }

// The same worst case (1/4, after 5 falls) seen from the wires, the plug and the pack. Audit's question, 2026-12-23. The hottest spot counts as an endless plate: pessimistic.
// Rail, 1 mm of mica pressed flat on it (0.3 W/mK, assumed), still air and radiation, then layers of 0.25 mm. Nothing leaves at the back. Rail gives nothing away either.
const log: number[] = []; run([...falls, { t: T0, d: .89, J: [1770, 130, 0, 0] }], T0 + 300, log); const from = Math.round(T0 / dt)
type L = { n: number, k: number, rc: number, back: number }   // n layers of 0.25 mm, conductivity, heat capacity per m3, what's behind them in J/m2K (copper)
const behind = (mica: boolean, gap: number, l: L, start: number) => { const d = .25e-3, M = 4, m = new Array(M).fill(60), w = new Array(l.n).fill(start); let cu = start, top = start, ct = start, mt = 60
  const sub = 2, e = dt / sub, km = .3, cm = 2.1e3 * 880
  for (let q = from; q < log.length; q++) for (let u = 0; u < sub; u++) { const R = log[q], face = mica ? m[M - 1] : R
    const a = (.03 / gap) * (face - w[0]) + .9 * 5.67e-8 * ((face + 273) ** 4 - (w[0] + 273) ** 4)
    if (mica) { const f = [km / (d / 2) * (R - m[0])]; for (let i = 1; i < M; i++) f.push(km / d * (m[i - 1] - m[i])); f.push(a); for (let i = 0; i < M; i++) m[i] += (f[i] - f[i + 1]) * e / (cm * d) }
    const g = [a]; for (let i = 1; i < l.n; i++) g.push(l.k / d * (w[i - 1] - w[i])); g.push(l.back ? l.k / (d / 2) * (w[l.n - 1] - cu) : 0)
    for (let i = 0; i < l.n; i++) w[i] += (g[i] - g[i + 1]) * e / (l.rc * d); if (l.back) cu += g[l.n] * e / l.back
    top = Math.max(top, w[0]); ct = Math.max(ct, cu); if (mica) mt = Math.max(mt, m[M - 1]) }
  return `surface ${top.toFixed(0)} C${l.back ? `, copper ${ct.toFixed(0)} C` : ""}${mica ? `, mica's outside ${mt.toFixed(0)} C` : ""}` }
const hold = (c: number) => (log.slice(from).filter((v) => v > c).length * dt).toFixed(1)
console.log(`\nWorst case, rail's spot over 200 C for ${hold(200)} s, over 150 C for ${hold(150)} s, over 100 C for ${hold(100)} s`)
// wire: 5.3 mm2 copper under 1 mm of silicone, 4.6 mm outside, assumed. Starts at 65 C, warm from its own current. Plug: solid plastic. Pack: 1 mm of plastic, insulated behind
const wire: L = { n: 4, k: .25, rc: 1.6e6, back: 5.3e-6 * 8960 * 385 / 4.6e-3 }, plug: L = { n: 24, k: .2, rc: 1.7e6, back: 0 }, pack: L = { n: 4, k: .2, rc: 1.7e6, back: 0 }
for (const [n, mica, gap, l, st] of [["wire, mica and 3 mm of air", true, 3e-3, wire, 65], ["wire, mica and 1 mm", true, 1e-3, wire, 65], ["wire, 1.7 mm, no mica", false, 1.7e-3, wire, 65], ["wire touching the mica (0.1 mm)", true, 1e-4, wire, 65], ["plug, mica and 3 mm", true, 3e-3, plug, 60], ["plug, mica and 0.7 mm (as placed now)", true, .7e-3, plug, 60], ["pack's side, 20 mm, no mica", false, 20e-3, pack, 55]] as [string, boolean, number, L, number][]) console.log(`${n}, from ${st} C: ${behind(mica, gap, l, st)}`)
