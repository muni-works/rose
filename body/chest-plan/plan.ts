// Space plan of the mini's chest, option A (33 mm deeper than today). Boxes only. DO NOT MAKE: nothing here is a drawing of a part.
// node plan.ts            prints overlaps, gaps under 3 mm and places where the wall is too close
// node plan.ts pictures   also writes top.svg and side.svg
// x forward, y to the robot's left, z up, mm, chest coordinates as in body/loon/mini.
import fs from 'node:fs'

const DEEPER = 33
const CORNER = 6 // the plan's allowance: the chest's front corners may get this much fuller
const wall = JSON.parse(fs.readFileSync(new URL('./wall.json', import.meta.url), 'utf8')) // inner face of today's 3 mm wall

type Box = { id: string; name: string; at: number[]; kind: 'part' | 'room' | 'frame'; with?: string[]; note?: string; tried?: boolean }
// at: x0 x1 y0 y1 z0 z1. kind room: free space a part needs. with: boxes it belongs to or may touch.
// tried: a proposal for something that has no agreed place yet.
const BOXES: Box[] = [
  { id: '1', name: 'pack (hart), 118 x 86 x 80', at: [-38, 42, -52, 34, 90, 208], kind: 'part' },
  { id: '2', name: 'pack plug pair, at the rear of the side slot', at: [-38, -5, 35.5, 53.5, 90, 190], kind: 'part' },
  { id: '3', name: 'bend of the pack lead, over the top into the slot', at: [-38, -5, 16, 53.5, 190, 220], kind: 'room', with: ['1', '2'] },
  { id: '4', name: 'blower, lower', at: [-4, 47, 39, 54, 92, 143], kind: 'part' },
  { id: '5', name: 'blower, upper', at: [-4, 47, 39, 54, 146, 197], kind: 'part' },
  { id: '6', name: 'air into both blowers', at: [-4, 47, 34, 39, 92, 197], kind: 'room', with: ['1', '4', '5'] },
  { id: '7', name: 'nerv 88.5 x 80, with 10 mm behind and 11 in front', at: [45, 67.6, -56, 24, 121, 209.5], kind: 'part' },
  { id: '8', name: 'nerv, lower motor plugs J11 J12', at: [56.6, 67.6, -45, -11, 96, 121], kind: 'room', with: ['7'] },
  { id: '9', name: 'nerv, upper motor plugs J13 J14', at: [56.6, 67.6, -42, -8, 209.5, 234.5], kind: 'room', with: ['7'] },
  { id: '10', name: 'nerv, battery plug with bend', at: [56.6, 67.6, 24, 74, 152, 175], kind: 'room', with: ['7'] },
  { id: '11', name: 'nerv, waist plug J20 (7 high, to be measured)', at: [48, 55, 24, 49, 121.5, 138.5], kind: 'room', with: ['7'] },
  { id: '12', name: 'nerv, back plugs J4 J18 (4.3 high, to be measured)', at: [50.7, 55, 24, 49, 138.5, 172.5], kind: 'room', with: ['7', '11'] },
  { id: '36', name: 'nerv, right-hand plugs J3 J5', at: [56.6, 67.6, -71, -56, 133, 158], kind: 'room', with: ['7'] },
  { id: '13', name: 'waist cable down from J20', at: [48, 55, 32, 42, 84, 121.5], kind: 'room', with: ['11'] },
  { id: '14', name: 'charge socket, 28 x 28 x 30', at: [44, 74, 0, 28, 92, 120], kind: 'part' },
  { id: '15', name: 'power panel (kore), 8 mm with plugs', at: [77, 85, -53, 7, 192, 222], kind: 'part' },
  { id: '16', name: 'stop socket and plate (kore)', at: [73, 83, 8, 54, 185, 229], kind: 'part' },
  { id: '17', name: 'neck plate, 10 mm', at: [-44, 43, -54.8, 54.8, 225.5, 235.5], kind: 'frame' },
  { id: '18', name: 'neck lock with its lever', at: [-34.5, 30, -34.5, 34.5, 235.5, 248.5], kind: 'part', with: ['17'] },
  { id: '19', name: 'neck wires, down through the plate with their bend', at: [-2, 18, -10, 24, 211.5, 225.5], kind: 'room', with: ['17', '20'] },
  { id: '37', name: 'neck wires, clipped flat under the plate', at: [-2, 18, 24, 54, 219.5, 225.5], kind: 'room', with: ['17', '19'] },
  { id: '20', name: 'brake board 80 x 68 x 14, open in the middle', at: [-38, 42, -52.5, 15.5, 211.5, 225.5], kind: 'part', with: ['17'] },
  { id: '21', name: 'brake board, both plugs at the front edge', at: [42, 72, -7, 15.5, 211.5, 225.5], kind: 'room', with: ['20', '17'] },
  { id: '22', name: 'side rail, left', at: [-46, 44, 54.8, 58, 84, 262], kind: 'frame', with: ['17'] },
  { id: '23', name: 'side rail, right', at: [-46, 44, -58, -54.8, 84, 262], kind: 'frame', with: ['17'] },
  { id: '24', name: 'panel and blower board, 38 x 38 x 12, upright', at: [58, 70, 27, 65, 178, 216], kind: 'part', tried: true },
  { id: '25', name: 'plugs of 24, on the top edge', at: [58, 70, 27, 65, 216, 231], kind: 'room', with: ['24'], tried: true },
  { id: '26', name: 'charge switch board, 55 x 16 x 8, upright', at: [58, 66, 31, 47, 93, 148], kind: 'part', tried: true },
  { id: '27', name: 'leads of 26, to the left', at: [58, 66, 47, 62, 120, 148], kind: 'room', with: ['26'], tried: true },
  { id: '28', name: 'USB-C socket on a cable, inside the rear hatch', at: [-49, -39, -34, -20, 212, 222], kind: 'part', tried: true },
  { id: '29', name: 'battery lead forward, over the blowers', at: [-5, 56, 41, 53, 197, 208.5], kind: 'room', with: ['3', '38'], tried: true },
  { id: '38', name: 'battery lead, across to the left', at: [46, 56, 53, 74, 198, 210], kind: 'room', with: ['29', '30'], tried: true },
  { id: '30', name: 'battery lead down to its nerv plug', at: [46, 56, 62, 74, 163, 210], kind: 'room', with: ['38', '10'], tried: true },
  { id: '34', name: 'air in: front slots, plate edge, blowers', at: [18, 56, 16, 54, 211.5, 225.5], kind: 'room', with: ['17', '19', '37', '20', '21'] },
  { id: '35', name: 'air out: through the left rail, under the shoulder', at: [0, 40, 54, 74, 92, 160], kind: 'room', with: ['4', '5', '22'] },
  { id: '39', name: 'new left rail, front lip outward', at: [40, 44, 58, 69, 84, 262], kind: 'frame', with: ['22'], tried: true },
  { id: '40', name: 'new right rail, front lip outward', at: [40, 44, -69, -58, 84, 262], kind: 'frame', with: ['23'], tried: true },
  { id: '43', name: 'its top edge folded back over the pack, 20 x 2, rail to rail', at: [24, 44, -54.8, 54.8, 208.5, 210.5], kind: 'frame', with: ['22', '23', '34', '41', '29'], tried: true },
  { id: '41', name: 'front plate, ties right rail, deck and neck plate; carries nerv', at: [44, 46, -58, 34, 84, 235], kind: 'frame', with: ['7', '14', '17', '21', '23', '34', '40'], tried: true },
  { id: '31', name: 'neck ring, hard part', at: [-44, 44, -44, 44, 235.5, 262], kind: 'part', with: ['17', '18'] },
  { id: '32', name: 'shoulder motor, left', at: [-39.3, 39.3, 58, 99.5, 166.7, 245.3], kind: 'part', with: ['22'] },
  { id: '33', name: 'shoulder motor, right', at: [-39.3, 39.3, -99.5, -58, 166.7, 245.3], kind: 'part', with: ['23'] },
]
// The pack slides straight back. Everything in this corridor has to be out of the way.
const REMOVAL: Box[] = [
  { id: 'P', name: 'pack', at: [-120, -38, -52, 34, 90, 208], kind: 'room', with: ['1', '2', '3'] },
  { id: 'L', name: 'its plug and lead', at: [-120, -38, 16, 54, 90, 220], kind: 'room', with: ['1', '2', '3'] },
]

