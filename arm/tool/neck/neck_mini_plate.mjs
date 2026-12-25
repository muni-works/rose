// Does the head's half of the mini lock hold until the break bolt goes? 6.7 N·m, the most the bolt takes, from six directions. Linear, no contact.
//   VCAD=.. STRESS=.. node neck_mini_plate.mjs [pitch 0.5] [directions, e.g. 80,200] [head_half = without board, window and holes, to compare]
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { treeSum } from './tree_sum.mjs'
const { VCAD, STRESS } = process.env, [pitch = '0.5', dirs = '20,80,140,200,260,320', part = 'head_plate'] = process.argv.slice(2), here = dirname(fileURLToPath(import.meta.url)), dir = mkdtempSync(join(tmpdir(), 'miniplate-'))
if (!VCAD || !STRESS) throw Error('set VCAD and STRESS')
const run = (c, a) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e ? rej(Error((o + err || e.message).slice(-900))) : res(o)))
const f = join(dir, 'p'), src = ['mini_lock.loon', 'mini_contacts.loon'].map(n => readFileSync(join(here, n), 'utf8')).join('\n')
writeFileSync(f + '.loon', src + `\n[material "a" 0.5 0.5 0.5 0.1 0.5]\n[assembly #[[part "${part}" ${part.replace('_', '-')} "a"]] #[[instance "${part}" "${part}" 0 0 0]] #[] "${part}"]\n`)
await run(VCAD, ['export', f + '.loon', f + '.vcad']); console.log(`${part}, ${treeSum(f + '.vcad')}, 6.7 N·m, ${pitch} mm`)
// Head tips towards a: the foot's pad presses at r 14.5 there, the bolt pulls in the middle. The seat holds under a, the lugs opposite hang on their claws (one at 20, 140 or 260, or two)
const F = 6700 / 14.5, at = (r, z, a) => ({ at: [0, 0], r, z, a }), open = part === 'head_plate' ? { bolt: { at: [0, 0], r: [0, 1.4], z: [-12.5, -6] }, window: { at: [18.3 * Math.cos(347.5 * Math.PI / 180), 18.3 * Math.sin(347.5 * Math.PI / 180)], r: [0, 2.5], z: [-12.9, -7.7] } } : {}
await Promise.all(dirs.split(',').map(Number).map(async a => {
  const lugs = [20, 140, 260].filter(l => Math.cos((l - a) * Math.PI / 180) < -.4), g = join(dir, a + '.json')
  writeFileSync(g, JSON.stringify({ lo: [-28, -28, -13], hi: [28, 28, -4.5], open,
    fix: [...lugs.flatMap(l => [-20, 16].map(d => at([24.2, 26.9], [-9.3, -9.1], [l + d, l + d + 4]))), at([20.6, 23.2], [-6.1, -6], [a - 25, a + 25])],
    loads: [{ on: [at([1.5, 2.6], [-13, -12.9])], force: [0, 0, -F] }, { on: [at([13, 14.5], [-13, -12.9], [a - 15, a + 15])], force: [0, 0, F] }],
    zones: { body: { in: [at([3.6, 23.3], [-13, -6])], not: [at([20, 23.4], [-6.6, -6], [a - 28, a + 28])] }, lugs: { in: [at([22.8, 27.4], [-10.5, -6])], not: [at([20, 23.4], [-6.6, -6], [a - 28, a + 28])] } } }))
  console.log(`tips towards ${a}, hangs on lug ${lugs.join(' and ')}\n` + await run(STRESS, [f + '.vcad', part, pitch, g]))
}))
