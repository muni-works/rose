# Mini leg metal: hip-pitch motor to foot

**Do not make.** First measure one real motor of each type, review this drawing, and measure every exported file against it. Nothing here has been built or tested; the strength figures are calculated.

Drawing: `leg_mech.loon`. Run it with `VCAD_LOON_PATH=<repo root>:<repo root>/body/loon/mini`. The hip arms and everything above them: [`PELVIS.md`](PELVIS.md).

| Part, per leg | Made from | Weight |
|---|---|---:|
| Upper thigh `cnc-thigh-upper` | milled 7075-T6 | 225 g |
| Lower thigh `cnc-thigh-lower` | milled 7075-T6 | 413 g |
| Shin `cnc-shin` | milled 7075-T6 | 439 g |
| Two cranks `cnc-crank-1`, `-2` | 5 mm 7075-T6 | 30 g |
| Ankle cross `ankle-cross` | milled 7075-T6 | 51 g |
| Two foot lugs `foot-lug` | milled 6061-T6 | 78 g |
| Foot plate `foot-plate` | 6 mm 6061-T6 | 121 g |
| Two rod sleeves, one long and two short pins | steel | about 65 g |
| **Metal, one leg** | | **about 1,420 g** |

Motors per leg: RS06 at hip pitch, hip yaw and knee, two RS00 at the ankle. Hip roll is a third RS06 pair in the pelvis, so the robot has eight RS06.

## How it works
- **Upper thigh:** hangs on the hip-pitch output beside the leg, goes under that motor and holds the hip-yaw output from above.
- **Lower thigh:** a ring holds the hip-yaw motor by its front, two posts go down past it to the knee motor's ring. That motor turns with the lower thigh.
- **Shin:** bolts to the knee output and carries both ankle motors on one plate. Two cheeks at its end hold the ankle's pitch pin.
- **Ankle:** a cross with a pin each way. Two cranks (28 and 32 mm) push the rear lug of the foot through two rods. Both the same way is pitch, against each other is roll.

## Range
| Joint | Range | Stopped by |
|---|---|---|
| Hip pitch | 95 forward, 50 back | metal: upper thigh on the hip arm |
| Hip yaw | 45 each way | **software only** |
| Knee | 0 to 124. **New design, not drawn yet: 0 to 107 by the program, stop starts at 110.5** | metal: shin plate on two blocks of the knee ring. New: soft aluminum bars in pockets |
| Ankle pitch | 45 toes up, 35 toes down. **New design, not drawn yet: 41 up, 25 down, the program ends 3.5 before** | metal: lugs under the shin's bridge. New: soft aluminum bars toes up, a longer rear lug toes down |
| Ankle roll | 20 each way | **software only** |

**Pitch and roll of the ankle can't both be at their end.** With the toes up 45 degrees the rods touch at 6 degrees of roll, at 30 up they collide at 20 degrees of roll, and at 25 down one rod comes near the lower ankle motor at 20 degrees outward. The software has to limit both together.