const step = wall.step
const wallAt = (table: (number | null)[][], y: number, z: number) => {
  const i = Math.round((y - wall.y0) / step)
  const k = Math.round((z - wall.z0) / step)
  return table[i]?.[k] ?? null
}
const wallGaps = (b: Box) => {
  const [x0, x1, y0, y1, z0, z1] = b.at
  let front = Infinity
  let back = Infinity
  let outside = false
  let [frontAt, backAt] = ['', '']
  for (let y = y0; ; y = Math.min(y + step, y1)) {
    for (let z = z0; ; z = Math.min(z + step, z1)) {
      const f = wallAt(wall.front, y, z)
      const r = wallAt(wall.back, y, z)
      if (f === null || r === null) outside = true
      else {
        if (f + DEEPER - x1 < front) [front, frontAt] = [f + DEEPER - x1, `y ${y} z ${z}`]
        if (x0 - r < back) [back, backAt] = [x0 - r, `y ${y} z ${z}`]
      }
      if (z >= z1) break
    }
    if (y >= y1) break
  }
  return { front, back, outside, frontAt, backAt }
}
// Distance between two boxes; negative = the smallest overlap.
const distance = (a: Box, b: Box) => {
  const gaps = [0, 2, 4].map((k) => Math.max(a.at[k] - b.at[k + 1], b.at[k] - a.at[k + 1]))
  const apart = gaps.filter((g) => g > 0)
  return apart.length ? Math.hypot(...apart) : Math.max(...gaps)
}
const belongs = (a: Box, b: Box) => a.with?.includes(b.id) || b.with?.includes(a.id)

