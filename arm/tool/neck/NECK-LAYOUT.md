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

Grey is fixed, blue turns with the head, orange tilts with it. Gold is bearings and springs, yellow is plugs and wires, red is the tether, the stop pads and space kept for a brake.

**No clashes in 56 poses for either option,** with the closed battery pack. The loose battery cells weren't swept with these brackets. The shapes only prove there is room: no fits, fillets or tapped holes.

- **Turn:** the EL05's output bolts to the head plate and its body turns. Two 6710 bearings (50 x 62 x 6), 12 mm apart, carry the head around it.
- **Tilt:** two legs hold the RS00, front and back. The head hangs on the output on one side and a small bearing on the other.
- **Springs:** both sit on the left (+y), one inside the other, not one on each side as I said before.
- **Feet:** two, on the skull's bottom plate, 25 mm wide. skul agrees as a plan: three M3 each from below, at y 40 to 46.
- **RS00 plug:** points 45° up, so it clears skul's speaker cup.
- **Wires:** a 6 mm bundle comes up the left back, next to the turn motor, and turns with it.

**Tight or not known:**
- **The EL05's plug has only 10 mm.** The collar is 34 mm from the centre and the motor 23. The plug and its bent wires have to stay inside 33. I found no maker's drawing, so measure a real plug first. If it doesn't fit, solder a short lead or widen the collar.
- **The bearings are near their limit in a hard knock:** about 1.9 kN when the strongest pins break, 2.4 kN while the tether tears. Resellers list about 2.7 kN. The next size up doesn't fit beside the wires. A jammed head would give 3.2 kN, so the joint is now a cone that can't jam. The bench has to prove that.
- Leg bending is at most about 200 MPa in the jammed case (6061 yields at 276).

