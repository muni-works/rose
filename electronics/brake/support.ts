// First robot, always in its support: what comes back to the 48 V, and what does the voltage do? By hand, nothing measured. node support.ts
// Motors as in rose's body/power/regen.ts: only the winding burns anything, all other losses left out. Cold winding, 10 % less resistance.
const f = (x: number, d = 0) => x.toFixed(d), G = 9.81, KG = 26.8, L = .19
const k = { RS00: 1.5 * 1.5 / 1.48 ** 2 * .9, RS02: 1.5 * .55 / 1.22 ** 2 * .9, RS06: 1.5 * .23 / 1.09 ** 2 * .9 }, pk = { RS00: 14, RS02: 17, RS06: 36 }, w0 = { RS00: 33, RS02: 42.9, RS06: 50.3 }
type M = keyof typeof k
const back = (m: M, w: number, s = 1) => { const t = Math.min(pk[m], s * w / 2 / k[m]); return t * w - k[m] * t * t }
const all: M[] = [...Array(2)].flatMap(() => ["RS06", "RS06", "RS02", "RS06", "RS00", "RS00"] as M[]).concat(Array(7).fill("RS02"))
console.log("every joint at once, each at the torque that returns most:")
for (const w of [1, 2, 3, 4, 5, 7.6]) console.log(`  ${w} rad/s: ${f(all.reduce((s, m) => s + back(m, w), 0))} W, arms and legs in motion ${f(.8 * w * w, 1)} J`)
// Limp robot drops through the slack and the strap's stretch (33 mm), knees, hips and ankles brake with the most unlucky strength from the start or after a limp part.
// The strap's own pull is left out until the end of the way: pessimistic. Start: knees bent by a little (10 mm down) or in a squat.
for (const [name, y0, way] of [["standing, 50 mm slack + 33 stretch", .01, .083], ["moving squat, 10 mm slack + 33 stretch", .06, .043], ["deep squat, 10 + 33", .12, .043]] as [string, number, number][]) { let P = 0, E = 0, V = 0
  for (let free = 0; free < way; free += .003) for (const s of [.05, .1, .2, .3, .5, .7, 1, 1.4]) { let y = y0, v = 0, e = 0, p = 0; const dt = 1e-4
    for (let t = 0; t < 2 && y < y0 + way; t += dt) { const h = Math.acos(1 - y / 2 / L), kn = v / (L * Math.sin(h)); let mech = 0, el = 0
      if (y - y0 >= free) for (const [m, w, c] of [["RS06", kn, 2], ["RS06", kn / 2, 2], ["RS00", kn / 2, 4]] as [M, number, number][]) { const q = Math.min(pk[m], s * w / 2 / k[m]); mech += c * q * w; el += c * (q * w - k[m] * q * q) }
      v = Math.max(0, v + (G - (v > .01 ? mech / v / KG : 0)) * dt); y += v * dt; e += Math.max(0, el) * dt; p = Math.max(p, el); V = Math.max(V, kn) }
    P = Math.max(P, p); E = Math.max(E, e) }
  console.log(`dropped into the strap, ${name}: at most ${f(P)} W, ${f(E, 1)} J (${f(KG * G * way, 1)} J of weight in all), knee up to ${f(V, 1)} rad/s`) }
console.log("turned by hand with the drives switched off, 10 rad/s: " + Object.entries(w0).map(([m, w]) => `${m} ${f(48 * 10 / w)} V`).join(", ") + " at most: the motor's own voltage, nothing pumps it higher")
console.log("capacitance -> energy until 57 and 60 V, from 48 V and from 50.4 V, and how long 10 W and 180 W take to reach 60 V from 48")
for (const [n, C] of [["nerv alone, C7 old and cold", 25e-6], ["with 20 uF at each limb port (planned)", 105e-6], ["next board, limb ports off (nerv)", 58e-6], ["next board, four ports on", 210e-6], ["1,000 uF", 1e-3], ["maxon DSR 70/30 outside", 8.8e-3]] as [string, number][]) { const e = (a: number, b: number) => C / 2 * (b * b - a * a)
  console.log(`  ${n}: ${f(e(48, 57), 3)} / ${f(e(48, 60), 3)} J from 48, ${f(e(50.4, 57), 3)} / ${f(e(50.4, 60), 3)} from 50.4 | ${f(e(48, 60) / 10 * 1e3, 1)} ms, ${f(e(48, 60) / 180 * 1e3, 2)} ms`) }
// Clamp outside behind a cable: the current starts late because of the cable's inductance. Rise above the clamp's own voltage = I x sqrt(L/C) + I x R
for (const [m, P] of [[5, 180], [5, 400], [5, 650], [10, 650]]) { const I = P / 53; console.log(`clamp behind ${m} m of cable (0.7 uH and 2 x 3.4 mohm per m), ${P} W, 105 uF in the robot: ${f(I * Math.sqrt(.7e-6 * m / 105e-6) + I * m * 6.8e-3, 1)} V above the clamp`) }