// What a small gap means. Positions are good to 2 mm, so anything under 2 mm may be zero.
const MOVES = ['1', '2', '3'] // go in and out by hand with the pack
const LIVE = ['7', '8', '9', '10', '11', '12', '14', '20', '21', '24', '25', '26', '27', '36'] // boards, plugs, contacts
const sort = (a: Box, b: Box) => {
  if ([a, b].some((p) => MOVES.includes(p.id))) return 'slide'
  const air = [a, b].some((p) => ['6', '34', '35'].includes(p.id))
  return !air && [a, b].some((p) => LIVE.includes(p.id)) ? 'apart' : 'touch'
}

const rows: [number, string, string][] = []
for (let i = 0; i < BOXES.length; i++)
  for (let j = i + 1; j < BOXES.length; j++) {
    const [a, b] = [BOXES[i], BOXES[j]]
    if (belongs(a, b)) continue
    const d = distance(a, b)
    if (d < 3) rows.push([d, `${a.id} ${a.name}  |  ${b.id} ${b.name}`, sort(a, b)])
  }
rows.sort((p, q) => p[0] - q[0])
console.log('OVERLAPS (mm)')
for (const [d, text] of rows.filter(([d]) => d < -0.05)) console.log(d.toFixed(1).padStart(6), text)
const KINDS = [
  ['slide', 'HAS TO SLIDE: goes in and out with the pack, wants 2 mm or a guide'],
  ['apart', 'MUST NOT TOUCH: a board, plug or contact, under 2 mm it needs insulation or more room'],
  ['touch', 'MAY TOUCH: cables, air and fixed parts, no sharp edge on a cable'],
]
for (const [kind, title] of KINDS) {
  console.log(`\nGAPS UNDER 3 mm, ${title}`)
  for (const [d, text] of rows.filter(([d, , k]) => d >= -0.05 && k === kind)) console.log(Math.max(0, d).toFixed(1).padStart(6), text)
}
console.log(`\nCHEST WALL (front corners may get ${CORNER} mm fuller)`)
for (const b of BOXES) {
  if (['17', '22', '23'].includes(b.id) || ['31', '32', '33', '35'].includes(b.id)) continue // not meant to be inside the wall, or today's rails
  const { front, back, outside, frontAt, backAt } = wallGaps(b)
  const text = [front < 3 && `front ${front.toFixed(1)} (${frontAt})`, back < 3 && `back ${back.toFixed(1)} (${backAt})`, outside && 'beyond the chest']
  if (text.some(Boolean)) console.log(`  ${b.id} ${b.name}: ${text.filter(Boolean).join(', ')}`)
}
console.log('\nIN THE WAY WHEN THE PACK COMES OUT AT THE BACK')
const inTheWay = BOXES.filter((b) => REMOVAL.some((way) => !belongs(way, b) && distance(way, b) < 0))
console.log(inTheWay.length ? inTheWay.map((b) => `  ${b.id} ${b.name}`).join('\n') : '  none, with rails without rear lips')

