# Narrow shoulders for the mini: does it fit?

**Box check, started 2026-12-22. DO NOT MAKE.** Cam picked the direction ("full idea and mini idea are best so far"). No size here is final. Arm sizes are lymb's estimates, nothing is measured.

| | Planned |
|---|---|
| Torso | **shoulders 65 mm higher, neck plate 85 mm higher, or better 110 (open, see "Shoulder line"),** legs unchanged |
| Height | **1.07 m, or 1.09 with the plate at 110,** with all of the short neck visible (1.01 today). **The neck's height may still change:** its motors are being worked out again, RobStride only (Cam) |
| Shoulder motor's face | 78.5 mm from the middle, above the battery |
| From there to the upper arm's axis | **71 mm** (89 before), same motors. 63 has no tolerance at all (lymb) |
| Across the shoulders | **about 383 mm** |
| Neck | skul's slim neck, its turn motor in the top of the chest. So the shoulder motors don't move further in |
| Battery | keeps its 10 mm per side for the barriers |

## Order
1. **The end stop that catches a falling arm. Both fit in the box check, see below. Not calculated for strength yet, and J2's has to move to one side.**
2. Shoulder: motors, bearing, cable loop over the full range. Open, lymb.
3. Chest: gas path, cooling air, nerv's board, brake board. Open.
4. Arm against the body: first result below.
5. Sitting down and getting up with the new widths: first result below. **It gets worse, the movement needs work.**
6. Frame round the shoulder motors: four posts fit in boxes, tightly, see below.

## Arm against the body, first result
Script `narrow.ts`. Simple shapes, no tolerances, hand counted as wide as the forearm. "Limp" is an arm hanging straight down.

| Shoulder motor's face to arm axis | Across the shoulders | Limp arm to thigh | Outward lean for 8 mm of air | Upper arm to the chest's side | Hand past the middle in front, inner stop as today | Same, inner stop at that lean |
|---:|---:|---:|---:|---:|---:|---:|
| 63 mm | 367 mm | -7 mm, touches | 2.5 degrees | 15 mm | 158 mm | 137 mm |
| **71 (planned)** | **383** | **0** | **1.5** | **22** | 150 | **133** |
| 79 | 399 | 8 | none | 30 | 142 | 130 |
| 89 (before) | 418 | 18 | none | 40 | 132 | 120 |

- **At 383 mm a limp arm just touches the thigh.** Plan: it rests 2.5 degrees outward. The hand still reaches further across the front than with the wider shoulder, because the shoulder sits further in.
- **Fingers:** 71 mm isn't quite enough for the 25 mm we want. At rest the gap to lymb's disc is about 17 mm level with the shoulder axis, 24 at 30 mm below it, 30 at 60 mm below. 25 everywhere needs about 77 to 79 mm, so 12 to 16 mm more across. Otherwise a soft edge at the top. Open.
- **Not counted yet:** legs moving outward, a real gripper, thick clothes on the arm, twisting the upper arm near the chest, the arm while sitting.

