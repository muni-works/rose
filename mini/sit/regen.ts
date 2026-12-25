// What flows back into the 48 V bus while the robot is in the support. Simulated only, joint friction as given.
// BODY=narrow HIP=95 node regen.ts CASE SEED RUNS FRICTION   CASE: sit slow push step freeze freezeslow damp dampsit fault faultsit
//   freeze = every motor suddenly holds its angle in the middle of a sit at normal speed. damp = all motors go to damping only at once. fault = a leg motor goes limp, 30 ms later all motors off
// Counted: every motor's torque x speed, minus winding heat, gears 85 %. Motors that draw power at the same moment are counted against it, the electronics (about 50 W) are not.
// Three figures: with losses, half the winding heat and no gear loss, no losses at all
import { buildRobot, randomStarts, run } from './robot.ts'

const [, , what, seed, runs, fr] = process.argv
const robot = buildRobot()
const next = randomStarts(+seed)
let u = +seed * 97 + 11
const random = () => (u = (u * 48271) % 2147483647) / 2147483647
for (let i = 0; i < 5; i++) random()

const DT = 0.002
const HEAT = (n: string) => (/yaw|j1|j2|j4|waist/.test(n) ? 0.721 : 0.377) // W per (N.m)^2, as in robot.ts
const slow = /slow|damp$|dampsit|fault|push|step/.test(what)
const standing = /^(push|step|damp|fault)$/.test(what)
const slack = standing ? 0.05 : 0.01
const kinds = ['losses', 'half', 'none'] as const
const most: Record<string, any> = Object.fromEntries(kinds.map((k) => [k, { J: 0, W: 0, s: 0, port: 0 }]))
let [caught, pull] = [0, 0]
// Whatever the motors are told: at a joint speed w one motor can return at most (0.85 w)^2 / (4 x heat per N.m^2), at the best torque for it. Added up over all joints, also after motors off
const cap = { J: 0, W: 0, speed: 0, joint: "" }

