// Does the short neck's lock clear lip, plate and shoulder motors while it leans? Clash check of lock_and_catch.loon, 0 to 10.8 deg, to the side and to the front.
//   VCAD=.. CLASH=.. taskset -c 0-5 nice -n 15 node lock_and_catch.mjs [step 0.2] [side | front]
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
const { VCAD, CLASH } = process.env, step = process.argv[2] || '0.2', way = process.argv[3] || 'side', dir = mkdtempSync(join(tmpdir(), 'shortlock-'))
if (!VCAD || !CLASH) throw Error('set VCAD and CLASH')
const src = readFileSync(join(dirname(fileURLToPath(import.meta.url)), 'lock_and_catch.loon'), 'utf8').split('[root ')[0]
const lean = ['head-half', 'bearing', 'turning', 'motor-nod', 'motor-turn', 'ring-gear', 'small-gear', 'coil', 'torso-half', 'pins'], still = ['lip', 'plate', 'shoulder', 'shoulder-far']
const run = (c, a, ok = []) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e && !ok.includes(e.code) ? rej(Error((err || e.message).slice(-900))) : res(o)))
let bad = 0
for (const t of [0, 4, 8, 10.8]) {
  const parts = [...lean.map(n => [n, `[leaning ${n}]`]), ...still.map(n => [n, n === 'shoulder-far' ? '[rotate 0 0 180.0 shoulder]' : n]), ...(t ? [] : [['crush', 'crush']])], id = n => n.replace('-', '_')
  const f = join(dir, `${way}${t}`)
  writeFileSync(f + '.loon', src.replace('[let LEAN 0.0]', `[let LEAN ${t.toFixed(1)}]`).replace('[let FRONT 0.0]', `[let FRONT ${way === 'front' ? '1.0' : '0.0'}]`) +
    `\n[assembly #[${parts.map(([n, e]) => `[part "${id(n)}" ${e} "steel"]`).join('\n')}] #[${parts.map(([n]) => `[instance "${id(n)}" "${id(n)}" 0 0 0]`).join(' ')}] #[${parts.slice(1).map(([n]) => `[fixed-joint "${id(n)}_m" "head_half" 0 0 0 "${id(n)}" 0 0 0]`).join(' ')}] "head_half"]\n`)
  await run(VCAD, ['export', f + '.loon', f + '.vcad'])
  const c = JSON.parse(await run(CLASH, ['--step', step, '--half', '62', '--cell', '1.0', f + '.vcad'], [1])).clashes.filter(c => c.mm3 > 0)
  bad += c.length
  console.log(`${way} ${t} deg, ${step} mm grid: ${c.length ? c.map(c => `${c.a}/${c.b} ${c.mm3} mm3 at ${JSON.stringify(c.min)}..${JSON.stringify(c.max)}`).join('\n   ') : 'no clashes'}`)
}
process.exit(bad ? 1 : 0)
