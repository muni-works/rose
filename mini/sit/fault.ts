// A leg motor that still answers but is limp or jammed: how it shows, whether the support still catches the robot, and the check before a start.
// Simulated only. DO NOT take the limits for walking: walking isn't simulated.
// BODY=narrow HIP=95 node fault.ts good  SEED RUNS stand|step|sit FRICTION                          good runs, two of three pushed: largest errors, leans and tilt rates
// BODY=narrow HIP=95 node fault.ts watch SEED RUNS stand|step|sit FRICTION limp|jam JOINT            one joint fails, 3 s watched: when the limits would have shown it
// BODY=narrow HIP=95 node fault.ts drop  SEED RUNS stand|step|sit FRICTION limp|jam JOINT SLACK both|tilt   the same in the support: motors off 20 ms after a limit, fall into the strap
// BODY=narrow HIP=95 node fault.ts check SEED RUNS FRICTION DEGREES none|limp|jam PULL               both legs move a little, knees twice DEGREES. PULL = N on the strap, 0 = no strap
// BODY=narrow HIP=95 node fault.ts press SEED RUNS FRICTION DEGREES none|limp|jam PULL               the legs push against each other, one kind of joint at a time: torque each motor adds
// BODY=narrow HIP=95 node fault.ts winch SEED RUNS FRICTION none|limp|jam JOINT even|plan|pull PACE [STOP]   slow sit on a strap that stays tight: 100 N at the start, the winch lets out PACE times as fast as it should.
//      even = steady speed, plan = as fast as the lifting points sink in the undisturbed run, pull = the winch keeps 100 N by itself, at most PACE x 0.1 m/s.
//      REACT=0.5 = seconds until the winch stops after motors off. STOP = the winch stops after that part of the way (0 to 1), 2 s later motors off, then back up
// OFF=0.03 = seconds from a limit to motors off. TWIST=1 watches the twist joints too
// JOINT: pitch (hip) knee apitch (ankle) roll (hip sideways) aroll (ankle sideways) yaw (twist). SLACK in m, 0 = tight.  LIST=1 prints every run
import { buildRobot, randomStarts, run, UNDISTURBED } from './robot.ts'

const DEG = Math.PI / 180
const [, , what, seed, runs, ...rest] = process.argv
const robot = buildRobot()
const next = randomStarts(+seed)
let u = +seed * 97 + 11
const random = () => (u = (u * 48271) % 2147483647) / 2147483647
for (let i = 0; i < 5; i++) random()

// ---- limits (provisional, audit 2026-12-23, only in the support) ----
const LIMIT = { joint: 6, hold: 0.05, lean: 8.5, side: 7, forward: 70, back: 47, sideways: 36 } // degrees, s, degrees/s
const WATCHED = process.env.TWIST ? /^[lr](roll|pitch|knee|apitch|aroll|yaw)$/ : /^[lr](roll|pitch|knee|apitch|aroll)$/
const OFF = +(process.env.OFF ?? 0.02) // s from a limit to motors off
const REACT = +(process.env.REACT ?? 0.5) // s from motors off until the winch stops paying out
const JOINTS = ['roll', 'pitch', 'yaw', 'knee', 'apitch', 'aroll'].flatMap((j) => ['l' + j, 'r' + j])

const reading = (s) => ({
  off: s.wantedLean === null ? 0 : (s.lean - s.wantedLean) / DEG,
  lean: s.lean / DEG,
  side: s.side / DEG,
  forward: s.d.qvel[4] / DEG,
  sideways: s.d.qvel[3] / DEG,
  joint: Math.max(...s.names.map((n, i) => (WATCHED.test(n) ? Math.abs(s.command[i] / s.stiffness[i] - s.q[s.qi[i]]) / DEG : 0))),
})

