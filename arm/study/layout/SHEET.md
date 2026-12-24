# Lymb mini: the arm's metal, 383 mm shoulders

**Do not make any of it.** Drawn and calculated, nothing built, nothing tested. This page: current state first, everything withdrawn or older at the [end](#withdrawn-and-older). Limits for J1 and J2: [LIMITS.md](LIMITS.md).

## Where it stands (2026-12-24)
- **The metal parts of both arms are drawn, exported and compared with their drawings.** 7075, screws, pins, bearings and J1's stop block are steel. One color all over, white or black.
- **Two soft aluminum pieces bend on purpose** in a hard fall, one at J2 and one at the elbow, and are swapped afterwards.
- **Normal hard stops (75 N·m at J2 and the elbow, 199 at J1): every milled part and the plate have at least 1.5 to yielding** by calculation, averaged over the worst spot.
- **The worst simulated falls aren't shown to hold** at J3's output and at J4's housing screws.

**First robot:** it stays on the hoist. One raised arm at a time, 60 degrees at most. No powered J1 above 105 until the check over all four joints exists. J2 slows down toward its ends, and a stuck motor there is noticed, before J2 is powered for the first time. After every fall: the checks [below](#checks-after-every-fall).

**Before it walks without the hoist, still open:**
- J3's output: up to 230 N·m of tilt in the worst simulated falls
- J4's housing screws: 0.74 to breaking at 212 N·m, if they are 8.8. The grade isn't known
- what a robot falling onto its own arm does, with the real chest and covers

**Before anything is made:** plate certificates, bend samples of both soft pieces, thread depths on real motors, wear from many small loads, the plates' flat files checked, and one built elbow loaded in steps up to 75 N·m with weights, no power.

## Parts, weights, costs
One arm, metal only. Weights from the exported files at 2.81 g/cm³. **Costs are my own guesses, no quotes, could be off by half.**

| part | weight | made how | rough cost at 1 / at 100 |
|---|---|---|---|
| shoulder plate, 7075, 6.35 mm | 150 g | flat, waterjet, holes and countersinks | $40 / $12 |
| 2 | 246 g | milled, block 1.9 kg | $520 / $130 |
| 3: front plate, rear plate, cup | 73 + 104 + 44 g | plates from flat stock, waterjet outline and one or two finishing set-ups; cup from a block 34 x 57 x 60 | $490 / $120 (90 + 160 + 240) |
| 4 | 116 g | milled | $250 / $60 |
| 5 | 139 g | milled | $250 / $60 |
| J4's stop ring | 12 g | turned and milled | $80 / $20, guess |
| J2's tab, 5083-O | 14 g | flat, waterjet | $5 / $1 |
| two elbow pieces, 3003-O | 3 g | flat, waterjet | $15 / $4 |
| **together** | **901 g** | | **about $1,650 / $410** |

Not in it: chest block (58 g), J2's bearing pin (22 g, steel), screws, small pins, bush, motors, hand, covers, cables.

Files: `arm/lymb_mini_shoulder.loon` (plate, J1's stop block), `lymb_mini_part2.loon` to `lymb_mini_part5.loon`, `lymb_mini_j2_tab.loon`, `lymb_mini_j2_pin.loon`, `lymb_mini_left.loon`. Parts to buy, spares and screws: [MINI-PARTS.md](../../build/MINI-PARTS.md).

## Strength
From the exported files. 7075 counted with 435 MPa yield and 510 breaking, our own cautious figures until there's a certificate. Average over the worst 5 mm³ unless it says otherwise.

| part | normal stop, 75 N·m: stress, margin to yield | hardest tab, 91 | solid step closed, 140 |
|---|---|---|---|
| 2, lower stop | 207 and 204 MPa at 1.5 and 1 mm blocks: 2.1 | 1.7 | 1.1 |
| 2, upper stop, nose moved | 173 MPa over the worst 10 mm³ at 1 mm blocks, single highest point 226: 2.5 (1.9) | 2.1 (1.6) | 1.35 to yield, 1.6 to breaking (1.03 and 1.2 by the single highest point). A second model that can yield, 0.7 mm blocks, J1's end held rigid: nothing yields at 168 N·m, 1.3 % in one point at 280. The lower stop does the same, 0.3 % at 280 |
| 3 | 1.7 | 264, 305 and 295 MPa at 1.5, 1 and 0.75 mm blocks: 1.4, settled | 319 and 311 MPa: 1.36, 1.6 to breaking |
| 4 | 274 and 270 MPa: 1.6 | 1.3 | only the surface starts to yield, 0.1 % stretch |
| 5, new lid, right arm | 197 MPa, single highest point 258: 2.2 (1.7) | | elbow's own stop: 100 N·m still below yield (262, highest 344). 212 N·m: 0.9 % stretch at the worst spot, both sides, used-up piece 0.3 % |
| 5, left arm | not run on its own | | 212 N·m: 0.9 %, used-up piece 0.5 %, both sides |
| shoulder plate, 6.35 mm, 150 g | **1.53** at the worst rear screw at 199 N·m, screws loose, 0.635 mm blocks (6.0 mm gave 1.40) | | |

**rose's falls with the new tab** (48 falls, 96 arms per row, simulated): J2 at most 120 N·m, 138 with the hardest sheet, instead of 600 to 730. Two arms went past 14.5 degrees, by 0.1 and 0.7 J. J3's tilt at most 200 with typical sheet, 230 with weak, one or two arms in 96 for a few ms: still not shown to hold. Elbow at most 184 N·m and 7.4 J with typical sheet, **212 N·m and 10.4 J with weak sheet**, solid step reached in up to 16 of 96 arms. J2's upper stop wasn't in the simulation.

**J4's housing screws are the weak spot at the elbow:** at 212 N·m they are at 0.74, at 184 at 0.86 (breaking, if they are 8.8, grade unknown). So in the worst simulated falls it isn't shown that the forearm stays on. Applies to walking without the hoist.

- **Beyond 14.5 degrees** nothing in the tab gives any more. By the more cautious sum part 2 yields first, at about 160 N·m, then part 3 at about 190. Part 4 has 0.3 % of stretch at 200 (elbow straight, one load case).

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
- **J2's tab:** "EN AW-5083, temper O, 7 mm, certificate 3.1 with measured values. Yield (0.2 %) 138 to 181 MPa, tensile strength 276 to 361 MPa." The standard only sets a lower yield limit (125), so the upper one has to be asked for.
- **Elbow pieces:** "EN AW-3003, temper O, 5 mm, certificate 3.1 with measured values. Tensile strength 95 to 135 MPa, yield (0.2 %) 35 to 73 MPa." That's the ordinary standard range ([Righton Blackburns](https://www.rightonblackburns.co.uk/datasheets/view/3003-o-sheet), [Aalco](https://www.aalco.co.uk/datasheets/Aluminium-Alloy-3003-0-Sheet_59.ashx)) plus an upper yield limit.
- The worst elbow load, 212 N·m, comes from the weak end of the 3003 sheet. A sheet near the middle is better than one at either end.

## J2's bending tab
5083-O, 7 mm sheet, strip 10 mm wide at the foot and 19 long, bends in its own plane, over its width. `arm/lymb_mini_j2_tab.loon`.

| degrees after contact | 1.2 | 2.7 | 4.8 | 5.8 | 7.3 | 8.9 | 10.4 | 12.5 | energy to 12.5 |
|---|---|---|---|---|---|---|---|---|---|
| N·m, weakest sheet | 36 | 52 | 56 | 62 | 68 | 70 | 70 | 68 | 12.9 J |
| N·m, typical | 40 | 57 | 66 | 71 | 77 | 79 | 80 | 78 | 14.6 J |
| N·m, hardest | 44 | 66 | 72 | 80 | 88 | 91 | 91 | 89 | 16.6 J |

- **Independent sums:** beam sum 81 N·m and 14.6 J. By hand, all of it plastic at 330 MPa: 85 N·m. The 3D model says 80 and 14.7. A narrower strip first came out 25 % apart: part 2's nose had a sharp tip that dug into the strip. With a 2 mm round there both meshes and the beam sum agree within 5 %, so the round is now in part 2's drawing.
- **Solid step:** closes 12.5 to 12.9 degrees after contact, at 119 N·m rising to 123 (hardest sheet 138), because the strip gets squashed in between. By 14.5 degrees 19 to 22 J are used up. Further than that isn't calculated. rose repeated the falls with this curve, see [strength](#strength).
- **Stretch:** 14 to 25 % where the nose presses, up to 60 % in one corner of the coarser mesh, so the model doesn't settle that spot. A bend on a real strip with the real radius decides, with the certificate's values.
- **Sideways:** pushed 10 % of the load sideways, the tip moves 1.3 mm and turns 3 degrees. It doesn't buckle, torque and energy stay the same.
- **Starts to bend** at about 21 N·m (yield 125 MPa, by hand). J2's motor peaks at 17, the arm's weight gives about 0.3 at the lower stop. The arm stands on the tab at -12.5.
- **Why the strip carries that much:** the nose touches at x 27.6 and slides to 29.1, the foot is at 47, so 18 to 19.4 mm are free. The tip isn't guided, it slides along the nose. The 3 mm foot radius moves the weakest section to x 44. There the hardest sheet has 55 N·m at 12.5 degrees, about 370 MPa fully plastic. That isn't yield but metal hardened by about 14 % of stretch; the curve used gives 350 there for typical sheet and 400 for the hardest. Friction of 0.2 at the nose changes 78 N·m to 75 or 83.
- **J2's limits are in [LIMITS.md](LIMITS.md), with a sketch of which way it counts.** Fast movement ends 3 degrees before the lower tab contact (-15.5) and at -187 on top; the last 3 degrees are slow, 10 deg/s and 5 N·m at most.
- **Motor stuck at its full 17 N·m:** harmless if the arm already lies on the tab, 104 MPa in the strip at a steady push, about 0.06 degrees stay if it comes suddenly. With a run-up over the whole slow zone it arrives with 0.9 J, peaks at 55 N·m and the tab stays bent by 1.3 degrees. At 5 N·m and 10 deg/s nothing stays. **Accepted, and the program has to notice it:** position doesn't follow and torque over 5 N·m for longer than 0.2 s, then it cuts that motor's torque.
- **Upper contact is at -190.5**. No contact at -190.4, contact at -190.6 in the exported files; the metal of parts 2 and 3 is free up to -203. **Up there the shoulder cover meets the chest 1 to 2 degrees after the tab** (-191.5 with J1 at 60 to 100, -192.5 at 0), so the tab can't use its 12.5 degrees before the covers press on each other. **What gives first up there, by looking, not calculated:** both covers are printed. Behind the arm's shoulder cover there are about 4 mm of air at that spot, then J3's motor. So the arm's cover bends in until it lies on the motor, and after that the chest cover has to give, which has nothing behind it in rose's model as far as I know. Expect cracks in both, the arm's first. After such a hit look at J3's motor too. That's also why 3 degrees past vertical doesn't fit.
- **A run into it bends it.** Anything above about 1 rad/s leaves a bend. The tab takes about 11 rad/s, J2's top speed is 43 (410 rpm), which would be 145 to 217 J: nothing here survives that, only the program prevents it.
- **Power loss with a raised arm:** the arm falls onto the tab. Degrees that stay bent, empty hand / 0.35 kg, calculated:

| raised to | motor doesn't brake at all | brakes above 4 rad/s | brakes above 2 rad/s |
|---|---|---|---|
| 30 | 0.5 / 0.6 | 0.5 / 0.6 | 0.2 / 0.3 |
| 60 | 2.0 / 2.7 | 1.0 / 1.6 | 0.2 / 0.3 |
| 90 | 3.9 / 5.1 | 1.0 / 1.6 | 0.2 / 0.3 |

- How much an RS02 without power really brakes isn't measured. That's the reason for the [brake check](../../build/BRAKE-TEST.md) on the bench list. First robot: one raised arm at a time, 60 degrees at most.
- **So the tab is a wear part.** After every fall, every run into the stop and every emergency stop or power loss with a raised arm: compare it with its original shape before the motors come on. Always with a new one, never with how it looked last time, or small bends add up unseen. **Simple gauge: a new spare tab.** Take the old one off (two screws), lay both on the same two pins and try a **0.3 mm feeler gauge** between the tips. It fits in: more than 1 degree, swap it. Any crack or dent: swap it too. Two spares per arm are on the parts list.
- With J2 at 0 the solid step is just closed. That's about where a folded arm touches the chest (0 to 0.5), a straight one 1.5 to 2 degrees later.

**J2's stop catches before arm and chest meet, if the arm doesn't bend.** Metal touches at -12.5. With the elbow straight the cover first touches the chest at +1.5 to +2 (J1 between -10 and 10, at the elbow), later at every other J1. With the elbow at 80 and J3 at plus or minus 90 it's 0 to 0.5.

## Elbow piece and J4's stop ring
**What it protects: hits of up to about 5.5 J at the elbow's stop, with the softest sheet. A harder one may ruin the arm.** It does nothing when the robot falls onto its own arm and bends J3 between chest and floor.

Plain 5 mm sheet, 3003-O, as bought. At each end a plain solid arc, 26 mm long, r 22.7 to 27, that gets squashed. It lies in a channel: the ring below, a 7075 step of the ring inside (r 19.2 to 22.4), the rim outside, part 5's wing above. The step is 7 degrees shorter and takes over after that.

| degrees | 1.8 | 2.8 | 3.8 | 4.9 | 5.9 | 6.9 | 8 |
|---|---|---|---|---|---|---|---|
| N·m, typical sheet | 38 | 48 | 54 | 59 | 63 | 67 | 70 |
| N·m, softest / hardest sheet | 26 / 46 | 38 / 59 | 44 / 66 | 48 / 72 | 52 / 77 | 55 / 81 | 58 / 85 |
| J, softest / typical / hardest | 0.5 / 0.7 / 0.8 | 1.1 / 1.5 / 1.8 | 1.9 / 2.4 / 2.9 | 2.7 / 3.4 / 4.1 | 3.6 / 4.5 / 5.5 | 4.5 / 5.7 / 6.9 | 5.5 / 6.9 / 8.3 |

- Deformation 14 to 15 % along the arc at 8 degrees, mostly squashing. The sheet is guaranteed 23 to 25 % of stretch at 1.2 to 6.3 mm, depending on the source ([Atlas Steels](https://atlassteels.com.au/wp-content/uploads/2021/08/Aluminium-Alloy-3003-Data-Sheet-24-06-21.pdf), [BlueScope](https://www.bluescopedistribution.com.au/?p=7769)), two thirds of that is 15 to 17, so there's hardly any room beyond 8 degrees. At the clamped end the model shows 43 % in one corner, where it holds the metal rigidly. That corner needs a radius and a look on the test pieces.
- Goal: at least 5 J at 8 degrees. **Softest 5.5, typical 6.9, hardest 8.3.** Softest means yield 35 and tensile strength 95 MPa, the least the standard allows; hardest 73 and 135, the most it allows. So the whole range that's sold as 3003-O works, nothing special to order. No stainless needed.
- The hardest sheet pushes with 85 N·m. J4's housing screws break at about 157 (if 8.8), part 4 has 1.4 to yielding there.
- rose's falls used nearly the same curve for the weak sheet (58 N·m, 5.7 J), so they weren't run again.
- Flat model of the arc. Bulging in height isn't in it: 0.35 mm of room is planned above. Sheet that comes 0.2 too thick still fits; measure it, 5.2 mm at most. The step inside: see "J4's stop ring, from the export".
- Its two ends together with the middle take 163 degrees, all there is.

**Release of the elbow piece:** three real pieces bent to 8 degrees without a crack at the clamped end. The model shows 43 % there against a guaranteed 25, so the pieces decide, not the model. Sheet with certificate. Write down the torque if it can be measured simply.

**J4's stop ring, from the export:**

| load | what presses | worst spot | worst 20 mm³ |
|---|---|---|---|
| 100 N·m | elbow piece on the solid block, more than the hardest sheet's 85 | 1.6 % stretch | 0 |
| 117 N·m on the step, 175 in all | the inner step | 8.8 %, 3 mm³ over 5 % | 0.7 % |
| 157 N·m on the step, about 212 in all with the softest sheet | the inner step | crushed at the edge, 22 mm³ over 5 %, gives 1.8 degrees | 8.7 % |
| 212 N·m over step and piece together | used-up piece | 5.8 % | 0.6 % |

So at the elbow piece's own force the ring is fine. In the worst simulated fall the step's edge gets crushed. The model holds the pushing side in line like the real motor does, and it can't show a crack, so nobody should read this as "it holds". The metal there is squeezed against the ring's body, the ring's foot stays at about 4 %. **After a hit that reached the step: swap the ring as well.**

**No catch round the motor for the first robot, which stays on the hoist.** With the piece intact the stop sees about 70 N·m, and the housing screws have 2.3 there (8.8, breaking). With a used-up piece, 141 N·m, it's 1.1. The screw grade isn't known, and all of it is read from RobStride's public 3D file, not from a motor. **No fingers were calculated:** the runs with two fingers on part 4 and with two half shells never settled, so there's no number and nobody should assume one. The cup and the stainless 304 piece are both dropped.

## Checks after every fall
Before the motors come on again, not only after hard falls:
- **J2's tab** against a new one, 0.3 mm feeler gauge, see [the tab](#j2s-bending-tab). Any crack or dent: swap it.
- **Used-up check, required after EVERY fall before the motors come on again, not only after hard ones:** power off, push the forearm gently to each end. New, it stops at 6 and 113 degrees. If it goes more than 1.5 degrees further at either end, swap the piece. That's 0.8 mm at the elbow's seam. At 1.5 degrees it has used about 0.7 J. A used-up piece leaves the motor's housing screws below 1 in the worst fall, so nobody should guess whether a fall was hard. **More than about 6 degrees further: the step was hit, swap the ring as well.**
- **J1, J2, J3, J4 and J7** by hand for play. At J2 also look at the paint line on the bearing pin, with the cover off: if it moved, the pin comes out and goes back in with new thread locker.
- After a hit at the upper end: both covers and J3's motor.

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

**J2's bearing pin,** `arm/lymb_mini_j2_pin.loon`: 42CrMo4 with 700 MPa yield, turned, 22 g, same part on both arms. Journal 20 h8 in the bush, M16x1 into part 3's rear plate, 8.5 hole through it for J2's cable. Calculated as if J2's whole tab force, T / 27.6 mm, went onto this pin, which is a bit more than it really gets:

| J2's stop | push on the pin | pin, worst 5 mm³, tension added: margin to yield | thread in the 7075 plate, shear: to yield / to breaking | bush |
|---|---|---|---|---|
| 75 N·m | 2.7 kN | 216 MPa: 3.2 | 128 MPa: 2.0 / 2.4 | 19 MPa |
| 91 N·m | 3.3 kN | 244 MPa: 2.9 | 137 MPa: 1.8 / 2.2 | 24 MPa |
| 140 N·m | 5.1 kN | 330 MPa: 2.1 | 166 MPa: 1.5 / 1.8 | 36 MPa |

- **Pin:** block model of the export at 0.4 and 0.25 mm (241 and 247 MPa at 140), held only at the thread, as if the shoulder didn't help, plus 83 MPa from tightening. The sharpest corner shows 558 MPa at 140 without its radius and still rises with finer blocks, that's why the 0.6 radius in the relief matters.
- **Thread:** by hand, 3.2 mm of full thread, tension and tilt added up as if the shoulder took none of the tilt. With slippery threads (friction 0.10) tightening pulls harder: 1.5 / 1.8 at 75 and 1.2 / 1.5 at 140. Shear limits for 7075 are 0.58 and 0.6 of 435 and 510.
- **Shoulder:** at 140 N·m it needs 5.9 kN to stay closed. 25 N·m gives 6.7 to 12.8, depending on friction.
- **Loosening:** about 22 N·m to undo it dry, the bush's friction brings at most 8. Plus thread locker and a paint line. The cover wouldn't hold a loose pin in.
- **J1's stop** (199 N·m) pushes about 3.3 kN on it, by hand, so 140 at J2 covers that.
- **Room, both arms, from the exports:** 1.5 mm to part 2's cheek at every J2 angle, that's the bush. 15.6 to the tab, 3.7 to J2's motor, about 11 to the cover.
- **Bush:** 20/23 in a 23 H7 bore, the makers ask for an h8 ([SKF composite](https://uk.rs-online.com/web/p/plain-bearings/2372254)) or h9 shaft ([igus G](https://uk.rs-online.com/web/p/plain-bearings/2724734)). The shortest I found is 10 mm, so it's cut to 7.

**Shoulder plate:** M4x20 for all eight, heads flush, 1.85 mm deep. Holes in the uprights at least 16 mm deep. Its nine motor screws are M3x12. Countersinks are never in the drawing, they're in writing in each file.

## Assembly
**Assembly order, right arm.** Checked with the drawing's numbers, not with a model or a tool.
1. Part 2 onto J1: six M4 from between its cheeks, nothing else there yet.
2. J3 into the cup from behind, six M3 from the front.
3. J2's motor onto part 3's front plate, seven M3 from outside.
4. Front plate onto the cup: four M3 and two pins from the front.
5. That goes into part 2 from the open side, pushed 2 mm toward the back so part 2's raised centre clears the front plate. This only works while the rear plate is off.
6. Rear plate slides in between J2's motor and part 2's cheek, four M3 and two pins from the back.
7. Six M4 through part 2's front cheek into J2's output. Bearing pin from the back, through the bush into the rear plate: 10 mm hex key, medium thread locker, 25 N·m (provisional), paint line across pin and plate. Only then tighten J2's six screws. J2's tab onto its two pins, two M4x10 countersunk (12.9), LONGER ONES PRESS INTO J3'S MOTOR. Then J2's cable.
8. Part 4 onto J3's output: six M3 (12.9) along the arm. The way is free until J4 is on.
9. J4 onto part 4: four M3 from the back. The stop's ring onto J4: six M3 from the front. Then the elbow piece, two arcs, each behind its bump on the ring.
10. J7 onto part 5 on the bench: four M3 from behind. Then part 5 onto J4's output, six M3 from the front. To swap the elbow piece, those six come off again.
11. Hand onto J7, plugs, covers.

## For the shop

**What drives the price of the milled parts, and what could be looser:**
- **Part 2:** 1.9 kg block for 246 g, about 87 % is cut away, and it needs set-ups from three sides. The bush bore 23 H7 and the pin holes have to stay. Squareness between J2's and J1's face is now 0.1.
- **Part 3, cup:** screws from three sides in a small part, so two or three set-ups. The outside has no fit and could be 0.2. Its length between the plates has to stay tight, or the plates bend when screwed down.
- **Part 3, plates:** the edge steps for the cover and the threads. Both big bores are only air around something and could be +0.2.
- **Part 4:** 0.76 kg block for 116 g, two set-ups and a long reach along the strap. Squareness is now 0.1, flatness 0.03 under both motors stays.
- **Part 5:** 0.97 kg block for 139 g, two set-ups. Same: squareness is now 0.1, flatness stays.
- **J4's stop ring:** small, but the channel 0/+0.05 has to stay, the elbow pieces are guided by it.
- The outside faces under the covers don't touch anything anywhere: 0.2 and an ordinary milled surface are enough.

The other loosenings above are proposals and not in the drawings.

**Why 0.1 squareness is enough (by hand):**
- **Part 2:** J1's motor and J2's motor each sit flat on their own face, so neither bearing feels it. The arm tilts by about 0.15 degrees. **J2's face to the bush bore stays at 0.05,** because that pair carries the pin on the far side: with 0.05 the pin tilts 0.01 mm over the bush's 7 mm. J2's screws are tightened only when the pin sits in the bush. Tab, nose and bush are all cut in one direction, so the tab's gap doesn't change.
- **Part 4:** J4 hangs on this one face, no second bearing that could be forced. The forearm tilts by about 0.15 degrees, 0.3 mm at the wrist, of 2 mm to the cover. The elbow's stop sits on J4 itself and moves along.
- **Part 5:** J7 hangs on this one face too, 0.2 to 0.3 mm at the wrist. The lid over the elbow pieces is cut together with the foot, so its gap doesn't change.

**Which way each bending or loaded part bends, checked against the assembled drawing:**

| part | bends | over which dimension |
|---|---|---|
| J2's tab | in the sheet's plane, about J2's axis | the strip's width, 10 mm |
| elbow pieces | along the arc in the plate's plane, about J4's axis | squashed over its 4.3 mm radial width, 5 thick |
| part 2 | rear cheek in its own plane, floor out of its plane | cheek 7 mm thick, neck 40 wide |
| part 3 | side plates in their own plane, tab's force in the rear plate's plane | plates 6 mm thick |
| part 4 | bend opens and closes, strap out of its plane | 9 mm |
| part 5 | wing in the piece's plane, beam along the arm | as drawn, whole export in the model |
| shoulder plate | out of its plane | 6.35 mm |

**Hole check:** every hole in every export is now shot through in nine places and compared with a list from the drawing (which holes, where, how wide, open or blind). It finds the shoulder plate's old mistake. Not covered: threads, countersinks, fits.

**Left arm:** `arm/lymb_mini_left.loon`. Every part is a mirror image of the right one, except part 5's four holes for J7's motor and the ring's two pin holes, because those motors aren't symmetric. The exports were compared with the right ones: identical everywhere else. All holes were checked against the real motor patterns, turned the mirrored way: all there, all open. Tab and elbow pieces are the same on both arms. **Right and left part 5 almost look alike: mark them.**

**J1's stop block at 199 N·m:** average 275 to 286 of 700 MPa on the two finest grids, so 2.4. The worst corner keeps climbing with finer blocks (734 MPa at (37, ±27, z 7)); a 2.5 mm radius is drawn there since, and has to be run again before release. 4.2 mm to the chest cover.

## Cable from the chest to the hand
**Layout only, DO NOT MAKE.** `arm/study/layout/cables.loon`, right arm; the left is the mirror image. Calculated, no real wire tried yet. The drawn wires were exported and checked against the parts: they touch metal only in the two cuts below, which are **not in the parts yet**.

| cut it needs | why | strength, compared with no cut |
|---|---|---|
| part 2: slot 3 x 13 through the 7 mm floor, beside the hub (radius 20 to 23), on the side away from the hanging arm, edges rounded | the cable lies coiled under a closed floor, and the stop block and J1's 265 degrees use up the whole outer edge | 75 and 140 N·m, both directions, 1.5 mm blocks: highest stress the same, next to it at most 1 % more. No fatigue |
| part 3's cup: notch 10 wide, 2 deep in the front edge, edges rounded | without it a power wire is 0.8 mm too thick to pass under the lower cover | 91 N·m at the tab and 140 at the step, 1.5 mm blocks: no change. No fatigue |

**Wires**
| from, to | wire | thick | carries |
|---|---|---:|---|
| chest to J4 | 2x 16 AWG silicone, [Cooner AS999-16](https://www.coonerwire.com/silicone-hookup-wire-as999/), 600 V, 150 C | 2.18 mm | J2, J3, J4, J7, hand |
| chest to J4, CAN | 2x 26 AWG silicone, AS999-26 | 0.99 mm | signals |
| J4 to J7 and hand | 4x 22 AWG ETFE, [M22759/32-22](https://nepp.nasa.gov/npsl/wire/22759/22759_32.htm), 600 V, 150 C | 1.09 mm | J7 and hand, CAN |

- J1's motor sits on the chest and is fed there, its current doesn't go through the arm.
- The arm port cuts at about 17.9 A after 0.24 s and at about 30 A at once; the planned rule is 14.3 A on average over 2 s. Design figures from nerv, nothing measured.
- **Warming with no cooling counted:** 16 AWG gains 60 degrees in about 6 minutes at 9.4 A, 2.5 minutes at 14.3 A, 1.8 minutes at 17.1 A. 22 AWG in 84 s at 5.2 A and in 26 s at 9.4 A. So the program has to keep 9.4 A to a few seconds. The coils lie in closed covers, their lasting temperature isn't calculated.
- The hand draws 0.12 to 0.17 A holding, 3.5 to 5 A for about 1 s when stalled (skul, calculated).

**Joint by joint**
| joint | travel | how | wire in it | spare | tightest bend, middle of the wire | twist |
|---|---|---|---:|---:|---:|---:|
| J1 | -80 to 185 | flat coil between shoulder plate and part 2, wires stacked, 2.9 to 3.7 turns | 585 mm | 17 % | 20.7 mm | none |
| J2 | -12.5 to -190.5, 203 counted | flat coil round the pin's end in the back cap, 2.1 to 2.6 turns | 310 mm | 26 % | 15.1 mm | none |
| J3 | **-130 to 130, proposed** | loose loop from the cup to J4's plug | 84 mm | | 6 mm | 130 degrees |
| J4 | -2 to 121 | see "Wire from J4 to J7" | 69 mm | | 9.7 mm | |
| J7 | -180 to 180 | wound round the 35 mm spacer, 3 to 4 turns, 24 long | 400 mm | not much, more turns possible | 15.7 mm | none |

- "Spare" is the room between the coil lying tight and lying loose. 17 % at J1 means the length may be off by about 40 mm either way.
- **Neither wire's page gives a bend radius, a flex life or a twist limit.** So nothing here is shown to last. J3 is the hardest place: smallest bend and all the twist. In the simulation it reaches 135 degrees, at 150 they hit part 4's strap.
- Fixed bends are tighter: about 3.5 mm for one power wire at the neck's waist, 3.2 at the pin's outer end, 4 to 5 at the front plate. They are bent once by hand.

**The way, and how close it gets.** Free means beyond the wire's own thickness.
| place | free to metal | cover wall left |
|---|---:|---|
| under the neck cover, over part 2's floor and round the rear cheek | 0.3 mm | 2 mm, **no room to spare** at the waist (y -39, z -44) |
| through the bearing pin (8.5 hole) | 1.9 mm to the pin and part 2 at its outer end | 2 mm |
| between J2's motor and part 3's rear plate, 3.5 mm gap | 0.6 mm | 2 mm |
| past the front plate, between its edge and J3's motor (x 41 to 45, z -11 to -16) | **0 to 0.5 mm** | **1.2 mm** on the hidden lip under the neck, not 2. The visible skin stays 2 |
| beside J3's motor to the cup | 0.5 mm or more | 2 mm |

- Where it is 0 the wires touch metal, so they need a sleeve and a clamp there, or a bit more room. The mock-up has to show it.
- The neck's wires don't move with J2. Everything that does was turned from -10.5 to -192.5, so 2 degrees past both stops: metal stays at least 8 mm away, the bending tab 19, the upper cover 3.6. That includes a tab bent by its 1.3 degrees.
- In the arm the wires cross to the front before they reach the tab, which is at the back. J3's loop ends at x 138, the first elbow piece begins at x 148.

**Order**
1. All wires come as bare ends. No plug fits through the pin or the slot.
2. Coil in the shoulder plate, four ends through part 2's slot, part 2 onto J1.
3. Round the cheek, coil in the back cap, through the pin, between the motors to the front. Then the caps.
4. Crimps last: J2's and J3's branch beside J3's motor (x 45 to 90, in front), J4's plug at the end of the loop, the chest's XT30(2+2)-F on the other end.

- **Each motor has only one plug that can be reached,** the second points into a cover or the tab. So the main wires run past and every motor gets a short branch. Proposed, not decided.
- **Swapping a motor:** open the cover, pull its plug, no wire cut. J1's also needs part 2 off, J3's the front plate.
- **Clamps:** at the shoulder plate's slot, on part 2 beside its slot, on the cheek before the J2 coil, on part 3 beside J3's motor on both sides of the crimps, 65 mm in front of J4's axis. Crimps insulated and outside every moving stretch.
- The 120 ohm resistor goes near J7, not into the hand. Check first that no motor has one inside.

**Still open**
- Coordinator: both cuts, the branches, a bonding wire (not included). J3's limits aren't in LIMITS.md yet.
- Whether the motors' plug takes 16 AWG or two wires in one contact: no maker's drawing found, measure a real one. One shop's page [recommends 18 and 24 AWG](https://www.tradeinn.com/techinn/en/amass-am-xt30-2-2--f-adapter/143359317/p).
- Room above the board for the chest's plug: rose.
- **Before release: bend test on a printed mock-up,** real wires, all joints over their full travel, number of cycles written down, resistance before and after.

## Wire from J4 to J7
**Wire from J4 to J7: a way that fits (layout, one wire simulated).** J4's second plug can't be used: turned to the middle of the travel it still comes out through the forearm's skin at both ends. Instead J7's wires leave from the same plug that feeds J4, two wires per contact: one plug at J4, one at J7, no splice. They run over the top and round behind the motor (r 25.5), come forward beside it at -48 degrees, parallel to J4's axis, and swing from there into the forearm. No opening in the visible skin.
- Free length 69 mm, clamped 65 mm in front of J4's axis. Bend radius at least 9.7 mm from -2 to 121 degrees. At least 3 mm from the wire's middle to the outside of the cover, more than 5 to part 5.
- Wires up to 1.3 mm thick fit as is. With 1.7 mm the hidden lip in the seam has to lose 0.5 mm.
- **Current and wire:** J7 plus a gripper motor of the same kind draw about 0.2 A at 48 V holding still, 1 A in slow work and 9.4 A if both give their full 6 N·m at 10 rad/s, seconds at most. Calculated from the motor sheet (0.94 N·m per A, 2.72 ohm), not measured. 22 AWG with thin ETFE insulation, M22759/32-22, is 1.09 mm thick and has 53 mohm per metre ([NASA parts list](https://nepp.nasa.gov/npsl/wire/22759/22759_32.htm)). It's stiffer than silicone wire (1.7 mm in 22 AWG), and nothing is known about its life in this bend.
- **Before release: bend test on a printed mock-up.** Real wires, all of them as one bundle, real plugs, full travel from -2 to 121 degrees, number of cycles written down, resistance checked before and after.

---

## Withdrawn and older
**Nothing below here is current. No number from here goes into a drawing, an order or a program.** It's kept to show why the arm looks the way it does.

**Withdrawn numbers:**
- **J2's normal travel ending at -3 or -172.5,** with 9.5 degrees of room before the tab: -3 lies behind the tab.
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

**WITHDRAWN, bent over the wrong dimension, see "J2's bending tab" further up. J2's bending tab, 5083-O:** 50 / 55 / 63 N·m for soft, normal and hard sheet at the energy of a level fall (6.8 J), after 9.8 / 8.7 / 8.1 degrees. Largest stretch 17 to 21 %. The sheet can be folded round 1 × its thickness at 6 mm ([Bluescope](https://bluescopedistribution.com.au/?p=7638)), which is about 33 %. So J2's stop stays at -12.5. It's 2 mm thicker and 3 mm longer than the steel tab, and its place isn't laid out. Slice model of a cantilever, not measured.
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

**J2's tab has a place.** On the arm's middle line, in the plane of part 2's rear cheek, y -29.5 to -34.5. Its foot is a bar across part 3's rear plate at x 44 to 57, on 1.5 mm shims, countersunk screws, at least 2 mm under the cover. The noses touch it at r 28 instead of 33, at -12.5 and -182. Checked over the whole travel with 10 degrees of overrun at both ends: nothing else touches. Two posts beside it at r 31 to 36 are the solid step. **The rest of this paragraph is WITHDRAWN, see "second version" above.** Final size: 15.5 mm wide at the root, 3.4 at the tip, 16 long, 6 mm wide head: 48 / 53 / 60 N·m at 6.8 J after 10.2 / 9.0 / 8.2 degrees for soft / normal / hard sheet, stretch 16 to 13 %. Checked with 13 degrees of overrun, so soft sheet keeps about 3 in reserve. **Drawn** in `arm/lymb_mini_j2_tab.loon`, four M3 countersunk and two 3 mm pins: about 1.8 kN per side at 60 N·m, 117 MPa under the pin. Its foot has 3 mm radii, which aren't in the bending sum: they make it a little stiffer. The export was measured against the drawing and matches. Before release: the bend on a real strip with the real radius, and the certificate's values.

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
| J7 spacer | 7075, turned and slotted | turned bar or a cut length of extruded profile | 0 | joint opens at 65 N·m, load 36 (1.8) | 35 → 35 g | yes |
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
- M4x20 for all eight, heads flush, 1.85 mm deep. Rear: 4.15 mm of plate under the head, 14 mm in the upright. Front: 1.15 mm of the block's steel foot under the head, 11 mm in the upright. Holes in the uprights at least 16 mm deep.
- The motor moves 2 mm in, its nine screws become M3x12 (6 mm in the motor). Part 2's hub gets 2 mm longer and keeps its M4x20 uncut. The hole round the output is now r 22, 0.5 mm of air instead of 0.1.
- 4.1 mm or more to the chest cover.

**Stop block at 199 N·m:** average 275 to 286 of 700 MPa on the two finest grids (0.6 and 0.5 mm), so 2.4. The worst corner keeps climbing, 676, 726, 734 MPa: it's the sharp edge where the wall's end meets the foot's top at (37, ±27, z 7). It needs a real radius there before release. Held only at screws and pins, without the spots directly at them. 4.2 mm to the chest cover.
