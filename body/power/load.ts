// Current per limb port and from the pack, mini and full. Run:
//   node --experimental-strip-types load.ts TRACE.booster.tsv...
// P = positive mech / ETA + k*HOT*tau^2. Walking: K1 hardware traces, scaled. Everything else: simple statics, one time series per case.
import { readFileSync } from 'node:fs'
const ETA = .85, HOT = 1.3, g = 9.81, DT = .005 // ETA: gear+iron+driver (guess). HOT: copper at ~100 C against 25 C
const k = (o: number, kt: number) => 1.5 * o / kt ** 2 * HOT
const M = { RS00: { k: k(1.5, 1.48), pk: 14 }, RS02: { k: k(.55, 1.22), pk: 17 }, RS06: { k: k(.23, 1.09), pk: 36 }, RS04: { k: k(.16, 2.1), pk: 120 } }
type Mot = keyof typeof M
const J = ['Hip_Pitch', 'Hip_Roll', 'Hip_Yaw', 'Knee_Pitch', 'Ankle_Pitch', 'Ankle_Roll']
type R = { kg: number, m: number, mot: Mot[], ank: Mot, L: number, squat: number, step: number, elec: number, other: number, swing: number }
const ROB: Record<string, R> = { // elec: computers + idle motors; other: arms + waist holding posture; swing: lifting the free leg. W, guesses
  mini: { kg: 24.5, m: 1.06, mot: ['RS06', 'RS06', 'RS02', 'RS06'], ank: 'RS00', L: .19, squat: .15, step: .10, elec: 60, other: 60, swing: 20 },
  full: { kg: 45, m: 1.7, mot: ['RS04', 'RS04', 'RS04', 'RS04'], ank: 'RS02', L: .322, squat: .30, step: .17, elec: 80, other: 180, swing: 60 } }
