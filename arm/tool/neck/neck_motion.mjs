// Clash check over the neck's motion. Needs VCAD and CLASH (gryp-meshcheck's clash). node neck_motion.mjs [drop mm]
// Range from body/fab/checks/rom.txt: tilt -20..49, yaw -57..57.
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'
const { VCAD, CLASH } = process.env
if (!VCAD || !CLASH) { console.error('Set VCAD and CLASH. Nothing was checked.'); process.exit(2) }
const drop = Number(process.argv[2] ?? 0)
const here = dirname(fileURLToPath(import.meta.url))
const src = readFileSync(join(here, 'neck_motion.loon'), 'utf8')
const dir = mkdtempSync(join(tmpdir(), 'neck-'))
writeFileSync(join(dir, 'neck_pins.loon'), readFileSync(join(here, 'neck_pins.loon')))
const run = (cmd, args, ok) => new Promise((res, rej) => execFile(cmd, args, { maxBuffer: 1e8 }, (e, out, err) => e && !ok.includes(e.code) ? rej(Error(err || e.message)) : res(out)))
const set = (s, k, v) => { const re = new RegExp(`\\[let ${k} [-0-9.]+\\]`); if (!re.test(s)) throw Error(`no ${k}`); return s.replace(re, `[let ${k} ${v.toFixed(1)}]`) }
const poses = [-20, 0, 25, 49].flatMap(p => [-57, 0, 57].map(y => [p, y]))
// Blocks skul draws running into each other where they'd be bolted together
const JOINED = ['column / tilt_motor', 'post / tilt_motor']
const seen = {}
const pose = async ([p, y], i) => {
  const loon = join(dir, `p${i}.loon`), doc = join(dir, `p${i}.vcad`)
  writeFileSync(loon, set(set(set(src, 'PITCH', p), 'YAW', y), 'DROP', drop))
  await run(VCAD, ['export', loon, doc], [])
  const r = JSON.parse(await run(CLASH, ['--step', '0.5', '--half', '110', doc], [1]))
  for (const c of r.clashes) (seen[`${c.a} / ${c.b}`] ??= []).push([p, y, c.mm3])
}
const todo = poses.map((p, i) => () => pose(p, i))
await Promise.all([0, 1, 2].map(async () => { while (todo.length) await todo.shift()() }))
rmSync(dir, { recursive: true })
console.log(`${poses.length} poses, 0.5 mm grid, drop ${drop} mm`)
for (const [k, v] of Object.entries(seen).sort()) console.log(`${JOINED.includes(k) ? '(joined in skul\'s drawing) ' : 'CLASH '}${k}: ${v.length} of ${poses.length} poses, worst ${Math.max(...v.map(x => x[2]))} mm3; tilt ${[...new Set(v.map(x => x[0]))].sort((a, b) => a - b)}`)
const bad = Object.keys(seen).filter(k => !JOINED.includes(k))
if (!bad.length) console.log('no clashes')
process.exit(bad.length ? 1 : 0)
