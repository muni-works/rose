// Mini: do the neck wires get from nogn's plug, under the yaw motor and out of the neck hole? Head frame (skul): +z up, neck axis x 4, y 0.
//   VCAD=.. CLASH=.. node neck_mini_wires.mjs
// skul's numbers: motor r 29.5 with cap, front at z 42.4; neck hole r 31.5 in a 3 mm base at z 33; plug space x -8..11.9, y -41..-30, pair at z 57..92.
// Everything here turns with the head, so nothing moves against the wires until they are below the base.
import { execFileSync } from 'node:child_process'
import { mkdtempSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { treeSum } from './tree_sum.mjs'
const { VCAD, CLASH } = process.env, dir = mkdtempSync(join(tmpdir(), 'mini-')), deg = 180 / Math.PI
if (!VCAD || !CLASH) throw Error('set VCAD and CLASH')
const path = [[-35.5, 57], [-35.5, 47], [-28.4, 36.4], [-22.5, 28]], X = 2 // centre line (y, z)
const wires = (w, t, grow = 0) => path.slice(1).map(([y, z], i) => { const [a, b] = path[i], l = Math.hypot(y - a, z - b), W = w + 2 * grow, T = t + 2 * grow
  return `[translate ${X} ${a} ${b} [rotate ${(Math.atan2(y - a, b - z) * deg).toFixed(4)} 0 0 [translate ${-W / 2} ${-T / 2} ${-l - (i < path.length - 2 ? T / 4 : 0)} [cube ${W} ${T} ${l + (i < path.length - 2 ? T / 4 : 0)}]]]]` }).reduce((a, b) => `[union ${a} ${b}]`)
const cyl = (r, a, b) => `[translate 4.0 0 ${a} [cylinder ${r} ${b - a}]]`, ring = (r, R, a, b) => `[difference ${cyl(r, a - 1, b + 1)} ${cyl(R, a, b)}]`
const run = (w, t, grow) => {
  const parts = { motor: cyl(29.5, 42.4, 93.5), output: cyl(17.5, 41.4, 42.4), hub: cyl(16.5, 37.4, 41.4), base: ring(31.5, 45, 33, 36), pair: '[translate -7.4 -40.3 57 [cube 18.85 9.65 35]]', wires: wires(w, t, grow) }
  const n = Object.keys(parts), f = join(dir, 'm')
  writeFileSync(f + '.loon', `[material "a" 0.5 0.5 0.5 0.1 0.5]\n[assembly #[${n.map(k => `[part "${k}" ${parts[k]} "a"]`).join('\n')}] #[${n.map(k => `[instance "${k}" "${k}" 0 0 0]`).join(' ')}] #[${n.slice(1).map(k => `[fixed-joint "${k}_m" "motor" 0 0 0 "${k}" 0 0 0]`).join(' ')}] "motor"]`)
  execFileSync(VCAD, ['export', f + '.loon', f + '.vcad'], { stdio: 'pipe' })
  let o; try { o = execFileSync(CLASH, ['--step', '0.2', '--half', '100', f + '.vcad']) } catch (e) { o = e.stdout }
  return [JSON.parse(o).clashes.filter(c => ![c.a, c.b].includes('pair')).map(c => `${c.a}/${c.b} ${c.mm3} mm3`), treeSum(f + '.vcad')]
}
// 7 power + 10 signal wires in two flat layers. Flexible: 2.0 and 1.3 mm; thin-wall: 1.2 and 0.9 mm (all from memory)
for (const [name, w, t] of [['flexible', 14, 3.3], ['thin-wall', 9, 2.1]]) for (const grow of [0, 0.5, 0.8, 1, 1.5]) { const [c, sum] = run(w, t, grow); console.log(`${name}, ${w} x ${t} mm, ${grow} mm room all round: ${c.length ? c.join(', ') : 'clear'}  (${sum})`) }
// Below the base the wires wrap the post like a clock spring while the head turns 57 deg each way
for (const [post, t] of [[16, 3.3], [12, 3.3], [12, 2.1]]) { const a = post + 1 + t / 2, b = 27.8 - 1 - t / 2, q = b / a, mid = 57 * (q + 1) / (q - 1); console.log(`post r ${post}, wires ${t} thick, inside r 27.8: wrap ${mid.toFixed(0)} deg +-57, ${(a * (mid + 57) / deg).toFixed(0)} mm of wire, tightest bend r ${a.toFixed(1)}${mid + 57 > 360 ? ', overlaps itself: no' : ''}`) }
