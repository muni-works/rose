// The head computer stops while the robot gets up. nerv brakes in 0.3 s, goes back down the same path to the joint angles it had measured
// before the rise, holds them for 0.4 s and switches the power off.
// node headstop.ts SEED STARTS '[0.1,0.5,0.9]' '{"wrong":"random","s":0.05,"size":30,"push":10}'
// The list: when the head stops, as a part of the rise time.
// wrong: what the head sends for s seconds before it goes silent. "zero" = all joints to 0, "random" = every joint off by up to size degrees.
// ankleMax: limit of the ankle correction, degrees. tilt: from the head stop on the tilt sensor is "frozen", "jump"s by jump degrees (forward, back in turn),
// or nerv doesn't use it any more ("ignore").
// push: N, for 1 s at shoulder height from a random direction, starting up to 1 s after the head stops.
import { buildRobot, judgeSitting, randomStarts, rounded, run, UNDISTURBED } from './robot.ts'

const [, , seed, starts, moments = '[0.1,0.2,0.3,0.4,0.5,0.6,0.7,0.8,0.9]', options = '{}'] = process.argv
const { wrong, s: seconds = 0.05, size = 30, push, ankleMax, tilt, jump = 20 } = JSON.parse(options)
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

let dice = (+seed || 1) * 1553 + 11
const next = () => (dice = (dice * 48271) % 2147483647) / 2147483647
for (let i = 0; i < 5; i++) next()
const wrongCommand = () => {
  if (!wrong) return {}
  if (wrong === 'zero') return { wrong: { s: seconds, zero: true } }
  return { wrong: { s: seconds, offset: Object.fromEntries(robot.names.map((name) => [name, size * (2 * next() - 1)])) } }
}

for (let i = 0; i < +starts; i++) {
  const start = { ...nextStart(), fr: 2, gap: 9 }
  for (const at of JSON.parse(moments)) {
    const rise = { T: 3, fr: 2, ankleMax, stop: { at, ...wrongCommand() } }
    if (tilt) rise.tilt = { from: 3 * at, kind: tilt, by: i % 2 ? jump : -jump }
    const shove = push && { push: { F: push, dir: 2 * Math.PI * next(), at: 3 + start.delay + 3 * at + next() } }
    const r = run(robot, { ...start, rise, ...shove })
    const kind = r.brokenOff ? judgeSitting(r.end, reference) : 'fell before'
    const row = { s: seed, i, at, kind, top: rounded(r.top), legA: rounded(r.legAmps), allA: rounded(r.allAmps), fl: rounded(r.end.lean) }
    console.log(JSON.stringify({ ...row, side: rounded(r.end.side), arm: r.end.touching.arm }))
  }
}
