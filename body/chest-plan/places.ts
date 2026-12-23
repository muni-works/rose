// Narrow mini chest: where do blowers, battery wires and nerv's plugs go? Boxes, mm, nominal. DO NOT MAKE.
// node places.ts   Search in 3 mm steps: every box position that keeps its distance to everything, best one per zone.
// node places.ts pairs   every part against every other
// x forward, y left, z up. Neck plate 15 mm lower than +110 (top z 330.5), pack's front at x 37, hart's shield up to z 229.5.
const D = Math.PI / 180, S = Math.sin(10 * D), C = Math.cos(10 * D)
type P = number[]
const lin = (q: P[], z: number) => { if (z <= q[0][0]) return q[0][1]; for (let i = 1; i < q.length; i++) if (z <= q[i][0]) return q[i - 1][1] + ((q[i][1] - q[i - 1][1]) * (z - q[i - 1][0])) / (q[i][0] - q[i - 1][0]); return q.at(-1)![1] }
const half = (z: number) => lin([[78, 75], [92, 80], [121, 85], [160, 88], [195, 90], [225, 91], [262, 93], [340, 92]], z)
const deep = (z: number, x: number) => lin(x > 0 ? [[78, 67.5], [92, 71.5], [115, 74.5], [150, 76], [205, 77], [270, 77], [305, 75.5], [345, 71]] : [[78, 70], [92, 73.5], [125, 74.5], [270, 74.5], [305, 73], [345, 69]], z)
// depth inside the skin's outer face (chest tub and rounded top only, the shoulder caps would only add room)
const skin = (x: number, y: number, z: number) => { const Y = Math.abs(y), w = half(z), a = deep(z, x), side = (1 - ((Math.abs(x) / a) ** 4.6 + (Y / w) ** 4.6) ** (1 / 4.6)) * Math.min(a, w), top = 350 - (23 * Math.max(0, Y - 34)) / 49 - Math.max(0, Math.abs(x) - 48) ** 2 / 40 - z; return Math.min(side, top - Math.max(0, 14 - side) * 0.3) }
const BOX: Record<string, P> = {
  // pack 2 mm further back than drawn before, for 4 mm to the front plate. 23 December: no brake board, no big capacitors, a small brake channel on nerv, no panel and no trays (Cam). The pack stays (Cam)
  pack: [-60.5, 37, -53.5, 41.5, 90, 212], shield: [-60.5, 37, -53.5, 41.5, 212, 229.5], 'pack plug': [-62.5, -13.5, 41.5, 60.5, 96, 186],
  // first blower: inlet through a 36 mm opening in the left rail at x 20, z 173. Second: outside the right rail, inlet to the skin, 5 mm of air. 2 mm for its wires in each box
  'blower left, high': [-6.5, 46, 47.5, 62.5, 148, 202.5], 'way out of the left blower': [46, 66, 48.6, 61.4, 185, 202], 'blower right': [-24, 28.5, -77, -62, 148, 200.5], 'brake resistor, 50 x 30 x 16': [-45, -29, -25, 25, 240.5, 270.5],
  'battery wires over the front bar': [34, 66, -37, -23, 242, 249], 'battery wires over the shield': [27, 41, -37, 54.5, 233, 240], 'battery wires beside the shield': [27, 41, 47.5, 54.5, 206, 240], 'battery wires over the blower': [-19, 41, 47.5, 54.5, 206, 220], 'battery wires into the plug': [-15.5, -8.5, 47.5, 61.5, 186, 220],
  'front plate': [41, 43, -58, 43, 84, 230], 'front plate to the left rail': [41, 43, 43, 63.2, 90, 146], nerv: [46, 64.6, -47, 43, 95, 230], 'nerv right plugs': [47.7, 64.6, -64, -47, 95, 176], 'nerv left plugs': [53.6, 64.6, 43, 63, 115, 167], 'nerv resistor plug': [53.6, 64.6, 43, 67, 205.5, 220], 'nerv J1 and mark plug': [53.6, 64.6, -45, 0, 230, 241.5],
  // bars and steel straps are new, see "Side frame" in NARROW.md. Ribs on the rails aren't in the boxes
  'bar back': [-55, -45, -54, 54, 232.5, 240.5], 'bar front': [43, 52, -59, 54, 232.5, 240.5], 'front left strap': [43, 52.5, 66.4, 72.4, 176, 206], 'back left strap': [-55, -43, 66.4, 72.4, 176, 206], 'back right strap': [-55, -43, -66.7, -60.7, 176, 206],
  // 23 December, air round the pack (audit, hart): front plate 1 mm forward with nerv, right rail, left rail, blowers and resistor cover 1 mm out.
  // left rail 8 mm further out than drawn before, past plug and blowers, right one 2.5. Tabs go up beside the posts and are screwed flat to them
  'left rail': [-46, 42.5, 63.2, 66.4, 84, 206], 'right rail': [-46, 42.5, -60.7, -57.5, 84, 206],
  'front left tab': [43, 52.5, 60, 65.4, 206, 232], 'front left tab, upper': [43, 55, 60, 65.4, 232, 257], 'back left tab': [-55, -43, 60, 65.4, 206, 257], 'back right tab': [-55, -43, -65.4, -60, 206, 257], 'front right tab': [43, 55, -70.4, -65, 176, 216],
  // back right post: from z 222 to 232.5 only 3.5 thick, its inside 3 mm from the shield
  'front left post': [43, 52.5, 54, 60, 206, 232], 'front left post, upper': [43, 55, 54, 60, 232, 320.5], 'front right post': [43, 55, -65, -59, 176, 320.5], 'back left post': [-55, -43, 54, 60, 206, 320.5], 'back right post, lower end': [-55, -43, -60, -56.5, 222, 232.5], 'back right post': [-55, -43, -60, -54, 232.5, 320.5],
  'foot front left': [37, 55, 42, 54, 312.5, 320.5], 'foot front right': [37, 55, -59, -42, 312.5, 320.5], 'foot back left': [-55, -37, 42, 54, 312.5, 320.5], 'foot back right': [-55, -37, -54, -42, 312.5, 320.5],
  'neck plate': [-58, 58, -57, 57, 320.5, 330.5], 'latch (gryp), above the plate': [-41, -17, -41, -17, 330.5, 345], 'neck cable, straight down': [-10, 10, -10, 10, 240.5, 290],
  'way from the hatch to the jammed bolt (gryp)': [-75, 0, -7.5, 7.5, 277, 290],
}
const pts: P[] = []
for (const [r, a, b] of [[39.25, 0, 28], [32.5, 28, 41.5]]) for (let o = a; o <= b; o += 3) for (let k = 0; k < 360; k += 6) for (const q of [1, 0.7, 0.35]) { const u = q * r * Math.cos(k * D), v = q * r * Math.sin(k * D), y = 78.5 - o * C - v * S, z = 271 + o * S - v * C; pts.push([u, y, z], [u, -y, z]) }
// gryp's leaning parts, every direction, up to 15.3 degrees: tube with motor, flange, bolt coil
for (let dir = 0; dir < 360; dir += 15) for (const a of [0, 8, 15.3]) for (const [r, z0, z1] of [[25.5, -52, -12], [32.4, -43.4, -39.4], [10, -64, -52]]) for (let k = 0; k < 360; k += 12) for (let z = z0; z <= z1 + 0.1; z += 4) {
  const c = Math.cos(a * D), s = Math.sin(a * D), h = r * Math.cos(k * D) - 35.7, t = r * Math.sin(k * D), Z = z + 12, hh = h * c + Z * s + 35.7, zz = -h * s + Z * c - 12, e = [Math.cos(dir * D), Math.sin(dir * D)]
  pts.push([hh * e[0] - t * e[1], hh * e[1] + t * e[0], zz + 345.5])
}
// gryp: 44 mm all round the neck's middle stay free down to 64 mm below the plate's top, tolerance and air included
const neckZone = (b: P) => b[5] > 281.5 && Math.hypot(Math.max(b[0], -b[1], 0), Math.max(b[2], -b[3], 0)) < 44
const boxGap = (a: P, b: P) => Math.hypot(...[0, 2, 4].map((k) => Math.max(a[k] - b[k + 1], b[k] - a[k + 1], 0)))
const ptGap = (a: P, p: P) => Math.hypot(...[0, 1, 2].map((i) => Math.max(a[2 * i] - p[i], p[i] - a[2 * i + 1], 0)))
const room = (b: P, others: Record<string, P>, min: number): [number, string] => {
  let m: [number, string] = [99, '']
  if (neckZone(b)) return [-1, 'neck']
  for (const x of [b[0], (b[0] + b[1]) / 2, b[1]]) for (const y of [b[2], (b[2] + b[3]) / 2, b[3]]) for (const z of [b[4], b[5]]) { const g = skin(x, y, z) - 3; if (g < m[0]) m = [g, 'skin, inside'] }
  if (m[0] < min) return m
  for (const [n, q] of Object.entries(others)) { const g = boxGap(b, q); if (g < m[0]) m = [g, n]; if (g < min) return m }
  for (const p of pts) { const g = ptGap(b, p); if (g < m[0]) m = [g, 'shoulder motor or neck']; if (g < min) return m }
  return m
}
const perms = ([a, b, c]: P) => [[a, b, c], [a, c, b], [b, a, c], [b, c, a], [c, a, b], [c, b, a]]
type Hit = { b: P; g: number; why: string }
const search = (size: P, others: Record<string, P>, min: number, ok: (b: P) => boolean = () => true) => {
  const zones: Record<string, Hit> = {}; let n = 0
  for (const [a, b, c] of perms(size)) for (let x = -72; x + a <= 75; x += 3) for (let y = -90; y + b <= 90; y += 3) for (let z = 84; z + c <= 340; z += 3) {
    const q = [x, x + a, y, y + b, z, z + c]; if (!ok(q)) continue
    const [g, why] = room(q, others, min); if (g < min) continue
    n++; const zone = `${x + a / 2 > 15 ? 'front' : x + a / 2 < -15 ? 'back' : 'middle'} ${y + b / 2 > 15 ? 'left' : y + b / 2 < -15 ? 'right' : 'centre'} ${z + c / 2 > 235 ? 'top' : 'low'}`
    if (!zones[zone] || g > zones[zone].g) zones[zone] = { b: q, g, why }
  }
  return { n, zones }
}
const show = (t: string, r: ReturnType<typeof search>) => { console.log(`\n${t}: ${r.n} positions`); for (const [z, h] of Object.entries(r.zones).sort((a, b) => b[1].g - a[1].g).slice(0, 6)) console.log(`  ${z.padEnd(18)} x ${h.b[0]} to ${h.b[1]}, y ${h.b[2]} to ${h.b[3]}, z ${h.b[4]} to ${h.b[5]}: least ${h.g.toFixed(1)} mm (${h.why})`) }
// One part per run, so they can run side by side. Chosen places so far are in CHOSEN; a part is searched against the ones chosen before it.
const CHOSEN: Record<string, P> = {}
const part = process.argv[2] ?? 'blower', without = process.argv[3]?.split(',') ?? []
const all = { ...BOX, ...CHOSEN }; for (const n of [part, ...without]) delete all[n]
const PARTS: Record<string, [P, number, (b: P) => boolean]> = {
  // a second blower with 2 mm for wires and 5 mm of air at its inlet
  blower: [[52.5, 54.5, 20], 1.5, () => true], 'blower, upper back': [[52.5, 54.5, 20], 1.5, (b) => b[4] > 228],
}
if (part === 'pairs') { // every part against every other: overlaps and gaps under 3 mm, under 11 at the pack. Frame parts that are screwed together are left out
  const frame = (n: string) => /rail|tab|post|foot|neck plate|front plate|bar |strap/.test(n), K = { ...BOX } as Record<string, P>, N = Object.keys(K)
  N.forEach((a, i) => { for (const b of N.slice(i + 1)) { if (frame(a) && frame(b)) continue; const g = boxGap(K[a], K[b]), o = Math.min(...[0, 2, 4].map((k) => Math.min(K[a][k + 1], K[b][k + 1]) - Math.max(K[a][k], K[b][k]))); if (g < (/pack$|shield$/.test(a) ? 11 : 3)) console.log(`${a} / ${b}: ${o > 0 ? 'OVERLAP ' + o.toFixed(1) : g.toFixed(1)}`) }
    if (/tab|rail|post|foot|bar |strap|blower|resistor|cable|wires|pack/.test(a)) { const k = K[a]; let s = 99; for (const x of [k[0], k[1]]) for (const y of [k[2], k[3]]) for (const z of [k[4], k[5]]) s = Math.min(s, skin(x, y, z) - 3); console.log(`${a}: to the skin's inside ${s.toFixed(1)}, to shoulder motor or neck ${Math.min(...pts.map((p) => ptGap(k, p))).toFixed(1)}`) } })
  process.exit()
}
const [size, min, ok] = PARTS[part]
show(part + (without.length ? ', without ' + without : ''), search(size, all, min, ok))
