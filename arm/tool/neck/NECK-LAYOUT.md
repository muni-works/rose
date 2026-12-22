# Neck look: four options for Cam (STUDY)

**Today's neck can't be built: the tilt motor is wider than the collar.** Three layouts work with the parts modelled so far. Nothing here is for fabrication, and no bracket is drawn yet. This is the pro neck only.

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

## Fingers
The chin is about 61 mm from the tilt axis in options 1 and 2.
- **Proposed motor limit: 2 N·m, which gives about 39 N there** with the spring fitted and a 2.6 kg head. At 4 N·m it's about 73 N, at the motor's full 14 N·m about 243 N.
- After STOP the head's own weight presses with about 5 N with the spring, 12 N without, and 8 N with one spring broken.
- **A firmware limit alone isn't a safety function.** 2 N·m also covers a 2.6 kg head with the body leaning 45° (1.1 N·m with the spring).
- These are steady forces. A moving head adds to them.
- I haven't confirmed a pain limit for fingers. The one I remember, 140 N, is from ISO/TS 15066 and needs checking against the standard. It is for adult workers, not children.

## Turn motor (EL05, options 1 and 2)
It holds 1.1 N·m forever, 1.8 for 175 s and 3 for 13 s when stalled (RobStride manual).

| 2.6 kg head at 45° down | torque needed |
|---|---|
| body upright | almost none |
| body leaning 45° sideways | about 0.5 N·m |
| robot lying on its side | about 0.7 N·m |

- **Head weight and knocks must not go through the motor.** Its output threads are 3 mm deep and RobStride gives no bearing rating.
- **Plan:** a separate pair of thin bearings in a housing on the chuk plate carries a tube around the motor. The motor only turns the tube. A 6710 bearing (50 x 62 x 6) is listed by resellers at about 2.7 kN. I found no maker's datasheet.
- **Not drawn yet.** The bearings have to share the collar with the motor and the yaw cable, so this could still change the collar's size.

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
- **How fast it then sinks isn't known.** The RS00 manual describes a damping force when it's turned quickly with no power. It has to be measured; if it's too weak, add a small damper.
- **Size:** 1.8 mm wire, 22 mm mean diameter, about 3 coils and 8 mm long each, about 570 MPa. skul has y 26 to 36 free on both sides, but only with the boxed battery pack. The bracket has to share that space.
- Option 3 would need springs about three times as strong.

## What breaks first (idea, not drawn)
- **Shear pins at the post joint, about 11 N·m,** down from 15. With 15, a hit low on the head would put 32 N·m on the chuk claws, which yield at 33. With 11 it's about 24.
- They let go at about 3.6 g sideways with a 2.6 kg head. The most the head's weight alone puts on them is about 3 N·m.
- **The tether has to stretch.** Stopping a 2.6 kg head moving at 2 m/s after 30 mm of slack takes about 650 N if it gives 20 mm. A 100 mm steel rope would see about 2,600 N. So: a nylon loop, 2 kN or more, anchored to the chuk side and the head's frame.
- **It doesn't cover the robot falling over** onto its head.
- **48 V goes off first:** both SEAT lines run through a small contact at that joint, and nerv cuts the power within 5 ms. Wires need **at least 60 mm of slack**, more than the tether's 30 mm plus its stretch.

## What was checked
- 56 poses each, 1 mm grid: real motor bodies, `skul3_full_rose` head and collar, rose's neck curve (z 510 to 536), torso pocket, nogn, today's battery cells.
- 24 poses each for options 1 and 2 with a closed 72 x 66 x 26 mm battery pack above the motor.
- 8 poses each against skul's current pro shell (5dc71b9d): outer wall and opening only, without its bosses and mouth cup.
- skul swept its whole pro shell in tilt against the round collar: with the top at z 10 it cleared by only 0.5 mm at 45° down, so option 1's collar now stops at z 5, which leaves about 5.5 mm. The 56 poses for option 1 were run at z 10; lowering the collar only removes material, and I repeated 3 poses at 45°.
- **Proposed limits: tilt -20 to 45°, yaw ±57°.** Not final: brackets and stops aren't drawn.

**Not modelled, so no option is proven free of clashes yet:** brackets, screws, balance springs, bearings, motor plugs, the yaw cable, the cooling parts, steps between poses. rose's shoulders sit below z 510, more than 60 mm under the head, and aren't in the sweep.

**The mini needs a different neck.** Its battery sits where the tilt motor would go.

## Loads on the chuk (estimates)
The head has never been weighed. skul estimates 2.15 kg with cooling and asks for 2.6 to be used, with its centre 172 mm above the claws. Robot: 22 to 32 kg. `node neck_loads.mjs` prints these.

| case | load at the chuk | result |
|---|---|---|
| Lifting the robot by the head, 32 kg, doubled for a jerk | 630 N pull | **claws OK**: about 70 MPa, 6061 yields at 276 |
| Knock or whiplash | 4.4 N·m per g | claws yield at about 33 N·m, or **7.5 g sideways**. The shear pins let go well before that |
| Robot topples and lands on its head, 6.3 m/s, 20 mm to stop | about 2.6 kN from the head alone, about 10 kN with 10 kg of robot behind it | **not survivable**, so something has to break first |

The claws were checked in simple bending only. Leaf springs, motor screws and brackets aren't checked.

## Rerun
Set `VCAD` and `CLASH`, then `node neck_options.mjs sweep 1` (0 to 3) and `node neck_options.mjs picture`. A full sweep takes about 2.5 min.
