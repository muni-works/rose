// How far does the mini's head nod in front of chest A? skul's head outline against rose's points for the new front (x in front of the neck axis, torso z). Paper check, no chest drawn.
//   node neck_mini_front.mjs <skul-mini-rings.loon>
import { readFileSync } from 'node:fs'
const rad = Math.PI / 180, AXIS = 285.5, BASE = 33 - 2.5
const src = readFileSync(process.argv[2], 'utf8')
const rings = src.slice(src.indexOf('SKUL_MINI_RINGS')).match(/#\[\s*-?[\d.]+\s+#\[[^\]]*\]\]/g).map(r => { const v = r.match(/-?\d+\.?\d*/g).map(Number); return { z: v[0] - 2.5, p: v.slice(1).reduce((a, n, i) => (i % 2 ? a.at(-1).push(n) : a.push([n - 4]), a), []) } })
const i = rings.findIndex(r => r.z > BASE), [lo, hi] = [rings[i - 1], rings[i]], t = (BASE - lo.z) / (hi.z - lo.z)
const cut = { z: BASE, p: lo.p.map(([x, y], k) => [x + t * (hi.p[k][0] - x), y + t * (hi.p[k][1] - y)]) }
const fine = r => r.p.flatMap(([x, y], k) => { const [u, v] = r.p[(k + 1) % r.p.length]; return [0, .25, .5, .75].map(f => [x + f * (u - x), y + f * (v - y), r.z]) })
const between = (a, b) => [0, .5].map(f => ({ z: a.z + f * (b.z - a.z), p: a.p.map(([x, y], k) => [x + f * (b.p[k][0] - x), y + f * (b.p[k][1] - y)]) }))
const HOLE = 31.5       // hole in the head's base (skul); its underside from there out to the shell counts too
const up = [cut, ...rings.slice(i).filter(r => r.z < 80)]
const head = [...up.slice(1).flatMap((r, k) => between(up[k], r).flatMap(fine)), ...fine(cut).flatMap(([x, y, z]) => { const R = Math.hypot(x, y); return R <= HOLE ? [] : Array.from({ length: 9 }, (_, k) => { const q = (HOLE + (R - HOLE) * k / 8) / R; return [x * q, y * q, z] }) })]
// Head frame has its origin on the tilt axis. Yaw first, then tilt
const move = ([x, y, z], yaw, d) => { const X = x * Math.cos(yaw * rad) - y * Math.sin(yaw * rad), Y = x * Math.sin(yaw * rad) + y * Math.cos(yaw * rad); return [X * Math.cos(d * rad) + z * Math.sin(d * rad), Y, z * Math.cos(d * rad) - X * Math.sin(d * rad)] }
const seg = (x, z, [a, b], [c, e]) => { const L = (c - a) ** 2 + (e - b) ** 2, s = Math.max(0, Math.min(1, ((x - a) * (c - a) + (z - b) * (e - b)) / L)); return Math.hypot(x - a - s * (c - a), z - b - s * (e - b)) }
const line = (x, z, P, off = 0) => { let m = 1e9, at = 0; for (let k = 1; k < P.length; k++) { const d = seg(x, z, P[k - 1], P[k]); if (d < m) m = d, at = k } const h = P.findIndex((p, k) => k && x <= p[0] && P[k - 1][0] <= x && p[0] > P[k - 1][0]); if (h > 0 && z < P[h - 1][1] + (x - P[h - 1][0]) / (P[h][0] - P[h - 1][0]) * (P[h][1] - P[h - 1][1])) return [-m, at]; return [Math.hypot(m, off), at] }
const T = P => P.map(([x, z]) => [x, z - AXIS])
// Round the neck: edge, soft ring, room for the hook. In front, straight across the whole width (wider than the plugs need)
// The edge is 1.5 lower in front, up to 30 deg either side
const LOW = T([[36.4, 292.5], [39.15, 292.5], [41.4, 288], [41.4, 280.5], [43, 280.5], [43, 271.5]])
const OLD = T([[36, 294], [37, 294], [37, 282]])        // what neck_mini_tilt.mjs still assumes: thin edge, r 37
const NECK = T([[36.4, 294], [38.4, 294], [41.4, 288], [41.4, 280.5], [43, 280.5], [43, 271.5]])
const FRONT = { "rose's points for chest A": [[42, 262], [48, 255], [73, 240], [91, 225], [91, 150]], "today's slope carried on": [[42, 262], [48, 255], [59, 210], [59, 150]] }
const YAWS = [-66, -57, -45, -30, -15, 0, 15, 30, 45, 57, 66]
const gap = (P, d, neck) => { let b = [1e9]; for (const y of YAWS) for (const p of head) { const [x, Y, z] = move(p, y, d); if (x > 30) { const [m, k] = line(x, z, P, Math.max(0, Math.abs(Y) - 60)); if (m < b[0]) b = [m, 'front, piece ' + k, y, x, Y, z] } const R = Math.hypot(x, Y), N = (q, o = 0) => line(R, z, q, o), a = Math.abs(Math.atan2(Y, x)) / rad, side = R * Math.sin(Math.max(0, Math.min(90, 30 - a)) * rad), r = neck ? N(neck) : a < 30 ? [N(LOW), N(NECK, side)].sort((u, v) => u[0] - v[0])[0] : N(NECK); if (r[0] < b[0]) b = [r[0], 'neck edge', y, x, Y, z] } return b }
const say = ([m, w, y, x, Y, z]) => `${m.toFixed(1)} mm (${w}; head point x ${x.toFixed(0)}, y ${Y.toFixed(0)}, z ${(z + AXIS).toFixed(0)}, yaw ${y})`
for (const [n, pts] of Object.entries(FRONT)) { const P = T(pts); console.log(n); for (const d of [0, 20, 30, 35, 38]) console.log(`  ${d} deg down: ${say(gap(P, d))}`)
  let d = 60; while (d > 0 && gap(P, d)[0] < 5) d -= .5; console.log(`  5 mm kept up to ${d} deg down`) }
{ const P = T(FRONT["today's slope carried on"]); for (const d of [30, 35, 38]) console.log(`old thin edge, ${d} deg down: ${say(gap(P, d, OLD))}`) }
// Front only, without the neck's edge: how far would the new front alone allow
{ const P = T(FRONT["rose's points for chest A"]), only = d => { let b = 1e9, w; for (const y of YAWS) for (const p of head) { const [x, Y, z] = move(p, y, d); if (x > 30) { const [m] = line(x, z, P, Math.max(0, Math.abs(Y) - 60)); if (m < b) b = m, w = [x, z + AXIS, y] } } return [b, w] }
  for (const d of [38, 45, 50]) { const [b, w] = only(d); console.log(`front alone, ${d} deg down: ${b.toFixed(1)} mm, head point x ${w[0].toFixed(0)}, z ${w[1].toFixed(0)}, yaw ${w[2]}`) } }
// Highest the front may be at each x so that 38 deg keeps 5 mm: lowest head point there, then 5 mm away from it
{ const pts = YAWS.flatMap(y => head.map(p => move(p, y, 38))).filter(p => Math.abs(p[1]) < 60); console.log('highest allowed front at 38 deg down with 5 mm: ' + [43, 48, 55, 60, 65, 73, 80, 91].map(x => { let z = 1e9; for (const p of pts) { const h = Math.abs(p[0] - x); if (h < 5) z = Math.min(z, p[2] - Math.sqrt(25 - h * h)) } return `x ${x}: ${z > 1e8 ? 'free' : (z + AXIS).toFixed(0)}` }).join(', ')) }
// What would bring the 5 mm back at 38 deg: how high the neck's edge may be in front (within 30 deg), and what a lifted or cut-back lower edge of the head does
{ const pts = YAWS.flatMap(y => head.map(p => move(p, y, 38))).filter(p => p[0] > 0 && Math.abs(Math.atan2(p[1], p[0])) / rad < 30).map(p => [Math.hypot(p[0], p[1]), p[2]])
  for (const g of [5, 4, 3]) console.log(`edge may be this high in front, 38 deg down, ${g} mm gap: ` + [36, 37, 38, 39, 40, 41.4, 43].map(r => { let z = 1e9; for (const p of pts) { const h = Math.abs(p[0] - r); if (h < g) z = Math.min(z, p[1] - Math.sqrt(g * g - h * h)) } return `r ${r}: ${z > 1e8 ? 'free' : (z + AXIS).toFixed(1)}` }).join(', '))
  // Bevel on the hole's lower edge: nothing of the base is left below a line rising c mm towards the hole, c wide
  const P = T(FRONT["rose's points for chest A"]), all = head.slice()
  for (const c of [2, 3, 4]) { head.splice(0, 1e9, ...all.map(([x, y, z]) => { const R = Math.hypot(x, y); return z === BASE && R < HOLE + c ? [x, y, z + HOLE + c - R] : [x, y, z] })); let d = 45; while (gap(P, d)[0] < 5) d -= .5; console.log(`hole's lower edge bevelled ${c} x ${c} mm: ${say(gap(P, 38))} at 38 deg, 5 mm kept up to ${d}`) } }
