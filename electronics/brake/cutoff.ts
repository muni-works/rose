// Which constant braking power may go on for ever, and which trips BRK_CUT? Calculated, nothing measured. Run: node cutoff.ts [sets] [seed]
// C18 follows the share of time LIVE is high. Never trips below 1.3/2.3 x 0.98 = 0.554 of it, always trips above 1.3/2.3 x 1.02 / 0.93 = 0.62.
import { run, TAU, KICK, TX } from "./chatter.ts"
const N = Number(process.argv[2] ?? 8), slow = [0, 50e-6, 100e-6, 150e-6, 200e-6, 300e-6, 1e-3]
let seed = Number(process.argv[3] ?? 11); const u = (a: number, b: number) => a + (b - a) * ((seed = seed * 16807 % 2147483647) / 2147483647)
console.log(`share of time LIVE is high, lowest to highest of ${N} random sets. Sensor lets go after (us): ${slow.map(q => q * 1e6).join(", ")}`)
for (const caps of [4, 3]) for (const P of [46, 100, 150, 200, 300, 500, 750]) { const lo = slow.map(() => 1), hi = slow.map(() => 0)
  for (let i = 0; i < N; i++) { const on = [0, 0, 0, 0].map(() => 53.28 + u(-.45, .45)), r = () => i % 2 ? u(2.12, 2.87) : 1e9
    const x = run({ P, C: 470e-6 * caps * u(.8, 1.2), esr: .033 / caps * u(.7, 7.3), L: u(20, 60) * 1e-9, Cb: u(5e-6, 10e-6), rb: u(.05, .065), tau: TAU * u(.93, 1.12), del: u(.6e-6, 1.6e-6), K: KICK * u(.97, 1.03), tx: TX * u(.9, 1.1), Lc: u(.7, 1.2) * 1e-6, R: [u(2.12, 2.87) + .06, r() + .06], on, off: on.map(o => o - u(.45, .8)) }, 14e-3 + 200 / P * 1e-3, 5e-3 + 100 / P * 1e-3, 40e-9, slow)
    x.live.forEach((q, j) => { lo[j] = Math.min(lo[j], q); hi[j] = Math.max(hi[j], q) }) }
  console.log(`${caps} capacitors, ${String(P).padStart(4)} W: ${slow.map((_, j) => `${lo[j].toFixed(2)}-${hi[j].toFixed(2)}${hi[j] < .554 ? " ok  " : lo[j] > .62 ? " TRIP" : " ?   "}`).join(" ")}`) }
