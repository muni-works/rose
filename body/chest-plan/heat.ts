// How long the mini can walk until something in the chest is too hot. Rough sum, nothing measured. node heat.ts
// Two bodies: the pack's cells (1.1 kJ/K, hart) and the chest air. Other parts store nothing (cautious).
const FLOW = 4.719e-4 * 1.14 * 1005 // W/K per CFM
const WALLS = 0.6 // W/K through the closed chest
const PACK = 1100 // J/K, 1.24 kg
const HOTTEST = 3 // K, hottest cell above the average: a GUESS
const CELL_STOP = 55 // hart: walking ends here
const CHEST = {
  new: { cells: 18, other: 1.5 + 5 + 3 + 4.3 + 4 + 3.4 }, // board and fuse, nerv, brake board, small board with its load, neck, motor electronics
  aged: { cells: 38, other: 3 + 20 + 5 + 4.3 + 4 + 3.4 },
}
const walk = (cells: number, other: number, room: number, cfm: number, toAir: number, stop = CELL_STOP) => {
  const out = cfm * FLOW + WALLS
  let pack = room
  let air = room
  let time = 0
  const dt = 5
  for (; time < 4 * 3600; time += dt) {
    air = (out * room + other + toAir * pack) / (out + toAir)
    if (pack + HOTTEST >= stop) break
    pack += ((cells - toAir * (pack - air)) * dt) / PACK
  }
  return { minutes: time / 60, air, cell: pack + HOTTEST }
}
const text = (r: { minutes: number; air: number; cell: number }) =>
  r.minutes >= 240 ? `no limit (cells ${r.cell.toFixed(0)}, air ${r.air.toFixed(0)} C)` : `${r.minutes.toFixed(0)} min, air ${r.air.toFixed(0)} C`
const WAYS: [string, number, number][] = [
  ['as planned, 2.5 CFM, pack loses 0.25 W/K to the air', 2.5, 0.25],
  ['duct past the pack, 2.2 CFM, 0.8 W/K (guess)', 2.2, 0.8],
  ['duct past the pack, 2.2 CFM, 1.5 W/K (guess, good contact)', 2.2, 1.5],
  ['blowers dead', 0, 0.25],
]
for (const [age, w] of Object.entries(CHEST))
  for (const [name, cfm, toAir] of WAYS)
    console.log(`${age} pack | ${name} |`, [20, 30].map((room) => `${room} C room: ${text(walk(w.cells, w.other, room, cfm, toAir))}`).join(' | '))
console.log('aged, stop 50 at the cells |', [20, 30].map((room) => text(walk(38, CHEST.aged.other, room, 2.5, 0.25, 50))).join(' | '))
console.log('aged cells at 12.5 A, 49 W |', [20, 30].map((room) => text(walk(49, CHEST.aged.other, room, 2.5, 0.25))).join(' | '))
console.log('new pack in chest air held at 50 C, cells settle at', (50 + 18 / 0.25 + HOTTEST).toFixed(0), 'C; with 0.8 W/K', (50 + 18 / 0.8 + HOTTEST).toFixed(0))
// Room air reaches the pack first, before anything else in the chest
for (const [age, w] of Object.entries(CHEST))
  for (const toAir of [0.25, 0.8, 1.5]) {
    const minutes = [20, 30].map((room) => {
      let [pack, time] = [room, 0]
      while (pack + HOTTEST < CELL_STOP && time < 4 * 3600) {
        pack += ((w.cells - toAir * (pack - room)) * 5) / PACK
        time += 5
      }
      return time >= 4 * 3600 ? 'no limit' : `${(time / 60).toFixed(0)} min`
    })
    console.log(`${age} pack | room air first, ${toAir} W/K | 20 C: ${minutes[0]} | 30 C: ${minutes[1]}`)
  }
