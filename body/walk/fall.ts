// What a fall does to neck, shoulders, chest and waist, and which reaction is gentlest. Simulation only, nothing measured.
// node --experimental-strip-types fall.ts REACTION [FLOOR]   REACTION: off, hold, damp, fold   FLOOR: hard, mat
// The walking robot is shoved from 8 sides at 3 moments of the step. Loads: peak over 5 ms, between the two parts, as the simulator's force sensors give them.
import { run } from './walk.ts'
import type { Hook, Opt } from './walk.ts'
import { readFileSync } from 'node:fs'
const base: Opt = JSON.parse(readFileSync(new URL('./gait.json', import.meta.url), 'utf8')), [, , react = 'fold', floor = 'hard', J = '16'] = process.argv, D = Math.PI / 180
const SOL = floor === 'mat' ? '.03 1' : '.005 .7' // how quickly the contact stops the part
const g = (t: string) => `<geom contype="1" conaffinity="2" friction=".6 .01 .001" solref="${SOL}" ${t}/>`
// arms with J1, J2 and elbow, 3.1 kg each; head 1.9 kg on a stiff neck; both can hit the floor
const arm = (s: number, n: string) => `<body name="${n}arm" pos="0 ${s * .0785} .271"><site name="${n}sh" pos="0 0 0"/><joint name="${n}j1" axis="0 -1 0" armature=".02" damping=".1" frictionloss="1" range="-1.7 3.1"/><inertial pos="0 ${s * .03} 0" mass=".9" diaginertia=".001 .001 .001"/>
 <body pos="0 ${s * .062} -.005"><joint name="${n}j2" axis="${s} 0 0" armature=".02" damping=".1" frictionloss="1" range="-.2 3.0"/>${g(`type="sphere" size=".052" mass=".5"`)}${g(`type="capsule" fromto="0 0 -.02 0 0 -.14" size=".04" mass=".7"`)}
 <body pos="0 0 -.165"><joint name="${n}el" axis="0 -1 0" armature=".02" damping=".1" frictionloss=".6" range="0 2.1"/>${g(`type="capsule" fromto="0 0 0 0 0 -.18" size=".034" mass="1"`)}</body></body></body>`
const body = (x: string) => { const i = x.indexOf('<body><geom type="box" pos="0 0 .43"'), j = x.indexOf('</body></body>', i); if (i < 0 || j < 0) throw Error('robot description changed')
  x = x.slice(0, i) + `<body name="head" pos="0 0 .3305"><site name="nk"/>${g('type="ellipsoid" pos="0 0 .1" size=".075 .07 .085" mass="1.9"')}</body>${arm(1, 'l')}${arm(-1, 'r')}` + x.slice(j + '</body>'.length)
  x = x.replace('<body name="torso">', '<body name="torso"><site name="ws"/>').replace('type="box" pos="0 0 .21" size=".06 .09 .12"', `type="box" pos="0 0 .21" size=".07 .09 .125" solref="${SOL}"`)
  return x.replace('</worldbody>', '</worldbody><sensor>' + ['nk', 'lsh', 'rsh', 'ws'].map(n => `<force site="${n}"/><torque site="${n}"/>`).join('') + '</sensor>') }
