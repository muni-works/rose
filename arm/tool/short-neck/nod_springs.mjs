// Balance springs of nod_joint.loon: four pull springs, hooked straight from a bar on the head to a pin on the neck. By hand, no friction.
//   node nod_springs.mjs     prints torque of each spring over the nod, what is left over, and with one broken
import { fileURLToPath } from 'node:url'
const rad = Math.PI / 180, R = 32, UP = 20.5, G = 79e3, NEED = 0.55, REST = 10, CLUTCH = 0.5
// pin x and z, wire, mean diameter, turns. Two of each
const kinds = { F: { x: 30.5, z: -18.5, d: 0.45, D: 4.4, n: 21 }, R: { x: -31, z: -17.5, d: 0.4, D: 4.8, n: 21 } }
const place = (k, nod) => { const { x, z } = kinds[k], a = (k === 'F' ? UP - nod : 180 - UP - nod) * rad, dx = R * Math.cos(a) - x, dz = R * Math.sin(a) - z, l = Math.hypot(dx, dz); return { tilt: Math.atan2(dx, dz) / rad, l, lever: Math.abs(x * dz - z * dx) / l } }
// the drawing's parameters at this nod
export const springs = nod => Object.assign({}, ...['F', 'R'].map(k => { const p = place(k, nod); return { [k + 'T']: p.tilt, [k + 'L']: p.l } }))
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const one = (k, nod) => { const { d, D, n } = kinds[k], p = place(k, nod), free = (n + 1) * d + 1.7 * D, rate = G * d ** 4 / (8 * D ** 3 * n), force = rate * (p.l - free), c = D / d
    return { ...p, stretch: p.l - free, force, nm: force * p.lever / 1000, mpa: ((4 * c - 1) / (4 * c - 4) + 0.615 / c) * 8 * force * D / (Math.PI * d ** 3) } }
  let left = 0, most = { F: 0, R: 0 }
  console.log('nod  front: stretch N Nm MPa | rear: stretch N Nm MPa | left over, front one broken, rear one broken (Nm)')
  for (const nod of [-20.5, -19, -10, 0, 5, 10, 15, 20, 21.5]) {
    const f = one('F', nod), r = one('R', nod), rest = 2 * f.nm - 2 * r.nm + NEED * Math.sin((nod - REST) * rad), t = s => `${s.stretch.toFixed(1)} ${s.force.toFixed(1)} ${s.nm.toFixed(3)} ${s.mpa.toFixed(0)}`
    left = Math.max(left, Math.abs(rest)); most.F = Math.max(most.F, f.nm); most.R = Math.max(most.R, r.nm)
    console.log(`${String(nod).padStart(5)}  ${t(f)} | ${t(r)} | ${rest.toFixed(3)} ${(rest - f.nm).toFixed(3)} ${(rest + r.nm).toFixed(3)}`)
  }
  console.log(`at the axis: clutch at most ${CLUTCH} + allowance 0.1 = 0.60, with a front one broken ${(CLUTCH + 0.1 + most.F).toFixed(2)}, a rear one ${(CLUTCH + 0.1 + most.R).toFixed(2)}`)
}
