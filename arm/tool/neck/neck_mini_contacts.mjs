// The mini lock's contacts: mini_lock.loon and mini_contacts.loon together, moved from lock to off, checked for clashes, then when each pin leaves its pad.
//   VCAD=.. CLASH=.. node neck_mini_contacts.mjs [step 0.1] [part, e.g. 1/4; 'order' for the opening order only]
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { treeSum } from './tree_sum.mjs'
const { VCAD, CLASH } = process.env, step = process.argv[2] || '0.1', here = dirname(fileURLToPath(import.meta.url)), dir = mkdtempSync(join(tmpdir(), 'minicontacts-'))
if (process.argv[2] !== 'order' && (!VCAD || !CLASH)) throw Error('set VCAD and CLASH')
const src = ['mini_lock.loon', 'mini_contacts.loon'].map(f => readFileSync(join(here, f), 'utf8')).join('\n')
// chest_half and head_plate stand in for the lock's body and head_half
const N = ['chest_half', 'head_plate', 'head_board', 'blocks', 'power_pins', 'signal_pins', 'sig_boards', 'tooth', 'lever', 'pivot_pin', 'spring', 'leaf', 'contact', 'switch_base']
const asm = `\n[material "a" 0.5 0.5 0.5 0.1 0.5]\n[assembly #[${N.map(n => `[part "${n}" ${n.replaceAll('_', '-')} "a"]`).join('\n')}] #[${N.map(n => `[instance "${n}" "${n}" 0 0 0]`).join(' ')}] #[${N.slice(1).map(n => `[fixed-joint "${n}_m" "chest_half" 0 0 0 "${n}" 0 0 0]`).join(' ')}] "chest_half"]\n`
const run = (c, a, ok = []) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e && !ok.includes(e.code) ? rej(Error((err || e.message).slice(-900))) : res(o)))
const set = (s, k, v) => { const a = `[let ${k} 0.0]`; if (!s.includes(a)) throw Error('no ' + a); return s.replace(a, `[let ${k} ${v.toFixed(2)}]`) }
// When does each contact open? Same places as in the drawing: [name, r, pin's angle, where its pad begins, travel left when seated, tip's radius]
{ const D = Math.PI / 180, SEAT = [['SEAT1', 12.5, 126, 121, .508, .533], ['SEAT2', 21.5, 300, 295, .508, .533]]
  const HOT = [['head A', 18.5, 140, 125, .9, .635], ['head B', 18.5, 154, 125, 1.4, .635], ['motor A', 12, 157, 142, .9, .635], ['motor B', 12, 247, 232, 1.4, .635]]
  // Turning: the pad's edge passes the middle of the tip at the latest for SEAT, but a 48 V tip may let go a tip's width sooner
  const late = ([, , a, p]) => a - p, soon = ([, r, a, p, , t]) => a - p - t / r / D
  console.log('turning opens: ' + [...SEAT, ...HOT].map(c => `${c[0]} ${soon(c).toFixed(1)} to ${late(c).toFixed(1)}`).join(', ') + ' deg')
  const lead = Math.min(...HOT.map(soon)) - Math.max(...SEAT.map(late)); console.log(`SEAT is ahead by ${lead.toFixed(1)} deg at least: ${(lead / 450 * 1e3).toFixed(0)} ms at 450 deg/s, a fast hand; nerv needs 3.3 ms, so up to ${(lead / 3.3e-3).toFixed(0)} deg/s`)
  // Tipping over the seat's edge (r 23.3), every direction, every SEAT pin up to 0.3 mm late. One SEAT pin open is enough; a pole is dead when both its pins are open, but the first 48 V pin counts too
  const arm = (r, a, h) => 23.3 - r * Math.cos((a - h) * D), go = (name, S, late) => { let first = 0, pole = 0, w = 1e9; for (let h = 0; h < 360; h++) {
    const t = c => c[4] / arm(c[1], c[2], h), s = Math.min(...S.map(c => (c[4] + late) / arm(c[1], c[2], h))), [a, b, m, n] = HOT.map(t), p = Math.min(Math.max(a, b), Math.max(m, n)); if (Math.min(a, b, m, n) <= s) first++; if (p <= s) pole++; w = Math.min(w, p - s) }
    console.log(`${name}, ${late} late: a 48 V pin before SEAT in ${first} of 360 directions, a whole pole in ${pole}; smallest lead ${(w * 46.6).toFixed(2)} mm on the far side`); return pole }
  const old = [['SEAT1', 21.5, 330, 0, .508], SEAT[1]]
  if (!go('as on the pro (control, has to fail)', old, .3)) throw Error('the control should fail'); go('as drawn', SEAT, 0); if (go('as drawn', SEAT, .3)) throw Error('a pole opens before SEAT')
  // Wires over the break bolt's joint: up from the window (18.3 behind the axis), out to 28, round, back to the board (7.6). 1.5 thick, 3.5 between the layers
  const out = 28 - .75 - 1.75 - 18.3, long = out + Math.PI * 1.75 + (28 - .75 - 1.75 - 7.6), taut = Math.hypot(18.3 - 7.6, 3.5); console.log(`wires over the bolt: ${long.toFixed(1)} mm long, ${taut.toFixed(1)} straight, so ${(long - taut).toFixed(1)} of slack`)
  // The SEAT wires there: 15.6 to either side, 2.55 mm free, foot tips over its pad's edge (r 14.5). The better of the two in the worst direction
  const gap = deg => { let w = 1e9; for (let h = 0; h < 360; h++) w = Math.min(w, Math.max(...[1, -1].map(s => 14.5 - s * 15.6 * Math.cos(h * D))) * Math.sin(deg * D)); return w }
  for (const g of [1.7, 3]) console.log(`foot tipped ${g} deg: one of the two SEAT wires is pulled by ${gap(g).toFixed(2)} mm at least, ${(gap(g) / 2.55 * 100).toFixed(0)} % of its free length`)
  if (process.argv[2] === 'order') process.exit(0) }
