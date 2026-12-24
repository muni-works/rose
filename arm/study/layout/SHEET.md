# Lymb mini: the arm's metal, 383 mm shoulders

**Do not make any of it.** Drawn and calculated, nothing built, nothing tested. This page: current state first, everything withdrawn or older at the [end](#withdrawn-and-older). Limits for J1 and J2: [LIMITS.md](LIMITS.md).

## Where it stands (2026-12-24)
- **The metal parts of both arms are drawn, exported and compared with their drawings.** 7075, screws, pins, bearings and J1's stop block are steel. One color all over, white or black.
- **Two soft aluminum pieces bend on purpose** in a hard fall, one at J2 and one at the elbow, and are swapped afterwards.
- **Normal hard stops: parts 4 and 5 don't hold J1's full stop.** At 199 N·m part 4 comes out at 0.7 to 0.9 to yielding, part 5 at 1.1 to 1.3, and that value still climbs with finer blocks. They had only been run with 75 there. **So no arm above 60 degrees on any robot, powered or lifted by hand and let go** (coordinator). **What really happens when one arm falls limp from 60 degrees: it lands on one of J2's soft arcs, 49 to 89 N·m, not on J1's stop.** There the arm's parts have 1.6 and up with an empty hand. The elbow's stop ring has 1.24 there at the worst, its goal is 1.2. [Which part was run against which stop](#every-part-against-every-stop), several places are still open.
- **The worst simulated falls aren't shown to hold** at J3's output and at J4's housing screws.

**First robot:** it stays on the hoist. One raised arm at a time, 60 degrees at most, **elbow at most 8 degrees on both arms, hands empty** ([why](#j3-without-power)). No powered J1 above 105 until the check over all four joints exists. J2 slows down toward its ends, and a stuck motor there is noticed, before J2 is powered for the first time. **J4 and everything after it gets no power through the arm's cable from a port or the battery, only from the current-limited bench supply, until Cam and the coordinator have decided in writing how its thin wire is protected.** After that the program also limits the current in the wires ([table](#currents-for-the-program)). After every fall: the checks [below](#checks-after-every-fall).

**Before it walks without the hoist, still open:**
- J3's stop in the worst falls: a block can break off, what the cable does then, and 4 to 10 kN sideways on J3's motor bearing ([numbers](#j3-without-power))
- J3's output: up to 230 N·m of tilt in the worst simulated falls
- J4's housing screws (RobStride's own, inside the motor): 0.74 to breaking at 212 N·m, if they are 8.8. The grade isn't known
- what a robot falling onto its own arm does, with the real chest and covers
- **a straight arm hitting the floor:** about 8.1 kN on the hand's tip in the one simulated hit, far more than the wrist is sized for

**Before anything is made:** plate certificates, bend samples of both soft pieces, thread depths on real motors, wear from many small loads, the plates' flat files checked, and one built elbow loaded in steps up to 75 N·m with weights, no power.

## Parts, weights, costs
One arm, metal only. Weights from the exported files at 2.81 g/cm³. **Costs are my own guesses, no quotes, could be off by half.**

| part | weight | made how | rough cost at 1 / at 100 |
|---|---|---|---|
| shoulder plate, 7075, 6.35 mm | 149 g | flat, waterjet, holes and countersinks | $40 / $12 |
| 2 | 248 g | milled, block 1.9 kg | $520 / $130 |
| 3: front plate, rear plate, cup | 72 + 100 + 44 g | plates from flat stock, waterjet outline and one or two finishing set-ups; cup from a block 34 x 57 x 60 | $490 / $120 (90 + 160 + 240) |
| 4 | 116 g | milled | $250 / $60 |
| 5 | 139 g | milled | $250 / $60 |
| J4's stop ring | 11 g | turned and milled | $80 / $20, guess |
| J2's stop: two arcs, 3003-O | 3 g | flat, waterjet | $15 / $4, guess |
| J2's stop: lid | 4 g | milled | $60 / $15, guess |
| two elbow pieces, 3003-O | 2 g | flat, waterjet | $15 / $4 |
| **together** | **892 g** | | **about $1,720 / $430** |

Not in it: chest block (70 g), J2's bearing pin (22 g, steel), screws, small pins, bush, motors, hand, covers, cables.

### Weight per moving piece
One arm, hanging straight, 2026-12-24, for the simulation. x in mm down the arm from J2's axis. Nothing weighed yet.

| moves with | g | middle x | what's in it |
|---|---:|---:|---|
| nothing, stays on the chest | 609 | 0 | J1's motor 380, plate 149, stop block 70 |
| J1 | 379 | 0 | part 2 248, bearing pin, neck cover 89 |
| J2 | 1,036 | 32 | J2's motor 380 at 0, J3's motor 310 at 69, part 3 216, arcs and lid 7, upper cover 88 |
| J3 | 517 | 159 | part 4, J4's motor 310 at 175, stop ring, elbow pieces, cover 59 |
| J4 | 491 | 266 | part 5 at 229, J7's motor 242 at 297, forearm cover 92 |
| J7 | 57 | 340 | spacer 35, end cover 8 |
| hand | 517 | 419 | gryp mini 438, its arm half 79 |
| **together** | **3,606** | | 4.7 N·m about J2, straight out and empty |

- **Calculated from the exported files:** all metal parts; the spacer was still 35 g then, now 37. **From data sheets or lists:** motors, middle at half their length. **From their drawings:** hand and arm half, the 419 is the older middle for 524 g.
- **Guesses:** all covers (outside surface times 1.8 mm, no ribs, maybe 30 % off), and about 115 g of screws and wire spread over the rows (maybe half off).

Files: `arm/lymb_mini_shoulder.loon` (plate, J1's stop block), `lymb_mini_part2.loon` to `lymb_mini_part5.loon`, `lymb_mini_j2_arcs.loon`, `lymb_mini_j2_pin.loon`, `lymb_mini_j7.loon` (spacer, wire clip, saddle), `lymb_mini_left.loon`. Parts to buy, spares and screws: [MINI-PARTS.md](../../build/MINI-PARTS.md).

## Every part against every stop
**Updated the evening of 2026-12-24. Started because parts 4 and 5 had only been run with 75 N·m at J1's stop, not 199.** Numbers are margins to yielding, true average over the worst 5 mm³, calculated, nothing tested. Goal 1.5 with an empty hand; with 0.35 kg in the hand not breaking is enough. **Open** means not run or no figure. "By hand" is a sum, not a model. Worst of both directions of the stop unless it says otherwise.

| part | J1's stop, 199 N·m | J2's stop, 75 / hardest sheet 91 | J3's stop, 14 (motor's full torque) | J4's stop (elbow), 4 mm piece: at most 83, run with 90 to 95. See [elbow piece](#elbow-piece-and-j4s-stop-ring) |
|---|---|---|---|---|
| shoulder plate, new, real screws | 1.71 at 255 N·m plus 123 of tilt, [all cases](#shoulder-plate-with-real-screws) | 1.66 with 249 of tilt | far below | far below, see 1 |
| its M4 | hold by friction at 2,300 N each, just reached at the loose end | same runs | far below | far below, see 1 |
| J1's stop block, new shape | 1.78 | not loaded | not loaded | not loaded |
| part 2, new shape, from the exported file | **1.48 at the stop lug, just under the goal,** elsewhere 1.7 | 2.1 / 1.7 lower, 2.5 / 2.1 upper (lowest value in the 5 mm³) | far below | far below, see 1 |
| J2's pin | by hand only, covered by J2 at 140 | 2.8 at 140 | far below | far below, see 1 |
| J2's two arcs | not loaded | meant to be squashed, 49 to 89 | not loaded | not loaded |
| part 3, new shape, from the exported files | 2.6, elbow straight, one angle of J3. The older shape hardly cared about J3's angle | 2.2 / 1.54, hanging end / upper end, at 89, the most the arcs push. 2.0 / 1.42 at 97 | cup 6 | tilt 75, less than J2's 79: see 2 |
| part 4 | **0.7, with the arm straight 0.86. NOT ENOUGH** | 2.0 / 1.6, at 97 1.53. **0.35 kg in the hand: 1.7 / 1.33** to yielding, 1.56 to breaking, at 97 about 1.28 | 6 | at 95: 1.52, 0.35 kg in the hand 1.57. Used-up piece, 141: 1.02 |
| J3's six M3 at the output | by hand: 4,750 N each, the thread is not shown to hold | at 91 by hand 1,940 N each, 2.2 or more to breaking | far below | see 2 |
| J3's bearing | **open** | **open**: 79 N·m of tilt at 91, RobStride gives no figure | **open**, 5 kN sideways at 125 N·m | **open** |
| part 5 | **1.0, 0.35 kg in the hand 0.76. NOT ENOUGH**, see 5 | 2.7 / 2.2, at 97 2.06. 0.35 kg in the hand: 2.0 / 1.65, at 97 1.55. Lowest of three grids, accepted. See 5 | far below | 1.46 to 1.64 at 83 over four grids, worst sheet, 0.35 kg in the hand |
| J4's motor housing: RobStride's own screws, six M2 and four M2.5 | not shown | by hand about 2.4 to breaking at 91, if they are 8.8, see 3 | far below | about 1.9 to breaking at 83, if they are 8.8, see 3 |
| our four M3x8 (12.9) from part 4 into J4 | not shown | by hand 1,470 N each at 91, thread about 1.75 with 3.5 mm in | far below | only shear, 1,080 N each, over 3 |
| our six M3 from J4 to part 5 | by hand 3,370 N each | by hand 1,340 N each at 91 | far below | only shear |
| J4's stop ring, new shape | not loaded | not loaded | not loaded | block 1.7 at 83 (1.56 at 90), rim 1.24 at the worst with its own goal of 1.2, **step crushed with a used-up piece**, see 4 |
| J7's four M3 | by hand 1,950 N each | by hand 860 N each at 91 | far below | by hand about 1,220 N each |

1. **Elbow's stop and everything above J2:** J1 and J2 turn away at their motors' 17 N·m, so plate, part 2 and pin see little more than that. They already pass with 75 and more at the same places.
2. **Elbow's stop at J3:** up to 83 N·m of tilt with the 4 mm piece. J2's stop brings 79, so this is the same load within 5 %.
3. **These screws came with the motor,** an RS00: six M2 at the front flange, four M2.5 in the back cover. We can't pick their class, and the 8.8 is a guess from the public 3D file. **Read the marking on a real RS00 before the arm is loaded.** Only the four M3x8 behind it and the six in front are ours, all 12.9.
4. **The ring has five screws, not six, and its block is solid. DO NOT MAKE yet.** The sixth screw sat 0.2 mm behind the pushed face, that was the weak wall (old shape: 1.05 at 75 N·m). That thread in the motor stays empty. The five screws: at most 1,460 N of shear each by hand at 91 N·m, about 2.5 to breaking, without counting friction or the two pins. Block, rim and step in numbers: [elbow piece](#elbow-piece-and-j4s-stop-ring).
5. **Part 5's worst spot was one sharp corner,** at (192, 26, 3), where the round foot meets the beam's underside: 135, then 160 N/mm² at 91 N·m with 1 and 0.75 mm blocks. **It has a smooth 1 mm radius in the drawing now,** 0.75 clear of the ring's step. **J1's and J2's columns were run again with the new grooves for the elbow piece** (the older 3.4 / 2.8 are no longer valid). The worst spot is the same corner. With 1, 0.75 and 0.6 mm blocks: 2.53, 2.19, 2.26 at 91, and 1.16, 1.00, 1.04 at J1's 199. The table has the lowest. J2's 75 is scaled from 91. At the elbow's stop the worst spot is another one, the ring's groove beside the pushed face.

"Far below": the load is less than a fifth of one that already passed at the same place.

**Where the loads come from:**
- **J1, 199 N·m:** a straight arm with the gripper, nothing else in the hand, dropped from 176 degrees without any braking onto a stop just past hanging, with 2,400 N·m per rad of give (a guess). That was a fall sideways, taken over for J1 as the worst. J1's real stops are at -80 and +185. There the same drop brings about 141, and 98 to 226 for half to two and a half times the stiffness. So 199 stays the load to design for.
- **J2, 75 and 91:** what the older bending tab gave, typical and hardest sheet. The two arcs in its place push with 71 typical and 89 at most, so these columns stay valid.
- **J3, 14:** RS00's full torque. Simulated limp falls reach 242 and more, on the hoist up to 80 with the elbow at 8 degrees at most.
- **J4, up to 83:** what the 4 mm elbow pieces push with at 8 degrees, hardest sheet, 0.2 too thick, friction 0.3. Typical 59 to 63. 141 with a used-up piece.
- **"Hand empty" always includes** the gryp mini with its half of the coupling, 524 g at 419 mm from J2.
- J3 and J4 give way at their motors' 14 N·m in these runs, unless the elbow lies on its stop.

## Metal under the covers
**Measured 2026-12-24 against the agreed outside (`arm/study/look/arm_383.loon`), right arm. Drawn as parts since, see [Covers](#covers).** Rule: 2.3 mm from the metal to the outside where the cover moves along (1.8 wall, 0.5 air), 4 mm where something moves past it (2.5 wall, 1.5 air). Until now this page only asked for 2 mm.

| place | has | needs | |
|---|---:|---:|---|
| shoulder, rear round cap: part 3's rear plate, J2's channel and lid | **3.1 at the lid, 3.2 at its wall, 4.2 at the plate** | 4, at least 3 | **solved and drawn:** the tab is gone, the plate is 2.75 thinner beyond r 37.4 |
| shoulder, front round cap: front plate | 1.25 beside the seam | 1.5 air | drawn: 1 mm thinner beyond r 38.5 |
| neck cover, J1's stop lug | 0 | 2.3 | the lug is as wide as the cover's outside, 46. The cover may only start above z -57.4, the block ends at -57.9 |
| neck cover, part 2's two cheeks | 1.4 | 2.3 | at (15, 36.5, -35.7) and its mirror places. **drawn:** the four outer corners are cut, 2.35 now |
| elbow, forearm's round cover: stop ring's block and rim | **2.8 to 2.9 now** (1.4 before) | 3.0 | solved with the new shape, exception agreed: the gap stays the same while turning |
| the same, J4's motor | 2.9 | 4 | plain cylinder 57 counted. The cover's radius is 32, so 3.5 at the most |
| elbow, upper arm's round cover: part 4 behind J4 | 2.1 | 2.3 | **drawn:** 0.8 g off its round edge, had 1.2 before. Part 4 stays at 1.52 at the elbow's stop (95 N·m) and 1.63 at J2's (91) |
| J3's seam: cup's front | 3.3 | 4 | the lower cover turns past it |
| part 5's top, part 4's edge, cup's inner edge, J7's and J2's plugs | 1.95 to 2.2 | 2.3 | |

**Which ones go away by taking metal off, and which don't** (2026-12-24):
- **By taking metal off:** part 2's cheeks, the front plate, part 4 behind J4, the small spots. The front plate is 1 mm thinner beyond r 38.5 now. Small spots of 2.0 to 2.3 may stay if they're single points on a cover that moves along.
- **Went with the older tab, solved in part 3's new shape:** the rear round cap.
- **Needs another shape:** J1's lug. Drawn since: turned 30 degrees together with block and plate.

Fine: both plates beside J2, J2's, J3's and J7's motors, bearing pin, J3's plug, the screw heads that were modeled. Not checked: the left arm on its own, wires, flush screws, the hand's end, the motors' small lugs (simple stepped bodies used), the shoulder plate under the chest cover.

## Strength
From the exported files. 7075 counted with 435 MPa yield and 510 breaking, our own cautious figures until there's a certificate. Worst 5 mm³ unless it says otherwise. **Corrected 2026-12-24: "average over the worst 5 mm³" on this page is really the lowest value within those 5 mm³.** The true average is higher: about 2 to 8 % on smooth spots, up to 20 % at a sharp corner. So a 1.53 can really be just under 1.5, the plate and parts 3 to 5 are being looked at again. Only the table for part 2 [below](#part-2-at-j1s-stop) has true averages.

| part | normal stop, 75 N·m: stress, margin to yield | hardest sheet at J2, 91 | solid step closed, 140 |
|---|---|---|---|
| 2, lower stop | 207 and 204 MPa at 1.5 and 1 mm blocks: 2.1 | 1.7 | 1.1 |
| 2, upper stop, nose moved | 173 MPa over the worst 10 mm³ at 1 mm blocks, single highest point 226: 2.5 (1.9) | 2.1 (1.6) | 1.35 to yield, 1.6 to breaking (1.03 and 1.2 by the single highest point). A second model that can yield, 0.7 mm blocks, J1's end held rigid: nothing yields at 168 N·m, 1.3 % in one point at 280. The lower stop does the same, 0.3 % at 280 |
| 3, older shape with the tab. New one: [here](#j2s-stop-two-soft-arcs) | 2.3 | 231 MPa at 0.6 mm blocks: 1.9 (true average, worst of six cases) | 319 and 311 MPa: 1.36, 1.6 to breaking (older shape, lowest value in the 5 mm³) |
| 4, with J3's stop. **Only for J2's stop, not J1's** | 215 and 213 MPa at 1 and 0.75 mm blocks: 2.0 (true average, worst of 96 cases) | by scaling 258 MPa: 1.7 | only the surface starts to yield, 0.1 % stretch |
| 5, new lid, right arm | 197 MPa, single highest point 258: 2.2 (1.7) | | elbow's own stop: 100 N·m still below yield (262, highest 344). 212 N·m: 0.9 % stretch at the worst spot, both sides, used-up piece 0.3 % |
| 5, left arm | not run on its own | | 212 N·m: 0.9 %, used-up piece 0.5 %, both sides |
| shoulder plate, 6.35 mm, 149 g | 1.71 at 255 N·m, screws at 3,510 N each, see [below](#shoulder-plate-with-real-screws) | | |

**rose's falls with the older tab,** not run again with the arcs (48 falls, 96 arms per row, simulated): J2 at most 120 N·m, 138 with the hardest sheet, instead of 600 to 730. Two arms went past 14.5 degrees, by 0.1 and 0.7 J. J3's tilt at most 200 with typical sheet, 230 with weak, one or two arms in 96 for a few ms: still not shown to hold. Elbow at most 184 N·m and 7.4 J with typical sheet, **212 N·m and 10.4 J with weak sheet**, solid step reached in up to 16 of 96 arms. J2's upper stop wasn't in the simulation.

**J4's housing screws are the weak spot at the elbow:** at 212 N·m they are at 0.74, at 184 at 0.86 (breaking, if they are 8.8, grade unknown). So in the worst simulated falls it isn't shown that the forearm stays on. Applies to walking without the hoist.

- **Beyond the soft piece's travel** (12 degrees with the arcs) it's metal on metal. By the more cautious sum part 2 yields first, at about 160 N·m, then part 3 at about 190. Part 4 has 0.3 % of stretch at 200 (elbow straight, one load case).

**Arm stiffness, metal only, J2 to elbow:** 1.4 to 1.5 mm per kN sideways, 1.7 to 1.8 front to back. The bearings in the motors aren't in it, so the real arm gives more.

**What J3 holds, by hand, not tested:**

| | tilt |
|---|---|
| the motor's six M2 housing screws break, if grade 8.8 and if this load runs through them | about 220 |
| first of the six M3 output screws reaches breaking, 12.9 (8.8) | about 249 (163) |
| all six output screws broken, forearm off, 12.9 (8.8) | about 640 (420) |
| thread in the output, 4.5 mm, if that metal is soft aluminum: starts to strip | about 180 to 240 |
| output bearing | no limit published, not known |

## Order text for the two soft sheets
The limits are the ones calculated with.
- **J2's arcs:** "EN AW-3003, temper O, 1/8 inch (3.175 mm), certificate 3.1 with measured values." The same limits as the elbow pieces below. Thickness at most 0.15 off.
- **Elbow pieces:** "EN AW-3003, temper O, 4 mm, certificate 3.1 with measured values. Tensile strength 95 to 135 MPa, yield (0.2 %) 35 to 73 MPa." That's the ordinary standard range ([Righton Blackburns](https://www.rightonblackburns.co.uk/datasheets/view/3003-o-sheet), [Aalco](https://www.aalco.co.uk/datasheets/Aluminium-Alloy-3003-0-Sheet_59.ashx)) plus an upper yield limit.
- The worst elbow load, 212 N·m, comes from the weak end of the 3003 sheet. A sheet near the middle is better than one at either end.

## J2's stop: two soft arcs
**Drawn and exported 2026-12-24, both arms: `lymb_mini_part3.loon` (channel) and `lymb_mini_j2_arcs.loon` (arcs, lid). DO NOT MAKE.** Cam said yes to the idea on 2026-12-24. Only for the robot on the hoist, not for free falls. All calculated, nothing tested. The older bending tab is gone, it didn't fit under the rear cap. Per shoulder there are two arcs and one lid instead of the tab, its two screws and two pins.

**How it works:** two soft arcs, 3003-O, lie one over the other in one channel on part 3's rear plate, under the rear cap. Part 2 has a narrow prong on each side of its stem. At each end of J2's travel one prong slides into the channel and squashes one arc by up to 12 degrees. Then part 2's stem lands on the end of the channel's thick inner wall.

| J2 | |
|---|---|
| -12.5 and -190.5 | a prong touches an arc |
| -0.5 and -202.5 | the stem lands on the inner wall, metal on metal. Checked in the exported files: nothing else touches |

| part | |
|---|---|
| arc, the same piece four times per robot | 1/8 inch sheet (3.175), r 29.7 to 33.5, 70 degrees long, 1.3 g. A small hook at one end keeps it from sliding |
| channel | r 28.7 to 33.7, 4.15 high for each arc, 90 degrees long. Each arc leans on a block of the rear plate at its held end |
| prong | r 29.1 to 33.5, 3.65 high, 12 degrees long, radius at its root 2 mm outside, 0.4 inside |
| lid, left and right differ | roof and outer wall in one L-shaped piece, 4 g, foot in a groove in the rear plate, four M3x8 countersunk into the inner wall |
| part 2's stem | 68 degrees wide between the prongs |

**What it takes,** final shape, within 12 degrees:

| sheet | friction | N·m at 3 / 6 / 9 / 12 degrees | J |
|---|---|---|---:|
| weakest, 0.15 too thin | 0 | 28 / 36 / 43 / 49 | 7.5 |
| typical | 0.2 | 42 / 54 / 61 / 71 | 10.8 |
| hardest, 0.15 too thick | 0.3 | 55 / 69 / 77 / 89 | 13.7 |

- **The arc sits 0.4 mm further out than planned,** nearly against the outer wall. With more play it bent outward first: a push of 5 N·m would have left up to 1.2 degrees with the weakest sheet, now about 0.5. The motor's full 17 N·m still leaves about 1.3. So **every contact with power on uses up a little.**
- **Falls on the hoist need 2.9 J at most** in the allowed poses (rose's simulation). With the arms anywhere 9.1 J: the weakest sheet doesn't take that, so those poses stay closed (coordinator).
- **Not solved:** arms overhead. The shoulder cover meets the chest 1 to 2 degrees after touch (-191.5 with J1 at 60 to 100, -192.5 at 0), before the arc has done its work. Expect cracks in both covers there. **Free falls need up to 16 to 18 J: not for those.**
- **A run into it at speed destroys it.** J2's top speed would bring 145 to 217 J. Only the program prevents that, limits in [LIMITS.md](LIMITS.md).
- **Prong:** it may miss up to 0.65 mm of the arc's height, at 0.9 the hardest sheet jams at 130 N·m. No chamfer on its tip, only a broken edge.
- **At most 0.3 mm off-centre, held by two dimensions:** the inner side of the lid's wall, r 33.7 +-0.05 from J2's axis, because the arc leans on it, and the prong's radii, +-0.05. The wall gets its place from the groove's outer side, r 35.42.
- **Along the travel** all tolerances together make up to 0.8 degrees at each end, likely 0.4.
- **Power loss with a raised arm:** the arm falls onto an arc. How much an RS02 without power brakes isn't measured, that's what the [brake check](../../build/BRAKE-TEST.md) is for.

**Seeing a used one, after EVERY fall:** power off, push the arm gently to each end. New it stops at -12.5 and -190.5. More than 1.5 degrees further: swap both arcs.

**Swapping, checked with solid shapes on the exported files, the shoulder stays together:**
1. Rear cap off, wire coil lifted aside. A straight driver up to 10 mm thick or a 2 mm hex key reaches all four screws at any arm angle.
2. Lid off, straight back.
3. **Fingers don't fit in beside the arcs.** The same 2 mm hex key goes into a small round pocket behind them, at the middle of the inner wall, and pushes them out. The upper arc comes straight back. The lower one goes 4.8 mm sideways first, then back.
4. New arcs in, hooks into their notches, lid on with new thread locker, coil back. **Turn the arm by hand over the whole travel and check the coil for rubbing:** it has 1.5 mm to the lid as drawn.

**Room:** 3.1 mm from the lid to the rear cap's outside, 3.2 at its wall, 4.2 at the plate. Goal is 4 where something turns past, at least 3.

**Strength,** true average over the worst 5 mm³, 7075 with 435 yield and 510 breaking:

| place | load | to yielding |
|---|---|---|
| prong as drawn: root radius 2 outside, 0.4 inside, 0.3 in height | 87 N·m | 1.67, pushed 0.3 mm off-centre 1.38 |
| the same, 6.9 degrees in, the most a fall on the hoist needs (rose) | about 71 N·m | about 2.0, off-centre about 1.7, by scaling |
| prong, root radius 1.5 as before | 87 N·m | 1.52, 0.3 mm off-centre 1.30. An earlier run gave 1.42, and 1.0 at half a millimetre with a slanted push on top |
| the same | 60 N·m, 0.3 mm off-centre | 1.9 |
| prong | 150 / 206 N·m, alone | yields a little / crushed. The stem lands first: even 0.6 degrees late the prong sees 94 at most |
| part 2, cheek corners trimmed too | 97 N·m | 2.1 |
| part 2, as drawn with the new lug | J1's stop, 199 N·m | 1.48 and 1.52, [at the lug](#part-2-at-j1s-stop). Cheeks 1.7 |
| part 2 | 206 N·m | begins to yield, doesn't break |
| **part 3 as drawn,** all three pieces, from the exported files | 97 N·m, hanging end / upper end | 2.0 / **1.42** on the finer grid (0.6), 2.06 / 1.56 on 0.75 |
| the same, by scaling | 89 N·m, the most the hardest sheet pushes | 2.2 / **1.54** |
| the same | 206 N·m, both ends | yields in one small spot, 0.8 % stretch at most, doesn't break |
| the same | J1's stop, 199 N·m, both ways | 2.6 |
| L-shaped lid | 2,700 N outward | over 3, moves about 0.02 mm (by hand). Groove's outer lip 16 MPa of shear, the four screws about 350 N each |

206 N·m is a rough figure for the solid stop, with the arms anywhere.

## Elbow piece and J4's stop ring
**What it protects: hits of about 5 J at the elbow's stop with the softest sheet, 6 to 8 with the others.** A harder one crushes the ring's step and may ruin the arm. It does nothing when the robot falls onto its own arm and bends J3 between chest and floor. All numbers here are calculated, nothing is tested.

**Drawn 2026-12-24: plain 4 mm sheet, 3003-O, as bought.** At each end a plain solid arc, 26 mm long, r 22.15 to 26.35, that gets squashed by about 8 degrees. It lies in a channel: the ring below, a 7075 step of the ring inside (r 19.2 to 21.9), the rim outside (from r 26.6), part 5's round lid 1.35 above. The step is 8 degrees shorter and takes over after that. Before, it was 5 mm sheet with 0.35 of air: that jams under the lid and pushes with up to 139 N·m. **The 70 and 85 N·m that stood here before came from a flat model without height or friction and were too low.**

3D model of the drawn shape, peak at 8 degrees:

| sheet | friction | N·m | J |
|---|---|---|---|
| weakest the standard allows | 0 / 0.1 | 50 / 50 | 5.0 / 5.3 |
| typical | 0.1 / 0.2 | 59 / 63 | 6.2 / 6.7 |
| hardest | 0.2 / 0.3 | 74 / 80 | 7.8 / 8.3 |
| hardest, 0.2 too thick | 0.3 | **83** | 8.6 |
| weakest, 0.2 too thin | 0 | 54, folds at the end, rough | 4.4 to 4.7 |

| degrees | 0.8 | 1.8 | 2.8 | 3.9 | 4.9 | 5.9 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| N·m, weakest, no friction | 4 | 27 | 32 | 32 | 41 | 44 | 47 | 50 |
| N·m, typical, 0.2 | 6 | 35 | 44 | 50 | 54 | 58 | 61 | 63 |
| N·m, hardest, 0.3 | 7 | 43 | 54 | 61 | 67 | 72 | 76 | 80 |

- Goal: at least 5 J at 8 degrees. The weakest sheet just misses it when it's also 0.2 too thin. **Falls on the hoist need far less:** in rose's simulation (strap, 100 mm of slack, no arm above 60, elbow 0 or 8 degrees, 512 arms per curve) the elbow takes 0.4 J at most and pushes with 64 N·m at most, and the step is never reached. About 0.3 kg of new parts in pelvis and legs isn't in that yet.
- **Arms anywhere, not allowed today:** in the same simulation 28 of 576 arms with the weakest sheet and 14 with the typical one reach the step, with up to 151 N·m. That crushes it. **Free falls stay closed for the elbow as well.**
- The model shows 43 % stretch in one corner at the clamped end (old flat model). The sheet is guaranteed 23 to 25 % at 1.2 to 6.3 mm, depending on the source ([Atlas Steels](https://atlassteels.com.au/wp-content/uploads/2021/08/Aluminium-Alloy-3003-Data-Sheet-24-06-21.pdf), [BlueScope](https://www.bluescopedistribution.com.au/?p=7769)). So the test pieces decide.
- Weakest means yield 35 and tensile strength 95 MPa, hardest 73 and 135. That's the whole range that's sold as 3003-O.

**The ring's rim.** A curved piece under pressure also pushes outward, with 2,190 N (typical, friction 0.2) to 2,720 N (hardest, 0.2 too thick, 0.3). The rim is thicker and joined to the solid block now. True average over the worst 5 mm³, from the exported file:

| push | stress | to yielding | moves out |
|---|---|---|---|
| 2,190 N, typical | 287 MPa | 1.5 | 0.07 mm |
| 2,720 N, worst | 352 MPa | 1.24 | 0.09 mm |
| 4,080 N, 1.5 times the worst | 445 MPa | yields, but holds: 445 of the 510 it breaks at | 0.14 mm |

- **Own goal for the rim only** (coordinator): 1.5 to yielding with the typical sheet, 1.2 at the worst, and there it must still hold 1.5 times the load. It guides a soft piece, it doesn't carry the arm. It stays clear of the cover and of the next piece in all three cases.
- **A bent rim means a new ring.**
- The worst spot is beside the screw at 46 degrees. That screw can't move, it's the motor's own thread pattern.
- **Exception at the cover:** the rim and the block stand 2.8 to 2.9 mm from the forearm's agreed outside instead of 3.0. That gap stays the same while the elbow turns.
- The channel's width matters: 0.25 of play on each side of the piece. Tighter raises the push on the rim.

**The solid block:** 278 MPa at 90 N·m with an even push, 1.56 to yielding, about 1.48 at 95. The drawn piece pushes with 83 at most, that's 1.7. **Why even:** the soft sheet yields over its whole face at about the same pressure, so it can't lean on one edge.

**The step, once a piece is used up. DOESN'T REACH 1.5 AT THE SOLID STOP:**

| load on the step | |
|---|---|
| 34 N·m | 1.5 to yielding |
| about 50 | begins to yield |
| 90 | 0.8 % stretch over the worst 5 mm³, 19 mm³ yielded |
| 141 | 22 % over 5 mm³: crushed |

It's 10 to 15 % weaker than the old one, because it lost a sixth of its width. So it's a last stop for one hit, not something that survives. **After a hit that reached the step: swap the ring as well.** The model can't show a crack.

**Part 5 at this stop,** exported file, even push, with 0.35 kg in the hand: at 83 N·m 296, 298, 281 and 266 MPa with 0.55, 0.5, 0.45 and 0.4 mm blocks: **1.46 to 1.64 to yielding, finer is better. Right at the goal of 1.5, no reserve.** The spread comes from the slanted face, which the blocks can only draw as stairs. 83 needs the hardest sheet, 0.2 too thick, and friction 0.3 all at once. With a stiff face glued to it, older groove: 1.36. The worst spot is the groove for the ring's rim, right beside the pushed face. The groove has a smooth 0.6 mm radius along its inner top edge now, 0.3 in the shallow one. **That radius has to be in the real part too.**

**J4's motor is an RS00.** Its own housing screws, six M2 at the front flange and four M2.5 in the back cover, have about 1.9 to breaking at 83 N·m and 1.1 with a used-up piece at 141, **only if they're 8.8 or better**. The grade isn't known. **Read it off a real RS00 before the arm is loaded.** All of it comes from RobStride's public 3D file, not from a motor. No catch round the motor for the first robot, which stays on the hoist.

**Clearances, exported files, whole elbow travel:** only the pieces (at 6.3 and 112.7 degrees) and the step (at -1.8 and 120.8) touch. Everything else has 0.27 mm or more, the least is the ring in part 5's grooves.

**Release of the elbow piece:** three real pieces bent to 8 degrees without a crack at the clamped end. Sheet with certificate. Write down the torque if it can be measured simply.

## Checks after every fall
Before the motors come on again, not only after hard falls:
- **J2's arcs:** power off, push the arm gently to each end, see [J2's stop](#j2s-stop-two-soft-arcs). More than 1.5 degrees further than -12.5 or -190.5: swap both. **After any hit that squashed one** look at part 2's prong for a bend. A bent one means a new part 2.
- **The thin wire after J4 and its crimps:** look for chafed insulation, a brown spot, a loose crimp, a clamp that moved. No current limit and no fuse sees a poor contact in the line, so crimps, strain relief and this look are the protection there.
- **Used-up check, required after EVERY fall before the motors come on again, not only after hard ones:** power off, push the forearm gently to each end. New, it stops at 6 and 113 degrees. If it goes more than 1.5 degrees further at either end, swap the piece. That's 0.8 mm at the elbow's seam. At 1.5 degrees it has used about 0.3 J. A used-up piece leaves the motor's housing screws below 1 in the worst fall, so nobody should guess whether a fall was hard. **More than about 6 degrees further: the step was hit, swap the ring as well.**
- **J1, J2, J3, J4 and J7** by hand for play. At J2 also look at the paint line on the bearing pin, with the cover off: if it moved, the pin comes out and goes back in with new thread locker.
- **J3's stop, after EVERY fall:** lower cover off, look at both faces of the boss and the end faces of both blocks on the cup, look for a loose chip and at the wires. **Any dent: no raised arm until the coordinator has seen it.**
- After a hit at the upper end: both covers and J3's motor.
- **Shoulder plate:** paint marks on its nine M4. One moved, or it was a hard fall with a J1 stop hit (or nobody saw): [change all nine](#shoulder-plate-with-real-screws).
- **After every hard J1 stop, fall or not:** look for cracks in the stop block's corners where the wall's end meets the foot, at both ends, and in part 2 at the lug's two inner corners.

**Swapping the elbow piece** (torque provisional, until the thread in a real RS00 is measured):
1. Power off and battery out. Support the forearm.
2. Elbow cover off. Unplug J7's cable so it isn't pulled.
3. Out with the six M3 on J4's output, then part 5 comes off to the front.
4. Take out both old arcs, one at each end of the stop, and all crumbs. Always swap both. Look for marks or cracks on the ring, its step, the rim and part 5's wing. Damaged: replace that part too. **After a hit that reached the step (the used-up check goes more than about 6 degrees too far) always swap the ring as well.** One spare per arm.
5. Both new arcs in, flat on the ring, each against the solid block. The same part turned over fits the other end. No thread locker: a low bump on the ring keeps each from sliding, part 5's round lid keeps both from lifting. Check that each sits behind its bump before part 5 goes on.
6. Part 5 back on. Six new M3 (12.9), a drop of medium thread locker each, crosswise, first 0.8, then 1.5 N·m.
7. Move the elbow by hand to both ends: it has to stop at 6 and 113 degrees. Check J4 for play. Let the thread locker cure as its sheet says, then power on.

## Screws and pins

**Part 3's front plate holds J2's motor with seven of its nine screws: 7x M3, two of the motor's threads stay empty on purpose.** Approved. At 210 N·m without any friction the hardest screw has 4.3 to breaking, with 3 kN sideways on top 2.8. The other two would sit half outside the plate's edge, there's no room under the cover.

**Part 3's screws.** Two M3 (12.9) and one 3 mm pin per post, as drawn: one screw into the cup's ring at the post's end, one into the post, eight screws and four pins in all. Hand sums for the worst post, load shared evenly:

| | force per post | friction holds | shearing off (screws only) |
|---|---|---|---|
| J2's stop, 75 N·m | 1.7 kN | 1.0 kN, so it slips onto the pin | 4.3 |
| J2's stop, 120 N·m | 2.8 kN | slips | 2.6 |
| sideways hit, 441 N·m of tilt at J3 | 4.8 kN | slips | 1.5 |

The pins are there so slipping leaves no play. 3 mm hardened pins (m6, 3.002 to 3.008): pressed into the cup's posts (hole 2.985 to 2.995), just sliding in both side plates (F7, 3.006 to 3.016, so at most 0.014 of play). Drill plate and post together with the screws tight, then ream each to its own size. So each plate comes off again for service and the pins stay in the cup. 4 mm of thread in 7075 holds about 7 kN, the screw is tightened to 3.8.

J3's six output screws: 5 mm of thread in the output by the drawing, use 4.5. Measure one first.

**J2's bearing pin,** `arm/lymb_mini_j2_pin.loon`: 42CrMo4 with 700 MPa yield, turned, 22 g, same part on both arms. Journal 20 h8 in the bush, M16x1 into part 3's rear plate, 8.5 hole through it for J2's cable. Calculated as if J2's whole stop force, T / 27.6 mm (the older tab's distance, the arcs push at 31.3, so less), went onto this pin, which is a bit more than it really gets:

| J2's stop | push on the pin | pin, worst 5 mm³, tension added: margin to yield | thread in the 7075 plate, shear: to yield / to breaking | bush |
|---|---|---|---|---|
| 75 N·m | 2.7 kN | 216 MPa: 3.2 | 128 MPa: 2.0 / 2.4 | 19 MPa |
| 91 N·m | 3.3 kN | 244 MPa: 2.9 | 137 MPa: 1.8 / 2.2 | 24 MPa |
| 140 N·m | 5.1 kN | 330 MPa: 2.1 | 166 MPa: 1.5 / 1.8 | 36 MPa |

- **Pin:** block model of the export at 0.4 and 0.25 mm (241 and 247 MPa at 140), held only at the thread, as if the shoulder didn't help, plus 83 MPa from tightening. The sharpest corner shows 558 MPa at 140 without its radius and still rises with finer blocks, that's why the 0.6 radius in the relief matters.
- **Thread:** by hand, 3.2 mm of full thread, tension and tilt added up as if the shoulder took none of the tilt. With slippery threads (friction 0.10) tightening pulls harder: 1.5 / 1.8 at 75 and 1.2 / 1.5 at 140. Shear limits for 7075 are 0.58 and 0.6 of 435 and 510.
- **Shoulder:** at 140 N·m it needs 5.9 kN to stay closed. 25 N·m gives 6.7 to 12.8, depending on friction.
- **Loosening:** about 22 N·m to undo it dry, the bush's friction brings at most 8. Plus thread locker and a paint line. The cover wouldn't hold a loose pin in.
- **J1's stop** (199 N·m, older block position) pushes about 3.3 kN on it, by hand, so 140 at J2 covers that.
- **Room, both arms, from the exports:** 1.5 mm to part 2's cheek at every J2 angle, that's the bush. 3.7 to J2's motor, about 11 to the cover.
- **Bush:** 20/23 in a 23 H7 bore, the makers ask for an h8 ([SKF composite](https://uk.rs-online.com/web/p/plain-bearings/2372254)) or h9 shaft ([igus G](https://uk.rs-online.com/web/p/plain-bearings/2724734)). The shortest I found is 10 mm, so it's cut to 7.

**Shoulder plate:** nine M4 per shoulder, three lengths, [list](#j1s-stop-turned-30-degrees), heads flush. Holes in the uprights at least 16 mm deep. Its nine motor screws are M3x12. All countersinks are drawn: shoulder plate, the lid of J2's stop, part 3's three pieces, the stop block's foot. **Strength with the sinks, calculated 2026-12-24** (true average over the worst 5 mm³, elastic): part 3 at its worst load case 231 of 435 MPa at 91 N·m, so 1.88 to yielding, and 2.3 at 75. At the cup's end of the front and rear plate the screws sit at x 97.2 since 2026-12-24, 0.3 further in, so the 6.0 sinks leave 0.3 mm to the plate's edge instead of none. Break that edge by hand. Between that thread and the cup's inner face 1.45 mm are left instead of 1.75. Heads of 12.9 countersunk M3 (ISO 10642) are 5.54 to about 5.8 wide, that's why the sinks stay at 6.0.

## Assembly
**Assembly order, right arm.** Checked with the drawing's numbers, not with a model or a tool.
0. Shoulder plate and stop block onto the uprights, with J1's motor already on the plate. All M4 **new**, 12.9: five M4x20 that hold only the plate, three M4x25 through the block's foot, one M4x12 from the foot into the plate at (21.5, -47.5). **Don't swap the lengths.** Two hardened 4 mm pins through foot and plate first:
   - [ ] **Degrease the nine screws, the threads in the uprights and the one in the plate, let them dry.** Oil left on overloads the plate.
   - [ ] Degrease the faces of plate and uprights where they touch, let them dry. No thread locker between them.
   - [ ] Loctite 243 in the thread and under each head.
   - [ ] Torque driver, crosswise, first 1.5 N·m, then **2.9**.
   - [ ] Paint mark across head and plate.
   - Used screws never go back in: new screw, cleaned thread, new 243 each time. [Why, and when to change them](#shoulder-plate-with-real-screws).
1. Part 2 onto J1: six M4 from between its cheeks, nothing else there yet.
2. J3 into the cup from behind, six M3 from the front.
3. J2's motor onto part 3's front plate, seven M3 from outside.
4. Front plate onto the cup: four M3 and two pins from the front.
5. That goes into part 2 from the open side, pushed 2 mm toward the back so part 2's raised centre clears the front plate. This only works while the rear plate is off.
6. Rear plate slides in between J2's motor and part 2's cheek, four M3 and two pins from the back.
7. Six M4 through part 2's front cheek into J2's output. Bearing pin from the back, through the bush into the rear plate: 10 mm hex key, medium thread locker, 25 N·m (provisional), paint line across pin and plate. Only then tighten J2's six screws. Both arcs into the channel, hooks into their notches, lid on: four M3x8 countersunk (12.9), medium thread locker, LONGER ONES HIT THE BOTTOM. Then J2's cable.
8. Part 4 onto J3's output: six M3 (12.9) along the arm. The way is free until J4 is on.
9. J4 onto part 4: four M3 from the back. The stop's ring onto J4: five M3 from the front, the thread behind the solid block stays empty. Then the elbow piece, two arcs, each behind its bump on the ring.
10. J7 onto part 5 on the bench: four M3 from behind. Then part 5 onto J4's output, six M3 from the front. To swap the elbow piece, those six come off again.
11. Hand onto J7, plugs, covers. **Pack or bench supply unplugged,** see [hand and head](LIMITS.md#hand-and-head-on-or-off).

## For the shop

**What drives the price of the milled parts, and what could be looser:**
- **Part 2:** 1.9 kg block for 252 g, about 87 % is cut away, and it needs set-ups from three sides. The bush bore 23 H7 and the pin holes have to stay. Squareness between J2's and J1's face is now 0.1.
- **Part 3, cup:** screws from three sides in a small part, so two or three set-ups. The outside has no fit and could be 0.2. Its length between the plates has to stay tight, or the plates bend when screwed down.
- **Part 3, plates:** the edge steps for the cover and the threads. Both big bores are only air around something and could be +0.2.
- **Part 4:** 0.76 kg block for 116 g, two set-ups and a long reach along the strap. Squareness is now 0.1, flatness 0.03 under both motors stays.
- **Part 5:** 0.97 kg block for 139 g, two set-ups. Same: squareness is now 0.1, flatness stays.
- **J4's stop ring:** small, but the channel 0/+0.05 has to stay, the elbow pieces are guided by it.
- The outside faces under the covers don't touch anything anywhere: 0.2 and an ordinary milled surface are enough.

The other loosenings above are proposals and not in the drawings.

**Why 0.1 squareness is enough (by hand):**
- **Part 2:** J1's motor and J2's motor each sit flat on their own face, so neither bearing feels it. The arm tilts by about 0.15 degrees. **J2's face to the bush bore stays at 0.05,** because that pair carries the pin on the far side: with 0.05 the pin tilts 0.01 mm over the bush's 7 mm. J2's screws are tightened only when the pin sits in the bush. Prongs, stem and bush are all cut in one direction, so the arcs' gap doesn't change.
- **Part 4:** J4 hangs on this one face, no second bearing that could be forced. The forearm tilts by about 0.15 degrees, 0.3 mm at the wrist, of 2 mm to the cover. The elbow's stop sits on J4 itself and moves along.
- **Part 5:** J7 hangs on this one face too, 0.2 to 0.3 mm at the wrist. The lid over the elbow pieces is cut together with the foot, so its gap doesn't change.

**Which way each bending or loaded part bends, checked against the assembled drawing:**

| part | bends | over which dimension |
|---|---|---|
| J2's arcs | squashed along the arc, about J2's axis | 3.8 mm wide, 3.175 thick |
| elbow pieces | along the arc in the plate's plane, about J4's axis | squashed along the arc, 4.2 mm wide, 4 thick |
| part 2 | rear cheek in its own plane, floor out of its plane | cheek 7 mm thick, neck 40 wide |
| part 3 | side plates in their own plane, J2's stop force in the rear plate's plane | plates 6 mm thick |
| part 4 | bend opens and closes, strap out of its plane | 9 mm |
| part 5 | wing in the piece's plane, beam along the arm | as drawn, whole export in the model |
| shoulder plate | out of its plane | 6.35 mm |

**Measuring rule: no part is made before its own exported file has passed all of this:**
- the file is closed, its volume matches the drawing, and it equals the drawing point by point on two grids, compared by a separate program that doesn't write the files
- the hole check below
- wherever an exact STEP exists: every triangle of the STL lies on a face of it, and the volumes match

**Ring and part 5, new shape, both arms:** closed, no back-to-back faces, all holes open. Part 5 matches its drawing within 0.011 mm, the missing strip is gone. The ring is at most 0.08 mm off its drawing, 2.7 mm³ in all, nothing over 0.1. The elbow pieces are exact.

**Exact STEP, 2026-12-24:** the current files of these arm parts were compared with their exact shape or the drawing, all right. **Parts 2, 4 and 5, J1's stop block and J4's stop ring have no exact STEP yet,** both arms. A shop needs one, so these can't be ordered before it exists and has been compared too.

**Hole check:** every hole in every export is now shot through in nine places and compared with a list from the drawing (which holes, where, how wide, open or blind). It finds the shoulder plate's old mistake. Not covered: threads, countersinks, fits.

**Left arm:** `arm/lymb_mini_left.loon`. Every part is a mirror image of the right one, except part 5's four holes for J7's motor and the ring's two pin holes, because those motors aren't symmetric. The exports were compared with the right ones: identical everywhere else. All holes were checked against the real motor patterns, turned the mirrored way: all there, all open. Tab and elbow pieces are the same on both arms. **Right and left part 5 almost look alike: mark them.**

## J1's stop, turned 30 degrees
**Drawn and exported 2026-12-24, both arms. DO NOT MAKE:** one load case for the plate is missing, part 3 doesn't fit part 2 yet, no exact STEP. Block, lug and part 2 all changed together, old and new ones don't mix. J1 still stops at -80 and +185.

| | |
|---|---|
| block | wall from 28.5 to 91.5 degrees, counted from straight down toward the front. r 38.5 to 46, foot 5 mm thick, 70 g, 42CrMo4 at 700 MPa |
| radius where the wall meets the foot | 2 mm outside, smooth |
| part 2's lug | middle at 187.5 degrees, 32 wide, 0.5 mm radius at its inner root |
| block to the uprights | 3 M4x25 at (49, 15), (49, -34.5), (48, -47) |
| block to the plate | 1 M4x12 at (21.5, -47.5), thread through the plate's full 6.35 mm |
| plate only, to the uprights | 5 M4x20. The one at (49, 27.5) used to hold the block too |
| pins, foot to plate | 2, 4 mm by 10 long, at (31, -46) and (49.5, 6) |

- **All nine M4:** 12.9, countersunk and flush, degreased, Loctite 243 in the thread and under the head, 2.9 N·m, a new screw every time.
- **Thread in the upright:** 13.65 mm for the M4x25, 10.65 before. The hole is 16 deep, so 2.35 mm stay free at its end. The M4x20 at (49, 27.5) reaches 13.65 too.
- **The M4x12** is locked with the 243 alone. It sticks out 0.65 mm behind the plate.
- **The pins must be hardened,** ISO 8734, 58 HRC or better, never soft or stainless. If the screws slip, each carries up to 2.8 kN, 225 MPa of shear. Holes 4.0 H7, reamed through both parts together.

**Block at 199 N·m:** 1.78 to yielding, at the screws and pins, and 2.0 the other way. The wall itself 3.9. The old shape had 1.59. At least 6.8 mm to the chest cover's outside.

**Covers:** the neck cover ends above the block, so it isn't in the way. The chest cover comes off past the block only if it's split into front and back, with the seam roughly between 20 mm behind J1's axis and 12 mm in front of it. A lower shell in one piece only comes off downward.

**Exports:** part 2 is at most 0.023 mm off its drawing, the plate 0.002, the block 0.02.

## Shoulder plate with real screws
**New plate and turned block, 2026-12-24: 1.66 to yielding or better in every load that counts so far.** Calculated, elastic, nothing tested. Whole plate with block, uprights and all nine M4 as steel bodies, then each of the five plate screws in a finer model of its own. All screws at the tight end, 3,510 N, the worse one for the plate. Loads from rose's fall simulation. The case it's sized for, the hand on a hard floor with 60 mm of slack in the strap, is in: 1.67. What the plate is screwed to is in the model but not judged here, rose checks the uprights and their threads.

| load at the shoulder | beside the worst screw, MPa of 435 | margin | elsewhere in the plate |
|---|---:|---:|---:|
| J1 on its stop with 255 N·m, plus 123 of tilt | 254 | 1.71 | 72 |
| no stop, 249 N·m of tilt | 261 | 1.66 | 98 |
| hand on the floor, strap with 50 mm of slack | 259 | 1.67 | 20 |
| **hand on a hard floor, 60 mm of slack, strap 30,000 N/m:** 154 N·m of tilt, 2.9 kN | 260 | **1.67** | 68 |
| the same with the arm's real reach, 173 N·m, carried over by hand | 261 | **1.67** | 78 |
| **somebody got the slack wrong, 100 mm:** 316 N·m of tilt, 6 kN | 272 | 1.60 | 147 |

- **With 100 mm of slack the plate doesn't bend and the arm doesn't come off at the plate.** Its M4 pull with 4,020 N at most and stay far from yielding. By hand the motor's nine M3 see about 1,600 of 5,500 N and part 2's six M4 about 3,900 of 9,700. **Not known in that fall:** the bearing inside J1's motor, J1's threads, and the rest of the arm. **Rule before every session (coordinator): at most 50 mm of slack, measured, and strap plus hoist stretch at most 10 mm under the robot's own weight.** A softer strap brings 276 N·m of tilt on a hard floor (rose). The plate is sized for 60 mm.
- **The simulated arm was 9 mm too short here,** 62 mm from J1's face to J2 instead of 71. With the right one the hand doesn't reach the floor at 60 mm of slack in 192 simulated shoves, the most is 69 N·m of tilt. **The 60 mm row stays the sizing case anyway, because it's close:** at 70 mm one of the first 64 falls hit, with 311 N·m of tilt and 5.5 kN. That's about what the 100 mm row has. The rows with 255 and 249 N·m and the one with 100 mm are preliminary until rose has run them again.
- **Part 2's hub in the 60 mm case,** 173 N·m of tilt: 143 MPa, 3.0 to yielding, at 0.75 mm blocks. J1's own bearing isn't known.
- **The older 1.0 in this fall came from a model with perfectly rigid screw holes.** Real screws give a little and spread the load.
- **Finer blocks (0.28 instead of 0.4 mm):** the finer one gives 3 to 5 % more and is what's in the table. Only the row with 50 mm was run at 0.4 (248) and raised by 4.5 %. The highest single block is 418 MPa at 60 mm, 451 at 100, and still climbs.
- **At the loose end of the tightening, 2,330 N per screw, the plate can slide** when J1's stop takes 255 N·m. That needs a friction of about 0.22, and 0.2 is what's counted for dry, clean faces. Only free falls get there. **That gets solved together with J1's giving stop.**

**The points below come from the older plate and block at 199 N·m,** the tightening and the rules still hold.

- **Tightening decides, the load adds little.** True average over the worst 5 mm³ beside a rear screw, of 435 MPa: 168 with 2,000 N in the screw, 223 with 3,000 (three grids: 214, 221, 223), 271 with 3,900, 318 with 5,000. The worst single block reaches 408 at 3,000 and 428 at 3,900, right at the cone's lower edge, and climbs with finer blocks.
- **Tightened to 2.9 N·m** (coordinator), screws and threads degreased, Loctite 243 in the thread and under the head. By calculation each screw then pulls with 2,330 to 3,510 N, and the plate keeps at least 1.7. **Oil left on is the dangerous mistake for the plate:** up to about 5,100 N, and only 1.25 to 1.3.
- **How sure that is:** the friction (0.115 to 0.184) is converted from an [old Loctite figure for 3/8 screws in degreased steel](https://lotusmarques.com/info/technical/29-general/164-torquetension-relationship-the-forgotten-factor). For M4 in aluminum nothing is known, and today's data sheet for 243 gives no number.
- **Sliding on the uprights is unlikely, not ruled out.** At J1's hard stop (199 N·m and 545 N sideways) friction needs about 2,300 N per screw, counted with 0.2 between dry, degreased faces. At the loosest end the screws just reach that, and a torque driver can be about 6 % off. The two pins sit in foot and plate only, so just the screws would stop a slide: up to 541 N sideways in one, about 380 to 600 MPa of bending, by hand. An M4 takes about 70 MPa back and forth forever (rule of thumb from memory), so roughly 3,000 such stops in the worst case.
- **So all nine screws get changed** after every hard fall with a J1 stop hit, after 300 hard J1 stops, or when a paint mark has moved. nerv's program is to count the hits, planned, not written yet. It can't see any while the motors have no power, so its total is a lower limit. **If the arm was unwatched in a hard fall, it counts as a stop hit.** Until there's a speed from which a hit is hard, every contact counts.
- **Look for rub marks:** after the first real assembly has had a hard stop, look at the faces of plate and uprights when the screws come out. That shows whether it slides. No extra test.
- With 199 N·m of tilt and only 1,600 N in each screw, up to 77 % of the contact beside one screw lifts off, never all of it. Highest pull 2,040 N.
- **Thread in the upright** (rose, by hand): 10 mm engaged, 5 times below its shear limit at 3,800 N. Every one now reaches 13.65 in.

## Part 2 at J1's stop
**1.48 to yielding at 199 N·m, at the stop lug's inner corner. Just under the goal of 1.5.** Calculated 2026-12-24 from the exported file, elastic, no fatigue, nothing tested. **Accepted by the coordinator for the robot on the hoist in the allowed poses,** because J1's stop isn't reached there. Not proven for free falls. 248 g.

True average over the worst 5 mm³, MPa, yield 435:

| where J1 stops | 0.625 mm blocks | 0.5 | margin on the finer |
|---|---:|---:|---:|
| -80 degrees | 281 | 294 | **1.48** |
| +185 degrees | 275 | 286 | 1.52 |

- **The margin still sinks with finer blocks.** The worst single block is 395 MPa. A bigger radius at the lug's root made it worse, a bigger one at its ends changed nothing.
- **The cheeks are no longer the weak spot:** 255 MPa at their root, so 1.7. Their side toward the hand is one smooth 8 mm radius now.
- **With the arms anywhere it isn't enough:** rose's worst fall there puts 255 N·m on this stop. By scaling part 2 then has about 1.15 and the block 1.4. That's what the giving stop is for: it has to be in before the robot stands without the hoist, sized for 255 N·m with 124 of tilt at the same time, or for rose's newer figures then. In the allowed poses on the hoist J1 never reaches its stop.
- **Air:** the neck cover stays 2.35 mm off the cheeks. The arm's cable passes the slot's rim with 0.13 to 0.24 mm, the waist cable 0.52. Only a mock-up with real wire settles that.
- **Floor and hub are as before:** 7.5 mm floor, smooth 3.5 mm radius underneath. A 4 mm one would touch the cable's coil.
- J2's stop wasn't run again with this shape, except for the [prongs](#j2s-stop-two-soft-arcs).

## Covers
**Drawing only, do not print.** The seams may still change. Outside exactly the agreed shape, wall 1.8, ordinary filament. Shell from outside, lid from the body's side, seam at z -8.

| piece | file | size | held by |
|---|---|---|---|
| shoulder, front half 29 g and rear half 30 g | `lymb_mini_cover_shoulder.loon` | 92 x 100 x 99 together | each grips the narrow neck of part 2's cheek, two snaps join them, no screws |
| upper arm, shell 40 g and lid 34 g | `lymb_mini_cover_upper.loon` | 143 x 89 x 51 | two M2.5x10 at the back, a snap in front and one round J2 |
| elbow, shell 32 g, lid 10 g and cap 5 g | `lymb_mini_cover_elbow.loon` | 106 x 78 x 67 together | lid: one M2.5x10 at the back, a snap in front. Cap: two snaps |
| forearm, shell 58 g and lid 39 g | `lymb_mini_cover_forearm.loon` | 210 x 77 x 67 together | one M2.5x10 at the back, a snap in front and two at the wrist |

**Order:** shoulder halves, upper arm shell with the arm hanging, then swing the unpowered arm up by hand (J2 at -135 or further) and put the upper arm lid on, then the elbow, then the forearm. The other way round the shoulder halves don't pass the upper arm cover.

**Shoulder, checked on the exported files:** closed, at most 0.03 off the drawing. Nothing touches metal, motor or wires in place, and both halves slide on freely over the bare arm. Swung from 0 to -189 in steps, the arm keeps 0.7 to the rear half (lid over the arcs) and 1.0 to the front one (front plate); the approved rule was 1.5 where something turns past. The nearest wire is drawn 0.15 away. Grip and snaps are not tried. A window 45 wide stays open over part 2's floor, J2's motor hides it.

**Forearm, checked on the exported files:** closed, at most 0.015 off the drawing. In place nothing touches metal, motor, plug or wires. Part 5 is only 0.1 from the wall at one spot, it moves along. The shell goes on from outside with the elbow bent to 120, the lid from the body's side with the elbow straight. On the way the shell only grazes the elbow cover at single points, it gives way there. Swung from 0 to 120 in steps, at least 0.4 stays to the elbow cover and 0.7 to J4's stop ring. Screw and snaps are not tried.
- **At the elbow** a rim at the front corner closes the wedge, flush, with 1.3 of air when straight. The gap to the elbow's rear dome is 0.8 instead of 1.6, and the rear corner is cut back 3.5 at most, both so no edge runs out thinner than about 0.8.
- **At the wrist** it widens softly to the hand's disc, 62 across, with 1.6 of air. The slim wrist with a step is in the file too, one line to change. It also exports closed and touches nothing, with 0.9 to the wires instead of 1.7.

**Order:** shoulder halves, upper arm shell with the arm hanging, then swing the unpowered arm up by hand (J2 at -135 or further) and put the upper arm lid on, then the elbow. The other way round the shoulder halves don't pass the upper arm cover.

**Shoulder, checked on the exported files:** closed, at most 0.03 off the drawing. Nothing touches metal, motor or wires in place, and both halves slide on freely over the bare arm. Swung from 0 to -189 in steps, the arm keeps 0.7 to the rear half (lid over the arcs) and 1.0 to the front one (front plate); the approved rule was 1.5 where something turns past. The nearest wire is drawn 0.15 away. Grip and snaps are not tried. A window 45 wide stays open over part 2's floor, J2's motor hides it.

**Upper arm, checked on the exported files:** closed, at most 0.002 off the drawing. Ribs stand 0.2 off the metal, nothing touches metal, motors, plugs or wires, neither in place nor on the way on. The shell passes the front plate beside J2 with no air at one spot, less than 0.2 of overlap, it gives way there. The snaps are not tried.

**Elbow, three pieces instead of two:** below the seam the notch for the bent forearm cuts J4's round end off from the lid, so that bit is a small cap of its own. The line you see is the same. No screw in the cap, there's no room beside part 4 and J4's wire.
- **Checked on the exported files:** closed, at most 0.003 off the drawing. In place nothing touches part 4, J4's motor, its plug or its wires. The forearm's round end turns past it from 0 to 120 degrees with 0.6 at the nearest, at the hidden lip.
- **On the way on** the shell clicks over J4's motor with its lip, about 0.5 per side, and the cap's rear tongue passes part 4's strap with a slight tilt. Calculated, not tried.
- **Behind J4 the wall behind the notch is open,** part 4's strap and J4's plug fill it. The edge over J4 is 0.8 to 1.0 thick near its end, more would rub on the forearm's round end. At the front corner the agreed shape runs out to 0.4, which doesn't print, so the edge is cut back there in a curve, 8.5 at most. The forearm cover's rim fills that wedge.

## Cable from the chest to the hand
**Layout only, DO NOT MAKE.** `arm/study/layout/cables.loon`, right arm; the left is the mirror image. Calculated, no real wire tried yet. The drawn wires were exported and checked against the parts with both cuts in them: nothing touches metal, no wire runs into another.

**Two cuts, drawn in parts 2 and 3, both arms.** Edges rounded 0.5 and smooth, that's a note in the part files and not in the shape.
| cut | why | highest load | worst spot, average over 5 mm³, without -> with the cut | margin to yielding (435) | beside the cut |
|---|---|---|---|---:|---|
| part 2 (old 7 mm floor): slot 3.4 x 13.4 through the floor, beside the hub, round ends | the cable lies coiled under a closed floor | J1's stop, 199 N·m, one way | 273 -> 275 MPa | 1.58 | 140 -> 176 |
| | | J1's stop, the other way | 279 -> 281 | 1.55 | 158 -> 204 |
| | | J2's stop, arm up, 75 N·m | 118 -> 118 | 3.7 | 53 -> 67 |
| | | the same at 140 N·m | 219 -> 219 | 2.0 | 99 -> 125 |
| | | J2's stop, arm in, 75 N·m | 123 -> 123 | 3.5 | 53 -> 66 |
| | | the same at 140 N·m | 230 -> 230 | 1.9 | 100 -> 123 |
| part 3's cup: notch 10 wide, 2 deep, corners 1.5 | without it a power wire doesn't fit under the lower cover | J2's tab at 91 N·m, step at 140, four directions | tab: 192 -> 192 in three directions, twisting 188 -> 190. Step at 140, two directions: 202 -> 202 and 198 -> 198 | 2.1 | 172 -> 172 and 157 -> 157 at 140 |

**The slot itself costs almost nothing.** Part 2's floor was too weak at 199 N·m with or without it and is thicker now: [part 2 at J1's stop](#part-2-at-j1s-stop).

Table: 0.75 mm blocks. The J2 rows are from the slot at 3.0 x 13. The highest single block at 199 N·m goes from 364 to 377 MPa, at a lug where the model has a sharp corner, not at the slot. No fatigue in any of it.

**J4 and everything after it gets no power through this cable from a port or the battery, only from the current-limited bench supply, until Cam and the coordinator have decided in writing how the thin wire is protected** (coordinator, 2026-12-24). The bench supply is set to 2 A at most, and it is used only with a written procedure. That procedure is not written yet. The port lets up to 14 A through for good. That ruins a thin wire if a fault draws, say, 10 A without being a dead short.

**Wires**
| from, to | wire | thick | carries |
|---|---|---:|---|
| chest to J4 | 2x 16 AWG silicone, [Cooner AS999-16](https://www.coonerwire.com/silicone-hookup-wire-as999/), 600 V, 150 C | 2.18 mm | J2, J3, J4, J7, hand |
| chest to J4, CAN | 2x 26 AWG silicone, AS999-26 | 0.99 mm | signals |
| J4 to J7 and hand | 2x 20 AWG ETFE, 200 C type, [M22759/44-20](https://nepp.nasa.gov/npsl/wire/22759/22759_44.htm), 600 V | 1.27 +- 0.05 mm | J7 and hand. No power from the port yet, see above |
| the same way, CAN | 2x 22 AWG ETFE, M22759/32-22 | 1.09 mm | signals |

J1's motor sits on the chest and is fed there, its current doesn't go through the arm.

**Why 16 AWG silicone up to J4.** With plus and minus on different sides of J2's motor it fits everywhere, so nothing speaks for a thinner or stiffer wire.
| chest to J4 | thick | temperature if 14.3 A never stops | if 17.1 A never stops | strands | voltage lost to the hand, hand at 5 A alone / everything at its peak |
|---|---:|---:|---:|---|---:|
| **16 AWG silicone** | 2.18 mm | 89 to 130 C | 103 to 172 C | 665 of 0.05 mm | 0.52 / 0.89 V |
| 16 AWG thin ETFE | 1.73 mm | 99 to 158 C | 119 to 223 C | 19 of 0.29 mm | 0.53 / 0.90 V |
| 18 AWG silicone | 1.83 mm | 118 to 220 C | 150 to 358 C | 413 of 0.05 mm | 0.54 / 0.93 V |

- Calculated for 60 C air in the closed cover. The range is poor to good cooling. The voltage is with 22 AWG after J4, 20 AWG loses a little less. Both kinds of wire are rated 150 C.
- **So at 17 A for good not even 16 AWG is surely protected.** nerv has set the arm ports' cut-off to 12.5 A on paper: 11.46 to 14.0 A with all tolerances, after 0.35 s, 0.19 s at the shortest. 16 AWG silicone then stays at 127 C or less even if 14.0 A never stops, with poor cooling and 60 C in the cover. Calculated, no board has been measured with it.
- ETFE's thick strands stretch by 2.4 % in J3's loop and 1.5 % in J4's, silicone's by 0.4 and 0.3 %. Copper doesn't take 2 % many times. No published flex life for either.

**From J4 on: 20 AWG ETFE fits, 16 AWG doesn't.**
| place | 20 AWG ETFE, 1.27 | 16 AWG ETFE, 1.73 | 16 AWG silicone, 2.18 |
|---|---|---|---|
| beside J4's motor, under the hidden lip | fits with the lip at 1.2 mm, the thinnest we print. **Nothing to spare:** 1.32 mm is the thickest the wire may be | 0.5 mm missing | 0.9 mm missing |
| J7's winding on the 35 mm spacer, with the CAN pair, all lying flat | 27 mm long as drawn, 32 is there | not drawn | 40 mm: no |
| J4's bend, 9.7 mm: stretch of the strands | 1.0 % | 1.5 % | 0.3 % |
| the hand's plug | open, no plug measured | open | open |

**The thin wire without a fuse** (2026-12-24, calculated, nothing measured). A dead short trips the port at 30 A at once. What's left is a lasting fault between about 4 and 14 A.

Time from 50 C to the wire's 150 C, both wires at the same current:
| A | 20 AWG, cautious | 20 AWG, likely | 18 AWG, cautious | 18 AWG, likely |
|---:|---|---|---|---|
| 5 | stays at 133 C | stays at 73 C | stays at 94 C | stays at 62 C |
| 6 | 405 s | stays at 85 C | stays at 112 C | stays at 67 C |
| 8 | 150 s | stays at 119 C | 600 s | stays at 82 C |
| 12.5 | 51 s | 69 s | 130 s | stays at 145 C |
| 14 | 40 s | 49 s | 100 s | 190 s |

- Cautious: 60 C air, 8 W/m²K, half the wire's surface cools. Likely: 50 C air, 14 W/m²K, three quarters. With no cooling at all 20 AWG takes 290, 113, 46 and 37 s at 5, 8, 12.5 and 14 A. A wire that's already warm has less time. Resistance and insulation weight from memory of the usual tables, the wire's page doesn't list them.
- **18 AWG doesn't fit:** 1.52 +- 0.05 thick, at J4's hidden lip 1.32 is the most. 0.25 mm missing, and the lip is already as thin as we print. So 20 AWG stays the thickest.
- **Two 20 AWG side by side per pole don't fit either:** J7's winding would be 36 to 44 mm long with 5 to 8 % spare wire, the spacer has 35. One 20 AWG per pole takes 27 as drawn.
- **Same size, more heat:** [M22759/44-20](https://nepp.nasa.gov/npsl/wire/22759/22759_44.htm) is also 1.27 +- 0.05 thick but rated 200 C (silver instead of tin on the copper). **Take this one:** an ordinary stock item, about $0.40 a foot at several dealers ([one](https://www.awcwire.com/product/m22759_44-20)). It buys time: at 14 A about 58 s to 200 C, cautious. The printed cover beside it doesn't take 200 C, so it's reserve and not a reason to allow more.
- **What can draw 4 to 14 A there for long:**
  - **J7 or the hand stalled, limit written:** no. With `limit_torque` (0x700B) at 2.5 N·m both together draw 1.3 A stalled at 44 V, at most 2.7 A at 36 V and 7.6 rad/s.
  - **The same without the limit:** yes. At the motors' own 6 N·m both stalled draw 7.6 A at 44 V and 9.2 at 36 V. So the limit is written and read back after every power-up, before either motor is switched on. Hand counted as the same motor as J7. RobStride's manual for the RS00 says a value written this way is lost when the power goes.
  - **Chafed wire:** rarely. Bare copper on the bonded frame is a dead short and trips. 4 to 14 A for long needs 3 to 11 ohm at the spot, so dirt or an arc from plus to the frame. That can't be ruled out. The heat is then mostly at that spot, and a limit made for the wire doesn't protect it.
- **The hand's contact is weaker than the wire:** one spring contact carries its 48 V, and [the limit is 2 A per contact](../../../head/neck/README.md) until one has been measured. A lasting fault inside the hand above 2 A isn't covered by any limit at the port. With the torque limit written the hand's motor stays at 1.5 A or less. **Open.**
- **Plugs at J4 and J7,** XT30(2+2): shops say 15 A lasting ([one](https://bto.pl/en/pakiety-akumulatorow/komponenty-do-pakietow/zlacza-wtyczki-gniazda/475,amass-xt30pb-2-2-m-connector)), [another](https://aws.robu.in/?p=2158351) 20 A with 16 AWG. No maker's sheet found.
- **Is 2.5 N·m enough?** Yes, by calculation. J7: 0.35 kg held 0.2 m off its axis takes 0.7, locking a tool in the chuk up to 2.1. Hand: 1.1 already holds 2.2 kg by its [grip table](../../tool/README.md), we carry 0.35.
- **What the whole arm draws over 10 s in real use,** J1 and hand included, 36 V, without the 30 %:
  - 0.35 kg straight out: 1.5 A cold, 1.9 with warm motors.
  - Moving without a pause, as hard as the motors stand for long: about 2.5 A. Heat sets that, not the program.
  - J1, J2 and elbow together at full torque: 6.6 A. The motors stand that only for short moments, and it trips after 7 to 8 s.
  - With the 30 % and neck or waist at rest: about 3.6 A. **So 5 A is enough,** except when the waist turns hard for the whole 10 s (up to 1.8 A more).
- **Way without a new part: possible in software, not settled.** nerv's program could switch the arm port off when it averages more than 5 A over 10 s, really 4.4 to 5.6 A, with a calibration per board 4.8 to 5.2. No resistor value on the board protects the 20 AWG between 5 and 12.8 A. If nerv's controller hangs, the ports go off by themselves. A wrong current reading isn't caught.
- **Until Cam and the coordinator have decided it in writing, J4 and everything after it gets no power from the port, only from the bench supply, limited to 2 A, with a written procedure.** The procedure is not written yet, so for now: no power there at all.
- **A poor contact in the line is its own problem.** It doesn't raise the current, so no current limit and no fuse sees it. It only shows as lost voltage, and the heat is at that spot. **The real protection there is good crimps, strain relief and [the look at the wire](#checks-after-every-fall).**

**The small fuse that was proposed: Cam: probably not needed, looking for a way without.** Nothing with a fuse gets drawn.
- **Which:** Littelfuse 0251004, 4 A, axial, soldered in line, nerv's pick. Body 2.8 thick and 7.11 long, leads 0.64. 125 V, breaks 300 A at 125 V DC (nerv, from a copy of the maker's sheet). J4's own motor is before it, only J7 and the hand are behind: about 0.4 A lasting.
- **Where: right beside J4's plug, under the lower cover, held on part 4.** It turns with J3 together with the plug, so no wire moves between the two. There's room for 5.2 thick and 22 long, body, solder joints and sleeve together: middle at x 133, y -18, z 17, nearly along the arm, 0.5 mm more free all round. Checked on a 1 mm grid against part 4, J4's motor and plug, part 5 over J4's whole travel, the cover with 2 mm wall, and J3's loop from -135 to 135. How it's held on both sides isn't drawn.
- **Swapping it:** lower cover off, unsolder. No other part comes off.
- **It protects only what's behind it.** Everything before it, the short branches to J2, J3 and J4 included, is 16 AWG.

### Currents for the program
**The program has to keep to this as well, before J4 is powered for the first time.** A program doesn't replace protection in hardware. Calculated for 40 C in the room and an assumed 60 C in the closed cover, 30 degrees of warming, rounded down. Could be off by half either way: nothing measured.
| stretch | wire | lasting | peak, from cold | cooling time constant to program |
|---|---|---:|---|---:|
| chest to J4 | 16 AWG silicone | 10 A | 14.3 A for 35 s, 17.9 A for 20 s | 300 s |
| J4 to J7 and hand | 20 AWG ETFE | 3 A | J7 and hand together below 5 A, 1 s | 120 s |

- The last row's figures were set for the 4 A fuse. They stay until the way without one is settled.
- The wire alone cools in 70 to 150 s (16 AWG) and 30 to 60 s (22 AWG, 20 is a little slower) by calculation. The air in the cover is slower, so the table has twice that. After a restart the wire counts as hot.
- **First power-up of J4, once it's allowed:** the whole port stays below 2 A, arm hanging, one joint at a time (nerv). More only after the thin wire's temperature was measured in the closed cover.
- Nothing measures the current per stretch, only the whole port's.
- The hand draws 0.12 to 0.17 A holding, 3.5 to 5 A for about 1 s when stalled (skul, calculated).

**The whole arm's current per movement, J1 and hand included.** Averaged over 0.35 s, at 44 V, calculated, +-30 %. The limit is 9.5 A together with whatever else hangs on the port, so that the port's cut-off, 11.46 A at the lowest, doesn't trip.
| movement | current |
|---|---:|
| holding 0.35 kg straight out | 1.2 A |
| J1 or J2 lifts at 8.5 N·m and 2.5 rad/s, the rest holds | 2.3 A |
| J1, J2 and the elbow together, 0.35 kg | 5.4 A |
| every joint stalled at its limit | 6.0 A |
| every joint at its limit and at 2.5 rad/s, hand stalled | 8.1 A |
| **the same with J3, J4, J7 at 7.6 rad/s** | **10.6 A, too much** |
| no torque limits, everything stalled | 29 A |

- Limits used: J1 and J2 8.5 N·m and 2.5 rad/s, J3 and J4 6 N·m, J7 and hand 2.5. J2's 8.5 is only for short moments, see [LIMITS.md](LIMITS.md#j2s-torque).
- **So J3, J4 and J7 also need a speed limit of about 2.5 rad/s whenever everything moves at full force,** or the program keeps the sum of all motors below 9.5 A. With the +-30 % the 8.1 could be 10.5, so the sum has to be watched either way.
- **The waist hangs on the left arm port,** rose's figures, also calculated: at most 0.13 A while walking or balancing, 1.75 A when it turns with its full 8.5 N·m, 1.8 A in a fall. Together with the arm: 7.2 A in the hardest normal movement, 9.9 A with everything at its limit. **So arm and waist don't move at full force together.** The waist keeps at least 5 N·m while walking (rose), that's 0.9 A.
- **An almost empty battery, 36 V, needs 22 % more current:** 8.7 A in normal use, 11.4 A if the sums are also 30 % too low. So torque limits alone don't keep it below 9.5 A at every charge. The program has to watch the sum.
- **The neck hangs on the right arm's port, J13** (nerv: the board has four ports, two legs and two arms, none free). Plan with 0.3 A at 44 V and 0.35 at 36 V for both neck motors (skul, by hand, mostly a guess about idle losses). Right arm plus neck with everything at its limits: 8.4 A at 44 V, 10.3 at 36 V, up to 13.4 with the 30 %. **So the program keeps arm plus neck below 9.5 A with the 30 % counted in,** the same as arm plus waist on the left port.
- **Both neck motors have their torque limit set and read back before that port is loaded.** One without a limit can draw about 4.3 A at 36 V. A short in the neck's cable switches the right arm off too; on the first robot any port that trips opens the main breaker anyway (nerv). The head's computer isn't included.

**Joint by joint**
| joint | travel | how | wire in it | spare | tightest bend, middle of the wire | twist |
|---|---|---|---:|---:|---:|---:|
| J1 | -80 to 185 | flat coil between shoulder plate and part 2, wires stacked, 2.9 to 3.7 turns | 585 mm | 17 % | 20.9 mm | none |
| J2 | -12.5 to -190.5, 203 counted | flat coil round the pin's end in the back cap, 2.1 to 2.6 turns | 310 mm | 26 % | 15.1 mm | none |
| J3 | [-130 to 130](LIMITS.md#j3) | loose loop from the cup to J4's plug | 84 mm | | 6 mm | 130 degrees |
| J4 | -2 to 121 | see ["Wire from J4 to the hand"](#wire-from-j4-to-the-hand) | 69 mm | | 9.7 mm | |
| J7 | -180 to 180 | wound round the 35 mm spacer, 3.2 to 4.2 turns, 23 long in the drawing | 420 mm | 15.7 to 21.2 mm, room from 14.8 to 22.7 | 15 mm | none |

- "Spare" is the room between the coil lying tight and lying loose. 17 % at J1 means the length may be off by about 40 mm either way.
- **Neither wire's page gives a bend radius, a flex life or a twist limit.** So nothing here is shown to last. J3 is the hardest place: smallest bend and all the twist. In the simulation it reaches 135 degrees both ways.
- **Fixed bends are much tighter: 1.6 to 2.4 mm to the middle of the wire,** about one wire thickness. At the slot, the neck's waist, both ends of the pin and the front plate. Bent once by hand, nothing moves there, but the mock-up has to show that the insulation takes it.

**The way, and how close it gets.** Minus runs on the outer side of J2's motor, plus and the CAN pair on the inner side. Free means beyond the wire, with 0.1 mm added to its thickness (assumed, the maker gives no tolerance). Exact distance to the exported parts. The covers' wall is 2 mm everywhere, hidden lip included.
| place | power wires free to metal | CAN | power wires free to the 2 mm cover | one more 1.83 wire for bonding |
|---|---:|---:|---:|---|
| part 2's slot | 0.50 | 0.48 | | fits, 0.48. The others there drop to 0.43 |
| neck's waist, round the rear cheek | 0.28 | 0.30 | 0.29 | **tight: 0.08, about 0.2 missing** |
| bearing pin, 8.5 hole | 0.34 | 0.27 | | fits, 0.34 |
| between J2's motor and the rear plate | 0.33 | 0.28 | | fits, 0.34 |
| past part 3's front plate, nothing cut | **0.36** | 0.29 | 0.38 | **tight: 0.11, about 0.2 missing** |
| cup's notch | 0.36 | 0.30 | 0.92 | fits, 0.36 |

- **Something smooth between wire and metal** at the slot, the waist, the pin's ends, the front plate and the notch: polyimide tape on the metal, about 0.07 mm with its glue. That leaves 0.29 past the front plate and 0.21 at the waist. The exact tape isn't picked.
- **Condition: no metal is made before a printed mock-up with real wire and tape has shown that they pass the slot, the neck's waist and the front plate** (coordinator).
- **The same mock-up decides the coil under part 2's floor** (coordinator). The innermost turn is drawn 0.2 further out, at 20.9 mm. A round wire then has 0.72 mm of air to the 3.5 radius. With four wires each 0.1 thicker and the radius 0.1 off it's 0.42. To the hub it's 0.81. **The same tape goes on the radius and round the hub**, it leaves at least 0.35. The coil isn't held in place, so it can still lean on the hub when the shoulder turns: then it rubs on tape, not on aluminum. Try it with the thickest wire of the batch, over J1's full travel, and look for rub marks and worn tape.
- **Bonding wire: not decided, not a part, only room kept** (blue in the drawing). Both cuts are big enough for it, so no metal is cut twice. J3 loses no range: simulated to 135 both ways with a 4.8 mm bundle, five wires make about 4.6. About 0.2 mm is missing at the neck's waist and past the front plate. A 1.5 mm wire would do at both. From J4 to J7 only up to 1.3 thick fits.
- The neck's wires don't move with J2. Everything that does was turned from -10.5 to -192.5, so 2 degrees past both stops: metal stays at least 7 mm away, the upper cover 3.1. Run with the older tab. Not run again with the arcs' lid.
- In the arm the wires cross to the front before they reach J2's stop, which is at the back. J3's loop ends at x 138, the first elbow piece begins at x 148.

### J3 without power
The software limit of 130 doesn't exist when the motors are off, and the motor's own drag isn't measured. Without a stop part 4's strap would catch the wires from about -140 and +150 on, stretch them by 10 to 38 % in the simulation and pinch them.

**So J3 has a solid stop, drawn in parts 3 and 4, both arms.** Two blocks on the cup's front face and a boss under part 4's strap that meets their ends. No extra part, milled along with the rest. The blocks go out to radius 28.8 and rise outward in three steps, 1.4 to 2.2 high, because the strap above rises too.
- **Contact at +137 and -137.25** on the exported files. Nothing else touches over the whole travel, the forearm stays clear of the boss over J4's whole travel, J3's screw heads stay free. By drawing 0.25 to 0.35 mm between the blocks and the strap's edge, 0.3 between boss and cup. The wires pass the blocks with 1.6 mm.
- **The motor's full 14 N·m: holds.** 0.4 mm blocks, average over the worst 5 mm³: 65 MPa in the cup, 57 in part 4, so more than 6 to yielding. Highest single block 139 (3.1). No fatigue.

| by hand, one contact | yields | breaks |
|---|---:|---:|
| contact faces, 8.1 mm² (dent, nothing comes off) | 93 N·m | |
| boss under the strap, bending | 161 | 189 |
| block on the + side | 168 | 196 |
| block on the - side | 206 | 241 |

**On the hoist,** rose's 1,920 simulated runs, nothing measured: both elbows bent the same, J3 starting anywhere from -130 to 130, no drag in J3, 6,000 N·m per rad at the stop (a guess), 100 mm slack in the strap, no hoist frame, one arm raised 60 degrees. Highest hit of either arm in N·m, energy in brackets. **Bold is above 93 N·m, about 0.72 J, where the faces start to dent:**

| elbow | power gone, hand empty / 0.35 kg | hard shove, hand empty | hard shove, 0.35 kg |
|---:|---|---|---|
| **8** | 47 (0.23) / 54 (0.30) | 69 (0.49) | **96 (0.96)** |
| 15 | 52 (0.29) / 55 (0.32) | 80 (0.68) | **96 (0.96)** |
| 20 | 54 (0.30) / 54 (0.30) | 89 (**0.78**) | 92 (**0.82**) |
| 30 | 60 (0.37) / 58 (0.36) | **100 (0.95)** | **118 (1.45)** |
| 45 | 81 (0.69) / 85 (0.75) | **136 (1.94)** | **112 (1.32)** |

- **The highest value hangs on one or two hits** out of 96 runs, so 20 isn't better than 8. In rose's model the stop gives back less than it takes, so the energy can be over 0.72 J with the torque under 93. The energy counts. At 8 with 0.35 kg one single hit is over it, the next is 0.63.
- The angle is the one just before the motors go off, after that the elbow swings freely. The worst hits come 0.4 to 0.55 s later, when it's almost straight again.
- **Above 93 the faces get dented. By hand nothing comes off, but that isn't shown.** A stiffer arm than assumed gives more torque: twice as stiff, 1.4 times.
- **Rule for the first sessions on the hoist** (coordinator, 2026-12-24): elbow at most 8 degrees, on the raised and on the hanging arm. The program enforces it. **Hands empty:** with 0.35 kg no angle is safe in a hard shove.

**Hard falls without the hoist: NOT shown to hold.** 384 simulated limp falls, about 1,500 hits: 95 % stay below 130 N·m, a hit with 6 J makes 242 to 268, the single worst one, 13 J, 357 to 395.
- **So in the worst falls a block or the boss can break off. That breaks the rule that nothing breaks off, and stays open.**
- **Where a loose piece goes:** about 6 x 6 x 2 mm, into the space under the lower cover, right beside the wire loop. It can jam J3 or rub through a wire.
- **What the cable does past 137:** from about -140 and +150 on, the strap drags it along, stretches it by 10 to 38 % in the simulation and pinches it. With power on that can be a short.
- **J3's motor takes the same push sideways,** because only one contact carries it: about 5 kN at 125 N·m, 10 kN at 260. RobStride gives no figure for that bearing. Two contacts opposite each other would cancel most of it, that would be a new design.
- **No extra piece for now** (coordinator). Until then, after every fall: look at the blocks, the boss and the wires, and look for a loose chip. J3 isn't enabled beyond 130.

**Order**
1. All wires come as bare ends. No plug fits through the pin or the slot.
2. Tape on the metal edges, **and on part 2's 3.5 radius and round its hub, where J1's coil can rub.** Coil in the shoulder plate, four ends through part 2's slot, part 2 onto J1.
3. Round the cheek, coil in the back cap, through the pin, between the motors to the front. Then the caps.
4. Crimps last.

**Branches: crimped, not soldered, only where nothing moves, insulated and held on both sides.** Each motor has only one plug that can be reached, the second points into a cover or J2's stop. So the main wires run past and every motor gets a short branch.
| crimp | wires | where |
|---|---|---|
| J2, plus and minus | 16 through, 16 to the plug, so the port's cut-off covers the branch too | in the channel between J2's and J3's motor, x 38 to 40 |
| J3, plus and minus | 16 through, 16 to the plug | beside J3's motor, in front, x 45 to 90 |
| J2 and J3, CAN | 26 through, 26 to the plug | the same two places, not side by side with the power crimps |
| J4's plug, plus and minus | 16 in, 20 on | open until the way without a fuse is settled |

- **Type:** closed copper barrel for the summed cross section, all wires side by side in it (parallel splice), pressed with the maker's own tool, heat-shrink with glue over it. The part number isn't picked, and whether the barrels fit beside the motors isn't drawn.
- **Pull test before the first real one:** five samples of each combination with the real wire, barrel and tool, pulling on the thinnest wire. It must hold 133 N on 16 AWG and 13 N on 26 (30 and 3 lbf: UL 486A for terminals, stricter than UL 486C for splices, both from [a summary](https://cirris.com/crimp-pull-testers-pullout-force-per-wire-size/); check the current standard). One failure: change barrel or tool and start again.
- **Resistance of every crimp,** measured with four wires over 30 mm with the crimp in the middle: 0.6 milliohm at most from 16 to 16 AWG, 0.9 from 16 to 20. After the pull and bending tests it may have risen by 20 % at most. Limits calculated from the wire's own resistance, agreed with nerv, nothing measured.
- **Clamps:** at the shoulder plate's slot, on part 2 beside its slot, on the cheek before the J2 coil, on both sides of every crimp, 65 mm in front of J4's axis.
- **Swapping a motor:** open the cover, pull its plug, no wire cut. J1's also needs part 2 off, J3's the front plate.
- The 120 ohm resistor goes near J7, not into the hand. Check first that no motor has one inside.

**Still open**
- **Thin wire after J4:** slow limit possible in software, not settled. Cam and the coordinator decide. Coordinator: J3's stop in hard falls, the bonding wire, after the housings were measured.
-
- Whether the motors' solder cups take these wires, two at once at J4: measure a real plug. One shop's page [recommends 18 and 24 AWG](https://www.tradeinn.com/techinn/en/amass-am-xt30-2-2--f-adapter/143359317/p).
- Tape, barrels, and room for the barrels.
- Room above the board for the chest's plug: rose.
- **Before release: bend test on a printed mock-up,** real wires, all joints over their full travel, J3's loop and J4's ETFE first, number of cycles written down, resistance before and after.

## Wire from J4 to the hand
**Wire from J4 to J7: a way that fits (layout, one wire simulated).** J4's second plug can't be used: turned to the middle of the travel it still comes out through the forearm's skin at both ends. Instead J7's wires leave from the same plug that feeds J4, two wires per contact: one plug at J4, one at J7, no splice. They run over the top and round behind the motor (r 25.5), come forward beside it at -48 degrees, parallel to J4's axis, and swing from there into the forearm. No opening in the visible skin.
- Free length 69 mm, clamped 65 mm in front of J4's axis. Bend radius at least 9.7 mm from -2 to 121 degrees. At least 3 mm from the wire's middle to the outside of the cover, more than 5 to part 5.
- Wires up to 1.3 mm thick fit as is. With 1.7 mm the hidden lip in the seam has to lose 0.5 mm.
- **The fixed point in front of J4** is at x 240, y 2, z 8, so 8 mm off part 5's beam. A small printed saddle holds the wires there.

**From there to the hand: drawn** in [cables.loon](cables.loon), elbow straight, J7 at 0. Spacer, clip and saddle: [lymb_mini_j7.loon](../../lymb_mini_j7.loon). Four wires side by side as a flat ribbon, 4.9 wide at the most, no sleeve.

| piece | length | held by |
|---|---:|---|
| J4's plug to beside J4's motor, behind it | about 125, estimated, not drawn | tape on the motor's housing, to be tried |
| beside J4's motor to the saddle, the piece that bends | 69 | saddle on part 5's beam, one cable tie round everything |
| saddle to J7's plug | 63 | plug |
| J7's plug to the clip, along the back of J7's motor | 60 | printed clip on J7's front, two M3x6, one cable tie |
| winding round the spacer | 420 | cable tie round the spacer, just before the hand |
| tie to the pins | 18 to 36 | tied again in the hand's channel, right behind the pins (skul) |

- **Cut: four wires of 290 from J4 to J7, four of 540 from J7 to the hand.** Two wires meet in each cup of J7's plug. No crimp and no plug after that, the hand's four are soldered to its pins.
- **Free by calculation,** wire at its middle size, cover with a 1.8 wall: 0.6 to the cover at the loose winding, 0.3 to J7's motor, 0.2 to the clip's edge, 0.4 to the hand's metal in the channel. The three printed or milled pieces don't touch each other or the hand's arm half on the exported files.
- **Bends:** where it moves, 9.7 at J4 and 15 at the winding. Bent once by hand and then still: 1.6 at J7's plug, 1.3 at the step into the hand's channel.
- **Where each wire ends,** seen from the motor side (contact map, [tool README](../../tool/README.md), 1c): ground at 90 inside, 48 V at 150 inside, CANH at 210 inside, CANL at 210 outside. Everything else stays empty. The wires step into the channel from the motor side at 180, not out at the rim.
- **Left arm:** the pieces up to J7's plug are the mirror image. **Winding, clip, spacer and the hand's end are the same as on the right, not mirrored,** because the hand's contacts aren't mirrored either.
- **Only the drawing was checked. The mock-up with real wire decides,** as at the other tight spots. In the last bit into the hand the drawn wires touch each other.

**Spacer:** 7075-T651, 35 long, 37 g. 29.6 across at the motor, 32 for the last 2 mm at the hand, because its arm half rests on a raised pad that wide. The pad is at x 353.8, the hand's rest face at 364.1. Six M4 cap heads, cut to 41.4: 3.6 in the hand, 35 in the spacer, 2.8 in J7's 3.0 mm of thread.

**Loads at the hand's rest face,** by hand: at most 26.7 N·m of bending with 343 N across, on the hoist with empty hands 15.6 and 281. skul's arm half holds the older, higher 38.4 N·m with a margin of 3.0. **The hand hitting the floor isn't in there:** the one simulated hit (70 mm of slack) puts about 8.1 kN on its tip, roughly 180 N·m at the hand. Not held, the arm half would bend from about 115.

- **Wire and current:** 20 AWG ETFE, how it's protected is open, see [the wires above](#cable-from-the-chest-to-the-hand). J7 plus a gripper motor of the same kind draw about 0.2 A at 48 V holding still, 1 A in slow work and 9.4 A if both give their full 6 N·m at 10 rad/s, calculated from the motor sheet (0.94 N·m per A, 2.72 ohm), not measured. Those 9.4 A aren't allowed. Nothing is known about the wire's life in this bend.
- **Before release: bend test on a printed mock-up.** Real wires, all of them as one bundle, real plugs, full travel from -2 to 121 degrees, number of cycles written down, resistance checked before and after.

---

## Withdrawn and older
**Nothing below here is current. No number from here goes into a drawing, an order or a program.** It's kept to show why the arm looks the way it does.

**Withdrawn numbers:**
- **J2's normal travel ending at -3 or -172.5,** with 9.5 degrees of room before the older tab: -3 lies behind the touch.
- **J2's upper contact at -182:** it was at -167.5, because part 2's far nose was drawn as a mirror image. Moved to -190.5.
- **J2's tab, first version** (48/53/60 and 50/55/63 N·m, 6.8 J, 8 to 10 degrees): bent over the wrong dimension, it would have been about three times too stiff. Its rest of 1.5 to 3.5 degrees behind the solid step is gone too.
- **Elbow sheet of 4.85 mm, yield 50 to 70 MPa:** now 5 mm and the ordinary range.
- **The ring's inner step at 160 MPa at 120 N·m, 480 at 227:** that sum used too much area.
- **Part 2's upper stop at 263 MPa, about 0.9 with the step closed:** mesh too coarse.
- **Three M3 per post in part 3, with 6.4 / 4.0 / 2.3 to shearing off:** that was the plan. Two are drawn, so 4.3 / 2.6 / 1.5.
- **Part 3 for $320, one arm for $1,480,** and part 2 with 248 g.
- **227 N·m at the elbow's stop:** came from a model in which the arm was one even bar.

### Aluminum arm, basis since 2026-12-24 (rough table, do not make)

Cam wants the arm in aluminum. The steel sheet parts further down are out as the basis; their stresses are still used here, because the load doesn't depend on the material. Screws, pins, bearings and the J1 stop block stay steel.

Load: 75 N·m at the capped stop, goal 1.5 on yield. "Worse fall" is 120 N·m on a tab that's already bent flat, compared with yield and with breaking strength. Yield used for 7075-T6: 435 MPa, breaking 510 (both our own cautious figures, to be replaced by the plate's certificate). Stress is the average over the worst 5 mm³ in the block models, one grid each.

| part | steel, old | aluminum, new | stress at 75 | margin at 75 | at 120: yield / break | how | rough cost each at 1 / at 100 |
|---|---|---|---|---|---|---|---|
| 1 shoulder plate | (was 6061) | 7075, 6 mm, 142 g | sized for 199 | 1.4 to 1.9 at 199 | above 2 | flat, waterjet | $40 / $12 |
| 2 turret | 6 mm, about 520 g | 7075, cheeks 7 mm, about 220 g (320 g in the older, thicker shape) | 239 (worst of three cases, 1.5 mm blocks) | 1.8 | 1.1 / 1.3 | milled | $520 / $130 |
| 3 bracket at J3 | 5.5 mm, 497 g | 7075, 7 to 8 mm at the corner, thinner walls, about 200 to 260 g | 307 at 7 mm (342 at 5.5) | 1.4 at 7 mm | 0.9 / 1.0 | milled | $320 / $80 |
| 4 elbow strap | 8 mm, 291 g | 7075, 9 mm, about 117 g | 267 | 1.6 | 1.0 / 1.2 | milled | $250 / $60 |
| 5 forearm bracket | (was 7075) | 7075, 140 g | 260 in the fall, 284 to 375 at the elbow's stop | 1.7, and 1.2 to 1.5 | 1.0 in the fall | milled | $250 / $60 |
| J2 bending tab | 3 mm steel, would tear | WITHDRAWN: 5083-O, 5 mm, 15 long, 12 wide at the root, 3 at the tip, about 2 g. New one: 7 mm, further up | bends on purpose | | | flat, waterjet | $5 / $1 |
| J4 bending piece | hand calculation only | 5083-O, 5 mm, about 6 g | bends on purpose | | | flat, waterjet or wire cut | $15 / $4 |

Costs at 1 come from arm/build/MINI-PARTS.md (estimates, no quotes), at 100 they're a guess at a quarter of that. Weights for parts 2 to 4 are the block models' volume times 2.81.

**Folding doesn't work.** At 75 N·m the parts see 239 to 342 MPa. 5052-H32 yields at about 160 and 6061-T6 at 240, so 0.5 to 0.9 before counting the softer bend. It would take roughly twice the thickness, which doesn't fit.

**Flat 7075 plates screwed together don't work for 2, 3 and 4 (hand sum).** The fall's bending moment has to go round a corner in each of them, about 70 to 120 N·m. In the edge of a 6 to 9 mm plate a screw has 6 to 7 mm of lever, so it would have to pull 12 to 16 kN. An M4 manages about 5.

**WITHDRAWN, bent over the wrong dimension, replaced since by [two arcs](#j2s-stop-two-soft-arcs). J2's bending tab, 5083-O:** 50 / 55 / 63 N·m for soft, normal and hard sheet at the energy of a level fall (6.8 J), after 9.8 / 8.7 / 8.1 degrees. Largest stretch 17 to 21 %. The sheet can be folded round 1 × its thickness at 6 mm ([Bluescope](https://bluescopedistribution.com.au/?p=7638)), which is about 33 %. So J2's stop stays at -12.5. It's 2 mm thicker and 3 mm longer than the steel tab, and its place isn't laid out. Slice model of a cantilever, not measured.
**The planned steel tab was wrong:** by the same sum the straight 3 mm tab in 700 MPa steel stretches 51 to 56 %, far beyond what it can take. It would probably have torn.

**J4's bending piece, 5083-O (2D plastic model):** one 5 mm plate, four links of 4.2 mm at each end, slots 1.2 mm, contact face slightly rounded, 53 degrees of arc per end, so both ends fit in the 163 degrees there are. Same at both ends, mirrored.

| degrees | 1.3 | 2.3 | 3.3 | 4.4 | 5.4 | 6.4 | 7.5 | 8 | 9 |
|---|---|---|---|---|---|---|---|---|---|
| N·m | 31 | 39 | 43 | 50 | 72 | 100 | 130 | 153 | 191 |
| J | 0.6 | 1.2 | 1.9 | 2.8 | 3.9 | 5.5 | 7.7 | 9.0 | 12.2 |
| largest stretch, % | 8 | 18 | 29 | 38 | 39 | 46 | 51 | 52 | 55 |

- It needs a thin rim outside, r 27.15 to 28.4 and up to y 29.5, as part of the ring. Without it the links walk outward through the cover (7 mm in the stainless version). With it nothing jams.
- 3.4 J (folded at 80 degrees) are taken at about 5 degrees and 62 N·m. The worst power-off case, 9.3 J, needs about 8 degrees and 155 N·m.
- **Open: cracks.** More than about 33 % stretch at the slot ends, from about 4 degrees on, isn't shown to hold. The gaps close and the rim holds the pieces, so it can't fly apart, but it could lose force. Rounder slot ends come next. Stainless 304 gives nearly the same curve with 28 % at 5 degrees and 45 % at 8, and it can take much more. The strength spread is only run for stainless: 40 / 48 / 58 N·m at 3.8 degrees.
- Before release: a static load test on one built elbow in steps up to 75 N·m, weights only, no power.

**The 227 N·m is out.** It came from a model in which the arm was one even bar. With the weight of each section (1.45 kg beyond the elbow) the chest's fall simulation gives, for 24 falls each and a hard stop: folded at 80 at most 89 N·m and 1.9 J, power off at most 141 N·m and 5.5 J. The section "Worst fall, 227 N·m" below stays as a check with a lot in reserve.

**What loads the arm most is the robot falling onto it: chest on one side, floor on the other, J3 bent in between.** (Corrected: it isn't the forearm hitting the floor sideways, and the earlier peaks came from a model whose upper arm passed through the chest.) Tilt in N·m, averaged over about 2 ms, highest of 44 to 48 simulated arms per box, behind it how many arms go above 75 / 150 / 220:

| give at the arm | J3, folded, empty | J3, folded, 0.35 kg | J3, power off, empty | J3, power off, 0.35 kg | elbow, highest | J7's back, highest |
|---|---|---|---|---|---|---|
| none | 126; 1/0/0 | 416; 2/1/1 | 498; 9/7/5 | 546; 12/9/8 | 108 | 156 |
| 3 mm | 70; 0/0/0 | 236; 3/3/1 | 285; 9/4/1 | 298; 10/7/3 | 62 | 106 |
| 6 mm | 52; 0/0/0 | 43; 0/0/0 | 211; 8/3/0 | 230; 9/6/1 | 63 | 87 |

**So with the power off the arm isn't shown to stay whole.** Even with 6 mm of give one arm in 46 goes above 220, and how much real covers, floor and frame give isn't known. The chest in that simulation is a plain box and the arm a round bar, so the numbers will change. **Open, and a condition for walking without the hoist.** After every fall check J3 and J4 for play.

**Check load for parts 4, 5 and J4's housing: 175 N·m** (141 × 1.25, because 24 falls are few). One arm in the newer runs, weak sheet and power off, reached 189 N·m and 10.2 J, more than the piece can take, so 189 is checked too.

| | 175 N·m | 189 N·m |
|---|---|---|
| part 5, fresh piece, 1 mm blocks | 0.8 % at the worst spot | 1.1 %, worst 5 mm³ at 440 MPa |
| part 5, used-up piece | 0.3 % | 0.4 %, worst 5 mm³ at 435 MPa |
| part 4 | covered by the run at 227: 0.5 % | same |
| J4's housing screws, 8.8, breaking (front / back) | 0.90 / 0.95 | 0.84 / 0.88 |

Part 5 has a 6 mm radius in its corner now. At 75 N·m its worst spot is at 332 MPa, below yield. The radius needs about 2 mm of chamfer on the ring's step and a small one on the piece. **The housing screws are the weak link and are below 1 here.** Their grade is unknown, all of it is read from RobStride's public file.

#### Worst fall, 227 N·m at the elbow's stop (2026-12-24, calculated, do not make)

Block models in which 7075 yields at 435 and hardens to 510 MPa. The limit is the stretch: 5 % for the plate's weak direction, to be replaced by the certificate. Solver checked on a plain bar against the hand sum.

| in the chain | at 227 N·m | stays on? |
|---|---|---|
| part 4, both directions | 0.5 % stretch at the worst spot, 1 mm blocks. At 272: 0.9 % | yes |
| part 5 at the stop | 0.5 % over the worst 5 mm³, 3.7 % in the single worst block at (182, 30, 16), 1 mm blocks. That corner gets a bigger radius, the finer run isn't finished | yes, with little room at that corner |
| J7's mounting, 4 × M3 | about 2.1 kN each, they break at about 4.0 (grade 8.8). In RobStride's 3D file they go through the back cover into the body | yes |
| J3's output, 6 × M3 | 1.8 to 3.7 kN, depending on how freely the shoulder gives way. 8.8 breaks at 4.0, 12.9 at 6.1 | yes, with 12.9 |
| J3's output bearing | tilted with 144 to 307 N·m, no limit known | **open** |
| **J4's housing** | **the stop's force goes from the front flange to the back cover. By RobStride's 3D file those are held by six M2 and four M2.5. At 227 N·m each would carry 1.4 and 2.2 kN, and shears off at about 1.0 and 1.6 (8.8), or 1.5 and 2.5 (12.9). The grade isn't known** | **not shown: with 8.8 screws the forearm can come off** |

At 75 N·m the same housing screws have a margin of 2.1, at 120 1.3 (both for 8.8, on breaking, without friction). Read from a 3D file, not from a motor.

**The catch: a metal cup round J4's motor.** One turned 7075 part, about 25 g: a 2 mm disc behind the motor, screwed to part 4 with six M3, and a wall round the motor, inside r 28.6, outside 29.4 at the front to 30.1 in the middle. At the front twelve flush M2.5 pins tie it to the rim of the stop's ring. Slots for the plug and for J7's wire. It leads the stop's force past the housing, and it holds the forearm if the housing breaks.
- With the motor's housing left out completely it carries 227 N·m by itself: 0.9 % stretch in the worst block, 368 MPa over the worst 5 mm³ (0.7 mm blocks, one block through the thin wall). The pins and screws themselves are hand sums: 0.7 kN per pin, 1.5 kN per M3.
- It fits under the cover, but only with **1.2 mm of cover plus 0.4 of air** over the front 10 mm or so of the motor, instead of 2 mm of cover. The outside shape stays the same.
- Part 4's end becomes 7 mm instead of 9 to make room for the disc. Not calculated yet.
- Order: cup onto part 4, motor in from the front, its four back screws, stop ring onto the front, then the twelve pins from outside.

**No through bolt:** the RS00's 3D file shows no hole through its middle.

#### Room check and finer runs, 2026-12-24 evening (replaces the numbers above where they differ, do not make)

Distances are to the outside of the approved cover, goal 2 mm. Stress at 75 N·m, block models with glued joints, average over the worst 5 mm³ (part 2: 10). The single worst corner is in brackets.

| part | shape | fits? | stress at 75 | margin at 75 on 435 | margin at 120 on 510 (scaled) |
|---|---|---|---|---|---|
| 2 | milled, cheeks 7 mm, two noses out to r 30 for the J2 tab | yes, 5 mm | 240 (291), 1.5 mm blocks only | 1.8 (1.5) | 1.3 |
| 3 | **three pieces:** two 6 mm side plates and a milled cup in front of J3, about 240 g with the tab's bar | yes, rails trimmed to 2.2 mm | 232 and 255 at 1.5 and 1 mm blocks (274, 362) | 1.7 (1.2) | 1.25 |
| 4 | milled, 9 mm | yes, once about 50 mm³ is trimmed at the end's corner (1.6 mm there now) | 267 and 280 at 1.5 and 1.25 mm blocks (323) | 1.55 (1.35) | 1.14, short of 1.2 |
| 5, elbow stop | milled, foot's wings cut away beside the bending piece | yes, only material removed | 254 and 283 at 1.5 and 1.25 mm blocks (401, 376) | 1.5 (1.1) | 1.13, short of 1.2 |
| 5, fall | same | | 236 (241) | 1.8 | 1.35 |

**Part 3 can't be one piece.** J3's motor is 57 mm across and 51 long, the gap between part 3's walls is 45 to 46.5. It can't be put in from any side. That also holds for the folded steel version, where I missed it. Split like this it goes in: the motor into the cup first, then the side plates.
- Cup: ring 6 mm thick with four posts, 28 long, between the side plates, 0.7 mm clear of the motor. Three M3 and a pin per post through the plate's face. No screw in a plate's edge. The joint is glued in the model, the screws are a hand sum, see above.
- Front side plate: flat, outline cut only. Rear side plate: flat outline plus one hollow for the motor.
- Part 4 has to move 0.8 mm away from J3 to clear the 6 mm ring by 1.5.
- The rear plate's window corner needs a radius of 5. With it the corner falls from 274 to 212 at 1.5 mm blocks. At 1 mm blocks the worst corner of the whole part is then 255, the average 235, so 1.7 on yield everywhere.
- Rear wall y -22 to -28, part 2's cheek -29.5 to -36.5, J2's cable where it was.

**The plate try, on part 3:** flat plates only would be two sides, a base and four corner blocks, so seven pieces, and the slots for the tabs would leave 0 to 1 mm at the base's edge. Stopped there as agreed. The split above keeps the two sides as plate.

**J2's tab has a place.** On the arm's middle line, in the plane of part 2's rear cheek, y -29.5 to -34.5. Its foot is a bar across part 3's rear plate at x 44 to 57, on 1.5 mm shims, countersunk screws, at least 2 mm under the cover. The noses touch it at r 28 instead of 33, at -12.5 and -182. Checked over the whole travel with 10 degrees of overrun at both ends: nothing else touches. Two posts beside it at r 31 to 36 are the solid step. **The rest of this paragraph is WITHDRAWN, see "second version" above.** Final size: 15.5 mm wide at the root, 3.4 at the tip, 16 long, 6 mm wide head: 48 / 53 / 60 N·m at 6.8 J after 10.2 / 9.0 / 8.2 degrees for soft / normal / hard sheet, stretch 16 to 13 %. Checked with 13 degrees of overrun, so soft sheet keeps about 3 in reserve. **Drawn** in `arm/lymb_mini_j2_arcs.loon`, four M3 countersunk and two 3 mm pins: about 1.8 kN per side at 60 N·m, 117 MPa under the pin. Its foot has 3 mm radii, which aren't in the bending sum: they make it a little stiffer. The export was measured against the drawing and matches. Before release: the bend on a real strip with the real radius, and the certificate's values.

**J4's piece: 5083-O doesn't reach the goal.** Goal: 25 % stretch or less at 8 degrees, and solid after that. Six links per end, 73 degrees of arc:

| | stretch at 4.4 / 7 / 8 degrees | N·m at 4.4 / 7 / 8 | J at 8 | goes solid? |
|---|---|---|---|---|
| 5083-O, 3 mm links, wide round slots | 14 / 23 / 27 % | 19 / 21 / 22 | 2.4 | no, the slots are too wide to close |
| 5083-O, 3 mm links, a bump in each slot that closes it | 30 / 37 / 46 % | 27 / 73 / 95 | 5.4 | from about 5 degrees |
| stainless 304, 2.2 mm links, same bump | 15 / 24 / 32 % | 23 / 83 / 95 | 5.4 | from about 5.5 degrees |

304 usually stretches 40 % or more before it breaks (to be checked on the certificate), 5083-O about 20 to 25. From 8 to 8.5 degrees the 304 run becomes unreliable.

**Could later be cut from an extrusion or forged:** part 4 and part 5 forged, part 2 from an extruded U with the hub turned. Part 3's plates stay plate, the cup could be forged. None of it checked with a maker.

227 N·m on the new parts: see the section above.

**Corrected later the same day.** The first table was too optimistic. In the level fall (177 N·m at J2's stop) the milled 7075 parts don't reach 1.5 either:

| milled 7075 | worst stress, block model | yield used | margin |
|---|---|---|---|
| part 2, level fall / fall about J1 | 353 / 408 to 457 MPa | 400 | 1.1 / 0.9 to 1.0 |
| part 5, worst pose | 602, 603, 635 MPa at 2, 1.5, 1.2 mm blocks, still rising | 435 | about 0.7 |

The 1.6 given for part 2 before was for a fall from 60 degrees (128 N·m). Folded aluminium (5052, 6061) reaches 0.2 to 0.5 on parts 2 and 5. Hardened steel for 2 and 5 is not decided. Being worked out first: a metal stop that bends in a hard fall, and flanged shapes.

Load case: limp fall from level onto the stop, 0.35 kg in the gripper, corners included. Goal: 1.5 on yield, 2 mm under the approved cover. "Model" = block model, "hand" = hand sum on the thinnest section, corners only estimated. Joints are treated as one piece everywhere.

**First idea for parts 2, 4 and 5 (open for 2 and 5):** laser-cut 42CrMo4 plate, folded while soft, then hardened and tempered, then the few exact holes reamed. Ready-hardened sheet doesn't work here: Strenx 960 needs an inside radius of 3.5 × thickness, 1100 needs 4 × ([SSAB](https://www.ssab.com/en/brands-and-products/strenx/guarantee/thickness-flatness-bending)). That is 28 mm or more at 8 mm, and only about 14 fit. 17-4PH plate is hard even when annealed, one dealer names 7 × ([Penn Stainless](https://pennstainless.com/?p=10082)).

| part | today | sheet version | bends | margin (rough) | mass today → sheet | fits under the cover |
|---|---|---|---|---|---|---|
| 1 chest plate | 6061-T6 plate, 4 mm: **too weak, out** | 7075-T6 plate, 6 mm, flat, grown 2 mm inward. Countersinks drilled | 0 | see below | 91 → about 140 g | yes, rear corner waits for rose |
| chest block (J1 stop) | 42CrMo4, milled | two cut plates, 3 mm foot + 9 mm arc (6 above the foot, the rest let through it), pins and screws | 0 | not calculated | 59 → about 60 g | yes, front corner waits for rose |
| 2 turret | 7075, milled from one block | U from 6 mm plate, inside radius 9, plus a turned hub on J1 | 2 | **do not make.** Too high: about 1.5 at 1,000 MPa (hand). Block model: 835 MPa in the cheek, 1,330 at the hub's edge, so 1.2 and 0.75 | 318 → about 520 g | yes, thinner than today |
| bearing at J2 | bush in the milled cheek | bought bush 20/23 in a turned steel ring, screwed to the cheek | 0 | bush pressure low | 8 → about 20 g | yes |
| bearing pin | steel, turned | unchanged, turned | 0 | unchanged | 44 → 44 g | yes |
| J2 stop pad | on the milled wall | two cut steel plates, 5 mm each, pinned and screwed to the wall | 0 | not calculated | 12 → about 33 g | yes, same shape |
| 3 walls + J3 ring | 7075, three pieces that would have to be joined | one U from 3 mm steel, 700 MPa: ring in the middle, two walls | 2 | **do not make.** About 1.7 (hand, probably too high) | 171 → about 260 g | yes. One J3 screw head is close to a fold |
| 4 elbow strap | 17-4PH, milled, about 1.4 to 1.6 | L from 8 mm plate, inside radius 12, plus a turned disc in J3's bore | 1 | **do not make.** **835 MPa (model, 1.33 mm blocks): 1.5 at 1,250 MPa yield, 1.2 at 1,000.** With a second 4 mm plate at the pinch 640: 1.55 at 1,000 | 307 → about 280 g (+22 with the second plate) | yes, but the cover is 0.8 mm short at one spot, x 150. The milled part has the same problem |
| 5 forearm bracket | 7075, milled | Z from 6 mm plate, plus a cut disc behind J7 | 2 | **do not make.** Too high: about 1.9 at 1,250, 1.5 at 1,000 (hand). Block model, 2 mm blocks: 743 MPa, so 1.3 at 1,000 | 112 → about 230 g (block model: 355) | yes. Without the disc two J7 screws would sit in the fold |
| J7 spacer | 7075, turned and slotted | turned bar | 0 | joint opens at 65 N·m, load 36 (1.8) | 37 g | yes |
| J7 flange | the arm half of the chuk replaces it | skul's part | | | | |

**Milling:** no part needs milling from a block. Left over are turned parts (hub, two discs, pin, bearing ring, spacer) and reamed or countersunk holes in cut plates.

**Mass and payload:** about 0.2 kg more on the moving arm and 0.2 kg more at the shoulder, per arm. Holding the arm level takes about 5.0 N·m at J2 instead of 4.7. For the same torque that costs about 60 g of payload.

**Open:**
- Yield after hardening (1,000 or 1,250 MPa) and the bend radius of 1.5 × thickness in soft 42CrMo4 are assumptions, not from a data sheet. The harder it is, the more brittle in a fall.
- Plates warp when hardened. How much decides which faces must be ground or machined afterwards.
- The second plate on part 4 only helps if screws or rivets carry the shear between both plates. Not calculated.
- Part 3 has no block model yet. Parts 2 and 5 have only a rough one.
- Grain direction: fold lines across the rolling direction, on every part.

### OUT as the basis: plan of 2026-12-23 with 700 MPa steel sheet

Working basis, not approved by Cam yet. **Do not make.** Block models with glued joints, corners included. The arm is sized for 75 N·m at J2's stop, and checked at 120 N·m, where a used tongue lies on its solid step.

A small steel tongue replaces the hard stop: 3 mm sheet, 10 wide, 12 long, root clamped. It bends at about 50 N·m (37 to 69 with sheet tolerance and strength, hand sum).

Worst corner / average over the worst 5 mm³ (part 2: 10 mm³), coarse to fine blocks, in MPa:

| part | made from | corner at 75 N·m | average at 75 | margin on the corner | corner at 120 N·m (scaled) |
|---|---|---|---|---|---|
| 2 | 6 mm sheet, turned hub 38 mm wide with a 2.5 mm radius under the floor | 335, 405, 334 | 274, 298, 292 | 1.7 | 650 of 700 |
| 3 | 5.5 mm sheet, rails 9 mm wide, bearing wall 4 mm further out | 407, 464 | 373, 394 | 1.5 | 740 of 700, average 630 |
| 4 | 8 mm sheet | 340, 355 | 325, 314 | 2.0 | 570 of 700 |
| 5 | milled 7075, foot flush on J4's disc, wider elbow, about 142 g | 172, 211, 236 | 168, 204, 227 | 1.8 | 378 of 435 |

The single worst corner still rises with finer blocks on parts 3 and 5, and jumps on part 2. The averages of parts 2, 3 and 4 agree within 10 %, part 5's within 11.

Part 3 only fits because part 2's cheeks are 6 mm sheet now instead of 8 and 9.5. Part 2's bearing cheek lies at y -30.5 to -36.5.

**Why part 5 stays milled:** in sheet it weighs about 400 g instead of 142, far out on the arm. That costs about 130 g of payload.

**J2:** stop at -12.5, the arm hangs straight. With the weakest tongue the cover presses 2 to 3 mm into the chest in the worst fall.

**J4's stop: NOT SOLVED. The metal has a place, but the load isn't settled.** Measured in the cover model with a 1.5 mm wall. A 2 mm ring lies on the motor's front face, held by all six M3 and two pins. On it a curved block, r 19 to 27, up to 31 mm in front of J4's middle. At least 2.3 mm from the block to the outside of the cover, over the whole travel including 8 degrees of overrun. Part 5's foot gets 1.5 mm hollowed out over the ring, and its two sides are cut radially at 45 degrees so they meet the block square.
- Screws at 120 N·m: 1.25 kN each, 2.9 on shear. With a partial ring and three fasteners it would be 0.5 to 0.6, so the ring has to be complete. These screws don't hold the motor; its four rear ones do, 1.6 kN each at 120, 2.3.
- Part 5 at 120 N·m with the new foot: worst 441, average 377 MPa of 435 in the stop case (1.25 mm blocks), 377 and 369 in the fall cases (1.5 mm blocks). So 1.15 on yield at worst average, one grid each, and the corner at the block is just above yield. Open.
- **The housing:** in this layout the stop's force goes through the RS00's housing from front to back. The motor makes 14 N·m at most and there's no number for its housing. So no 120 N·m through it.
- **Strap beside the motor: doesn't work.** Between the motor (r 28.5) and the turning cover there's room up to r 30.3 in the middle and only r 29.4 at the front, so under 1 mm of metal. The motor's plug leaves about 13 mm of width. Even at 1.5 mm thick it would take 2 to 4 % of the load, with the housing's wall guessed at 1.5 to 4 mm, and bend at 1,500 to 2,400 MPa if it had to take all.
- **Bending piece, by hand only:** one curved 5 mm plate, held by the six motor screws, with two short links in a row cut into each end. One part to swap. Links about 2.4 mm thick, about 50 N·m, 8 degrees until they close. That takes about 7 J. After that the end is solid again.
- **Load in a fall of the whole robot (chest's simulation, 24 falls each, this arm's masses, stops at 6 and 113, not measured):** folded at 109 degrees the bent end sees up to 38.9 J. Folded at **80** it's 3.4 J with the bending piece, which then never closes. With the motors off 80 can't be counted on: one fall in 24 at each end uses the piece up, 156 N·m on the straight end and 113 on the bent one. With no piece, or one already used up, it was 90 and 227.
- **What the parts reach, scaled from 120 N·m, average:** at 156 N·m part 5 490 of 435, part 4 709 of 700, so both would just bend. At 230 they'd be far over (723 and 1,045), and the motor's rear screws at 1.2. Open: which of the two loads counts, and what may bend.

Planned travel 6 to 113 degrees instead of 0 to 120. The covers touch at about -2.5 and 121.4.

**J1:** 8 mm tongue plus solid step at about 125 N·m.

**Before the rule "no raised arm" can go (added):**
- J1's stop: a fall from straight overhead uses up the short tongue and ends on the solid step at about 125 N·m. Parts 1, 2 and the stop block need their own run at that load.

**Build notes**
- After every fall: cover off, look at each tongue, replace a bent one, then check J1, J2, J3, J4 and J7 for play.
- A second fall on a bent tongue ends on a solid step at roughly 120 N·m.

| plate | weight | margin, motor stiff | margin, motor elastic |
|---|---|---|---|
| 6061, 4 mm | 91 g | 0.40 to 0.51 | |
| steel 700, 4 mm | 265 g | 1.18, screws loose 1.13 at (49, 15) | 1.21 |
| steel 700, 5 mm | 331 g | 1.59, screws loose 1.49 at (49, 15) | |
| **7075, 6 mm** | **142 g** | 1.29, screws loose 1.15 at (49, 15) | **tight 1.49 and 1.85, loose 1.48 and 1.43** (1 and 0.75 mm blocks; block's foot included) |

- So 1.5 holds only with the M4 tightened, and at 1 mm blocks just about. Single corners reach 484 MPa of 435 at the edge of the clamped spot. Both go on the list for the release run.
- Steel is 120 to 190 g heavier per side than 7075.
- **Older, for the block before it was turned:** M4x20 for all eight, heads flush, 1.85 mm deep. Rear: 4.15 mm of plate under the head, 14 mm in the upright. Front: 1.15 mm of the block's steel foot under the head, 11 mm in the upright. Holes in the uprights at least 16 mm deep.
- The motor moves 2 mm in, its nine screws become M3x12 (6 mm in the motor). Part 2's hub gets 2 mm longer and keeps its M4x20 uncut. The hole round the output is now r 22, 0.5 mm of air instead of 0.1.
- 4.1 mm or more to the chest cover.

**Stop block at 199 N·m, older shape:** average 275 to 286 of 700 MPa on the two finest grids (0.6 and 0.5 mm), so 2.4. The worst corner keeps climbing, 676, 726, 734 MPa: it's the sharp edge where the wall's end meets the foot's top at (37, ±27, z 7). It needs a real radius there before release. Held only at screws and pins, without the spots directly at them. 4.2 mm to the chest cover.