// returns 'joint' or 'tilt' once a limit is passed
const watcher = (use = 'both') => {
  let since = null
  return (t, r) => {
    since = r.joint > LIMIT.joint ? (since ?? t) : null
    if (use !== 'tilt' && since !== null && t - since >= LIMIT.hold) return 'joint'
    if (Math.abs(r.off) > LIMIT.lean || Math.abs(r.side) > LIMIT.side || r.forward > LIMIT.forward || r.forward < -LIMIT.back || Math.abs(r.sideways) > LIMIT.sideways) return 'tilt'
    return null
  }
}

// has to run before every step: the squat keeps sending commands
const fail = (s, joint, kind) => {
  const i = s.names.indexOf(joint)
  if (kind === 'jam') s.m.dof_frictionloss[s.vi[i]] = 200
  else {
    const bias = (s.m.actuator_biasprm.length / s.m.nu) * s.ai[i]
    s.m.actuator_biasprm[bias + 1] = 0
    s.m.actuator_biasprm[bias + 2] = -0.05
    s.d.ctrl[s.ai[i]] = 0
  }
}

// ---- the support: a line of 30 kN/m to a point 1 m above the lifting points, on a bow that swings front to back but is stiff sideways ----
const BOW = 0.305
const STRETCH = 30000 // N/m
const strap = () => {
  let anchor = null
  let length = Infinity
  const self = {
    force: 0,
    most: 0,
    out: 0,
    now(s) {
      const R = 9 * s.torso
      const P = 3 * s.torso
      const eye = [0, 1, 2].map((j) => s.d.xpos[P + j] + s.d.xmat[R + 3 * j + 2] * 0.3)
      anchor ??= [eye[0], eye[1], eye[2] + 1]
      const across = [0, 1, 2].map((j) => s.d.xmat[R + 3 * j + 1])
      const up = [0, 1, 2].map((j) => anchor[j] - eye[j])
      const k = up.reduce((a, x, j) => a + x * across[j], 0)
      const flat = up.map((x, j) => x - k * across[j])
      const top = eye.map((x, j) => x + (BOW * flat[j]) / Math.hypot(...flat))
      const line = [0, 1, 2].map((j) => anchor[j] - top[j])
      self.out = Math.max(self.out, Math.hypot(eye[0] - anchor[0], eye[1] - anchor[1]))
      return { top, line, long: Math.hypot(...line) }
    },
    set(s, slack) {
      length = self.now(s).long + slack
    },
    pay(more) {
      length += more
    },
    slack(s) {
      return length - self.now(s).long
    },
    height: (s) => s.d.xpos[3 * s.torso + 2] + s.d.xmat[9 * s.torso + 8] * 0.3,
    pull(s) {
      const { top, line, long } = self.now(s)
      const F = Math.max(0, (long - length) * STRETCH)
      self.force = F
      self.most = Math.max(self.most, F)
      const f = line.map((x) => (x / long) * F)
      const o = [0, 1, 2].map((j) => top[j] - s.d.xipos[3 * s.torso + j])
      const torque = [o[1] * f[2] - o[2] * f[1], o[2] * f[0] - o[0] * f[2], o[0] * f[1] - o[1] * f[0]]
      for (let j = 0; j < 3; j++) {
        s.d.xfrc_applied[6 * s.torso + j] = f[j]
        s.d.xfrc_applied[6 * s.torso + 3 + j] = torque[j]
      }
    },
  }
  return self
}

const lowest = (s, names) => Math.min(...names.map((n) => (s.d.geom_xpos[3 * s.geom(n) + 2] - s.m.geom_size[3 * s.geom(n)]) * 1e3))
const heights = (s) => ({ knee: lowest(s, ['lknee', 'rknee']), hand: lowest(s, ['lhand', 'rhand']), seat: lowest(s, ['lseat', 'rseat']), head: lowest(s, ['head']) - 12 })
const list = (o) => process.env.LIST && console.log(JSON.stringify(o, (_, x) => (typeof x === 'number' ? +x.toFixed(2) : x)))
const f1 = (x) => x.toFixed(1)

