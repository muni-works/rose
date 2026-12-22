// Does everything fit in chest E as Cam picked it? DO NOT MAKE: drawn sizes, assumed tolerances, nothing measured.
// Run: node fit.ts [today|barrier] [extra depth] [extra width] [shoulders out, each] [moved]
// "moved": the frame, blowers and brake board follow the pack's front, which sits 15 mm further back in E than in the old plan.
// x forward, y the robot's left, z up from the waist's zero, mm. Every part is a box with a tolerance per side (size, bend, joint and play added up).
const [, , which = 'today', deep = '0', wide = '0', out = '0', layout = 'moved'] = process.argv
const EXTRA = +deep, WIDE = +wide, OUT = +out, MOVED = layout === 'moved'
// Shoulder motor RS02 (lymb, from the maker's drawing): front face at y 99.5, z 206, tilted 10 degrees. 78.5 across for 28 mm, then 65 to the back at 41.5
const MOTOR = [[39.25, -28, 0], [32.5, -41.5, -28]], MOTOR_Y = 99.5 + OUT
export const motorGap = (x: number, y: number, z: number) => {
  const dy = Math.abs(y) - MOTOR_Y, dz = z - 206, o = dy * C - dz * S, q = Math.hypot(x, -dy * S - dz * C)
  return Math.min(...MOTOR.map(([r, a, b]) => Math.hypot(Math.max(q - r, 0), Math.max(a - o, o - b, 0))))
}
type P3 = [number, number]
export type Part = { n: string; at: number[]; tol: number; on: string }

// ---- Outer shape E: front, back and half width by height
const curve = (p: P3[]) => (z: number) => {
  const n = p.length
  if (z <= p[0][0]) return p[0][1]
  if (z >= p[n - 1][0]) return p[n - 1][1]
  let i = 0
  while (z > p[i + 1][0]) i++
  const d = (j: number) => (p[j + 1][1] - p[j][1]) / (p[j + 1][0] - p[j][0])
  const m = (j: number) => j <= 0 ? d(0) : j >= n - 1 ? d(n - 2) : d(j - 1) * d(j) <= 0 ? 0 : 2 * d(j - 1) * d(j) / (d(j - 1) + d(j))
  const h = p[i + 1][0] - p[i][0], t = (z - p[i][0]) / h
  return p[i][1] * (1 + 2 * t) * (1 - t) ** 2 + h * m(i) * t * (1 - t) ** 2 + p[i + 1][1] * t * t * (3 - 2 * t) + h * m(i + 1) * t * t * (t - 1)
}
const grow = (p: P3[], by: number): P3[] => p.map(([z, v]) => [z, v + by * Math.max(0, Math.min(1, (268 - z) / 22))])
const xf = curve(grow([[78, 55.5], [92, 59.5], [115, 62.5], [150, 64], [205, 65], [230, 62.5], [250, 53], [272, 38]], EXTRA / 2))
const xb = curve(grow([[78, -58], [92, -61.5], [125, -62.5], [200, -62.5], [226, -59], [248, -50], [272, -38]], -EXTRA / 2))
const half = curve(grow([[78, 75], [92, 80], [121, 85], [160, 88], [195, 90], [225, 88], [243, 77], [258, 56], [272, 40]], WIDE / 2))
const smin = (a: number, b: number, k: number) => { const h = Math.max(0, Math.min(1, .5 + .5 * (b - a) / k)); return b + (a - b) * h - k * h * (1 - h) }
const C = Math.cos(Math.PI / 18), S = Math.sin(Math.PI / 18), SLEEVE = 50.5
export const body = (x: number, y: number, z: number) => {
  const a = x > 0 ? xf(z) : -xb(z), n = x > 0 ? 5 : 4.5, w = half(z), Y = Math.abs(y)
  let f = Math.max((((Math.abs(x) / a) ** n + (Y / w) ** n) ** (1 / n) - 1) * Math.min(a, w), z - 272)
  const o = (Y - MOTOR_Y) * C - (z - 206) * S, v = -(Y - MOTOR_Y) * S - (z - 206) * C
  f = smin(f, Math.max(Math.hypot(x, v) - SLEEVE, o - .5, -60 - o), 16)
  const t = Math.max(0, Math.min(1, ((Y - 30) * 54 + (z - 234) * -20) / (54 ** 2 + 20 ** 2)))
  f = smin(f, Math.hypot(x * .92, Y - 30 - t * 54, z - 234 + t * 20) - (32 - t), 18)
  return Math.max(f, o - .5, 78 - z)
}
const outside = (x: number, y: number, z: number) => {
  const e = .5, g = Math.hypot(body(x + e, y, z) - body(x - e, y, z), body(x, y + e, z) - body(x, y - e, z), body(x, y, z + e) - body(x, y, z - e)) / (2 * e)
  return body(x, y, z) / Math.max(.3, g)
}

