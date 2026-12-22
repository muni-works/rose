// Does the short neck's lock clear lip, plate and shoulder motors while it leans? Clash check of lock_and_catch.loon, 0 to 15.3 deg, to the side, front, back and toward the latch. Does it only turn with latch pressed and bolt down, and do the nod's hard ends hold?
//   VCAD=.. CLASH=.. taskset -c 0-5 nice -n 15 node lock_and_catch.mjs [step 0.2] [side | front | back | latch | turn | nod] [one angle only, or for turn the number of the case, 1 to 5]
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
const { VCAD, CLASH } = process.env, step = process.argv[2] || '0.2', way = process.argv[3] || 'side', dir = mkdtempSync(join(tmpdir(), 'shortlock-'))
if (!VCAD || !CLASH) throw Error('set VCAD and CLASH')
const src = readFileSync(join(dirname(fileURLToPath(import.meta.url)), 'lock_and_catch.loon'), 'utf8').split('[root ')[0]
const lean = ['head-half', 'bearing', 'turning', 'motor-nod', 'motor-turn', 'plug', 'plug-nod', 'switches', 'coil', 'nod-stops', 'torso-half', 'pins', 'latch', 'bolt', 'bolt-coil'], still = ['lip', 'plate', 'shoulder', 'shoulder-far']
const run = (c, a, ok = []) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e && !ok.includes(e.code) ? rej(Error((err || e.message).slice(-900))) : res(o)))
// each plug sits in its motor, that's no clash
const joined = new Set(['motor_turn plug', 'motor_nod plug_nod'])
let bad = 0
// lean, turn, press, bolt, whether a clash is what we want, nod
const poses = way === 'nod' ? [[32.5, false], [35.5, true], [-19.5, false], [-23, true]].map(([n, want]) => [0, 0, 0, 1, want, n]) : way === 'turn' ? [[0, 6, 3, 0, false], [0, 25, 3, 0, false], [0, 45, 3, 0, false], [0, 6, 0, 0, true], [0, 6, 3, 1, true]] : (process.argv[4] ? [+process.argv[4]] : [0, 4, 8, 15.3]).map(t => [t, 0, 0, 1, false])
const only = process.argv[4], picked = !only ? poses : way === 'nod' ? poses.filter(p => p[5] === +only) : way === 'turn' ? [poses[only - 1]] : poses
if (!picked.length || !picked[0]) throw Error('no such case')
for (const [t, turn, press, bolt, want, nod = 0] of picked) {
  const parts = [...lean.map(n => [n, `[leaning ${n}]`]), ...still.map(n => [n, n === 'shoulder-far' ? '[rotate 0 0 180.0 shoulder]' : n]), ...(t ? [] : [['crush', 'crush']])], id = n => n.replaceAll('-', '_')
  const f = join(dir, `${way}${t}_${turn}_${press}_${bolt}_${nod}`)
  writeFileSync(f + '.loon', src.replace('[let LEAN 0.0]', `[let LEAN ${t.toFixed(1)}]`).replace('[let FRONT 0.0]', `[let FRONT ${{ front: '1.0', back: '-1.0', latch: '-0.5' }[way] || '0.0'}]`)
    .replace('[let NOD 0.0]', `[let NOD ${nod.toFixed(1)}]`).replace('[let TURN 0.0]', `[let TURN ${turn.toFixed(1)}]`).replace('[let PRESS 0.0]', `[let PRESS ${press.toFixed(1)}]`).replace('[let BOLT 1.0]', `[let BOLT ${bolt.toFixed(1)}]`) +
    `\n[assembly #[${parts.map(([n, e]) => `[part "${id(n)}" ${e} "steel"]`).join('\n')}] #[${parts.map(([n]) => `[instance "${id(n)}" "${id(n)}" 0 0 0]`).join(' ')}] #[${parts.slice(1).map(([n]) => `[fixed-joint "${id(n)}_m" "head_half" 0 0 0 "${id(n)}" 0 0 0]`).join(' ')}] "head_half"]\n`)
  await run(VCAD, ['export', f + '.loon', f + '.vcad'])
  const c = JSON.parse(await run(CLASH, ['--step', step, '--half', '62', '--cell', '1.0', f + '.vcad'], [1])).clashes.filter(c => c.mm3 > 0 && !joined.has([c.a, c.b].sort().join(' ')))
  bad += want ? !c.length : c.length
  console.log(`${way === 'nod' ? `nod ${nod} deg (${want ? 'must block' : 'must be free'})` : way === 'turn' ? `turned ${turn} deg, latch ${press ? 'pressed' : 'up'}, bolt ${bolt ? 'up' : 'down'} (${want ? 'must block' : 'must be free'})` : `${way} ${t} deg`}, ${step} mm grid: ${c.length ? c.map(c => `${c.a}/${c.b} ${c.mm3} mm3 at ${JSON.stringify(c.min)}..${JSON.stringify(c.max)}`).join('\n   ') : 'no clashes'}`)
}
process.exit(bad ? 1 : 0)
