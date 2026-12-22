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
- **Springs:** all three sit on the left (+y), one inside the other: two balance springs and, between them, the catch spring for fingers.
- **Feet:** two on the skull's bottom plate, 25 mm wide, 5 mm thick up to y ±47, then 2 mm to y ±50 to stay out of skul's shell. They reach skul's front screws, M4 at skul (22, ±46), so the lift load goes straight into them. Count on 600 N per front screw (skul). The screw comes from below: head under the foot, then foot, spine ear, post. So no recess, and the underside stays flat. It ends 4.5 mm in front of the screw. Swept again in all 56 poses for options 1 and 2: no clashes.
- **RS00 plug:** points 45° up, so it clears skul's speaker cup.
- **Wires:** a 6 mm bundle comes up the left back, next to the turn motor, and turns with it.

**Tight or not known:**
- **The EL05's plug has only 10 mm.** The collar is 34 mm from the centre and the motor 23. The plug and its bent wires have to stay inside 33. I found no maker's drawing, so measure a real plug first. If it doesn't fit, solder a short lead or widen the collar.
- **The bearings are near their limit in a hard knock:** about 1.9 kN when the strongest pins break, 1.5 kN while the strap tears at its first step, 3.4 kN at its second. Resellers list about 2.7 kN. The next size up doesn't fit beside the wires. A jammed head would give 3.2 kN, so the joint is now a cone that can't jam. The bench has to prove that.
- Leg bending is at most about 200 MPa in the jammed case (6061 yields at 276).

## Fingers
The chin is about 61 mm from the tilt axis in options 1 and 2.
- **Proposed motor limit: 1.5 N·m, down from 2.** With the body leaning 45° the head's weight adds to the motor. At 2 N·m that made about 52 N at the chin, which I had missed. At 1.5 N·m it's at most 36 N wherever the front gap is under 25 mm, with the catch spring below. Approved by the coordinator, and nerv accepted it.

**Does 1.5 N·m hold the head? Yes in normal use, no when the body leans far.** For the 2.6 kg head, springs included:

| body | most torque needed | left of 1.5 |
|---|---|---|
| upright | 0.67 N·m | 0.8 |
| leaning 20° forward or back | 0.5 / 1.2 | 1.0 / 0.3 |
| leaning 45° forward | 1.09 | 0.4 |
| leaning 75° forward | 1.59 | **not enough** |
| leaning 45° back, looking fully down | 1.86 | **not enough** |

- **For the motion software: in those two poses the head will sink.** Avoid the body leaning more than 45° forward, and avoid looking down while it leans more than 20° back. The head gives way slowly. Leaning back it moves away from the front gap.
- A quick 20° nod in 0.3 s takes another 0.28 N·m, so it still fits at 45° forward.
- **Hot:** the RS00 is rated for 5 N·m all the time, on a 90 x 85 mm heat sink at 25° room temperature. 1.5 N·m makes about a tenth of that heat, so up to its 50° limit there should be plenty left. RobStride gives no curve for this, and our bracket is smaller than that heat sink: bench item.
- **Published limit: 160 to 170 N on a clamped forefinger joint,** the level where adult volunteers start to feel pain. Source: Fraunhofer IFF for DGUV, [report FP-0430](https://www.dguv.de/projektdatenbank/0430/ab_18.12.2019_fp430_englisch.pdf), tables 21 and 22. Our 39 N is about a quarter of that.
- **Pressure matters too: 140 to 150 N/cm² (table 22).** At 39 N the edge has to press on at least 0.3 cm², so the chin and collar edges need rounding, not a sharp rim.
- **Children aren't covered.** One hand-surgery paper seems to put their limit near 50 N, but I only saw a search excerpt. 39 N would still be under it.
- These are steady forces. A moving head adds to them.

**With the power off, a third spring holds the head up (new).** Until now a limp head on a body leaning 45° forward pressed with 19 N, and about 38 N if it was let go onto a finger. That left no margin.
- **It does nothing until the head is 16° down.** There the front gap in option 1 is 25 mm, the smallest that doesn't crush a finger (ISO 13854:1996, table 1, sample pages; I haven't seen the 2017 edition). Below that it pushes back with 0.5 N·m, rising to 0.96 at 45°.
- **No power, no firmware, no delay.**

| 2.6 kg head, body leaning 45° forward, limp | gap 25 mm (16° down) | 14 mm (30°) | 5.5 mm (45°) |
|---|---|---|---|
| steady push at the chin | **10 N** | 7 N | 2 N |
| same, catch spring broken | 19 N | 19 N | 18 N |
| same, one balance spring broken | 10 N | 8 N | 5 N |

