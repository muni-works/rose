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
const range = (caps: (C: number) => [number, number][]) => { let lo = 9, hi = 0
  for (const C of [470e-6 * .8, 470e-6 * 1.2]) for (const U of [44, 52]) for (const R of [2.2, 2.7]) for (const tau of [.85, 1.15]) for (const step of [-2, 2]) for (const cur of [.95, 1.05]) {
    const x = estimate(caps(C), U, R, { tau, step, cur }).ohm; lo = Math.min(lo, x); hi = Math.max(hi, x) }
  return [lo * 4, hi * 4] }
const nom = { tau: 1, step: 0, cur: 1 }
for (const [n, c] of [["four new, 0.033 each", (C: number) => four(C, .033)], ["four new at -10 C, 0.119", (C: number) => four(C, .119)], ["four at the limit, 0.165", (C: number) => four(C, .165)], ["four old at -10 C, 0.24", (C: number) => four(C, .24)],
  ["three new, one 0.165", (C: number) => [...four(C, .033).slice(1), [C, .165] as [number, number]]], ["three new, one open", (C: number) => four(C, .033).slice(1)]] as const) {
  const x = estimate(c(470e-6), 50, 2.45, nom), [lo, hi] = range(c)
  console.log(`${n.padEnd(26)} jump ${f(x.jump, 2)} V = ${f(x.jump * DIV / LSB, 0)} steps, sag ${f(x.sag, 2)} V = ${f(x.sag * DIV / LSB, 0)} steps | U20 works out ${f(x.ohm * 4, 3)} ohm each, with all errors ${f(lo, 3)} to ${f(hi, 3)}`) }