const start = (mode, fr) => ({ ...next(), fr, slower: 3, gain: { rate: 0.05 }, rest: what === 'drop' ? 4 : 0.02, ...(mode === 'sit' ? {} : { delay: 8, split: mode === 'step' ? 14 : 0 }) })

if (what === 'good') {
  const [mode, fr] = rest
  const most = { joint: 0, twist: 0, offForward: 0, offBack: 0, side: 0, forward: 0, back: 0, sideways: 0 }
  let [stayed, pushed] = [0, 0]
  for (let i = 0; i < +runs; i++) {
    const [dir, speed] = [random() * 2 * Math.PI, 0.05 + 0.45 * random()]
    random()
    const at = mode === 'sit' ? 0.3 + 7 * random() : 1
    const push = i % 3 !== 0
    const mine = { ...Object.fromEntries(Object.keys(most).map((k) => [k, 0])), fell: false } as Record<string, any>
    let done = false
    const twists = []
    run(robot, {
      ...start(mode, +fr),
      each: (s) => {
        if (!s.powered) return
        if (push && !done && s.t >= at) {
          done = true
          s.d.qvel[0] += speed * Math.cos(dir)
          s.d.qvel[1] += speed * Math.sin(dir)
        }
        if (s.t > 0.3 && s.step % 5 === 0) {
          const r = reading(s)
          for (const [k, x] of [['joint', r.joint], ['offForward', r.off], ['offBack', -r.off], ['side', Math.abs(r.side)], ['forward', r.forward], ['back', -r.forward], ['sideways', Math.abs(r.sideways)]] as [string, number][]) mine[k] = Math.max(mine[k], x)
          const twist = Math.max(...s.names.map((n, i) => (/yaw/.test(n) ? Math.abs(s.command[i] / s.stiffness[i] - s.q[s.qi[i]]) / DEG : 0)))
          twists.push(twist)
          if (twists.length > 5) twists.shift()
          mine.twist = Math.max(mine.twist, twists.length > 4 ? Math.min(...twists) : 0) // held for 50 ms
          if (Math.abs(r.side) > 25 || Math.abs(r.off) > 25) mine.fell = true
        }
        if (mode !== 'sit' && s.t > 5) return 'end'
      },
    })
    list({ i, push: push ? speed : 0, ...mine })
    if (mine.fell) continue
    stayed++
    if (push) pushed++
    for (const k in most) most[k] = Math.max(most[k], mine[k])
  }
  console.log(`${mode}, friction ${fr}, seed ${seed}: ${stayed} of ${runs} stayed up, ${pushed} of them pushed |`, Object.entries(most).map(([k, x]) => `${k} ${f1(x)}`).join(', '))
}

