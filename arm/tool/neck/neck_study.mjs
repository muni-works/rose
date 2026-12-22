// Sweeps neck_study.loon: node neck_study.mjs <layout 0|1> [tilt list] [yaw list] [collar top]. Needs VCAD and CLASH.
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'
const { VCAD, CLASH } = process.env
if (!VCAD || !CLASH) { console.error('Set VCAD and CLASH. Nothing was checked.'); process.exit(2) }
const here = dirname(fileURLToPath(import.meta.url)), root = join(here, '../../..')
const [layout = '0', tilts = '-20,-10,0,10,20,30,40,49', yaws = '-57,-38,-19,0,19,38,57', top = '34'] = process.argv.slice(2)
const nums = s => s.split(',').map(Number)
const src = readFileSync(join(here, 'neck_study.loon'), 'utf8')
const dir = mkdtempSync(join(tmpdir(), 'neck-'))
const run = (cmd, args, ok) => new Promise((res, rej) => execFile(cmd, args, { maxBuffer: 1e8, env: { ...process.env, VCAD_LOON_PATH: root } }, (e, out, err) => e && !ok.includes(e.code) ? rej(Error(err || e.message)) : res(out)))
const set = (s, k, v) => { const re = new RegExp(`\\[let ${k} [-0-9.]+\\]`); if (!re.test(s)) throw Error(`no ${k}`); return s.replace(re, `[let ${k} ${Number(v).toFixed(1)}]`) }
// Blocks that stand for a bolted joint
const JOINED = ['low_post / tilt_motor', 'high_post / tilt_motor', 'head_plate / yaw_motor', 'high_post / skull']
const poses = nums(tilts).flatMap(p => nums(yaws).map(y => [p, y])), seen = {}
const todo = poses.map(([p, y], i) => async () => {
  const loon = join(dir, `p${i}.loon`), doc = join(dir, `p${i}.vcad`)
  writeFileSync(loon, set(set(set(set(src, 'LAYOUT', layout), 'PITCH', p), 'YAW', y), 'COLLAR', top))
  await run(VCAD, ['export', loon, doc], [])
  const r = JSON.parse(await run(CLASH, ['--step', '1', '--half', '140', '--cell', '1.75', '--fixed', 'head_plate,pocket,collar', doc], [1]))
  for (const c of r.clashes) (seen[`${c.a} / ${c.b}`] ??= []).push([p, y, c.mm3])
})
const t0 = Date.now()
await Promise.all([0, 1, 2].map(async () => { while (todo.length) await todo.shift()() }))
rmSync(dir, { recursive: true })
console.log(`layout ${layout}, collar top ${top}: ${poses.length} poses, 1 mm grid, ${((Date.now() - t0) / 1000).toFixed(0)} s`)
for (const [k, v] of Object.entries(seen).sort()) console.log(`${JOINED.includes(k) ? '(joint) ' : 'CLASH '}${k}: ${v.length} poses, worst ${Math.max(...v.map(x => x[2]))} mm3; tilt ${[...new Set(v.map(x => x[0]))].sort((a, b) => a - b)}`)
const bad = Object.keys(seen).filter(k => !JOINED.includes(k))
if (!bad.length) console.log('no clashes')
process.exit(bad.length ? 1 : 0)
