// Whole mini neck in one clash check: mini_ring.loon (neck, coil, what's agreed of the chest), mini_stop.loon (EL05, turn stop) and skul's frame (CAGE) round the turn motor, each exported from its own drawing.
//   VCAD=.. CLASH=.. CAGE=<skul-mini-frame-low.loon> taskset -c 0-5 node neck_mini_all.mjs [step 0.25] [yaws -66.4,-57,0,57,66.4] [part, e.g. 1/3]
//   Step 'draw' only writes the files, for the gap program. COIL=coil_room takes all the room the coil can fill instead of its drawn shape; WEAR=0.4 takes both linings worn down
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { treeSum } from './tree_sum.mjs'
const { VCAD, CLASH, CAGE } = process.env, step = process.argv[2] || '0.25', dir = mkdtempSync(join(tmpdir(), 'miniall-')), here = dirname(fileURLToPath(import.meta.url))
if (!VCAD || !CLASH || !CAGE) throw Error('set VCAD, CLASH and CAGE')
const yaws = (process.argv[3] || '-66.4,-57,0,57,66.4').split(',').map(Number), src = f => readFileSync(join(here, f), 'utf8')
const RING = ['motor', 'plug', 'bracket', 'screw_heads', 'bearing', 'linings', 'press_plate', 'wave_spring', 'cap', 'balance_spring', 'spring_pin', 'flex_back', 'flex_front', 'rim', 'chuk', 'break_bolt', 'low_board', 'wire_room', 'tear_wires', 'clamp_room', 'top_board', 'rods', 'bands', 'ball', 'hard_ring', 'neck_plate', 'button_rod', 'stop_pin', 'head_base', process.env.COIL || 'coil_flex']
const STOP = ['post', 'yaw_motor', 'screws', 'keeper', 'guard', 'strip', 'slip_ring', 'dog', 'pad_a', 'pad_b']
const asm = N => `\n[material "a" 0.5 0.5 0.5 0.1 0.5]\n[assembly #[${N.map(n => `[part "${n}" ${n.replaceAll('_', '-')} "a"]`).join('\n')}] #[${N.map(n => `[instance "${n}" "${n}" 0 0 0]`).join(' ')}] #[${N.slice(1).map(n => `[fixed-joint "${n}_m" "${N[0]}" 0 0 0 "${n}" 0 0 0]`).join(' ')}] "${N[0]}"]\n`
const run = (c, a, ok = []) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e && !ok.includes(e.code) ? rej(Error((err || e.message).slice(-900))) : res(o)))
const set = (s, k, v) => { const a = `[let ${k} 0.0]`; if (!s.includes(a)) throw Error('no ' + a); return s.replace(a, `[let ${k} ${v.toFixed(2)}]`) }
const read = async (text, f) => { writeFileSync(f + '.loon', text); await run(VCAD, ['export', f + '.loon', f + '.vcad']); return JSON.parse(readFileSync(f + '.vcad')) }
const cageFile = join(dir, 'cage.vcad'); await run(VCAD, ['export', CAGE, cageFile]); const cage = JSON.parse(readFileSync(cageFile))
console.log(`cage ${treeSum(cageFile)}`)
// Copy a drawing's shapes into the big one, each part wrapped in the moves given (inner first)
const add = (big, doc, parts, moves) => {
  const off = Object.keys(big.nodes).length; let next = off + Math.max(...Object.keys(doc.nodes).map(Number)) + 1
  for (const [i, n] of Object.entries(doc.nodes)) { const op = { ...n.op }; for (const k of ['child', 'left', 'right']) if (k in op) op[k] += off; if (Object.keys(op).some(k => /children|sketch/.test(k))) throw Error('unknown link in ' + op.type); big.nodes[+i + off] = { ...n, id: +i + off, op } }
  for (const [name, r] of parts) { let root = r + off; for (const m of moves) { big.nodes[next] = { id: next, name: null, op: { ...m, child: root } }; root = next++ }
    big.partDefs[name] = { id: name, name, root, defaultMaterial: 'a' }; big.instances.push({ id: name, partDefId: name, name }); if (name !== 'motor') big.joints.push({ id: name + '_m', name: name + '_m', parentInstanceId: 'motor', childInstanceId: name, parentAnchor: { x: 0, y: 0, z: 0 }, childAnchor: { x: 0, y: 0, z: 0 }, kind: { type: 'Fixed' }, state: 0 }) } }
const turn = (x, y, z) => ({ type: 'Rotate', angles: { x, y, z } }), parts = (d, N) => N.map(n => [n, d.partDefs[n].root])
const joined = new Set(['bracket/screw_heads']), stopped = t => t > 31.5 || t < -21.5   // past the stop pin's angle the pin has to give, so ball and pin overlap
let poses = yaws.flatMap(y => [-22.5, -10, 0, 10, 20, 32.5].map(t => [t, y])); if (process.argv[4]) { const [k, n] = process.argv[4].split('/').map(Number); poses = poses.filter((_, i) => i % n === k - 1) }
let bad = 0
const check = async ([t, y]) => {
  const f = join(dir, `t${t}_${y}`), over = Math.max(0, Math.abs(y) - 50.4), sq = Math.min(7, over), slip = Math.sign(y) * (over - sq); if (Math.abs(slip) > 9.001) throw Error('past the solid end')
  const [a, b] = await Promise.all([read(set(set(set(src('mini_ring.loon'), 'TILT', t), 'YAW', y), 'WEAR', +process.env.WEAR || 0) + asm(RING), f + 'r'), read([['YAW', y], ['SLIP', slip], ['SQ-A', y > 0 ? sq : 0], ['SQ-B', y < 0 ? sq : 0]].reduce((s, [k, v]) => set(s, k, v), src('mini_stop.loon')) + asm(STOP), f + 's')])
  const big = { version: a.version, nodes: {}, materials: a.materials, part_materials: {}, roots: [], partDefs: {}, instances: [], joints: [], groundInstanceId: 'motor' }
  add(big, a, parts(a, RING), []); add(big, b, parts(b, STOP), [turn(0, 0, 90), turn(0, t, 0)])       // block's middle at +y (skul)
  // skul's frame, 0.05 higher: the plate sits on the motor's back, 82.95 here and 85.4 there
  add(big, cage, [['cage', cage.roots[0].root]], [{ type: 'Translate', offset: { x: -4, y: 0, z: -2.45 } }, turn(0, 0, y), turn(0, t, 0)])
  writeFileSync(f + '.vcad', JSON.stringify(big)); if (step === 'draw') return console.log(f + '.vcad')
  const c = JSON.parse(await run(CLASH, ['--step', step, '--half', '110', '--cell', '0.7', f + '.vcad'], [1])).clashes.filter(c => !joined.has([c.a, c.b].sort().join('/')) && c.mm3 > 0 && !(stopped(t) && [c.a, c.b].sort().join('/') === 'ball/stop_pin')); if (c.length) bad++
  console.log(`tilt ${t}, yaw ${y}, ring slipped ${slip.toFixed(1)}, ${step} mm grid, ${treeSum(f + '.vcad')}: ${c.length ? c.map(c => `${c.a}/${c.b} ${c.mm3} mm3 at ${JSON.stringify(c.min)}..${JSON.stringify(c.max)}`).join('\n   ') : 'no clashes'}`)
}
await Promise.all([0, 1].map(async () => { while (poses.length) await check(poses.shift()) }))
console.log(bad ? `${bad} POSITIONS CLASH` : 'all clear'); process.exit(bad ? 1 : 0)
