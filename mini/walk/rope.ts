// Falls into the overhead strap out of real walking, and what the waist motor's bearing has to carry. Simulation only, nothing measured.
// node --experimental-strip-types rope.ts CASE [KG] [SLACK in m] [LINE STIFFNESS in N/m]
// CASE: off (motors off while walking), stiff (legs lock up), trip (off and a 0.4 m/s shove), walk (no fall), shove (no fall wanted, 8 N.s), arms (raised arms hit their stops; only the first 0.1 s counts). ARM="peak in N.m,push in N.m.s,shoulders,side or front" in front of node, default two arms to the front, 180 N.m for 20 ms
// The line hangs from a point 1 m above the lifting points, over the spot where the robot started. Bow as in ../SUPPORT.md.
import { run } from './walk.ts'
import type { Hook, Opt } from './walk.ts'
import { readFileSync } from 'node:fs'
const base: Opt = JSON.parse(readFileSync(new URL('./gait.json', import.meta.url), 'utf8')), D = Math.PI / 180
const [, , what = 'off', KG = '28', SL = '.05', KL = '30000'] = process.argv, kg = +KG, slack = +SL, k = +KL
const [PK, PUSH, ARMS, DIR] = (process.env.ARM ?? '180,2.292,2,front').split(','), TP = Math.PI * +PUSH / 2 / +PK // a half sine
const EYE = +(process.env.EYE ?? .3635), BOW = .2975, ABOVE = 1, BEAR = .058 // lifting points, bow, anchor above the lifting points; the waist motor's front bearing above the pelvis' zero (a guess: a few mm behind its front face)
const body = (x: string) => x.replace('<body name="torso">', `<body name="torso"><site name="ws" pos="0 0 ${BEAR}"/>`).replace('</worldbody>', '</worldbody><sensor><force site="ws"/><torque site="ws"/></sensor>')
const len = (a: number[]) => Math.hypot(...a)
const one = (i: number) => {
  const r = { F: 0, pin: 0, knee: 9, chest: 9, sway: 0, tilt: 0, wM: 0, wF: 0, at: 0, walked: 0, log: [] as number[][] }, t0 = 2.6 + .068 * i, hits = what === 'off' || what === 'stiff' || what === 'trip'
  let id: any, A: number[], LS = 0, cut = false, hold: number[][] = [], s6 = Array(6).fill(0), scaled = 0
  const hook = (h: Hook) => { const { mj, m, d, t } = h
    if (!id) { const f = (ty: any, n: string) => mj.mj_name2id(m, ty.value ?? ty, n), B = mj.mjtObj.mjOBJ_BODY; id = { torso: f(B, 'torso'), kn: [f(B, 'l3'), f(B, 'r3')] }; scaled = m.body_subtreemass[0]; if (Math.min(id.torso, ...id.kn) < 1) throw Error('robot description changed') }
    const b = 3 * id.torso, X = d.xmat, col = (j: number) => [0, 1, 2].map(n => X[3 * b + 3 * n + j]), z = col(2), y = col(1), eye = [0, 1, 2].map(n => d.xpos[b + n] + EYE * z[n])
    A ??= [eye[0], eye[1], eye[2] + ABOVE]
    // the bow swings front to back only and points at the anchor
    const w = A.map((v, n) => v - eye[n]), ky = w.reduce((a, v, n) => a + v * y[n], 0), p = w.map((v, n) => v - ky * y[n]), n = p.map(v => v / len(p)), e = eye.map((v, j) => v + BOW * n[j])
    LS ||= len(A.map((v, j) => v - e[j])) + slack // measured standing still, over the start
    const u = A.map((v, j) => v - e[j]), L = len(u), F = hits || slack < 9 ? Math.max(0, (L - LS) * k) : 0, f = u.map(v => v / L * F), arm = e.map((v, j) => v - d.xipos[b + j])
    const T = [arm[1] * f[2] - arm[2] * f[1], arm[2] * f[0] - arm[0] * f[2], arm[0] * f[1] - arm[1] * f[0]]
    // raised arms run into their stops: a half sine on each shoulder
    const q = what === 'arms' && t >= t0 && t < t0 + TP ? +ARMS * +PK * Math.sin(Math.PI * (t - t0) / TP) : 0, ax = DIR === 'side' ? col(0) : y
    for (let j = 0; j < 3; j++) { d.xfrc_applied[2 * b + j] = f[j]; d.xfrc_applied[2 * b + 3 + j] = T[j] + q * ax[j] }
    if (!cut && t >= t0) { cut = true; r.walked = len([eye[0] - A[0], eye[1] - A[1]]); hold = h.qa.map(a => a.map(j => d.qpos[j])); const a = i % 8 * 45 * D; if (what === 'trip') { d.qvel[0] += .4 * Math.cos(a); d.qvel[1] += .4 * Math.sin(a) } if (what === 'shove') { d.qvel[0] += .29 * Math.cos(a); d.qvel[1] += .29 * Math.sin(a) } }
    for (let j = 0; j < 6; j++) s6[j] += .2 * (d.sensordata[j] - s6[j]) // peaks over about 5 ms
    if (t > .5 && (what !== 'arms' || t < t0 + .1)) { r.wM = Math.max(r.wM, len([s6[3], s6[4]])); r.wF = Math.max(r.wF, len(s6.slice(0, 3))) }
    if (F > 200) { const x = col(0); r.log.push([F, Math.atan2(f.reduce((a, v, j) => a + v * x[j], 0), f.reduce((a, v, j) => a + v * z[j], 0)) / D, Math.asin(f.reduce((a, v, j) => a + v * y[j], 0) / F) / D, ...s6]) }
    if (F > r.F) { r.F = F; r.at = t - t0 }
    if (F > 0) { const fy = Math.abs(f.reduce((a, v, j) => a + v * y[j], 0)), fn = Math.abs(f.reduce((a, v, j) => a + v * n[j], 0)); r.pin = Math.max(r.pin, Math.hypot(fn / 2 + fy * BOW / .248, fy)) }
    if (cut) { r.knee = Math.min(r.knee, ...id.kn.map((c: number) => d.xpos[3 * c + 2] - .045)); r.chest = Math.min(r.chest, d.xpos[b + 2]); r.sway = Math.max(r.sway, len([eye[0] - A[0], eye[1] - A[1]])); r.tilt = Math.max(r.tilt, h.tilt) }
    if (!cut || !hits) return null
    return h.qa.map((a, l) => a.map((c, j) => what === 'stiff' ? Math.max(-26, Math.min(26, 220 * (hold[l][j] - d.qpos[c]) - 5 * d.qvel[h.va[l][j]])) : 0)) }
  const o = run({ ...base, vx: .3, T: t0 + (what === 'arms' ? .2 : 3), seed: 700 + i, extra: kg - 26.8, body, hook }); return { ...r, fell: o.fall !== null, kg: o.mass } }
