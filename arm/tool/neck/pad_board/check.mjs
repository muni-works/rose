// Builds pad_board.kicad_pcb from the Loon, compares it with the design point by point, then runs KiCad 10.0.9's DRC.
//   VCAD=.. KICAD_LIBS=<folder with KiCad's .pretty libraries> node check.mjs <output folder>
import { execFileSync } from 'node:child_process'
import { copyFileSync, cpSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
const { VCAD, KICAD_LIBS } = process.env, out = process.argv[2] && resolve(process.argv[2]), here = dirname(fileURLToPath(import.meta.url))
if (!VCAD || !KICAD_LIBS || !out) { console.error('Set VCAD and KICAD_LIBS and give an output folder. Nothing was checked.'); process.exit(2) }
mkdirSync(out, { recursive: true }); cpSync(join(here, 'PadBoard.pretty'), join(out, 'PadBoard.pretty'), { recursive: true })
const pcb = join(out, 'pad_board.kicad_pcb')
const P = [['GND_A1', 18], ['48V_A1', 6.8], ['GND_A2', 18], ['48V_A2', 11.4], ['GND_M1', 18], ['48V_M1', 5.1], ['GND_M2', 18], ['48V_M2', 8.1]]
const S = [['SEAT1', 3.6], ['CHUK_EN', 3.6], ['SEAT2', 4], ['ESTOP', 6.8], ['CANH', 6.8], ['CANL', 6.8], ['T1_P', 6.8], ['T1_N', 6.8]]
const F = [...P.map(([net, l], i) => ({ net, l, w: 3.5, x: 11 + 8 * i })), ...S.map(([net, l], j) => ({ net, l, w: 2.5, x: 75.5 + 5 * j }))]
// a small --current keeps vcad from adding copper fills of its own: they would cover laminate the pins slide over
execFileSync(VCAD, ['route', join(here, 'pad_board.loon'), pcb, '--no-cache', ...P.flatMap(([n]) => ['--current', `${n}=0.1`])], { env: { ...process.env, VCAD_KICAD_FOOTPRINTS: `${here}:${KICAD_LIBS}` }, stdio: 'pipe' })
const parse = s => { const st = [[]]; for (const t of s.match(/"(?:[^"\\]|\\.)*"|[()]|[^\s()]+/g)) { if (t === '(') st.push([]); else if (t === ')') { const l = st.pop(); st[st.length - 1].push(l) } else st[st.length - 1].push(t.replace(/^"|"$/g, '')) } return st[0][0] }
const src = readFileSync(pcb, 'utf8'), tree = parse(src), all = (n, k) => n.filter(e => Array.isArray(e) && e[0] === k), one = (n, k) => all(n, k)[0], num = a => a.slice(1).map(Number)
const bad = [], near = (a, b) => Math.abs(a - b) < 1e-3, ok = (c, m) => c || bad.push(m)
const nets = Object.fromEntries(all(tree, 'net').map(n => [n[1], n[2]])), netOf = e => { const n = one(e, 'net'); return n && (n[2] ?? nets[n[1]] ?? n[1]) }
const pads = all(tree, 'footprint').flatMap(f => { const [fx, fy, fr = 0] = num(one(f, 'at')), c = Math.cos(fr * Math.PI / 180), s = Math.sin(fr * Math.PI / 180); return all(f, 'pad').map(p => { const [x, y] = num(one(p, 'at')); return { ref: all(f, 'property').find(q => q[1] === 'Reference')?.[2], pin: p[1], type: p[2], x: fx + x * c + y * s, y: fy - x * s + y * c, size: num(one(p, 'size')), layers: one(p, 'layers').slice(1), net: netOf(p) } }) })
const segs = all(tree, 'segment').map(s => ({ a: num(one(s, 'start')), b: num(one(s, 'end')), w: Number(one(s, 'width')[1]), layer: one(s, 'layer')[1], net: netOf(s) }))
const dist = (s, x, y) => { const [ax, ay] = s.a, dx = s.b[0] - ax, dy = s.b[1] - ay, t = Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1))); return Math.hypot(x - ax - t * dx, y - ay - t * dy) - s.w / 2 }
F.forEach((f, i) => {
  const p = pads.find(q => q.ref === `F${i + 1}`); if (!p) return bad.push(`F${i + 1} missing`)
  ok(p.net === f.net && near(p.x, f.x) && near(p.y, 0.5 + f.l / 2) && near(p.size[0], f.w) && near(p.size[1], f.l), `F${i + 1} wrong: ${JSON.stringify(p)}`)
  ok(p.layers.length === 1 && p.layers[0] === 'F.Cu', `F${i + 1} layers ${p.layers}`)
  // the slide: nothing but the finger itself may be copper in the open mask (to y 19.5; 18.3 for the long GND fingers)
  for (let y = 0; y <= (f.l === 18 ? 18.3 : 19.4); y += 0.1) for (const dx of [-f.w / 2 - .1, -f.w / 4, 0, f.w / 4, f.w / 2 + .1]) for (const s of segs) if (s.layer === 'F.Cu' && dist(s, f.x + dx, y) < 0) {
    if (s.net !== f.net) bad.push(`${s.net} copper in ${f.net}'s slide at y ${y.toFixed(1)}`)
    else if (y > 0.5 + f.l + .01) bad.push(`${f.net} copper past its finger at y ${y.toFixed(1)}`) }
  const at = segs.filter(s => s.net === f.net && near(s.a[0], f.x) && near(s.a[1], 2.5)); ok(at.length === (f.net.startsWith('GND') ? 1 : 2), `${f.net}: ${at.length} traces leave the resting point`)
})
const want = { J1: P.map(p => p[0]), J2: S.flatMap(s => [s[0], s[0]]) }
for (const [ref, list] of Object.entries(want)) list.forEach((n, i) => { const p = pads.find(q => q.ref === ref && q.pin === String(i + 1)); ok(p && p.net === n && segs.some(s => s.net === n && dist(s, p.x, p.y) < 0), `${ref}.${i + 1} should be ${n} with a trace on it`) })
P.forEach(([n], i) => { const p = pads.find(q => q.ref === `W${i + 1}`); ok(p && p.net === n && near(p.x, 11 + 8 * i) && near(p.y, 27), `W${i + 1}`) })
// every hand-laid trace is there, whole, and nothing was added
const laid = [], lay = (net, w, ...p) => p.slice(1).forEach((b, i) => laid.push({ net, w, a: p[i], b }))
P.forEach(([net], i) => { const x = 11 + 8 * i, j = 28 + 2.54 * i
  lay(net, .3, [x, 2.5], [x - 2.2, 2.5], [x - 2.2, 31], [j, 41], [j, 43])
  net.startsWith('GND') ? lay(net, 3, [x, 17], [x, 27]) : lay(net, 2.8, [x, 2.5], [x + 3.4, 2.5], [x + 3.4, 20.5], [x, 24], [x, 27]) })
