// Draws nod_joint.png: each part of nod_joint.loon cut open, taken from its exported mesh. VCAD=.. SHARP=.. nice -n 15 node nod_joint_picture.mjs
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { createRequire } from 'node:module'
import { springs } from './nod_springs.mjs'
const { VCAD, SHARP } = process.env, here = dirname(fileURLToPath(import.meta.url)), dir = mkdtempSync(join(tmpdir(), 'nodpic-'))
if (!VCAD || !SHARP) throw Error('set VCAD and SHARP')
const src = readFileSync(join(here, 'nod_joint.loon'), 'utf8').split('[root ')[0]
const parts = { 'front-board': '#3a9a62', coil: '#a56b3a', fan: '#cfd8e3', shoulder: '#e4e1da', holder: '#7d8894', lid: '#444', motor: '#5a5d63', 'output-pins': '#c33', lugs: '#c33', seat: '#7d8894', 'bearing-right': '#8fa3b8', 'bearing-left': '#8fa3b8', 'arm-right': '#d9a72e', 'arm-left': '#d9a72e', 'clutch-disc': '#3f74b8', linings: '#ee7a11', 'press-ring': '#8a4aa8', magnet: '#c33', sensor: '#2d7a4b', springs: '#111', pins: '#8a4aa8', bars: '#c33', stops: '#7d8894', rubber: '#111' }
// direction and place of the cut: 90 runs along the axis (left of the head on the right), 0 across it; off = how far beside the axis; n = nod
const views = [['Along the axis, level', 90, 0, 0], ['Across, through the springs, level', 0, 6.5, 0], ['Across, through the springs, head 19.7 down', 0, 6.5, 19.7], ['Across, through the springs, head 18.7 back', 0, 6.5, -18.7]]
const run = (c, a) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e ? rej(Error((err || e.message).slice(-600))) : res(o)))
// each part is exported once, level. What turns with the head is turned while cutting, only the springs change with the nod
const still = ['shoulder', 'holder', 'lid', 'motor', 'lugs', 'seat', 'bearing-right', 'magnet', 'pins', 'springs'], key = (p, n) => p === 'springs' ? p + n : p
const jobs = new Map(); for (const [, , , n] of views) for (const p of Object.keys(parts)) jobs.set(key(p, n), [p, p === 'springs' ? n : 0])
const mesh = {}, todo = [...jobs]
await Promise.all([0, 1, 2, 3].map(async () => { for (let j; (j = todo.pop());) { const [k, [p, n]] = j, f = join(dir, k); writeFileSync(f + '.loon', Object.entries(springs(n)).reduce((s, [k, v]) => s.replace(new RegExp(`^\\[let ${k} [-0-9.]+\\]`, 'm'), `[let ${k} ${v.toFixed(2)}]`), src) + `[root ${p} "steel"]\n`); await run(VCAD, ['export', f + '.loon', f + '.stl']); mesh[k] = readFileSync(f + '.stl') } }))
// cut line pieces of a binary STL in the plane through the z axis, as [across, z]
const cut = (b, deg, off, nod) => { const a = (deg + 1e-4) * Math.PI / 180, c = Math.cos(a), s = Math.sin(a), cn = Math.cos(nod * Math.PI / 180), sn = Math.sin(nod * Math.PI / 180), n = b.readUInt32LE(80), segs = []
  if (b.length !== 84 + 50 * n) throw Error('no binary STL')
  for (let i = 0; i < n; i++) { const v = [0, 1, 2].map(k => { const o = 84 + 50 * i + 12 + 12 * k, x0 = b.readFloatLE(o), y = b.readFloatLE(o + 4), z0 = b.readFloatLE(o + 8), x = x0 * cn + z0 * sn; return [x * c + y * s, z0 * cn - x0 * sn, y * c - x * s - off + 1.3e-3] }), q = []
    for (let k = 0; k < 3; k++) { const p = v[k], r = v[(k + 1) % 3]; if (p[2] > 0 !== r[2] > 0) { const t = p[2] / (p[2] - r[2]); q.push([p[0] + t * (r[0] - p[0]), p[1] + t * (r[1] - p[1])]) } }
    if (q.length === 2) segs.push(q) } return segs }
// filled row by row between the crossings, so the pieces need no joining
const S = 7, step = 1 / S, W = 92, top = 47, H = 78, fill = (segs, colour, X, Y) => { let r = ''
  for (let z = -30 + step / 2; z < top; z += step) { const xs = segs.filter(([p, q]) => p[1] > z !== q[1] > z).map(([p, q]) => p[0] + (z - p[1]) / (q[1] - p[1]) * (q[0] - p[0])).sort((a, b) => a - b)
    if (xs.length % 2) { odd++; continue }
    for (let i = 0; i < xs.length; i += 2) { const l = Math.max(xs[i], -W / 2), e = Math.min(xs[i + 1], W / 2); if (e > l) r += `M${(X + (l + W / 2) * S).toFixed(1)} ${(Y + (top - z - step / 2) * S).toFixed(1)}h${((e - l) * S).toFixed(1)}v1.05h-${((e - l) * S).toFixed(1)}z` } }
  return `<path fill="${colour}" d="${r}"/>` }
let odd = 0, body = ''
views.forEach(([title, deg, off, n], i) => { const X = 20 + (i % 2) * (W * S + 30), Y = 60 + (i >> 1) * (H * S + 60)
  for (const [p, colour] of Object.entries(parts)) body += fill(cut(mesh[key(p, n)], deg, off, still.includes(p) ? 0 : n), colour, X, Y)
  body += `<line x1="${X}" x2="${X + W * S}" y1="${Y + top * S}" y2="${Y + top * S}" stroke="#0a7" stroke-dasharray="6 5"/><text x="${X}" y="${Y - 14}" font-size="24" fill="#111">${title}</text>` })
const names = parts, w = 2 * W * S + 70, y0 = 60 + 2 * (H * S + 60)
Object.entries(names).forEach(([n, c], i) => { const x = 20 + (i % 6) * 220, y = y0 + Math.floor(i / 6) * 34; body += `<rect x="${x}" y="${y - 17}" width="22" height="22" fill="${c}" stroke="#333"/><text x="${x + 30}" y="${y}" font-size="19" fill="#111">${n}</text>` })
const h = y0 + 34 * Math.ceil(Object.keys(names).length / 6), svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" font-family="sans-serif"><rect width="100%" height="100%" fill="#fff"/>${body}</svg>`
await createRequire(import.meta.url)(SHARP)(Buffer.from(svg)).png().toFile(join(here, 'nod_joint.png'))
console.log(`nod_joint.png, ${odd} rows skipped because a mesh wasn't closed there`)
