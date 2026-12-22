// Does lymb's stop spring around the shoulder motor fit in the chest? All mm. Ring of radius R from the motor's face to DEPTH behind it, tilted 10 degrees.
const S = Math.sin(Math.PI / 18), C = Math.cos(Math.PI / 18)
const FACE = 78.5, PACK_TOP = 212
type Room = { packHalf: number, over: number, longer: number }
const ring = (R: number, depth: number, longer: number) => {
  const p: number[][] = []
  for (let o = 0; o <= depth + 1e-9; o += 0.5) for (let k = 0; k < 360; k += 2) {
    const u = R * Math.cos((k * Math.PI) / 180), v = R * Math.sin((k * Math.PI) / 180)
    p.push([u, FACE - o * C - v * S, 206 + longer + o * S - v * C])
  }
  return p
}
const fits = (R: number, depth: number, { packHalf, over, longer }: Room) => ring(R, depth, longer).every((q) => q[1] > packHalf || q[2] >= PACK_TOP + over)
const p = ring(62.5, 28, 55), near = p.filter((q) => q[1] <= 48.75)
console.log('125 wide, 28 deep, torso +55:', 'lowest', Math.min(...p.map((q) => q[2])).toFixed(1), '| over the pack itself', (Math.min(...near.map((q) => q[2])) - PACK_TOP).toFixed(1), '| highest', Math.max(...p.map((q) => q[2])).toFixed(1), '| nearest to the middle', Math.min(...p.map((q) => q[1])).toFixed(1))
const biggest = (depth: number, room: Room) => { let R = 39.25; while (R < 63 && fits(R + 0.25, depth, room)) R += 0.25; return fits(R, depth, room) ? 2 * R : NaN }
for (const over of [2, 10, 20]) for (const longer of [55, 63, 75]) console.log(`air over the pack ${over}, torso +${longer}: widest ring by depth`, [28, 20, 15, 10, 6].map((d) => d + ': ' + biggest(d, { packHalf: 48.75, over, longer })).join('  '))
for (const over of [2, 10, 20]) { let l = 55; while (!fits(62.5, 28, { packHalf: 48.75, over, longer: l })) l += 0.5; console.log(`125 wide, 28 deep, ${over} air over the pack needs a torso +${l}`) }
// front: nerv's board, right edge y -56, from x 52; top at z 231, its upper plugs to 256
const c = p.filter((q) => q[1] <= 56 && q[2] <= 231); console.log('ring beside the corner of nerv\'s board reaches x', c.length ? Math.max(...c.map((q) => q[0])).toFixed(1) : 'none')
// the same with the battery's 10 mm barrier at its side counted as pack
for (const longer of [55, 63]) console.log(`barrier counted, 20 air, torso +${longer}: widest ring by depth`, [20, 15, 12, 10, 8, 6].map((d) => d + ': ' + biggest(d, { packHalf: 58.75, over: 20, longer })).join('  '))
