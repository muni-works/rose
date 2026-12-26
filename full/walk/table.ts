// rook full's walk (walk.json, on the mini's scale): `normal` 0.4 m/s, straighter standing knee. `short` 0.55 m/s for short stretches, that's the old walk with its knee more bent: it catches more shoves. Simulation only, no motor measured.
// The mini's simulation with rook full's hip order and leg lengths, printed for 1.82 m and 70 kg. Run: node table.ts [normal|short] [plain|shoves] [part] [parts]
// The old walk at 0.4 m/s: VX=.31 node table.ts short
import { readFileSync } from 'node:fs'
process.env.GEO ??= '{"order":"pyr","zp":-0.041,"zr":-0.13,"yr":0.078,"zk":-0.316,"dt":0.01443,"ds":0.01443,"knees":2}'
const { run } = await import('../../mini/walk/new-legs/walk.ts')
const [,, name = 'normal', set = 'plain', part = '0', parts = '1'] = process.argv, KM = 4.29, KV = 1.29, KW = 1 / Math.sqrt(1.6636), DEG = 57.3 // mini -> full: torque, speed, joint speed
const { vx: v0, step, width, h, vmax, B, ...g } = JSON.parse(readFileSync(new URL('walk.json', import.meta.url), 'utf8'))[name], J = 8, n = set === 'plain' ? 8 : 24, vx = +(process.env.VX ?? v0)
const sq = [0, 0, 0, 0], ts: number[] = [], kn: number[] = []; let c = 0, up = 0, runs = 0, sp = 0
for (let s = +part; s < n; s += +parts) { const a = s * Math.PI / 4, r: any = run({ push: set === 'plain' ? [] : [{ t: 3.1 + .037 * s, J: [J * Math.cos(a), J * Math.sin(a), 0] }], est: 1, play: .25, legs: true, lim: 28, B, step, width, h, vmax, g: { fx: 0, ...g }, vx, vlim: 7.6, T: set === 'plain' ? 7 : 5.6, seed: (set === 'plain' ? 500 : 700) + s } as any)
  runs++; if (r.fall === null) up++; const end = r.fall === null ? r.n : Math.max(0, r.n - 700)
  for (let k = 3000; k < end; k++) for (const i of [0, 1]) { for (let j = 0; j < 4; j++) sq[j] += (r.tqAll[j][2 * k + i] * KM) ** 2; c++; if (r.ph[2 * k] === 1 + i) kn.push(r.kq[2 * k + i] * DEG) }
  // one leg's current at 36 V, average over 0.3 s
  for (const i of [0, 1]) { const w = Math.round(300 * KW), A = [0]; for (let k = 0; k < end; k++) { let p = 0; for (let j = 0; j < 6; j++) { const t = r.tqAll[j][2 * k + i] * KM, m = t * r.wAll[j][2 * k + i] * KW; p += (m > 0 ? m / .85 : m * .85) + (j < 3 ? .0707 : j === 3 ? .0707 / 2 : .02) * t * t } A.push(A[k] + p) } let hi = 0; for (let k = Math.max(w, 1000); k <= end; k++) hi = Math.max(hi, (A[k] - A[k - w]) / w / 36); if (r.fall === null) ts.push(hi) }
  if (end > 3400) sp += (r.px[r.n - 1] - r.px[3400]) / (r.n - 3401) * 1000 * KV }
const f = sq.map(v => Math.sqrt(v / c)), av = (a: number[]) => a.reduce((x, y) => x + y, 0) / a.length
console.log(`${name}, ${set}: up ${up} of ${runs}` + (set === 'plain' ? `, ${(sp / runs).toFixed(2)} m/s` : ''), `| average N.m: forward/back ${f[0].toFixed(0)}, turn ${f[1].toFixed(0)}, sideways ${f[2].toFixed(0)}, knee's two motors ${f[3].toFixed(0)} | standing knee ${av(kn).toFixed(0)} degrees | one leg at most ${Math.max(...ts).toFixed(0)} A over 0.3 s`)