**New knee and ankle stops, to go into the drawing:**
- **The strength figures come from separate calculation models, not from this drawing.** Before a part's strength counts as final, its drawing is compared with that model: outline, wall and rib thickness, holes, pockets and inside corners. Where they differ by more than 0.2 mm, the calculation is run again with the drawing's shape. Not done yet for any leg part.
- At least 4 mm of metal all round and under each pocket for a bar, **measured in the exported file**, not only in the drawing. The hardest bar presses with 7.2 kN on 23.8 mm2, 303 MPa. The first dent can start at 1.44 times that, the metal round the pocket gives way at 2.7 times (by hand). In the fine calculation the foot's pockets are at 1.37 and everything else at 1.53 or more.
- **Ankle, toes up:** two bars, 20 mm to each side of the middle (it was 22, too close to the edges), pockets 5 deep in shin and foot part, shin's bridge 14 thick and out to 27 mm on the outside. Pocket in the shin on a fine round grid with the hardest bar: 1.7 over the worst 5 mm3, 1.3 over the worst 1. Rest of the shin at least 1.9 (1 mm grid, coarse).
- **Ankle, toes down:** the rear lug ends 35 mm behind the pin and has its top as an arc round the tilt pin, 28 wide. The bridge gets a matching shallow groove, so the force always goes through the tilt pin. At 184 N.m the lug has at least 1.8 straight and 1.6 tilted 20 degrees (0.5 mm grid), the shin at least 1.7 (coarse), 1.5 if one cheek takes more.
- **The bridge may reach 20 mm behind the pin only in the middle, 22 mm to each side.** Wider, the inner rod hits it with the toes up.
- **Foot part with the bars at 20: to be calculated again.**
- No wire behind the knee between the thigh and calf covers.
- **Bars, two lengths, 5.5 mm stock, 11 per leg.** Seven of 16: two in the pelvis half, two in the hip arm, the knee's rear pocket, two in the shin's bridge. Four of 14: the knee's front pocket, the pocket in its nose, two in the foot. Never swap them. A 16 at the ankle side starts the stop about 6 degrees early, at 11, and the foot hits it while walking. A 14 at the hip starts it about 4 degrees late. The 14 has a coloured band at its free end. **After fitting, measure: 11 mm sticks out for a 16, 9 for a 14.**
- **A squashed bar gets thicker,** by hand 5.5 to about 6.6 mm at 25 % shorter. In the simulated falls they get at most 13 % shorter (knee, 2.3 degrees), so about 6.1 thick. **At least 0.7 mm free all round the free part, at every place,** measured in the exported file. That's enough for the full 6.6.
- **Stop at hip forward/back, leg turned 45 either way and tilted 24 in to 48 out:** nothing on the thigh comes closer than 27 mm (simulated shapes, not measured).
- **Weight that could still come off, nothing cut now,** guesses per robot: pelvis halves 100 g, chest deck 100, lower thigh round the knee motor 100, shin 80, foot plate 50. The chest deck first: it gets drawn at the thickness it needs.
- **Weights in the simulation from 24 December:** 27.26 kg in all, with the current arms, head, thicker thighs, hip spacers and the new pelvis. Nothing weighed.
- **Hip arm:** drawn, see [`PELVIS.md`](PELVIS.md), "New hip arm".
- **Upper thigh with a solid turn stop:** drawn, see "New upper thigh". The falls gave up to 397 at the turn stop. **The block on the lower thigh's ring:** 30 mm long, from 33 to 47 mm out, 10 high, corners rounded with 3, two per leg, about 12 g each, with a way through for the motor screw under it. 1.73 at 400 N.m (0.5 mm grid, pressed evenly over the contact). A block of 16 x 9.5 x 10, enough by hand, only had 1.1 to 1.2. The rare hits near 400 are real leg positions: squatting on one planted foot, leg turned 46 degrees.
- **Steps instead of spacers:** the RS06's output disc stands 1.5 mm out of its housing. The room to the plate is filled by a step milled on the part itself, no loose rings. The screw heads sit deeper, so the screws stay short and the joint stays at the disc.
- **Ankle rod: sized for 2.7 kN.** 96 falls on the hoist gave 2.57 at most, 2.52 with the new weights, with the give of crank, rod and foot part and an almost rigid gearbox.
- **Rod end M5: its thread is too weak on paper,** 1.2 with a friction of 0.10 in the ball. **M6 it is,** 1.75. The calf gets 0.9 mm wider for it.
- **Ankle motors, open risk, accepted for the first robot on the hoist only:** a hard fall may break an ankle motor's gearbox. The three hard falls that were repeated gave 38 to 42 N.m, its peak is 14. Check play and noise after every hard fall. To be settled before any fall without the hoist. The way back is a rod with disc springs (1.15 to 1.3 kN, 25 to 28 N.m, foot end 5 mm wider per side).
- **Knee stop from 110.5 degrees, simulated with 720 falls on the hoist (100 mm slack) and 720 free,** bars of normal hardness, nothing measured:

| | Highest torque | Energy | Knee ends at |
|---|---:|---:|---:|
| stumbling, before the strap holds | 359 N.m | 13.1 J | 113.3 |
| on the hoist, strap holding | 323 N.m | 5.4 J | 112.0 |
| free fall | 371 N.m | 15.4 J | 113.8 |

