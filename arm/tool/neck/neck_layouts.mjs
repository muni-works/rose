// Draws neck_layouts.png from neck_study.loon: node neck_layouts.mjs. Needs VCAD.
// Left to right: today outside, today cut open, alternative outside, alternative cut open, the same at 45 deg down.
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'
const here = dirname(fileURLToPath(import.meta.url)), dir = mkdtempSync(join(tmpdir(), 'neck-'))
const src = readFileSync(join(here, 'neck_study.loon'), 'utf8')
const views = { a: ['0.0', '0.0', '34.0'], b: ['1.0', '0.0', '10.0'], c: ['1.0', '45.0', '10.0'] }
for (const [k, [l, p, c]] of Object.entries(views)) {
  const s = src.replace('[let LAYOUT 0.0]', `[let LAYOUT ${l}]`).replace('[let PITCH 0.0]', `[let PITCH ${p}]`).replace('[let COLLAR 34.0]', `[let COLLAR ${c}]`)
  writeFileSync(join(dir, `v${k}.loon`), `${s}\n[let skull_${k} skull] [let collar_${k} collar] [let motors_${k} [union tilt-motor yaw-motor]] [let posts_${k} [union low-post high-post]]\n`)
}
const parts = []
for (const [i, [v, x, cut]] of [['a', 440, 0], ['a', 225, 1], ['b', 10, 0], ['b', -205, 1], ['c', -440, 1]].entries()) {
  for (const [n, m] of [['skull', 'ceramic'], ['collar', 'collar'], ['motors', 'motor'], ['posts', 'post']]) parts.push([n + i, `[at ${x}.0 ${cut ? `[cut ${n}_${v}]` : `${n}_${v}`}]`, m])
  parts.push([`chest${i}`, `[at ${x}.0 ${cut ? '[cut chest]' : 'chest'}]`, 'body'])
}
const ids = parts.map(p => p[0])
writeFileSync(join(dir, 'scene.loon'), `${Object.keys(views).map(k => `[use v${k} [skull_${k} collar_${k} motors_${k} posts_${k}]]`).join('\n')}
[material "ceramic" 0.84 0.84 0.82 0.0 0.5] [material "collar" 0.10 0.10 0.11 0.0 0.55] [material "motor" 0.25 0.42 0.62 0.2 0.5]
[material "post" 0.80 0.42 0.12 0.1 0.6] [material "body" 0.45 0.47 0.50 0.0 0.6]
[let chest [translate 0 0 -75.0 [cylinder 60.0 48.0]]]
[let cut [fn [s] [difference [translate -200 0 -200 [cube 400 200 500]] s]]]
[let at [fn [x s] [translate x 0 0 s]]]
[assembly #[${parts.map(([n, e, m]) => `[part "${n}" ${e} "${m}"]`).join('\n')}]
 #[${ids.map(n => `[instance "${n}" "${n}" 0 0 0]`).join('\n')}]
 #[${ids.slice(1).map(n => `[fixed-joint "${n}_m" "${ids[0]}" 0 0 0 "${n}" 0 0 0]`).join('\n')}] "${ids[0]}"]\n`)
execFileSync(process.env.VCAD, ['render', join(dir, 'scene.loon'), '-o', join(here, 'neck_layouts.png'), '--photoreal', '--camera', '90,4', '--size', '1600x560', '--samples', '24', '--fill', '0.92'], { env: { ...process.env, VCAD_LOON_PATH: join(here, '../../..') }, stdio: 'ignore' })
rmSync(dir, { recursive: true })
