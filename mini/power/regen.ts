// Braking energy that reaches the 48 V bus, mini and full. Run:
//   node --experimental-strip-types regen.ts TRACE.booster.tsv...
// Bus power = sum(tau*w + k*tau^2). Winding loss is the ONLY loss counted; gear, iron and driver losses would lower every number, so these err high.
// Most a motor can return at speed w is w^2/4k, at tau = w/2k. More torque than that returns LESS.
import { readFileSync } from 'node:fs'
const k = (ohm: number, kt: number) => 1.5 * ohm / kt ** 2
const M = { RS00: { k: k(1.5, 1.48), pk: 14 }, RS02: { k: k(0.55, 1.22), pk: 17 }, RS06: { k: k(0.23, 1.09), pk: 36 }, RS04: { k: k(0.16, 2.1), pk: 120 } }
type Mot = keyof typeof M
const J = ['Hip_Pitch', 'Hip_Roll', 'Hip_Yaw', 'Knee_Pitch', 'Ankle_Pitch', 'Ankle_Roll'], g = 9.81
type R = { kg: number, m: number, mot: Mot[], ank: Mot, L: number, squat: number, arm: Mot[], w: number, Ileg: number, Iarm: number }
const ROB: Record<string, R> = {
  // L thigh = shin, m. w limb speed in a hard stop, rad/s. I about hip / shoulder, limb straight, kg m2 (estimates)
  mini: { kg: 24.5, m: 1.06, mot: ['RS06', 'RS06', 'RS02', 'RS06'], ank: 'RS00', L: .19, squat: .15, arm: ['RS02', 'RS02', 'RS02'], w: 7.6, Ileg: .5, Iarm: .3 },
  full: { kg: 45, m: 1.7, mot: ['RS04', 'RS04', 'RS04', 'RS04'], ank: 'RS02', L: .322, squat: .30, arm: ['RS04', 'RS04', 'RS04'], w: 6, Ileg: 2.5, Iarm: 1.4 },
}
const best = (m: Mot, w: number) => { const t = Math.min(M[m].pk, w / (2 * M[m].k)); return { t, p: t * w - M[m].k * t * t } }
const mean = (a: number[]) => a.reduce((s, x) => s + x, 0) / a.length
const rows: Record<string, number>[] = []
for (const f of process.argv.slice(2)) { const L = readFileSync(f, 'utf8').trim().split('\n'), c = L[1].replace(/^# /, '').split('\t')
  for (const l of L.slice(2)) if (!l.startsWith('#')) { const v = l.split('\t').map(Number); rows.push(Object.fromEntries(c.map((x, i) => [x, v[i]]))) } }
const walk = rows.filter(r => r.vx !== 0 || r.wz !== 0)
for (const [n, r] of Object.entries(ROB)) {
  console.log(`\n== ${n} ${r.kg} kg ${r.m} m`)
  const s = r.kg * r.m / (19.67 * .95), sw = Math.sqrt(.95 / r.m)
  const net: number[] = [], neg: number[] = []
  for (const x of walk) { let p = 0, q = 0
    for (const S of ['Left', 'Right']) { const t = J.map(j => x[`tau_${S}_${j}`] * s), w = J.map(j => x[`dq_${S}_${j}`] * sw)
      const e = t.map((a, i) => a * w[i]); e.forEach(a => q += Math.max(0, -a)); e.forEach(a => p += a)
      for (let i = 0; i < 4; i++) p += M[r.mot[i]].k * t[i] ** 2
      p += M[r.ank].k * (((t[4] + t[5]) / 2) ** 2 + ((t[4] - t[5]) / 2) ** 2) }
    net.push(Math.max(0, -p)); neg.push(q) }
  net.sort((a, b) => a - b)
  console.log(`walk <=0.3 m/s (n=${walk.length}): average to brake ${mean(net).toFixed(1)} W, peak ${net.at(-1)!.toFixed(0)} W, share of samples ${(100 * net.filter(x => x > 0).length / net.length).toFixed(0)} %; no-loss, no joint sharing: ${mean(neg).toFixed(0)} W`)
  for (const [v, d] of [[.5, 10], [1, 10]]) console.log(`downhill ${d} deg ${v} m/s: at most ${(r.kg * g * v * Math.sin(d * Math.PI / 180)).toFixed(0)} W`)
  for (const T of [2, 4]) { let e = 0; const N = 2000; let pk = 0 // squat reps, period T, knees only
    for (let i = 0; i < N; i++) { const a = 2 * Math.PI * i / N, y = r.squat * (1 - Math.cos(a)) / 2, v = r.squat * Math.sin(a) * Math.PI / T, acc = -r.squat * Math.cos(a) / 2 * (2 * Math.PI / T) ** 2
      const h = Math.acos(1 - y / (2 * r.L)), F = r.kg * (g + acc), t = F * r.L * Math.sin(h) / 2, p = F * v - 2 * M[r.mot[3]].k * t * t; e += Math.max(0, p) * T / N; pk = Math.max(pk, p) }
    console.log(`squat ${r.squat} m every ${T} s: average ${(e / T).toFixed(0)} W, peak ${pk.toFixed(0)} W, ${e.toFixed(0)} J a rep; no loss ${(r.kg * g * r.squat / T).toFixed(0)} W`) }
  // caught fall: legs go limp for `free`, then every pitch joint brakes at a multiple of the torque that returns most
  let bp = { p: 0, s: '' }, be = { e: 0, s: '' }
  for (let free = .02; free < 1.1 * r.L; free += .01) for (const f of [.1, .2, .3, .4, .5, .6, .8, 1, 1.5]) {
    let y = .01, v = 0, E = 0, P = 0; const dt = 2e-4, end = 2 * r.L * (1 - Math.cos(65 * Math.PI / 180))
    for (let t = 0; t < 3 && y < end; t += dt) { const h = Math.acos(1 - y / (2 * r.L)), kn = v / (r.L * Math.sin(h)); let mech = 0, el = 0
      if (y > free) for (const [m, w, c] of [[r.mot[3], kn, 2], [r.mot[0], kn / 2, 2], [r.ank, kn / 2, 4]] as [Mot, number, number][]) { const q = Math.min(M[m].pk, f * w / (2 * M[m].k)); mech += c * q * w; el += c * (q * w - M[m].k * q * q) }
      v = Math.max(0, v + (g - (v > .01 ? mech / v / r.kg : 0)) * dt); y += v * dt; E += Math.max(0, el) * dt; P = Math.max(P, el) }
    if (P > bp.p) bp = { p: P, s: `limp ${free.toFixed(2)} m, gain ${f}, ${E.toFixed(0)} J` }
    if (E > be.e) be = { e: E, s: `limp ${free.toFixed(2)} m, gain ${f}, ${P.toFixed(0)} W` } }
  const drop = 2 * r.L * (1 - Math.cos(65 * Math.PI / 180))
  console.log(`caught fall into a crouch (${drop.toFixed(2)} m, ${(r.kg * g * drop).toFixed(0)} J available): peak ${bp.p.toFixed(0)} W (${bp.s}); most energy ${be.e.toFixed(0)} J (${be.s})`)
  const lie = r.kg * g * .45 * r.m, limb = r.Ileg * r.w ** 2 + r.Iarm * r.w ** 2
  const legStop = 2 * best(r.mot[0], r.w).p, arm = r.arm.reduce((q, m) => q + best(m, r.w).p, 0) // hip pitch + knee; three arm joints
  const waist = n === 'full' ? 3 * best('RS04', 3).p : best('RS02', 3).p
  const leg = Math.max(bp.p / 2, legStop), all = 2 * leg + 2 * arm + waist
  console.log(`limb stop at ${r.w} rad/s: ${limb.toFixed(0)} J kinetic, braking time constant ${(2 * M[r.mot[0]].k * r.Ileg).toFixed(2)} s (leg, one joint)`)
  console.log(`PER LIMB peak: leg ${leg.toFixed(0)} W (fall ${(bp.p / 2).toFixed(0)}, stop ${legStop.toFixed(0)}), arm ${arm.toFixed(0)} W, waist ${waist.toFixed(0)} W | ALL ${all.toFixed(0)} W | energy: fall ${lie.toFixed(0)} + limbs ${limb.toFixed(0)} = ${(lie + limb).toFixed(0)} J`)
  // every leg, arm and waist motor braking at once, each at the torque that returns most; cold = 0 C winding, 10 % less resistance
  const every = (w: number, c: number, ms: Mot[]) => ms.reduce((q, m) => { const K = M[m].k * c, t = Math.min(M[m].pk, w / (2 * K)); return q + t * w - K * t * t }, 0)
  const legs = [...r.mot, r.ank, r.ank, ...r.mot, r.ank, r.ank], arms = [...r.arm, ...r.arm], wst: Mot[] = n === 'full' ? ['RS04', 'RS04', 'RS04'] : ['RS02'], fast = n === 'full' ? 10 : 13
  for (const c of [1, .9]) console.log(`every joint, ${c === 1 ? 'warm' : 'cold'}: at ${r.w} rad/s ${every(r.w, c, [...legs, ...arms, ...wst]).toFixed(0)} W, at ${fast} rad/s ${every(fast, c, [...legs, ...arms, ...wst]).toFixed(0)} W; both arms at ${fast} rad/s + crouch ${(every(fast, c, arms) + bp.p / c).toFixed(0)} W`)
  const nl = { RS00: 33, RS02: 42.9, RS06: 50.3, RS04: 20.9 } // no-load, manuals
  console.log(`no-load speed, one motor: ${[...new Set([...r.mot, ...r.arm, r.ank])].map(m => m + ' ' + best(m, nl[m]).p.toFixed(0) + ' W').join(', ')}`)
}
