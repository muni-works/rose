// Brake plugs: can three amplifiers tell a good contact from an open one? Ground 2 has none: plus 1 + plus 2 - ground 1.
// Calculated, nothing measured. node contacts.ts
// The pulse is run through in time: pack behind its wires, nerv's four port diodes, capacitors, 80 us load by one channel or both, filter 47k + 330 pF. U20 reads plus 1, plus 2, ground 1, ground 1, plus 2,
// plus 1 and averages (audit). Every fixed error at its limit, all combinations.
const f = (x: number, d = 1) => x.toFixed(d)
const STEP = 2.85 / 4096, G = 50, SH = 2e-3, CS = 5e-12, CF = 330e-12, RF = 47e3   // CS: the converter's own 5 pF, from memory
const OFF = { p: 20e-6 + 30e-6 * 10, m: 150e-6 }                                    // V at the input: INA290's offset plus 30 uA through a fuse of 10 ohm against one of 0; INA180's offset
const FLOOR = { p: .025 / G, m: .005 / G }                                          // lowest output (TI, at most): a negative zero can't be seen, it reads as this
const GAIN = { p: .001, m: .01 }, SHT = Number(process.argv[2] ?? .013)   // shunt: 1 % plus 50 ppm/K over 60 K (Isabellenhuette BVR). node contacts.ts .05: as if it had drifted
type Sig = { t: number[], i: number[] }
const DT = 1e-7
const diode = (i: number) => .0286 * Math.log(1 + i / 4 / 2.6e-8) + .02 * i / 4    // nerv's diodes between port and brake bus, four side by side (assumed: 0.5 V at 1 A each). The motors' own capacitors are left out
const pulse = (Rp: number, Lp: number, n: number): Sig => {                         // current out of the pack, all contacts together; n = channels on
  const C = 1880e-6, esr = .01, i0 = 3e-3, t: number[] = [], i: number[] = []
  for (let k = 0, v = 50 - diode(i0), il = i0; k * DT < 5e-4; k++) {
    const on = k * DT < 80e-6, bus = (v / esr + il) / (1 / esr + (on ? n / 2.4 : 0))
    v += (bus - v) / esr / C * DT; il = Math.max(0, il + (50 - diode(il) - bus - il * Rp) / Lp * DT); t.push(k * DT); i.push(il) }
  return { t, i } }
const ORDER = [0, 1, 2, 2, 1, 0]
type Err = { e: number[], fl: number, g: number[] }                                 // per amplifier: zero error -1..1, floor 0..1, slope -1..1
const read = (s: Sig, part: number[], t0: number, gap: number, k: Err, order = ORDER, sub = false) => {
  const kind = ["p", "p", "m"] as const, zero = kind.map((q, n) => Math.max(k.e[n] * OFF[q], k.fl * FLOOR[q])), v = [...zero], sum = [0, 0, 0], cnt = [0, 0, 0]
  let last = 0, n = 0
  for (let j = 0; j < s.t.length && n < order.length; j++) {
    for (let c = 0; c < 3; c++) { const q = kind[c], x = Math.max(s.i[j] * part[c] * SH * (1 + k.g[c] * SHT) + k.e[c] * OFF[q], k.fl * FLOOR[q]) * (1 + k.g[c] * GAIN[q]); v[c] += (x - v[c]) / (RF * CF) * DT }
    if (s.t[j] >= t0 + n * gap) { const c = order[n]; v[c] = (v[c] * CF + last * CS) / (CF + CS); last = v[c]; sum[c] += v[c]; cnt[c]++; n++ } }
  return sum.map((x, c) => (x / cnt[c] - (sub ? zero[c] : 0)) * 1e3) }                                 // mV; sub = zero from right before the pulse taken off
const PM = [-1, 1], corners: Err[] = []
for (const a of PM) for (const b of PM) for (const c of PM) for (const fl of [0, 1]) for (const x of PM) for (const y of PM) for (const z of PM) corners.push({ e: [a, b, c], fl, g: [x, y, z] })
const Q = 2 * STEP / G * 1e3                                                        // mV: converter, 2 steps left after averaging (assumed)
const run = (s: Sig, part: number[], t0: number, gap: number, order = ORDER, sub = false) => {
  const r = { p1: [9, -9], p2: [9, -9], g1: [9, -9], g2: [9, -9], tot: [99, 0] }, put = (k: keyof typeof r, x: number) => { r[k][0] = Math.min(r[k][0], x); r[k][1] = Math.max(r[k][1], x) }
  for (const k of corners) { const [a, b, c] = read(s, part, t0, gap, k, order, sub)
    for (const q of PM) for (const w of PM) { const A = a + q * Q, B = b - q * Q, M = c + w * Q, T = A + B; put("p1", A / T); put("p2", B / T); put("g1", M / T); put("g2", 1 - M / T); put("tot", T / 2) } }
  return r }
