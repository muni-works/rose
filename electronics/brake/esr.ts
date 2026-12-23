// Can U20 tell worn or cold bus capacitors (0.165 ohm each) from good ones (0.033) in the 80 us self-test pulse? Calculated, nothing measured. node esr.ts
// Ports off, so nothing refills the bus. U20 sees it through 2x 499k / 36k and 1 nF. It reads before the pulse, at its end and 0.3 ms later.
const f = (x: number, d = 1) => x.toFixed(d), T = 80e-6, DIV = 36 / 1034, LSB = 2.85 / 4096, TAU = 1e-9 * 998e3 * 36e3 / 1034e3
const pulse = (caps: [number, number][], U: number, R: number, tau: number) => {          // caps: [F, ohm]; ceramics 7 uF behind 0.038 ohm
  const all = [...caps, [7e-6, .038] as [number, number]], v = all.map(() => U), dt = 2e-8
  let m = U, end = 0, amp = 0
  for (let t = 0; t < T + 3e-4; t += dt) {
    const on = t < T, g = all.reduce((s, c) => s + 1 / c[1], 0), bus = all.reduce((s, c, i) => s + v[i] / c[1], 0) / (g + (on ? 1 / R : 0))
    all.forEach((c, i) => { v[i] += (bus - v[i]) / c[1] / c[0] * dt }); m += (bus - m) / tau * dt
    if (on) { end = m; amp = bus / R } }
  return { end, after: m, amp } }
const estimate = (caps: [number, number][], U: number, R: number, k: { tau: number, step: number, cur: number }) => {
  const p = pulse(caps, U, R, TAU * k.tau), e = 1 - Math.exp(-T / TAU), st = k.step * LSB / DIV
  const sag = U - p.after - st, jump = p.after - p.end + 2 * st                            // each difference off by up to 4 steps
  return { ohm: (jump / e + sag * TAU / T) / (p.amp * k.cur), jump: p.after - p.end, sag: U - p.after, amp: p.amp } }
const four = (C: number, r: number) => Array(4).fill([C, r]) as [number, number][]
const range = (caps: (C: number) => [number, number][], n: number) => { let lo = 9, hi = 0
  for (const C of [470e-6 * .8, 470e-6 * 1.2]) for (const U of [44, 52]) for (const R of [2.2 / n, 2.7 / n]) for (const tau of [.85, 1.15]) for (const step of [-2, 2]) for (const cur of [.95, 1.05]) {
    const x = estimate(caps(C), U, R, { tau, step, cur }).ohm; lo = Math.min(lo, x); hi = Math.max(hi, x) }
  return [lo * 4, hi * 4] }
for (const N of [1, 2]) { console.log(N === 1 ? "one channel" : "\nboth channels together")
const nom = { tau: 1, step: 0, cur: 1 }
for (const [n, c] of [["four new, 0.033 each", (C: number) => four(C, .033)], ["four new at -10 C, 0.119", (C: number) => four(C, .119)], ["four at the limit, 0.165", (C: number) => four(C, .165)], ["four old at -10 C, 0.24", (C: number) => four(C, .24)],
  ["three new, one 0.165", (C: number) => [...four(C, .033).slice(1), [C, .165] as [number, number]]], ["three new, one open", (C: number) => four(C, .033).slice(1)]] as const) {
  const x = estimate(c(470e-6), 50, 2.45 / N, nom), [lo, hi] = range(c, N)
  console.log(`${n.padEnd(26)} jump ${f(x.jump, 2)} V = ${f(x.jump * DIV / LSB, 0)} steps, sag ${f(x.sag, 2)} V = ${f(x.sag * DIV / LSB, 0)} steps | U20 works out ${f(x.ohm * 4, 3)} ohm each, with all errors ${f(lo, 3)} to ${f(hi, 3)}`) } }

// One bad capacitor among three good ones (audit). Ports off.
// Three signs: the resistance of all four together, the sag against the value stored at the first start, and the slow rise afterwards: a bad one evens out late.
console.log("\none bad capacitor, three good")
const seen = (caps: [number, number][], U: number, R: number, tau: number) => {
  const all = [...caps, [7e-6, .038] as [number, number]], v = all.map(() => U), dt = 5e-8; let m = U, end = 0, amp = 0, early = 0, mid = 0
  for (let t = 0; t < 4e-3; t += dt) { const on = t < T, g = all.reduce((s, c) => s + 1 / c[1], 0), bus = all.reduce((s, c, i) => s + v[i] / c[1], 0) / (g + (on ? 1 / R : 0))
    all.forEach((c, i) => { v[i] += (bus - v[i]) / c[1] / c[0] * dt }); m += (bus - m) / tau * dt
    if (on) { end = m; amp = bus / R } if (t < T + 2e-4) early = m; if (t < T + 3e-4) mid = m }
  return { ohm: 4 * ((mid - end) / (1 - Math.exp(-T / TAU)) + (U - mid) * TAU / T) / amp, sag: U - mid, rise: m - early, amp } }
const E = 4 * LSB / DIV, LIM = .11                                                 // 4 steps on each difference
const worst = (r: number, cb: number, good: number, C: number, N: number) => {                // does every combination of errors show it?
  let ohm = 9, sag = 9, rise = 9
  for (const U of [44, 52]) for (const R of [2.2 / N, 2.7 / N]) for (const tau of [.85, 1.15]) { const c = (n: number, x: [number, number]) => [...Array(3).fill([C, good]), x] as [number, number][]
    const x = seen(c(3, [C * cb, r]), U, R, TAU * tau), ref = seen(c(3, [C, good]), U, R, TAU * tau)
    ohm = Math.min(ohm, x.ohm * .95 - 4 * 2 * E / x.amp); sag = Math.min(sag, x.sag - ref.sag * 1.1 - 2 * E); rise = Math.min(rise, x.rise - ref.rise - 2 * E) }
  return { ohm: ohm >= LIM, sag: sag > 0, rise: rise > 0 } }
for (const N of [1, 2]) for (const good of [.033, .1]) for (const cb of [1, .8, .5, .2, .05]) { const row = [.033, .1, .165, .25, .35, .5, .7, 1, 2, 5, 50].map(r => { const w = worst(r, cb, good, 470e-6 * 1.2, N); return `${r}:${w.ohm ? "R" : ""}${w.sag ? "S" : ""}${w.rise ? "L" : ""}${w.ohm || w.sag || w.rise ? "" : "-"}` })
  console.log(`${N === 1 ? "one channel " : "both"}, others ${good} ohm, bad one keeps ${cb * 100} % : ${row.join("  ")}`) }
console.log("R = resistance over the limit of 0.11, S = sag over the stored value (10 % + 4 steps), L = late rise, - = not surely seen. With every error at its limit")