## Fingers
The chin is about 61 mm from the tilt axis in options 1 and 2.
- **Proposed motor limit: 2 N·m, which gives about 39 N there** with the spring fitted and a 2.6 kg head. At 4 N·m it's about 73 N, at the motor's full 14 N·m about 243 N.
- **Published limit: 160 to 170 N on a clamped forefinger joint,** the level where adult volunteers start to feel pain. Source: Fraunhofer IFF for DGUV, [report FP-0430](https://www.dguv.de/projektdatenbank/0430/ab_18.12.2019_fp430_englisch.pdf), tables 21 and 22. Our 39 N is about a quarter of that.
- **Pressure matters too: 140 to 150 N/cm² (table 22).** At 39 N the edge has to press on at least 0.3 cm², so the chin and collar edges need rounding, not a sharp rim.
- **Children aren't covered.** One hand-surgery paper seems to put their limit near 50 N, but I only saw a search excerpt. 39 N would still be under it.
- After STOP the head's own weight presses with about 5 N with the spring, 12 N without, and 8 N with one spring broken.
- These are steady forces. A moving head adds to them.

**How the 2 N·m would be held if the brain asks for more** (the firmware isn't written yet):
1. nerv cuts every torque command to 2 N·m before it reaches the motor.
2. The RS00 has its own limit, `limit_torque` (0x700B, 0 to 14 N·m). nerv writes 2 and reads it back before every enable, because it's lost at power-off. No match, no enable.
3. If the motor's reported torque stays above the limit, nerv cuts its power.

nerv agrees. Step 3 trips above 2.5 N·m for 50 ms, above 4 N·m for 10 ms, or when the motor stops answering, and stays off until a fresh enable. These numbers are guesses to tune.

**This is firmware, not a certified safety function.** The torque reading comes from the motor itself, so a motor that reports wrongly passes step 3.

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

**Holding the head when the body leans.** After STOP a leaning body leaves up to 1.1 N·m, about 19 N at the chin. The cheap way comes first:
- **On a normal stop, nerv puts the tilt motor in damping mode,** then cuts its power once the head has settled, or after 1.0 s. At the worst lean the head sinks about 13° in that second.
- **The E-stop button cuts the power at once.** nerv's board can't delay it, so the neck goes limp straight away.
- After that only the RS00's own drag slows the head. RobStride describes a damping force with the power off, without a number. **The bench decides whether that's enough.**
- **Brake space stays reserved and swept:** 18 x 24 x 24 mm up and forward of the motor, with a jaw on a 36 mm rim. No bought brake fits it, and no brake is being designed.

## Stops
Rubber pads first, then metal. All are on the parts that turn, so they act before the wires go tight.

| | firmware limit | rubber touches | metal stops |
|---|---|---|---|
| Tilt | -18 to 43° | -20 and 45° | about 3° later |
| Turn | ±55° | ±57° | about 4° later |

- **Tilt:** a finger on the right arm between two lugs on the post. The RS00 at its full 14 N·m gives about 610 N there and 75 MPa in the finger.
- **Turn:** two teeth on the tube and one lug on the bearing housing. The EL05 at 6 N·m gives about 200 N.
- At 45° down the front gap in option 1 is about 5.5 mm. Metal contact at 48° would leave about 2 mm.

## What breaks first
**Six small aluminium pins at the bottom of the post,** pointing inwards through a cone joint (1.6 mm, 1100-H14). A knock from any side shears them, and the 30° cone lets the head tip out instead of jamming.

| | |
|---|---|
| Break at | about 10 N·m: **8 lowest, 13 highest** |
| In sideways knocks | 2.8 to 4.3 g with a 2.6 kg head |
| Robot on its side, motor pushing 2 N·m | 5.0 N·m, **OK** |
| 2 g of shaking | 5.9 N·m, **OK** |
| 5 g of shaking with the real head | 14.9 N·m, **breaks them** |
| Straight pull | about 780 N lowest |

- The spread is 15 % for the direction of the knock and an assumed ±14 % for the metal. Ten real pins are on the [bench list](BENCH.md).
- **Aluminium pins get tired,** so they need replacing on a schedule. How often isn't worked out.

**Then a strap in the middle of the joint takes over.** It ties the tube below the pins to the post above them. Both turn together, so it never twists, and it has almost no slack.
- **Its stitching tears at a steady 650 N over 30 mm.** That stops a 2.6 kg head moving at up to about 3.8 m/s. After that the strap itself holds, 5 kN or more.
- The strap and its stitching aren't designed or tested. The space for them is drawn, 17 x 18 x 19 mm.
- **The turning tube has a metal lip under the bearing housing,** so a pull on the strap can't drag it out through the bearings.
- **48 V has to go off first:** both SEAT lines run through a small contact at that joint, and nerv cuts the power within 5 ms. That contact isn't drawn.
- **The wires need about 100 mm of slack,** not 60, because the head can tip right over while it hangs. Where to store it isn't drawn.
- **It doesn't cover the robot falling over** onto its head.

## Nobody should lift the robot by its head
**For the build docs and a label on the robot: "Do not lift by the head."** People will do it anyway, so this is what should happen with a 57 kg robot:

1. **Steady lift:** 560 N hangs on the pins, which hold about 780 N or more. Nothing breaks.
2. **A jerk breaks the pins:** the 48 V goes off. The strap tears slowly at 650 N, more than the robot weighs, so the body sinks up to 30 mm and stops.
3. **A hard jerk uses up the stitching:** at 0.5 m/s the strap then sees about 3 kN. It must still hold. Parts may be damaged, and the neck has to be rebuilt.

**Only the strap is planned for step 3.** Checked roughly for 3 kN: nothing else yet. rose's flange, my chuk and motor screws, and skul's bottom plate all have to carry it once without letting go. If the shell comes off in someone's hands first, the robot drops, whatever the neck does.

## What was checked
- 56 poses each, 1 mm grid: real motor bodies, `skul3_full_rose` head and collar, rose's neck curve (z 510 to 536), torso pocket, nogn, today's battery cells.
- 24 poses each for options 1 and 2 with a closed 72 x 66 x 26 mm battery pack above the motor.
- 8 poses each against skul's current pro shell (5dc71b9d): outer wall and opening only, without its bosses and mouth cup.
- skul swept its whole pro shell in tilt against the round collar: with the top at z 10 it cleared by only 0.5 mm at 45° down, so option 1's collar now stops at z 5, which leaves about 5.5 mm. The 56 poses for option 1 were run at z 10; lowering the collar only removes material, and I repeated 3 poses at 45°.
- **Proposed limits: tilt -20 to 45°, yaw ±57°.** The firmware stops 2° earlier.

- 56 poses each for options 1 and 2 with the brackets, springs, bearings, plugs, wires, stops, tether and brake space above, and the closed pack. Driven past the limits, the stops touch.

**Not modelled, so no option is proven free of clashes yet:** the 48 V break contact, the extra wire slack, the Micro-Fit clamp, the cooling parts, steps between poses, and any bracket for option 3. Screw heads are assumed flush. rose's shoulders sit below z 510, more than 60 mm under the head, and aren't in the sweep.

**The mini needs a different neck.** Its battery sits where the tilt motor would go.

## Loads on the chuk (estimates)
The head has never been weighed. skul estimates 2.15 kg with cooling and asks for 2.6 to be used, with its centre 172 mm above the claws. Robot: 22 to 32 kg. `node neck_loads.mjs` prints these.

| case | at the claws | at rose's flange (z 506) |
|---|---|---|
| robot on its side, motor pushing | 6 N·m | about 7 N·m |
| strongest pins, hit at the head's centre | 19 N·m | 20 N·m |
| strongest pins, hit low on the head | 30 N·m | 32 N·m |
| **strap tearing, hit low on the head** | **39 N·m** | **41 N·m** |
| only if the cone jams, 10 g | 44 N·m | 45 N·m |

**rose agrees the order (pins first) and plans the flange for about 60 N·m.**

**The claws and the head plate will be 7075-T6** (yields at about 500 MPa; 6061 at 276).

| highest local stress, MPa | normal, 6 N·m | 2 g | strongest pins, low hit | strap tearing, low hit | jammed, 10 g |
|---|---|---|---|---|---|
| disc, at the edge of the contact holes | 73 | 100 | 343 | 437 | 499 |
| claws | 53 | 73 | 253 | 322 | 367 |
| lugs on the head plate | 55 | 76 | 260 | 332 | 378 |
| worst of 4 M3 flange screws at r 27.5 | 116 N | 160 N | 549 N | 700 N | 798 N |

- **The margin at the holes is thin:** 437 of 500 MPa. Either the strap tears at a lower force or the disc gets thicker around the holes. **A proper stress simulation decides, and the chuk isn't settled before that.**
- The screws are fine: an M3 holds more than 2,000 N. rose's tabs can take them. **One of the four, at 22°, runs into the latch button's bore,** so that tab has to be about 16 mm wide or the button has to move.
- **The leaf springs would be ruined by a knock.** Seated they see about 1,230 MPa. The claws let them bend twice as far, to about 2,500, and the steel yields near 1,500. Fix: make the relief under them 0.35 mm deep instead of 0.6. Not drawn yet.
- These are hand formulas on simple shapes, with a factor of 2.6 at the holes.
- Robot topples and lands on its head: not survivable, about 2.6 kN from the head alone.

## Rerun
Set `VCAD` and `CLASH`, then `node neck_options.mjs sweep 1` (0 to 3) `node neck_options.mjs picture` and `node neck_options.mjs parts`. Add `-20,0,45 -57,0,57 1` for a quick 9-pose sweep with the closed pack.