S.forEach(([net], j) => { const x = 75.5 + 5 * j, s = 73.4 + 5.08 * j
  lay(net, .3, [x, 2.5], [x - 1.7, 2.5], [x - 1.7, 22], [s, 26], [s, 30]); lay(net, .5, [x, 2.5], [x + 1.8, 2.5], [x + 1.8, 22], [s + 2.54, 26], [s + 2.54, 30]) })
const pt = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]) < 2e-3, same = (l, s) => l.net === s.net && near(l.w, s.w) && ((pt(l.a, s.a) && pt(l.b, s.b)) || (pt(l.a, s.b) && pt(l.b, s.a)))
const show = s => `${s.net} ${s.w} mm (${s.a}) to (${s.b})`
laid.filter(l => !segs.some(s => same(l, s))).forEach(l => bad.push('missing or changed: ' + show(l))); // vcad may add a short stub inside a pad of the same net; that changes no copper
const inPad = s => pads.some(p => p.net === s.net && [s.a, s.b].every(q => Math.hypot(q[0] - p.x, q[1] - p.y) + s.w / 2 <= Math.min(...p.size) / 2 + 1e-6))
segs.filter(s => !laid.some(l => same(l, s))).forEach(s => inPad(s) ? console.log('added by vcad inside a pad, harmless: ' + show(s)) : bad.push('not in the source: ' + show(s)))
// 48 V and GND traces side by side keep 0.8 mm, so a scratched mask can't decide the 100 V test
for (const s of segs) if (s.net.startsWith('48V')) for (const o of segs) if (o.net.startsWith('GND')) for (let k = 0; k <= 40; k++) { const x = s.a[0] + (s.b[0] - s.a[0]) * k / 40, y = s.a[1] + (s.b[1] - s.a[1]) * k / 40; if (dist(o, x, y) - s.w / 2 < 0.8) { bad.push(`${s.net} to ${o.net}: ${(dist(o, x, y) - s.w / 2).toFixed(2)} mm`); break } }
ok(all(tree, 'zone').length === 0, 'copper fills present'); ok(all(tree, 'via').length === 0, 'vias present'); ok(segs.every(s => s.layer === 'F.Cu'), 'traces on the back')
ok(pads.length === 16 + 8 + 24 + 4, `${pads.length} pads`)
console.log(bad.length ? `DESIGN CHECK FAILED\n${[...new Set(bad)].slice(0, 20).join('\n')}` : `design check: 16 fingers, 24 header pins, 8 wire holes, ${laid.length} hand-laid traces all there and unchanged, every slide clear`)
writeFileSync(join(out, 'fp-lib-table'), '(fp_lib_table (version 7) (lib (name "PadBoard")(type "KiCad")(uri "${KIPRJMOD}/PadBoard.pretty")(options "")(descr "")))')
// The rules come from here, not from the project file: 0.25 mm between nets, 0.8 round 48 V except at the header's pins, tracks 0.3 or wider, 0.5 to the edge
writeFileSync(join(out, 'pad_board.kicad_dru'), `(version 1)
(rule all (constraint clearance (min 0.25mm)))
(rule track (constraint track_width (min 0.3mm)))
(rule edge (constraint edge_clearance (min 0.5mm)))
(rule v48 (condition "A.NetName == '48V_*' && A.Type == 'Track' && B.Type == 'Track'") (constraint clearance (min 0.8mm)))
`)
execFileSync('docker', ['run', '--rm', '-v', `${out}:/w`, 'kicad/kicad:10.0.9', 'kicad-cli', 'pcb', 'drc', '--refill-zones', '--severity-all', '--format', 'json', '-o', '/w/drc.json', '/w/pad_board.kicad_pcb'], { stdio: 'pipe' })
const d = JSON.parse(readFileSync(join(out, 'drc.json'), 'utf8')), n = {}
for (const v of [...d.violations, ...d.unconnected_items.map(v => ({ ...v, type: 'unconnected' }))]) n[`${v.severity} ${v.type}`] = (n[`${v.severity} ${v.type}`] ?? 0) + 1
console.log(`KiCad ${d.kicad_version} DRC:`, JSON.stringify(n), ' file sha256', createHash('sha256').update(src).digest('hex').slice(0, 16))
process.exit(bad.length || Object.keys(n).some(k => k.startsWith('error') || k.includes('unconnected')) ? 1 : 0)