type Load = { nF: number, nM: number, sF: number, sM: number, cF: number, wM: number, wF: number, v: number, head: number, tilt: number, knee: number }
const one = (dir: number, k: number) => { const L: Load = { nF: 0, nM: 0, sF: 0, sM: 0, cF: 0, wM: 0, wF: 0, v: 0, head: 0, tilt: 0, knee: 0 }; let on = -1, ids: any, avg = Array(24).fill(0), cAvg = 0, hAvg = 0, hold: number[][] | null = null, prev = 0
  const hook = (h: Hook) => { const { mj, m, d, t, tilt } = h; if (!ids) { const id = (ty: any, n: string) => mj.mj_name2id(m, ty.value ?? ty, n), O = mj.mjtObj, jn = ['lj1', 'lj2', 'lel', 'rj1', 'rj2', 'rel'].map(n => id(O.mjOBJ_JOINT, n)); ids = { q: jn.map(i => m.jnt_qposadr[i]), v: jn.map(i => m.jnt_dofadr[i]), chest: id(O.mjOBJ_GEOM, 'chest'), pel: id(O.mjOBJ_GEOM, 'pel'), head: id(O.mjOBJ_BODY, 'head'), floor: id(O.mjOBJ_GEOM, 'floor') } }
    const rate = (tilt - prev) / .001; prev = tilt; if (on < 0 && t > 3 && (tilt > 25 || (tilt > 14 && rate > 60))) { on = t; hold = h.qa.map(a => a.map(i => d.qpos[i])) }
    // arms: hanging while it walks. fold: elbows bent in front of the chest, soft
    const go = on >= 0, tuck = react === 'fold' && go, want = tuck ? [.5, .05, 1.9] : [0, .05, .3], kp = !go || react === 'hold' ? 40 : react === 'fold' ? 12 : 0, kd = !go || react === 'hold' ? 2 : react === 'off' ? 0 : 1.2
    ids.q.forEach((q: number, i: number) => { const tq = kp * (want[i % 3] - d.qpos[q]) - kd * d.qvel[ids.v[i]], lim = i % 3 === 2 ? 14 : 17; d.qfrc_applied[ids.v[i]] = Math.max(-lim, Math.min(lim, tq)) })
    // loads
    const a = .2; for (let i = 0; i < 24; i++) avg[i] += a * (d.sensordata[i] - avg[i]); const n3 = (i: number) => Math.hypot(avg[i], avg[i + 1], avg[i + 2])
    let c = 0, hd = 0; const f = new mj.DoubleBuffer(6), con = d.contact; for (let i = 0; i < d.ncon; i++) { const e = con.get(i), o = e.geom1 === ids.floor ? e.geom2 : e.geom1; e.delete(); if (o === ids.chest) { mj.mj_contactForce(m, d, i, f); c += f.GetView()[0] } else if (m.geom_bodyid[o] === ids.head) { mj.mj_contactForce(m, d, i, f); hd += f.GetView()[0] } } f.delete(); cAvg += a * (c - cAvg); hAvg += a * (hd - hAvg)
    if (go) { L.nF = Math.max(L.nF, n3(0)); L.nM = Math.max(L.nM, n3(3)); L.sF = Math.max(L.sF, n3(6), n3(12)); L.sM = Math.max(L.sM, n3(9), n3(15)); L.wF = Math.max(L.wF, n3(18)); L.wM = Math.max(L.wM, n3(21)); L.cF = Math.max(L.cF, cAvg); L.head = Math.max(L.head, hAvg); L.v = Math.max(L.v, -d.qvel[2]); L.tilt = Math.max(L.tilt, tilt) }
    if (!go) return null
    const lim = 26, pose = react === 'fold' ? [[.05, -1.5, 0, 2.05, -.5, 0], [-.05, -1.5, 0, 2.05, -.5, 0]] : hold!, KP = react === 'hold' ? 220 : react === 'fold' ? 45 : 0, KD = react === 'hold' ? 5 : react === 'off' ? 0 : 3
    return h.qa.map((A, i) => A.map((q, j) => { const s = j > 3 ? .3 : 1, u = s * KP * (pose[i][j] - d.qpos[q]) - s * KD * d.qvel[h.va[i][j]], l = j > 3 ? 14 : lim; return Math.max(-l, Math.min(l, u)) })) }
  run({ ...base, vx: .3, T: 6.2, seed: 500 + 8 * k + dir, push: [{ t: 4 + .18 * k, J: [+J * Math.cos(dir * 45 * D), +J * Math.sin(dir * 45 * D), 0] }], body, hook }); return { ...L, on } }
const R = Array.from({ length: 24 }, (_, i) => one(i % 8, Math.floor(i / 8))), F = R.filter(r => r.tilt > 60), st = (k: keyof Load) => { const v = F.map(r => r[k]).sort((a, b) => a - b); return v.length ? `${v[v.length >> 1].toFixed(k === 'v' ? 1 : 0)} / ${v.at(-1)!.toFixed(k === 'v' ? 1 : 0)}` : '-' }
console.log(`${react} ${floor} ${J} N.s: fell ${F.length} of 24 | median / worst: drop speed m/s ${st('v')} | neck N ${st('nF')} N.m ${st('nM')} | head on floor N ${st('head')} | shoulder N ${st('sF')} N.m ${st('sM')} | chest on floor N ${st('cF')} | waist N ${st('wF')} N.m ${st('wM')}`)
if (process.env.EACH) R.forEach((r, i) => console.log(i % 8 * 45, r.tilt.toFixed(0), JSON.stringify(Object.fromEntries(Object.entries(r).map(([k, v]) => [k, +(v as number).toFixed(1)])))))
