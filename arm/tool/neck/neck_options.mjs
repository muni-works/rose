// Clash sweep and picture for neck_options.loon. Needs VCAD, and CLASH for the sweep.
//   node neck_options.mjs sweep <option> [tilts] [yaws] [pack 0|1]
//   node neck_options.mjs picture [out.png]
//   node neck_options.mjs parts [out.png]   brackets of options 1 and 2, seen without the skull
import { sum, treeSum } from './tree_sum.mjs'
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'
const { VCAD, CLASH } = process.env
const [mode, ...rest] = process.argv.slice(2)
if (!VCAD || (mode === 'sweep' && !CLASH)) { console.error('Set VCAD and CLASH. Nothing was checked.'); process.exit(2) }
const here = dirname(fileURLToPath(import.meta.url)), root = join(here, '../../..'), dir = mkdtempSync(join(tmpdir(), 'neck-'))
const src = readFileSync(join(here, 'neck_options.loon'), 'utf8')
const run = (cmd, args, ok = [], timeout = 0) => new Promise((res, rej) => execFile(cmd, args, { maxBuffer: 1e8, timeout, env: { ...process.env, VCAD_LOON_PATH: root } }, (e, out, err) => e && !ok.includes(e.code) ? rej(Error((err || e.message).slice(-1500))) : res(out)))
const set = o => Object.entries(o).reduce((s, [k, v]) => { const re = new RegExp(`\\[let ${k} [-0-9.]+\\]`); if (!re.test(s)) throw Error(`no ${k}`); return s.replace(re, `[let ${k} ${Number(v).toFixed(1)}]`) }, src)
const asm = P => `[assembly #[${P.map(([n, e, m]) => `[part "${n}" ${e} "${m}"]`).join('\n')}]\n #[${P.map(([n]) => `[instance "${n}" "${n}" 0 0 0]`).join('\n')}]\n #[${P.slice(1).map(([n]) => `[fixed-joint "${n}_m" "${P[0][0]}" 0 0 0 "${n}" 0 0 0]`).join('\n')}] "${P[0][0]}"]\n`