for (let i = 0; i < +runs; i++) {
  const mine = Object.fromEntries(kinds.map((k) => [k, { J: 0, last: [] as number[], s: 0 }]))
  const at = standing ? 1.5 : 0.5 + (slow ? 6 : 1.8) * random()
  const [dir, speed] = [random() * 2 * Math.PI, 0.5 * random() ** 0.5]
  const bad = (random() < 0.5 ? 'l' : 'r') + ['knee', 'pitch', 'apitch', 'roll'][i % 4]
  let [anchor, length, offAt, did, strapped] = [null as any, 0, null as number | null, false, false]
  const held: number[] = []
  let capJ = 0
  run(robot, {
    ...next(), fr: +fr, rest: 0.3, ...(slow ? { slower: 3, gain: { rate: 0.05 } } : {}), ...(standing ? { delay: 8, split: what === 'step' ? 14 : 0 } : {}),
    each: (s) => {
      const { m, d, names, ai, vi, qi, torso } = s
      const eye = [0, 1, 2].map((j) => d.xpos[3 * torso + j] + d.xmat[9 * torso + 3 * j + 2] * 0.3)
      if (s.t > 0.3) {
        let w = 0
        names.forEach((n, k) => {
          const v = Math.abs(d.qvel[vi[k]])
          if (v > cap.speed) [cap.speed, cap.joint] = [v, n + (s.powered ? "" : " off")]
          w += (0.85 * v) ** 2 / (4 * (/apitch|aroll/.test(n) ? 0.993 : HEAT(n)))
        })
        capJ += w * DT
        cap.W = Math.max(cap.W, w)
        cap.J = Math.max(cap.J, capJ)
      }
      // power during the last step
      if (s.powered && s.t > 0.3) {
        const sum = { losses: 0, half: 0, none: 0 }
        const ankle: Record<string, number> = {}
        names.forEach((n, k) => {
          const f = d.actuator_force[ai[k]]
          const p = f * d.qvel[vi[k]]
          if (/apitch|aroll/.test(n)) ankle[n] = f
          const heat = /apitch|aroll/.test(n) ? 0 : HEAT(n) * f * f
          sum.losses += heat + (p > 0 ? p / 0.85 : p * 0.85)
          sum.half += heat / 2 + p
          sum.none += p
        })
        for (const side of 'lr') {
          const [a, b] = [ankle[side + 'apitch'], ankle[side + 'aroll']]
          const h = 1.335 * (((a + b) / 1.64) ** 2 + ((a - b) / 1.64) ** 2)
          sum.losses += h
          sum.half += h / 2
        }
        for (const k of kinds) {
          const back = Math.max(0, -sum[k])
          mine[k].J += back * DT
          if (back > 1) mine[k].s += DT
          mine[k].last.push(back)
          if (mine[k].last.length > 5) mine[k].last.shift()
          most[k].W = Math.max(most[k].W, mine[k].last.reduce((a, b) => a + b, 0) / 5) // over 10 ms
        }
      }
      if (s.t >= at && !strapped && !/^(sit|slow)$/.test(what)) { // a calm sit runs without the strap
        strapped = true
        anchor = [eye[0], eye[1], eye[2] + 1]
        length = 1 + slack
      }
      if (strapped) {
        const line = [0, 1, 2].map((j) => anchor[j] - eye[j])
        const long = Math.hypot(...line)
        const F = Math.max(0, long - length) * 30000
        pull = Math.max(pull, F)
        if (F > 0) caught++
        const f = line.map((x) => (x / long) * F)
        const o = [0, 1, 2].map((j) => eye[j] - d.xipos[3 * torso + j])
        const t = [o[1] * f[2] - o[2] * f[1], o[2] * f[0] - o[0] * f[2], o[0] * f[1] - o[1] * f[0]]
        for (let j = 0; j < 3; j++) [d.xfrc_applied[6 * torso + j], d.xfrc_applied[6 * torso + 3 + j]] = [f[j], t[j]]
        const bias = m.actuator_biasprm.length / m.nu
        if (/push|step/.test(what) && !did) [d.qvel[0], d.qvel[1]] = [d.qvel[0] + speed * Math.cos(dir), d.qvel[1] + speed * Math.sin(dir)]
        if (/freeze/.test(what) && s.powered) names.forEach((_, k) => (d.ctrl[ai[k]] = held[k] ??= s.stiffness[k] * d.qpos[qi[k]]))
        if (/damp/.test(what)) names.forEach((_, k) => ([m.actuator_biasprm[bias * ai[k] + 1], d.ctrl[ai[k]]] = [0, 0]))
        if (/fault/.test(what)) {
          const k = names.indexOf(bad)
          ;[m.actuator_biasprm[bias * ai[k] + 1], m.actuator_biasprm[bias * ai[k] + 2], d.ctrl[ai[k]]] = [0, -0.05, 0]
          if (s.t >= at + 0.23 && offAt === null) return (offAt = s.t), 'off' // seen after at most 0.2 s, then 30 ms
        }
        did = true
        if (s.t > at + 2.5) return 'end'
      }
    },
  })
  for (const k of kinds) Object.assign(most[k], { J: Math.max(most[k].J, mine[k].J), s: Math.max(most[k].s, mine[k].s) })
}
console.log(`${what}, friction ${fr}, seed ${seed}, ${runs} runs, slack ${slack * 1e3} mm, strap pulls up to ${pull.toFixed(0)} N | ` + kinds.map((k) => `${k}: ${most[k].J.toFixed(2)} J, ${most[k].W.toFixed(0)} W, ${most[k].s.toFixed(2)} s`).join(' | ') + ` | whatever the motors are told, falls included: at most ${cap.J.toFixed(1)} J, ${cap.W.toFixed(0)} W, fastest joint ${cap.speed.toFixed(1)} rad/s ${cap.joint}`)
