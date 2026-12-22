// Compares kore's own footprints with the makers' drawings, pad by pad, seen from the top (x right, y down, mm).
// Run: node electronics/kore/v0/tools/footprint-drawings/check.ts     Exit code 1: at least one footprint fails.
// The numbers below are typed in from the drawings named with each part. Results and sources: ../../FOOTPRINTS.md
import { readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

type Pad = { x: number; y: number; w: number; h: number; layers: string }
type Grid = {
  file: string; source: string; rows: string[]; cols: number; pitchX: number; pitchY: number; ball: number; empty: string[]
}

const v0 = join(dirname(fileURLToPath(import.meta.url)), '..', '..')
const ROWS = ['', 'A'].flatMap(p => [...'ABCDEFGHJKLMNPRTUVWY'].map(l => p + l)) // no I, O, Q, S, X, Z

const pads = (name: string): Map<string, Pad> => {
  const text = readFileSync(join(v0, 'kore.pretty', `${name}.kicad_mod`), 'utf8')
  const found = [...text.matchAll(/\(pad "([^"]+)" smd \w+ \(at ([-\d.]+) ([-\d.]+)\) \(size ([\d.]+) ([\d.]+)\) \(layers ([^)]*)\)/g)]
  const total = text.split('(pad ').length - 1
  if (found.length !== total) throw new Error(`${name}: read ${found.length} of ${total} pads`)
  const map = new Map(found.map(m => [m[1], { x: +m[2], y: +m[3], w: +m[4], h: +m[5], layers: m[6] }]))
  if (map.size !== total) throw new Error(`${name}: a pad name is used twice`)
  return map
}

const GRIDS: Grid[] = [
  {
    file: 'Rockchip_WLCSP-20_1.65x2.05mm_P0.4mm', source: 'Rockchip RK860 datasheet rev 1.6, fig. 1-3 (top view) and 6-1',
    rows: ROWS.slice(0, 5), cols: 4, pitchX: 0.4, pitchY: 0.4, ball: 0.265, empty: [],
  },
  {
    file: 'Micron_TFBGA-315_12.4x15mm', source: 'Micron package code DS: 11.2 CTR / 14 and 14.0 CTR / 20',
    rows: ROWS.slice(0, 21), cols: 15, pitchX: 0.8, pitchY: 0.7, ball: 0.475, empty: [],
  },
  {
    file: 'Rockchip_FCBGA-1088_23x23mm_P0.65mm', source: 'Rockchip RK3588 datasheet rev 1.1, fig. 2-2, 2-3, 2-5; empty places from the pin-out V1.0 ball map',
    rows: ROWS.slice(0, 34), cols: 34, pitchX: 0.65, pitchY: 0.65, ball: 0.36,
    empty: ('A29 A31 D6 D8 D12 D15 D18 D34 E15 F6 F17 F29 F34 G5 G7 G17 G28 H8 H17 H27 H34 J9 J17 J26 K10 K17 K25 L34 M4 R4 ' +
      'U6 U7 U8 U9 U10 U25 U26 U27 U28 U29 Y25 AE10 AE17 AE25 AF9 AF10 AF17 AF23 AF26 AG8 AG17 AG27 AH1 AH7 AH17 AH28 ' +
      'AJ6 AJ17 AJ29 AK1 AM1 AM6 AM11 AM13 AM19 AM21 AP3 AP5').split(' '),
  },
]

const f = (n: number) => n.toFixed(3)
let failed = 0

for (const g of GRIDS) {
  const ours = pads(g.file)
  const drawn = new Map<string, { x: number; y: number }>()
  g.rows.forEach((row, j) => {
    for (let i = 0; i < g.cols; i++) {
      if (g.empty.includes(`${row}${i + 1}`)) continue
      drawn.set(`${row}${i + 1}`, { x: (i - (g.cols - 1) / 2) * g.pitchX, y: (j - (g.rows.length - 1) / 2) * g.pitchY })
    }
  })
  const missing = [...drawn.keys()].filter(b => !ours.has(b))
  const extra = [...ours.keys()].filter(b => !drawn.has(b))
  const off = [...drawn].filter(([b]) => ours.has(b))
    .map(([b, d]) => ({ b, dx: ours.get(b)!.x - d.x, dy: ours.get(b)!.y - d.y }))
  const wrong = off.filter(o => Math.hypot(o.dx, o.dy) > 0.002)
  const worst = off.reduce((a, o) => (Math.hypot(o.dx, o.dy) > Math.hypot(a.dx, a.dy) ? o : a))
  // which pads does each ball sit on, by its own width?
  const touches = [...drawn].map(([b, d]) => ({
    b, on: [...ours].filter(([, p]) => Math.hypot(p.x - d.x, p.y - d.y) < (p.w + g.ball) / 2 - 1e-6).map(([n]) => n),
  }))
  const bridged = touches.filter(t => t.on.length > 1)
  const lost = touches.filter(t => !t.on.includes(t.b))
  const foreign = touches.filter(t => t.on.some(n => n !== t.b))
  const bad = wrong.length + missing.length + extra.length > 0
  if (bad) failed++
  console.log(`\n${bad ? 'FAILS' : 'matches'}  ${g.file}\n  ${g.source}`)
  console.log(`  balls: drawing ${drawn.size}, ours ${ours.size}, missing [${missing}], too many [${extra}]`)
  console.log(`  moved by more than 0.002 mm: ${wrong.length}, largest ${worst.b} by x ${f(worst.dx)}, y ${f(worst.dy)}`)
  console.log(`  balls that touch a wrong pad: ${foreign.length}, that touch two pads: ${bridged.length}, that miss their own pad: ${lost.length}`)
  const a = g.rows[0], z = g.rows.at(-1)!, m = g.rows[Math.floor(g.rows.length / 2)], c = Math.ceil(g.cols / 2)
  for (const b of [`${a}1`, `${a}${g.cols}`, `${m}${c}`, `${z}1`, `${z}${g.cols}`]) {
    const d = drawn.get(b), o = ours.get(b)
    if (d && o) console.log(`  ${b.padEnd(5)} ours ${f(o.x)}, ${f(o.y)}  drawing ${f(d.x)}, ${f(d.y)}  ball sits on [${touches.find(t => t.b === b)!.on}]`)
  }
}

// Module edge. No public drawing gives the fingers, so this compares with the socket they have to meet:
// contact positions of KiCad 10.0.9's SODIMM-260 DDR4 socket (from TE 2309407), measured from its middle.
{
  const contact = (p: number) => -33.375 + Math.floor((p - 1) / 2) * 0.5 + (p > 144 ? 2 : 0) + (p % 2 ? 0 : 0.25)
  const board = readFileSync(join(v0, 'kore.kicad_pcb'), 'utf8')
  const at = board.slice(board.indexOf('(footprint "kore:SODIMM-260_Edge"')).match(/\(at ([\d.]+) ([\d.]+)\)/)!
  const middle = +at[1] - 69.6 / 2 // footprint origin, seen from the middle of the 69.6 mm board
  const ours = pads('SODIMM-260_Edge')
  const off = [...ours].map(([n, p]) => ({ n: +n, d: p.x + middle - contact(+n) }))
  // half a pitch either way: closer than that to a contact, or on none
  const meets = (n: number) => [...ours.keys()].map(Number)
    .find(c => (c - n) % 2 === 0 && Math.abs(ours.get(`${n}`)!.x + middle - contact(c)) < 0.25) ?? 'none'
  const wrong = off.filter(o => meets(o.n) !== o.n)
  const sides = [...ours].filter(([n, p]) => p.layers.includes(+n % 2 ? 'F.Cu' : 'B.Cu')).length
  if (wrong.length) failed++
  console.log(`\n${wrong.length ? 'FAILS' : 'matches'}  SODIMM-260_Edge\n  against the socket's contacts, not against a module drawing`)
  console.log(`  fingers ${ours.size}, on the right side (odd top, even bottom) ${sides}, that miss their own contact ${wrong.length}, of these on none ${wrong.filter(o => meets(o.n) === 'none').length}`)
  for (const n of [1, 2, 143, 144, 145, 146, 259, 260]) {
    console.log(`  ${String(n).padEnd(4)} ours ${f(ours.get(`${n}`)!.x + middle)}  socket ${f(contact(n))}  off ${f(off.find(o => o.n === n)!.d)}  meets contact ${meets(n)}`)
  }
}

process.exit(failed ? 1 : 0)
