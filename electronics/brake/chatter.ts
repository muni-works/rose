// Do the four deciders chatter? In time, with the wires to the capacitors, their resistance, the damped ceramics and random tolerances.
// Calculated, nothing measured. Run: node chatter.ts [sets per case] [seed]
export type Set = { P: number, C: number, esr: number, L: number, Cb: number, rb: number, tau: number, del: number, K: number, tx: number, R: number[], on: number[], off: number[] }
/** One run. P power from the motors, C/esr/L capacitors with wires, Cb/rb ceramics with damping, tau sense filter, del comparator and gate, K/tx extra hysteresis. */
export const run = (a: Set, T: number, from = .5e-3, h = 20e-9) => {
  let vc = 52, iL = 0, vq = 52, t = 0, hi = 0, lo = 99, n = 0, short = 9, i2 = 0, k = 0
  const s = [52, 52, 52, 52], lp = [0, 0, 0, 0], want = [0, 0, 0, 0], is = [0, 0, 0, 0], at = [9, 9, 9, 9], was = [0, 0], last = [-1, -1], g = [0, 0], J = [0, 0]
  while (t < T) { t += h
    for (let c = 0; c < 2; c++) { const now = is[2 * c] & is[2 * c + 1], G = 1 / a.R[c], st = h / .2e-6 * G
      g[c] = now ? Math.min(G, g[c] + st) : Math.max(0, g[c] - st)
      if (now !== was[c]) { if (t > from) { n++; if (last[c] > 0) short = Math.min(short, t - last[c]) } last[c] = t; was[c] = now } }
    const v = (a.P / 53.5 - iL + vq / a.rb) / (1 / a.rb + g[0] + g[1]), ib = (v - vq) / a.rb
    vq += ib * h / a.Cb; iL += (v - vc - a.esr * iL) * h / a.L; vc += iL * h / a.C; J[0] += v * v * g[0] * h; J[1] += v * v * g[1] * h
    if (t > from) { hi = Math.max(hi, v); lo = Math.min(lo, v); i2 += iL * iL; k++ }
    for (let q = 0; q < 4; q++) { const V = is[q] ? 12.09 : 0; lp[q] += (V - lp[q]) * h / a.tx; s[q] += (v + a.K * (V - lp[q]) - s[q]) * h / a.tau
      const w = s[q] > a.on[q] ? 1 : s[q] < a.off[q] ? 0 : want[q]; if (w !== want[q]) { want[q] = w; at[q] = t + a.del } if (t >= at[q]) is[q] = want[q] } }
  return { kHz: n / 2 / (T - from) / 1e3, short: short * 1e6, lo, hi, J, rms: Math.sqrt(i2 / k) } }
export const TAU = 1 / (1 / 400e3 + 1 / 41675) * 100e-12, KICK = 400e3 / 1e6, TX = 1e6 * 22e-12
if (process.argv[1]?.endsWith("chatter.ts")) {
  const N = Number(process.argv[2] ?? 40); let seed = Number(process.argv[3] ?? 11)
  const u = (a: number, b: number) => a + (b - a) * ((seed = seed * 16807 % 2147483647) / 2147483647)
  const cases: [string, number, number, number, number, number][] = [["as designed, wires 30 to 100 nH", 940e-6, .0165, 30, 100, KICK], ["one capacitor open", 470e-6, .033, 30, 100, KICK],
    ["capacitors old or cold, 3 x resistance", 940e-6, .05, 30, 100, KICK], ["wires too long, 100 to 150 nH", 940e-6, .0165, 100, 150, KICK], ["WITHOUT the extra hysteresis", 940e-6, .0165, 30, 100, 0]]
  for (const [name, C, esr, La, Lb, K] of cases) { let f = 0, sh = 9e9, hi = 0, lo = 99, bad = 0
    for (let i = 0; i < N; i++) { const on = [0, 0, 0, 0].map(() => 53.28 + u(-.4, .4)), r = () => i % 3 ? u(2.12, 2.87) : 1e9
      const x = run({ P: u(100, 1000), C: C * u(.8, 1.2), esr: esr * u(.6, 1.3), L: u(La, Lb) * 1e-9, Cb: u(5e-6, 10e-6), rb: u(.05, .065), tau: TAU * u(.93, 1.12), del: u(.6e-6, 1.6e-6), K: K * u(.97, 1.03), tx: TX * u(.9, 1.1), R: [u(2.12, 2.87), r()], on, off: on.map(o => o - u(.45, .8)) }, 2e-3)
      if (x.kHz > 40) bad++; f = Math.max(f, x.kHz); sh = Math.min(sh, x.short); hi = Math.max(hi, x.hi); lo = Math.min(lo, x.lo) }
    console.log(`${name.padEnd(40)} ${bad} of ${N} sets above 40 kHz; highest ${f.toFixed(0)} kHz, shortest time ${sh.toFixed(1)} us, bus ${lo.toFixed(1)} to ${hi.toFixed(1)} V at the board`) } }
