// Block diagram and the placement in one picture. The board comes from nerv-pro.loon, the blocks are listed here.
//   node --experimental-strip-types picture.ts > plan.svg
import { readFileSync } from 'node:fs'
const src = readFileSync(new URL('nerv-pro.loon', import.meta.url), 'utf8').replace(/;;.*$/gm, '')
type K = 'same' | 'changed' | 'new'
const FILL = { same: '#dbe7f5', changed: '#fde3c4', new: '#d5efd8' }, LINE = { same: '#4a78ad', changed: '#d0801f', new: '#3a9148' }
const out: string[] = []
const text = (x: number, y: number, s: string, size = 17, extra = '') => out.push(`<text x="${x}" y="${y}" font-size="${size}" ${extra}>${s.replace(/&/g, '&amp;').replace(/</g, '&lt;')}</text>`)
const box = (x: number, y: number, w: number, h: number, k: K, head: string, ...rows: string[]) => {
  out.push(`<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="8" fill="${FILL[k]}" stroke="${LINE[k]}" stroke-width="2"/>`)
  text(x + w / 2, y + 25, head, 18, 'text-anchor="middle" font-weight="700"'); rows.forEach((r, i) => text(x + w / 2, y + 47 + i * 20, r, 15, 'text-anchor="middle"')) }
const wire = (p: number[][], w = 5, c = '#b3372c', dash = '') => out.push(`<polyline points="${p.map(q => q.join(',')).join(' ')}" fill="none" stroke="${c}" stroke-width="${w}" ${dash && `stroke-dasharray="${dash}"`}/>`)

