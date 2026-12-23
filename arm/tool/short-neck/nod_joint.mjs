// Clash check of nod_joint.loon over the whole nod, with the tight spot under the motor at its worst.
//   VCAD=.. CLASH=.. nice -n 15 node nod_joint.mjs [step 0.2] [case, or all]     node nod_joint.mjs list
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { springs } from './nod_springs.mjs'
const cases = { level: [{}], tight: [{ TIGHT: 1 }], 'tight-long': [{ TIGHT: 1, LONG: 0.6 }], short: [{ LONG: -0.6 }] }
for (const a of [10, 19.7, -10, -18.7]) cases[`nod${a}`] = [{ NOD: a }]
Object.assign(cases, { 'stop-down': [{ NOD: 21.5 }, ['lugs stops']], 'stop-back': [{ NOD: -20.5 }, ['lugs stops']] })
if (process.argv[2] === 'list') { console.log(Object.keys(cases).join('\n')); process.exit() }
const { VCAD, CLASH } = process.env, step = process.argv[2] || '0.2', pick = process.argv[3] || 'all', dir = mkdtempSync(join(tmpdir(), 'nodjoint-'))
if (!VCAD || !CLASH) throw Error('set VCAD and CLASH')
if (pick !== 'all' && !cases[pick]) throw Error('no such case')
const src = readFileSync(join(dirname(fileURLToPath(import.meta.url)), 'nod_joint.loon'), 'utf8').split('[root ')[0]
const parts = ['holder', 'shoulder', 'lid', 'motor', 'output-pins', 'magnet', 'lugs', 'seat', 'bearing-right', 'bearing-left', 'springs', 'pins', 'bars', 'fan', 'coil', 'front-board', 'head-wall', 'sensor', 'clutch-disc', 'linings', 'press-ring', 'stops', 'screw-heads', 'rubber', 'arm-right', 'arm-left']
// one piece or fixed to each other: these may overlap
const joined = ['holder lid', 'holder shoulder', 'lugs shoulder', 'lid shoulder', 'holder lugs', 'motor output_pins', 'arm_right stops', 'arm_left stops', 'arm_right bars', 'arm_left bars', 'holder pins', 'holder seat', 'lugs seat']
const run = (c, a, ok = []) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e && !ok.includes(e.code) ? rej(Error((err || e.message).slice(-900))) : res(o)))
const id = n => n.replaceAll('-', '_')
let bad = 0
for (const [name, [set, want]] of Object.entries(cases).filter(([n]) => pick === 'all' || n === pick)) {
  let s = src
  for (const [k, v] of Object.entries({ ...set, ...springs(set.NOD ?? 0) })) { const n = s.replace(new RegExp(`^\\[let ${k} [-0-9.]+\\]`, 'm'), `[let ${k} ${v.toFixed(2)}]`); if (!s.includes(`[let ${k} `)) throw Error('not set: ' + k); s = n }
  const f = join(dir, name)
  writeFileSync(f + '.loon', s + `\n[assembly #[${parts.map(n => `[part "${id(n)}" ${n} "steel"]`).join('\n')}] #[${parts.map(n => `[instance "${id(n)}" "${id(n)}" 0 0 0]`).join(' ')}] #[${parts.slice(1).map(n => `[fixed-joint "${id(n)}_m" "holder" 0 0 0 "${id(n)}" 0 0 0]`).join(' ')}] "holder"]\n`)
  await run(VCAD, ['export', f + '.loon', f + '.vcad'])
  const c = JSON.parse(await run(CLASH, ['--step', step, '--half', '60', '--cell', '1.0', f + '.vcad'], [1])).clashes.filter(c => c.mm3 > 0).map(c => ({ ...c, pair: [c.a, c.b].sort().join(' ') })).filter(c => !joined.includes(c.pair))
  // the stops' rubber has to stay clear up to 15 degrees and be pressed near the ends
  const pressed = Math.abs(set.NOD ?? 0) > 17, soft = c.filter(c => c.pair === 'lugs rubber'); for (const x of soft) c.splice(c.indexOf(x), 1)
  const right = pressed === soft.length > 0 && (want ? want.every(w => c.some(c => c.pair === w)) && c.every(c => want.includes(c.pair)) : !c.length)
  bad += !right
  console.log(`${right ? 'ok ' : 'BAD'} ${name}${want ? ' (must block)' : ''}${soft.length ? ', rubber pressed' : ''}: ${c.length ? c.map(c => `${c.pair} ${c.mm3} mm3 at ${JSON.stringify(c.min)}..${JSON.stringify(c.max)}`).join('\n      ') : 'no clashes'}`)
}
process.exit(bad ? 1 : 0)