const COLOUR: Record<string, string> = { part: '#7aa7d9', room: '#f3d98b', frame: '#b9b9b9' }
const picture = (title: string, h: [number, number, number], v: [number, number, number], order: number, outline: string) => {
  // h, v: index into at, low end, high end
  const S = 5
  const M = 40
  const width = (h[2] - h[1]) * S + 2 * M
  const height = (v[2] - v[1]) * S + 2 * M
  const X = (x: number) => M + (x - h[1]) * S
  const Y = (y: number) => 30 + M + (v[2] - y) * S
  const bad = new Set(rows.filter(([d]) => d < -0.05).flatMap(([, text]) => text.split('  |  ').map((t) => t.split(' ')[0])))
  let out = `<rect width="100%" height="100%" fill="#fff"/><text x="${M}" y="26" font-size="17" font-weight="bold">${title}</text>`
  out += `<path d="${outline
    .split(' ')
    .map((p, i) => (i ? 'L' : 'M') + X(+p.split(',')[0]).toFixed(1) + ' ' + Y(+p.split(',')[1]).toFixed(1))
    .join(' ')} Z" fill="#fafafa" stroke="#444" stroke-width="2"/>`
  for (const b of [...BOXES].sort((p, q) => p.at[order] - q.at[order])) {
    const [a0, a1, b0, b1] = [b.at[h[0]], b.at[h[0] + 1], b.at[v[0]], b.at[v[0] + 1]]
    const dash = b.kind === 'room' ? 'stroke-dasharray="5 3"' : ''
    const stroke = bad.has(b.id) ? '#c00' : b.tried ? '#060' : '#345'
    out += `<rect x="${X(a0).toFixed(1)}" y="${Y(b1).toFixed(1)}" width="${((a1 - a0) * S).toFixed(1)}" height="${((b1 - b0) * S).toFixed(1)}" `
    out += `fill="${b.tried ? '#a9d8a0' : COLOUR[b.kind]}" fill-opacity=".45" stroke="${stroke}" stroke-width="${bad.has(b.id) ? 2.5 : 1.2}" ${dash}/>`
  }
  for (const b of BOXES) {
    const [x, y] = [X(b.at[h[0]]) + 4, Y(b.at[v[0] + 1]) + 15]
    out += `<text x="${x.toFixed(1)}" y="${y.toFixed(1)}" font-size="14" font-weight="bold" stroke="#fff" stroke-width="3" paint-order="stroke">${b.id}</text>`
  }
  BOXES.forEach((b, i) => {
    out += `<text x="${width + 8}" y="${46 + i * 19}" font-size="13" fill="${bad.has(b.id) ? '#c00' : '#222'}">${b.id}  ${b.name}</text>`
  })
  const key = 'blue = part, yellow dashed = room it needs, grey = frame, green = proposal, red edge = overlaps something'
  out += `<text x="${M}" y="${height + 22}" font-size="13">${key}. Paper only, do not make.</text>`
  const all = `width="${width + 430}" height="${Math.max(height + 34, 60 + BOXES.length * 19)}"`
  return `<svg xmlns="http://www.w3.org/2000/svg" ${all} font-family="sans-serif">${out}</svg>`
}
if (process.argv[2] === 'pictures') {
  const line = (table: (number | null)[][], y: number) => (z: number) => wallAt(table, y, z)
  const heights = Array.from({ length: 45 }, (_, i) => 92 + 4 * i)
  const side = [...heights.map((z) => [line(wall.front, 0)(z)! + DEEPER, z]), ...[...heights].reverse().map((z) => [line(wall.back, 0)(z)!, z])]
  const across = Array.from({ length: 45 }, (_, i) => -88 + 4 * i).filter((y) => wallAt(wall.front, y, 176) !== null)
  const top = [...across.map((y) => [wallAt(wall.front, y, 176)! + DEEPER, y]), ...[...across].reverse().map((y) => [wallAt(wall.back, y, 176)!, y])]
  const text = (points: number[][]) => points.map((p) => p.map((n) => n.toFixed(1)).join(',')).join(' ')
  fs.writeFileSync('side.svg', picture("Side view, from the robot's right. Front is to the right. Wall drawn at the middle", [0, -60, 95], [4, 80, 270], 3, text(side)))
  fs.writeFileSync('top.svg', picture("From above. Front is to the right, the robot's left at the top. Wall drawn at z 176", [0, -60, 95], [2, -102, 102], 5, text(top)))
}