if (what === 'watch' || what === 'drop') {
  const [mode, fr, kind, joint, slack = '0.05', use = 'both'] = rest
  const rows = []
  for (let i = 0; i < +runs; i++) {
    const side = random() < 0.5 ? 'l' : 'r'
    const at = mode === 'sit' ? 0.5 + 7 * random() : (random(), 1.5)
    const line = strap()
    const watch = watcher(use)
    const row = { i, at, seen: null, why: null, fell: false, before: false, low: null, twist: 0 }
    let failed = false
    let offAt = null
    run(robot, {
      ...start(mode, +fr),
      each: (s) => {
        line.now(s)
        if (s.t < at) {
          if (s.step % 5 === 0 && s.t > 0.3 && watch(s.t, reading(s))) row.before = true // already past a limit without any fault
          return
        }
        if (!failed) {
          failed = true
          if (what === 'drop') line.set(s, +slack)
        }
        fail(s, side + joint, kind)
        if (what === 'drop') line.pull(s)
        if (s.step % 5 === 0) {
          const h = heights(s)
          row.low = row.low ? Object.fromEntries(Object.entries(h).map(([k, x]) => [k, Math.min(x, row.low[k])])) : h
          if (s.powered) {
            const r = reading(s)
            const why = watch(s.t, r)
            if (why && row.seen === null) Object.assign(row, { seen: s.t - at, why, then: h, off: r.off, side: r.side, wrong: r.joint })
            if (Math.abs(r.side) > 25 || Math.abs(r.off) > 25) row.fell = true
            row.twist = Math.max(row.twist, ...s.names.map((n, i) => (/yaw/.test(n) ? Math.abs(s.command[i] / s.stiffness[i] - s.q[s.qi[i]]) / DEG : 0)))
          }
        }
        if (what === 'watch') return s.t > at + 3 ? 'end' : undefined
        if (s.powered && row.seen !== null && s.t >= at + row.seen + OFF) {
          offAt = s.t
          for (let k = 6; k < s.m.nv; k++) if (s.m.dof_frictionloss[k] < 100) s.m.dof_frictionloss[k] = 0 // worst case for the fall
          return 'off'
        }
        if (s.t > (offAt ?? at + 1) + 3) return 'end'
      },
    })
    const out = { ...row, pull: line.most, away: line.out * 1e3 }
    list(out)
    rows.push(out)
  }
  const ok = rows.filter((r) => !r.before)
  const seen = ok.filter((r) => r.seen !== null)
  const least = (k) => Math.min(...seen.map((r) => r.low[k])).toFixed(0)
  const head = `${mode}, friction ${fr}, ${joint} ${kind}, seed ${seed}: ${rows.length - ok.length} left out (past a limit before the fault), limit passed in ${seen.length} of ${ok.length}`
  if (what === 'watch') console.log(head, `| ${ok.filter((r) => r.fell).length} fell, ${ok.filter((r) => r.fell && r.seen === null).length} of them unseen` + (seen.length ? ` | latest after ${Math.max(...seen.map((r) => r.seen)).toFixed(2)} s, then lowest knee ${Math.min(...seen.map((r) => r.then.knee)).toFixed(0)}, head ${Math.min(...seen.map((r) => r.then.head)).toFixed(0)} mm` : ''))
  else console.log(head, seen.length ? `| slack ${slack}, ${use}: latest ${Math.max(...seen.map((r) => r.seen)).toFixed(2)} s, lowest knee ${least('knee')} (${seen.filter((r) => r.low.knee < 60).length} under 60), hand ${least('hand')}, seat ${least('seat')}, head ${least('head')} mm, pull ${Math.max(...seen.map((r) => r.pull)).toFixed(0)} N` : '')
}

