// Do the four deciders chatter, and how high does the bus get? In time, with the wires to the capacitors, their resistance, the damped
// ceramics, the choke of each channel and random tolerances. Calculated, nothing measured. Run: node chatter.ts [sets per case] [seed] [case]
export type Set = { P: number, C: number, esr: number, L: number, Cb: number, rb: number, tau: number, del: number, K: number, tx: number, Lc: number, R: number[], on: number[], off: number[] }
/** P power from the motors, C/esr/L capacitors with wires, Cb/rb ceramics with damping, tau sense filter, del comparator and gate, K/tx extra hysteresis, Lc choke. A dead channel has R above 1e6.
 *  Deciders in the order AX, AY, BX, BY. X (plus side) stays on for `hold` after its comparator, Y does the switching. */
export const run = (a: Set, T: number, from = .4e-3, h = 20e-9, slow: number[] = []) => {
  let vc = 52, iL = 0, vq = 52, t = 0, hi = 0, lo = 99, n = 0, i2 = 0, k = 0
  const s = [52, 52, 52, 52], lp = [0, 0, 0, 0], want = [0, 0, 0, 0], is = [0, 0, 0, 0], at = [9, 9, 9, 9], was = [0, 0], ic = [0, 0], J = [0, 0], till = [-1, -1]; let v = 52
  const hold = 1.7e-3, live = slow.map(() => 0); let lit = -1   // live: share of the time a light sensor that lets go `slow` seconds late says "a resistor carries voltage"
  while (t < T) { t += h; let out = 0
    for (let c = 0; c < 2; c++) { if (a.R[c] > 1e6) continue
      if (is[2 * c]) till[c] = t + hold
      const now = till[c] > t ? is[2 * c + 1] : 0; if (now !== was[c]) { was[c] = now; if (t > from) n++ }
      if (now) { ic[c] += (v - a.R[c] * ic[c]) * h / a.Lc; out += ic[c] } else ic[c] = Math.max(0, ic[c] - (1.4 + a.R[c] * ic[c]) * h / a.Lc)   // off: two diodes carry the choke's current
      J[c] += ic[c] * ic[c] * a.R[c] * h }
    if (was[0] || was[1]) lit = t
    if (t > from) slow.forEach((d, i) => { if (lit > 0 && t <= lit + d) live[i]++ })
    v = (a.P / Math.max(45, v) - iL - out) * a.rb + vq; vq += (v - vq) / a.rb * h / a.Cb; iL += (v - vc - a.esr * iL) * h / a.L; vc += iL * h / a.C
    if (t > from) { hi = Math.max(hi, v); lo = Math.min(lo, v); i2 += iL * iL; k++ }
    for (let q = 0; q < 4; q++) { const V = is[q] ? 12.09 : 0; lp[q] += (V - lp[q]) * h / a.tx; s[q] += (v + a.K * (V - lp[q]) - s[q]) * h / a.tau
      const w = s[q] > a.on[q] ? 1 : s[q] < a.off[q] ? 0 : want[q]; if (w !== want[q]) { want[q] = w; at[q] = t + a.del + (q % 2 ? 0 : 1.5e-6) } if (t >= at[q]) is[q] = want[q] } }
  return { kHz: n / 2 / a.R.filter(r => r < 1e6).length / (T - from) / 1e3, lo, hi, J, rms: Math.sqrt(i2 / k), live: live.map(q => q / k) } }
export const TAU = 1 / (1 / 400e3 + 1 / 41675) * 100e-12, KICK = 400e3 / 1.3e6, TX = 1.3e6 * 22e-12
if (process.argv[1]?.endsWith("chatter.ts")) {
  const N = Number(process.argv[2] ?? 40), start = Number(process.argv[3] ?? 11), only = process.argv[4]
  // name, number of capacitors, resistance factor (Rubycon: 0.12 ohm at -10 C against 0.033 at 20 C; end of life at most 2 x), choke uH, wires nH, extra hysteresis
  const cases: [string, number, number, number, number[], number][] = [["new, 20 C", 2, 1, 1, [20, 60], KICK], ["new, -10 C", 2, 3.6, 1, [20, 60], KICK], ["end of life, -10 C", 2, 7.3, 1, [20, 60], KICK],
    ["one capacitor open, 20 C", 1, 1, 1, [20, 60], KICK], ["one capacitor open, -10 C", 1, 3.6, 1, [20, 60], KICK], ["wires too long, new", 2, 1, 1, [60, 100], KICK],
    ["WITHOUT choke, end of life, -10 C", 2, 7.3, .05, [20, 60], KICK], ["WITHOUT extra hysteresis, new", 2, 1, 1, [20, 60], 0], ["four capacitors, end of life, -10 C", 4, 7.3, 1, [20, 60], KICK],
    ["four, one open, end of life, -10 C", 3, 7.3, 1, [20, 60], KICK], ["two, one open, end of life, -10 C", 1, 7.3, 1, [20, 60], KICK]]
  cases.forEach(([name, caps, res, Lc, [La, Lb], K], no) => { if (only !== undefined && Number(only) !== no) return
    let seed = start, f = 0, hi = 0, lo = 99; const u = (a: number, b: number) => a + (b - a) * ((seed = seed * 16807 % 2147483647) / 2147483647)
    for (let i = 0; i < N; i++) { const on = [0, 0, 0, 0].map(() => 53.28 + u(-.45, .45)), r = () => i % 3 ? u(2.12, 2.87) : 1e9
      const x = run({ P: u(100, 1000), C: 470e-6 * caps * u(.8, 1.2), esr: .033 / caps * res * u(.7, 1.2), L: u(La, Lb) * 1e-9, Cb: u(5e-6, 10e-6), rb: u(.05, .065), tau: TAU * u(.93, 1.12), del: u(.6e-6, 1.6e-6), K: K * u(.97, 1.03), tx: TX * u(.9, 1.1), Lc: Lc * 1e-6 * u(.7, 1.2), R: [u(2.12, 2.87) + .06, r() + .06], on, off: on.map(o => o - u(.45, .8)) }, 1.6e-3)
      f = Math.max(f, x.kHz); hi = Math.max(hi, x.hi); lo = Math.min(lo, x.lo) }
    console.log(`${name.padEnd(36)} bus ${lo.toFixed(1)} to ${hi.toFixed(1)} V, ports up to ${(hi + .75).toFixed(1)} V, each switch up to ${f.toFixed(0)} kHz`) }) }
