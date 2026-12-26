# Walking and falling with the new legs

Simulated only, nothing measured. Needs `npm install` in `mini/walk` once.

- `walk.ts` the robot and its walk, `gait.json` and `tuned.json` its settings. More options, off unless set: `B` quicker steps after a shove, `ti` holds the speed, `fe`, `cu`, `vd`, `kv`, `dv`, `yw`
- `falls.ts` falls with the knee's stop at 110.5 degrees. One case again: `START=walk CAUSE=lost REACT=off SL=9 A0=42 A1=43 OUT=out.json node --experimental-strip-types falls.ts`
  - `START` walk or stand. `CAUSE` lost (power goes away) or shove. `REACT` off, brake, fold or hold. `SL` slack in metres, 0.1 is the hoist, 9 is a free fall. `A0` the case, `A1` one more
  - In the result, `stops` lists the torque at the stops: pitch, roll, turn, knee, ankle up/down, ankle sideways. `i` 0 is the left leg
  - The strap only starts to hold once the fall has started
- `squat.ts` the deep squat. `LN` lean, `LE` 0.5 leans earlier, `LOW` depth in metres
- `ankle.ts` ankle angles while walking. `HX` metres taller, `J` shove in N.s, `S` its direction in steps of 45 degrees
- `hip-order.ts` rook full: compares the two orders of the hip motors under the same shoves
- `motions.ts` one motion against every joint's limit, arms and waist included. `WHAT` walk, stand or squat, `AUP` and `ADN` the ankle's stops, `KG=0` turns the program's own limit off. Prints per joint: smallest and largest angle, then the milliseconds past the stop