- **The parts are still calculated with the higher loads, 408 and 475 N.m.** The lower value with the strap lowers nothing.

## New upper thigh
Drawing: `thigh_upper.loon`, parts `thigh-upper-l` and `-r`. It replaces `cnc-thigh-upper` of `leg_mech.loon`. **Do not make yet:** the exact STEP file is missing and nobody has measured a real motor.

- **297 g each** (105.9 cm3), one piece, milled 7075-T651. The two steps to the motors' discs are part of it, about 50 g, no loose rings.
- **Shape:** front plate 12 thick, lower plate 10, 8 under the roll motor. It stays inside the cover's room.
- **Margin 1.51** against yielding, calculated on the drawing's own shape, 1 mm grid, simulated hoist falls. With the turn stop pressing at 400 N.m: 1.85. Nose for the sideways bars: 2.3 (0.5 mm grid, worst 5 mm3).
- **Screws:** 6x M4x16 class 12.9 and three 4 mm pins at each of the two motors. The lower six go in first, the roll motor covers them.
- **Air:** 1.0 mm to the hip arm from 24 in to 46 out, 0.5 to the lower thigh until the turn stop meets at 45 degrees.
- **Both exported STL files match the drawing:** nowhere more than 0.1 mm apart.

## New lower thigh
Drawing: `thigh_lower.loon`, parts `thigh-l` and `thigh-r`. It replaces `cnc-thigh-lower` of `leg_mech.loon`. **Do not make yet:** the exact STEP file is missing and nobody has measured a real motor.

