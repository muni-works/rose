// How much braking passes before BRK_CUT trips? Calculated, nothing measured. Run: node cutoff.ts [sets] [seed] [power]
// C18 follows the share of time LIVE is high. Trips at 1.3/2.3 x 0.98 = 0.554 of it at the lowest, 1.3/2.3 x 1.02 / 0.93 = 0.62 at the highest.
import { run, TAU, KICK, TX } from "./chatter.ts"
const N = Number(process.argv[2] ?? 12), only = Number(process.argv[4] ?? 0), slow = [30e-6, 45e-6, 60e-6, 150e-6], tau = .82 * .75
let seed = Number(process.argv[3] ?? 11); const u = (a: number, b: number) => a + (b - a) * ((seed = seed * 16807 % 2147483647) / 2147483647)
console.log(`${N} random sets of parts, 3 or 4 capacitors, one channel dead in half of them, C18 at 0.75. Sensor lets go after ${slow.map(q => q * 1e6).join(", ")} us.\nShare of time LIVE is high, then how long this power passes at the worst and how much energy that is`)
for (const P of [46, 100, 250, 300, 400, 500, 750, 1000]) { if (only && P !== only) continue
  const lo = slow.map(() => 1), hi = slow.map(() => 0)
  for (let i = 0; i < N; i++) { const on = [0, 0, 0, 0].map(() => 53.28 + u(-.45, .45)), caps = i % 4 < 2 ? 3 : 4, r = () => i % 2 ? u(2.12, 2.87) : 1e9
    const x = run({ P, C: 470e-6 * caps * u(.8, 1.2), esr: .033 / caps * u(.7, 7.3), L: u(20, 60) * 1e-9, Cb: u(5e-6, 10e-6), rb: u(.05, .065), tau: TAU * u(.93, 1.12), del: u(.6e-6, 1.6e-6), K: KICK * u(.97, 1.03), tx: TX * u(.9, 1.1), Lc: u(.7, 1.2) * 1e-6, R: [u(2.12, 2.87) + .06, r() + .06], on, off: on.map(o => o - u(.45, .8)) }, 11e-3 + 200 / P * 1e-3, 4e-3 + 100 / P * 1e-3, 40e-9, slow)
    x.live.forEach((q, j) => { lo[j] = Math.min(lo[j], q); hi[j] = Math.max(hi[j], q) }) }
  console.log(`${String(P).padStart(4)} W: ${hi.map((d, j) => { const t = -tau * Math.log(1 - .554 / d); return `${lo[j].toFixed(2)}-${d.toFixed(2)} ${d < .554 ? "for ever" : `${t.toFixed(2)} s, ${(P * t).toFixed(0)} J`}` }).join(" | ")}`) }