if (what === 'check') {
  const [fr, degrees, kind, pull] = rest
  const EACH = 1.5 // s per movement, 0.2 of it still
  const phase = (joint) => (/pitch|knee/.test(joint) ? 0 : /roll/.test(joint) ? 1 : 2) // knees bend, hips sideways, hips twist
  const share = { knee: 2, pitch: -1, apitch: -1, roll: 1, aroll: -1, yaw: 1 }
  const rows = []
  for (let i = 0; i < +runs; i++) {
    const bad = JOINTS[(i * 5 + +seed) % 12]
    const line = strap()
    const seen = Object.fromEntries(JOINTS.map((j) => [j, { first: null, most: 0, torque: [], error: 0 }]))
    const row = { i, bad: kind === 'none' ? null : bad, fell: false, off: 0, leastPull: Infinity, mostPull: 0 }
    let failed = false
    run(robot, {
      ...start('stand', +fr),
      delay: 1.5 + 3 * EACH,
      move: (name, t) => {
        const part = share[name.slice(1)]
        if (!part || !JOINTS.includes(name)) return 0
        const u = (t - 1 - phase(name) * EACH) / (EACH - 0.2)
        return u <= 0 || u >= 1 ? 0 : part * +degrees * 0.5 * (1 - Math.cos(2 * Math.PI * u))
      },
      each: (s) => {
        line.now(s)
        if (!failed && s.t >= 0.5) {
          failed = true
          if (+pull) line.set(s, -pull / STRETCH)
        }
        if (failed && kind !== 'none') fail(s, bad, kind)
        if (failed && +pull) line.pull(s)
        if (s.t < 0.9 || s.step % 5) return
        const r = reading(s)
        row.off = Math.max(row.off, Math.abs(r.off))
        if (Math.abs(r.side) > 20 || Math.abs(r.off) > 20) row.fell = true
        if (+pull) Object.assign(row, { leastPull: Math.min(row.leastPull, line.force), mostPull: Math.max(row.mostPull, line.force) })
        for (const j of JOINTS) {
          const from = 1 + phase(j) * EACH
          if (s.t < from || s.t > from + EACH - 0.2) continue
          const now = s.q[s.qi[s.names.indexOf(j)]] / DEG
          seen[j].first ??= now
          seen[j].most = Math.max(seen[j].most, Math.abs(now - seen[j].first))
          const k = s.names.indexOf(j)
          seen[j].error = Math.max(seen[j].error, Math.abs(s.command[k] / s.stiffness[k] / DEG - now))
          const part = seen[j].torque.length // torque of the motor at the joint at the start, the turning point and the end
          if (part < 3 && s.t >= from + (part * (EACH - 0.22)) / 2) seen[j].torque.push(s.d.actuator_force[s.ai[k]])
        }
        if (s.t > 1.2 + 3 * EACH) return 'end'
      },
    })
    const moved = Object.fromEntries(JOINTS.map((j) => [j, seen[j].most]))
    const torque = Object.fromEntries(JOINTS.map((j) => [j, seen[j].torque]))
    const error = Object.fromEntries(JOINTS.map((j) => [j, seen[j].error]))
    list({ ...row, moved, torque, error })
    rows.push({ ...row, moved, torque, error })
  }
  const kinds = ['knee', 'pitch', 'apitch', 'roll', 'aroll', 'yaw']
  const good = (k) => Math.min(...rows.filter((r) => !r.fell).flatMap((r) => ['l' + k, 'r' + k].filter((j) => j !== r.bad).map((j) => r.moved[j])))
  const bads = rows.filter((r) => r.bad && !r.fell).map((r) => r.moved[r.bad])
  console.log(`check ${degrees} degrees, friction ${fr}, ${kind}, strap ${pull} N, seed ${seed}: ${rows.filter((r) => r.fell).length} of ${runs} fell, at most ${f1(Math.max(...rows.filter((r) => !r.fell).map((r) => r.off)))} off the planned lean | healthy joints moved at least`, kinds.map((k) => `${k} ${good(k).toFixed(2)}`).join(', '), bads.length ? `| the bad one ${Math.min(...bads).toFixed(2)} to ${Math.max(...bads).toFixed(2)}` : '', +pull ? `| strap ${Math.min(...rows.map((r) => r.leastPull)).toFixed(0)} to ${Math.max(...rows.map((r) => r.mostPull)).toFixed(0)} N` : '')
}

