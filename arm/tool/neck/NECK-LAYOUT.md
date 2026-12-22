# Neck look: four options for Cam (STUDY)

**Today's neck can't be built: the tilt motor is wider than the collar.** Three layouts work with the parts modelled so far. Nothing here is for fabrication. First brackets are drawn for options 1 and 2 only. This is the pro neck only.

![Front view on top, side view below](neck_options.png)

| | 0 today | 1 open gap | 2 bellows | 3 wide collar |
|---|---|---|---|---|
| Tilt motor | RS00 in the collar | RS00 crosswise in the head | same as 1 | RS00 in the collar |
| Turn motor | RS00 in the head | EL05 in the collar | same as 1 | RS00 in the head |
| Collar | 76 mm across, 61 tall | today's shape, 29 mm shorter | 34 mm shorter, cover above | **84 mm across, 92 at the top**, 20 mm shorter |
| Torso neck | as today | as today | as today | **grows from 78 to 86 mm across at the rim**, for the motor to pass (rose) |
| Clashes between the parts modelled so far, tilt -20 to 45°, yaw ±57° | **in every pose** | none in 56 poses | none in 56 poses | none in 56 poses |
| Gap under the head, upright | 11 mm | 40 mm | covered | about 31 mm |
| **Closes on a finger when the head tilts down?** | not checked | **yes**, front closes to about 5.5 mm at 45° | no opening, but the front folds squeeze from about 43 mm to a few mm | **yes**, front closes to about 6 mm |
| Tilt torque to hold 45° down, 2.6 kg head, no spring | - | 0.7 N·m | 0.7 plus the bellows' own stiffness | 1.9 N·m |
| Same, body also leaning 45° forward | - | 1.5 N·m | 1.5 plus bellows | 3.1 N·m |
| RS00 can hold | 3.6 N·m | 3.6 | 3.6 | 3.6 |
| Air intake for head cooling (skul wants about 2,000 mm²) | - | best: slots plus about 2,100 mm² in the neck hole | **1,540 to 1,800 mm² through slots**, costs 1 to 2 dBA | slots plus about 1,100 mm² |
| **skul says** | - | **yes**, with the collar lowered as drawn here | **yes to the space, not yet to the bellows** | **yes in principle**, as the fallback. Not swept by skul; rose has to agree to the opening |

**My pick: option 2.** It has no open pinch gap and needs the least torque. The bellows is only a shape so far. It has to sit on a ring that turns with the head, because the collar is fixed, and at 45° down it goes from about 21 mm at the front to 79 mm at the back (skul). To keep the air intake it must stay inside r 42 and bulge no more than about 3 mm. Material, stiffness, life and replacement aren't worked out.

## Brackets and bearings (options 1 and 2)
![Three views without the skull: front, back right, 45 degrees down](neck_parts.png)

Grey is fixed, blue turns with the head, orange tilts with it. Gold is bearings and springs, yellow is plugs and wires, red is space kept for a brake.

**No clashes in 56 poses for either option,** with the closed battery pack. The loose battery cells weren't swept with these brackets. The shapes only prove there is room: no fits, fillets, tapped holes, hard stops or tether.

- **Turn:** the EL05's output bolts to the head plate and its body turns. Two 6710 bearings (50 x 62 x 6), 12 mm apart, carry the head around it.
- **Tilt:** two legs hold the RS00, front and back. The head hangs on the output on one side and a small bearing on the other.
- **Springs:** both sit on the left (+y), one inside the other, not one on each side as I said before.
- **Feet:** two, on the skull's bottom plate at y 31 to 47, 28 mm wide. skul has to agree.
- **Wires:** a 6 mm bundle comes up the left back, next to the turn motor, and turns with it.

**Tight or not known:**
- **The EL05's plug has only 10 mm.** The collar is 34 mm from the centre and the motor 23. The plug and its bent wires have to stay inside 33. I found no maker's drawing, so measure a real plug first. If it doesn't fit, solder a short lead or widen the collar.
- **The bearings are near their limit in a hard knock:** about 2.1 kN with the strongest pins, 3.2 kN if the head jams at 10 g. Resellers list about 2.7 kN.
- Leg bending is at most about 200 MPa in the jammed case (6061 yields at 276).

