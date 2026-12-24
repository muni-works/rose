// Load box (LOAD-BOX.md) with its leads: does a channel chatter, how high does the bus get at the motor? Model, nothing measured. Run: node loadbox-leads.ts
// Motor capacitor Cm at the connector; added capacitor on its own pair of leads; each channel on its own pair, with a small capacitor in the box and a damped one beside it.
// The channel senses at its own end of the leads: divider with filter, comparator with hysteresis, delay, switch, resistor with its own inductance and freewheel diode.
type Part = { film: number, damp: number, rd: number, filt: number, kick: number, kt: number, hy: number }
const DT = 1e-8, DEL = 2e-6
const run = (P: number, Cm: number, Ca: number, Ll: number, Lr: number, p: Part, dead = false, ms = 6) => {
  const Rm = .1, Ra = .15, Rl = .01, ch = [{ on: 64.5, off: dead }, { on: 68.5, off: false }].map(c => ({ ...c, i: 0, v: 54, vd: 54, s: 54, k: 0, ir: 0, q: false, w: false, t: 0, n: 0 }))
  let vm = 54, va = 54, ia = 0, pk = 0, bus = 54
  for (let t = 0; t < ms * 1e-3; t += DT) {
    const out = ia + ch[0].i + ch[1].i, im = P / bus
    bus = vm + (im - out) * Rm
    vm += (im - out) / Cm * DT; va += ia / Ca * DT; ia += (bus - va - ia * (Ra + Rl)) / Ll * DT
    if (bus > pk) pk = bus
    for (const c of ch) {
      c.i += (bus - c.v - c.i * Rl) / Ll * DT
      const x = (c.v - c.vd) / p.rd, sw = c.q ? c.ir : 0
      c.v += (c.i - x - sw) / p.film * DT; c.vd += x / p.damp * DT
      c.ir += ((c.q ? c.v : -.9) - c.ir * 10) / Lr * DT; if (c.ir < 0) c.ir = 0
      c.s += (c.v - c.s) / p.filt * DT; c.k -= c.k / p.kt * DT
      const w = !c.off && c.s + c.k > (c.w ? c.on - p.hy : c.on)
      if (w !== c.w) { c.w = w; c.t = t + DEL; c.k = w ? p.kick : -p.kick }
      if (c.q !== c.w && t >= c.t) { c.q = c.w; c.n++ } } }
  return `${pk.toFixed(1)} V, ${(ch[0].n / 2 / ms).toFixed(0)}/${(ch[1].n / 2 / ms).toFixed(0)} kHz` }
const S: Record<string, Part> = {
  "1u + 10u/1R, 1 us": { film: 1e-6, damp: 1e-5, rd: 1, filt: 1e-6, kick: 0, kt: 1e-5, hy: 1 },
  "1u + 10u/1R, 3 us": { film: 1e-6, damp: 1e-5, rd: 1, filt: 3e-6, kick: 0, kt: 1e-5, hy: 1 },
  "1u + 10u/1R, 3 us, kick 2 V 15 us": { film: 1e-6, damp: 1e-5, rd: 1, filt: 3e-6, kick: 2, kt: 1.5e-5, hy: 1 },
  "2.2u + 22u/0.5R, 3 us": { film: 2.2e-6, damp: 2.2e-5, rd: .5, filt: 3e-6, kick: 0, kt: 1e-5, hy: 1 } }
for (const [n, p] of Object.entries(S)) { console.log(n)
  for (const [m, P, Cm, Ca] of [["RS00", 46, 20e-6, 8e-6], ["RS06", 162, 20e-6, 108e-6], ["RS06, added capacitor open", 162, 20e-6, 1e-9], ["RS06 at 17 rad/s", 214, 20e-6, 108e-6], ["RS06 at 17, added capacitor open", 214, 20e-6, 1e-9]] as [string, number, number, number][])
    console.log(`  ${m}: ` + [[.3e-6, 5e-6], [.6e-6, 40e-6]].map(([L, R]) => `leads ${(L * 1e6).toFixed(1)} uH, resistor ${(R * 1e6).toFixed(0)} uH: ${run(P, Cm, Ca, L, R, p)}; channel 1 dead ${run(P, Cm, Ca, L, R, p, true)}`).join(" | ")) }
