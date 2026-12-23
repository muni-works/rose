// Draws flat_lock.png: each part of flat_lock.loon cut open, taken from its exported mesh. VCAD=.. SHARP=.. nice -n 15 node flat_lock_picture.mjs
import { execFile } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { createRequire } from 'node:module'
const { VCAD, SHARP } = process.env, here = dirname(fileURLToPath(import.meta.url)), dir = mkdtempSync(join(tmpdir(), 'flatpic-'))
if (!VCAD || !SHARP) throw Error('set VCAD and SHARP')
const src = readFileSync(join(here, 'flat_lock.loon'), 'utf8').split('[root ')[0]
const inner = { cables: '#9fd8b4', neck: '#c9ced6', driver: '#c33', linings: '#ee7a11', 'press-ring': '#8a4aa8', hub: '#3f74b8', motor: '#5a5d63', plug: '#3a9a62', bearing: '#8fa3b8', 'slide-ring': '#8a4aa8', 'head-board': '#3a9a62', 'switch-a': '#222', 'switch-b': '#222', 'torso-half': '#d9a72e', 'torso-board': '#2d7a4b', springs: '#111', latch: '#ee7a11' }
const robot = { plate: '#9a9ea6', 'lip-ring': '#7d8894', screws: '#444', skin: '#e4e1da', crush: '#c33', bolt: '#c33', coil: '#855' }, desk = { 'desk-disc': '#e4e1da', bolt: '#c33', coil: '#855' }
// direction of the cut seen from the side: 0 left to right, 90 back to front, through the latch
const views = [['On the robot, side to side', robot, 0, 0], ['On the desk, side to side', desk, 1, 0], ['On the robot, back with latch (left) to front', robot, 0, 90], ['On the desk, back with latch (left) to front', desk, 1, 90]]
const run = (c, a) => new Promise((res, rej) => execFile(c, a, { maxBuffer: 1e8 }, (e, o, err) => e ? rej(Error((err || e.message).slice(-600))) : res(o)))
const jobs = new Map(); for (const [, out, d] of views) for (const p of [...Object.keys(out), ...Object.keys(inner)]) jobs.set(p + d, [p, d])
const mesh = {}, todo = [...jobs]
await Promise.all([0, 1, 2, 3].map(async () => { for (let j; (j = todo.pop());) { const [key, [p, d]] = j, f = join(dir, key); writeFileSync(f + '.loon', src.replace(/^\[let DESK 0.0\]/m, `[let DESK ${d}.0]`) + `[root ${p} "steel"]\n`); await run(VCAD, ['export', f + '.loon', f + '.stl']); mesh[key] = readFileSync(f + '.stl') } }))
// cut line pieces of a binary STL in the plane through the z axis, as [across, z]
const cut = (b, deg) => { const a = (deg + 1e-4) * Math.PI / 180, c = Math.cos(a), s = Math.sin(a), n = b.readUInt32LE(80), segs = []
  if (b.length !== 84 + 50 * n) throw Error('no binary STL')
  for (let i = 0; i < n; i++) { const v = [0, 1, 2].map(k => { const o = 84 + 50 * i + 12 + 12 * k, x = b.readFloatLE(o), y = b.readFloatLE(o + 4); return [x * c + y * s, b.readFloatLE(o + 8), y * c - x * s + 1e-5] }), q = []
    for (let k = 0; k < 3; k++) { const p = v[k], r = v[(k + 1) % 3]; if (p[2] > 0 !== r[2] > 0) { const t = p[2] / (p[2] - r[2]); q.push([p[0] + t * (r[0] - p[0]), p[1] + t * (r[1] - p[1])]) } }
    if (q.length === 2) segs.push(q) } return segs }
// filled row by row between the crossings, so the pieces need no joining
const S = 7, step = 1 / S, W = 128, top = 50, H = 98, fill = (segs, colour, X, Y) => { let r = ''
  for (let z = -46 + step / 2; z < top; z += step) { const xs = segs.filter(([p, q]) => p[1] > z !== q[1] > z).map(([p, q]) => p[0] + (z - p[1]) / (q[1] - p[1]) * (q[0] - p[0])).sort((a, b) => a - b)
    if (xs.length % 2) { odd++; continue }
    for (let i = 0; i < xs.length; i += 2) { const l = Math.max(xs[i], -W / 2), e = Math.min(xs[i + 1], W / 2); if (e > l) r += `M${(X + (l + W / 2) * S).toFixed(1)} ${(Y + (top - z - step / 2) * S).toFixed(1)}h${((e - l) * S).toFixed(1)}v1.05h-${((e - l) * S).toFixed(1)}z` } }
  return `<path fill="${colour}" d="${r}"/>` }
let odd = 0, body = ''
views.forEach(([title, out, d, deg], i) => { const X = 20 + (i % 2) * (W * S + 30), Y = 60 + (i >> 1) * (H * S + 60)
  for (const [p, colour] of Object.entries({ ...out, ...inner })) body += fill(cut(mesh[p + d], deg), colour, X, Y)
  body += `<line x1="${X}" x2="${X + W * S}" y1="${Y + top * S}" y2="${Y + top * S}" stroke="#0a7" stroke-dasharray="6 5"/><text x="${X}" y="${Y - 14}" font-size="24" fill="#111">${title}</text>` })
const names = { ...inner, ...robot, 'desk-disc': desk['desk-disc'] }, w = 2 * W * S + 70, y0 = 60 + 2 * (H * S + 60)
Object.entries(names).forEach(([n, c], i) => { const x = 20 + (i % 7) * 258, y = y0 + Math.floor(i / 7) * 34; body += `<rect x="${x}" y="${y - 17}" width="22" height="22" fill="${c}" stroke="#333"/><text x="${x + 30}" y="${y}" font-size="19" fill="#111">${n}</text>` })
const h = y0 + 34 * Math.ceil(Object.keys(names).length / 7), svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" font-family="sans-serif"><rect width="100%" height="100%" fill="#fff"/>${body}</svg>`
await createRequire(import.meta.url)(SHARP)(Buffer.from(svg)).png().toFile(join(here, 'flat_lock.png'))
console.log(`flat_lock.png, ${odd} rows skipped because a mesh wasn't closed there`)
