// Does the mini's turn stop fit, move freely, block where it should? Moves mini_stop.loon and checks for clashes, then the hand numbers.
//   VCAD=.. CLASH=.. taskset -c 0-5 node neck_mini_stop.mjs [step 0.1]
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { treeSum } from './tree_sum.mjs'
const { VCAD, CLASH } = process.env, step = process.argv[2] || '0.1', dir = mkdtempSync(join(tmpdir(), 'ministop-'))
if (!VCAD || !CLASH) throw Error('set VCAD and CLASH')
const src = readFileSync(join(dirname(fileURLToPath(import.meta.url)), 'mini_stop.loon'), 'utf8')
const N = ['post', 'strap', 'dog', 'cover', 'cover2', 'screws']
const asm = `\n[material "a" 0.5 0.5 0.5 0.1 0.5]\n[assembly #[${N.map(n => `[part "${n}" ${n} "a"]`).join('\n')}] #[${N.map(n => `[instance "${n}" "${n}" 0 0 0]`).join(' ')}] #[${N.slice(1).map(n => `[fixed-joint "${n}_m" "post" 0 0 0 "${n}" 0 0 0]`).join(' ')}] "post"]\n`
const run = (c, a, ok = []) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e && !ok.includes(e.code) ? rej(Error((err || e.message).slice(-900))) : res(o)))
const set = (s, k, v) => { const a = `[let ${k} 0.0]`; if (!s.includes(a)) throw Error('no ' + a); return s.replace(a, `[let ${k} ${v.toFixed(2)}]`) }
// [yaw, + lug pulled, - lug pulled, what must happen]
const poses = [[0, 0, 0], [57, 0, 0], [-57, 0, 0], [61.9, 4.5, 0], [66.3, 8.9, 0], [-66.3, 0, 8.9], [0, 8.9, 8.9], [59, 0, 0, 'dog/strap'], [-59, 0, 0, 'dog/strap'], [66.3, 10, 0, 'post/strap'], [-66.3, 0, 10, 'post/strap']]
let bad = 0
const check = async ([y, a, b, want]) => {
  const f = join(dir, `y${y}_${a}_${b}`); writeFileSync(f + '.loon', [['YAW', y], ['PULL-A', a], ['PULL-B', b]].reduce((s, [k, v]) => set(s, k, v), src) + asm)
  await run(VCAD, ['export', f + '.loon', f + '.vcad'])
  const c = JSON.parse(await run(CLASH, ['--step', step, '--half', '42', '--cell', '0.5', f + '.vcad'], [1])).clashes.filter(c => c.mm3 > 0), got = c.map(c => [c.a, c.b].sort().join('/'))
  const ok = want ? got.length === 1 && got[0] === want : !c.length; if (!ok) bad++
  console.log(`${ok ? 'ok   ' : 'WRONG'} yaw ${y}, lugs pulled ${a} and ${b}: ${c.length ? c.map(c => `${c.a}/${c.b} ${c.mm3} mm3 at ${JSON.stringify(c.min)}..${JSON.stringify(c.max)}`).join('; ') : 'no clashes'}${want ? ` (must touch: ${want})` : ''}  ${treeSum(f + '.vcad')}`)
}
await Promise.all([0, 1, 2].map(async () => { while (poses.length) await check(poses.shift()) }))
// Strap: soft 1.4301, 1.7 x 1.8 at r 16.45, 105.5 deg free on each side. Stress = yield + k * stretch (guess, fits 240 at yield and about 400 at 10 %). Friction in the groove makes the pull
// fall off along the strap, so it stretches most next to the lug. It has to take 2.06 J: 6 N·m until nerv cuts after 12 ms, plus 100 uF
const A = 1.7 * 1.8, r = 16.45, rad = Math.PI / 180, n = 200, dx = r * 105.5 * rad / n, stroke = r * 9 * rad
for (const [name, y, k, mu] of [['weakest batch, 60 °C, greased', 210 * .9, 1500, 0], ['weakest batch we accept (240 at 20 °C), 60 °C, greased', 216, 1500, 0], ['middle', 260, 1700, .08], ['strongest batch, -20 °C, dry', 300 * 1.2, 2000, .15]]) {
  let s = 0, F = A * y, E = 0, top = 0
  for (let sig = y; s < stroke; sig += .25) { let d = 0; top = 0; for (let i = 0; i < n; i++) { const e = Math.max(0, (sig * Math.exp(-mu * i * dx / r) - y) / k); d += e * dx; top = Math.max(top, e) } E += (F + A * sig) / 2 * (Math.min(d, stroke) - s); s = Math.min(d, stroke); F = A * sig }
  console.log(`${name}: gives way at ${(A * y * r / 1e3).toFixed(0)} N·m, ${(F * r / 1e3).toFixed(0)} at the end, takes up ${(E / 1e3).toFixed(1)} J over 9 deg${E < 2060 ? ', NOT ENOUGH' : ''}; most stretch ${(top * 100).toFixed(0)} %`) }
// Torque the head needs, against the 1.0 N·m limit
{ const lean = 1.65 * 9.81 * .014 * Math.SQRT1_2, acc = .14, fric = .94 * .14, parts = c => [lean, acc, fric * c, c > 1 ? .05 : .02]
  for (const [n, c] of [['warm', 1], ['cold, motor friction 2.5 times (guess)', 2.5]]) { const p = parts(c), t = p.reduce((a, b) => a + b); console.log(`needed ${n}: lean 45 deg ${p[0].toFixed(2)} + speeding up ${p[1]} + motor friction ${p[2].toFixed(2)} + coil ${p[3]} = ${t.toFixed(2)} N·m, ${(1 / t).toFixed(1)} times covered by 1.0`) } }
console.log(bad ? `${bad} POSITIONS WRONG` : 'all positions as wanted'); process.exit(bad ? 1 : 0)