text(40, 48, 'nerv pro: the power board of rook full, circuit', 28, 'font-weight="700"')
;([['same', 'nerv’s block as it is'], ['changed', 'nerv’s block, other parts or values'], ['new', 'new circuit for an old job']] as [K, string][]).forEach(([k, s], i) => { const x = [820, 1030, 1345][i]; out.push(`<rect x="${x}" y="32" width="20" height="20" rx="4" fill="${FILL[k]}" stroke="${LINE[k]}" stroke-width="2"/>`); text(x + 28, 48, s, 16) })
// wires first, boxes over them
wire([[180, 155], [960, 155]], 9); wire([[960, 155], [960, 660]], 9)
wire([[640, 155], [640, 228], [380, 228], [380, 250]], 4); wire([[960, 300], [730, 300]], 4); ; wire([[960, 440], [730, 440]], 4)
for (let i = 0; i < 5; i++) wire([[960, 152 + i * 118], [1060, 152 + i * 118]], i < 2 ? 8 : 5)
wire([[590, 590], [590, 640], [1010, 640], [1010, 165]], 2, '#555', '7 5')
box(40, 105, 150, 100, 'changed', 'Battery', 'XT90, 12 cells', '36 to 50.4 V')
box(225, 105, 150, 100, 'changed', 'Fuse', '80 A, 58 V DC', 'bolted (MIDI)')
box(410, 105, 170, 100, 'changed', 'Polarity guard', '2 transistors', 'instead of 1')
box(700, 105, 210, 100, 'changed', 'Main breaker', '50 A after 0.65 s', '160 A at once')
box(270, 250, 220, 100, 'new', 'Head supply', '16.8 V, 2 A, stays on', 'when the motors stop')
box(530, 385, 200, 100, 'changed', 'Brake, twice', '2 x nerv’s channel', 'about 2.5 kW')
box(490, 520, 240, 100, 'same', 'Controller', 'STM32H7, motion chip,', 'memory, USB, 5 V and 3.3 V')
box(40, 385, 200, 100, 'same', 'Stop button', 'and its latch, cuts', 'breaker and branches')
box(270, 385, 220, 100, 'changed', 'CAN, five buses', 'two legs, two arms,', 'waist with the neck')
box(530, 250, 200, 100, 'new', 'Start charger', 'one 2.5 A source, fills', 'one branch at a time')
box(40, 520, 410, 100, 'same', 'What stays the same in the program', 'trips, latches, checks before start, start order,', 'limits are new numbers')
const P: [K, string, string][] = [['changed', 'Right leg', '20 A lasting. Off: 46 A / 0.65 s, 139 A'], ['changed', 'Left leg', '20 A lasting. Off: 46 A / 0.65 s, 139 A'], ['changed', 'Right arm, neck', 'nerv’s leg branch. Off: 17.9 A / 0.35 s, 52 A'], ['changed', 'Left arm', 'as the right arm'], ['changed', 'Waist', 'as the arms']]
P.forEach(([k, a, b], i) => box(1060, 110 + i * 118, 500, 84, k, a, b, i < 2 ? 'XT90 with CAN pins' : 'XT30 with CAN pins, as on nerv'))
// the board to scale
const [, BW, BH] = src.match(/\[EcadBoard 0\.0 0\.0 ([\d.]+) ([\d.]+)/)!.map(Number), S = 5.6, X0 = 340, Y0 = 745
const NAME: Record<string, string> = { J1: 'battery', J2: 'head', J5: 'brake 1', J7: 'brake 2', J11: 'right leg', J12: 'left leg', J13: 'right arm', J14: 'left arm', J15: 'waist', F1: 'fuse' }
const BACK = [...src.matchAll(/\[EcadPlaceBack "(Q(?:1|2|3|7[12]|[1256][1-5]))" ([\d.]+) ([\d.]+)/g)]
// outlines in the footprint's own directions: left, top, right, bottom (KiCad courtyards)
const SIZE = (r: string): [number[], K] => /^J1$/.test(r) ? [[-5.45, -25.1, 16.35, 4.1], 'changed'] : /^J1[12]$/.test(r) ? [[-10.65, -24.85, 10.65, 3.25], 'changed'] : /^J1[345]$/.test(r) ? [[-11.98, -3.75, 1.05, 12.25], 'changed'] : r === 'J2' ? [[-1.6, -2.22, 10.88, 4.72], 'new'] : /^J[57]$/.test(r) ? [[-3.83, -9.42, 6.83, 1.49], 'changed'] : r === 'F1' ? [[-21, -6.5, 21, 6.5], 'changed'] : /^RS/.test(r) ? [[-4.38, -1.9, 4.38, 1.9], 'changed'] : [[-6.9, -5.3, 6.9, 5.3], 'changed']
out.push(`<rect x="${X0}" y="${Y0}" width="${BW * S}" height="${BH * S}" rx="${2 * S}" fill="#f4f4f0" stroke="#333" stroke-width="3"/>`)
for (const [, r, x, y] of BACK) out.push(`<rect x="${(X0 + (+x - 6.9) * S).toFixed(1)}" y="${(Y0 + (+y - 5.3) * S).toFixed(1)}" width="${(13.8 * S).toFixed(1)}" height="${(10.6 * S).toFixed(1)}" fill="none" stroke="#888" stroke-width="1.5" stroke-dasharray="5 4"/>`), text(+(X0 + +x * S).toFixed(1), +(Y0 + +y * S + 5).toFixed(1), r, 12, 'text-anchor="middle" fill="#777"')
for (const [, r, x, y, a] of src.matchAll(/\[EcadPlace "(J(?:1|2|5|7|1[1-5])|F1|RS\d+)" ([\d.]+) ([\d.]+) ([\d.]+)\]/g)) {
  const [b, k] = SIZE(r), t = +a * Math.PI / 180, c = Math.round(Math.cos(t)), s = Math.round(Math.sin(t)), turn = (u: number, v: number) => [+x + u * c - v * s, +y + u * s + v * c] // Loon turns clockwise, y down
  const [p, q] = [turn(b[0], b[1]), turn(b[2], b[3])], l = X0 + Math.min(p[0], q[0]) * S, o = Y0 + Math.min(p[1], q[1]) * S, w = Math.abs(p[0] - q[0]) * S, h = Math.abs(p[1] - q[1]) * S
  out.push(`<rect x="${l.toFixed(1)}" y="${o.toFixed(1)}" width="${w.toFixed(1)}" height="${h.toFixed(1)}" fill="${FILL[k]}" stroke="${LINE[k]}" stroke-width="1.5"/>`)
  text(+(l + w / 2).toFixed(1), +(o + h / 2 + 5).toFixed(1), NAME[r] ?? (r.startsWith('RS') ? '' : r), NAME[r] ? 14 : 12, 'text-anchor="middle"') }
text(40, Y0 + 30, `Board: ${BW} x ${BH} mm`, 20, 'font-weight="700"')
;['True to scale, seen from', 'the front (below in the', 'robot). Lies flat on the', 'battery, under the neck.', '', 'Solid: plugs, fuse and', 'current sensors, front.', 'Dashed: big transistors', '(Q) on the back. The other', '470 parts fit as well and', 'are left out here.'].forEach((r, i) => text(40, Y0 + 60 + i * 24, r, 16))
text(40, 1362, 'Routed on 6 layers. Nothing measured or ordered. Trip values calculated from the simulated walk at 70 kg.', 16)
console.log(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1385" width="1600" height="1385" font-family="Helvetica, Arial, sans-serif" fill="#1b1b1b"><rect width="1600" height="1385" fill="#fff"/>\n${out.join('\n')}\n</svg>`)
