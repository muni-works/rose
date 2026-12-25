// Full-size ankle: torque and speed per motor against candidates; mini's total worst pull; stumble cap
import { readFileSync } from 'node:fs'
const k = (o: number, kt: number) => 1.5 * o / kt ** 2 * 1.3
const J = ['Ankle_Pitch', 'Ankle_Roll'], pct = (a: number[], q: number) => a.slice().sort((x, y) => x - y)[Math.min(a.length - 1, Math.floor(q * a.length))]
const F = process.argv.slice(2).map(f => { const L = readFileSync(f, 'utf8').trim().split('\n'), c = L[1].replace(/^# /, '').split('\t'); return L.slice(2).filter(l => !l.startsWith('#')).map(l => { const v = l.split('\t').map(Number); return Object.fromEntries(c.map((x, i) => [x, v[i]])) as Record<string, number> }).filter(x => x.vx !== 0 || x.wz !== 0) }).filter(w => w.length > 99)
for (const [n, kg, h] of [['mini', 24.5, 1.06], ['full', 45, 1.7]] as [string, number, number][]) {
  const s = kg * h / (19.67 * .95), sw = Math.sqrt(.95 / h); const pit: number[] = [], rol: number[] = [], mt: number[] = [], sp: number[] = []; let rms = 0
  for (const w of F) for (const S of ['Left', 'Right']) { let q = 0; for (const x of w) { const p = x[`tau_${S}_Ankle_Pitch`] * s, r = x[`tau_${S}_Ankle_Roll`] * s, a = (p + r) / 2, b = (p - r) / 2, dp = x[`dq_${S}_Ankle_Pitch`] * sw, dr = x[`dq_${S}_Ankle_Roll`] * sw
    pit.push(Math.abs(p)); rol.push(Math.abs(r)); mt.push(Math.abs(a), Math.abs(b)); sp.push(Math.abs(dp + dr), Math.abs(dp - dr)); q += (a * a + b * b) / 2 } rms = Math.max(rms, Math.sqrt(q / w.length)) }
  const o = (a: number[]) => `median ${pct(a, .5).toFixed(1)} 99% ${pct(a, .99).toFixed(1)} max ${pct(a, 1).toFixed(1)}`
  console.log(`${n}: pitch ${o(pit)} N.m | roll ${o(rol)} | per motor ${o(mt)} rms(worst leg) ${rms.toFixed(1)} | motor speed ${o(sp)} rad/s; over 17 N.m: ${(100 * mt.filter(x => x > 17).length / mt.length).toFixed(1)} %`)
  for (const lever of [.05, .1, .15]) console.log(`   one foot, weight ${(lever * h / 1.7 * 1000).toFixed(0)} mm ahead of the ankle: ${(kg * 9.81 * lever * h / 1.7).toFixed(0)} N.m pitch`)
}
// mini total pull
const K6 = k(.23, 1.09), stum = (f: number, w: number) => 2 * (K6 * (36 * f) ** 2 + 36 * f * w / .85) + K6 * (18 * f) ** 2
const other = 317, arms = 2 * 236, el = 60, t = Array.from({ length: 1000 }, (_, i) => { const x = i * .005; return x < .3 ? stum(1, 4) + other + arms + el : x < .8 ? stum(.5, 1) + other + arms / 2 + el : 185 * 2 + 120 })
const win = (T: number) => t.slice(0, T / .005).reduce((a, b) => a + b, 0) / (T / .005)
for (const T of [.05, .5, 5]) console.log(`mini, stumble + other leg stepping + both arms fast, ${T} s: ${win(T).toFixed(0)} W = ${(win(T) / 50).toFixed(0)} A at 50 V, ${(win(T) / 36).toFixed(0)} A at 36 V`)
const all = 2 * stum(1, 4) + 2 * 496 + el; console.log(`mini, both legs and arms at motor peak at once: ${all.toFixed(0)} W = ${(all / 50).toFixed(0)} / ${(all / 36).toFixed(0)} A`)
for (const [A, V] of [[25, 44], [25, 50], [25, 36], [17, 44], [35, 44]]) { let f = 1; while (stum(f, 4) > A * V) f -= .005; console.log(`cap ${A} A at ${V} V: knee and hip ${(36 * f).toFixed(1)} of 36 N.m, roll ${(18 * f).toFixed(1)} of 18 (${(100 - 100 * f).toFixed(0)} % less)`) }
for (const [m, kk, r, p] of [['RS02', k(.55, 1.22), 6, 17], ['RS06', k(.23, 1.09), 11, 36], ['RS03', k(.39, 2.36), 20, 60]] as any[]) console.log(m, `loss at 10 N.m ${(kk * 100).toFixed(0)} W, at rated ${r}: ${(kk * r * r).toFixed(0)} W`)
