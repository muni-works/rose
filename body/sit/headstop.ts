// The head computer stops while the robot gets up. nerv brakes in 0.3 s, goes back down the same path to the joint angles it had measured
// before the rise, holds them for 0.4 s and switches the power off.
// node headstop.ts SEED STARTS '[0.1,0.5,0.9]' '{"T":3}'   the list: when the head stops, as a part of the rise time
import { buildRobot, judgeSitting, randomStarts, rounded, run, UNDISTURBED } from './robot.ts'

const [, , seed, starts, moments = '[0.1,0.2,0.3,0.4,0.5,0.6,0.7,0.8,0.9]', riseOptions = '{}'] = process.argv
const robot = buildRobot()
const calm = {
  ...UNDISTURBED,
  arm: [
    [0, -10],
    [0, -10],
  ],
}
const reference = run(robot, { ...calm, rest: 16 }).end
const nextStart = seed === 'ref' ? () => ({ ...calm }) : randomStarts(+seed)

for (let i = 0; i < +starts; i++) {
  const start = { ...nextStart(), fr: 2, gap: 9 }
  for (const at of JSON.parse(moments)) {
    const r = run(robot, { ...start, rise: { T: 3, fr: 2, ...JSON.parse(riseOptions), stop: { at } } })
    const kind = r.brokenOff ? judgeSitting(r.end, reference) : 'fell before'
    const row = { s: seed, i, at, kind, top: rounded(r.top), legA: rounded(r.legAmps), allA: rounded(r.allAmps), fl: rounded(r.end.lean) }
    console.log(JSON.stringify({ ...row, side: rounded(r.end.side), arm: r.end.touching.arm }))
  }
}
