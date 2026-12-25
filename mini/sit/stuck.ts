// One leg joint jams while the robot gets up. nerv notices it 10 degrees behind its path for 50 ms, brakes and goes back down. The joint stays jammed.
// node stuck.ts SEED STARTS   prints one line per start, joint and moment: what happens without the check (free) and with it (checked)
import { buildRobot, judgeSitting, randomStarts, rounded, run, UNDISTURBED } from './robot.ts'

const [, , seed, starts] = process.argv
const RISE = 3 // s
const robot = buildRobot()
const arm = [
  [0, -10],
  [0, -10],
]
const reference = run(robot, { ...UNDISTURBED, arm, rest: 16 }).end
const nextStart = randomStarts(+seed)
for (let i = 0; i < +starts; i++) {
  const start = { ...nextStart(), fr: 2, gap: 9 }
  for (const joint of ['lpitch', 'lknee', 'lapitch']) {
    for (const at of [0.2, 0.4, 0.6]) {
      const rise = { T: RISE, fr: 2, ankleMax: 10, stuck: { from: at * RISE, joint } }
      const free = run(robot, { ...start, rise })
      const row = { s: seed, i, joint, at, free: free.kind, noticed: free.behind ? rounded(free.behind - at * RISE) : null }
      let checked = 'not noticed'
      if (free.behind) {
        const r = run(robot, { ...start, rise: { ...rise, stop: { at: Math.min(1, free.behind / RISE) } } })
        checked = r.brokenOff ? judgeSitting(r.end, reference) : 'fell before'
      }
      console.log(JSON.stringify({ ...row, checked }))
    }
  }
}