- **Peak on a finger: about 20 N if the head is let go, 24 N at 10° a second, 31 N at 20, 48 N at 40.** That uses 150 N/mm, the stiffness of the test device in the [DGUV/IFA report](https://presse.dguv.de/medien/ifa/en/fac/kollaborierende_roboter/ifa-skl_final_report.pdf). Its value for a real forefinger is 39 N/mm (table 2), which gives 20, 21, 24 and 31 N.
- **If the catch spring breaks we're back at 19 N steady and 38 N on release.** Nobody would notice, so it needs a check: a limp head on an upright body should rise to about 16° by itself.
- **With the body upright it lifts a limp head to about 16° down,** which opens the front gap. How fast it swings up isn't worked out.
- **Between 16° and level the push is still up to 18 N,** but the gap is wider than 25 mm. A whole hand (ISO: 100 mm) still fits in there and can be squeezed with that force.
- **Size:** 2 mm wire, 38 mm across, about 1.4 coils, 4.8 mm wide, about 1,280 MPa at 45°. That's high for a spring wire, so it needs a life test.
- **Soft edge** on the chin and collar, for a whole hand between level and 16° (coordinator: enough for that gap). It softens the bump but doesn't lower the steady push.
- **Not read:** ISO/TS 15066 table A.2 and ISO 13854:2017. Both cost money: buy only if Cam wants. The DGUV report is the source for now (coordinator).

**How the 1.5 N·m would be held if the brain asks for more** (the firmware isn't written yet):
1. nerv cuts every torque command to 1.5 N·m before it reaches the motor.
2. The RS00 has its own limit, `limit_torque` (0x700B, 0 to 14 N·m). nerv writes 1.5 and reads it back before every enable, because it's lost at power-off. No match, no enable.
3. If the motor's reported torque stays above the limit, nerv cuts its power.

nerv agrees. Step 3 trips above 2.0 N·m for 50 ms, above 3.0 N·m for 10 ms (proposed), or when the motor stops answering, and stays off until a fresh enable. These numbers are guesses to tune.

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
- **A leaning body isn't balanced.** At 45° forward up to 1.1 N·m is left, so the head will sink until the catch spring takes over at 16° down (see Fingers).
- **Two springs side by side, legs clamped both ways, no preload against each other.** If one breaks, the other still pushes towards the middle and never past it.
- **Size:** 1.8 mm wire, about 570 MPa. One is 32 mm across with about 2.2 coils, the other 44 mm with about 1.6. Together they take 6 mm of width.

**Holding the head when the body leans.** After STOP a leaning body leaves up to 1.1 N·m, about 19 N at the chin. The cheap way comes first:
- **On a normal stop, nerv puts the tilt motor in damping mode,** then cuts its power once the head has settled, or after 1.0 s. At the worst lean the head sinks about 13° in that second.
- **The E-stop button must cut the power at once.** No delay will be added (coordinator, 2026-12-22), so the neck is designed to go limp straight away. nerv's drawing now cuts the neck's port directly (ba7b40ad, being reread by the audit, not built).
- After that only the RS00's own drag slows the head. RobStride describes a damping force with the power off, without a number. **The bench decides whether that's enough.** If not, the fix has to work without power or firmware.
- **How fast may it sink? About 20° a second,** with the catch spring fitted: then the peak on a finger is about 31 N.
- **Brake space stays reserved and swept:** 18 x 18 x 24 mm (y -39.5 to -21.5, shortened because skul needs the rest for a screw post) up and forward of the motor, with a jaw on a 36 mm rim. No bought brake fits it, and no brake is being designed.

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
- **Its stitching tears in two steps:** 400 N over 20 mm, then 900 N over 20 mm. After that the strap itself holds, 5 kN or more.
- **The first step catches the usual knock:** a 2.6 kg head at up to about 2.4 m/s, with less load on everything behind it than the pins give. Both steps together reach about 4.4 m/s, but the second one can damage the chuk.
- **The second step is for lifting:** 400 N is less than the robot weighs, so without it the body would drop onto the end of the strap.
- The strap and its stitching aren't designed or tested. The space for them is drawn, 17 x 18 x 19 mm.
- **The turning tube has a metal lip under the bearing housing,** so a pull on the strap can't drag it out through the bearings.
- **48 V goes off first.** Four spring pins (Mill-Max 0906) in the post press on gold pads on the tube. Each SEAT line crosses through two pins on opposite sides, so tipping any way by about 2° opens both lines. With nerv's 5 ms the power is off about 7 ms after the pins break, when the wires have moved about 6 mm. Drawn, not tested. No wires sit below the joint for it.
- **100 mm of spare wire** lies folded against the back of the RS00, under a cover that has to let go when pulled. The space is drawn and swept, the cover isn't.
- **It doesn't cover the robot falling over** onto its head.

## Nobody should lift the robot by its head
**For the build docs and a label on the robot: "Do not lift by the head."** People will do it anyway. **Accepted for the pro (coordinator, 2026-12-22): such a lift may break the pins,** as long as the points below hold. This is what should happen with a 60 kg robot (590 N):

1. **The pins probably break, even in a gentle lift.** They hold about 780 N or more, but only if the pull runs exactly through the middle of the neck. With the weakest pins, 3 mm off centre is enough. Pins strong enough for a normal grip would let a knock overload the chuk.
2. **The 48 V goes off, and the strap lets the body down by about 32 to 38 mm** and holds it.
3. **A hard jerk, 0.5 m/s, uses up the stitching.** The strap then sees about 3.3 kN. Only the strap and its two anchors have to survive that, because nobody can hold on to it.

**The whole path, from skul's shell to rose's flange, has to hold 1.2 kN steadily** (coordinator).

| part | at 1.2 kN |
|---|---|
| skul's shell and plate | not shown yet. skul plans metal from the feet to the spine plate |
| RS00's output bearing | about 600 N. **RobStride gives no rating, so pull-test it** |
| small bearing on the other side (6800) | about 600 N. Close to its rating, about 0.8 kN from memory |
| tube lip | fine by hand formula, about 30 MPa |
| claws and lugs | about 160 MPa shared by three claws, about 480 if one takes it all |
| rose's flange | rose sizes it |

**Conditions for accepting it:**
- The strap and everything it hangs from hold 1.2 kN steadily after the pins break and the body has dropped its 35 mm. That's the pull test.
- The wires have enough slack for the drop: 100 mm spare, drawn.
- 48 V goes off, the robot reports a broken neck, and **it won't enable until someone has replaced the pins.** nerv stores it when both SEAT lines open with the power on.
- **Also if the neck breaks while the power is off: a thin break wire** through the cone joint, in series with one SEAT line. It tears with the pins and stays open until both are replaced. nerv needs no new pin. **Drawn, not tested:**
  - One insulated copper wire of 0.15 mm that carries the SEAT signal itself. It crosses the joint six times, in three loops between the pins (30°, 150°, 270°), so a slip in any direction tears it.
  - Lacquer holds it on both sides of the joint. With 2 mm of free length it tears after about 0.4 mm of slip (estimate). It takes about 4 N, next to nothing beside the pins.
  - **Torn ends that touch again don't make contact,** because the wire is insulated. For a false "all good" all six crossings would have to meet metal to metal.
  - **It doesn't notice pins that break without the joint moving 0.4 mm.** Then the head still sits in the cone, and SEAT opens once it tips.
  - An earlier idea, a tensioned thread with a spring contact, doesn't work: friction in the bends would hide a break further along.
  - Replaced together with the pins. Space for a 2-pin plug is on the post's flange.
- The label is on the robot.
- The mini gets its own calculation. It's lighter, so an ordinary lift may be fine there.

A hoist needs its own point on the torso. rose has been asked where.

## What was checked
- 56 poses each, 1 mm grid: real motor bodies, `skul3_full_rose` head and collar, rose's neck curve (z 510 to 536), torso pocket, nogn, today's battery cells.
- 24 poses each for options 1 and 2 with a closed 72 x 66 x 26 mm battery pack above the motor.
- 8 poses each against skul's current pro shell (5dc71b9d): outer wall and opening only, without its bosses and mouth cup.
- skul swept its whole pro shell in tilt against the round collar: with the top at z 10 it cleared by only 0.5 mm at 45° down, so option 1's collar now stops at z 5, which leaves about 5.5 mm. The 56 poses for option 1 were run at z 10; lowering the collar only removes material, and I repeated 3 poses at 45°.
- **Proposed limits: tilt -20 to 45°, yaw ±57°.** The firmware stops 2° earlier.

- 56 poses each for options 1 and 2 with the brackets, springs, bearings, plugs, wires, stops, tether, 48 V break contact, spare wire and brake space above, and the closed pack. Driven past the limits, the stops touch.

**Not modelled, so no option is proven free of clashes yet:** the Micro-Fit clamp, the cooling parts, steps between poses, and any bracket for option 3. Screw heads are assumed flush. rose's shoulders sit below z 510, more than 60 mm under the head, and aren't in the sweep.

**The mini needs a different neck.** Its battery sits where the tilt motor would go. Options and recommendation: [MINI-TILT.md](MINI-TILT.md).

**Mini, neck wires (`neck_mini_wires.mjs`):** the plug stands upright beside the yaw motor, and the wires go under the motor and out through the neck hole.
- **That stretch fits, with skul's bevel.** Nothing there moves against the wires, because it all turns with the head. nogn needs 12 wires: 4 power, 20 AWG, and 8 signal, 24 AWG. As a flat bundle of 12.6 x 3.15 mm they run 0.5 mm further in than first drawn (skul's request). With skul's 1.5 mm bevel that leaves at least 0.6 mm to the motor and 1.2 to the base, **and 0.8 to the base when 50 N push it up by 0.7 mm.** skul adds a guide on the spine that holds them there.
- **Wire:** the Micro-Fit contact takes insulation up to 1.85 mm (43030-0001, from an old seller's sheet). Alpha 5856 (20 AWG, 19 strands, PTFE) is 1.47 mm and fits. **Whether it survives the turning below the base is untested.**
- **Below the base** they have to wrap the post by about 213° like a clock spring to follow the turning, about 70 mm of wire, bent to r 15 at the tightest. That needs a post of r 12 and nothing else in that ring. Calculated, not drawn.
- **Past the tilt motor: depends on Cam's choice** in MINI-TILT.md.

## Loads on the chuk (estimates)
The head has never been weighed. skul estimates 2.15 kg with cooling and asks for 2.6 to be used, with its centre 177 mm above the contact face. Robot: 22 to 32 kg. `node neck_loads.mjs` prints these.

| case | at the chuk's contact face | at rose's flange (torso z 501) |
|---|---|---|
| robot on its side, motor pushing | 6.5 N·m | about 7 N·m |
| strongest pins, hit at the head's centre | 19 N·m | 20 N·m |
| strongest pins, hit low on the head | 32 N·m | 34 N·m |
| strap, first step (400 N), hit low on the head | 25 N·m | 26 N·m |
| **strap, second step (900 N), hit low on the head** | **56 N·m** | **59 N·m** |
| only if the cone jams, 10 g | 45 N·m | 47 N·m |

**rose agrees the order (pins first) and plans the flange's mount for 75 N·m plus 1.2 kN straight up.**

**The claws and the head plate will be 7075-T6** (yields at about 500 MPa; 6061 at 276).

**Stress simulation: the contact holes were always fine, the old claws and lugs were far too thin.** They're thicker now (coordinator, 2026-12-22). This replaces my hand formulas, which had it the wrong way round.

| highest local stress, MPa (7075 yields at about 500) | normal, 6.5 N·m | 2 g | strongest pins, low hit | strap, first step | strap, second step | 1.2 kN lift, all on one claw |
|---|---|---|---|---|---|---|
| disc, with all contact holes | 14 | 20 | 70 | 55 | 123 | - |
| **claws, 3.0 mm** | 55 | 76 | 267 | 209 | **471** | **480** |
| **lugs on the head plate, 3.0 mm** | 49 | 68 | 242 | 189 | 426 | 430 |
| old claws, 1.4 mm, sharp corner | 170 | 230 | 820 | 640 | 1,450 | 1,520 |
| old lugs, 1.65 mm | 110 | 160 | 550 | 430 | 980 | 1,020 |

- **The 1.2 kN does run through the claws:** shell, feet, arms, post, strap, tube, bearing housing, head plate, lugs, claws, chuk, four screws, rose's flange. A strap past the chuk would have to be undone every time the head comes off, so the claws are sized for it instead. Shared by all three claws it's about 160 MPa; on a single claw about 480.
- **480 of 500 is close.** It assumes the worst case, one claw taking everything at its two ends. The pull test decides.
- **After a knock that breaks the pins, inspect the chuk;** after one that reaches the second step, replace it.
- **How it was done:** `neck_stress.mjs` runs the whole fixed half in six knock directions with the trial motor contacts, 0.5 mm cubes. `neck_claw.mjs` zooms in on one claw and one lug at 0.25 and 0.2 mm: 74 and 80 MPa per 10 N·m for the claw, 61 and 65 for the lug. The table uses the highest value from any run, 84 and 76. The old claw kept rising (200, then 259), because a sharp corner has no true peak. Read its numbers as "too much", not as exact.
- **Holes:** all 19 are confirmed open in the mesh that was solved, from a separate hand-made list. The run stops if one is filled; I tested that by filling two.
- **What it leaves out:** the metal doesn't yield, parts don't slide or lift, one claw takes the whole pull at its two ends, the disc is held only at its four screws, and screw holes aren't drawn. Most of these make it look worse than it is.
- worst of the 4 M3 flange screws at r 27.5: 580 N with the strongest pins, 1,020 N at the second step.

**What changed with the thicker claws**

| part | was | now |
|---|---|---|
| chuk fixed half, claws | 1.4 mm, z -10 to -8.6 | 3.0 mm, z -12.95 to -9.95, 0.6 mm round at the root |
| chuk fixed half, wall | inside r 28.4 | inside r 27.6. **Outside stays r 30,** because rose's bore is 60 mm |
| head plate, lugs | 1.65 mm, out to r 28.1 | 3.0 mm, out to r 27.3 |
| head plate, disc | r 24, 5 mm thick | r 23.3, 10 mm thick |
| head plate, rim that carries the bearing housing | about 1 mm thick | 2.8 mm. By hand formula the old one would have seen about 940 MPa in the second step |
| leaf springs | up to 4 mm wide, 0.6 mm relief | up to 3.4 mm wide, 0.35 mm relief. Chosen, see below. Not drawn |
| chuk seat, rose's flange and torc mini | torso z 506 | **5 mm lower, z 501** (CHUK_DEPTH 35). rose agrees from the drawing. Nothing of ours may go below z 471 outside r 38 |
| neck wires in the torso | - | 5 mm shorter |

**Old and new halves can't lock together** (checked in the model at seven angles, 3 mm out and seated). Nobody has made an old one, according to the repo: `arm/tool/README.md` says nothing is built, `PROTO.md` says the kit isn't printed.
- An old head plate or any arm tool doesn't go into the new half at all: its lugs are wider than the opening.
- The new head plate drops into an old neck half but can't be turned, because its lugs are too thick for the claws. **It looks seated there, but SEAT reads "not seated":** it's stuck at least 40° short of its lock, and both SEAT contacts open within 5.4° of it (from the geometry, not tested). No 48 V.
- On an arm chuk it doesn't even go down: its raised 48 V pad stands on the flat face.
- **So the neck and the arm now have different chuks.** The arm's chuk and the Round 1 base aren't changed. They have the same thin claws, and nobody has run this check on them. It comes after the pad board; one design for both would be better. If they stay different, mark both halves NECK or ARM.
- The screws are fine: an M3 holds more than 2,000 N. rose's tabs can take them. **One of the four, at 22°, runs into the latch button's bore,** so that tab has to be about 16 mm wide or the button has to move.
- **Leaf springs, chosen (`node neck_leaf.mjs`):** three strips of 17-7PH, 0.6 thick, 3.0 wide, curved like the claw (r 24.2 to 27.2), bent up 0.6 mm in the middle, ends on the claw.
  - Together they press the seat with **163 N; 124 to 283 N** if the 0.75 mm gap is 0.1 mm bigger or smaller. Turning the chuk takes about 1 N·m, 1.8 at most.
  - 1,079 MPa when pressed flat, and a knock can't bend them further because the lug then sits on them solid. The steel yields near 1,500.
  - The seat starts to open on one side at about 3.8 N·m (2.9 at worst), then rocks 0.15 mm (0.25) and is solid again.
  - Hand formulas. Still open: something that keeps the strips from sliding along when the chuk turns, and a force test.
- **The old leaf springs would have been ruined by a knock.** Seated they see about 1,230 MPa. The claws let them bend twice as far, to about 2,500, and the steel yields near 1,500. Fix: make the relief under them 0.35 mm deep instead of 0.6. That relief is drawn; the new springs don't need it.
- The bending loads in the first table are still hand formulas.
- Robot topples and lands on its head: not survivable, about 2.6 kN from the head alone.

## Rerun
Set `VCAD` and `CLASH`, then `node neck_options.mjs sweep 1` (0 to 3) `node neck_options.mjs picture` and `node neck_options.mjs parts`. Add `-20,0,45 -57,0,57 1` for a quick 9-pose sweep with the closed pack. Every run prints a checksum of the design tree it used.

Set `STRESS` to the `stress` program from gryp-meshcheck for `node neck_stress.mjs 0.5 0 0` (cube size, motor contacts, direction 0 to 5; about 80 s each) and `node neck_claw.mjs`.

**These results don't depend on exported meshes.** The clash check and the stress run read the design tree and never use a vcad mesh. The pictures do use one, and so would any exported part.
