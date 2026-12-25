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

## New pelvis: two halves and a cage, draft
Drawing: `pelvis_halves.loon`, run like the other one. The old plate and bracket stay below until this one is approved.

**Do not make. Calculated and simulated only, all on a 2 mm grid unless it says otherwise.** It replaces the rear plate and the waist bracket below. Load: falls on the hoist with 100 mm slack, soft aluminum bars at hip forward/back and sideways, both legs loaded at the same moment, plus the waist's 264 N.m both ways on top.

- **Two parts, three pieces:** `pelvis-half` is made twice, the right one is the same part turned half round. `waist-cage` once. **Weight: 299 g per half, 263 g the cage, 861 g together** (from the exported files).
- **Shape:** a ring in front of the hip-pitch motor and a tube round it. Tongues at 225 and 315 degrees join the halves, 2x M4 flat head each. The cage round the waist motor stands on top: ten posts, eight M4x16 class 12.9 (7 mm of thread) and two 4 mm pins with a pull-out thread per half. 4 instead of 5 mm, there's more metal round them.
- **The motor goes into its half from the robot's middle,** its lugs run in channels. The earlier plan had the joint at the bottom, inside the motor's outline: the motor couldn't have been put in.
- **Milled from 7075, with a reason:** ring, tube and the foot for the waist are one closed shape round the motor. Folded sheet can't carry the tilt of the hip motor in the room under the cover.

| Case, 264 N.m on top of every fall, pins not counted | Halves | Cage | Worst waist screw | Worst ring screw |
|---|---:|---:|---:|---:|
| all screws tight, halves as now drawn, with the hidden cable (1 mm grid, compared with the old shape) | 1.7 | **1.50** | 3.9 kN | 3.2 kN |
| worst waist screw loose, before the waist joint was redrawn | 2.2 | 1.45 | 4.6 kN | 3.6 kN |

  **Falls as they really came,** hardest bars and a heavy head included, calculated with a sharp corner and an 8 mm flange, so a bit low for the cage: halves 2.8, cage 2.3. Worst waist screw loose: 2.6 and 1.8. The waist's stop itself saw up to 315 N.m there.
- **2 mm grid only.** A 1 mm run wasn't finished.
- **The cage's flange is 9 mm, with a 3 mm radius where each post meets it. The radius is a must:** without it, at 8 mm, the margin was 1.45. The flat seats for the M4 heads cut into the radius, that's why it's 9 and not 8.
- **What could come off later:** the halves are well above 1.5 everywhere. Nothing gets thinner now.

- **M3 into the motor's housing: the housing's metal isn't known.** By hand, by the pull on the worst screw:

  | Pull on the worst screw | thread in 6061 | in weak cast aluminum |
  |---|---:|---:|
  | 2.3 kN, highest in the recorded falls as they really came | 2.3 | **1.5** |
  | 2.8 kN, the same with the worst waist screw loose | 1.9 | **1.2** |
  | 3.2 kN, the strict case with 264 on top | 1.7 | **1.1** |
  | 3.6 kN, strict and one waist screw loose | 1.45 | **0.95** |

- **Screws:** M3x10 flat head class 12.9, 1.2 N.m, medium threadlocker, a paint mark on all six. The two lowest holes stay empty on purpose.
- **A loose ring screw found:** screws and threads get checked before the next session. If one came loose in a fall, all of that ring's screws are changed.
- **Any ring screw missing, or a bar at the forward/back stop missing: no session.**
- **Forward/back stop:** two bars side by side in each, 4 mm round, 16 long. The pockets are 6.2 and 4.4 deep, so the nose meets both together. They lie open upward, the hip arm keeps them in.
- **Heat:** the pitch motor sits under a closed cover. By hand 35 to 40 degrees above the room in long walking, a rough guess. **On the list for the first sessions: read the motor's own temperature.**
- **If the ring's joint opens for a moment in a hard fall:** the ring's bore sits close round the motor's own fixed ring, 52 mm wide and 1.5 high. The hardest sideways force was 3.35 kN, about 54 MPa there (by hand), even if the screws held nothing sideways. Bore it after measuring the real motors: their ring plus 0.02 to 0.04.
- **Stop bridge:** both stops are the ends of one bridge over the cable, 31 to 149 degrees, the hip arm's nose at 235 when standing. It stands on a wall outside the cable, which goes on 20 degrees in front of each stop. 1.5 with the hardest load on the bars (0.6 mm grid, worst 5 mm3).
- **Changing a hip-pitch motor,** tried on the drawing with the tools as solid shapes (3 mm key with a 20 mm short leg, pin puller 7 mm across, 2.5 mm driver with a 20 mm handle):
  1. Robot on the hoist, power off, covers off. Hold the leg, take out the six M4 of the hip arm, take the leg away. Plate off, 2x M2, push the cable's coil small and take it out. Pull both plugs.
  2. Take out the four M4 on that half of the cage. The key swings 85 degrees at least, 60 are needed. Pull the two pins.
  3. Take out the four M4 of the tongues, from outside.
  4. Slide the half out sideways with its motor. Cage, waist motor and the other half stay. **Nobody touches the other leg meanwhile.**
  5. On the bench: six M3, motor out towards the middle. New screws, new threadlocker, paint marks.