// ---- The parts
const SKIN = 3, SKIN_TOL = .5
const [W, D] = which === 'barrier' ? [95, 97.5] : [86, 83], H = 122
const F = 27 + EXTRA / 2, Y0 = which === 'barrier' ? -53.5 - WIDE / 2 : -52 + (MOVED ? 1.5 : 0), TOP = 90 + H
const r = (n: string, tol: number, on: string, ...at: number[]): Part => ({ n, tol, on, at })
export const parts: Part[] = [
  r('battery pack', 1.0, 'pack', F - D, F, Y0, Y0 + W, 90, TOP),
  r('pack plug', .8, 'pack', F - D - 2, F - 41, Y0 + W, Y0 + W + 19, 96, 186),
  r('front plate', .5, 'frame', F + 1, F + 3, -58, 34, 84, TOP + 3),
  r('nerv', .5, 'front', F + 3, F + 28.1, -56, 24, 121, 209.5),
  r('nerv lower plugs', .8, 'front', F + 14.6, F + 25.6, -45, -11, 96, 121),
  r('nerv upper plugs', .8, 'front', F + 14.6, F + 25.6, -42, -8, 209.5, 234.5),
  r('nerv battery plug', .8, 'front', F + 14.6, F + 25.6, 24, 74, 152, 175),
  r('nerv right plugs', .8, 'front', F + 14.6, F + 25.6, -71, -56, 133, 158),
  r('nerv J23 plug, on the back', .8, 'front', F + 8.7, F + 13, -71, -56, 131, 142),
  r('waist plug', .8, 'front', F + 6, F + 13, 24, 49, 121.5, 138.5),
  r('charge switch board', .8, 'front', F + 13, F + 21, 31, 47, 93, 148),
  r('button and blower board', .8, 'front', F + 13, F + 25, 27, 65, 178, 231),
  r('blowers', .5, 'frame', -14, 37, 39 + WIDE / 2, 54 + WIDE / 2, 92, 197),
  r('left rail', .3, 'frame', -46, 44, 55 + WIDE / 2, 58.2 + WIDE / 2, 84, 236),
  r('right rail', .3, 'frame', -46, 44, -58.2 - WIDE / 2, -55 - WIDE / 2, 84, 236),
  r('metal strip over the pack', .3, 'frame', MOVED ? F - 18 : 24, MOVED ? F + 2 : 44, -58, 58, TOP + .5, TOP + 3),
  r('neck plate', .5, 'frame', -44, 43, -54.8, 54.8, 225.5, 235.5),
  r('brake board', .8, 'frame', MOVED ? F - 81.5 : -38, MOVED ? F - 1.5 : 42, -51.5, 16.5, TOP + 4.2, TOP + 12.2),
  r('battery cables, flat', .5, 'frame', -31, 45, 41, 51, 198, 203),
  r('capacitors, first pair', .5, 'frame', -52.5, 20.5, 37.5, 54, 206, 222.5),
  r('capacitor 3', .5, 'frame', -42, -24.5, -77.7, -60.2, 139, 176),
  r('capacitor 4', .5, 'frame', 22, 39.5, -77.7, -60.2, 139, 176),
  r('resistor plates with cover', .5, 'frame', -37, 37, 58.2 + WIDE / 2, 66 + WIDE / 2, 95, 163),
]
// Meant to touch or be joined: not a gap
const joined = new Set(['pack plug|battery pack', 'front plate|nerv', 'nerv|front plate', 'resistor plates with cover|left rail', 'left rail|metal strip over the pack', 'right rail|metal strip over the pack', 'left rail|neck plate', 'right rail|neck plate', 'front plate|right rail', 'front plate|metal strip over the pack', 'front plate|left rail', 'blowers|left rail', 'left rail|capacitors, first pair', 'left rail|blowers'])
const linked = (a: Part, b: Part) => joined.has(a.n + '|' + b.n) || joined.has(b.n + '|' + a.n) || (a.on === b.on && a.on === 'front')

// Goes through an opening in that sheet: overlap is wanted, the opening isn't drawn
const through = (a: string, b: string) => /rail|neck plate/.test(b) && /nerv|button/.test(a) || /rail|neck plate/.test(a) && /nerv|button/.test(b)

export const gaps = () => {
  const out: { a: string; b: string; gap: number; tol: number; left: number }[] = []
  parts.forEach((a, i) => {
    parts.slice(i + 1).forEach(b => {
      if (linked(a, b)) return
      const gap = Math.max(...[0, 2, 4].map(k => Math.max(a.at[k] - b.at[k + 1], b.at[k] - a.at[k + 1]))), tol = a.tol + b.tol
      out.push({ a: a.n, b: b.n, gap, tol, left: gap - tol })
    })
    let far = -1e9
    const [x0, x1, y0, y1, z0, z1] = a.at, N = 10
    for (let u = 0; u <= N; u++) for (let v = 0; v <= N; v++) for (let w = 0; w <= N; w++) {
      if (![u, v, w].some(q => q === 0 || q === N)) continue
      far = Math.max(far, outside(x0 + (x1 - x0) * u / N, y0 + (y1 - y0) * v / N, z0 + (z1 - z0) * w / N))
    }
    const gap = -far - SKIN, tol = a.tol + SKIN_TOL
    out.push({ a: a.n, b: 'skin, inside', gap, tol, left: gap - tol })
    let m = 1e9
    for (let u = 0; u <= 40; u++) for (let v = 0; v <= N; v++) for (let w = 0; w <= 60; w++) {
      m = Math.min(m, motorGap(x0 + (x1 - x0) * u / 40, y0 + (y1 - y0) * v / N, z0 + (z1 - z0) * w / 60))
    }
    if (!/plate$|strip/.test(a.n)) out.push({ a: a.n, b: 'shoulder motor', gap: m, tol: a.tol + .5, left: m - a.tol - .5 })
  })
  return out.sort((p, q) => p.left - q.left)
}
if (import.meta.url === 'file://' + process.argv[1]) {
  console.log(`pack ${which} ${W} wide, ${D} deep, ${H} high; chest E +${EXTRA} deep, +${WIDE} wide, shoulders +${OUT} each, frame ${MOVED ? 'moved with the pack' : 'as drawn'}`)
  for (const g of gaps().filter(g => process.env.ALL || g.left < 2)) console.log(through(g.a, g.b) && g.left < 0 ? 'hole ' : g.left < 0 ? 'NO   ' : g.left < 1 ? 'tight' : 'ok   ', (g.a + ' / ' + g.b).padEnd(58), 'drawn', g.gap.toFixed(1).padStart(5), ' tolerances', g.tol.toFixed(1), ' left', g.left.toFixed(1))
}
