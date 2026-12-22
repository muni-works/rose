// Mini: what the legs can still do on a weak pack, and how long it walks. Run: node --experimental-strip-types reserve.ts TRACE.booster.tsv...
import { readFileSync } from 'node:fs'
const k = (o: number, kt: number) => 1.5 * o / kt ** 2 * 1.3, K6 = k(.23, 1.09), W = 24.5 * 9.81, L = .19
const HOLD = 60 + 60 + 100 // computers, arms + waist holding, the other leg lightly loaded (guess)
const cat = (T: number, w: number) => 2 * (K6 * T * T + T * w / .85) + K6 * (T / 2) ** 2 // knee and hip pitch at T, hip roll at T/2
const deg = (x: number) => x >= 1 ? 'any' : (2 * Math.asin(x) * 180 / Math.PI).toFixed(0)
console.log('pack W | catching leg W | knee = hip N.m at 4 rad/s, 2 rad/s | deepest one-leg knee bend: standing still, catching at 1.5x weight (deg)')
for (const P of [2000, 1800, 1300, 1000, 750, 500]) { const f = (w: number) => { let T = 0; while (T < 36 && cat(T + .1, w) < P - HOLD) T += .1; return T }; const t = f(4); console.log(P, P - HOLD, t.toFixed(0), f(2).toFixed(0), deg(t / (W * L)), deg(t / (1.5 * W * L))) }
// walking
const J = ['Hip_Pitch', 'Hip_Roll', 'Hip_Yaw', 'Knee_Pitch', 'Ankle_Pitch', 'Ankle_Roll'], mot = ['RS06', 'RS06', 'RS02', 'RS06']
const base: Record<string, number> = { RS00: k(1.5, 1.48), RS02: k(.55, 1.22), RS06: K6, RS03: k(.39, 2.36) }, PK: Record<string, number> = { RS06: 36, RS02: 17 }, s = 24.5 * 1.06 / (19.67 * .95), sw = Math.sqrt(.95 / 1.06), cl = (x: number, m: number) => Math.max(-m, Math.min(m, x))
const F = process.argv.slice(2).map(f => { const l = readFileSync(f, 'utf8').trim().split('\n'), c = l[1].replace(/^# /, '').split('\t'); return l.slice(2).filter(x => !x.startsWith('#')).map(x => { const v = x.split('\t').map(Number); return Object.fromEntries(c.map((n, i) => [n, v[i]])) as Record<string, number> }).filter(x => x.vx !== 0 || x.wz !== 0) }).filter(x => x.length > 99)
const pw = (swap: Record<number, string>, ank: string, heat: number, el: number, mass: number) => F.map(w => w.map(x => { let p = el + 60; for (const S of ['Left', 'Right']) { const t = J.map((j, i) => i < 4 ? cl(x[`tau_${S}_${j}`] * s, PK[mot[i]]) : x[`tau_${S}_${j}`] * s), a = cl((t[4] + t[5]) / 2, 14), b = cl((t[4] - t[5]) / 2, 14); t[4] = a + b; t[5] = a - b
  t.forEach((q, i) => { const m = q * mass * x[`dq_${S}_${J[i]}`] * sw; p += m > 0 ? m / .85 : m * .85 }); for (let i = 0; i < 4; i++) p += heat * mass ** 2 * base[swap[i] ?? mot[i]] * t[i] ** 2; p += heat * mass ** 2 * base[ank] * (a * a + b * b) } return p }))
const mean = (a: number[][]) => { const f = a.flat(); return f.reduce((x, y) => x + y, 0) / f.length }
const b0 = pw({}, 'RS00', 1, 60, 1), win = Math.max(...b0.map(a => { let c = 0, m = 0; a.forEach((x, i) => { c += x; if (i >= 50) c -= a[i - 50]; if (i >= 49) m = Math.max(m, c / 50) }); return m }))
console.log(`walking: mean ${mean(b0).toFixed(0)} W, worst 1 s ${win.toFixed(0)} W; share of samples above 2000 / 1300 / 1000 / 750 W: ${[2000, 1300, 1000, 750].map(P => (100 * b0.flat().filter(x => x > P).length / b0.flat().length).toFixed(2)).join(' / ')} %`)
const R = 8.6 / 55, min = (P: number, use: number, cap = 216) => { const i = P / 44; return (cap * use * 60 / (P + i * i * R)).toFixed(0) } // pack heat from hart's 8.6 V at 55 A
for (const [n, P] of [['today', mean(b0)], ['RS03 at knees and hip roll (+1.0 kg)', mean(pw({ 1: 'RS03', 3: 'RS03' }, 'RS00', 1, 60, 25.5 / 24.5))], ['RS06 at hip yaw (+0.5 kg)', mean(pw({ 2: 'RS06' }, 'RS00', 1, 60, 25 / 24.5))], ['RS02 at ankles (+0.3 kg)', mean(pw({}, 'RS02', 1, 60, 24.8 / 24.5))], ['computer 30 W instead of 60', mean(pw({}, 'RS00', 1, 30, 1))], ['leg torques 20 % lower (gait)', mean(pw({}, 'RS00', .64, 60, 1))]] as [string, number][])
  console.log(`${n}: ${P.toFixed(0)} W -> minutes using 100/80/60 % of 216 Wh: ${min(P, 1)} / ${min(P, .8)} / ${min(P, .6)}; aged pack (80 % capacity) at 80 %: ${min(P, .8, 173)}`)