- **Hip cover:** `pelvis_cover.loon`, front and rear shell, printed in ASA, 34 g each. **Do not print yet:** first the real motors get measured. Wall 1.8 mm, about 1.5 in two small spots of the front shell. Two M3x8 flat heads per shell, one on each side, from below into the threads of the pelvis halves; nothing shows from the front or the side. Where the shells meet, tongues hold them at the top. The shape is the approved one, nowhere more than 0.04 mm further out. About 0.5 mm of air to the metal and the motors, except at the screw pads, which sit on it. Both exported files are closed and match the drawing to 0.25 mm.
- **Exported files, compared with the drawing:** half 106,559 mm3, cage 93,770, outer clamping ring 3,217. All closed, nowhere more than 0.19 mm apart. **No exact STEP yet, so do not order.**
- **Open:** the housing's metal (measuring list, RS06, lines 16 and 17), the exact STEP files. The waist saw up to 315 N.m in the falls, its stop is worked out for 264.

## Waist joint
**Do not make yet,** same reasons. Drawings: cage and outer clamping ring in `pelvis_halves.loon`, hub and inner clamping ring in `chest_sheet.loon`.

- **Shape:** the hub stands on the waist motor's disc and carries the bearing's inner ring. The outer ring sits in the cage. Bearing 70 x 86 x 8 crossed roller, z 65.6 to 73.6. The motor sits 2 mm lower than before, its back in a round step in the pelvis halves.
- **Weight:** hub 162 g, inner clamping ring 10 g, outer 9 g, bearing 108 g.
- **Margin:** hub 5.5 (1 mm grid), cage 1.50 with plug notches and stop blocks (2 mm grid).
- **Stop at 45 degrees each way:** two noses on the hub meet two blocks on the cage, metal on metal. By hand 2.2 at 264 N.m.
- **Screws:** hub to motor 6x M4x14 class 12.9 and three 4 mm pins. Inner ring 10x M3x8, outer ring 12x M2.5x8, all flat head.
- **Motor plugs:** a notch 17 wide in the cage's flange, front and back.
- **Order:** on the bench the outer clamping ring goes onto the hub first, then the bearing, then the inner clamping ring. The hub goes into the cage from above, hub screws, then the outer ring's screws. Turn the hub to reach those under its noses. The deck goes on last.

## Waist cover
Drawing: `waist_cover.loon`. **Do not print yet.** The oval Cam picked. One ring, it stands still while the chest turns above it.

- **Shape:** 100 wide, 105.8 deep, wall 1.8, lower edge rounded.
- **Weight:** 45 g in ASA.
- **No screws:** four catches click into the cage's windows left and right. Press front and rear together to put it on or take it off, while the deck is off.
- **Margin:** the cage gets no new holes, it stays at 1.50.
- **Leg cables:** a flat strip in front and one behind, between cage and cover, 0.7 of air outside. For them there's a notch inside the hip cover's top edge and a bevel at the lower edge of both chest uprights. Neither shows.

## Hip cable
Drawing: `pelvis_halves.loon` (ring, bridge, `cable-plate`), `hip_arm.loon` (notch in the hub). Nothing shows from outside.