const clip = (x: number, m: number) => Math.max(-m, Math.min(m, x))
const mech = (p: number) => p > 0 ? p / ETA : p * ETA
const win = (a: number[], dt: number, T: number) => { const n = Math.max(1, Math.round(T / dt)); if (a.length < n) return a.reduce((s, x) => s + x, 0) * dt / T; let s = 0, b = -1e9; for (let i = 0; i < a.length; i++) { s += a[i]; if (i >= n) s -= a[i - n]; if (i >= n - 1) b = Math.max(b, s / n) } return b }
const run = (a: number[], dt: number, lim: number) => { let c = 0, b = 0; for (const x of a) { c = x > lim ? c + 1 : 0; b = Math.max(b, c) } return b * dt }
const avg = (a: number[]) => a.reduce((s, x) => s + x, 0) / a.length
const files = process.argv.slice(2).map(f => { const L = readFileSync(f, 'utf8').trim().split('\n'), c = L[1].replace(/^# /, '').split('\t'); return L.slice(2).filter(l => !l.startsWith('#')).map(l => { const v = l.split('\t').map(Number); return Object.fromEntries(c.map((x, i) => [x, v[i]])) }) })
const f1 = (x: number) => x.toFixed(1).padStart(6)
for (const [n, r] of Object.entries(ROB)) {
  const s = r.kg * r.m / (19.67 * .95), sw = Math.sqrt(.95 / r.m), K = M[r.mot[0]].k, A = M[r.ank].k, W = r.kg * g
  const port = (lab: string, a: number[], dt: number) => console.log(`  leg  ${lab.padEnd(26)} peak ${f1(Math.max(...a))} W  1 s ${f1(win(a, dt, 1))}  10 s ${f1(win(a, dt, 10))} W | at 44 V ${f1(Math.max(...a) / 44)} / ${f1(win(a, dt, 1) / 44)} / ${f1(win(a, dt, 10) / 44)} A`)
  const pack = (lab: string, a: number[], dt: number) => { const o = [50, 36].map(V => { const i = a.map(p => p / V); return `${V} V: mean ${f1(avg(i))} 1 s ${f1(win(i, dt, 1))} peak ${f1(Math.max(...i))} A, >28 A ${run(i, dt, 28).toFixed(2)} s, >60 A ${run(i, dt, 60).toFixed(2)} s` }); console.log(`  PACK ${lab.padEnd(26)} ${o.join(' | ')}`) }
  console.log(`\n== ${n}`)
  // walking, each recording on its own so windows don't cross files
  let bl: number[][] = [], bp: number[][] = [], dts = 0
  for (const F of files) { const w = F.filter(x => x.vx !== 0 || x.wz !== 0); if (w.length < 100) continue; const dt = (w.at(-1)!.t_policy_s - w[0].t_policy_s) / (w.length - 1); dts = dt
    const L = ['Left', 'Right'].map(S => w.map(x => { const q = J.map(j => x[`dq_${S}_${j}`] * sw), t = J.map((j, i) => i < 4 ? clip(x[`tau_${S}_${j}`] * s, M[r.mot[i]].pk) : x[`tau_${S}_${j}`] * s)
      const a = clip((t[4] + t[5]) / 2, M[r.ank].pk), b = clip((t[4] - t[5]) / 2, M[r.ank].pk); t[4] = a + b; t[5] = a - b // two ankle motors, capped
      let p = 0; t.forEach((a, i) => p += mech(a * q[i])); for (let i = 0; i < 4; i++) p += M[r.mot[i]].k * t[i] ** 2; return p + A * (a * a + b * b) }))
    bl.push(...L); bp.push(w.map((_, i) => L[0][i] + L[1][i] + r.elec + r.other)) }
  const worst = (a: number[][], T: number) => Math.max(...a.map(x => win(x, dts, T))); const all = bl.flat()
  console.log(`  leg  walk (${files.length} recordings, dt ${dts.toFixed(3)}) mean ${f1(avg(all))} 99% ${f1(all.slice().sort((a, b) => a - b)[Math.floor(.99 * all.length)])} peak ${f1(Math.max(...all))} 1 s ${f1(worst(bl, 1))} 10 s ${f1(worst(bl, 10))} W | at 44 V peak ${f1(Math.max(...all) / 44)} 1 s ${f1(worst(bl, 1) / 44)} 10 s ${f1(worst(bl, 10) / 44)} A; longest over 25 A ${Math.max(...bl.map(a => run(a, dts, 25 * 44))).toFixed(2)} s, over 17 A ${Math.max(...bl.map(a => run(a, dts, 17 * 44))).toFixed(2)} s`)
  for (const V of [50, 36]) console.log(`  PACK walk at ${V} V: mean ${f1(avg(bp.flat()) / V)} worst 10 s ${f1(worst(bp, 10) / V)} 1 s ${f1(worst(bp, 1) / V)} peak ${f1(Math.max(...bp.flat()) / V)} A, longest >28 A ${Math.max(...bp.map(a => run(a, dts, 28 * V))).toFixed(2)} s, >60 A ${Math.max(...bp.map(a => run(a, dts, 60 * V))).toFixed(2)} s`)
  // leg carrying `load` N at crouch depth y moving at v: knee, hip pitch 0.6 of knee (trunk lean), hip roll and ankle levers
  const legP = (F: number, y: number, v: number, one: boolean) => { const h = Math.acos(1 - y / (2 * r.L)), kn = F * r.L * Math.sin(h), roll = one ? F * .08 * r.m / 1.7 : 0, an = F * .04 * r.m / 1.7
    return { p: mech(F * v) + K * (kn ** 2 + (.6 * kn) ** 2 + roll ** 2) + A * 2 * (an / 2) ** 2, kn } }
  const ts = (T: number, f: (t: number) => number) => Array.from({ length: Math.round(T / DT) }, (_, i) => f(i * DT))
  let kn = 0
  const sq = ts(20, t => { const a = Math.PI * t, y = r.squat * (1 - Math.cos(a)) / 2, yd = r.squat * Math.PI * Math.sin(a) / 2, ydd = r.squat * Math.PI ** 2 * Math.cos(a) / 2, q = legP(W / 2 * (1 - ydd / g), y, -yd, false); kn = Math.max(kn, q.kn); return q.p })
  port(`squat every 2 s (knee ${kn.toFixed(0)})`, sq, DT); pack('squat every 2 s', sq.map(p => 2 * p + r.elec + r.other), DT)
  const deep = 2 * r.L * (1 - Math.cos(65 * Math.PI / 180))
  for (const [lab, T, x] of [['stand up in 1.5 s', 1.5, 1], ['get up, 1.5x load, 1.5 s', 1.5, 1.5], ['stand up on one leg 1.5 s', 1.5, 2]] as [string, number, number][]) { kn = 0
    const a = ts(T, t => { const u = t / T, y = deep * (1 - (u - Math.sin(2 * Math.PI * u) / (2 * Math.PI))), v = deep / T * (1 - Math.cos(2 * Math.PI * u)); const q = legP(W / 2 * x, y, v, x === 2); kn = Math.max(kn, q.kn); return q.p })
    port(`${lab} (knee ${kn.toFixed(0)})`, a, DT); pack(lab, a.map(p => (x === 2 ? 1 : 2) * p + r.elec + r.other), DT) }
  kn = 0; const up = (t: number) => { const u = t / .7, y = (r.step + .02) * (1 - (u - Math.sin(2 * Math.PI * u) / (2 * Math.PI))), v = (r.step + .02) / .7 * (1 - Math.cos(2 * Math.PI * u)), q = legP(W, y, v, true); kn = Math.max(kn, q.kn); return q.p }
  const st = ts(20, t => { const q = t % 2; return q < .7 ? up(q) : q < 1 ? legP(W / 2, .02, 0, false).p : r.swing }); const st2 = st.map((_, i) => st[(i + Math.round(1 / DT)) % st.length])
  port(`stairs ${r.step} m, 1 step/s (knee ${kn.toFixed(0)})`, st, DT); pack('stairs', st.map((p, i) => p + st2[i] + r.elec + r.other), DT)
  const pk = M[r.mot[0]].pk, stum = ts(1.5, t => { const f = t < .3 ? 1 : t < .8 ? .5 : .2, w = t < .3 ? 4 : t < .8 ? 1 : 0; return 2 * (K * (f * pk) ** 2 + f * pk * w / ETA) + K * (f * .5 * pk) ** 2 })
  port(`stumble, knee+hip at peak`, stum, DT); pack('stumble, one leg + arms', stum.map(p => p + r.elec + 2 * r.other + r.swing), DT)
  const lim = (P: number) => { let q = 0; while (2 * (K * q * q + q * 2 / ETA) < P && q < pk) q += .5; return q }
  console.log(`  knee and hip pitch each get at most: ${lim(748).toFixed(0)} N.m at 17 A, ${lim(1100).toFixed(0)} at 25 A (44 V, 2 rad/s); motor peak ${pk}`)
}
// sustained rms for the pack (recordings are 27 s at most, looped to fill 60 s)
for (const [n, r] of Object.entries(ROB)) { let out: string[] = []
  const s = r.kg * r.m / (19.67 * .95), sw = Math.sqrt(.95 / r.m), A = M[r.ank]
  for (const V of [50, 36]) { let hi = 0
    for (const F of files) { const w = F.filter(x => x.vx !== 0 || x.wz !== 0); if (w.length < 100) continue
      const i = w.map(x => { let P = r.elec + r.other; for (const S of ['Left', 'Right']) { const t = J.map((j, i) => i < 4 ? clip(x[`tau_${S}_${j}`] * s, M[r.mot[i]].pk) : x[`tau_${S}_${j}`] * s), a = clip((t[4] + t[5]) / 2, A.pk), b = clip((t[4] - t[5]) / 2, A.pk); t[4] = a + b; t[5] = a - b; t.forEach((a, i) => P += mech(a * x[`dq_${S}_${J[i]}`] * sw)); for (let i = 0; i < 4; i++) P += M[r.mot[i]].k * t[i] ** 2; P += A.k * (a * a + b * b) } return P / V })
      hi = Math.max(hi, Math.sqrt(avg(i.map(x => x * x)))) }
    out.push(`${V} V rms ${hi.toFixed(1)} A`) }
  console.log('RMS', n, out.join(', ')) }
