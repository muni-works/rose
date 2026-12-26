// The board's silk, checked in the finished KiCad file: Cam's art is all there, every plug is named, nothing is printed where it can't be read.
//   node silk.ts nerv.kicad_pcb [pieces.json]     another board brings its own list of pieces
// Exit 0: all fine. 1: something is missing, covered or on the wrong plug. How it looks still needs a person and a picture.
import { readFileSync } from 'node:fs'
import { parseSexp } from '../../shared/copper-check/copper.ts'

type Sexp = string | Sexp[]
type Pt = [number, number]
type Side = 'F' | 'B'
type Stroke = { a: Pt; b: Pt; w: number }

// Every piece, its side and, for a name, the plug it belongs to. L and R are the robot's own sides.
type Pieces = Record<string, [Side, string?]>
const PIECES: Pieces = {
  SILK_LOGO_F: ['F'], SILK_FIGURE: ['F'], SILK_HV_F: ['F'], SILK_RULER_F: ['F'], SILK_SIDES: ['F'],
  SILK_LOGO_B: ['B'], SILK_TAG: ['B'], SILK_SMILE: ['B'], SILK_TITLE: ['B'], SILK_HV_B: ['B'], SILK_RULER_B: ['B'],
  SILK_R_LEG: ['F', 'J11'], SILK_L_LEG: ['F', 'J12'], SILK_R_ARM: ['F', 'J13'], SILK_L_ARM: ['F', 'J14'],
  SILK_USB: ['F', 'J3'], SILK_STOP: ['F', 'J4'], SILK_BRAKE: ['F', 'J5'], SILK_SWD: ['F', 'J6'], SILK_PC_48V: ['F', 'J2'], SILK_48V: ['F', 'J1'],
  SILK_PLUS_F: ['F'], SILK_MINUS_F: ['F'], SILK_PLUS_B: ['B'], SILK_MINUS_B: ['B'],
}
const POLES: Record<string, string> = { SILK_PLUS_F: '2', SILK_PLUS_B: '2', SILK_MINUS_F: '1', SILK_MINUS_B: '1' } // pins of J1
const ARROWS: Record<string, 'up' | 'left'> = { SILK_USB: 'up', SILK_STOP: 'up', SILK_PC_48V: 'left' }
const THIN = 0.15, GAP = 0.08, EDGE = 0.3

const lists = (s: Sexp, name: string) => (s as Sexp[]).filter((c): c is Sexp[] => Array.isArray(c) && c[0] === name)
const nums = (s: Sexp | undefined) => ((s as Sexp[]) ?? []).slice(1).map(Number).filter((n) => !Number.isNaN(n))
const layerOf = (s: Sexp) => String(lists(s, 'layer')[0]?.[1] ?? '')
const turn = ([x, y]: Pt, deg: number): Pt => {
  const r = (deg * Math.PI) / 180
  return [x * Math.cos(r) + y * Math.sin(r), -x * Math.sin(r) + y * Math.cos(r)]
}
const along = ({ a, b }: Stroke): Pt[] => {
  const n = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / 0.05))
  return Array.from({ length: n + 1 }, (_, i) => [a[0] + ((b[0] - a[0]) * i) / n, a[1] + ((b[1] - a[1]) * i) / n] as Pt)
}