const N = 24, R = Array.from({ length: N }, (_, i) => one(i)), mx = (f: keyof typeof R[0]) => Math.max(...R.map(r => +r[f]))
const md = (f: keyof typeof R[0]) => R.map(r => +r[f]).sort((a, b) => a - b)[N >> 1]
console.log(`${what} ${R[0].kg.toFixed(1)} kg, slack ${slack * 1e3} mm, line ${k / 1e3} kN/m: ${N} runs, ${R.filter(r => r.fell).length} fell | pull median ${md('F').toFixed(0)} highest ${mx('F').toFixed(0)} N, ${(1e3 * R.find(r => r.F === mx('F'))!.at).toFixed(0)} ms after | one pin ${mx('pin').toFixed(0)} N | lowest knee ${(1e3 * Math.min(...R.map(r => r.knee))).toFixed(0)} mm | swing ${(1e3 * mx('sway')).toFixed(0)} mm, tilt ${mx('tilt').toFixed(0)} | walked ${(1e3 * mx('walked')).toFixed(0)} mm | waist bearing: tilt ${md('wM').toFixed(0)} / ${mx('wM').toFixed(0)} N.m, force ${mx('wF').toFixed(0)} N`)

// LOG=1: highest pull by its angle to the trunk, front to back, and the waist's tilt load in the same moment
if (process.env.LOG) for (const [a0, a1] of [[-90, -60], [-60, -45], [-45, -30], [-30, -15], [-15, 15], [15, 30], [30, 45], [45, 60], [60, 90]]) {
  const q = R.flatMap(r => r.log).filter(l => l[1] >= a0 && l[1] < a1); if (!q.length) continue
  const t = q.reduce((a, b) => b[0] > a[0] ? b : a), w = q.reduce((a, b) => len(b.slice(6, 8)) > len(a.slice(6, 8)) ? b : a), g = (l: number[]) => `${l[0].toFixed(0)} N at ${l[1].toFixed(0)}/${l[2].toFixed(0)}, waist Mx ${l[6].toFixed(0)} My ${l[7].toFixed(0)} F ${l.slice(3, 6).map(v => v.toFixed(0)).join(' ')}`
  console.log(`  ${a0} to ${a1}: highest pull ${g(t)} | highest waist ${g(w)} | side ${Math.max(...q.map(l => Math.abs(l[2]))).toFixed(0)}`)
}
