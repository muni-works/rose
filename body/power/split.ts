// Where the mini's average pack power goes, walking and standing. Same model as load.ts
import { readFileSync } from 'node:fs'
const k = (o: number, kt: number) => 1.5 * o / kt ** 2 * 1.3, K: Record<string, number> = { RS00: k(1.5, 1.48), RS02: k(.55, 1.22), RS06: k(.23, 1.09), RS03: k(.39, 2.36), RS04: k(.16, 2.1) }
const PK: Record<string, number> = { RS00: 14, RS02: 17, RS06: 36, RS03: 60, RS04: 120 }, J = ['Hip_Pitch', 'Hip_Roll', 'Hip_Yaw', 'Knee_Pitch', 'Ankle_Pitch', 'Ankle_Roll']
const cl = (x: number, m: number) => Math.max(-m, Math.min(m, x)), s = 24.5 * 1.06 / (19.67 * .95), sw = Math.sqrt(.95 / 1.06), avg = (a: number[]) => a.reduce((p, x) => p + x, 0) / a.length
const R = process.argv.slice(2).flatMap(f => { const L = readFileSync(f, 'utf8').trim().split('\n'), c = L[1].replace(/^# /, '').split('\t'); return L.slice(2).filter(l => !l.startsWith('#')).map(l => { const v = l.split('\t').map(Number); return Object.fromEntries(c.map((x, i) => [x, v[i]])) as Record<string, number> }) })
for (const [lab, S] of [['walking', R.filter(x => x.vx !== 0 || x.wz !== 0)], ['zero command', R.filter(x => x.vx === 0 && x.wz === 0)]] as [string, Record<string, number>[]][]) {
  const cu = Object.fromEntries(['hip pitch', 'hip roll', 'hip yaw', 'knee', 'ankles'].map(n => [n, 0])) as Record<string, number>, bias: Record<string, number> = {}; let pos = 0, neg = 0, tr = 0
  const mot = ['RS06', 'RS06', 'RS02', 'RS06'], nm = Object.keys(cu)
  for (const side of ['Left', 'Right']) { const mt = J.map(j => avg(S.map(x => x[`tau_${side}_${j}`] * s)))
    for (const x of S) { const t = J.map((j, i) => x[`tau_${side}_${j}`] * s), w = J.map(j => x[`dq_${side}_${j}`] * sw)
      for (let i = 0; i < 4; i++) { t[i] = cl(t[i], PK[mot[i]]); cu[nm[i]] += K[mot[i]] * t[i] ** 2 / S.length }
      const a = cl((t[4] + t[5]) / 2, 14), b = cl((t[4] - t[5]) / 2, 14); t[4] = a + b; t[5] = a - b; cu.ankles += K.RS00 * (a * a + b * b) / S.length
      t.forEach((a, i) => { const p = a * w[i]; if (p > 0) pos += p / S.length; else neg += p / S.length }) }
    for (let i = 0; i < 6; i++) bias[side + ' ' + J[i]] = mt[i] }
  const heat = Object.values(cu).reduce((a, b) => a + b, 0), gear = pos / .85 - pos, back = neg * .85
  console.log(`${lab} (${S.length} samples, ${avg(S.map(x => Math.abs(x.vx))).toFixed(2)} m/s): winding heat ${heat.toFixed(0)} W [${Object.entries(cu).map(([a, b]) => a + ' ' + b.toFixed(0)).join(', ')}]; mech out ${pos.toFixed(0)}, back in ${neg.toFixed(0)}, gear/driver ${(gear + neg * -.15).toFixed(0)}; legs total ${(heat + pos / .85 + back).toFixed(0)} W; + computer 60 + arms/waist 60 = ${(heat + pos / .85 + back + 120).toFixed(0)} W`)
  console.log('   mean torque', Object.entries(bias).map(([a, b]) => a.replace('_', ' ') + ' ' + b.toFixed(1)).join(', '))
}
console.log('hold-only winding heat per N.m^2:', Object.entries(K).map(([a, b]) => a + ' ' + b.toFixed(3)).join(' '))