## Fingers
The chin is about 61 mm from the tilt axis in options 1 and 2.
- **Proposed motor limit: 2 N·m, which gives about 39 N there** with the spring fitted and a 2.6 kg head. At 4 N·m it's about 73 N, at the motor's full 14 N·m about 243 N.
- **Published limit: 160 to 170 N on a clamped forefinger joint,** the level where adult volunteers start to feel pain. Source: Fraunhofer IFF for DGUV, [report FP-0430](https://www.dguv.de/projektdatenbank/0430/ab_18.12.2019_fp430_englisch.pdf), tables 21 and 22. Our 39 N is about a quarter of that.
- **Pressure matters too: 140 to 150 N/cm² (table 22).** At 39 N the edge has to press on at least 0.3 cm², so the chin and collar edges need rounding, not a sharp rim.
- **Children aren't covered.** One hand-surgery paper seems to put their limit near 50 N, but I only saw a search excerpt. 39 N would still be under it.
- After STOP the head's own weight presses with about 5 N with the spring, 12 N without, and 8 N with one spring broken.
- These are steady forces. A moving head adds to them.

**How the 2 N·m would be held if the brain asks for more** (proposal, nerv hasn't agreed yet):
1. nerv cuts every torque command to 2 N·m before it reaches the motor.
2. The RS00 has its own limit, `limit_torque` (0x700B, 0 to 14 N·m). nerv writes 2 and reads it back before every enable, because it's lost at power-off. No match, no enable.
3. If the motor's reported torque stays above the limit, nerv cuts its power.

**This is firmware, not a certified safety function.** A fault inside the motor can still give more until the power is cut.

## Turn motor (EL05, options 1 and 2)
It holds 1.1 N·m forever, 1.8 for 175 s and 3 for 13 s when stalled (RobStride manual).

| 2.6 kg head at 45° down | torque needed |
|---|---|
| body upright | almost none |
| body leaning 45° sideways | about 0.5 N·m |
| robot lying on its side | about 0.7 N·m |

- **Head weight and knocks must not go through the motor.** Its output threads are 3 mm deep and RobStride gives no bearing rating.
- **Plan:** a separate pair of thin bearings in a housing on the chuk plate carries a tube around the motor. The motor only turns the tube. A 6710 bearing (50 x 62 x 6) is listed by resellers at about 2.7 kN. I found no maker's datasheet.
- **Drawn for room only,** see above. They fit inside today's collar, with the wires beside them.

## Balance spring (options 1 and 2)
With the motors off, two torsion springs beside the tilt motor carry most of the head's weight. The head balances by itself at 18° down (centre of mass 58 mm above and 19 mm behind the tilt axis, skul's estimate), so the springs are at rest there.

Leftover torque in N·m, body upright. Minus tips the head back:

| tilt | -20° | 0° | 18° | 30° | 45° |
|---|---|---|---|---|---|
| lightest head, 1.61 kg, no spring | -0.60 | -0.30 | 0 | 0.20 | 0.44 |
| **1.61 kg, with springs** | 0.00 | -0.02 | 0 | 0.01 | 0.02 |
| expected head, 2.15 kg, with springs | -0.20 | -0.12 | 0 | 0.08 | 0.16 |
| heaviest head, 2.6 kg, no spring | -0.96 | -0.48 | 0 | 0.32 | 0.70 |
| **2.6 kg, with springs** | -0.37 | -0.20 | 0 | 0.13 | 0.28 |
| 2.6 kg, one spring broken | -0.66 | -0.34 | 0 | 0.23 | 0.49 |

- **The springs never lift the lightest head, if the centre of mass is right.** 5 mm of error adds or removes about 0.1 N·m, enough to creep back towards the middle. So weigh the real head first, choose the spring for it, and make its rest angle adjustable. That also shrinks the leftover.
- **Whether the head stays put depends on the RS00's friction with power off, which RobStride doesn't publish: bench item.** It has to beat the leftover torque.
- **A leaning body isn't balanced.** At 45° forward up to 1.1 N·m is left, so the head will sink.
- **Two springs side by side, legs clamped both ways, no preload against each other.** If one breaks, the other still pushes towards the middle and never past it.
- **Size:** 1.8 mm wire, about 570 MPa. One is 32 mm across with about 2.2 coils, the other 44 mm with about 1.6. Together they take 6 mm of width.

**Holding the head when the body leans: a power-off brake, not a damper.** After STOP a leaning body leaves up to 1.1 N·m.
- A damper only slows the fall. One strong enough to slow it to 20° a second would use up the motor's 2 N·m in normal movement.
- A brake that lets go when powered and slips at about 1.3 to 1.5 N·m keeps the head where it stopped, and a person can still push it.
- **Space is reserved and swept:** 23 x 24 x 24 mm up and forward of the motor, with a jaw on a 36 mm rim. That needs about 40 N of friction at the rim.
- **No bought brake fits that space.** The nearest, maxon's AB 42 S (1.4 N·m, 0.14 kg), is a holding brake not meant to slip. So it would be our own small spring caliper with a release magnet, and that isn't designed.

- Option 3 would need springs about three times as strong.

## What breaks first
**Six small aluminium pins at the bottom of the post,** pointing inwards through a round cup (1.6 mm, 1100-H14). A knock from any side shears them. My earlier flat joint would only have let go in twist; rose spotted that.

| | |
|---|---|
| Break at | about 10 N·m: **9 lowest, 14 highest** |
| In sideways knocks | 3.0 to 4.6 g with a 2.6 kg head |
| Robot on its side, motor pushing 2 N·m | 5.0 N·m, **OK** |
| 2 g of shaking | 5.9 N·m, **OK** |
| 5 g of shaking with the real head | 14.9 N·m, **breaks them**. So the 5 g contact test needs a light dummy head |
| Straight pull | about 780 N lowest |

- The spread is 15 % for the direction of the knock and an assumed ±14 % for the metal. **Break about ten real pins before trusting it.**
- **Aluminium pins get tired,** so they need replacing on a schedule. How often isn't worked out.
- **The tether has to stretch.** Stopping a 2.6 kg head moving at 2 m/s after 30 mm of slack takes about 650 N if it gives 20 mm. A 100 mm steel rope would see about 2,600 N. So: a nylon loop, 2 kN or more, anchored below the pins and to the head's frame. Not drawn.
- **It doesn't cover the robot falling over** onto its head.
- **48 V goes off first:** both SEAT lines run through a small contact at that joint, and nerv cuts the power within 5 ms. Wires need **at least 60 mm of slack**, more than the tether's 30 mm plus its stretch. The path to the post is about 45 to 55 mm, so the extra has to be stored in the head. Contact and slack aren't drawn.
- **Lifting the robot by its head must be forbidden.** rose now has the full body at up to 57 kg: 560 N hangs on the pins, and a jerk of 1.4 times breaks them.

## What was checked
- 56 poses each, 1 mm grid: real motor bodies, `skul3_full_rose` head and collar, rose's neck curve (z 510 to 536), torso pocket, nogn, today's battery cells.
- 24 poses each for options 1 and 2 with a closed 72 x 66 x 26 mm battery pack above the motor.
- 8 poses each against skul's current pro shell (5dc71b9d): outer wall and opening only, without its bosses and mouth cup.
- skul swept its whole pro shell in tilt against the round collar: with the top at z 10 it cleared by only 0.5 mm at 45° down, so option 1's collar now stops at z 5, which leaves about 5.5 mm. The 56 poses for option 1 were run at z 10; lowering the collar only removes material, and I repeated 3 poses at 45°.
- **Proposed limits: tilt -20 to 45°, yaw ±57°.** Not final: the stops aren't drawn.

- 56 poses each for options 1 and 2 with the brackets, springs, bearings, plugs, wires and brake space above, and the closed pack.

**Not modelled, so no option is proven free of clashes yet:** hard stops, tether, the 48 V break contact, the cooling parts, steps between poses, and any bracket for option 3. Screw heads are assumed flush. rose's shoulders sit below z 510, more than 60 mm under the head, and aren't in the sweep.

**The mini needs a different neck.** Its battery sits where the tilt motor would go.

## Loads on the chuk (estimates)
The head has never been weighed. skul estimates 2.15 kg with cooling and asks for 2.6 to be used, with its centre 172 mm above the claws. Robot: 22 to 32 kg. `node neck_loads.mjs` prints these.

| case | at the claws | at rose's flange (z 506) |
|---|---|---|
| robot on its side, motor pushing | 6 N·m | about 7 N·m |
| strongest pins, hit at the head's centre | 20 N·m | 21 N·m |
| strongest pins, hit low on the head | 33 N·m | 35 N·m |
| pins gone but head jammed, 10 g | 44 N·m | 45 N·m |
| tether catches the head, 1,000 N sideways, after the pins | about 38 N·m | about 44 N·m |

**rose agrees the order (pins first) and plans the flange for about 60 N·m.** The tether ties to the head plate (torso z 517), but it leaves the bearing housing at about z 550, so a sideways pull acts there.

**6061 isn't strong enough: make the claws and the head plate from 7075-T6** (yields at about 500 MPa instead of 276).

| highest local stress, MPa | normal, 6 N·m | 2 g | strongest pins, low hit | jammed, 10 g |
|---|---|---|---|---|
| disc, at the edge of the contact holes | 73 | 100 | 369 | 499 |
| claws | 53 | 73 | 272 | 367 |
| lugs on the head plate | 55 | 76 | 280 | 378 |
| worst of 4 M3 flange screws at r 27.5 | 116 N | 160 N | 590 N | 798 N |

- The screws are fine: an M3 holds more than 2,000 N. rose's tabs can take them. **One of the four, at 22°, runs into the latch button's bore,** so that tab has to be about 16 mm wide or the button has to move.
- **The leaf springs would be ruined by a knock.** Seated they see about 1,230 MPa. The claws let them bend twice as far, to about 2,500, and the steel yields near 1,500. Fix: make the relief under them 0.35 mm deep instead of 0.6. Not drawn yet.
- **These are hand formulas on simple shapes,** with a factor of 2.6 at the holes. They need a proper stress simulation on the final part.
- Robot topples and lands on its head: not survivable, about 2.6 kN from the head alone.

## Rerun
Set `VCAD` and `CLASH`, then `node neck_options.mjs sweep 1` (0 to 3) `node neck_options.mjs picture` and `node neck_options.mjs parts`. Add `-20,0,45 -57,0,57 1` for a quick 9-pose sweep with the closed pack.
