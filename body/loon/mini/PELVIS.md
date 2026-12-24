# Mini pelvis metal: rear plate, waist bracket, hip arms

**Do not make.** Three things must come first: one real motor of each type measured, the exports cleared, and a review of this drawing. Nothing here has been built or tested; the strength figures are calculated.

Drawing: `pelvis_mech.loon`. Run it with `VCAD_LOON_PATH=<repo root>:<repo root>/body/loon/mini`.

| Part | Made from | Weight |
|---|---|---:|
| Rear plate `pelvis-chassis-folded` | flat 9.525 mm (3/8") **7075-T6** | 383 g |
| Waist bracket `pelvis-yaw-cap-folded` | milled **7075-T6** | 200 g |
| Hip arms `cnc-hip-arm-l`, `-r` | milled **7075-T651** (coordinator, 2026-12-23), see "Hip arms in 7075" | about 300 g each |
| **Together** | | **about 1,185 g** |

**That is about 710 g more than the old drawing (449 g).** The mass budget (`../../mass/MASS.md`) still has the hip arms in 6061, 22 g less for the pair. The stronger hip arms added 82 g for the pair. Holes in the rear plate took 20 g off.

The first two are no longer folded. They keep their old names because other files import them.

## Why it changed
- **The old parts had no motor holes,** and held the RS06 from the back, where it has none.
- **Folded sheet isn't strong enough for the waist bracket.** My first redraw used 3.2 mm folded sheet. The motor's load peels its tabs off: margin 0.25.
- **A 6.35 mm rear plate and thinner hip arms also failed,** with margins of 0.81 and 0.49.

## Strength
Load: each motor's own peak torque. Margin is yield strength divided by stress. I aim for 1.5.

| Part | Worst single load | Margin | All loads at once | Margin |
|---|---|---:|---|---:|
| Rear plate, in 6061 | hip pitch 36 N.m plus 10 N.m from body weight | 1.9 | roll, pitch and yaw at peak + 510 N | 1.6 |
| Waist bracket, in 6061 | both hip-pitch motors, 72 N.m | 1.6 | same + 500 N down | 1.7 |
| Hip arm, older run in 6061 | hip yaw 36 N.m | 3.0 | roll, pitch and yaw at peak + 510 N | 1.56, **replaced below** |

- **Two raised arms falling at once: that's why plate and bracket are 7075 now.** 180 N.m on both shoulders puts up to 149 N.m on the waist in the simulation, not the 72 used above. **With lymb's newer 199 N.m it's about 165, and the 7075 margins below drop to about 1.35 and 1.3.** That case is forbidden: one raised arm at a time. Same shapes, same drawing:

| Part | Load | 6061-T6 | 7075-T6 |
|---|---|---:|---:|
| Waist bracket | 150 N.m front to back | **0.83, it bends** | 1.5 |
| Rear plate | about 117 N.m front to back, what's left lower down (by hand) | **0.80, it bends** | 1.45 |

**Our goal is 1.5. The rear plate's 1.45 is accepted for the first robot** (coordinator, 2026-12-23).

- One arm alone gives up to about 97 N.m at the waist (scaled to lymb's 199 N.m at the shoulder); 6061 would have held that.
- **The hip arm was at 1.15** with all three hip motors at peak. A thicker leg (14.5 mm), a 5 mm rounded inside corner and a lip beside the motor bring it to 1.56, but only two of the eight load directions had been run. The worst one gives 1.46.
- **Fatigue in 6061, a rough estimate: about 1.5** (7075: see below). Every step loads the arm from 0 to about 96 MPa. That uses my own guess of the step loads (300 N up, roll 25, pitch 15, yaw 19 N.m) and 97 MPa as 6061's fatigue strength. **Single blocks read up to 234 MPa. They sit at the rim of the rear upper motor screw's hole, not in a corner.** The calculation holds the metal rigidly there, so it reads too high, but it can't say by how much. Crack checks on the first robot: `../../BENCH.md`, section 8.
- **How it was calculated:** a block model with 1.0 to 1.6 mm blocks. The motor is treated as rigid and held only at its screws. The most stressed 30 mm3 is left out, because sharp corners in a block model read too high. Highest stresses including those corners: bracket 274, arm 319 MPa. The arm's is above 6061's 276 MPa yield, in single blocks.
- **Not checked:** fatigue of plate and bracket, and a hard fall onto the pelvis.

### Hip arms in 7075
Calculated on 23 December, not tested. Same shape as before, only the material changes. Arm, motor disc and screws are separate parts in this sum, and the arm may lift off. Load: all three hip motors at 36 N.m plus 510 N up, all eight sign combinations, the worst two again with 0.96 and 0.72 mm blocks.

**Out of date, both the table and the fatigue figure below.** They're for 36 N.m per motor and from the old averaging, which made margins look too good. What counts is **1.47 at 207 N.m** for the new hip arm, below the goal of 1.5, so it's being changed: [`SHEET.md`](SHEET.md).

| Finest blocks, worst direction | 6061-T6, 276 MPa | 7075-T651, 435 MPa |
|---|---:|---:|
| At the joint with the motor, no tightening | 1.98 | 3.1 |
| At the joint, low end of the tightening | 1.93 | 3.0 |
| **Whole arm, no tightening** | **1.46** | **2.3** |
| Whole arm, low end of the tightening | 1.53 | 2.4 |

- **The lowest spot is where the leg meets the foot,** beside the hip-pitch motor.
- **Softer motor disc** (4.7 mm thick, held only at its rim): 1.82 instead of 1.88 at the joint with 0.96 mm blocks. No real change.
- **The plate's certificate comes with the parts:** 7075-T651, yield at least 435 MPa. Plate over 25.4 and up to 50.8 mm is guaranteed to 462 ([Gould Alloys](https://gouldalloys.com/resources/data-sheets/view/Aluminium-Alloy-QQ-A-25012-T651-Plate_221), read 2026-12-23).
- **How the arm lies in the plate, goes on the shop drawing:** cut from 31.75 mm (1 1/4") plate. **The plate's thickness runs across the robot (y), the rolling direction runs up and down (z).** 7075 is weakest across its thickness. The highest pull that way is about 35 MPa at full load, away from the motor's screws, against 60 up and down. No guaranteed figure for that direction was found.
- **Shop drawing too:** keep the 5 mm radius between leg and foot, smooth, no tool marks across it. 7075 forgives notches less than 6061.
- **Marking:** every file and order line says 7075, for example `cnc-hip-arm-l_7075-T651`. The shop marks each part "7075" with a paint pen on the leg's flat back, no stamping or scratching. A part without the mark isn't fitted.
- **Fatigue, by hand: about 1.6. Out of date:** it comes from the same old stress as the table above. Open until it's calculated again. 159 MPa is 7075's usual handbook value at 500 million cycles, typical, not guaranteed; 30 % is taken off for the milled surface and scatter. Each step is counted as 0 to about 115 MPa: 0.6 times the worst full-load stress, from my own guess of the step loads (300 N up, roll 25, pitch 15, yaw 19 N.m). The crack checks in [`BENCH.md`](../../BENCH.md), section 8, stay.

## Screws
Assumes friction 0.15 and 2.0 kN of pull per M3 screw. Thread depths are the maker's, not measured.

| Joint | Screws | Load against what it holds |
|---|---|---|
| Hip-roll motor to plate, hip-pitch motor to arm | 8x M3x16 flat head each | 36 N.m; friction holds about 98 |
| Hip arm to hip-roll output | 6x M4x16 **class 12.9, 2 N.m, dry,** in counterbores. **3x 4 mm pins, required.** Never longer than 16: 4.5 mm goes into the motor, its disc is 4.7 thick | up to 39 N.m of twist. Friction holds about 27 at 2 N.m of tightening, 7 with none, **so the pins are needed:** about 1.3 kN each with no friction at all, fine by hand. Worst screw about 1.0 kN from the load. Thread in the motor about 2.4 if it's 6061-T6 and 4.5 mm carry, **not known yet** ([`RS06.md`](../../measure/RS06.md), lines 1, 2, 4 and 14) |
| Waist motor to bracket | 9x M3x12 flat head | about 440 N per screw at 72 N.m, 920 at 150 |
| Bracket to rear plate | 8x M5x16, threads in the plate | about 530 N on the highest screws |

## Order of assembly
1. Both hip-roll motors onto the rear plate, screws from behind.
2. Waist motor into the bracket, screws from above.
3. Bracket onto the plate, M5 from the front.
4. Hip-pitch motor onto the loose hip arm, screws from the inner side.
5. Hip arm (marked 7075) onto the hip-roll output: three 4 mm pins, then six M4x16 class 12.9 from behind, 2 N.m, dry, crosswise.

A motor can't be changed without undoing the later steps. The order comes from the drawing; nobody has tried it with a tool.

## Room
- **Hip roll -24 to +48 degrees:** the arm and its motor touch nothing on the pelvis, in 6 degree steps. The closest gap is 2 mm, between arm and rear plate.
- **Both legs can't go fully inward together.** At 24 degrees inward one leg crosses the robot's middle.
- **Plugged-in connectors are a guess** (15 x 12 mm, out to 60 mm from the motor's axis). Measure them.
- **The pelvis cover doesn't fit any more.** The hip arms reach 46 mm behind the middle and the cover's outside is at 43.5. With a 3 mm wall and 2 mm of air it has to move back about 8 mm. Covers aren't needed for the first steps.

## Next parts have to respect
- **Thigh frame:** the hip arm's foot ends at y 44.0. In the upper rear quarter its rib reaches in to y 34, so stay within 32 mm of the hip-pitch axis there.
- **Torso:** the waist motor's output is at z 62.75, 2 mm below the bracket's top (z 64.75). The torso needs a hub no wider than the 29.8 mm output disc.
- **The next line is about the old waist.** Once the new chest and hips are built, the 70 x 86 mm bearing at the waist takes this load instead of the motor's. The rule of one raised arm at a time stays until that bearing is calculated with its data sheet.
- **The waist motor's own bearing carries the whole upper body,** up to about 165 N.m of tilt when two raised arms fall (scaled, see above). The maker gives no rating; estimate in [`CHEST.md`](CHEST.md).

Not drawn yet: pads for the brake resistors, holes for the covers.

## The exported shapes
Each exported file is checked on its own before use. Each part's shape was written a second time as a plain inside/outside test, and the STL compared with it on a 0.6 x 0.6 x 0.5 mm grid.

- **Result:** no grid point differs by more than 0.12 mm. All four are closed, in one piece, with the expected number of through-holes (29, 18, 15, 15).
- **This holds for these four files only,** kept outside the repo. A new export needs a new check:

```
66a9ca529ac6f1a081a88208a0b0de5a67b12f166a5aaef324e56450c7b703b8  pelvis-chassis-folded.stl
5aced758dbc9edad2e63424f955caa4508e67ea40e31f923a3e59d6f813bbbff  pelvis-yaw-cap-folded.stl
4e9df4a399932df796d80110d4a6654f0f08b9e888c1e1f7c964613f90759879  cnc-hip-arm-l.stl
3585a271ba9d662ca286d2f40ef44302a481e4f6de556622ac889a5af877e333  cnc-hip-arm-r.stl
```
- **Leg and foot of the hip arm overlap by 5 mm** so that they are one solid. Bodies that only touch aren't joined.
- **The right arm's mesh still has a small flaw:** the hole count comes out at 14.5 instead of 15. All 15 holes are open.
- **No STEP file is usable yet for milling.** The bracket's STEP isn't closed, the hip arms' STEP is a triangle mesh, and the plate's hasn't been compared.