// [turn, tooth out, lifted]. At 1 deg the tooth still holds: tooth and head's half have to touch, as proof that the check sees anything
let poses = [[0, 0, 0], ...[4, 8, 15, 22, 30, 38, 45].map(t => [t, 2.05, 0]), [45, 2.05, 1], [45, 2.05, 3], [1, 0, 0]]
if (process.argv[3]) { const [k, n] = process.argv[3].split('/').map(Number); poses = poses.filter((_, i) => i % n === k - 1) }
// Pins are drawn seated; once a pin slides off its pad its tip follows the board, so tips aren't checked away from lock
let bad = 0
const check = async ([t, p, l]) => {
  const f = join(dir, `t${t}_${l}`); writeFileSync(f + '.loon', [['TURN', t], ['PRESS', p], ['LIFT', l]].reduce((s, [k, v]) => set(s, k, v), src) + asm)
  await run(VCAD, ['export', f + '.loon', f + '.vcad'])
  const c = JSON.parse(await run(CLASH, ['--step', step, '--half', '37', '--cell', '0.5', f + '.vcad'], [1])).clashes.filter(c => c.mm3 > 0)
  const held = t === 1, got = c.map(c => [c.a, c.b].sort().join('/')), ok = held ? got.includes('head_plate/tooth') && got.length === 1 : !c.length
  if (!ok) bad++
  console.log(`${ok ? 'ok   ' : 'WRONG'} turn ${t}, lifted ${l}: ${c.length ? c.map(c => `${c.a}/${c.b} ${c.mm3} mm3 at ${JSON.stringify(c.min)}..${JSON.stringify(c.max)}`).join('; ') : 'no clashes'}${held ? ' (must touch: head_plate/tooth)' : ''}  ${treeSum(f + '.vcad')}`)
}
await Promise.all((process.argv[3] ? [0] : [0, 1]).map(async () => { while (poses.length) await check(poses.shift()) }))
console.log(bad ? `${bad} POSITIONS WRONG` : 'all positions as wanted'); process.exit(bad ? 1 : 0)