if (what === 'press') {
  const [fr, degrees, kind, pull] = rest
  const EACH = 1.2 // s per kind of joint: 0.4 up, 0.3 held, 0.3 back, 0.2 still
  const kinds = ['knee', 'pitch', 'apitch', 'roll', 'aroll', 'yaw']
  // left and right against each other, so that the floor holds the feet and the joint can hardly move. Sideways and twist: both outward
  const sign = (name) => (/roll/.test(name) || name[0] === 'l' ? 1 : -1)
  const rows = []
  for (let i = 0; i < +runs; i++) {
    const bad = JOINTS[(i * 5 + +seed) % 12]
    const line = strap()
    const row = { i, bad: kind === 'none' ? null : bad, fell: false, off: 0, added: {}, moved: {}, error: {} }
    const before = {}
    let failed = false
    run(robot, {
      ...start('stand', +fr),
      delay: 1.5 + 6 * EACH,
      move: (name, t) => {
        const k = kinds.indexOf(name.slice(1))
        if (k < 0 || !JOINTS.includes(name)) return 0
        const u = t - 1 - k * EACH
        const ease = (x) => (x <= 0 ? 0 : x >= 1 ? 1 : x * x * (3 - 2 * x))
        return sign(name) * +degrees * (ease(u / 0.4) - ease((u - 0.7) / 0.3))
      },
      each: (s) => {
        line.now(s)
        if (!failed && s.t >= 0.5) {
          failed = true
          if (+pull) line.set(s, -pull / STRETCH)
        }
        if (failed && kind !== 'none') fail(s, bad, kind)
        if (failed && +pull) line.pull(s)
        if (s.t < 0.9 || s.step % 5) return
        const r = reading(s)
        row.off = Math.max(row.off, Math.abs(r.off))
        if (Math.abs(r.side) > 20 || Math.abs(r.off) > 20) row.fell = true
        for (const j of JOINTS) {
          const at = s.t - 1 - kinds.indexOf(j.slice(1)) * EACH
          const k = s.names.indexOf(j)
          const now = [s.d.actuator_force[s.ai[k]], s.q[s.qi[k]] / DEG]
          if (at >= -0.02 && !before[j]) before[j] = now
          if (at >= 0.65 && row.added[j] === undefined) {
            row.added[j] = (now[0] - before[j][0]) * sign(j)
            row.moved[j] = (now[1] - before[j][1]) * sign(j)
            row.error[j] = s.command[k] / s.stiffness[k] / DEG - now[1]
          }
        }
        if (s.t > 1.2 + 6 * EACH) return 'end'
      },
    })
    list(row)
    rows.push(row)
  }
  const up = rows.filter((r) => !r.fell)
  const span = (k, what) => {
    const a = up.flatMap((r) => ['l' + k, 'r' + k].filter((j) => j !== r.bad).map((j) => r[what][j]))
    return `${f1(Math.min(...a))} to ${f1(Math.max(...a))}`
  }
  console.log(`press ${degrees} degrees, friction ${fr}, ${kind}, strap ${pull} N, seed ${seed}: ${rows.length - up.length} of ${runs} fell, at most ${f1(Math.max(...up.map((r) => r.off)))} off | torque added N.m: ` + kinds.map((k) => `${k} ${span(k, 'added')}`).join(', ') + ' | moved: ' + kinds.map((k) => `${k} ${span(k, 'moved')}`).join(', '))
}

