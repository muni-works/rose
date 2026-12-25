// Does a sit hold with NO power and NO joint friction, by its end stops alone? Legs apart, both hips leaning on their outer stops.
// node shape.ts <outer hip stop, deg> <hip stop> <knee stop> <ankle stop> '{"waist":0}'   BODY=narrow for the new body
// Placed in the pose, let go, watched for 20 s. DO NOT MAKE anything from this.
import { mj, STEP_HEIGHT } from './sink.ts'
import { build, foot } from './squat.ts'
const D = Math.PI / 180, [th, h, k, a] = process.argv.slice(2, 6).map(Number), o = { waist: 0, yaw: 0, T: 20, fr: 0, ...JSON.parse(process.argv[6] ?? '{}') }
const B = foot(build({ L: { hip: h, knee: k, ankle: a } }), .015, .010), m = B.m, O = mj.mjtObj, id = (t, n) => mj.mj_name2id(m, t.value ?? t, n)
const J = (n) => id(O.mjOBJ_JOINT, n), q = (n) => m.jnt_qposadr[J(n)], S = ['l', 'r'], names = ['waist', ...S.flatMap((s) => ['roll', 'pitch', 'yaw', 'knee', 'apitch', 'aroll', 'j1', 'j2'].map((j) => s + j))]
for (const s of S) { const i = J(s + 'roll'); if (s === 'l') m.jnt_range[2 * i + 1] = th * D; else m.jnt_range[2 * i] = -th * D; const r = J(s + 'aroll'); m.jnt_range[2 * r] = -60 * D; m.jnt_range[2 * r + 1] = 60 * D }
// twist: legs start turned by o.twist (left minus, right plus: the way they give) with a stop right there
if (o.twist !== undefined) for (const [i, s] of S.entries()) { const j = J(s + 'yaw'); if (i) m.jnt_range[2 * j + 1] = o.twist * D; else m.jnt_range[2 * j] = -o.twist * D }
// rest: shaped rests at hip and knee hold a folded leg sideways and against twisting, with this much play each way, deg
if (o.rest !== undefined) for (const [i, s] of S.entries()) { const u = i ? -1 : 1, a = J(s + 'roll'), b = J(s + 'yaw'); m.jnt_range[2 * a] = (u * th - o.rest) * D; m.jnt_range[2 * a + 1] = (u * th + o.rest) * D; m.jnt_range[2 * b] = -o.rest * D; m.jnt_range[2 * b + 1] = o.rest * D }
if (o.waistRest !== undefined) { const w = J('waist'); m.jnt_range[2 * w] = -o.waistRest * D; m.jnt_range[2 * w + 1] = o.waistRest * D }
for (let i = 6; i < m.nv; i++) m.dof_frictionloss[i] = o.fr
m.dof_frictionloss[m.jnt_dofadr[J('waist')]] = o.waist || o.fr; for (const s of S) m.dof_frictionloss[m.jnt_dofadr[J(s + 'yaw')]] = o.yaw || o.fr
for (let i = 0; i < m.nu; i++) for (let j = 0; j < 3; j++) m.actuator_biasprm[mj.mjNBIAS * i + j] = 0
m.opt.timestep = .001
const d = new mj.MjData(m), ft = id(O.mjOBJ_BODY, 'lft'), pv = 3 * id(O.mjOBJ_BODY, 'pelvis'), fl = id(O.mjOBJ_GEOM, 'floor')
// solve trunk lean, ankle roll (and with them a flat sole) by Newton steps with finite differences
const set = (lean, r) => { mj.mj_resetData(m, d); const p = d.qpos; p[2] = .6; p[3] = Math.cos(lean / 2); p[5] = Math.sin(lean / 2); for (const [i, s] of S.entries()) { const u = i ? -1 : 1; p[q(s + 'roll')] = u * th * D; p[q(s + 'pitch')] = -h * D; p[q(s + 'knee')] = k * D; p[q(s + 'yaw')] = -u * (o.twist ?? 0) * D; p[q(s + 'apitch')] = -a * D; p[q(s + 'aroll')] = -u * r; p[q(s + 'j2')] = 45 * D } mj.mj_forward(m, d); const R = 9 * ft; return [d.xmat[R + 2], d.xmat[R + 5]] }
let lean = (h - k + a) * D, r = th * D
for (let i = 0; i < 30; i++) { const e = set(lean, r), x = set(lean + 1e-4, r), y = set(lean, r + 1e-4), A = (x[0] - e[0]) / 1e-4, C = (y[0] - e[0]) / 1e-4, E = (x[1] - e[1]) / 1e-4, F = (y[1] - e[1]) / 1e-4, det = A * F - C * E; lean -= (F * e[0] - C * e[1]) / det; r -= (A * e[1] - E * e[0]) / det }
set(lean, r); const lift = d.xpos[3 * ft + 2] - .038, z0 = d.xpos[pv + 2] - lift, com = [d.subtree_com[pv] - d.xpos[3 * ft], d.subtree_com[pv + 1]], wide = 2e3 * (Math.abs(d.xpos[3 * ft + 1]) + .034)
console.log(`hips ${th} out, stops ${h}/${k}/${a}: trunk leans ${(lean / D).toFixed(0)}, ankle roll ${(r / D).toFixed(0)}, feet ${wide.toFixed(0)} mm across, pelvis ${(z0 * 1e3).toFixed(0)} mm high, weight ${(com[0] * 1e3).toFixed(0)} mm ahead of the ankle (toe 81, heel -50), ankles at x ${(d.xpos[3 * ft] * 1e3).toFixed(0)} y ${(d.xpos[3 * ft + 1] * 1e3).toFixed(0)}, feet turned ${(Math.atan2(d.xmat[9 * ft + 3], d.xmat[9 * ft]) / D).toFixed(0)}`)
const drop = (slope, dir, mu) => {
  set(lean, r); d.qpos[2] -= lift - .0005 - STEP_HEIGHT; for (let i = 0; i < m.ngeom; i++) m.geom_friction[3 * i] = mu
  m.opt.gravity[0] = 9.81 * Math.sin(slope * D) * Math.cos(dir * D); m.opt.gravity[1] = 9.81 * Math.sin(slope * D) * Math.sin(dir * D); m.opt.gravity[2] = -9.81 * Math.cos(slope * D)
  mj.mj_forward(m, d); const s0 = names.map((n) => d.qpos[q(n)]), N = Math.round(o.T / .001); let t = 0
  for (let i = 0; i < N; i++) { if (o.push) { const on = t > 3 && t < 4, b = 6 * id(O.mjOBJ_BODY, 'torso'); d.xfrc_applied[b] = on ? o.push * Math.cos((o.pdir ?? dir) * D) : 0; d.xfrc_applied[b + 1] = on ? o.push * Math.sin((o.pdir ?? dir) * D) : 0 } mj.mj_step(m, d); t = i * .001; if (d.xmat[pv * 3 + 8] < .5) break }
  const mv = names.map((n, i) => [n, (d.qpos[q(n)] - s0[i]) / D]).filter(([n]) => !/j[12]$/.test(n)).sort((x, y) => Math.abs(y[1]) - Math.abs(x[1])), dz = (d.xpos[pv + 2] - z0) * 1e3; let sp = 0; for (let i = 6; i < m.nv; i++) sp = Math.max(sp, Math.abs(d.qvel[i]))
  const load = (n) => Math.max(...S.map((s) => Math.abs(d.qfrc_constraint[m.jnt_dofadr[J(s + n)]]))).toFixed(1)
  console.log(`  slope ${slope} toward ${dir}, floor ${mu}${o.push ? `, pushed ${o.push} N for 1 s` : ''}: ${t < o.T - .01 ? `FELL after ${t.toFixed(1)} s` : Math.abs(mv[0][1]) > 6 || Math.abs(dz) > 15 ? 'MOVED' : 'holds'}, moved most: ${mv.slice(0, 3).map(([n, x]) => `${n} ${x.toFixed(1)}`).join(', ')}, pelvis ${dz.toFixed(0)} mm, still ${sp.toFixed(3)} rad/s, stops carry N.m: hip ${load('pitch')} knee ${load('knee')} ankle ${load('apitch')} sideways ${load('roll')} twist ${load('yaw')} waist ${Math.abs(d.qfrc_constraint[m.jnt_dofadr[J('waist')]]).toFixed(1)}`)
}
for (const [s, dir, mu] of o.cases ?? [[0, 0, .8], [3, 0, .8], [3, 90, .8], [3, 180, .8], [0, 0, .4]]) drop(s, dir, mu)
process.exit(0)
