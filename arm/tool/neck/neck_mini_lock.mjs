// Does the mini's latch hold, let go and move freely? Moves mini_lock.loon through its positions, checks each for clashes, then the hand numbers.
//   VCAD=.. CLASH=.. taskset -c 0-5 node neck_mini_lock.mjs [step 0.1] [free | held | all] [part, e.g. 1/3, to run several side by side]
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { treeSum } from './tree_sum.mjs'
const { VCAD, CLASH } = process.env, step = process.argv[2] || '0.1', dir = mkdtempSync(join(tmpdir(), 'minilock-'))
if (!VCAD || !CLASH) throw Error('set VCAD and CLASH')
const src = readFileSync(join(dirname(fileURLToPath(import.meta.url)), 'mini_lock.loon'), 'utf8')
const N = ['body', 'head_half', 'tooth', 'lever', 'pivot_pin', 'spring', 'leaf', 'contact', 'switch_base']
const asm = `\n[material "a" 0.5 0.5 0.5 0.1 0.5]\n[assembly #[${N.map(n => `[part "${n}" ${n.replace('_', '-')} "a"]`).join('\n')}] #[${N.map(n => `[instance "${n}" "${n}" 0 0 0]`).join(' ')}] #[${N.slice(1).map(n => `[fixed-joint "${n}_m" "body" 0 0 0 "${n}" 0 0 0]`).join(' ')}] "body"]\n`
const run = (c, a, ok = []) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e && !ok.includes(e.code) ? rej(Error((err || e.message).slice(-900))) : res(o)))
const set = (s, k, v) => { const a = `[let ${k} 0.0]`; if (!s.includes(a)) throw Error('no ' + a); return s.replace(a, `[let ${k} ${v.toFixed(2)}]`) }
// [turn, tooth pulled out, head lifted, what must happen]. On the wall the tooth is 2.0 out; its corners leave the round wall at 1.8
const free = 'free', held = 'head_half/tooth', stop = 'body/lever'
const poses = [[0, 0, 0, free], [0, .8, 0, free], [0, 1.2, 0, free], [0, 1.6, 0, free], [0, 2.4, 0, free], ...[3, 10, 20, 30, 40, 45].map(t => [t, 2.05, 0, free]), [45, 2.4, 0, free], [45, 2.05, 4, free], [45, 2.05, 9, free],
  [1, 0, 0, held], [-1, 0, 0, held], [1, 1, 0, held], [1, 1.6, 0, held], [0, 2.7, 0, stop]]
const only = process.argv[3]; if (only && only !== 'all') poses.splice(0, 99, ...poses.filter(p => (p[3] === free) === (only === 'free')))
if (process.argv[4]) { const [k, n] = process.argv[4].split('/').map(Number); poses.splice(0, 99, ...poses.filter((_, i) => i % n === k - 1)) }
let bad = 0
const check = async ([t, p, l, want]) => {
  const f = join(dir, `t${t}_${p}_${l}`); writeFileSync(f + '.loon', [['TURN', t], ['PRESS', p], ['LIFT', l]].reduce((s, [k, v]) => set(s, k, v), src) + asm)
  await run(VCAD, ['export', f + '.loon', f + '.vcad'])
  const c = JSON.parse(await run(CLASH, ['--step', step, '--half', '37', '--cell', '0.5', f + '.vcad'], [1])).clashes.filter(c => c.mm3 > 0)
  const got = c.map(c => [c.a, c.b].sort().join('/')), ok = want === free ? !c.length : got.includes(want) && (want === stop || got.length === 1)
  if (!ok) bad++
  console.log(`${ok ? 'ok   ' : 'WRONG'} turn ${t}, tooth ${p} out, lifted ${l}: ${c.length ? c.map(c => `${c.a}/${c.b} ${c.mm3} mm3 at ${JSON.stringify(c.min)}..${JSON.stringify(c.max)}`).join('; ') : 'no clashes'}${want === free ? '' : ` (must touch: ${want})`}  ${treeSum(f + '.vcad')}`)
}
await Promise.all([0, 1].map(async () => { while (poses.length) await check(poses.shift()) }))
// Tooth 6 x 3.5 steel, pushed sideways at r 22.3 by the notch, held by the guide from r 23.9 on; notch in 7075
for (const M of [6, 15, 30]) { const F = M / .0223; console.log(`${M} N·m on the latch: ${F.toFixed(0)} N, tooth ${(F * 2.6 / (3.5 * 36 / 6)).toFixed(0)} MPa bending, ${(F / 21).toFixed(0)} shear, notch wall ${(F / (2 * 3.5)).toFixed(0)} MPa pressure`) }
// Knocks, as a steady load: 9.5 N at the rod (10 minus rose's light spring). The rod only pushes forward, on an arm of 10.2 mm round the lever's pin; the tooth slides out towards 155 deg, arm 12.4
{ const tooth = 6 * 3.55 * 10.3 * 7.85e-6, T = 9.5 * 10.2, k = 12.4 * tooth, c = -.906, s = .423, at = a => (T / a / 9.81).toFixed(0)
  for (const rod of [.003, .004, .005]) console.log(`rod ${rod * 1e3} g, tooth ${(tooth * 1e3).toFixed(1)} g: latch moves at ${at(rod * 10.2 + k * c)} g from the front, ${at(rod * 10.2)} if the tooth doesn't help, ${at(-k * c)} from behind, ${at(k * s)} from the side`) }
// SEAT: the strip leaves its contact after 1.0 mm. Gap there when the tooth is p out
console.log('SEAT gap: ' + [1, 1.2, 1.6, 1.8, 2.4].map(p => `${p} mm out ${((p - 1) * 8.55 / 6.5).toFixed(2)} mm`).join(', ') + '; the tooth lets go at 1.8')
console.log(bad ? `${bad} POSITIONS WRONG` : 'all positions as wanted'); process.exit(bad ? 1 : 0)