if (mode === 'sweep') {
  const [option, tilts = '-20,-10,0,10,20,30,40,45', yaws = '-57,-38,-19,0,19,38,57', pack = '0'] = rest
  const nums = s => s.split(',').map(Number)
  const parts = '12'.includes(option) ? ['housing', 'bearings', 'tube', 'post', 'arms', 'idler', 'springs', 'brake', 'yaw_plug', 'tilt_plug', 'harness', 'tilt_wires', 'tether', 'seat_contacts', 'tear_wire', 'tear_plug', 'wire_slack', 'yaw_pads', 'tilt_pads'] : ['low_post', 'high_post']
  const names = ['head_plate', 'chuk', 'pocket', 'collar', 'torso_neck', 'tilt_motor', 'yaw_motor', ...parts, 'skull', 'battery', 'nogn', 'bulkhead', 'speaker', ...(option === '2' ? ['bellows'] : [])]
  // blocks standing for a bolted joint, and skul's own speaker in its own shell
  const joined = new Set(['low_post / tilt_motor', 'high_post / tilt_motor', 'head_plate / yaw_motor', 'high_post / skull', 'high_post / yaw_motor', 'low_post / yaw_motor', 'skull / speaker',
    'arms / skull', 'harness / tilt_wires', 'head_plate / housing', 'tether / tube', 'post / seat_contacts', 'seat_contacts / tube', 'post / tether', 'post / tilt_pads', 'tube / yaw_pads'])
  const poses = nums(tilts).flatMap(p => nums(yaws).map(y => [p, y])), seen = {}, sums = [], t0 = Date.now()
  const todo = poses.map(([p, y], i) => async () => {
    const loon = join(dir, `p${i}.loon`), doc = join(dir, `p${i}.vcad`)
    writeFileSync(loon, set({ OPTION: option, PITCH: p, YAW: y, PACK: pack }) + asm(names.map(n => [n, n.replace('_', '-'), 'a'])))
    await run(VCAD, ['export', loon, doc])
    sums[i] = treeSum(doc)
    const r = JSON.parse(await run(CLASH, ['--step', '1', '--half', '160', '--cell', '2', '--fixed', 'head_plate,chuk,pocket,collar,torso_neck', doc], [1]))
    for (const c of r.clashes) (seen[`${c.a} / ${c.b}`] ??= []).push([p, y, c.mm3, c.min, c.max])
  })
  await Promise.all([0, 1, 2].map(async () => { while (todo.length) await todo.shift()() }))
  console.log(`option ${option}, pack ${pack}: ${poses.length} poses, 1 mm grid, ${((Date.now() - t0) / 1000).toFixed(0)} s, design trees sha256 ${sum(sums.join(''))}`)
  const bad = Object.entries(seen).filter(([k]) => !joined.has(k)).sort()
  for (const [k, v] of bad) { const w = v.reduce((a, b) => b[2] > a[2] ? b : a); console.log(`CLASH ${k}: ${v.length} poses, tilt ${[...new Set(v.map(x => x[0]))].sort((a, b) => a - b)}; worst ${w[2]} mm3 at tilt ${w[0]} yaw ${w[1]}, ${JSON.stringify(w[3])} to ${JSON.stringify(w[4])}`) }
  if (!bad.length) console.log('no clashes')
  process.exitCode = bad.length ? 1 : 0
} else if (mode === 'parts') {
  const show = [['housing', 'steel'], ['bearings', 'gold'], ['tube', 'blue'], ['post', 'blue'], ['arms', 'orange'], ['idler', 'gold'], ['springs', 'gold'], ['brake', 'red'], ['tilt-motor', 'dark'], ['yaw-motor', 'dark'], ['yaw-plug', 'yellow'], ['tilt-plug', 'yellow'], ['harness', 'yellow'], ['tilt-wires', 'yellow'], ['tether', 'red'], ['wire-slack', 'yellow'], ['yaw-pads', 'red'], ['tilt-pads', 'red'], ['head-plate', 'steel']]
  const mats = Object.entries({ steel: '0.55 0.57 0.6', gold: '0.85 0.65 0.2', blue: '0.2 0.4 0.75', orange: '0.9 0.45 0.12', red: '0.75 0.15 0.15', dark: '0.13 0.13 0.14', yellow: '0.9 0.8 0.15' }).map(([n, c]) => `[material "${n}" ${c} 0.1 0.5]`).join(' ')
  const views = [[0, 0], [130, 0], [0, 45]]
  await Promise.all(views.map(async ([turn, p], i) => {
    const loon = join(dir, `b${i}.loon`), P = show.map(([n, c]) => [n, `[rotate 0 0 ${turn} ${n}]`, c])
    writeFileSync(loon, set({ OPTION: 1, PITCH: p, PACK: 1 }) + mats + '\n' + asm(P))
    const render = () => run(VCAD, ['render', loon, '--photoreal', '--samples', '6', '-o', join(dir, `b${i}.png`), '--camera', '35,25', '--size', '440x540'], [], 80000)
    await render().catch(render)
  }))
  await run('ffmpeg', ['-loglevel', 'error', '-y', ...views.flatMap((_, i) => ['-i', join(dir, `b${i}.png`)]), '-filter_complex', 'hstack=inputs=3', '-frames:v', '1', rest[0] ?? join(here, 'neck_parts.png')])
} else {
  // One small render per head, all with the same camera, light and wall, then tiled. Top row front, bottom row side.
  const views = [[0, 0, '0 today (can not be built)'], [1, 0, '1 open gap'], [1, 45, '1 open gap, 45 down'], [2, 0, '2 bellows'], [2, 45, '2 bellows, 45 down'], [3, 0, '3 wide collar'], [3, 45, '3 wide collar, 45 down']]
    .filter(([o]) => !(process.env.SKIP ?? '').split(',').includes(String(o)))
  const [W, H] = [340, 330], shots = [90, 0].flatMap(turn => views.map(v => [turn, ...v]))
  const jobs = shots.map(([turn, o, p, label], i) => async () => {
    const at = e => `[translate ${turn ? 0 : -25} 0 0 [rotate 0 0 ${turn} ${e}]]`, dot = (x, y, z) => `[translate ${x} ${y} ${z} [cube 0.2 0.2 0.2]]`
    const P = [['skull', at('[head-pose skull-shell]'), 'ceramic'], ['plate', at('[head-pose back-plate]'), 'ceramic'], ['eyes', at('eyes'), 'eye'], ['collar', at('collar'), 'dark'], ...['tilt-motor', 'yaw-motor', 'low-post', 'high-post'].map(n => [n, at(n), 'metal']),
      ['torso', at('torso-neck'), 'chest'], ...(o === 2 ? Array.from({ length: 10 }, (_, k) => [`fold${k}`, at(`[yaw [fold1 ${k}]]`), 'rubber']) : []),
      ['wall', '[translate -3000 -240 -3000 [cube 6000 10 6000]]', 'wall'], ['frame', `[union ${dot(-160, -5, -90)} ${dot(160, 5, 250)}]`, 'wall']]
    const loon = join(dir, `v${i}.loon`)
    writeFileSync(loon, set({ OPTION: o, PITCH: p, FOLD: 2.4 }) + `
[material "ceramic" 0.84 0.84 0.82 0.0 0.5] [material "eye" 0.02 0.02 0.03 0.0 0.2] [material "dark" 0.10 0.10 0.11 0.0 0.55] [material "wall" 0.62 0.64 0.67 0.0 1.0]
[material "rubber" 0.16 0.16 0.17 0.0 0.8] [material "metal" 0.45 0.47 0.50 0.8 0.35] [material "chest" 0.30 0.32 0.35 0.0 0.6]\n${asm(P)}`)
    const render = () => run(VCAD, ['render', loon, '-o', join(dir, `v${i}.png`), '--photoreal', '--camera', '90,3', '--focus-part', 'frame', '--size', `${W}x${H}`, '--samples', '24', '--fill', '0.98'], [], 25000)
    await render().catch(render) // vcad render sometimes hangs when several start at once
  })
  await Promise.all([0, 1, 2, 3].map(async () => { while (jobs.length) await jobs.shift()() }))
  const label = shots.map(([, , , t], i) => `[${i}]drawtext=text='${t}':x=8:y=8:fontsize=17:fontcolor=black[p${i}]`), spot = shots.map((_, i) => `${(i % views.length) * W}_${Math.floor(i / views.length) * H}`)
  await run('ffmpeg', ['-loglevel', 'error', '-y', ...shots.flatMap((_, i) => ['-i', join(dir, `v${i}.png`)]), '-filter_complex', `${label.join(';')};${shots.map((_, i) => `[p${i}]`).join('')}xstack=inputs=${shots.length}:layout=${spot.join('|')}`, '-frames:v', '1', rest[0] ?? join(here, 'neck_options.png')])
}
rmSync(dir, { recursive: true })