export const check = (text: string, pieces: Pieces = PIECES) => {
  const wrong: string[] = []
  const board = (parseSexp(text)[0] ?? []) as Sexp[]
  const parts = lists(board, 'footprint').map((f) => {
    const [x, y, deg = 0] = nums(lists(f, 'at')[0])
    const at = (p: Pt): Pt => { const [u, v] = turn(p, deg); return [x + u, y + v] }
    const ref = String(lists(f, 'property').find((p) => p[1] === 'Reference')?.[2])
    return { f, ref, x, y, at, name: String(f[1]).replace(/^.*:/, '') }
  })
  const art = parts.filter((p) => p.name.startsWith('SILK_'))
  const real = parts.filter((p) => !p.name.startsWith('SILK_'))

  const pads = real.flatMap((p) => lists(p.f, 'pad').map((pad) => {
    const [x, y, deg = 0] = nums(lists(pad, 'at')[0])
    const [w, h] = nums(lists(pad, 'size')[0])
    const layers = (lists(pad, 'layers')[0] ?? []).map(String)
    return { ref: p.ref, pin: String(pad[1]), c: p.at([x, y]), deg, w, h, round: String(pad[3]) === 'circle', on: (s: Side) => layers.some((l) => /^\*\.|^F&B/.test(l) || l === `${s}.Cu` || l === `${s}.Mask`) }
  }))
  const vias = lists(board, 'via').map((v) => ({ c: nums(lists(v, 'at')[0]).slice(0, 2) as Pt, r: nums(lists(v, 'size')[0])[0] / 2 }))
  const bodies = real.filter((p) => !/^H\d/.test(p.ref)).flatMap((p) => {
    const yard = p.f.filter((c): c is Sexp[] => Array.isArray(c) && /^fp_(line|rect|poly|circle|arc)$/.test(String(c[0])) && /CrtYd$|Courtyard$/.test(layerOf(c)))
    if (!yard.length) return []
    const pts = yard.flatMap((c) => {
      if (c[0] === 'fp_circle') {
        const [cx, cy] = nums(lists(c, 'center')[0]), [ex, ey] = nums(lists(c, 'end')[0]), r = Math.hypot(ex - cx, ey - cy)
        return [[cx - r, cy - r], [cx + r, cy + r]] as Pt[]
      }
      return [...['start', 'mid', 'end'].flatMap((k) => lists(c, k)), ...lists(c, 'pts').flatMap((q) => lists(q, 'xy'))].map((q) => nums(q) as Pt)
    }).map(p.at)
    const xs = pts.map((q) => q[0]), ys = pts.map((q) => q[1])
    return [{ ref: p.ref, side: layerOf(yard[0])[0] as Side, x0: Math.min(...xs), x1: Math.max(...xs), y0: Math.min(...ys), y1: Math.max(...ys) }]
  })
  const cuts = board.filter((c): c is Sexp[] => Array.isArray(c) && /^gr_/.test(String(c[0])) && layerOf(c) === 'Edge.Cuts')
    .flatMap((c) => ['start', 'end'].flatMap((k) => lists(c, k)).map((q) => nums(q) as Pt))
  const [bx0, bx1, by0, by1] = [Math.min(...cuts.map((p) => p[0])), Math.max(...cuts.map((p) => p[0])), Math.min(...cuts.map((p) => p[1])), Math.max(...cuts.map((p) => p[1]))]
  if (!pads.length || !vias.length || !bodies.length || cuts.length < 2) return { wrong: ['no pads, vias, bodies or outline read'], strokes: 0 }

  // Part numbers and values belong on Fab.
  for (const p of parts) for (const t of [...lists(p.f, 'property'), ...lists(p.f, 'fp_text')]) {
    const hidden = lists(t, 'hide').some((h) => h[1] !== 'no') || t.includes('hide')
    if (/SilkS|Silkscreen/.test(layerOf(t)) && !hidden && (t[1] === 'Reference' || t[1] === 'Value' || t[1] === 'reference' || t[1] === 'value' || String(t[2]).includes('REFERENCE'))) wrong.push(`${p.ref}: part number or value printed`)
  }
  for (const a of art) if (!pieces[a.name]) wrong.push(`${a.name}: not in the list`)

  let strokes = 0
  const middle = new Map<string, Pt>()
  for (const [name, [side]] of Object.entries(pieces)) {
    const found = art.filter((a) => a.name === name)
    if (found.length !== 1) { wrong.push(`${name}: ${found.length} times on the board`); continue }
    const lines = lists(found[0].f, 'fp_line').map((l) => ({
      a: found[0].at(nums(lists(l, 'start')[0]) as Pt), b: found[0].at(nums(lists(l, 'end')[0]) as Pt),
      w: nums(lists(lists(l, 'stroke')[0], 'width')[0])[0], layer: layerOf(l),
    }))
    if (!lines.length) { wrong.push(`${name}: empty`); continue }
    strokes += lines.length
    const xs = lines.flatMap((l) => [l.a[0], l.b[0]]), ys = lines.flatMap((l) => [l.a[1], l.b[1]])
    middle.set(name, [(Math.min(...xs) + Math.max(...xs)) / 2, (Math.min(...ys) + Math.max(...ys)) / 2])
    const say = new Set<string>()
    for (const l of lines) {
      if (l.layer !== `${side}.SilkS` && l.layer !== `${side}.Silkscreen`) say.add(`on ${l.layer}`)
      if (l.w < THIN) say.add(`line ${l.w} mm, too thin to print`)
      const r = l.w / 2
      for (const [x, y] of along(l)) {
        if (Math.min(x - bx0, bx1 - x, y - by0, by1 - y) < r + EDGE) say.add('too close to the edge')
        for (const p of pads) {
          if (!p.on(side) || Math.hypot(x - p.c[0], y - p.c[1]) > (p.w + p.h) / 2 + 1) continue
          const [u, v] = turn([x - p.c[0], y - p.c[1]], -p.deg)
          if ((p.round ? Math.hypot(u, v) - p.w / 2 : Math.hypot(Math.max(0, Math.abs(u) - p.w / 2), Math.max(0, Math.abs(v) - p.h / 2))) < r + GAP) say.add(`on pad ${p.ref}.${p.pin}`)
        }
        for (const v of vias) if (Math.hypot(x - v.c[0], y - v.c[1]) < v.r + r) say.add(`on the via at ${v.c.join('/')}`)
        for (const b of bodies) if (b.side === side && x > b.x0 && x < b.x1 && y > b.y0 && y < b.y1) say.add(`under ${b.ref}`)
      }
    }
    for (const s of say) wrong.push(`${name}: ${s}`)
  }

  // The nearest plug to a name is its own, or an arrow in the name points at it.
  const gap = (name: string, ref: string) => {
    const b = bodies.find((q) => q.ref === ref), m = middle.get(name)
    return b && m ? Math.hypot(Math.max(b.x0 - m[0], 0, m[0] - b.x1), Math.max(b.y0 - m[1], 0, m[1] - b.y1)) : Infinity
  }
  const pointsAt = (name: string, ref: string) => {
    const b = bodies.find((q) => q.ref === ref), m = middle.get(name)
    if (!b || !m || gap(name, ref) > 10) return false
    return ARROWS[name] === 'up' ? b.y1 < m[1] && m[0] > b.x0 && m[0] < b.x1 : ARROWS[name] === 'left' && b.x1 < m[0] && m[1] > b.y0 && m[1] < b.y1
  }
  const named = Object.entries(pieces).filter(([, v]) => v[1]).map(([n, v]) => [n, v[1]!] as const)
  for (const [name, ref] of named) {
    const nearest = named.map(([, r]) => r).sort((p, q) => gap(name, p) - gap(name, q))[0]
    if (nearest !== ref && !pointsAt(name, ref)) wrong.push(`${name}: should be at ${ref}, the nearest plug is ${nearest}`)
  }
  for (const [name, pin] of Object.entries(POLES)) {
    if (!pieces[name]) continue   // a board may leave it to the marks in the plug's own footprint
    const m = middle.get(name)
    const near = pads.filter((p) => p.ref === 'J1' && (p.pin === '1' || p.pin === '2')).sort((p, q) => m ? Math.abs(p.c[0] - m[0]) - Math.abs(q.c[0] - m[0]) : 0)[0]
    if (near?.pin !== pin) wrong.push(`${name}: next to J1 pin ${near?.pin}, belongs to pin ${pin}`)
  }
  // The two battery pads are the eyes, seen from the back: the smile sits centred below them.
  const eyes = pads.filter((p) => p.ref === 'J1' && (p.pin === '1' || p.pin === '2')), smile = middle.get('SILK_SMILE')
  if (eyes.length !== 2) wrong.push('J1: two battery pads expected')
  else if (smile && (Math.abs(smile[0] - (eyes[0].c[0] + eyes[1].c[0]) / 2) > 0.3 || smile[1] < eyes[0].c[1])) wrong.push('SILK_SMILE: not below its eyes, the battery pads')
  return { wrong, strokes }
}

if (import.meta.main ?? process.argv[1]?.endsWith('silk.ts')) {
  const [file, list] = process.argv.slice(2)
  if (!file) throw new Error('node silk.ts nerv.kicad_pcb [pieces.json]')
  const pieces: Pieces = list ? JSON.parse(readFileSync(list, 'utf8')) : PIECES
  const { wrong, strokes } = check(readFileSync(file, 'utf8'), pieces)
  console.log(wrong.length ? wrong.join('\n') : `${Object.keys(pieces).length} pieces, ${strokes} lines, no part numbers, every name at its plug, + and - at the right pins of J1`)
  process.exit(wrong.length ? 1 : 0)
}
