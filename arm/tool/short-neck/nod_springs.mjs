// Balance springs of nod_joint.loon: four pull springs, hooked straight from a bar on the head to a pin on the neck. By hand, no friction.
//   node nod_springs.mjs     prints torque of each spring over the nod, what is left over, and with one broken
import { fileURLToPath } from 'node:url'
const rad = Math.PI / 180, R = 32, UP = 20.5, G = 79e3, KG = 0.916, CLUTCH = 0.5
// pin x and z, wire, mean diameter, turns. Two of each
const kinds = { F: { x: 29.2, z: -20.3, d: 0.4, D: 3.7, n: 29.5 }, R: { x: -29.5, z: -20, d: 0.34, D: 3.7, n: 35.5 } }
const place = (k, nod) => { const { x, z } = kinds[k], a = (k === 'F' ? UP - nod : 180 - UP - nod) * rad, dx = R * Math.cos(a) - x, dz = R * Math.sin(a) - z, l = Math.hypot(dx, dz); return { tilt: Math.atan2(dx, dz) / rad, l, lever: Math.abs(x * dz - z * dx) / l } }
// the head's pull at the axis, forward is plus. Balance point 44 above the axis, 8 behind (skul), expected weight of what nods
const head = (nod, kg = KG, up = 44, back = 8) => kg * 9.81 * (up * Math.sin(nod * rad) - back * Math.cos(nod * rad)) / 1000
// the drawing's parameters at this nod
export const springs = nod => Object.assign({}, ...['F', 'R'].map(k => { const p = place(k, nod); return { [k + 'T']: p.tilt, [k + 'L']: p.l } }))
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const one = (k, nod) => { const { d, D, n } = kinds[k], p = place(k, nod), free = (n + 1) * d + 1.7 * D, rate = G * d ** 4 / (8 * D ** 3 * n), force = rate * (p.l - free), c = D / d
    return { ...p, stretch: p.l - free, force, nm: force * p.lever / 1000, mpa: ((4 * c - 1) / (4 * c - 4) + 0.615 / c) * 8 * force * D / (Math.PI * d ** 3) } }
  let left = 0, most = { F: 0, R: 0 }
  console.log('nod  front: stretch N Nm MPa | rear: stretch N Nm MPa | left over, front one broken, rear one broken (Nm)')
  for (const nod of [-20.5, -19, -10, 0, 5, 10, 15, 20, 21.5]) {
    const f = one('F', nod), r = one('R', nod), rest = 2 * f.nm - 2 * r.nm + head(nod), t = s => `${s.stretch.toFixed(1)} ${s.force.toFixed(1)} ${s.nm.toFixed(3)} ${s.mpa.toFixed(0)}`
    left = Math.max(left, Math.abs(rest)); most.F = Math.max(most.F, f.nm); most.R = Math.max(most.R, r.nm)
    console.log(`${String(nod).padStart(5)}  ${t(f)} | ${t(r)} | ${rest.toFixed(3)} ${(rest - f.nm).toFixed(3)} ${(rest + r.nm).toFixed(3)}`)
  }
  // tolerances: rate +-10 %, free length 0.5, pin and bar 0.2 each
  const least = k => Math.min(...[-20.5, 21.5].map(nod => one(k, nod).stretch))
  console.log(`least stretch: front ${least('F').toFixed(2)}, rear ${least('R').toFixed(2)}, all tolerances together take 0.9`)
  const worst = (scale, ...h) => { let m = 0; for (let nod = -20.5; nod <= 21.5; nod += 0.5) m = Math.max(m, Math.abs(scale * 2 * (one('F', nod).nm - one('R', nod).nm) + head(nod, ...h))); return m.toFixed(3) }
  console.log(`most left over, limit 0.04 Nm (audit): springs 10 % stronger ${worst(1.1)}, weaker ${worst(0.9)}, balance point 2 mm higher ${worst(1, KG, 46)}, further back ${worst(1, KG, 44, 10)}, weaker and further back ${worst(0.9, KG, 44, 10)}`)
  console.log('  by weight of what nods: ' + [0.8, 0.85, 0.9, 0.95, 1, 1.05, 1.1, 1.16, 1.25].map(kg => `${kg} kg ${worst(1, kg)}`).join(', '))
  // smallest distance from a spring's outside to what's beside it, over the whole nod. Sizes from nod_joint.loon
  const near = (p, a, b) => { const v = [b[0] - a[0], b[1] - a[1]], t = Math.max(0, Math.min(1, ((p[0] - a[0]) * v[0] + (p[1] - a[1]) * v[1]) / (v[0] ** 2 + v[1] ** 2))); return Math.hypot(a[0] + t * v[0] - p[0], a[1] + t * v[1] - p[1]) }
  const turn = ([x, z], nod) => { const c = Math.cos(nod * rad), s = Math.sin(nod * rad); return [x * c + z * s, z * c - x * s] }
  for (const [k, name, s] of [['F', 'front', 1], ['R', 'rear', -1]]) {
    const { x, z, d, D } = kinds[k], g = {}, put = (n, v) => { g[n] = Math.min(g[n] ?? 99, v - (D + d) / 2) }
    for (let nod = -20.5; nod <= 21.5; nod += 0.5) {
      const p = place(k, nod), u = [Math.sin(p.tilt * rad), Math.cos(p.tilt * rad)], a = [x + u[0] * D * 0.85, z + u[1] * D * 0.85], b = [x + u[0] * (p.l - D * 0.85), z + u[1] * (p.l - D * 0.85)]
      put('motor, through the holder\'s window', near([0, 0], a, b) - 23.1); g['window\'s edge'] = Math.min(g['window\'s edge'] ?? 99, Math.hypot(near([0, 0], a, b) - 24.2, 2.7) - (D + d) / 2); put('holder leg', near([s * 23.8, -12], a, b))
      put('shoulder wall', 38.3 - Math.hypot(...a)); put('shoulder edge', near([s * 38.3, -2], a, b))
      // hooks: a loop as wide as the spring round the pin (r 0.8) and round the bar (r 1.25 in front, 1.0 behind)
      const h = D / 2 - d / 2, low = [x + u[0] * (h - 0.8), z + u[1] * (h - 0.8)], t = p.l - (h - (s > 0 ? 1.25 : 1)), high = [x + u[0] * t, z + u[1] * t], far = q => Math.min(Math.hypot(q[0] - low[0], q[1] - low[1]), Math.hypot(q[0] - high[0], q[1] - high[1]))
      put('hook to shoulder wall', 38.3 - Math.hypot(...low)); put('hook to holder', Math.min(far([s * 23.8, -12]), far([s * 23.8, -20]), Math.hypot(...low) - 24.2, Math.hypot(...high) - 24.2)); put('hook to shoulder edge', far([s * 38.3, -2]))
      if (s < 0) for (let c = -32; c <= -21; c++) put('hook to coil', far(turn([c, 14], nod))); else put('hook to second board', far(turn([35, 14], nod)))
      if (s < 0) for (let c = -32; c <= -21; c++) put('coil', near(turn([c, 14], nod), a, b)); else put('second board', near(turn([35, 14], nod), a, b))
    }
    g['lugs, web'] = Math.min(10 - 6.5, 6.5 - 3) - (D + d) / 2
    console.log(`${name} spring, smallest distance (nominal mm, tolerances take up to 0.55): ${Object.entries(g).map(([n, v]) => `${n} ${v.toFixed(2)}`).join(', ')}`)
  }
  console.log(`at the axis: clutch at most ${CLUTCH} + allowance 0.1 = 0.60, with a front one broken ${(CLUTCH + 0.1 + most.F).toFixed(2)}, a rear one ${(CLUTCH + 0.1 + most.R).toFixed(2)}`)
}
