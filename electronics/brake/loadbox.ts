// Load box for the 60 V bench test (LOAD-BOX.md). Simple model, nothing measured. Run: node loadbox.ts
// Motor under test = constant power into the bus capacitor. Two channels: resistor + switch, on above ON, off HYST lower, delay DEL both ways.
const HYST = 1, DEL = 5e-6, DT = 1e-7, TOL = .008 // V, s, s, threshold tolerance
type Ch = { on: number, r: number, dead?: boolean }
const run = (P: number, C: number, chs: Ch[], V0 = 54, ms = 40) => { let v = V0, pk = v, sw = 0; const st = chs.map(() => ({ s: false, want: false, t: 0 })), heat = chs.map(() => 0)
  for (let t = 0; t < ms * 1e-3; t += DT) { let i = P / v
    chs.forEach((c, n) => { const q = st[n]; if (c.dead) return
      const w = q.want ? v > c.on - HYST : v > c.on; if (w !== q.want) { q.want = w; q.t = t + DEL }
      if (q.s !== q.want && t >= q.t) { q.s = q.want; sw++ }
      if (q.s) { i -= v / c.r; heat[n] += v * v / c.r * DT } })
    v += i / C * DT; if (v > pk) pk = v; if (v > 200) break }
  return { pk, kHz: sw / 2 / ms, W: heat.map(h => h / ms * 1e3) } }
for (const [m, P, C] of [["RS00", 46, 50e-6], ["RS02", 85, 50e-6], ["RS06, RS02 as the drive", 146, 150e-6], ["RS06, worst", 162, 150e-6], ["RS06, no added capacitor", 162, 20e-6], ["RS06 at 16 rad/s", 197, 150e-6], ["RS06 at 17", 214, 150e-6], ["RS06 at 17, no added capacitor", 214, 20e-6], ["RS02 at 17", 127, 50e-6], ["RS00 at 19", 88, 50e-6], ["upper bound, all of the drive's power at 17", 289, 150e-6]] as [string, number, number][]) {
  const a = (dead1: boolean, r1 = 10, k = 1 + TOL) => run(P, C, [{ on: 64 * k, r: r1, dead: dead1 }, { on: 68 * k, r: 10 }])
  const ok = a(false), half = a(false, 20), d = a(true), none = Math.sqrt(54 ** 2 + 2 * P * .01 / C)
  console.log(`${m}: ${P} W, ${(C * 1e6).toFixed(0)} uF: peak ${ok.pk.toFixed(1)} V at ${ok.kHz.toFixed(0)} kHz, ${ok.W[0].toFixed(0)} W | one resistor open ${half.pk.toFixed(1)} V | channel 1 dead ${d.pk.toFixed(1)} V | no box, 10 ms: ${none.toFixed(0)} V`) }
for (const v of [54, 64, 68]) console.log(`threshold ${v} V: ${(v * (1 - TOL)).toFixed(1)} to ${(v * (1 + TOL)).toFixed(1)} V, one channel takes ${(v * v / 10).toFixed(0)} W, half of it ${(v * v / 20).toFixed(0)} W`)
// the driving motor: torque, what comes back, what its supply has to give (winding loss of the drive included)
const k = (o: number, kt: number) => 1.5 * o / kt ** 2, M = { RS00: k(1.5, 1.48), RS02: k(.55, 1.22), RS06: k(.23, 1.09) }
for (const [t, d, T] of [["RS00", "RS00", 7], ["RS02", "RS00", 11], ["RS06", "RS02", 17], ["RS06", "RS06", 24.9]] as [keyof typeof M, keyof typeof M, number][])
  for (const w of [3, 7.6, 13, ...(t === "RS00" ? [18, 19] : [16, 17])]) { const tq = Math.min(T, w / 2 / (M[t] * .9)), back = tq * w - M[t] * .9 * tq * tq, need = tq * w + M[d] * tq * tq
    console.log(`${t} driven by ${d}, ${w} rad/s: ${tq.toFixed(1)} N.m, ${back.toFixed(0)} W back, drive takes ${need.toFixed(0)} W = ${(need / 48).toFixed(1)} A at 48 V`) }