- **514 g each** (183.0 cm3), one piece, milled 7075-T651. It has to be milled: posts, ring and plate are one closed shape in the room between motor and cover.
- **The exported STL files of both sides match the drawing** (24 December 2026): nowhere more than 0.03 mm apart.
- **Strength, calculated on the drawing's own shape, 1 mm grid, against yielding: 1.50** at the rear post under the ring, **1.62** at the plate round the knee motor. Loads: the simulated falls, and the knee stop at 408 and 475 N.m. The separate model before it had 1.54 and 1.56.
- **Two roundings carry this and must be made as drawn:** 5 mm between the plate and its rim, 12 mm where the posts meet the ring.
- **Screws:** 8x M3x14 flat head per motor, about 6 mm into the motor. The heads at the knee sit 3 mm deep. (M3x10 stood here before, that's too short.)
- Two feet on the inner side for the knee stop's bars.
- **The hip-turn motor goes in from the outside of the leg,** 2 mm low, then up. The rim under it is 1 to 1.5 mm lower than before, otherwise its centring ring didn't pass.
- **Turn stop:** two blocks on the ring, 30 x 15 x 10, from 30 to 45 out, about 8 g each. 45 degrees of turn each way. 1.73 at 400 N.m (0.75 mm grid, block and ring only).

## New shin
Drawing: `shin.loon`, parts `shin-l` and `shin-r`. It replaces `cnc-shin` of `leg_mech.loon`. **Do not make yet:** the exact STEP file is missing and nobody has measured a real motor.

- **559 g each** (198.9 cm3), one piece, milled 7075-T651. It has to be milled: only 10.5 mm of depth is free beside the knee motor, a folded sheet can't carry the sideways force there.
- **The exported STL files of both sides match the drawing** (24 December 2026): nowhere more than 0.04 mm apart.
- **Strength, calculated on the drawing's own shape, 2 mm grid, against yielding, for 95 simulated falls on a hoist with 100 mm of slack:** 72 have a margin of 1.5 or more, 19 lie between 1 and 1.5. **In 4 it bends:** 0.71 in the hardest, then 0.91 to 0.93, at the front of the neck under the knee. The shin is a part that gets swapped after a fall like that.
- **Screws:** knee 6x M4x16 and three 4 mm pins. Upper ankle motor 3x M3x14 in 12.9, about 1.5 by hand; a fourth one would weaken the neck. Lower ankle motor 4x M3x14, never longer.
- **On the inside of the leg the metal fills the groove between knee and calf.** The cover goes over it.
- Air: at least 1.2 mm to the ankle rods, 1 mm to both ankle motors. The metal clears the lower thigh from 0 to 110 degrees, checked every 5 degrees.

### Leg cable, from the hip arm down to the ankle
Drawing: `leg_cables.loon`, four small clips per leg, right leg mirrored. **Do not print yet.**
- **Cable:** four wires flat side by side, 6.8 wide, 2.2 thick. Both numbers stand at the top of the file, the clips follow them. The covers' openings don't.
- **Way:** behind the hip-roll motor, under the hip arm cover's bottom edge, along the lower thigh's ring to its rear outer side, down between the ring and the cover (1.6 mm of air there), past the hip-turn motor, over the knee motor's rear edge, across the middle of the knee, down through a notch in the calf cover's inner ring, behind the upper ankle motor.
- **Clips:** 2 g of ASA per leg. Three sit on the round rear end of a motor with a 2.5 wide cable tie: hip roll on top, knee 40 degrees forward of the top, upper ankle motor 35 degrees behind the top. The fourth is held on the lower thigh's ring by one M2.5x6 flat head.
- **Free length between clips:** 102 at the hip, 85 at the knee.
- **Room, calculated for all of roll and turn and all of the knee:** at least 1.2 mm from cable to parts, bends of 7.7 mm or more. Thickness of a single wire, not the width of all four.
- **No cable shows from outside** on this stretch.

### Thigh covers
Drawing: `thigh_cover.loon`. **Do not print yet.** Upper and lower cover, each a front and a rear half, left and right mirrored. The seam at z -184 is where the leg turns.
- **Shape:** wall 1.8, 1.4 on a short strip at the inner front corner. The slope behind the knee is 44 degrees. The lower halves carry the roll between the knee's two discs, r 48.5. It stands still with the thigh.
- **Weight:** 117 g per leg in ASA, the roll included.
- **Screws:** all on the inside of the leg, M2.5 flat head, into threads in the metal. Upper 2x 14 long, lower 3x 8 long. Hidden tongues on the outside, and two pins on the upper front half.
- **Margin of the metal with these threads:** upper thigh 1.51, lower thigh 1.50, both unchanged. No thread in the rear post, where the lower thigh is stressed most.
- **Air:** 0.5 to the metal they sit on, 1.3 to the calf cover with the knee fully bent.

### Calf and knee cover
Drawing: `shin_cover.loon`. **Do not print yet.** Front and rear half, left and right mirrored.
- **Knee:** B2, a flat disc on each side, r 49.85, they turn with the calf. In front the calf ends in a shallower bow than in the picture, the deep one would run out to nothing. On the inside of the leg a 7 mm groove stays beside the roll: metal of thigh and shin passes there.
- **Shape:** one even curve from calf to ankle, 90 wide and 90 deep at most. Wall 1.8, 1.2 on a short strip beside the lower ankle motor. Along the lower edge 1.4, 1.15 in front and on the inner side, and 0.8 in the groove that holds the ankle sleeve.
- **Weight:** 131 g per leg in ASA, the discs included.
- **Screws:** six M2.5x8 flat head per leg, all on the inside of the leg, into threads 7 deep in the shin. On the outside a hidden tongue holds the halves together.
- **Margin of the shin at these threads:** 1.2 by hand, with three times the highest stress of the simulated falls there. They sit where the shin is least stressed. The two in the hub weren't calculated.
- **Order:** calf rear, lower thigh rear, calf front, then lower thigh front with the knee bent 90 degrees or more.
- **Air:** 1.6 mm to rods and rod ends, 0.5 round the lower motor's edge, which moves with the cover.

## New ankle
Drawing: `ankle.loon`. It replaces the cranks, rods, cross, foot lugs and foot plate of `leg_mech.loon`, and fits `shin.loon`. **Do not make yet:** the exact STEP files are missing and nobody has measured a real motor.

| Part, per leg | Made from | Weight | Lowest margin |
|---|---|---:|---:|
| Foot `foot-l`, `-r` | milled 7075-T651, one piece | 294 g | 1.51, plate in front of the two slopes, both toe bars at 6 kN each |
| Crank 1 `crank-1-l`, `-r` | 7075-T651 | 18 g | 1.46 |
| Crank 2 `crank-2-l`, `-r` | 7075-T651 | 17 g | 1.43 |
| Cross `cross` | 7075-T651 | 32 g | by hand: its 8 mm pin 1.9 if hardened |
| Rods `rod-1`, `rod-2` | 8 mm round 7075 | 12 + 4 g | by hand: 3.5 |
| Two pins `rod-pin` | turned 42CrMo4 +QT, 900 yield | 16 g | by hand: 2.3 |

- Margins are against yielding (7075: 435 MPa), calculated on the drawing's own shape, foot on a 1 or 1.5 mm grid, cranks on 0.5. Rods and cranks at 2.7 kN; the simulated falls gave 2.57, there the cranks have 1.50 or more.
- **The exported STL files of all parts match the drawing** (24 December 2026): nowhere more than 0.01 mm apart.
- **Why the foot is milled in one piece:** the lugs' screws were the weakest spot of the two-piece foot. The round corners must be made as drawn, above all the 14 mm in front of the slopes.
- Range 41 up, 25 down, 17 to each side. Least air: rods 1.5 mm to the foot, upper eye of rod 1 0.6 to the shin, cross 1 beside the cheeks (that's where the bushings' flanges sit).
- Ankle bars: two 16 mm in the shin's bridge press on the foot's two slopes. For the side one 14 mm bar stands under each of the shin's cheeks, two per leg.

| Bought, per leg | |
|---|---|
| 4 rod ends | male M6, DIN ISO 12240-4 series E, maintenance-free (GAR 6 UK, SA 6 C): ball 6 wide, eye 21 to 22, 36 to the thread's end, 12 screwed in and glued. Ball to ball 146.1 and 85.5 mm |
| Rod ends to the cranks | M6x12 with an extra low head, 1.5 high. For crank 2 shortened to 11 |
| Rod ends to the foot | on `rod-pin`, with a 6x8x1.5 spacer and a 6x0.7 ring. The pin's M8 is glued into the foot |
| Cranks to the motors | 6x M3x8 flat head and three 3 mm pins each |
| Cross | hardened 8 mm pins: one 36, one 28 (front), one 24 (rear), three M3 set screws |
| Bushings | igus GFM-0810, flange toward the cross: 2x 10 long in the foot; 2x in the shin's 6 mm cheeks, the shortest one that is 7 or longer |
| Sole | 5 mm rubber, glued, from x -32 to 95, with a 7 mm hole at each cover screw |

### Foot cover
Drawing: `foot_cover.loon`. **Do not print yet.** A sneaker, Cam's choice. Rear and front piece, the same for both feet.
- **Shape:** 72 wide and 165 long, round toe, sole line all round. The line rises over the edge of the milled plate at the toe, so the wall behind it stays printable. Wall 1.8. The milled foot and the rubber sole are unchanged.
- **Weight:** 35 g per foot in ASA, 6 more than before.
- **Screws:** the same two M2.5x12 for plastic per foot, from below through the milled foot. The foot's margin stays 1.51.
- **Air:** at least 2.1 mm to all metal that moves, over the ankle's whole range.
- **Goes on last,** toes pointing down: rear piece from behind, front piece from above, 5 ahead of its place, then pushed back.

### Ankle sleeve
Drawing: `ankle_sleeve.loon`. **Do not make yet.** One soft piece per leg, plain, white. The right one is mirrored.
- **Material:** ordinary soft filament, printed. Cam's choice: "Just plastic".
- **Shape:** wall 1.0, 0.75 inside the calf cover's edge. Corners fuller than in the picture, for the rod ends and the shin's cheeks.
- **Weight:** 12 g.
- **Holds** without screws, at the calf only: a bead in the groove inside the calf cover's edge. In the shoe it's loose, with 0.9 of air, so it doesn't pull on the ankle.
- **Range:** 41 up, 25 down, 17 to each side. Standing it touches no metal. Tilted far, it bends and slides on the foot and the collar. Toes up, a small gap may show. Calculated.
- **Goes on** like a sock over the finished ankle, before the calf cover and the shoe.
- **Why not a stiff cuff:** toes up, the foot sweeps through its front. Shortened until it clears, about 35 mm would stay open in front.

## Strength
Load: 36 N.m on all three axes at once plus 510 N, the same as for the hip arm. Margin is yield strength divided by stress.

| Part | Margin |
|---|---:|
| Upper thigh | 2.4 |
| Lower thigh | **1.87** |
| Shin | 2.25 |

- **Calculated with** 1.5 mm blocks, the most stressed 30 mm3 left out, motors rigid and held at their screws.
- **By hand:** ankle pins 120 MPa, crank 42, toe end of the foot plate 98, the M5 screws at the rod ends 200 to 230.
- **Inside corners:** the worst ones are rounded or widened now. Highest single 1.25 mm blocks at that load: upper thigh 351 MPa, lower thigh 389, shin 411 (it was 692, beside the top crank). The metal yields at 503.
- **The feet of the round bosses aren't rounded in the drawing.** Tell the shop to leave a 1 mm radius there.
- **Walking load in the simulation:** up to 24 N.m at hip roll, 26 at hip pitch and knee, 23 at hip yaw; the calculation uses 36 on all three axes at once.
- **Not checked:** fatigue and a hard fall.

## Bought parts and screws, one leg
| Where | What |
|---|---|
| Hip-yaw and knee motor to the lower thigh | 16x M3 flat head, 8 each. Two at the knee go in through holes in the stops |
| Upper thigh to hip-pitch output, to hip-yaw output, shin to knee output | 6x M4x16 cap head and 3x 4 mm pins each. **Never longer than 16:** 4.5 mm goes into the motor, and in the maker's 3D file its disc is only 4.7 thick with nothing behind it. The manual says 6 |
| Ankle motor 1 to the shin | 4x M3 cap head by its front |
| Ankle motor 2 to the shin | M3 cap heads by its back |
| Cranks to the ankle motors | M3 cap heads and 3 mm pins |
| Rods | 4x male M5 rod end, DIN ISO 12240-4 series K: bore 5, ball 11.11 and 8 wide, eye 18 across and 6 thick, 33 mm from thread end to ball |
| Rod ends to the rear lug | 2x M5x25 class 12.9, each between two steel cones, `rod-cone-inner` and `rod-cone-outer`. Their 6 mm tips let the ball tilt 24 degrees by calculation; 22 are needed, and 0.2 mm of air is left there |
| Rod ends to the cranks | 2x M5x14 class 12.9 and a 5x10x0.5 shim each. Not longer: motor 1 sits 0.5 mm behind the screw |
| Ankle pins | 8 mm hardened: one 45 mm, two 24 mm, held by three M3 set screws in the cross |
| Ankle bearings | igus GFM-0810-08 in the shin's two cheeks, GFM-0810-10 in the two lugs, flange toward the cross. About 0.5 mm of play per side |
| Lugs to the foot plate | 8x M4 flat head from below |
| Sole | 5 mm rubber, glued |

Thread depths are the motor maker's, not measured. Check every screw length on a real motor first.

## Order of assembly
1. Hip-yaw motor into the lower thigh's ring, screws from below.
2. Knee motor into its ring, screws from the inner side.
3. Upper thigh onto the hip-yaw output, M4 from above.
4. Both ankle motors onto the shin, then the cranks. Crank 1 goes in through the hole in the shin.
5. Shin onto the knee output, M4 from the inner side.
6. Ankle: cross between the cheeks, long pin, then the lugs with their short pins, then the set screws.
7. Lugs onto the foot plate, then both rods. Set their length with the foot level.
8. Upper thigh onto the hip-pitch output, M4 from the inner side.

The order comes from the drawing; nobody has tried it with a tool.

## Still open
- **Cable from the pelvis to the hip arm:** not drawn yet. From the hip arm down to the ankle: "Leg cable". A short in one of the cables switches the whole robot off, and then it falls.
- **Old lower thigh `cnc-thigh-lower`: the left one is made by mirroring the measured file of the right one.** The new one doesn't need that.