## End stops, first result
From lymb, calculated, nothing laid out (`arm/study/arm-range/README.md`, #218). Limp arm, no braking, worst pose:

| | Forward and back (J1) | Outward (J2) |
|---|---|---|
| Must catch, 0.35 kg in the hand | up to 31 N.m, about 8 J | up to 105 N.m, about 9 J |
| Spring gives by | 25 degrees | 10 degrees |
| Place | a coil around the shoulder motor, inside the chest | below the motors, where the upper arm begins |
| Good enough? | yes, if it fits | **up to 60 degrees outward.** Above that only after the brake test |

**The first stop fits in its new shape** (lymb: calculated and simulated, wire not confirmed by a spring maker; script `torso_height.ts`): a flat ring round the shoulder motor's face, 130 mm across, from 7 mm behind the face to 13.5 in front, then a disc to 16.5. The first shape, 125 across and 28 deep, would have needed a torso 86 mm longer (script `stop_room.ts`, older numbers).

- **Air to the battery: about 11.6 mm.** hart wants at least 10 in every direction, only metal there, no wires, plugs or plastic. That leaves 1.6 for tolerances.
- **The disc must not be visible** (coordinator). The chest's skin closes over it, 19.5 mm out from the motor's face, with a hole of about 84 mm for the arm. The chest gets about 218 mm wide at the shoulders and stays 188 below. It's about 150 mm deep, so about 8 mm are left in front of and behind the skin's circle for rounding.
- **Shoulder line.** Cam wants the whole short neck visible (44 mm from the chuk's top to the head, and the chuk's ring standing 4 above the skin, skul) and no high straps beside it. The skin over the ring reaches z 337, because the ring is 130 mm across and the arm's own shoulder only 86.

  | Neck plate | Chest skin at the neck | Line from neck to shoulder | Height |
  |---|---:|---|---:|
  | +85 | z 325 | **rises by 12 mm,** the look Cam turned down | 1.07 m |
  | **+110 (proposal)** | z 350 | falls by about 15 degrees | **1.09 m** |

  With +110 there are also 61 mm instead of 36 between the brake board and the lock, see "Room under the neck plate". What 25 mm more does to sitting isn't simulated. The other way is a smaller ring.
- The chuk's top has to stand about 8 mm above the plate, not 4: the skin over the plate takes about 4.
- **Loads on the plate** (lymb): 50 N.m of tilting for the first tests, 105 for an unbraked fall from overhead, about 800 N at the lug 50 mm from the axis. Not calculated yet with screws, cable slot and frame.
- The chest's plate gets a step, 7 mm lower under the ring. Strength not calculated. lymb's own figures assume it's held all round, so with a few posts they don't count.
- **Posts instead of side rails:** in front of and behind each motor, 43 mm or more forward and back. The motor's body reaches 39.3 mm, its plugs point straight out on opposite sides and may be turned. Screw heads under the ring (42.5 to 65 mm from the axis) have to be flush, further out they're free. The ring's lug, about 55 mm out with 800 N, should sit near a post.
- Springs only in front of and behind the motor lose 30 degrees of range or more, so that's out (lymb).
- **In a fall the hand hits the thigh before the stop has caught the arm:** the spring gives up to 10 degrees, about 7.5 mm at the hand per degree. Plan: padding on thigh and hand, rest at 2.5 degrees outward. From 60 degrees, unbraked, 0.35 kg: 2.0 m/s and 4 J (lymb). With 500 N the padding gets squeezed 16 mm, so about 24 mm of foam, for example 12 on each side. Not laid out. It protects the robot, not a finger in between.
- **Cable:** a flat spiral for J1 covers the full range by its length. For J2 115 degrees outward works on paper, as a flat spiral on one side. That makes the shoulder about 108 mm deep. J2's stop becomes a C-shaped ring round the cable on the same side (lymb, by hand). Arm straight up and further inward: about 14 mm to a head that looks ahead, but a turned head would be hit. That needs a software rule.

## Above the battery: how tall the torso gets
Script `torso_height.ts`. hart's wanted height, from the pack's top up, under the shoulder motor:

| | mm |
|---|---:|
| Empty air | 15 |
| Shield: 0.5 stainless steel, 2 mineral board | 2.5 |
| Air under the brake board | 3 |
| Brake board, 80 across, with parts | 8 |
| Air to the motor, plus 2 for tolerances (a guess) | 4 |
| **Together** | **32.5** |

**That puts the shoulders 64.7 mm higher, so 65.** The chuk needs nothing extra: with the neck plate at +85 there are 78 mm between the pack and the neck motor's space, and 32.5 are needed.

- hart's bare minimum of 10 mm of air isn't used, because no gas test has shown that it's enough.
- The shield reaches 10 mm past the pack's edge or bends down there.
- The board can't stand upright behind the shoulder motors: it is 68 mm high there and only about 50 are free.
- **Steel above and below the brake board is fine** (brake, calculated): at least 1 mm of air under its coils after tolerances, no steel screw or edge within about 10 mm beside a coil, and the 50 mm to all three encoders are a real minimum. Cables to nerv short, plus and minus side by side.
- **Nothing is left over for a bigger gas opening** at the pack's top.
- **The upper gas opening blows out right below the shoulders:** no cable, motor or burnable skin behind or above it, and a steel lip that turns the gas backwards (hart).
- **Brake resistors stay on the left rail.** The shoulder motor is now about 50 mm above them instead of 6.

## Neck plate at 80 Nm
By hand: 6061, 10 mm thick, 76 mm hole, held left and right at y +-57, gryp's legs at r 42 front and back. No screw holes, peaks at corners or soft supports counted.

| Plate, front to back | Highest stress | Factor to bending for good | If one leg takes everything |
|---|---:|---:|---:|
| 87 mm, as drawn | up to 300 MPa | **0.8, doesn't hold** | 0.6 |
| 108 mm | up to 100 MPa | 2.4 | 1.6 |
| **116 mm (planned)** | up to 80 MPa | **3** | 2 |

- **Only with the plate 20 mm higher than the shoulders' own lift.** Otherwise it's level with the shoulder motors, and beside the 76 mm hole only about 3 mm are free on each side.
- Even then the shoulder motors end only 0.3 mm under it. It needs a pocket of about 4 mm there, within about 18 mm forward and back. The strips that carry the load start further out, at the posts. If that doesn't work out, the plate gets thicker on top at that spot.
- No wire runs between the ring and a shoulder motor, and 3 mm stay there in the worst position (hart).

## Sitting down and getting up, first result
Same random starts for both bodies, 2 N.m of friction in every joint. `BODY=narrow node squat.ts 911 35 '{"fr":2}'`, seeds 911 to 913. Chest 0.35 kg heavier, a guess.

| | Sits | Falls forward |
|---|---:|---:|
| Today's body | 103 of 105 | 0 |
| **New body, same movement** | **94 of 105** | **6** |
| New body, stronger tilt correction (0.7 instead of 0.5) | 94 of 105 | 2 |
| The same, a slower movement (3.6 s) | 97 of 105 | 3 |
| The same, weight aimed 5 mm further back | 93 of 105 | 4 |
| New body, correction 0.9 | 94 of 105 | 1, and at least 2 backward |

**These runs had the chest's weight too high:** 35 mm up, by hand it's about 22. Repeated with that, neck plate at +85:

| | Sits | Falls forward |
|---|---:|---:|
| New body, same movement | 95 of 105 | 3 |
| **Tilt correction 0.6** | **97 of 105** | **2** |
| Tilt correction 0.7 | 94 of 105 | 3 |

With the neck 25 mm higher and the correction at 0.6:

| | Sits | Falls forward |
|---|---:|---:|
| Same speed (2.8 s) | 97 of 105 | 2 |
| **Slower (3.6 s)** | **99 of 105** | **1** |

**So the higher neck costs nothing here, and slower is better.** Still not the pass mark.

**Why it falls forward: the end pose.** The same few starts fail each time, on a floor that slopes down forward by 2 degrees or more. The higher, heavier upper body then sits too close to its toes: 57 mm of margin on a flat floor instead of 66, and 40 instead of 51 at 2.5 degrees. **With the hip's end stop at 95 instead of 99 degrees it's 70 and 53,** and at least 83 to the back. **The full 105 with that, neck plate at +110 and 1.9 kg above the lock, 2 N.m of friction: 102 sit, none falls.** The other 3 stay upright, but two still creep a little and one foot is tipped by more than the rule allows. Today's body: 103 and 0. So the falls are gone, and the count is one short of the pass mark.

**The weight sits higher, so it tips forward more easily.** Getting up from sitting: 18 of 20 stand, the other 2 hadn't sat down properly before. Those used a neck 20 mm lower and weren't repeated with today's body.

### Short neck, sizes for drawing (gryp)
**Two RobStride RS05, both come off with the head. 47 or 55 mm visible, not decided, base 56 mm for both.** Cam wants RobStride motors only, so the two slim motors are out. The turn motor sits 26 mm deeper than before, so only a slim stem is left under the head. skul is drawing how the neck will look, and stem and stops will change with it. At 55 only the stem gets 8 mm longer, in the torso nothing changes. **The finger requirement isn't met yet, the rear stop included.** Heights here are for 47. Reasons, currents and open points: `arm/tool/short-neck/ROBSTRIDE.md`, draft [#234](https://github.com/muni-works/rose/pull/234). Heights from the lock's top face, **the skin's top is at -4, the neck plate's top at -8.**

| Part | Height | Size |
|---|---|---|
| Nod motor, lying across | axis at +60 | 46 mm across, 44 long |
| Turn motor, upright | -47.7 to -3.7 | 46 mm across. **Its connection is unproven,** the usual plug doesn't fit |
| Edge | up to 0 | r 25 |
| Cap | up to +3 | steps from r 17 to 15.3 |
| Stem | up to the holder at the nod motor | r 10 |
| Visible ring | 0 to -9.5 | r 35 |
| Hard ends of the nod | | 35 degrees down, 22.5 back at 47 mm. 30 and 16 planned at 55 |

### Lock and catch ring (gryp)
Drawing only, `arm/tool/short-neck`. **Neck plate at +110 assumed.** By hand, sized for 1.9 kg above the lock (skul's head at 1.5 kg), 1.56 expected.

| | |
|---|---:|
| Centre of the 1.9 kg above skin / plate | 79 / 83 mm |
| Energy at the full 4.6 m/s | 20.1 J |
| Ring starts to fold / limit | 25 / 80 Nm |
| Lean | 15.3 degrees |
| **Hole in the plate / in the skin** | **80 / 82 mm across** |
| Notch for the latch | **straight back since 23 December (gryp, Cam's wish), 16 mm wide, out to r 45.5.** Before: back right, 45 degrees |
| Legs of the lip, front and back | r 38.5 to 48, 24 mm wide, under the plate |
| **Below the plate's top: motor with contacts, r 25.5** | **52 mm** |
| **Bolt's coil under it, 14 mm wide, 10 to 21 mm in front of the middle** | **64 mm** |
| Lip, outside | r 35.7 |
| Least air to the shoulder motors | 7.4 mm at the flange, by rose's outline |
| Keep free for the lean, all round | r 44, and r 48 at the legs |

- **How it works:** the lock leans about the lip's near edge. On the far side a flange comes up and folds the crush ring. Then flange and lip lie on each other, metal on metal.
- **Clash check, 0.2 mm grid:** 0, 4, 8 and 15.3 degrees to the side, front, back and toward the latch, no clashes. Tolerances aren't in it, and neither is how the ring folds.
- **An earlier version checked the latch in the wrong place** when leaning to front or back. Fixed and repeated.
- **Swap after a hard fall:** the used part (97 x 72 x 64 mm) comes out upwards together with the plate.
- **If the bolt jams while up,** a pull wire from the rear hatch has to reach the middle, 55 to 75 mm below the plate's top.
- **Open:** a third and fourth leg at front left and front right, a cover on the visible ring because the plate gets hot.
- **Shock indicator:** with this weight the ring's limit gives about 62 g at the crown, and a 50 g tube may need up to 58. So the bent ring is the main sign.

## Posts round the shoulder motors
Script `frame_posts.ts`, nominal sizes, tolerances below. The side rails stay up to about z 215, above that four posts carry the shoulder plates and the neck plate.

| Post | Forward | To the side | Closest to |
|---|---:|---:|---|
| Left, front | 43 to 51 mm | 54 to 59 mm | motor body 3.8 |
| Right, front | 43 to 51 | 57.5 to 62 | shoulder plate 1.2, nerv's edge 1.5 |
| Left and right, back | -55 to -43 | 54 to 59 | motor body 3.8, on the right the pack 3.0 |

- **Strength, by hand, 105 N.m of tilting shared by two posts:** the back ones in 6061 131 MPa, factor 1.8. The right front one, 8 x 4.5 mm, would bend in 6061 (243 MPa). **So the front posts are steel.** With the 50 N.m of the first tests aluminium would do.
- That only holds if the posts are held within about 10 mm of the plate's screws: the neck plate above, and a cross strip from left to right just under the motors. See below.
- The shoulder plate sits 3 to 7 mm behind the motor's face (lymb). It tilts 10 degrees and the posts don't, so there are wedges between them: 19.6 mm at the upper screws, 5.7 at the lower ones, 16.6 and 2.7 at the right front post (lymb). Flush screw heads, they're under the ring.
- **Plugs (lymb):** up, down and at 45 degrees they hit the neck plate or the brake board. Proposal: one plug per motor, pointing back and about 20 degrees down, 5.7 mm to the back post. The front one stays empty and capped. nerv has to agree. Behind the back post there are about 17 mm to the skin. The battery's upper gas opening is below that, so no cable comes up from there.

**Tolerances, all of them guesses:** together 2.0 mm at worst, 0.9 as it usually adds up. The posts themselves give 0.2 to 0.3 mm at 105 N.m.

| Gap | Drawn | Usual | Worst |
|---|---:|---:|---:|
| Motor body to every post | 3.8 | 2.9 | 1.8 |
| Pack to the right back post | 3.0 | 2.1 | 1.0 |
| nerv's edge to the right front post | 1.5 | 0.6 | **-0.5, touches** |
| Shoulder plate to the right front post | 1.2 | 0.3 | **-0.8, touches** |

**The arm's stop is smaller now (lymb, calculated, agreed on paper): two rings cut from steel plate, 107 mm across** instead of 130, about 22 mm in front of the motor's face and nothing behind it. The shoulder plate is flat, 4 mm. This replaces the 130 mm ring and the stepped plate above. The chest gets about 225 mm wide at the shoulders, and the shoulder line is 11 mm lower. The gap at the arm's knob is 14 mm, so it needs a soft edge.
- **Two lugs,** upper back and lower front, each about 50 degrees from vertical, next to a post. One at a time: 1,300 N in the worst fall, 1,600 with one ring broken, 2,200 once if both are gone.
- **All four posts in tempered steel,** 42CrMo4 or similar, about 900 MPa, **12 x 6 mm** (right front at y -59 to -65). lymb needs two M4 at each lug's post, so 8 mm is too narrow. With lymb's final screw positions, the lugs' twist, holes taken out and 105 N.m of tilting on top, neck plate at +110: back posts 434, 467 and 540 MPa for the three loads, **factors 2.1, 1.9, 1.7**, front posts 359, 373 and 418. The holes' own stress peak isn't counted. The back posts get a 4 mm hole for a pressed pin as well. The table above still has the older posts.
- **Not calculated:** joint to the side rails, the rails, the shoulder plate itself.

So nerv's board moves about 1 mm to the left, and lymb takes the plate's lower right corner back to the ring's edge.

**Cross strip under the motors, 8 x 4 mm:** at the back it's free at z 215 to 227 and at 246 to 258. At the front only at 246 to 258, over nerv, with 2.6 mm to its upper plugs. That is too little with tolerances, so nerv's upper plugs or the strip have to move. Strength is fine: 41 MPa, and it buckles at 2,490 N with 1,310 on it.

**Upper corners of the shoulder plates:** only 2.1 mm (back) and 2.8 (front) to the skin's outer face. So the skin gets about 3 mm more at the shoulder caps, not drawn. skul checks that against the head first: at its rear stop the head has 28.4 mm to the chest, and 27.8 are required.

## Room under the neck plate, for a RobStride turn motor
**Deeper turn motor (skul, gryp):** the neck's base goes 24 mm deeper, to about 50 mm below the plate's top. Checked with gryp's outline in all directions up to 15.3 degrees of lean: **7.4 mm of least air to the shoulder motors at the catch ring,** 10.4 at the turn motor. 5 are needed: 3 in the worst position (hart) and 2 of tolerance. Holes 80 mm in the plate, 82 in the skin. The shoulder motors' shape is from the drawing, not measured. From the motor down to the pack 84 mm.

**Not final (22 December): the neck is being redrawn, so the plate's height and hole and the skin near the neck can still move.**

**The plate must come off upward with the head off,** because gryp's catch only comes out together with it. Screws from above, the arms supported first. Not drawn.

Script `neck_room.ts`, middle of the chest, nominal sizes. The stop rings sit outside the shoulder motors and take nothing away here.

| | Plate +85 | Plate +110 |
|---|---:|---:|
| Brake board (with 3 mm of air) to the plate's underside | 67 mm | 92 |
| To the lowest point of gryp's lock, 41 deep | **36** | **61** |

| Height z | Widest round body, 5 mm of air to both shoulder motors |
|---|---:|
| 243 to 253 | 54 mm |
| 253 to 263 | 56 |
| 263 to 273 | 59 |
| 273 to 283 | 63 |
| 283 to 293 | 66 |
| 293 to 303 | 70 |
| 303 to 313 | 74 |

- Front to back there's more room, about 120 mm at the lock. nerv's upper plugs start at x 54 below z 256.
- **An RS05 (46 across, 44 long) fits under the lock only with the plate at +110,** then with about 17 mm left for shaft and wires. With +85 it's 8 mm too long.
- Not counted: leaning after a hard knock, heat between three motors, wires.

## Panel's power supply (kore, #231)
**Retired: Cam dropped the panel on 23 December.**

A finished module, 53 x 34 x 26.5 mm, in a closed, earthed metal tray with a mineral sheet towards plastic. **Best place so far: upright at the front, left of the middle, above and beside nerv's upper corner:** x 42 to 72, y 6 to 50, z 233 to 294. It isn't under a shoulder motor and not above the battery plug.
- That leaves 3 to 4 mm around the module's sides for tray and air, and about 0.6 mm to the skin's inside in front. **So the mineral sheet doesn't fit in front as the skin is drawn,** the skin has to come out by about 4 mm there. The small parts, 30 x 25 mm, aren't placed yet.
- **Fixed (coordinator):** its tray is screwed to frame metal with 5 K/W or better, and the plastic next to it is the flame-retardant polycarbonate. The 4 mm bulge in the skin isn't drawn, kore makes the part smaller first.
- **The steel front post can't carry that heat:** 8 x 4.5 mm passes it on with about 14 K/W by hand, even in both directions. An aluminium tab, about 25 x 4 mm, up to the neck plate would do about 2 to 3. But that metal isn't as cool as the air: for walking I expect 45 to 55 C near the shoulder motors, a guess.
- It stays outside nerv's air guide, so its heat never reaches nerv first.

## Open: the neck plate's edges stick out of the skin
**Found on 22 December, my mistake.** The plate is planned 114 mm wide and 116 deep, its top 4.5 mm under the skin. That's only true near the middle. Skin's outer face against the plate's top:

| Out to the side, y | 38 | 42 | 46 | 50 | 57 | Corner, 57 / 57 |
|---|---:|---:|---:|---:|---:|---:|
| Skin above the plate's top | 3.3 | 2.0 | 0.8 | **-0.5** | **-3.1** | **-8.5** |

The skin itself is about 3 mm thick, so the plate is already too high from the hole's edge outward. In front and at the back at x 57 there are only 2.3 mm. **Way out, on paper: with neck 2a the plate sits 15 mm lower,** top at z 330.5 (19.5 below the skin's top), underside 320.5. The sums below were done for 14, one more changes them by 1 mm at most. The skin and the shoulder line stay as they are.
- **Possible because the flat lock no longer needs the plate at its own height.** The lip becomes a ring of its own that stands on the plate, over the hole of 80, screwed on from above. Lock, leaning point and the 40 mm below the OLD plate top stay where they are.
- **Air to the skin's inside:** sides 5 or more, front and back 7, corners cut by 6 mm 2.4 at the back. 2 is what the tolerances use up. So the 5 mm of foam fits everywhere except at the corners.
- **Below:** 11 mm from the plate's underside to the shoulder motors, 17 to the shoulder plates' upper screws. Trays and panel aren't touched.
- **The posts get 14 mm shorter.** Same sums, three loads: back 279, 312 and 376 MPa instead of 434, 467 and 540, factors 3.2, 2.9 and 2.4. Front 316, 357 and 434 instead of 359, 373 and 418, factors 2.8, 2.5 and 2.1.
- **gryp takes the larger bearing,** that's why it's 15 and not 14. In a hard fall gryp's flange comes within 1.4 mm of the hole's edge, 1.9 once it's 0.5 smaller. The latch keeps 2.1 to the plate.
- **Depth with this plate (gryp): 44 mm below the skin's top needed, about 46 there.** The plate's hole sets that limit now, not the shoulder motors. It replaces the 40 mm below the old plate's top.
- **Foot 75 mm across, hole in the skin 84** (rose): 1.2 mm of air in a hard fall. A foot of 77 leaves only 0.15.
- **Lip ring (gryp, by hand):** r 30.7 to 35.7, 8 mm high, 17-4PH, with a 4 mm edge on the plate, open for 16 mm under the latch. **12 x M5 at r 47, edge out to r 52** (rose: at r 46 only 3.5 mm are left from thread to hole, now 4.5). They miss the posts by 23 mm. **Turned with the latch (gryp, 23 December): the first ones 17.5 degrees to each side of straight back, then every 29.5.** 5.7 mm to the posts' feet, 11 mm of air under the plate above the shoulder motors. Bolt and coil have 1.0 mm to the skin's inside at the outer edge, as before, less than the tolerance.
- **The plate holds that, on paper.** Script `neck_plate.mjs`, 6061, 10 mm, held only at the four posts, gryp's loads in a hard fall (2,000 N up on one side, 1,200 down on the other), from five directions: **38 to 43 MPa in the plate, 90 at the posts,** 0.06 mm of bending. The edge's levering adds about 50 at the worst screw, by hand. Against 240 MPa a factor of about 2.5. **Not in it:** the peaks at the screw holes, the arms pulling at the same time, and how the posts are joined to the plate.
- **The right front post stands at y -59 to -65, outside the plate's edge at 57,** and the other posts are half outside. Solved without ears, see below.
- **Not settled:** gryp's latch now sits above the plate (notch only in the skin, 16 mm wide, out to r 45.5, back right), the lip ring's screws, and the plate's strength with that ring. With another neck than 2a this has to be looked at again.

### Posts with a foot under the plate (rose, 22 December, not drawn)
**No ears on the plate.** They would need about 2 to 3 mm outside the posts, and the skin's inside is only 0 to 2 mm away there at the plate's top. Instead each post turns inward at the top, where there's room. **The plate stays 116 x 114 x 10 mm and the skin isn't touched.**

| | |
|---|---|
| Post's top end | z 320.5, right under the plate |
| Foot | one piece with the post, **8 mm thick** (z 312.5 to 320.5), 18 mm wide (x 37 to 55, back -55 to -37), inward to y 42 |
| Screws | **two M5 per foot, from above, thread in the foot:** x 41.5 and 50.5, y 49, all four corners the same |
| Heads | at most 3 mm high, 3 mm of air to the skin's inside. Normal 5 mm heads leave 1.5, too little |
| Pin | one 4 mm pin per foot, plate and foot reamed together once the posts stand. It takes the sideways push |

- **The plate comes off upward,** screws from above, as needed for gryp's catch. The arms are supported first.
- **Room:** posts to the skin's inside 8 mm, right front 6.8. Feet to the shoulder motors 13, to the trays 19 or more. Foot's inner corner at r 56, gryp's ring ends at 52. Screw heads to that ring 8 mm.
- **Plate in a hard fall:** `node neck_plate.mjs 0,45,90 2 10 feet`, six directions. **28 MPa at most in the plate, 63 at the feet,** instead of 43 and 90. One foot pulls up to 1,250 N. With the edge's levering (about 50) the factor is about 2.1 at the worst spot if both met there, about 3 at gryp's ring. Peaks at the screw holes aren't in it.
- **Foot, with the arm's 105 N.m at the same time:** 160 MPa, right front 210. Factor 4 or more with the posts' steel. The inside corner needs a radius of 3 mm or more, its peak isn't counted.
- **Screws, by hand:** the foot levers, so each M5 sees about 1,900 N, right front 2,340. In 8.8 that's under half of what a normal tightening gives.
- **Sideways:** up to 1,060 N per foot in a caught fall, 1,360 once if both stop rings are gone. The pin alone: 108 MPa.
- **Posts 10 mm thick at the top instead of 6 (after lymb's check):** from z 290 up to the foot, all of it added on the inside (left to y 50, right front to y -55). lymb's upper M4 sits at z 308 to 309 there, so its hole would have cut into the inside corner under the foot. **The hole is blind now, 7 mm deep, 3 mm stay solid.** No motor is in the way: at that height it ends 34 mm forward and back, the posts start at 43.
- **At that hole, by hand, everything at once** (foot 1,250 N, arm 105 N.m, lug 2,200 N): **factor 3.7, right front 3.1; with a stress peak of 2.2 at the hole (a book value, rough) 2.2 and 1.8.** At 6 mm it would have been 1.6 and 1.3, and under 1 with the peak. The earlier post factors are too good there: they left out the foot.
- **lymb's pressed 4 mm pin at z 297 to 298 goes right through,** so no air is trapped and a bent one can be driven out. By hand factor 4.0, right front 3.4, with the same stress peak 2.4 and 2.0.
- **gryp: nothing of the lock clashes.** lymb: motor and shoulder plate go in and out sideways past posts and feet, 4.3 mm to the posts.
- **But not with the motor's plug in:** it hits the back post after 8 mm. **So the order is: skin's top and neck plate off, motor in, then its plug from above, then the trays, then the plate.** Whether a hand gets to the plug past the foot has to be tried on a printed model. If not, the wire gets long enough to be plugged in outside.
- **The neck plate (116 x 114) doesn't fit through the skin's 84 mm hole,** so the skin's top has to come off first. Where that seam goes is open, with skul.

### The posts' lower end at the side rails (rose, 23 December, second version, not drawn)
Box check with `node places.ts pairs`, nominal sizes. Drawn as before, the left rail ran through the battery plug and the blowers. The first version of this section put the capacitors too close to the pack (hart) and made them too small (brake).

**Rule from hart: 3 mm of air at least between pack and fixed metal, 10 mm to anything that can burn and to the back right post.** Guesses until the gas test.

| | |
|---|---|
| Pack and shield | **2 mm further back:** x -60.5 to 37. 3 mm to the front plate, 5 to the skin's inside |
| Left rail | **7 mm further out:** y 62.2 to 65.4, up to z 206. 4.4 mm to the skin's inside |
| Right rail | **1.5 mm further out:** y -59.7 to -56.5, up to z 206. 3 mm to the pack |
| Tabs | 5.4 mm thick, part of the rails except the back right one, up along the outside of each post and **screwed flat to it** |
| Front left, back left | tab y 60 to 65.4, z 206 to 257 |
| Back right | tab y -65.4 to -60, z 206 to 257 |
| Back right post | ends at z 222. **Below z 232.5 only 3.5 mm thick,** cut back on the inside: 10.4 mm to the pack's case, 3 to the shield |
| Front right | tab y -70.4 to -65, **z 176 to 216** (lymb's plate reaches down to about 219). The post goes down to z 176 |
| Front left, below z 232 | post and tab only to x 52.5, because of nerv's left plugs, 1.1 mm away. |
| Capacitors 1 and 2 | beside the shield, above the left rail: **x -41 to 41,** y 51.6 to 68.1, z 207 to 223.5. **Turned round (brake): leads at the outer ends, vents facing each other with 6 mm between,** at least 4 after all tolerances (Rubycon: 2 in front of each). 82 mm of the 86 between the posts, 2 at each end. 10 mm to pack and shield, 9.4 to the shoulder motor |
| Capacitors 3 and 4 | the same on the right: y -80.1 to -63.6. 10 mm to pack and shield, 4 to the skin's inside |
| kore's cables | in the gap between shield and left capacitors: y 45.5 to 49.5, z 224 to 228. Down to the blowers along the inside of the front left post, x 46 to 50, y 50 to 54, 12 mm from the pack |
| brake's four resistor wires | **moved, no longer at the front post:** side by side at x 16 to 32, from the board over kore's line (z 232.5 or higher), over the left capacitor at z 225 to 229, then down outside it at y 69 to 73. 7 mm to the shoulder motor, 11 to the skin's inside |
| Brake resistors | on the left rail, 35 mm higher: cover z 130 to 198, outside at y 73.2. 6.8 mm to the skin's inside |

- **Screws:** M5 at z 212 and 251, except in front on the left at z 212 (below). In front on the left the one at z 212 and lymb's M4 at z 226 sit at x 47.7. lymb's M4 go through the tab as well. The M5 at z 251 is behind lymb's plate, so it's tightened first. The front right tab needs its own pattern, not laid out.
- **Resistor wires, conditions from brake:** they carry the full brake voltage. Two layers of insulation where they come near frame metal, each wire at most 3.9 mm thick with the second layer. No screw head or thread where they lie, clamped so they can't rub, also not on the capacitor: its sleeve doesn't count as insulation. Insulation good for at least 180 C at the cover, closed insulated bushings there, mica closed around them. Order from one side: A+, A-, B+, B-. brake agrees to the way over the capacitor. Whether they need a glass fibre sleeve at the shield's edge is with hart, it would have to fit into 4 mm per wire.
- **The front left screw at z 212 stays an M4 instead of an M5.** By hand it holds about 0.9 kN at most.
- **lymb's wedge stays on top of the tab,** 5 to 7 mm thick in front on the left, about 6 at the back (lymb).
- **Resistor cover (brake, by hand):** 78 C after five falls, 115 C with a stuck switch, the skin's inside then 64. At least 4 mm must be left after all tolerances. Behind the cover and 20 mm around it the skin is flame-retardant polycarbonate, not ASA.
- **Both trays and the button panel keep their places.**

**Fire (hart; audit agreed on 23 December as a plan until the gas test, first robot in its support only).** Every distance is a guess until then.
- **Audit's conditions:** every sheet is held mechanically, not only glued. The 3 mm of air are still there after tolerances and with the pack swollen (hart gives the swelling). The gas test copies the real distances, sheets and cables.
- **Back right tab (6.5 mm to the pack) and front right post (8.1):** 2 mm of mineral sheet on the side towards the pack, from z 200 up as far as they stand beside the shield, at least 3 mm of air left. **The back right tab becomes a steel part of its own, screwed to the rail** (rose, 23 December), because aluminium loses a lot of strength from about 150 C. How it's fixed to the rail isn't drawn. The gas test measures how hot both get.
- **Blowers and battery cables beside the pack:** 0.5 mm of steel towards the pack, 1 mm of mineral paper behind it, 3 mm of air. That's 4.5 of the 5 mm there. Fixed so that it can't rattle, no sharp edges, the blowers' inlets stay open but don't pull from in front of a gas opening.
- **Battery cables come before the main switch, so a chafed one is a short that nothing switches off.** No steel edge may reach them even if a fixing comes loose: edges folded or covered, cables in their own sleeve and tied down (audit).
- **Gas openings:** both blow straight back. No capacitor sits behind one. kore's 5 V cable and both blower cables pass beside the upper one, at y 48 to 52 behind x -56, about 13 mm to its side (hart: at least 10). Glass fibre sleeve, and two ties so that nothing swings in front of it if one breaks: one on the back left post at about x -57, z 226, one at the back end of the capacitors' clamp.
- **Lower gas opening:** only 5 mm to the skin now. **So the skin's field right behind it has to be at least as big as the opening, 82 x 16 mm (13 cm2),** come off at very little pressure and not rest on the pack. Gas that had to turn and leave sideways would only get about 10 cm2. The same rule for the upper one. **When a field comes off it opens to the back and stays on a short strap or hinge,** so it doesn't fly at a person behind. The part that turns the gas down, towards legs and floor, must not narrow the way below 13 cm2 either. Nothing of this is drawn. The gas test runs with field and turning part in place and the real 5 mm in front. hart gives the pressure at which it has to open.

**Ribs hold the skin off (audit, brake),** outside the hot area: at the resistor cover and at the right capacitors. Pass: 200 N on a palm-sized flat block, at least 4 mm left to the cover. The cover is connected to the frame. All of it only for the first robot in its support.

**Air in the chest:** the 55 C is a lasting figure for walking in a 30 to 35 C room, by hand and rough, not the worst case. By audit's sum the skin's outside gets about 52 C then, over the 48 allowed where people can touch it. **So more air or insulation is needed before anyone gets near.**

**Strength, by hand, posts in tempered steel (900 MPa), 6 mm thick, with lymb's corrected loads:** 2.8 kN at z 239 and 1.7 at z 226 at the same time, plus the arm's 105 N.m.

| | Stress | Factor | With a peak of 2.2 at the hole (rough) |
|---|---:|---:|---:|
| Front left and right at z 239 | 245 MPa | 3.7 | 1.7 |
| the same if the z 226 screw carried nothing | 289 | 3.1 | 1.4 |
| the other posts, if lymb pins the lug's foot to the plate (0.7 kN sideways) | 119 | 7.5 | 3.4 |

An earlier version of this table loaded the posts across their thin side and came out far too high.

**Open**
- **lymb's 4 mm pins** from the lugs' feet into the plate are drawn, two below and one above beside the long pin that stays in the post. They share the lug's load over all four posts, how evenly isn't calculated.
- **Back lower M4 moved up to z 237** (lymb). It ends flush with the post's inside or a little below. The back right screw sits at z 227 instead of 212, because that post ends at z 222. **It's a countersunk M4, flush with the tab's outside,** tightened before wedge and plate go on: lymb's plate leaves no room for a head. By hand it holds about 0.6 kN.
- **Blowers (kore: two of 51.2 x 51.6 x 15 mm):** which way they blow isn't decided. 0.7 mm to the left rail.
- **Battery plug:** 1.7 mm to the left rail, so an insulating sheet goes on the rail. 1.7 to the skin at the back corner, that corner gets rounded or the skin thinner there.
- **The capacitors' wires to the brake board:** each capacitor has its own pair at its outer end, at x -42 to -34 and 34 to 42 (left front 33 to 41), 8 mm wide and 4 high with a sleeve on each wire. Up outside the shield and inward only at z 232.5 or higher. In the middle the shoulder motor would block them, it reaches down to z 231.7. At the ends 11 mm are left to it.
  - **Rules (hart, audit):** 3 mm of air to the shield, counted from the sleeve, with sag, shaking, tolerances and someone pulling at the wire. 10 mm to the pack's case. Glass fibre sleeve for 500 C over the whole crossing and 10 mm past the edge. Tied down right at the shield's edge and right at the board. In the gas test, afterwards no contact between the two or to the shield, measured at 100 V. On the right they cross 13.5 mm of shield, on the left 1.5.
  - **Length (brake, calculated):** at most 60 mm from the capacitor's end to the board, with a sleeve on each wire. **Right side, by my boxes: 54 mm with square corners** (2.5 out of the end, 19.5 up, 32 in), about 48 pulled tight. The soldered end on the board isn't in that. Left about 42 with square corners.
  - **The vents blow in the middle, right under the shoulder motor and 2 mm beside kore's cables.** The gas is over 100 C and what comes out conducts, so Rubycon wants no wiring there (brake). There's no other way for the cables between shield and capacitors. If they stay there: glass fibre sleeve from x -20 to 20, no plug or joint, and a small mineral sheet on the capacitors' clamp between gap and cables (hart agrees). Over the board neither is needed.
  - **Better, if brake agrees: kore's three cables go over the brake board instead** (kore's idea, 23 December). They then stay about 30 mm away from the vents, the pack and the upper gas opening. Way for one 4 mm bundle at z 244 to 248: past tray 1 at y 31 to 35, then over the board at y 23 to 27, out to the front left post, down on it as before. By box check 3.5 mm to the brake board, 3 to tray 1, 5 to the shoulder motor beside tray 1 and 6.5 over the board, 4 to tray 2. Where it changes over between the two, just in front of tray 1, at least 2.8 to the motor. The board has up to 94 V, tray 1 can reach about 98 C in a fault: sleeve all the way, ties at tray 1's front corner and at the front left post. Tray 1 can't move to the right, the right shoulder motor is 2.5 mm away. **brake said yes on conditions, audit to sheet plus sleeve** (kore, 23 December), see "Sheet over the brake board" below. audit still waits for one answer from nerv. The swing from one line to the other runs from x -27 to -7 with a radius of 14.5 mm: 4.2 mm to the motor, 2.8 to tray 1.
  - Bare leads are insulated up to the capacitor, and no wire pulls on a lead (brake).
- The holes in the aluminium tabs, the back corners, the step from the right rail out to its two tabs (0.3 and 5.3 mm), the rails themselves, tolerances.

### Chest after Cam's decisions of 23 December
**No brake board, no big capacitors, no panel, no trays, no panel cable. The battery pack stays, as the hatch, with its rails, shield, gas ways and handle.** The upper back is closed and plain, no slots. What this page says elsewhere about the retired parts only shows how it got here.

**Not checked: air flow, real plugs and bends, screws, and the last part of every wire at its plug.** Nominal boxes in `places.ts`, by hand. Audit hasn't said yes to the battery wires' way.

| Part | Place, x / y / z | Closest |
|---|---|---|
| First blower, 2 mm for wires in the box | -6.5 to 46 / 47.5 to 62.5 / 148 to 202.5 | rail 0.7, posts 3.5, pack 6 |
| Its inlet | 36 mm opening in the left rail, x 20, z 173 | 18 mm of air to the skin's inside |
| Its way out | straight ahead, z 185 to 202 | nerv's resistor plug 3.5 above. About 25 mm to the skin's inside. **Outlet in the skin and its duct: not drawn** |
| **Place for a second blower** | -24 to 28.5 / -77 to -62 / 148 to 200.5, outside the right rail | inlet to the skin with 5 mm of air, right rail 1.3. **The front right post and its tab stand 14.5 mm ahead of its outlet,** so it needs a bent duct |
| **Small brake channel's resistor,** one closed one, about 50 x 30 x 16 (brake, guess), proposal | -45 to -29 / -25 to 25 / 240.5 to 270.5, upright on the back crossbar, facing forward | **pack 29 with the shield between, shield 11, battery wires 32,** shoulder motors 11, gryp's way to the jammed bolt 6.5. hart hasn't agreed yet. On the right rail it doesn't fit, 0.7 to the skin and 7 to the pack |
| Battery wires, 7 mm each: up from `J1` over the front bar | 34 to 66 / -37 to -23 / 242 to 249 | bar 1.5 |
| to the left over the shield | 27 to 41 / -37 to 54.5 / 233 to 240 | shield 3.5, bar 2, post 2 |
| down beside the shield | 27 to 41 / 47.5 to 54.5 / 206 to 240 | motor 4.9, post 2 |
| back over the blower | -19 to 41 / 47.5 to 54.5 / 206 to 220 | blower 3.5, pack 6, post 2 |
| down into the pack's plug | -15.5 to -8.5 / 47.5 to 61.5 / 186 to 220 | left rail 1.7, blower 2: fixed guide |
| nerv | 90 x 135 mm, y -47 to 43, z 95 to 230 | |
| nerv's plugs | left edge in front: `J14`, `J11`, `J12` as before, brake resistor z 205.5 to 220. Left edge at the back: blower, z 124 to 132. Top edge: `J1` y -45 to -15, supply's mark y -14 to 0 | resistor plug: post and tab 1.1 |

- **The low place on the left (z 90 to 144.5) is no longer the second blower's.** The front plate has to reach the left rail there, see below, and nerv's `J11` and `J12` stand in front of its outlet.
- **How much heat the pack gives to the air in one walk, by hand:** 19 W into 1.25 kg warms it by about 18 C in 20 minutes. At 0.2 to 0.3 W per degree (a rough sum for the whole pack) that's 0 W at the start and about 4 to 5 at the end. An aged pack, 29 W, warms by about 21 C in 15 minutes: 4 to 6 W. A pack that starts warmer than the air gives more. So for the air of a single walk the pack counts about 5 W, not 19. Everything else is about 14 W: nerv 6, neck motor 4, motor electronics 3.6. **Together about 19 W, at 1.7 CFM about 20 C above the room if the walls shed nothing: just at the 50 C limit in a 30 C room.** So one blower may be enough for a walk. Only the heated box can tell.

### Side frame: ribs, crossbars, steel down past the rails' ends (rose, found by lymb, 23 December)
**Proposal, by hand, nothing drawn for making. It replaces "ribs alone": the rail wasn't the weakest place.** lymb found that at z 206 the whole load goes through two aluminium tabs, 12 x 5.4 mm each. The posts' older factors (3.7 and so on) had only the local pull between lymb's screws in them, not the bending of the whole frame.

`side_frame.mjs`, both uprights, neck plate and crossbars as one flat frame, worst of both arms or one, deck hinged or stiff, push from either side. Factor to yield at z 206, where the rails end, and in the posts at z 232, sideways bending only:

| | In the support: 10 N.m, 446 N | 50 N.m, 446 N | Worst fall: 105 N.m, 900 N | Neck plate moves then |
|---|---:|---:|---:|---:|
| As drawn before | 1.1 / 3.5 | 0.8 / 2.5 | **0.4** / 1.2 | 23 mm |
| Front plate reaches both rails | 2.4 / 21 | 1.5 / 8.9 | 0.7 / 4.3 | 1.8 |
| and steel down to z 176 | 7.4 / 14 | 4.6 / 7.9 | 2.2 / 3.8 | 1.3 |
| **and two crossbars at z 232.5 to 240.5** | **9.4** / 31 | **6.7** / 13 | **3.3** / 6.4 | 1.0 |

**With lymb's fore-aft bending on top (about 13 N.m per post) the worst fall is left with about 2.5 at z 206, and about 1.8 at the front left, which is only 9.5 mm wide.** Without the screw holes. With them:

**At a screw hole in the strap, by hand** (net section, fore-aft bending included; in brackets with a stress peak of 1.6 for a plate with a hole, a rough book value):

| Strap | Load | 12 wide, M5 | front left, 9.5 wide, M4 |
|---|---|---:|---:|
| 6 mm | in the support, 10 N.m | 3.8 (2.6) | 2.7 (1.9) |
| | in the support, limp arm falls onto its stop, 105 N.m | 2.2 (1.5) | 1.6 (1.1) |
| | worst fall outside | 1.5 (1.0) | 1.1 (0.8) |
| **8 mm** | in the support, 10 N.m | 5.2 (3.6) | 3.8 (2.7) |
| | **in the support, limp arm falls onto its stop** | **2.9 (1.9)** | **2.2 (1.5)** |
| | worst fall outside | 2.1 (1.4) | 1.5 (1.0) |

**The limp arm belongs to the support too:** nerv's trip switches everything off, arms included. So the straps should be 8 mm where the skin allows it, 7 at the back left. **The worst fall outside the support is not proven.**

What the frame needs:
1. **Front plate screwed to both side rails and to the deck.** On the left at z 90 to 146, below the blower. Without it the rest doesn't help enough.
2. **Two aluminium crossbars** from left to right post, 8 high, z 232.5 to 240.5: at the back x -55 to -45, in front x 43 to 52. 3 mm to the shield, 2.5 to nerv. They take the brake board's old level. They're counted as stiffly joined to the posts.
3. **Steel straps, 8 mm (7 at the back left), instead of the aluminium tabs,** down outside the rails to z 176, one M5 below z 206 and one above. The rails get as wide as the straps there. With that, 3.4 mm to the skin's inside at the back left, 4.6 at the front left, 6 at the back right. Not calculated: how the strap's end passes its bending on into the 3.2 mm rail, the screws themselves, the front plate's own strength. The front right post already goes down to z 176.
4. **Side rails with ribs:** milled `6061-T6`, 3.2 mm, ribs 10 mm high and 5.4 wide on both upright edges, outward, lower below z 110 (4.5 mm at the deck's back edge). Rail and ribs end at x 42.5 where straps or the front right post stand (lymb: they overlapped by 1 mm). For the rail alone, `rail_openings.mjs`: factor 2.3 in the worst fall, 0.6 without ribs.

**Until audit has said yes: no raised arm at all on the narrow frame, arms tied down or left off** (coordinator, 23 December, in `DECISIONS.md`).

### Air round the pack, wires and sheet (audit, hart, kore, 23 December)
Box check, nominal. **The first three rows of the table are accepted and in `places.ts` since 23 December, the wires aren't yet.** The rules count until the gas test.

**Rules (audit with hart):** 1 mm of swelling on every side of the pack (an allowance, no published figure) plus 2 mm of tolerance. After both, 3 mm of air stay to everything that can burn or carries current: blowers, battery cables, capacitors, their wires. Front plate and right rail: 4 mm as drawn. Back right tab: the 1.5 mm left are fine as a plan.

| Place | Now | Proposal |
|---|---|---|
| Front plate | 3 mm | 1 mm forward, x 41 to 43. nerv's board moves with it |
| Right rail | 3 mm | 1 mm out, y -60.7 to -57.5, 7.9 to the skin's inside. The step to its tabs grows |
| Blowers, battery cables | 0.5 left, 2.5 missing | **Moving everything on the left out by 2.5 is too much:** the rail keeps 2.6 mm to the skin's inside, the resistor cover 4.7 instead of 6.8, with 2 mm of tolerance too little for its 4 mm. Moving the pack right instead uses up the back right tab's air and brings the right capacitors under 10 mm. **So: 1 mm out** (blowers, left rail, cover: 3.7 mm rail to skin, 5.9 cover to skin) **and a fixed stop between the pack's guide and the blowers' sheet** that brings the tolerance there from 2 to 0.5 mm. **audit: yes, as a plan.** The 0.5 mm are measured on the real parts before the gas test, together with hart's swelling. The stop is metal or keeps its shape in heat, touches the pack only at its edge, never a cell, and has no edge towards the cables. It isn't drawn. **Cover: 4 mm have to stay with 200 N on the skin.** So the ribs start at the cover's mount or the frame, not at its hot face. brake recalculated the heat with 5.9 mm, audit said yes. **The skin's plastic there has to soften above 125 C by its maker's sheet,** the worst fault gives up to 117 at the skin |
| Capacitors | 10 mm | enough |
| Capacitor and resistor wires over the shield | 3 mm | underside at z 234 instead of 232.5, and tied to a stand on the shield's edge so that they rise and fall with it. 4.5 mm = 3 + 1 swelling + 0.5 for the tie, measured too. audit: yes. **The stand (hart):** steel, on the shield's steel next to one of its fixings, ties of steel or glass cord. 20 N at the wires, no lasting bend. The shield hangs on the frame, not on the pack, fixed on one side and in slots with at least 1 mm of travel on the other, because it grows about 0.8 mm at 500 C. On the slotted side the stand slides along the wires, so they get 2 mm of slack there (hart). The 3 mm of air stay with the slack pushed all the way down. Capacitor wires: at least 8.6 mm to the shoulder motors |

**Resistor wires:** each gets its own glass fibre sleeve (hart), about 5 mm outside. It doesn't count as the second insulating layer (audit). Four side by side at x 16 to 32 then hit the shoulder motor at z 234. **In pairs they fit, brake said yes: x 21 to 31 and x -32 to -22,** 2.6 mm to the motor in front and 3.2 at the back, 2 to the capacitors' wires, with a rib between them on the same stand. A+/A- in one pair, B+/B- in the other. The two wires of a pair stay together all the way.

**Vents:** nothing extra at pack and shoulder motor (hart), as long as no hole, seam, plug or cable of the pack is within 20 mm of the gap at x 0 and no motor plug or cable within 30. The pack's plug ends 21 mm below the capacitors. lymb's motor plug points back, about 40 mm away by hand. **Not checked:** whether the RS02's housing is closed there. Until lymb shows that, a small mineral sheet under each motor is planned (hart, audit). **hart and brake want a splash sheet at both gaps, L-shaped, rigid mica:** a stand between gap and board, a foot under the gap with a lip at its outer edge, open at the top. Box check, x -20 to 19, 1 mm thick. **No notch in the rails** (hart, audit: they carry the shoulder), so both parts are fixed to the rails:

| | Left | Right |
|---|---|---|
| Stand | y 46 to 47, z 203.5 to 234 | on the rail's top, y -59.5 to -58.5, z 206 to 232 |
| Foot | y 46 to 62.7, z 203.5 to 204.5, lip at the rail up to z 205.5 | none, the rail is the wall |
| To the capacitors' bodies | 4.6 beside, 2.5 below | 4.1 beside |
| To the shield | 4.5 | 5.0 |
| To the pack's case (hart, audit: 4 are enough for mica) | 4.5 | 5.0 |
| To the shoulder motor | 2.7 | 2.5 |

- The vents sit in the middle of the end faces. The left one's middle is 3.3 mm inside the rail's inner face, the foot about 11 mm below it.
- **What still drips outside:** on the left, past the rail, onto the top of the resistor cover (brake is asked whether that's sealed). On the right it runs down between rail and skin, where my boxes show nothing.
- The blowers' box has to end at z 202 (kore is asked).
- **Small sheet under the shoulder motors:** left y 50 to 62 at z 229.5, right y -61 to -54.5 at z 230. About 2 to 3 mm to the motor, 1.1 to the shield on the right.
- **audit's conditions:** both pieces held mechanically, also when a capacitor opens, and not by the capacitors' sleeves. The capacitors can't creep together: the 4 mm between the vents count after tolerances. Nothing else in or over the gap. By my boxes kore's cables don't cross it on the new way over the board, on the old way they would.
- **audit on top of that:** at least 1 mm stays to the case at worst, the holder comes no closer than the sheet, doesn't burn and holds with one fixing loose. No gas opening gets narrower. Rivets with the flat head towards the pack (hart). Not drawn.
 The brake board isn't above the gap: its edge is at y 40, the capacitors start at y 51.6 and -63.6.

**Lower gas opening's field:** has to open at 0.01 bar, at the latest at 0.02 (hart). That's 1.3 to 2.6 N in the middle of 13 cm2, more if the field is bigger (0.13 to 0.26 N per cm2). 10 g or less, swings fully clear and stays open, on its tether, never off from walking or a knock. Check: ten times cold, ten times at 55 C.

**Sheet over the brake board** (kore, brake, audit): solid, flame-rated, for 130 C, at least 0.5 mm, 10 mm wider than the bundle on both sides.
- **At z 242.5 to 243:** 3.4 mm over brake's parts (tops at 239.1), 1.4 after 2 mm of tolerance. That's brake's figure. 1 mm to the cables, 2 to tray 1. **kore's bundle is 5 mm thick, not 4, so it moves up to z 244 to 249:** 3 mm to both trays.
- **Width: y 13 to 37 fits,** 2.4 mm to the shoulder motor. **In the swing only to y 41, not 45** (1.0 to the motor). The board itself ends at y 40.
- **Held in four places:** two under tray 1, where it runs on as tray 1's own sheet, and two tabs that nerv's front plate gets at its top edge, y 14 to 22 and 28 to 36, x 40 to 42. 2.5 mm to the brake board. The front plate has to grow upward for nerv's bigger board anyway.
- The two free edges between tray and tabs are about 65 mm long. Whether 0.5 mm is stiff enough there when someone pushes on the cables isn't calculated.
- **kore's two cables from tray to tray:** x -25 to 45, y 18 to 28, z 252 to 257 is free, 6.5 mm to the motor, clear of gryp's lock. Each tube fixed at one tray, sliding at the other.
- **Clip on the front left post:** rounded, no edge at the cables. The blowers' two joints go below it on the post, one above the other: up to 6 x 6 x 20 mm each, z 206 to 246. With nerv's 90 x 135 mm board 5 mm stay round them.

### Neck foot, skin hole and head turn (rose with gryp, 22 December)
- **Foot 75 mm, -0.1 / +0. Hole in the skin 82.4 +-0.2, its position +-0.2.** The skin's top piece is centred on the edge of gryp's lip ring at r 52.
- **Slit around the foot at worst about 4.15 mm.** Audit allows up to 5 for the first robot. **Before anyone gets near it: 4 or less, or closed.** In a hard fall about 0.1 mm of air is left at worst, so it may touch once.
- **The head turns 90 degrees to each side,** end stops at about 95.
- The skin near the neck isn't finished before skul's neck drawing is there.

## Neck 2a, "soft foot", sunk into the chest (by hand and box check, 22 December)
skul's sketch: turn motor in the neck, 57 mm visible if it stands on the skin. **Nothing chosen by Cam yet, nothing drawn.** Head shape and chest skin are the renders of 22 December, distances good to about 1 mm.

| Sunk by | Visible | Chin to chest, 35 down | Back of the head to chest, 22.5 back | |
|---:|---:|---:|---:|---|
| 0 | 57 | 40.3 | 38.4 | |
| 10 | 47 | 30.3 | 28.4 | just enough for a finger, 27.8 needed, but the catch ring doesn't fit |
| 15 | 42 | 25.3 | 23.4 | **too little,** stops would have to be about 31 down and 16 back |

- **Lock with its catch ring (r 35.7): at most 40 mm below the plate's top,** then 5.6 mm or more to the shoulder motors with 15 degrees of lean. At 45 it's 4.1 in the worse case, 5 are needed.
- **The catch ring decides (gryp, by hand): it needs 24 to 25 mm of height under the lock,** 18 of it travel. Sunk by 10 only 17 are left. **So this neck stands on the skin, sunk by 0 mm.** gryp's rough section has the ring's lip beside the flat lock: lock and ring end 39.5 mm below the plate's top, and they lean about a point 6 below it, 35.7 to the side.
- **That section checked (nominal, all directions, up to 15.3 degrees):** 8.8 mm to the shoulder motors (5 needed), 3.3 in the plate's hole of 80, 18 to tray 2, 30 to posts and tray 1. **Hole in the skin 84:** the foot keeps 1.5 mm, at 82 only 0.5. Upright, the foot is 75 across, so a ring of 4.5 mm stays open around it. How that's covered isn't settled.
- **The lip may be a ring of its own in the plate's hole,** screwed on from above, instead of hanging on legs. It has to stay clear of the latch's notch. By hand about 1.2 kN at the lip, up on one side and down on the other. The plate isn't recalculated for it.
- **Everything above the lock leans along:** foot, neck, motor and head (gryp).
- **The robot gets about 10 mm taller than simulated,** with the turn motor higher as well. By hand the whole body's weight centre rises by less than 2 mm. It goes into the runs with the measured friction.
- **Foot 77 mm across, sunk 10 and leaning 15 degrees, needs about 88 in the plate and 84 in the skin** (80 and 82 today). That weakens the plate, by scaling to a factor of about 1.6 to 2.1. The latch at r 46 would be 2 mm from the hole's edge. **With the foot at most 70 across below the skin today's 80 stay.**
- Posts 28 mm or more away, trays 15, coil and cable up to r 15 down to 65 mm.

### Longer chin (Cam chose 12 mm longer, underside straight and level, 22 December)
**Working basis, best so far for Cam but not confirmed as final:** neck 2a's successor, one long curve, foot 75 mm across, 57 mm visible, standing on the skin. skul's bent mesh against the chest skin, head turned 0 to 90 degrees, points good to about 1 mm. **A large man's FLAT hand needs 40.3 mm: 37 for the hand and 3.3 of tolerance.** With the thumb or as a fist it needs more. So this gap makes a squeeze less bad, it doesn't make the spot safe (audit). Smallest distance from head to chest:

| Nod | Chin as before | **12 mm longer** | 18 mm longer |
|---|---:|---:|---:|
| 15 down | 50.6 | 45.3 | 40.2 |
| 18 down | 49.4 | 43.0 | 38.0 |
| **20 down** | 48.7 | **41.5** | **36.6, too little** |
| 21 down | 48.3 | 40.8 | 35.9 |
| 22 down | 47.9 | 40.1, too little | 35.2 |
| 35 down, the old stop | 40.3 | 32.0 | 27.9 |
| 18 back | 41.8 | 41.8 | 41.8 |
| 20 back | 40.2 | 40.2 | 40.2 |

- **12 mm fits with the front stop at 20 degrees at most,** 1.2 mm to spare. The rear stop goes to 19: at 20 it's exactly at the limit.
- **18 mm would need the front stop at about 14.**
- The 3 mm of extra skin planned at the shoulder caps don't change that.
- **Decided (audit): the first robot keeps 20 down and 19 back,** nobody is within reach of its head anyway. **Later, before people may get close: the hand counts as 40, so 43.3 mm on paper, 17 down and 16 back.** Or 20 and 19 stay, if a 40 mm block slides through freely on the real parts with the head pushed against its stop with 50 N. The hard stops are separate parts that can be swapped.
- **Neck leaning in a hard fall, 12 mm chin,** smallest gap head to chest over all directions: at 20 down 40.8, 39.3 and 37.2 mm with 5, 10 and 15.3 degrees of lean, at 19 back 40.0, 38.6 and 36.9. So the head doesn't hit the chest then. Enough for the first robot (audit).
- **Later, before people may get close (audit): the 43.3 mm also have to hold with the neck leaning.** Or it has to be shown that the neck only leans that far in a hard fall and springs back by itself. Today's ring stays bent, so at 17 and 16 this is still open. All of it is repeated with the final shapes of head, neck and chest.
- The gap between chin and neck isn't part of this.
- **Softer chin (Cam, 23 December): these gaps stay as they are.** No point of the new head is lower or further out than with the 12 mm chin, the corners only rise (skul, compared on a 0.5 mm grid). The nodding part is about 907 g, 8.7 mm behind and 45.6 above the nod axis, under 2 mm from before, so the simulations stay too.
- **Between chin and neck, just outside the opening, audit's rule "25 mm or never more than 4" isn't met.** The space opens like a wedge and closes when the head nods, before the change too. A bench test has to show that a finger slides out by itself (skul's `FINGER-SLIDE-TEST.md`, a draft). Until then nobody goes near the head.

## Places for the panel and kore's two trays, neck plate at +110
**Retired: Cam dropped the panel on 23 December, and both trays with it.**

Script `places.ts`: boxes, nominal sizes, against pack, shield, boards, posts, shoulder motors, skin and gryp's leaning lock with its free zone. **All three fit together, on paper.** This replaces the older place at the front, which nerv's bigger board and the deeper neck motor have taken.

| Part | Place | Least room |
|---|---|---|
| **Tray 1, module,** 30 x 44 x 61 outside | **lying flat behind the neck, over the brake board's rear edge:** x -69 to -25, y -33 to 28, z 245 to 275 | 2.0 mm, to the way for the jammed bolt |
| **Tray 2, board,** 41 x 31 x 14 | **upright in front of the neck, left:** x 45 to 59, y 6 to 37, z 252 to 293 | 12.7 mm |
| **Panel with the button,** 60 x 30 x 8 | **on the back wall, upper left, standing upright:** y 30 to 60, z 234 to 294 | 1.5 mm, to the skin |
| nerv, 90 x 110 | front, y -55 to 35, z 121 to 231 | 19 mm to the left front post |
| Brake board | over the shield, z 232.5 to 240.5 | 4.5 mm to tray 1 |

- **The panel has to stand upright.** Lying, as planned before, it doesn't fit beside tray 1.
- **Panel, details (kore's trial placement, on paper):** box x -66 to -58. Holes in the back wall at y 48.5: light z 279.5, sounder 265.5, button 253. Nothing of the body is in the way there, about 4 mm from the box to the wall's inside. They can still move a few mm, and how they look is Cam's.
  - Behind the board parts up to 1.5 mm. Solder pins up to 5 mm, but only at y 31 to 51. **At y 52 to 60 runs the steel post, 3 mm behind the box:** no pins there, and an insulating sheet.
  - **Blower and sensor plugs point into the chest** (kore), y 30.5 to 37, z 251 to 287. 2.5 mm to tray 1 beside them. Plug and cable bend together up to 13 mm behind the box, then 5.8 mm are left to the shoulder motor. The cables bend outward, stay at y 52 or less because of the post, and are tied down.
  - **Toward the wall:** nerv's plug at the top, y 38 to 52, is 4.35 mm high (JST's sheet, a guideline), so it ends 0.05 mm inside the box. **Keep at least 1 mm free in front of it.** The 5 V plug at the bottom may stick out 2 mm, up to y 51. That's 6.4 mm above the board, its real height is still open.
- **Way for the jammed bolt (gryp):** 15 mm wide from the rear hatch to the middle, z 277 to 290, right above tray 1. A pull wire is enough.
- **No cross strip at the back at z 268 to 276.** The posts' strength is worked out without it.
- **Room kept for tray 2 to grow:** 50 x 40 x 18 mm.
- **Under tray 1 it can get hot:** about 65 to 70 C in 55 C air without a metal path, and about 105 C for a while in a fault (kore, by hand). So it needs an aluminium tab to cooler metal.
- **Not settled:** heat of tray 1 (brake board below, shoulder motors beside it), its metal so close over the brake board, cables, and how the trays are held. 2 mm is as much as the worst tolerances use up. **brake's conditions for tray 1:** aluminium only, no steel within 10 mm of a coil, a fixed insulating sheet under it for 94 V, and it can't sag.

## Heat at the neck plate
By hand. While walking 45 to 55 C, a guess, because the shoulder motors heat the same metal.
- **At most 55 C in normal use and 65 in a fault** (hart, for the head's battery). kore's module isn't on this plate any more, and the thermal fuses in its tray only open at 89 to 95 C, so **they don't protect the plate.** The panel's sensor on the plate reports to nerv, and nerv acts at 55 and 60 C. The motors need a limit of their own for the same 65.
- **No surface a person can reach may burn** (requirement). The plate stays covered. Skin lying right on it would get about 52 C at 55. **With 5 mm of foam and a small air gap about 40, and 44 at 65,** in a 30 C room. skul's limit is 45. In a 35 C room about 3 more. The neck's metal ring isn't covered by this.
- The chest sucks its air in round the neck, so warm air doesn't rise into the head while the blowers run. Those slots aren't drawn for the new neck.

## Chest air when both blowers are dead
**Rule (coordinator):** each blower gets its own speed signal, one dead blower is noticed while the other still runs, and with both dead the robot sits within a minute. Skin in ASA, flame-retardant polycarbonate near heat, no PETG in the chest.

By hand, a rough model, nothing measured. Start at 35 C in the room, 31 W while walking, 6 W after sitting with the motors off, heat soaking out of the shoulder motors included.

| | Hottest air, average | How long over 60 C |
|---|---:|---|
| **Sits within a minute, motors off** | **about 55 C** | never |
| Takes 10 minutes to sit | about 64 C | about 17 min |
| Keeps walking, the rule fails | about 87 C, up to 95 at the shoulder motors | until someone stops it |

- **So the 85 to 95 C only come if the rule fails.** With the rule the plastic stays under its limit. Close to the shoulder motors it can be up to 20 C hotter, a guess.
- **Plastic, my pick:** ASA for the chest's skin. Flame-retardant polycarbonate for the shoulder caps, the top and the part in front of the power module. Softening under load by the makers' sheets: [ASA](https://polymaker.com/wp-content/uploads/lana-downloads/PolyLite_ASA_TDS_EN_V5.4.pdf) 100 C, [another ASA](https://cdn.shopify.com/s/files/1/0658/6459/7724/files/TDS_ASA_Filament.pdf) 86, [PC-FR](https://cdn.shopify.com/s/files/1/0672/7306/4714/files/PolyMax_PC_FR_TDS_EN_V5.4.pdf) 107, rated UL94 V-0. No PETG in the chest.
- **Limits then, with 15 to 20 C of margin:** ASA 70 C for good and 80 for a minute, PC-FR 90 for good.
- Nothing gets printed for the chest before this is measured. The heated box measures the same case.

## Rear hatch
**Condition (kore):** whoever unplugs the USB cable must not be able to reach anything with 48 V, with the battery still plugged in. So the socket sits in the hatch's outer face or has a closed wall behind it. Not laid out.

## nerv's board, first result
nerv asks for **80 x 110 mm** (88.5 high before), the same thickness, and about 50 mm to the side for the battery plug. The sums here are for 5 W. **nerv now plans with 6 W,** maybe 5 after savings, and by hand gets 81 C at the breaker with air only in front, 72 with air behind too (more than 3 CFM). Both get tested. All sums by hand, +-50 %, nothing measured.

- **Height: it fits in the box check,** with the lower edge at z 121 as before: board to z 231, upper plugs to about 256, neck plate from 290.5. The chest's skin up there isn't drawn yet, so the room in front of the upper plugs is open. 70 x 125 would end at about z 271 with its plugs, which is tight.
- **Air: at most 45 C along the front.** That needs an air guide, so the board gets the air right after the neck motor, before pack and rails warm it. Then by hand, with 5.9 W from the neck and 5 W from the board:

  | Air after the board | 30 C room | 35 C room |
  |---|---:|---:|
  | 3 CFM | 37 C | 42 C |
  | 2 CFM | 40 C | 45 C |

  Without a guide it can mix with the leaving air, up to 50 or 55 C at 3 CFM. A gap 80 mm wide and 11 deep gives about 1.6 m/s at 3 CFM and 1.1 at 2, if all of it goes through there.
- **A raised spot on the front plate, about 40 x 25 mm, takes 5 W out of the board** through a soft pad. The plate passes that on to the rails at about 4 K, the pad adds 2 to 5.
- **But the shoulder motors heat the same metal.** For walking with the arms down I'd expect 45 to 55 C at the plate, a guess. With the arms held out it goes toward the rails' limit of 60, and then the spot doesn't help. Open: keep nerv's plate apart from the shoulder motors' mount, or limit the arm time. Bench: the heated box, see [`../BENCH.md`](../BENCH.md).
- **Still too warm in the worst case:** nerv gets about 75 C at the breaker in a 35 C room without help from the plate, and its first warning comes at 70. In a 30 C room about 70.
- **nerv lowers the load in steps before anything trips** (planned, not written): 70 C warning, arms down, a walk ends within 30 s; 80 C sit; 95 C the hardware switches off and the robot drops. Whether a walk always ends within 30 s isn't simulated.

**Battery plug, latch and frame (coordinator, hart):** in a shake and drop test no signal contact opens for more than 0.1 ms and no power contact for more than 10 microseconds (nerv), also with worn contacts, dust and moisture. Frame and latch carry the pack's whole weight, never the contacts. The robot's half of the plug floats and moves with the pack.

### Bigger board (nerv asks, 23 December)
nerv needs about 12,000 mm2 ([BOARD_OPTIONS.md](../../electronics/nerv/BOARD_OPTIONS.md) on #50). Box check, nominal, nothing moved, the outside of the chest stays. Counted: board 9 mm in front of the plate and 1.6 thick, 6 mm of parts behind, 11 in front. Tolerance is 2 mm at worst.

| Size, wide x high | Least gap | |
|---|---:|---|
| 90 x 110 | 5.6 mm | |
| 90 x 125 | 4.4 | |
| **90 x 135** | **3.4** | skin at the lower corners, blowers 3.5. y -47 to 43, lower edge at z 95 |
| 95 x 126 | 3.5 | |
| 100 x 120 | 1.5 | blowers and skin. Too little with tolerances |
| 120 x 100, 135 x 90 | 0, no | posts, rail |
| 90 x 80 and 90 x 70 behind each other | no | 82 mm needed from the chest's middle, 70.5 there. Plates not counted |
| the same above each other | 2.7 | without any gap between them |

**For 90 x 135:**
- **The front plate grows** to about y -50 to 43 and z 230, 2.5 mm to the capacitors' wires. It's 1 mm less at z 231.
- **Every plug has to be arranged again.** Room past the edge, 1 mm of air kept, lower edge at z 95:

  | Edge | Plugs 11 mm high | Flat ones, 4.3 mm |
  |---|---|---|
  | Left, z 95 to 115 | 10 mm | 23 |
  | Left, z 115 to 175 | 19 to 24 | 28 to 32 |
  | Left, z 175 to 230 | 26 to 28 | 34, above z 195 only 10 |
  | Right, up to z 175 | 6 to 20 | 19 to 28 |
  | Right, above z 175 | 11 | 11 |
  | Top | free at y -45 to -15, 21 further left (tray 2) | |
  | Bottom | 7 to 13 | |

  So the battery plug (50 mm) needs a notch about 25 to 30 mm deep, and plugs of 27 mm on the left sit high up or in small notches.
- Pushed up by 9 mm (z 104 to 239) the bottom gets 16 to 22 mm and the top 12 under tray 2, with 3 mm to the capacitors' wires.
- **Right edge again, per 10 mm** (front plate 1 mm forward): upright plugs of 11 mm get 9 mm at z 100, 13 at 110, 16 at 120, 17 at 130, 19 at 140, 20 at 150, 21 at 160, then 11 from z 170 up. Flat plugs on the back get 24 to 31 below z 170 and 11 above, because the front right post starts at z 176.
- kore's cables stay where they are, 5 mm away.
- **Battery plug `J1` without a notch: at the top edge, y -45 to -15** (nerv's wish, 78 % full instead of 82 to 83). 50 mm fit upright there, 16 mm to the neck. **OPEN, the way as listed here runs into the waist deck** (rose, 23 December, found afterwards: the deck lies at z 84 to 87.2 and wasn't in the box list). Two wires of 7 mm each:

  | Part | Place, x / y / z | Closest |
  |---|---|---|
  | From the plug to the left, under tray 2 | 57 to 64 / -15 to 50 / 234 to 248 | tray 2 and board 4 |
  | Forward past the front left post | 57 to 64 / 46 to 60 / 202 to 250 | post 2 |
  | Down behind the left plugs | 46.5 to 53.5 / 46 to 60 / 84 to 202 | blowers 1.5 |
  | Back under the blowers | -12 to 52 / 47.5 to 61.5 / 80 to 87 | left rail 1.7, blowers 3, pack 6 |
  | Up into the pack's plug from below | -23.5 to -16.5 / 47.5 to 61.5 / from 108 up | left rail 1.7, resistor cover 4.9 with the rail between |

  - About 350 mm long. **So no left plugs above z 200, and nothing of nerv in the strip behind the left plugs.** `J20`'s cable has to go another way.
  - Every other way leads past the capacitors' vents, a gas opening or the resistor cover.
  - **What would save it: an opening in the deck's left edge,** about x -20 to 54, y 46 to 62. The front plate's corner ends at y 43, so its load doesn't go through there. But the left rail then loses most of its joint to the deck. **Not calculated, and the deck isn't drawn for this chest.** Above the deck about 8 mm of height are missing.
  - **The other way,** over kore's trays at z 276 and down behind the back left post into the plug from above, passes the box check for one wire of 7 mm. The second wire, lymb's motor plug there and 11 mm to the upper gas opening aren't settled.
  - **hart: from below is fine, as a plan** until the plug is chosen and the dummy has shown the bend. Plug and its board go to the top of the box, z 112 to 182. **The bend goes forward, away from the pack's half,** and the pack slides in from behind and never gets there. **By hart's plug plan the wire is upright at x -12** (pack's half x -60 to -31, robot's half to -18, board to -16). With a radius of 25 it hits the lower blower's corner. **With 20 mm and the blowers from z 98 to 202 1.5 mm are left,** tried on a dummy first.
  - Last tie 50 to 60 mm before the solder joints, about 5 mm of extra length in the arc. The half has to move 1 mm every way with less than 5 N (dummy).
  - **audit's conditions for these two wires, because nothing switches them off:** at the narrow spots (blowers 1.5, left rail 1.7) a fixed insulating part sits between wire and metal. Each has its own sleeve, with something solid between plus and minus there. The 6 mm to the pack aren't touched. Nothing reaches a blower's wheel, even with one tie open. 50 N on each wire at every narrow spot, once with each tie open: no metal touched, no mark. The insulation stands the rail's worst temperature plus its own heating with 20 K to spare (brake gives the first figure).
  - **Not checked:** the chest's floor and whatever else is below z 84, bends, and the pack's real plug.
  - **Which way the air goes past the board isn't decided.** With the guide planned here it comes from the neck, so from above, and the breaker sits in the coolest air. nerv counts with air from below.
- Not checked: the air past the coils, real plugs and cables.

## Top of the torso, one shared interface (draft: skul neck, gryp chuk, rose torso)
Heights from the chuk's top face, up is plus.

| | Value | From |
|---|---:|---|
| Space in the chest for the turn motor, plugs included, wires leading down | at most 50 mm wide, 30 mm deep | skul, rose |
| Shoulder motors, nearest point to the middle | 43 mm at 0 to -10, 41 at -20, 39 at -30, neck plate at +85 | rose |
| Free at -30 to -40 | 66 mm across to the sides with 5 mm of air, about 120 front to back | rose |
| Widest round part with 5 mm of air | 76 mm at 0 to -10, 73 to -20, 69 to -30. With the plate at +65: 69, 66, 62 | rose |
| Head's underside | +44 mm | skul |
| Nod axis | +71 mm | skul |
| Crown | about +164 mm | skul |
| Chin at its lowest, every nod | about +27 mm | skul |
| Weight above the chuk | 1.9 kg to size for, 1.56 expected, see "Lock and catch ring" | skul, gryp, estimate |
| Balance of the nodding part | 8 mm behind the neck axis, 26 above the nod axis | skul, estimate |
| Chuk, ring you see | about 70 mm across with the neck's bearing in it (66 without), 78 if the contacts don't fit inside the ring | gryp, estimate |
| Chuk's fixed half in torso or base | within r 33 to the sides, up to r 39 at front and back for screws and latch, 0 to about -20 mm | rose's limit, gryp |
| Screws of the fixed half | four M4 at front and back. **Not fixed: r 36 is too close,** because the leaning lock needs a hole of about r 38. Probably r 42 | gryp, open |
| Force on the worst screw | about 1,100 N at 80 Nm, 1,950 N if one of the four doesn't hold | gryp, by hand |
| Turn motor's lower end | about -28 mm with an EL05 or RS05, plus about 3 for wires | gryp, estimate |
| Lock | latch and claws in torso or base, the neck has only lugs and flat pads. Holds without power | gryp |
| Wires below the chuk | come out at the back, about r 27, -20 to -28 mm | rose, gryp |
| Loads in a fall, 20 g | 25 Nm at the chuk, 5 Nm at the nod axis | skul, rough |
| 100 N pulled | 16 Nm at the chuk (at the crown), 10 Nm at the nod axis (at the chin) | skul, rough |
| Heat of three motors close together | **open** | rose |
| Does the neck motor block the gas path or a barrier? | **open** | hart |

**Chuk, first figures (gryp, by hand, nothing drawn or tested):**
- **Width, against rose's box check (71 mm shoulder, 5 mm of air):** round parts may be about 69 mm across in the top 10 mm, 66 down to -20, 62 down to -30. With the neck plate 20 mm higher (rose's proposal, Cam hasn't seen it) it's 76, 73 and 69. Mine are 69 to 70, 65 to 66 and 62. **So with the higher plate about 3 mm are left on each side, without it nothing.** Only with screws and latch at front and back, and with the contacts inside the ring.
- **Turn motor: RS05 first, EL05 as fallback, the Damiao DM-J3507 is out.** The neck motors are on nerv's port 6, on the same bus as the legs. That reaches 56.1 to 57.6 V in strong braking (brake, calculated). The DM-J3507 allows 54, the two others 60 and report overvoltage there (makers' manuals), so about 2.4 V are left.
  - RS05: 1.6 Nm rated, 5.5 peak, 191 g. EL05: 1.8 / 6 Nm, 242 g. Both 46 mm across, 44 long, with the same plug.
  - **The plug sticks out to about r 33.** It needs a pocket under one of the lugs, where it turns along when locking. Not drawn. At that depth the round parts may only reach r 31, so the pocket has to end up at the front or back once locked.
  - The desk base needs about 33 mm of height with this motor, not 28.
- **Lock in a fall, all 1.3 kg above the chuk, side pull and straight pull both counted in full. 7075, never printed** (coordinator). By hand, yield 500 MPa:

  | | Worst lug at 20 g | Factor at 20 g | Bends for good at | Same, halved for corners and uneven contact |
  |---|---:|---:|---:|---:|
  | All three lugs carry | 495 N | 6.5 | 130 g | **65 g** |
  | One lug doesn't carry | 1,204 N | 2.7 | 53 g | **27 g** |

- **Latch:** has to stop about 5 Nm of turning at 20 g, 13 at 100 g (head 8 mm off the middle plus 3 Nm from the motor). That presses on its tooth with 24 and 63 MPa, so it isn't the weak spot. Whether it can jump out in a jolt isn't calculated for the new size.
- **Screws into the torso, one of them not holding:** worst screw 304 N at 20 g with six all round, 609 N with four at front and back. The steel isn't the limit, the thread in the torso is. If it holds 500 N (a guess for an insert in plastic), six are good to 33 g, four only to 16 g. **So the screws need metal under them.**
- **A real fall is far worse than 20 g.** rose, by hand: the torso's top hits at about 4.6 m/s, 109 g on average if the contact gives by 10 mm, 36 g at 30 mm. **So a cheap part breaks first, and a catch keeps the head on** (coordinator: yes, on paper).
  - **Where (new proposal): in the torso, between the neck plate and the lock's fixed half,** not in the neck. Then the desk base doesn't get deeper for it, and the used-up ring stays with the robot that fell. With the head off it's swapped from above, by the four screws.
  - **Breaks at 20 to 25 Nm** (skul wants it near 25): about 125 to 155 N pulled sideways at the crown, or 16 to 20 g. A fast nod is far below that, 100 N at the crown is 16 Nm, a 10 g stumble (a guess) about 12.5. **A hand leaning very hard on the head sideways can still break it.** That's the price for protecting the lock.
  - **What a breaking part takes out:** next to nothing. Pins that shear take about 0.6 of the 13.8 J the head brings at 4.6 m/s, 4 %. A ring that bends at 22 Nm through 10 degrees takes 3.8 J, 28 %. The rest has to go into the catch, and it needs travel for that: stopping hard on a solid lip would break the lock instead.
  - **So one closed ring that gives instead of breaking (proposal, replaces the straps):** a one-piece metal ring all round the joint that starts to bend at 20 to 25 Nm and gets stiffer up to about 80. Inside it a full flange sits behind a closed lip. So after the ring has given, the head is held all round by solid metal, whichever way it leans, and nothing can fail one after the other.
  - **A ring that gets stiff quickly needs less travel:** it starts at 25 Nm, reaches 80 after 3 mm and stays there, like a wall that folds. By hand:

    | Travel | Covers a fall at, up to 80 Nm | up to 50 Nm | up to 34 Nm |
    |---:|---:|---:|---:|
    | 5 mm | 3.0 m/s | 2.4 | 2.1 |
    | 7 mm | 3.6 | 2.9 | 2.5 |
    | **10.7 mm** | **4.6, rose's free fall** | 3.7 | 3.1 |
    | 12 mm | 4.9 | 3.9 | 3.3 |

    At 10.7 mm the head leans about 11 degrees, 31 mm at the crown. Whether a real ring bends like that, only bending real ones can show. It stays bent, so the lean shows it's used up.
  - **The price: up to 80 Nm on lock, screws and torso** instead of 25. In 7075 the lock has a factor of 2.0 with all lugs and only 0.8 with one lug not carrying. **So the lock is made of hardened stainless, 17-4PH** (coordinator): 4.8 and 2.0 in the hardest state (yield 1,170 MPa), about 4.1 and 1.7 in the tougher one (about 1,000). The worst screw gets about 1,100 N with four at front and back, 1,950 N with one of them out: M4 into rose's 10 mm of aluminium. rose gets a factor of about 1.7 for the plate, not confirmed. If that's not enough, the 80 comes down and with it the fall speed it covers.
  - **Stainless on stainless seizes.** 17-4PH on itself starts to at about 14 MPa (patent and coater's figures). Locking by hand presses with less than 1 MPa, but after a hard fall the halves could be stuck. So one half gets a surface treatment or is made of another steel, plus dry lubricant. Test: 20,000 cycles, with sand and rain (coordinator).
  - **Stainless on aluminium in rain:** it hardly seizes there, but the aluminium corrodes. So the plate is hard anodised, with an insulating layer under the lock and sleeves round the screws, and the joint is sealed. That cuts the electrical path to the frame, so the lock needs its own wire to it.
  - **Weight, estimate:** about 130 g for the torso's half and 40 g for the neck's, together about 170 g. In 7075 it would be 60 g. Bearing housing, contacts, latch and ring not counted.
  - **Room:** 10.7 mm of travel plus about 5 for lip and flange, so about 37 mm of depth in the torso. rose has 40 mm of depth and 66 mm of width free down to there, with the neck plate 20 mm higher. If there were only 12 mm in all, 7 of them travel, it covers 3.6 m/s.
  - **How it could sit (idea, not drawn):** ring and lip stand still under the lock and hang on two legs from the neck plate, one at the front, one at the back, where there's room. Only lock and motor lean, about a point 20 mm down. **Then nothing moves more than about 4 mm to the side,** 4 at the top edge and 3 at the motor's lower end, instead of 7. rose's box check has 41 mm to the side at -20, 39 to 40 at -30 and 38 at -37, about 60 at front and back. A ring standing still at r 33 has 5 mm of air there. **That's enough for hart (rose#221):** the 10 mm only apply toward the body battery and its shield. Toward the motor's case 3 mm have to be left in the worst position with tolerances, and no wire may run through that gap. So tolerances and any bulging of the ring or its legs may use up 2 mm together. **How far the ring bulges toward the motor in a hard fall isn't calculated yet (gryp).** For that the plate's hole has to be about 76 mm across, not 70, and that's where the plate is weakest.
  - **Decided (coordinator): the ring covers the full 4.6 m/s, in the torso under the lock.** Only if the width doesn't work, this smaller step comes back up: **a ring for 2 m/s,** because the first mini only moves in the support. Then the ring goes from 22 to about 34 Nm, the head leans about 5 degrees and the joint opens by about 5 mm. **7075 is enough for the lock then:** factor 4.8, and 2.0 with one lug not carrying. Worst screw about 460 N, 830 N if one of four doesn't hold. Depth in the torso about 31 mm. **A free fall is then not covered: the lock could break and the head come off.** So that neck may not leave the support.
  - **Power:** a thin seat wire across the joint tears within the first few millimetres and switches off the same way as an open lock. The other wires need about 20 mm of slack there, so they carry no load.
  - **A broken one shows:** the head leans, and the torn seat wire stops the next start.
  - **Gaps for a leaning head (hart, rose#221):** 10 mm free toward the body battery and its shield, counted from the leaning position, also if the head gets capacitors. At 11 degrees something 31 mm down swings about 6 mm to the side. Nothing may touch the fire shield over the body battery or come into the 20.5 mm above it. The head's gas openings stay free, at least 15 mm in front.
  - **After the ring has given, the head's battery counts as damaged** (hart), even if everything works: head off, no charging, no use, 24 h outdoors or in a fire-proof place without people, then the full service.
  - **Required (coordinator): the head shows a hard knock by itself,** also if it gets capacitors instead of cells. With the ring in the torso, the lean and the seat wire only mark the robot, and the head could go onto the next one.
    - **Seen from outside, without power:** a mechanical one-time shock indicator behind a small sealed window. It has to work in all directions, so perhaps two or three of them. **It belongs in the head, not on the neck cover (gryp, by hand; skul and hart agree):** when the joint leans, a spot 15 mm above the chuk only gets about 0.3 of the acceleration at the head's weight centre. With the ring at 80 Nm that's about 54 g up there and 16 g down here, so it wouldn't trip. **Place (skul, by boxes): under the crown, 135 to 150 mm above the chuk, 30 x 30 x 12 mm in all** for two or three of them, on the frame, window at the back or on top. Not promised yet, hart may need part of it for capacitors. Up there a leaning head gives about 1.3 to 1.45 times as much as at its weight centre: 72 to 78 g at the ring's limit, 33 to 36 g when set down hard at 1 m/s and tipping. **So 50 g at the indicator still fits, with room on both sides.** A knock straight down isn't increased.
    - **nogn stores the knock, nerv then refuses the start** on any robot. Only a service clears it.
    - **When it trips:** at 50 g for about 10 ms or longer (hart's proposal, a stop from about 3 m/s). A shorter knock may go over 50 g without harm, so the indicator's sheet has to give g and ms. Setting the head down at 0.5 m/s on something hard is 6 to 13 g on average, at 1 m/s about 25 g. As a rounded knock, 50 g for 10 ms is a stop from about 3 m/s, a free drop of about 50 cm. **So by hand setting it down hard doesn't trip it, but that has to be shown (coordinator):** set a dummy head down hard on a table, many times. 54 g is also only just above 50, so a bent ring always counts as a hard fall, even if the indicator hasn't tripped.
    - **The board can't tell how hard it was:** nogn's sensor ends at 16 g. It can store "hard knock" or a free fall of more than 0.3 s, and only while the head is on. **So the mechanical indicator is the one that counts,** and a bent ring always counts. Not drawn yet.
  - Proven only by breaking real ones on the bench.
- **The neck gets its own bearing, no fall load goes through the motor's** (coordinator). **Proposal: one crossed roller bearing round the motor, inside the chuk's depth, so the neck gets no taller.** 50 x 66 x 8 mm, 80 g, for example THK RA5008. The cover turns in it as a 1 mm aluminium tube round the fixed motor (r 24 to 25), 13 MPa at 25 Nm. By hand the bearing sees about 1.25 kN at 20 g. THK gives 7.19 kN as the lowest static rating of this series, so the factor is at least 5.7. It makes the ring about 4 mm wider. Its own data sheet and price still have to be looked up. Two thin ball bearings (50 x 62 x 6) side by side aren't enough.
- **Wires:** 16 contacts, as planned before: 48 V and ground for the head, both again for the neck motors, CAN, the network pair, two seat contacts, EN and STOP. The nod motor would share the turn motor's supply and CAN. nerv has to confirm that.
- **The head stays on when it's swapped (Cam):** it always has its battery and moves between robots and the desk base while running. So the head's side gets flat pads only, and none of them may carry voltage when the head is off, also with one part in the head broken. skul guesses 10,000 swaps over 5 years, so the contact test would have to run about 20,000. Cam hasn't given a number.
  - **Taking it off (nerv):** the current stops about 0.16 ms after the seat contact opens, but the contacts stay charged, port 5 for about 0.15 s, port 6 for about 9 s with 100 uF in the motors.
  - **Order (coordinator):** button, both ports off and discharged, light, only then the lock opens. The same goes for the head's port 5. The seat contact stays as the safety net.
  - **A small bolt blocks the lock while the pads are live (proposal).** Its coil hangs straight on the two ports' voltage, a spring pulls it back. So it needs no signal: voltage on the pads means blocked, no voltage means free. **A robot without power always lets the head go.** The coil also empties the motors' capacitors: at about 1 W it takes 0.7 s for 100 uF. Open: it lets go somewhere below 10 V, not exactly at 5. **Each port gets two separate diodes in series to the coil (nerv),** not two in one package. With only one, a short from port 6's side would feed the neck motors from port 5 after STOP, and that's a safety fault. A fuse or fusible resistor keeps a shorted coil from switching the head off. If the bolt sticks, a tool has to free it from outside. **If its coil is broken it doesn't block, so it gets checked at every swap, and the light stays** (coordinator). **A small switch shows whether the bolt is in** (nerv), read at every start and every swap. It has to pull in and hold at 27 V, the pack's lowest: there a plain coil only has about a fifth of its force at 57.6 V. With the head on, port 5 is always live, so the coil is always on: about 0.7 W at 48 V with 3,000 ohm. The real resistance follows once a coil is chosen.
  - **What's still live without it (nogn):** with all parts good the pads are under 5 V after 3 s. **With one part broken, 7 to 11 V from the head's pack stay on the 48 V pads.** nogn proposes a second transistor against that. Then the bolt could also stay shut for good with a broken part, so it needs the way to free it by tool. The pads get ribs between them, so a ring or a key can't lie across two of them.
  - **The motors' supply on the head's side gets a diode, or better a switch (nerv's idea):** one transistor that only lets current through in both directions while the head's own seat contact is closed. Then the motors' capacitors can't reach the pads, and braking energy still gets back to nerv. It has to open within 0.36 ms. It goes ahead of **both** neck motors, because both come off with the head. If the lock opens while they brake, the energy stays behind it, so a clamp for that rare case may still be needed.
  - **Checking it at every swap:** nerv measures how fast port 6 drops. Under 5 V in about 0.2 s means it works, seconds mean it's shorted: no light, and a message. **The bolt's coil makes that harder to tell apart:** through 3,000 ohm even a shorted switch gets 100 uF down in about 0.8 s, 30 uF in about 0.25 s. Proposal (gryp, nerv to check): switch port 6 off first and measure while port 5 still holds the coil, then its diodes block and the coil doesn't help. Only then port 5 off.
- **Above the chuk only flat strips fit past the motor,** and the turn needs a coil about 5 mm high above it. That's why the motor sits lower than the -17 mm in skul's sketch, and the desk base gets about 28 mm of height instead of 23 (coordinator).
- **Seeing whether it's locked:** a mark that lines up only in the locked position, and power only comes on once it's locked. **The contacts never open or close under 48 V** (coordinator): the seat contacts switch it off before the power contacts part. Not drawn.

## Two slim motors instead of the big one, one round (gryp)
**Outdated: Cam wants RobStride motors only. Kept as a record, see "Short neck".**

**On paper it keeps the neck at 47 mm, but the post gets wide instead of round, and both motors need drivers we'd have to build.** The boards only fit below the motors, and that costs depth. By hand and from data sheets. Not drawn, no parts asked for or ordered.

Both motors are Faulhaber 2214 BXT H with a 22GPT gearbox, 22 mm across, upright, side by side across the neck. One nods through a bevel gear, one turns the neck on a gear ring (26 to 56 teeth).

| | Nod, 108:1 | Turn, 44:1 and ring |
|---|---|---|
| Needed, body leaning 45 degrees, 20 % more weight | 0.30 Nm steady, 1.3 with a fast nod and 3 g | 0.3 steady, 0.4 fast |
| Motor gives | 0.76 / 1.7 Nm | 0.72 / 2.1 Nm |
| **Factor, steady / peak** | **2.5 / 1.3** | **2.5 / 5** |
| Heat while holding | 0.15 W upright, 0.4 leaning | less |
| Play | about 1.2 degrees, 2 mm at the crown | about 0.7 degrees, 1 mm at the face |

- **Room, first version, replaced under "Short neck"** (post 26 mm front to back and 52 across, narrow down to +14, round r 26 below): nod motor from +56 down to about +9, turn motor from about +49 to +8, gear ring under it to +2, round the outside the neck's bearing. Then one round driver board, the cable coil and the lock, down to about -30. **So the desk base needs about 33 mm, the same as with the RS05.** The plug problem is gone.
- **Look:** from the front the post is 52 mm wide, as wide as the cover, from the side 26 mm. The opening in the head's floor grows to about 54 mm in width.
- **Cells:** the turn motor's winding would end about 22 mm below the nod axis. skul gets 52 mm to the cells for 25 mm, so here it's a bit less, just above the 45. skul has to check that.
- **Nod speed, correction:** the motor gets weaker the faster it spins, which the factors above don't count. With a 3 g jolt at the top speed of a nod of 30 degrees in 0.25 s it's only 0.8, so the motor would give way. **Speed limit that keeps 1.5:**

  | Jolt at the same time | 30 degrees take at least | Top speed |
  |---|---:|---:|
  | up to 1 g (standing, desk) | 0.25 s | 225 degrees/s |
  | up to 2 g | 0.36 s | 156 degrees/s |
  | 3 g | not reachable, 1.4 even when standing still | |

  **Fixed limit (coordinator): at most 2 g on top of a nod, with the quiet gearbox.** Its factor there is 1.4, at 3 g only 1.05. Above that the motor gives way.

  Proposal: 0.25 s on the desk and while standing, 0.4 s while walking. For people both look like a quick nod. How many g walking really brings has to be measured.
- **If a jolt is stronger,** the motor gives way for a moment and the head moves by a few degrees. The angle sensor sits on the head's side, so it knows where the head is and goes back. The soft stop catches the end. Harmless, as long as the software doesn't fight it at full current.
- **60 V:** both motors are 24 V types. One step-down converter in the torso or base feeds both, so the bus peaks never reach them. The converter should be rated for 100 V (brake), and hang on port 6 so STOP cuts it. The motors' braking energy ends up on the 24 V side, so that needs enough capacitance or a small clamp of its own.
- **Power lost:** the turn stays where it is while the body is upright. The nod has about 0.07 Nm of friction by calculation against up to 0.19 Nm of weight, so the head sinks onto its soft stop, probably slowly.
- **Noise:** the makers give no figure. Looking around slowly the nod motor runs at a few hundred rpm, in the fastest nod at about 4,200. Metal gears at that speed will be heard. There's a quiet version of the gearbox, see "Short neck". Only a sample can tell.
- **Drivers (outdated, a fitting one is under "Short neck"):** the ones to buy don't fit. The smallest one found, moteus-c1, is 38 x 38 x 9 mm (51 V at most, $69), and in front of the motors the narrow post leaves no room. **They'd be our own design: one round board about 44 mm across and 6 high under the motors, for both,** turning with the neck. That's about as much area as one moteus-c1 on each side, for two motors under 1 A each. Plausible, not laid out. It needs CAN, safe switch-off and an angle sensor on each output.
  - **nogn has no room for them** on the head's boards, and wants no motor wires beside microphones and network pair. So it stays the round board in the neck. nogn would design it if the coordinator agrees, after comparing it with a finished driver from the motor's maker.
- **Wires:** beside the motors only two gaps of about 55 mm2 are left in the post. Round wires or strips up to about 8 mm wide fit, not the 20 mm ones from the old neck.
- **Bevel gear:** steel, 16 mm across, module 1. At the clutch's 2 Nm about 240 MPa in the tooth by a simple formula, fine for hardened steel. The gearbox shaft may carry 120 N sideways all the time, but gets about 190 at 1.5 Nm for a moment. So the pinion needs a second bearing.
- **Wobble:** the head balances at about 17 degrees down, so its weight changes sides there. **A light spring of about 0.12 Nm holds the play on one side while the body is upright and moves gently.** In a fast nod or with the body leaning it can still knock over. The spring costs torque: factor 1.8 steady when leaning and 1.2 at the peak, instead of 2.5 and 1.3.
- **Price:** the motors and gearboxes have no public price. Two moteus-c1 for comparison: $138. An RS05 brings its own driver.
- **Not checked:** the clutch's place in the head, wear and life of the gears, heat of the board.

**Compared**

| | Two slim motors | RS05 for turning, one slim motor for nodding |
|---|---|---|
| Neck | **47 mm**, post 52 wide and 26 deep | about 63 to 67 mm, post 31 wide and 26 deep (skul) |
| Desk base | about 33 mm | about 33 mm |
| Boards of our own | two, plus a converter | one, plus a converter |
| Plug pocket in the chuk | no | yes |