if (what === 'winch') {
  const [fr, kind, joint, how, pace, stop = '9'] = rest
  // how the lifting points sink in the undisturbed sit, every 10 ms from the moment the robot starts to move
  const sink = []
  let high = null
  run(robot, {
    ...UNDISTURBED, fr: 1, slower: 3, gain: { rate: 0.05 }, rest: 0.02,
    each: (s) => {
      const h = (s.d.xpos[3 * s.torso + 2] + s.d.xmat[9 * s.torso + 8] * 0.3)
      if (s.t < (UNDISTURBED.delay ?? 0)) return void (high = h)
      high ??= h
      if (s.step % 5 === 0) sink.push([s.t - (UNDISTURBED.delay ?? 0), high - h])
    },
  })
  const [way, time] = [Math.max(...sink.map((p) => p[1])), sink.at(-1)[0]]
  if (process.env.SINK) console.log('sinks', (way * 1e3).toFixed(0), 'mm in', time.toFixed(1), 's:', [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((k) => ((sink[Math.min(sink.length - 1, Math.round((k / 10) * sink.length))][1]) * 1e3).toFixed(0)).join(' '))
  const planned = (t) => (t <= 0 ? 0 : how === 'even' ? Math.min(way, (way * t) / time) : sink[Math.min(sink.length - 1, Math.floor((t / time) * sink.length))][1])
  const rows = []
  for (let i = 0; i < +runs; i++) {
    const side = random() < 0.5 ? 'l' : 'r'
    const at = kind === 'none' ? 99 : 0.5 + 7 * random()
    const late = 0.3 * random() - 0.15 // the person at the winch starts a little early or late
    const line = strap()
    const watch = watcher()
    const begin = { ...start('sit', +fr), rest: +stop < 1 ? 13 : 3 }
    const row = { i, at, seen: null, why: null, before: false, low: null, least: Infinity, slack: 0, knees: 0, back: null, end: null }
    const STEP = 0.002 // s, as in robot.ts
    let [paid, offAt, stopped, failed] = [0, null, null, false]
    run(robot, {
      ...begin,
      each: (s) => {
        line.now(s)
        if (s.step === 0 || !line.ready) {
          line.ready = true
          line.set(s, -100 / STRETCH)
        }
        const t = s.t - begin.delay - late
        // the winch: goes on for REACT s after motors off, then holds
        if (offAt === null || s.t < offAt + REACT) {
          if (how === 'pull') {
            if (paid < +stop * way) {
              const v = 0.1 * +pace * Math.max(-1, Math.min(1, (line.force - 100) / 100)) // m/s, out when it pulls too hard, in when it's loose
              line.pay(v * STEP)
              paid += v * STEP
            } else stopped ??= s.t
          } else {
            let want = planned(t * +pace)
            if (want >= +stop * way) {
              want = +stop * way
              stopped ??= s.t
            }
            if (want > paid) {
              line.pay(want - paid)
              paid = want
            }
          }
        } else if (stopped !== null && s.t > offAt + 1.5 && paid > 0) {
          line.pay(-0.03 * STEP) // back up, 30 mm/s
          paid -= 0.03 * STEP
        }
        if (s.t >= at) {
          failed = true
          fail(s, side + joint, kind)
        }
        line.pull(s)
        if (s.step % 5) return
        const h = heights(s)
        row.low = row.low ? Object.fromEntries(Object.entries(h).map(([k, x]) => [k, Math.min(x, row.low[k])])) : h
        if (s.powered) {
          if (s.t > 0.3) {
            row.least = Math.min(row.least, line.force)
            row.slack = Math.max(row.slack, line.slack(s) * 1e3)
          }
          const why = s.t > 0.3 && watch(s.t, reading(s))
          if (why && row.seen === null) {
            Object.assign(row, { seen: s.t, why })
            if (!failed && stopped === null) row.before = true
          }
          row.knees = s.q[s.qi[s.names.indexOf('lknee')]] / DEG
          if ((row.seen !== null && s.t >= row.seen + OFF) || (stopped !== null && s.t > stopped + 2)) {
            offAt = s.t
            for (let k = 6; k < s.m.nv; k++) if (s.m.dof_frictionloss[k] < 100) s.m.dof_frictionloss[k] = 0
            return 'off'
          }
        } else {
          offAt ??= s.t
          if (stopped !== null && s.t > offAt + 1.5) row.back = Math.min(row.back ?? Infinity, h.knee)
          row.end = h
          if (s.t > offAt + (+stop < 1 ? 11 : 3)) return 'end'
        }
      },
    })
    const out = { ...row, pull: line.most }
    list(out)
    rows.push(out)
  }
  const m = (f, k) => Math[f](...rows.map(k)).toFixed(0)
  console.log(`winch ${how} x${pace}${+stop < 1 ? ', stops at ' + stop : ''}, friction ${fr}, ${kind} ${kind === 'none' ? '' : joint}, seed ${seed}: ${rows.length} runs, a limit passed in ${rows.filter((r) => r.seen !== null).length}, ${rows.filter((r) => r.before).length} of them without a fault | strap ${m('min', (r) => r.least)} to ${m('max', (r) => r.pull)} N, slack up to ${m('max', (r) => r.slack)} mm | lowest knee ${m('min', (r) => r.low.knee)} (${rows.filter((r) => r.low.knee < 60).length} under 60), hand ${m('min', (r) => r.low.hand)}, seat ${m('min', (r) => r.low.seat)}, head ${m('min', (r) => r.low.head)} mm` + (+stop < 1 ? ` | knees at the stop ${m('min', (r) => r.knees)} to ${m('max', (r) => r.knees)}, on the way up lowest knee ${m('min', (r) => r.back ?? 999)}, at the end ${m('min', (r) => r.end?.knee ?? -1)}` : ''))
}
