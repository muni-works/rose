// Clash check of flat_lock.loon: leaning in a hard fall, turning, lifting off, and whether latch and bolt really block.
//   VCAD=.. CLASH=.. nice -n 15 node flat_lock.mjs [step 0.2] [case, or all]     node flat_lock.mjs list
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
const way = { side: 0, front: 1, latch: -1, 'back-right': -0.5, 'front-left': 1.5 }        // the latch is straight back
const open = { PRESS: 2.1, BOLT: 0, SNAP: 0 }
const cases = { upright: [{}], desk: [{ DESK: 1 }], pressed: [{ PRESS: 2.1, BOLT: 0 }], 'desk-pressed': [{ DESK: 1, PRESS: 2.1, BOLT: 0 }] }
for (const w in way) for (const a of [4, 8, 15.3]) cases[`${w}-${a}`] = [{ LEAN: a, FRONT: way[w] }]
for (const t of [3, 15, 30, 45]) cases[`turn-${t}`] = [{ ...open, TURN: t }]
for (const l of [2, 5, 9, 14]) cases[`lift-${l}`] = [{ ...open, TURN: 45, LIFT: l }]
for (const l of [30, 60, 94, 266, 300, 330]) cases[`look-${l}`] = [{ LOOK: l }]
Object.assign(cases, { 'motor-long': [{ LONG: 0.8 }], 'motor-short': [{ LONG: -0.8 }] })
Object.assign(cases, { 'stop-left': [{ LOOK: 97 }, 'hub neck'], 'stop-right': [{ LOOK: 263 }, 'hub neck'], 'latch-blocks': [{ TURN: 3, SNAP: 0 }, 'hub latch'], 'desk-latch-blocks': [{ DESK: 1, TURN: 3, SNAP: 0 }, 'hub latch'], 'desk-turn-45': [{ DESK: 1, PRESS: 2.1, SNAP: 0, TURN: 45 }], 'latch-blocks-back': [{ TURN: 357, SNAP: 0 }, 'hub latch'], 'bolt-blocks': [{ PRESS: 1 }, 'bolt latch'], 'neck-holds-pull': [{ PULL: 0.6 }, 'neck slide_ring'], 'ring-holds-pull': [{ PULL: 0.6, RING: 0.6 }, 'hub slide_ring'], 'lock-holds-pull': [{ LIFT: 0.5 }, 'hub torso_half'] })
if (process.argv[2] === 'list') { console.log(Object.keys(cases).join('\n')); process.exit() }
const { VCAD, CLASH } = process.env, step = process.argv[2] || '0.2', pick = process.argv[3] || 'all', dir = mkdtempSync(join(tmpdir(), 'flatlock-'))
if (!VCAD || !CLASH) throw Error('set VCAD and CLASH')
if (pick !== 'all' && !cases[pick]) throw Error('no such case')
const src = readFileSync(join(dirname(fileURLToPath(import.meta.url)), 'flat_lock.loon'), 'utf8').split('[root ')[0]
const lean = ['hub', 'motor', 'plug', 'bearing', 'slide-ring', 'head-board', 'switch-a', 'switch-b', 'driver', 'linings', 'press-ring', 'cables', 'neck', 'torso-half', 'torso-board', 'springs', 'latch']
const run = (c, a, ok = []) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e && !ok.includes(e.code) ? rej(Error((err || e.message).slice(-900))) : res(o)))
const id = n => n.replaceAll('-', '_')
let bad = 0
for (const [name, [set, want]] of Object.entries(cases).filter(([n]) => pick === 'all' || n === pick)) {
  const still = set.DESK ? ['desk-disc', 'wires', 'posts'] : ['lip-ring', 'screws', 'bolt', 'coil', 'plate', 'skin', 'shoulder', 'shoulder-far', ...(set.LEAN ? [] : ['crush'])]
  const parts = [...lean.map(n => [n, `[leaning ${n}]`]), ...still.map(n => [n, n === 'shoulder-far' ? '[rotate 0 0 180.0 shoulder]' : n])]
  let s = src
  for (const [k, v] of Object.entries(set)) { const n = s.replace(new RegExp(`^\\[let ${k} [-0-9.]+\\]`, 'm'), `[let ${k} ${v.toFixed(1)}]`); if (n === s && v) throw Error('not set: ' + k); s = n }
  const f = join(dir, name)
  writeFileSync(f + '.loon', s + `\n[assembly #[${parts.map(([n, e]) => `[part "${id(n)}" ${e} "steel"]`).join('\n')}] #[${parts.map(([n]) => `[instance "${id(n)}" "${id(n)}" 0 0 0]`).join(' ')}] #[${parts.slice(1).map(([n]) => `[fixed-joint "${id(n)}_m" "hub" 0 0 0 "${id(n)}" 0 0 0]`).join(' ')}] "hub"]\n`)
  await run(VCAD, ['export', f + '.loon', f + '.vcad'])
  const c = JSON.parse(await run(CLASH, ['--step', step, '--half', '110', '--cell', '1.0', f + '.vcad'], [1])).clashes.filter(c => c.mm3 > 0)
  // leaning, the latch's step may press on the bolt: it bends and gets swapped after such a fall
  const allowed = set.LEAN ? 'bolt latch' : ''
  const right = want ? c.some(c => [c.a, c.b].sort().join(' ') === want) : c.every(c => [c.a, c.b].sort().join(' ') === allowed)
  bad += !right
  console.log(`${right ? 'ok ' : 'BAD'} ${name}${want ? ` (must block: ${want})` : ''}: ${c.length ? c.map(c => `${c.a}/${c.b} ${c.mm3} mm3 at ${JSON.stringify(c.min)}..${JSON.stringify(c.max)}`).join('\n      ') : 'no clashes'}`)
}
process.exit(bad ? 1 : 0)
