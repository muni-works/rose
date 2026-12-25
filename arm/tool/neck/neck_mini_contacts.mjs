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
const N = ['chest_half', 'head_plate', 'head_board', 'pads', 'blocks', 'power_pins', 'signal_pins', 'sig_boards', 'tooth', 'lever', 'pivot_pin', 'spring', 'leaf', 'contact', 'switch_base']
const asm = `\n[material "a" 0.5 0.5 0.5 0.1 0.5]\n[assembly #[${N.map(n => `[part "${n}" ${n.replaceAll('_', '-')} "a"]`).join('\n')}] #[${N.map(n => `[instance "${n}" "${n}" 0 0 0]`).join(' ')}] #[${N.slice(1).map(n => `[fixed-joint "${n}_m" "chest_half" 0 0 0 "${n}" 0 0 0]`).join(' ')}] "chest_half"]\n`
const run = (c, a, ok = []) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e && !ok.includes(e.code) ? rej(Error((err || e.message).slice(-900))) : res(o)))
const set = (s, k, v) => { const a = `[let ${k} 0.0]`; if (!s.includes(a)) throw Error('no ' + a); return s.replace(a, `[let ${k} ${v.toFixed(2)}]`) }
// When does each contact open? Same places as in the drawing: [name, r, pin's angle, where its pad begins, travel left when seated, tip's radius]
{ const D = Math.PI / 180, SEAT = [['SEAT1', 12.5, 126, 121, .508, .533], ['SEAT2', 21.5, 300, 295, .508, .533]]
  const POLE = { 'head 48 V': [[18.5, 140, 125, 1.4], [18.5, 163, 148, .9]], 'head GND': [[18.5, 72, 57, .9], [18.5, 95, 80, 1.4]], 'motor 48 V': [[12, 157, 142, .9], [12, 247, 232, 1.4]], 'motor GND': [[12, 67, 52, .9], [12, 337, 322, 1.4]] }
  // Turning: SEAT at the latest, when the tip's last edge leaves the pad; power at the earliest, when its first edge does
  const late = ([, r, a, p, , t]) => a - p + t / r / D, soon = ([r, a, p]) => a - p - .635 / r / D, all = Object.values(POLE).flat()
  const lead = Math.min(...all.map(soon)) - Math.max(...SEAT.map(late))
  console.log(`turning: SEAT open at ${SEAT.map(late).map(v => v.toFixed(1)).join(' and ')} deg at the latest, the first power pin at ${Math.min(...all.map(soon)).toFixed(1)} at the earliest: ${lead.toFixed(1)} deg, ${(lead / 450 * 1e3).toFixed(0)} ms at 450 deg/s, a fast hand; nerv needs 3.3 ms, so up to ${(lead / 3.3e-3).toFixed(0)} deg/s`)
  // Tipping over the seat's edge (r 23.3), every direction. One SEAT pin open is enough. The current of a pole stops when both its pins are open, 48 V or GND. Far side: 46.6 from the edge
  const arm = (r, a, h) => 23.3 - r * Math.cos((a - h) * D)
  const go = (name, S, P, late, early = 0) => { let n = 0, w = 1e9, who; for (let h = 0; h < 360; h++) { const s = Math.min(...S.map(c => (c[4] + late) / arm(c[1], c[2], h))); let first = false
    for (const [pole, pins] of Object.entries(P)) { const v = Math.max(...pins.map(([r, a, , d]) => (d - early) / arm(r, a, h))); if (v <= s) first = true; if (v - s < w) { w = v - s; who = pole } } n += first }
    console.log(`${name}, SEAT ${late} late${early ? `, power ${early} early` : ''}: a whole pole before SEAT in ${n} of 360 directions; smallest lead ${(w * 46.6).toFixed(2)} mm on the far side (${who})`); return n }
  if (!go('SEAT as on the pro (control, has to fail)', [['', 21.5, 330, 0, .508], SEAT[1]], POLE, .3)) throw Error('the control should fail')
  go('as drawn', SEAT, POLE, 0); if (go('as drawn', SEAT, POLE, .3)) throw Error('a pole opens before SEAT'); go('as drawn', SEAT, POLE, .3, .3)
  { let d = 0; const ok = x => { for (let h = 0; h < 360; h++) { const s = Math.min(...SEAT.map(c => (c[4] + x) / arm(c[1], c[2], h))); for (const pins of Object.values(POLE)) if (Math.max(...pins.map(([r, a, , t]) => t / arm(r, a, h))) <= s) return false } return true }; while (ok(d + .01)) d += .01; console.log(`SEAT may stand up to ${d.toFixed(2)} mm late against the power pins, everything together`) }
  for (const k of [0, 1]) { const P = Object.fromEntries(Object.entries(POLE).map(([n, p]) => [n, [p[k]]])); go(`only pin ${k + 1} of each pole alive`, SEAT, P, .3) }
  // Which pin slides over another contact's pad between lock and 45 deg? [name, r, pin, pad from, to, raised 48 V pad]. 48 V must not meet anything else. A 48 V pin's free tip ends at -3.80 minus its travel, the flat pads lie at -6.05; a flat pad's pin can't get past a raised pad at all
  { const SIG = [['SEAT1', 12.5, 126, 121, 129.5], ['SEAT2', 21.5, 300, 295, 302], ['STOP', 18.5, 330, 325, 332], ['EN', 21.5, 330, 325, 332], ['CANH', 18.5, 220, 215, 222], ['CANL', 21.5, 220, 215, 222], ['T1P', 18.5, 270, 265, 272], ['T1N', 21.5, 270, 265, 272]].map(c => [...c, false])
    const PW = Object.entries(POLE).flatMap(([n, p]) => p.map(([r, a, from], i) => [`${n} ${i + 1}`, r, a, from, a + (r > 15 ? 3 : n.endsWith('V') ? 2 : 3.5), n.endsWith('V'), p[i][3]]))
    const meet = (P, Q) => { const tip = P[0].startsWith('head') || P[0].startsWith('motor') ? .635 : .533, w = Q[5] ? 1.1 : 1, dr = Math.abs(P[1] - Q[1]) - tip - w; if (dr >= 0) return null
      const e = tip / P[1] / D, t0 = Math.max(0, P[2] - Q[4] - e), t1 = Math.min(45, P[2] - Q[3] + e); return t0 < t1 ? [t0, t1] : null }
    const all2 = [...SIG, ...PW]; let wrong = 0
    for (const P of all2) for (const Q of all2) { if (P === Q) continue; const m = meet(P, Q); if (!m) continue; const air = P[5] && !Q[5] ? 6.05 - 3.8 - P[6] : 0, bad = P[5] !== Q[5] && air < .64; if (bad) wrong++; console.log(`${bad ? 'WRONG' : air ? 'ok   ' : 'note '} the ${P[0]} pin passes ${air ? `${air.toFixed(2)} mm above` : 'over'} the ${Q[0]} pad from ${m[0].toFixed(0)} to ${m[1].toFixed(0)} deg${air ? ' (0.64 wanted between bare 48 V and others)' : ''}`) }
    // control: the 48 V pin at 163 on a signal pad put on its way
    if (!meet(PW.find(p => p[2] === 163), ['x', 18.5, 0, 130, 137, false])) throw Error('the control should meet')
    console.log(wrong ? `${wrong} times 48 V meets something else` : 'no 48 V pin touches a signal or ground pad, no other pin a 48 V pad'); if (wrong) process.exitCode = 1 }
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