const pct = (x: number[]) => `${f(x[0] * 100)} to ${f(x[1] * 100)} %`, weak = 1 / 2.1       // two paths 10 % apart: the weaker one carries 47.6 %
const line = (s: Sig, t0: number, gap: number, order = ORDER, sub = false) => {
  const good = run(s, [weak, 1 - weak, 1 - weak], t0, gap, order, sub), g1 = run(s, [weak, 1 - weak, weak], t0, gap, order, sub), op = run(s, [0, 1, 1], t0, gap, order, sub), og = run(s, [.5, .5, 0], t0, gap, order, sub)
  return `total ${f(good.tot[0])} to ${f(good.tot[1])} A | good at least: plus ${f(good.p1[0] * 100)}, ground 1 ${f(g1.g1[0] * 100)}, ground 2 ${f(good.g2[0] * 100)} % | open at most: plus ${f(op.p1[1] * 100)}, ground 1 ${f(og.g1[1] * 100)}, ground 2 ${f(op.g2[1] * 100)} %` }
const T0 = 110e-6, GAP = 1e-5
console.log("six readings 10 us apart, the first 110 us after the pulse began")
for (const n of [1, 2]) for (const [Rp, Lp] of [[.05, 1e-6], [.09, 2e-6], [.13, 4e-6]]) {
  const s = pulse(Rp, Lp, n), a = Math.round(T0 / DT), b = Math.round((T0 + 5 * GAP) / DT)
  console.log(`${n === 1 ? "one channel " : "both together"}, pack and wires ${Rp * 1e3} mohm, ${Lp * 1e6} uH: ${f(Math.max(...s.i))} A at the top, ${f(s.i[a])} to ${f(s.i[b])} A while reading (${f((s.i[b] - s.i[a]) / (5 * GAP) * 1e-6, 3)} A/us)`)
  console.log("   as it should be:         " + line(s, T0, GAP))
  if (n === 2) { console.log("   zero taken off:          " + line(s, T0, GAP, ORDER, true)); console.log("   read once, not backwards: " + line(s, T0, GAP, [0, 1, 2])) } }
const flat = (I: number): Sig => ({ t: Array.from({ length: 4000 }, (_, k) => k * DT), i: Array(4000).fill(I) })
console.log("\nsteady current, how low may the total be?")
for (const I of [3, 4, 5, 6, 9, 15]) { const s = flat(I), g = run(s, [weak, 1 - weak, 1 - weak], 1.5e-4, 1e-5), h = run(s, [weak, 1 - weak, weak], 1.5e-4, 1e-5), o = run(s, [0, 1, 1], 1.5e-4, 1e-5), og = run(s, [.5, .5, 0], 1.5e-4, 1e-5)
  console.log(`${I} A: good at least plus ${f(g.p1[0] * 100)}, ground 1 ${f(h.g1[0] * 100)}, ground 2 ${f(g.g2[0] * 100)} % | open at most plus ${f(o.p1[1] * 100)}, ground 1 ${f(og.g1[1] * 100)}, ground 2 ${f(o.g2[1] * 100)} % | total reads ${f(g.tot[0])} to ${f(g.tot[1])} A`) }
console.log()

const R = 2 * 8.2                                             // kohm
for (const U of [35, 50, 56]) console.log(`supply at ${U} V: ${f((U - .3 - 3) / R, 2)} mA, the amplifiers take at most ${f(.6 * 2 + .3, 2)}`)
console.log(`one 8.2k shorted at 93.6 V: ${f(90.6 / 8.2)} mA into D101 (15 allowed)`)
console.log(`through nerv's 2.35k during precharge it would cost ${f((50 / R + 50 / 94) * 2.35)} V, so it stays off then`)

// Does ONE contact carry a whole stop alone? Fall: 1,000 W at 52 V for 0.23 s, or the highest current for all of it
const I = 21, t = .23, W = (r: number) => I * I * r
console.log(`one contact alone, ${I} A for ${t} s: its 2 mohm take ${f(W(2e-3), 2)} W and ${f(W(2e-3) * t, 2)} J (WSK2512: 1 W lasting)`)
for (const mm of [1, 2]) console.log(`   wire ${mm} mm2, no heat out: +${f(I * I * t * 1.75e-8 / ((mm * 1e-6) ** 2 * 3.45e6), 1)} K`)
for (const r of [1e-3, 10e-3]) console.log(`   contact of ${r * 1e3} mohm: ${f(W(r), 1)} W, ${f(W(r) * t, 1)} J; in 1 g of brass (guess) +${f(W(r) * t / .38, 1)} K`)