- **Strip:** four wires side by side, tied flat, 1.8 thick, 4.4 wide. Two 16 AWG for power, thin-walled M22759/32-16 (1.73 mm, 150 C, same gauge as the rest of the leg). Two 26 AWG of the same kind for CAN, on top of each other.
- **Way:** from the pitch motor's plug, front on the left leg and rear on the right, along the motor, out over the ring, coiled in front of the motor, through the notch in the hip arm's hub, over the bridge, round the arm's disc to the rear, down to the roll motor's upper plug. The leg's own cable starts in that plug.
- **Coil:** 494 mm between way out and notch, 10 more or less is fine. 2.5 turns at one end of the swing, 3 at the other. From the way out it first runs down under the motor, on both legs.
- **Calculated for the whole swing and 3 degrees past each end:** the layers always fit between hub and wall, bends 20 mm or more. At the way out 8 mm, in the notch 6, those don't move.
- **Plate:** 0.6 mm ASA over the coil, 2x M2x5 flat head.
- **Changing the strip:** covers off, both plugs off, leg off (6x M4), plate off. Push the coil small, take it out through the bridge's opening. New one: [ASSEMBLY.md](ASSEMBLY.md), section 5.

## New hip arm
Drawing: `hip_arm.loon`, parts `hip-arm-l` and `-r`. It replaces `cnc-hip-arm-l/r` of `pelvis_mech.loon`. **Do not make yet:** the exact STEP file is missing and nobody has measured a real motor.

- **325 g each** (115.6 cm3), one piece, milled 7075-T651. The 10.5 mm step to the pitch motor's disc is part of it, no loose ring.
- **Why milled:** it turns a corner between two motors at a right angle, with 12 mm of room in front of the lower one. Folded it needs 8 mm of steel and weighs about twice as much.
- **Margin 1.50** against yielding, calculated on the drawing's own shape, 1 mm grid, with the simulated hoist falls. The worst spot is behind the plate, above the roll motor. **The 11 mm rounding there must be made as drawn.**
- **Stops:** the nose for forward/back has 1.7 where the bars press, the slot for sideways 2.0 (0.5 mm grid, worst 5 mm3, 172 N.m).
- **Screws:** pitch motor 6x M4x16 class 12.9 from outside and three 4 mm pins, worst screw about 3.8 kN by hand. Roll motor 8x M3x16 flat head from the front, about 1.2 kN.
- **Air over the whole swing, 50 back to 120 forward:** 0.5 mm to the pelvis half's bridge and the cable's plate, 1.4 to the cover. The nose ends at 31.5 mm from the axis, longer it hits the cover's bottom edge.
- **Both exported STL files match the drawing:** nowhere more than 0.01 mm apart.

### Hip arm covers
Drawing: `hip_arm_cover.loon`. **Do not print yet.** Outer and inner piece, left and right mirrored.
- **Shape:** the approved one, wall 1.8. Beside the roll motor up to 1.4 mm flatter, the upper thigh swings past there. Open underneath, where the thigh's metal passes, and towards the pelvis.
- **Seam:** straight down the back, in line with the leg top's inner edge.
- **Weight:** 57 g per leg in ASA.
- **Screws:** outer piece one M2.5x16 from behind and one M2.5x8 from the front, inner piece one M2.5x8 from the front and two hidden tongues. All flat head, into threads 7 deep in the hip arm. The front ones sit behind the thigh's front cover. The one behind shows, flush.
- **Margin of the hip arm with these threads:** 1.50.
- **Order:** outer piece from outside, inner piece from between the legs with the leg swung out at least 20 degrees, then the thigh's covers.
- **Air:** 0.5 to the metal it sits on, 0.2 in one corner, 0.8 to the upper thigh from 24 in to 46 out, 1.0 to the thigh covers, 0.8 to the pelvis cover from 50 back to 120 forward.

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

**Out of date, both the table and the fatigue figure below.** They're for 36 N.m per motor and from the old averaging, which made margins look too good. What counts is **1.56 at 207 N.m** for the new hip arm: [`SHEET.md`](SHEET.md).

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

Not drawn yet: pads for the brake resistors.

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
