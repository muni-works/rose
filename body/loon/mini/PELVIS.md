# Mini pelvis metal: rear plate, waist bracket, hip arms

**Do not make.** Three things must come first: one real motor of each type measured, vcad's all-clear on its exports, and a review of this drawing. Nothing here has been built or tested; the strength figures are calculated.

Drawing: `pelvis_mech.loon`. Run it with `VCAD_LOON_PATH=<repo root>:<repo root>/body/loon/mini`.

| Part | Made from | Weight |
|---|---|---:|
| Rear plate `pelvis-chassis-folded` | flat 9.525 mm (3/8") 6061-T6 | 369 g |
| Waist bracket `pelvis-yaw-cap-folded` | milled 6061-T6 | 192 g |
| Hip arms `cnc-hip-arm-l`, `-r` | milled 6061-T6 | 289 g each |
| **Together** | | **1,138 g** |

**That is 689 g more than the old drawing (449 g),** and the mass budget now counts it (`../../mass/MASS.md`). The stronger hip arms added 82 g for the pair. Holes in the rear plate took 20 g off.

The first two are no longer folded. They keep their old names because other files import them.

## Why it changed
- **The old parts had no motor holes,** and held the RS06 from the back, where it has none.
- **Folded sheet isn't strong enough for the waist bracket.** My first redraw used 3.2 mm folded sheet. The motor's load peels its tabs off: margin 0.25.
- **A 6.35 mm rear plate and thinner hip arms also failed,** with margins of 0.81 and 0.49.

## Strength
Load: each motor's own peak torque. Margin is yield strength divided by stress. I aim for 1.5.

| Part | Worst single load | Margin | All loads at once | Margin |
|---|---|---:|---|---:|
| Rear plate | hip pitch 36 N.m plus 10 N.m from body weight | 1.9 | roll, pitch and yaw at peak + 510 N | 1.6 |
| Waist bracket | both hip-pitch motors, 72 N.m | 1.6 | same + 500 N down | 1.7 |
| Hip arm | hip yaw 36 N.m | 3.0 | roll, pitch and yaw at peak + 510 N | **1.56** |

- **The hip arm was at 1.15** with all three hip motors at peak. A thicker leg (14.5 mm), a 5 mm rounded inside corner and a lip beside the motor bring it to 1.56 in the worst direction.
- **Fatigue, a rough estimate: about 1.5.** Every step loads the arm from 0 to about 96 MPa. That uses my own guess of the step loads (300 N up, roll 25, pitch 15, yaw 19 N.m) and 97 MPa as 6061's fatigue strength. **Single blocks in sharp corners read up to 204 MPa. If that is real, the arm would crack in time, so the sharp corners get rounded before an arm is ever made.** Crack checks on the first robot: `../../BENCH.md`, section 6.
- **How it was calculated:** a block model with 1.0 to 1.6 mm blocks. The motor is treated as rigid and held only at its screws. The most stressed 30 mm3 is left out, because sharp corners in a block model read too high. Highest stresses including those corners: bracket 274, arm 319 MPa. The arm's is above 6061's 276 MPa yield, in single blocks.
- **Not checked:** fatigue of plate and bracket, and a hard fall onto the pelvis.

## Screws
Assumes friction 0.15 and 2.0 kN of pull per M3 screw. Thread depths are the maker's, not measured.

| Joint | Screws | Load against what it holds |
|---|---|---|
| Hip-roll motor to plate, hip-pitch motor to arm | 8x M3x16 flat head each | 36 N.m; friction holds about 98 |
| Hip arm to hip-roll output | 6x M4x16 in counterbores, 3x 4 mm pins | 36 N.m; friction alone holds about 38 at 3.5 kN per screw, **so the pins are needed** |
| Waist motor to bracket | 9x M3x12 flat head | about 440 N per screw at 72 N.m |
| Bracket to rear plate | 8x M5x16, threads in the plate | about 530 N on the highest screws |

## Order of assembly
1. Both hip-roll motors onto the rear plate, screws from behind.
2. Waist motor into the bracket, screws from above.
3. Bracket onto the plate, M5 from the front.
4. Hip-pitch motor onto the loose hip arm, screws from the inner side.
5. Hip arm onto the hip-roll output, M4 from behind.

A motor can't be changed without undoing the later steps. The order comes from the drawing; nobody has tried it with a tool.

## Room
- **Hip roll -24 to +48 degrees:** the arm and its motor touch nothing on the pelvis, in 6 degree steps. The closest gap is 2 mm, between arm and rear plate.
- **Both legs can't go fully inward together.** At 24 degrees inward one leg crosses the robot's middle.
- **Plugged-in connectors are a guess** (15 x 12 mm, out to 60 mm from the motor's axis). Measure them.
- **The pelvis cover doesn't fit any more.** The hip arms reach 46 mm behind the middle and the cover's outside is at 43.5. With a 3 mm wall and 2 mm of air it has to move back about 8 mm. Covers aren't needed for the first steps.

## Next parts have to respect
- **Thigh frame:** the hip arm's foot ends at y 44.0. In the upper rear quarter its rib reaches in to y 34, so stay within 32 mm of the hip-pitch axis there.
- **Torso:** the waist motor's output is at z 62.75, 2 mm below the bracket's top (z 64.75). The torso needs a hub no wider than the 29.8 mm output disc.
- **The waist motor's own bearing carries the whole upper body,** up to 72 N.m of tilt. The maker gives no rating. If the bench shows play, the waist needs its own bearing.

Not drawn yet: pads for the brake resistors, holes for the covers.

## The exported shapes
vcad 510680c3 can export a wrong shape without a message, and the same file can come out slightly different each time. So each part's shape was written a second time as a plain inside/outside test, and the STL compared with it on a 0.6 x 0.6 x 0.5 mm grid.

- **Result:** no grid point differs by more than 0.12 mm. All four are closed, in one piece, with the expected number of through-holes (29, 18, 15, 15).
- **This holds for these four files only,** kept outside the repo. A new export needs a new check:

```
66a9ca529ac6f1a081a88208a0b0de5a67b12f166a5aaef324e56450c7b703b8  pelvis-chassis-folded.stl
5aced758dbc9edad2e63424f955caa4508e67ea40e31f923a3e59d6f813bbbff  pelvis-yaw-cap-folded.stl
4e9df4a399932df796d80110d4a6654f0f08b9e888c1e1f7c964613f90759879  cnc-hip-arm-l.stl
3585a271ba9d662ca286d2f40ef44302a481e4f6de556622ac889a5af877e333  cnc-hip-arm-r.stl
```
- **The first hip arms had a wall of no thickness inside,** where leg and foot only touched. vcad's team found it; my comparison can't see such a wall. Leg and foot now overlap, and vcad's own check for it finds none in these files. It doesn't find curved ones.
- **The right arm's mesh still has a small flaw:** the hole count comes out at 14.5 instead of 15. All 15 holes are open.
- **No STEP file is usable yet for milling.** The bracket's STEP isn't closed, the hip arms' STEP is a triangle mesh, and the plate's hasn't been compared.
- **Two wrong exports turned up on the way:** a wedge of extra material, and a side wall with a piece missing. Both looked clean by the usual mesh checks. The export also hangs when the arm's back is at x -45.875. vcad has the first.
