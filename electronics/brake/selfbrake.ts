// Can the motors burn their braking energy in their own windings instead of sending it to the bus? Calculated, nothing measured. Run: node selfbrake.ts
// As rose's body/power/regen.ts: returned power = torque * speed - k * torque^2. Only winding loss counts, gears and iron would lower it further.
// With damping only (torque = D * speed) nothing comes back once D >= 1/k, as long as the motor isn't at its peak torque.
const COLD = .9 // winding at 0 C, 10 % less resistance: the bad case
const M: Record<string, { ohm: number, kt: number, pk: number }> = { RS00: { ohm: 1.5, kt: 1.48, pk: 14 }, RS02: { ohm: .55, kt: 1.22, pk: 17 }, RS06: { ohm: .23, kt: 1.09, pk: 36 } }
const J: [string, string, number, number][] = [ // joint, motor, how many, damping proposed in nerv's FIRMWARE.md (arms: none proposed, 5 assumed)
  ["hip roll", "RS06", 2, 12], ["hip pitch", "RS06", 2, 8], ["hip yaw", "RS02", 2, 5], ["knee", "RS06", 2, 8], ["ankle", "RS00", 4, 5], ["waist", "RS02", 1, 5], ["arm", "RS02", 6, 5]]
const k = (m: string) => 1.5 * M[m].ohm / M[m].kt ** 2 * COLD
const back = (m: string, w: number, D: number, pk = M[m].pk) => { const t = Math.min(pk, D * w); return t * w - k(m) * t * t }
for (const m in M) console.log(`${m}: damping from ${(1 / k(m)).toFixed(2)} N.m.s/rad returns nothing, up to ${(M[m].pk * k(m)).toFixed(1)} rad/s at peak torque; at the worst damping it returns ${(7.6 ** 2 / 4 / k(m)).toFixed(0)} W at 7.6 rad/s`)
for (const w of [1, 3, 7.6, 9, 10, 13]) { const worst = J.reduce((s, [, m, n]) => { const t = Math.min(M[m].pk, w / 2 / k(m)); return s + n * (t * w - k(m) * t * t) }, 0)
  const each = J.map(([j, m, n, D]) => [j, n * back(m, w, D)] as [string, number])
  console.log(`${w} rad/s: worst torque ${worst.toFixed(0)} W back | nerv's damping: ${each.reduce((s, e) => s + e[1], 0).toFixed(0)} W net, only the joints that return ${each.reduce((s, e) => s + Math.max(0, e[1]), 0).toFixed(0)} W`) }
// damping as a multiple of 1/k, resistance of the winding 10 % off either way: how much comes back, how much is drawn from the pack (all joints at once)
for (const x of [1, 1.2, 1.5, 2]) for (const r of [1 / COLD, 1.2 / COLD]) { const p = (w: number) => J.reduce((s, [, m, n]) => { const D = x / k(m), t = Math.min(M[m].pk, D * w), q = n * (t * w - k(m) * r * t * t); return [s[0] + Math.max(0, q), s[1] + Math.max(0, -q)] }, [0, 0])
  console.log(`damping ${x}/k, winding ${(r * COLD * 100 - 100).toFixed(0)} % off nominal: ${[3, 5, 7.6].map(w => `${w} rad/s ${p(w)[0].toFixed(0)} W back, ${p(w)[1].toFixed(0)} W drawn`).join(" | ")}`) }
// peak torque limited lower: from which speed does a joint start to return power?
for (const f of [.5, .75, 1]) console.log(`torque limited to ${f * 100} % of peak: returns from ${Object.keys(M).map(m => `${m} ${(f * M[m].pk * k(m)).toFixed(1)}`).join(", ")} rad/s`)
// brake gone at 1000 W: what is on the bus when a command gets through, and what the windings still hold
for (const C of [1.88e-3 * .8, 125e-6]) console.log(`${(C * 1e6).toFixed(0)} uF: ${[.1, .5, 1, 5, 10].map(ms => `${ms} ms ${Math.sqrt(54 ** 2 + 2 * 1000 * ms * 1e-3 / C).toFixed(0)} V`).join(", ")}  (if nothing clamps)`)
for (const e of [.05, .2]) console.log(`${e} J left in the windings when all motors switch off at 60 V: ${[1.5e-3, 125e-6].map(C => Math.sqrt(3600 + 2 * e / C).toFixed(0) + " V with " + (C * 1e6) + " uF").join(", ")}`)
