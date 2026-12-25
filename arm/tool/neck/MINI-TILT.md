# Mini neck: where does the tilt motor go?

**Sketch, do not make.** The comparison is on paper. Only the friction ring and the parts around it are drawn (`mini_ring.loon`). Cam picks, because some options change the look.

**Recommended neck with chest option 2, beside today:**

![Neck B and chest option 2 beside today, side and front](mini_neck_and_chest.png)

**All five options at one scale:**

![Five options at one scale](mini_neck_options.png)

An RS00 lying across doesn't fit in today's 60 mm neck, and the pro's place for it, in the head, is taken by the mini's battery.

## Recommendation: B, an EL05 inside a 74 mm neck
It uses a motor and bus we already have and leaves the head's insides alone. **It needs a balance spring, a friction ring and a metal path for the heat.** Height: **no taller if the brake electronics fit in the 17 mm under our plate, otherwise about 22 mm taller** (rose). nerv expects one flat board of about 80 x 70 x 14 mm that fits there, but it isn't designed yet.

| | A. small servo | **B. EL05 in the neck** | C. RS00 in the neck | D. EL05 in the chest, pushrod | E. the pro's neck |
|---|---|---|---|---|---|
| Neck width | 60, as today | **74 at the rim, 46 at the head** | 84 (+24) | 60, as today | 74 (+14) |
| Fits with corners and wires? | yes | just, with flat flexible strips instead of round wires | no, sticks out past the chin | not with the new chest options | no |
| Tilt motor | Dynamixel XM430-W350 | EL05 | RS00 | EL05 | RS00 (EL05 turns) |
| Torque needed, N·m, no spring / with spring, 45° lean | not worked out, a bit under B | **1.11 / 0.87** | about 1.1 / 0.8 | about 1.0 / 0.8 | about 0.3 |
| Motor steady / peak, N·m | 0.82 (ROBOTIS's own estimate, 20 % of stall) / 4.1 stall at 12 V | 1.1 / 6 | 3.6 / 14 | 1.1 / 6 | 3.6 / 14 |
| Looks down by about | 40° | 38° | 33° | 42° | not worked out |
| Moves in the head | nothing | nothing, the hole stays at r 31.5 | hole past r 39.5, breaks through the chin | nothing | battery and both plugs |
| Moves in the chest | less room for the brake | less room for the brake | less room for the brake, about 10 mm deeper than B | motor sits in the brake's space | reaches 70 mm down, into the brake's space |
| Tilt motor mass | 82 g | 242 g | 310 g | 242 g + about 80 g of rods | 310 g |
| Tilt motor price | $333.39 | $81.99 | $151.99 | $81.99 + rods | $151.99 |
| Also needs | 12 V supply, RS-485 or TTL bus | balance spring | | balance spring; rod joints wear and get play | new battery and plug layout |

## Can the pro's bellows neck be used?
**No, neither the parts nor the look.** The pro's tilt motor hits both battery legs by almost 4 mm and its arms hit both plugs (skul). Bellows on B are already squeezed to 8 mm at 20° down; 38° would need about 12 mm more neck.

## B in numbers
`node neck_mini_tilt.mjs <skul checkout>` prints these. Bracket, ball, ring and springs are drawn, without screws. So are the wires past the motor. The turn stage isn't.

**Fit.** Tilt axis at skul z 2.5. A ball of r 35 around it, cut off at z 29 where it is about r 22.
- 3 mm to the head's base at every tilt and yaw. The ball tilts with the head and doesn't turn with it.
- **Head to the neck's edge: 22 mm level, 10.5 at 20° down, 5.0 at 30, 4.4 at the stop pin's 31.5** (2.9 at 38, which the pin prevents). The edge is r 38.4 outside at the top and 41.4 at z 288. The spot is right in front, where the underside of the head's base passes the edge's outer slope. (`node neck_mini_front.mjs <skul-mini-rings.loon>`, by calculation, head outline from skul's e3dc6d25.)
  - **5 mm at 38° again** would take a 4 x 4 mm bevel on the lower edge of the hole in the head's base (3 x 3 gives 4.6 mm), or in front an edge no higher than z 288.2 at r 39 and 285.5 at r 41.4. **Decided (coordinator): the nod ends at 30° down for good, the head's base stays as it is.** Getting the 8° back would take a new edge, not a setting. Older figures on this page that go to 38° are on the safe side.
- 1.7 mm between the motor's corners and the ball.
- The wires coil round a post of r 12 between the two motors. **The figures here are for round wires; flat strips need only 4.6 mm, see below.** skul has r 31.5 free up to z 40 and plans r 29.5 from there to 42.4. The coil is 8.5 mm high and gets 8.9, **which is why the axis sits at z 2.5.** The hub's flange is 3.5 mm thick with six sunk M3 on the turn motor's screw circle; its strength isn't checked.

**The new chest front (option A, not picked yet) is fine for the nod.** rose needs it out to 73 mm in front of the axis at z 240 and 91 mm at z 225, for nerv's plugs and kore's panel. At 38° down the head stays 23 mm away from it. It may not rise above z 276 at 55 mm, 289 at 73 (5 mm gap kept). The neck's own edge is what limits the nod, see above.

**Load.** skul's 1.4 kg (their high end) at (-10, 0, 83), plus 0.12 kg of our parts that tilt (estimate). The chuk doesn't tilt in B.

| body lean | with spring | spring broken |
|---|---|---|
| upright | 0.02 N·m | 0.57 |
| up to 25°, no time limit | **0.49** | 0.94 |
| 45°, for 30 s | **0.87** | 1.11 |

**skul's middle estimate is 1.12 kg, 20 % less.** So weigh the printed parts before adding cooling. Moving parts in the head gains at most 2 mm, and only with a new battery layout (skul).

rose asked for 25°, because a deep squat rests at 20. The spring is 1.08 N·m/rad with a small preload.

## What holds the head when the power goes?
**Recommended: a friction ring of 0.9 N·m.** With a good spring the head stays where it is at every tilt and at any lean up to 45°, with no rule for the software to follow. It may move more than twice as much as with the 1.4 ring. **Chosen by the coordinator, 2026-12-22.**

**Accepted remaining risk, not "meets the target":** if the spring is already broken and the power goes at the same moment, the head can fall. First touch at the chin is 22 to 42 N at 30° lean and **60 to 119 N at 45°**, over the 39 N target. Accepted because it needs two faults, because the rules below exclude it once a check has failed, and because a stiff head would be a cost every day.

| | ring 1.4 | **ring 0.9** | ring 0.6 + lean rule | power-off brake |
|---|---|---|---|---|
| Power lost, spring good | stays | **stays** | stays up to 35° lean; at 45° only if the head looks 33° down or more, else 107 to 209 N | stays |
| Power lost, spring broken, upright | stays | **stays** | stays | stays |
| same, 25° lean | stays | **falls only from 36° down: 7 to 14 N** | falls from 19° down: 64 to 125 N | stays |
| same, 30° lean | stays | **falls from 31° down: 22 to 42 N** | falls from 14° down: 79 to 155 N | stays |
| same, 45° lean | stays | **falls from 16° down: 60 to 119 N, then 5 N** | falls unless the head is up: 121 to 237 N, then 12 N | stays |
| May be moving, upright | 13 to 27 % | **31 to 65 %** | 70 to 100 % | always |
| May be moving, 25° lean | 7 to 15 % | **13 to 27 %** | 21 to 44 % | always |
| Largest torque from the motor | about 3.2 N·m | **about 2.7** | about 2.3 | about 1.6 |
| Fits? | just, not drawn | **just, not drawn** | just, not drawn | **no** |

Forces are first touch at the chin, worst starting tilt, driver letting go completely. Rings are counted 15 % weak, plus 0.13 N·m in the motor. "May be moving" is the share of the time that keeps the winding at 100 °C with 60 °C air; the range covers the heat path (9 to 15 K/W) and the motor's inner resistance.

**How the head would move**
- **Ring 1.4:** stiff, and in short bursts. The motor has to build up 1.5 N·m before anything happens, then the head jumps a little. Small, slow glances look jerky. It can't follow a person for long.
- **Ring 0.9:** nods and looks around normally in conversation, with rests in between. The very smallest movements may still show a small jerk. How much, only a test can show.
- **Ring 0.6 + rule:** the freest of the rings. But the head has to look down before the body leans past 35°, and at 45° it can only look at the floor. If the body tips by itself, for example while losing power, the rule can't help and the head falls even with a good spring.
- **Brake:** smooth and free, no drag. It clicks when it locks.

**Why not the brake**
- Best match found: Miki Pulley BXR-040-10LE, 56 mm across, 14.5 mm thick, 160 g, 1.32 N·m ([Miki Pulley](https://www.mikipulley-us.com/electromagnetic-brakes-e.m./spring-actuated-brakes/bxr-le-model-brake/bxr-le-set-screw-style-hub/bxr-040-10le-132-c), read from a search result, not the data sheet). That's 19 % above the head's worst load. No price found. For scale, Teknic's 57 mm brakes start at $214 to 245 ([Teknic](https://teknic.com/products/spring-applied-power-off-brakes/NEMA-23-brake/)).
- **It doesn't fit.** Next to the motor on the tilt axis the ball grows from r 34 to about 43, so the neck gets about 17 mm wider. The ball then sticks 33 mm out at the head, where skul's hole is 31.5.
- **Heat:** 16.5 W to release, then about 1.4 W the whole time, and it needs its own controller. The motor makes 1.1 W at 25° lean, so the heat in the neck more than doubles: about 13 to 21 °C hotter.
- A smaller brake with a gear, such as Warner FSB003 (0.34 N·m, about 85 g), draws about 4.4 W the whole time ([Warner](https://warnerelectricparts.com/warner-electric-1702-2221-fsb003-spring-applied-brake-24-vdc-3-16-bore/)). That's 40 to 65 °C hotter, and there are only 14 mm of height for it under the motor.
- A pin that locks into teeth would fit better, but it lets the head drop to the next tooth. Not worked out.

**Rules the risk was accepted on.** They belong in the controller, not in the motion software. Not written yet.

1. **No fresh passed check, no lean past 25°.** The check is one nod to 25° down or more. A broken spring only shows while the head moves, and only away from about 10° down: 0.10 N·m missing at 15°, 0.29 at 25°, 0.54 at 38°. So a head standing still at 45° lean hides it.
2. **A check stays valid for 10 minutes** (proposal). Every normal nod to 25° or more renews it. It's void at once after a restart, a power loss or **any knock over 2 g** on the motion sensor (guess; walking alone may reach it. rose has no walking simulation for the mini, so it gets measured on the real robot before it goes into software). **A knock never stops the robot** (rose); it only limits the lean until the next check. If a check runs out while the body leans past 25°, the head nods there or the body comes back to 25°.
3. **After a failed check:** head no lower than 15° down, no lean past 25°, and the robot says so. Then the head stays up even at 45° lean.
4. **Ring measured below 0.77 N·m:** same as a failed spring. Below that a good spring no longer holds the head at 45°.
5. **Motor at 100 °C while leaning:** it lets go only if the ring holds. **If the head creeps, catching it wins over protecting the motor,** up to the motor's own cut-out at 135 °C, while the body straightens up first.

**Ring data**
- **Allowed range: 0.77 to 1.03 N·m.** Below that a good spring no longer holds the head at 45° lean.
- **Wear (estimate):** two linings of 10 to 15 mm radius, pressed with about 240 N. 2,000 nods of 30° a day for 5 years make about 24 km. For the 1.4 ring that was 0.01 to 0.2 mm, here about a third less. A wave spring takes that up. **Needs a life test.**
- **It fits: drawn with its bearing and arm, no clashes** over the whole nod (`node neck_mini_ring.mjs`; the whole neck is in `neck_mini_all.mjs`). The ball is now r 35 instead of 34. **So the neck is 76.8 mm wide, not 74:** rose keeps the chest's edge 2.0 mm thick, because the head hits it in a knock.
- **The whole mini neck in one check** (`neck_mini_all.mjs`): neck, coil, turn stop, turn motor, skul's frame, and what is agreed of the chest. Head from 32.5° down to 22.5° back, so 1° past the stop pin, turned up to 66.4° each way with the ring slipped to its solid end, linings worn by 0.4 mm together. **No overlaps in 48 of 48 checks** at 0.25 mm, 30 with the coil as drawn and 18 with all the room it can fill. Every gap under 5 mm is in [mini_gaps.txt](mini_gaps.txt). The ball stays do-not-make.
  - **The search box is 110 mm to every side of the axis. Nothing lies outside it:** the farthest part, skul's frame, ends at 95.6 mm.
  - **Clear against simple shapes only,** as far as the chest goes. Its front isn't chosen yet, so this has to run again with the real one.
  - **skul's frame is the older one, r 24.0** (skul's commit 6de1fd24). With it, 0.8 mm is left to the slipping ring, and skul's 0.41 mm of twist plus 0.3 of print would use up nearly all of it. A new frame with r 24.6 would start at 1.4 mm and keep 0.33, before the ring's own tolerance: a slanting fall can twist the frame and push it down (0.36) at once, so both count (skul; each calculated alone, together not yet). It's paused, so **this spot stays open until the final frame has been through the same check.**
  - **Coil wound tight and loose:** checked as the whole room it can fill, not as a real coil. At its tightest it lies on the post. What a worn coil does needs the bench: one fresh and one worn, at both ends of the turn.
  - **Chips from the slipping ring** land on the thin plastic disc between stop and coil, not in the coil. It's meant to lie on a ledge of the head with foam round its edge, which would also keep chips in. Neither is drawn.

  **The ten tightest places where two parts move past each other, or must not touch.** Places that touch on purpose are left out: linings, bearings, pads, ring on its strip, wire strips on motor and ball, stop pin. "Lost at worst" is my estimate; nobody has measured a part.

  | Pair | Drawn, mm | Lost at worst | Left | Made how | Measure on the first parts |
  |---|---|---|---|---|---|
  | plastic disc to ring, tooth and pads | 0.40 | 0.3 | 0.1 | disc cut from sheet; ring, tooth milled; pads bought or cut | disc flatness when fixed, height of the ring's underside |
  | ball's disc to press plate | 0.40 | 0.2 | 0.2 | both milled | hub diameter, plate's hole, play of the key |
  | ball to the steel bands | 1.10 | 0.4 | 0.7, or 0.45 with a 0.25 sleeve | ball milled; bands bent from bought strip | band position after clamping, at 22° back |
  | ball to bracket | 0.43 | 0.35 | 0.1 | both milled | gap all round with new and with worn linings |
  | coil to plastic disc | 0.45 | 0.4 | 0.05 | coil a bought flexible print; disc from sheet | height of the wound coil, fresh and worn |
  | tooth to ring | 0.50 | 0.2 | 0.3 | both milled | tooth's inner radius, ring's outer radius |
  | hub screws to turn motor | 0.69 | 0.3 | 0.4 | bought | screw head height when tight |
  | balance spring to tilt motor | 0.70 | 0.4 | 0.3 | spring bent; motor bought | spring's shape at both ends of the nod |
  | coil to upper board | 0.70 | 0.4 | 0.3 | both bought prints | board flatness, solder height |
  | ring to turn motor's face | 0.75 | 0.35 | 0.4 | ring and post milled; motor bought | post height, runout of the motor's face, ring's play up and down |

  - **Bands: there's room now.** The groove in the ball over the bands is round and wider, and the slot in its rear edge starts sooner: 1.1 mm at the tightest, over eight nods (before: 0.40, then 0.53). At worst about 0.45 stay beside a sleeve 0.25 thick. The sleeve isn't drawn, and no material is chosen: it has to stand about 100 °C and mustn't tear when the band stretches.
  - **The table above is from before the latest changes** (six strips, wires over the bolt, bands, thin disc). The overlap check has run again with them, see below, the gaps haven't.
  - **Overlap check of the whole neck with the six strips:** 30 positions with the coil as drawn, 18 with all the room it can fill, linings worn, 0.25 mm. **One overlap, in all 30: the coil's outer ends cut into the inner edge of the wire opening in skul's frame,** by about 0.5 mm. skul knows and will try to open it from r 25.7 in the next frame, but can't promise yet that enough wall is left. Otherwise the strips need another way. Nothing else overlaps.
  - **Gaps of the changed parts, at three positions only** (level, and both far corners of nod and turn), with the coil's two ends but without its turns:
    - **Open: the thin disc turns with the head now and has only 0.05 mm to the heads of the hub screws and to the ring's washer,** which stand still. When it was fixed that didn't matter. At worst it rubs on them. Either screws and washer go deeper into the post, or the disc goes lower, where it only has 0.45 to the coil.
    - The SEAT wires that tear pass the wire strips' lower ends at 0.7 mm, in front that's a strip with 48 V. Both stand still there, but the wire needs insulation up to its weak spot.
    - Bands to ball 1.10, coil's ends to the disc's notch 0.50, ball to the coil's inner end 0.85.
  - **Coil and plastic disc may touch.** Both are plastic there, so that's wear, not a short. The bench check has to show how much.

- **Tolerances of the tilt motor in its ball, from an earlier check:** the smallest gap is 1.35 mm, at the balance spring's pin; the motor's corners have 1.7. All errors at their worst add up to about 0.5 mm, likely 0.2: milling, motor outline, screws, bearing play, the ball's split, heat and a hard knock. These are guesses; nobody has measured a motor.
- **The ball is one piece again.** In the r 35 drawing its shell and disc no longer touched. The clash check can't see that, so the script now also checks that the ball hangs together (65 g in aluminium).
- **Getting skul's base off:** its hole (r 31.5) doesn't pass over the ball. It can come down 15.2 mm exactly, about 13.6 with tolerances, at every tilt. skul shortens the front screw posts by 2 mm, so 12 is enough. Split in two halves, it then comes off sideways past ball, strips and chuk, checked with a plain ring in place of skul's real shape. The halves have to be joined round the neck between 12 and 13.6 mm down, and only by pushing them straight together sideways. skul is still working on their stiffness at the rear. **Counts as working only after a try on a printed dummy.**

![Friction ring, cut two ways](mini_ring.png)

**What the drawing changed**
- **The ball itself carries the head.** There's only 1.7 mm between the motor's corners and the ball, so no separate arm can pass. The ball has to be aluminium, not plastic: 1.5 mm thick, 1.0 over the ring. The 2 mm arm is now a disc inside the ball that runs between the two linings.
- **The clamping force stays inside the stub:** linings, pressure plate, wave spring and cap sit on it. The cap sets the friction. 180 to 300 N, depending on the lining.
- **Balance spring:** one flat strip, 1.4 x 2.2 mm, 0.8 of a turn on the motor's other side. About 780 MPa at 38° down.
- **The ball's lower edge** has to end 10° below level in front and 28° behind. Cut off straight, as in the overview pictures, it would hit the bracket.
- **Bracket:** 7075, 2 mm behind the motor. About 2.3 K/W from motor to chuk (estimate). It bends at about 10 N·m sideways, so the mini's break pins must let go well below that. They aren't designed yet.
- The ball has to be split to be assembled. Where isn't decided.

## The wires past the tilt motor
**Round wires don't work. Flat flexible strips fit, but how long they last isn't known.** They bend tighter than the common design rule allows, so B needs a life test before anyone relies on it.

**Why not round wires** (12 of them, 4 of 1.47 mm and 8 of 1.3 mm, 12.6 x 3.15 mm as a bundle)
- Between 20° back and 38° down they need 28 mm of slack. A loop under the motor could only bend to about r 4, less than three times the wire. They'd break early.
- The coil for turning the head has a second problem: **past about 31° down the chest's front edge reaches into it,** by about 3 mm. Earlier checks missed this, because they only looked at the head's outline.
- Through or beside the tilt axis there's no room: ring and bearing on one side, motor output on the other.

**What fits:** two flexible printed strips, 20 mm wide, signals behind the motor and power in front.
- Each runs from the chuk up along the motor, folds over in a U and comes back down along the ball. When the head nods, the fold rolls along by a bit over half the angle, like the cable behind a steering wheel. Nothing slides and no slack is left over: the length stays the same within 0.2 mm.
- For turning the head, the strips stand on edge and wind 1.5 times round the post, 192 mm long and 4.6 mm high, not 8.5. That clears the chest's edge. The outer end sits at -y, beside skul's wire guide. Both ends are cut as an L in the flat strip, so the strip goes up to the guide without a twist or fold. A quarter twist over the 15 to 20 mm there would stretch the edges by 1 to 2 %, too much for copper.
- **No clashes at seven tilt angles, each with the head turned 57° left, straight and 57° right.** The same check with the round coil finds the clash with the chest's edge.
- Copper 0.012 mm thick at the fold. The conductors' widths and heat are under the rules below.
- The strips lie on the motor case, so they get as hot as it does. They need polyimide and a 0.3 mm spacer, which is in the drawing.

**Rules for the strips**
- Copper in the middle of the strip's thickness. No vias, joints or changes of width in the part that moves.
- **A tear must switch the power off before it reaches the 48 V.** SEAT1 runs along one edge and SEAT2 along the other, with GND between them and the 48 V. They stay two separate wires, each through the 12-way plug to its own resistor on nogn's side (nerv). An open SEAT switches off both supplies in hardware, the head's in about 1 ms, the neck motors' in about 5 (nerv, commit `51fb01c0`, calculated, not tested). One open wire of the two is enough, and so is one shorted to GND (nerv).
- **The voltage isn't gone at once:** wait at least 10 seconds before touching the pins (nerv, until measured).
- **The turn motor's supply runs in the same strip,** because that motor sits above the tilt axis. It's a separate supply, nerv's port 6.
- Order across the power strip: SEAT, GND, head's 48 V, head's 48 V, GND, turn motor's 48 V, GND, SEAT. SEAT is outermost, because a strip starts to tear at its edge. **The GND in the middle matters:** if a crushed strip joined the two supplies, the head's would keep feeding the neck motors after an emergency stop (nerv).
- **Heat in the power strip** (estimate, 0.012 mm copper): about 6 °C above its surroundings in normal use. nerv's port 6 lets 5 A through steadily, for both neck motors together. That much through the strip would be 65 °C, too hot at a 75 °C motor. **So the lower board gets a fuse for the turn motor, 1 A,** rated above 60 V DC (nerv agrees), behind the limiter. It was 3 A, but the doubled strips are only 0.5 mm wide in the coil, and 3 A would heat that by about 120 °C. Needs measuring. Copper of 0.018 mm would run cooler (24) but stretches by 0.24 % instead of 0.16.
- Each of the head's two 48 V conductors must carry the full 3 A alone, if the other fails (nogn); the same goes for GND.
- CANH/CANL and T1_P/T1_N each run as a pair. T1 is 100BASE-T1 and needs 100 ohms ±10 % (nogn), which isn't calculated yet: metal lies close behind the strip, and its distance changes as it rolls. If that's too much, the pair gets its own ground layer, which makes the strip stiffer. The turn motor's two CAN wires go in the signal strip.
- The inside of the ball gets an insulating film where the strips run, so a torn strip can't touch metal.
- **The ball needs a known voltage.** Bearings don't conduct reliably, so one trace in the signal strip ties it to the robot's metal frame. The frame is tied to pack minus at one place only, on nerv, through a high resistance (coordinator). So the trace must not touch GND in the strip or at either plug. If 48 V touches the ball, hardly any current flows and nerv sees it.
- **A broken trace goes unnoticed.** Service check: measure from the ball to the frame's metal, under 10 ohms. The head's own metal has to be tied to the frame too, or be fully covered.

**An arc in the coil or the ball could light gas from a failed cell in the head** (skul can't rule out that gas gets there; the 45 mm further down don't cover this place). nerv's current limit never sees an arc across a torn trace, because less current flows, and an open SEAT takes up to 3.3 ms to switch off. **Plan, accepted on paper by coordinator, nerv, skul and audit, not tested, only the coil's six strips are drawn** (`node neck_mini_coil.mjs`):
- **Two strips for everything that carries power,** A and B, in the coil and in the ball. If one tears, its twin carries on, and across the tear there's a fraction of a volt instead of 48. No arc. The torn strip's SEAT edge still switches off. SEAT stays on both edges of every strip, 48 V in the middle.
- **In the coil they're staggered in length** (audit). When it's pulled, SEAT goes first, 14 mm later the A strips, another 14 mm later the B strips. From the post outwards: SEAT, 48 V A, ground A, 48 V B, ground B, signals. So the two 48 V strips never lie side by side.
  - **By formula that fits:** 2.4 turns instead of 1.5, strips 282 to 328 mm long, clean to more than the 67° needed, also with every length 0.5 mm off. The same formula gives today's coil its known 67°. At the head's end the stack is 3 mm deep (r 26.3 to 29.3).
  - **For the arc, SEAT before the B strips counts** (audit): 34 mm, of which nerv needs about 10. While B is whole, a torn A makes no arc. The lengths only say when a strip goes tight, not when it tears, and copper on film stretches first. So:
    - SEAT gets a weak spot that opens as soon as it's tight: a narrow trace with a notch in the film, in the fixed part at one end, where turning doesn't bend it.
    - **Pull test on at least five real strips:** SEAT has to open 12 mm or more before the first power strip tears.
    - The 14 mm only hold if all strips are clamped at the same angle, on the post and on the head. Check when it's drawn.
  - The turn motor's ground gets its own trace beside the head's, so nogn can measure the head's two grounds.
- **In the ball** A runs in front and B behind the motor, beside the signals. Order there: T1 pair, ground trace 1 mm wide, 2 mm gap, power ground, 48 V on the far side (nogn).
- **A dead half has to be noticed and block the next start** (coordinator, skul), also a loose contact or a trace broken in the middle.
  - Head: nogn measures all four wires at `J800` and reports, nerv refuses the start.
  - Turn motor: a check at the coil's outer end sees whether voltage arrives on each of the four halves, which join behind it through diodes. It reports through SEAT2: 1.65 V all good, 1.73 V one half or the check itself dead. nerv reads it standing still, and tests it at every start (nerv's design, not simulated).
  - **Open: the diodes keep braking energy from flowing back.** 0.02 to 0.04 J per stop at 4 rad/s, up to 0.26 J if someone wrenches the head round. So a clamp is needed at the motor. It starts at about 54 V and holds below 58, because the EL05 reports overvoltage at 60 (nerv, from its manual). While the legs brake, port 6 itself reaches 55.6 V, so the clamp's resistor also has to take about 7 J in a fall. The motor's capacitance isn't known.
  - **Faults of the clamp** (nerv's design, on paper only): stuck on, up to 30 W on a tiny board. nerv sees that at every start, as 0.5 to 0.6 A at port 6 before the motors are enabled, and the clamp needs a thermal cut-off that works by itself. The resistor's temperature is watched too and reports "worn". Stuck open, a wrenched head can kill the motor; only a service check finds that, unless nerv adds a test pulse.
  - **The same check covers the ball's trace to the frame:** a weak pull-up on the ball, 1 µA at most, and "worn" if the ball rises (nerv). It needs one more trace in the coil. Damp or dirt can hide a break, so the service check stays.
  - "Worn" doesn't say which part. Whoever repairs it measures all of them.
- **Heat, with one of every pair dead for good** at what nerv lets through (3.9 A for the head, 0.61 A for the turn motor):

  | | air 50 °C, our limit | 75 °C, motor case at its limit | 87 °C, both blowers dead for long |
  |---|---|---|---|
  | coil, copper 0.035 mm | 125 | 156 | 172 |
  | **coil, 0.07 mm** | 83 | 111 | 124 |
  | front strip in the ball, 0.012 mm | 94 | 123 | 137 |
  | back strip, 0.012 mm | 122 | 153 | 168 |
  | **back strip, 0.018 mm** | 94 | 123 | 137 |

  - **Ordinary acrylic glue is rated for about 105 °C** (UL figure for [Pyralux FR](https://www.dupont.com/products/pyralux-fr.html)). **So the strips have to be made without it,** also under the cover film. All-polyimide laminate: DuPont's page for [Pyralux AP](https://www.dupont.com/products/pyralux-ap.html) gives 200 °C, an [older DuPont data sheet](https://www.epectec.com/downloads/DuPont-Pyralux-AP-Data-Sheet.pdf) 180. **I count 180.** That's the bare laminate: cover film and finished strip need their own figure from whoever makes them. The copper itself is no limit at these temperatures.
  - By hand, one face or the outside of the stack giving off 10 W/m²K. Measure it on the bench, in the middle of the stack.
  - **0.018 mm copper stretches by 0.24 % in the ball's fold instead of 0.16.** That has to be in the life test.
- **SEAT wires that tear by travel, before both strips can go:** at the bolt (above), at the turn stop's ring (there already), a new one that opens when the head nods past 25° back or 36° down, 14 mm or more before a strip runs out, and the coil's own short SEAT strip, for a head pulled off the turn motor. All in series.
- **Not covered:** both twins torn at the same moment without any travel, a crushed neck for example.
- **What notices a chafed wire:**
  - at an edge: SEAT, before the 48 V
  - on a face, down to the ball or other metal tied to the frame: nerv measures the frame's voltage and reports after about 0.2 s, then the robot sits down (proposed). The 48 V stays on until then, but hardly any current flows. Blind if the ball's own trace to the frame is broken, so that gets checked too, see above
  - on a face, against GND: nerv's current limit, within microseconds if the contact is hard, up to 0.3 s if it isn't
  - a trace broken in the middle, with SEAT whole: the measurement of each half, see above
- **How long the coil lasts:** the bending is small, the copper stretches by about 0.02 % between both ends of the turn. By that it should reach the 8 million turns of the test. **Rubbing decides, and for that there's no figure.** Until the test is passed it has no stated life.
- **Can the hole in the head's base be sealed? The wires yes, because their outer end doesn't move against the head.** The turning gap is closed by the thin disc over the coil. **It needs no extra height as drawn now:** glass fibre 0.2 with a 0.1 film under it, together as thick as the plastic disc before. The film's hole is 0.1 smaller than the post and makes a soft lip. The disc floats: the post keeps it in the middle, the head only takes it along, and its edge lies on a ledge of the head with soft foam. If the lip wears off, a ring gap of 0.15 is left, about 11 mm² instead of 1,350 for the open hole. **Not drawn: ledge and foam. Not solved: 0.05 mm to the hub screws, see the overlap check above. Not tested: how tight it is, its friction, and its wear.** **It keeps gas inside the head away from the coil, not gas from outside:** the coil's space stays open to the gap round the neck.

**Clamps, and swapping a strip**
- Each strip goes round a 1.5 mm rod at the ball's lower edge. Two M1.6 screws from outside hold the rod.
- At the bottom each strip plugs into a small board on the bracket's foot, at the top into one on the ball. The coil is soldered to the upper board.
- **On paper a strip comes out with the motor in place:** head off at the chuk, base off, both plugs open, rod out, then pull the strip down through its slot. Both ends and the screws can be reached from the side. The pulling out itself isn't checked, only the space it sits in. It gets checked once real connectors are chosen.
- **The coil can't be swapped like that.** For it the turn motor's hub has to come off the ball. The coordinator accepts that if its life test passes with a clear margin. **It has to survive 4 million turns of the head** (guess: 2,000 a day for 5 years), so test to 8 million.
- The connectors are only boxes, 3.7 to 4.7 mm deep and 2 mm high. No part chosen; it has to carry 3.9 A for the head plus the turn motor, at 75 °C.

**How many nods?** No maker's figure for this shape. The fold has r 3.8 mm, the most the space allows, about 25 times the strip's 0.15 mm. Design guides disagree: [one](https://jlcpcb.com/blog/flexible-pcb-bend-radius) asks for 100 times for constant movement, [another](https://resources.altium.com/p/dynamic-flex-vs-static-flex) for about 10. The copper stretches by about 0.16 % at each pass. **Target: 4 million nods** (2,000 a day for 5 years). It needs a life test, and the strip should be a part that can be swapped.

**Not drawn yet:** the clamp for the coil's outer end and a small board there, on skul's spine at -y. skul has 19.9 x 11 x 55 mm for board and plug together, wire bends included.
- **Plan:** the 12-way Micro-Fit header sits right on that board, and nogn's loose half becomes a 43025-1200 with female contacts. With the plug open my pins go dead in hardware, because both SEAT wires run through it (nerv). The 10 seconds from above apply here too.
- **Open: whether it's thin enough.** With a 1.0 mm board there are 10 mm for header, plug and latch, and the solder pins at the back count too. Neither nogn nor I could get at Molex's drawing. Fallback: the same on the +y side, 12.2 mm thick.
- The turn motor's supply and CAN leave from that board too. Not placed yet.

## How hot does it get outside, and with a plate at 85 °C?
- **Plate at 85 °C (rose's worst case):** the head stays up without a time limit **only because the ring holds it.** If the motor held 25° of lean itself, its winding would reach 105 to 116 °C and its case 99, both over our limits. For that the plate may be at most 69 to 80 °C.
- Upright, the head could then only be moving 14 to 25 % of the time. At 75 °C it's 23 to 42 %. **75 °C at our plate is now a limit rose has to meet** (coordinator).
- **The motor's maker allows 50 °C around it at most** (EL05 manual 260713). Our 60 °C is already over that. **Needed at the neck: 45 °C, never above 50.** The fan's fresh air reaches our plate and neck first. rose calculates 40 °C in a 35 °C room with 2 CFM of real flow past the neck, 44 with 1 CFM. No fan or duct is drawn, and **rose can't promise the 75 °C plate yet.** After a dead fan the plate still climbs for 2 to 3 minutes: to 63 to 69 °C if the arm-time rule is kept, to 76 to 99 if it's broken (rose, rough, ±50 % on the rise). So software has to enforce that rule.
- **Outside of the ball, with plate and air at those limits** (rough estimate):

| | limit | as drawn | insulated motor output | and shiny inside |
|---|---|---|---|---|
| normal day: motor 55 °C, room 25 °C | 48 °C | 49 | **43** | 38 |
| worst case: motor 75 °C, room 35 °C | 54 °C, brief touch | 67 | 59 | **52** |

- **So both are needed:** the insulated output and the shiny inside. 2 °C of margin on rough numbers isn't much, **so a test piece has to be measured before the design is final.**
- **60 °C is only safe for about 2.5 seconds** on bare metal; at 10 seconds the limit is about 54 °C, at 1 minute 51, at 10 minutes 48. Read from the curve in [CENELEC Guide 29](https://boss.cenelec.eu/media/Guides/CLC/29_cenelecguide29.pdf), which covers the same question as ISO 13732-1; I haven't seen the ISO's own figures. Paint adds little: from 1 minute on, coated metal has the same limits. **So the worst-case limit is 54 °C, not 60** (coordinator).
- Above the limit the head stops moving and the robot says the neck is hot.

## When a knock is too hard: catch and break bolt
Drawn, not tested. Numbers from `neck_mini_ring.mjs`, strengths are typical values.

**Catch: what still holds the head**
- **Two soft stainless bands** (1.4301, 4 x 0.25 mm) run over the tilt motor, one near each end, and down to the chuk on both sides. In normal use they're loose by about 1 mm.
- When the bolt breaks, the head tips about 3°. **Then the ball rests on the chest's edge, 2 mm away.** The bands are taut from about 1.7° on. If the edge gives way too, the head hangs in the bands, and they stretch and take up the rest of the knock: about 6 J on one side. A 1.65 kg head brings 3.3 J at 2 m/s.
- **Designed for a knock of up to 2 m/s from one side** (coordinator, until the test). **A knock at 3 m/s (7.4 J) and a fall of the whole robot aren't covered.**
- **Straight pull:** they start to stretch at 840 N, almost five times the robot's 18 kg, and tear at 2,000 N or more.
- They go round the bracket. So the head stays on even if the bracket itself breaks.
- **Can they be touched?** Not with the head on: they sit inside the ball and below the chest's edge, behind the gap of about 2 mm. With the head off, yes, on the head's side, and the power is off then. They don't count as the bonding path.
- **They mustn't rub through a strip.** In place there are 5 mm between them. When the head hangs, they can shift against each other further than that. So each band gets rounded edges and an insulating sleeve down its legs. Sleeve not drawn.
- **The battery's lead can't reach bands or chuk** when the bolt breaks, as long as it stays above skul's base plate: battery, ball, motor and bands' upper part all tip together, and the ball lies in between. skul still has to confirm that the lead is held there.
- **Weak spots:** the head then hangs on the motor's output bearing, and I know no figure for how much pull that takes. The stretching needs soft strip, not the usual spring-hard one. The bands and the chuk's own strength need a pull test.
- The robot isn't meant to be used after that. Bolt and bands get replaced.

**Break bolt instead of several pins**
- **One M3 with a thin neck,** 1.1 mm brass, in the middle of a round pad under the foot. A knock from any side tips the foot over the pad's edge and pulls the neck apart. So the direction no longer matters, which was much of the pro pins' spread.
- **Calculated: 6.2 N·m, 5.7 to 6.7 at worst** if all bolts come from one tested batch. **That range counts as shown only once the ball stays clear of the chest up to 6.7** (coordinator), see below. Wanted: 5.0 to 7.6. The bracket stays as it is, near 300 MPa of about 500.
- **Tightened to 60 %, the foot stays shut up to 2.2 g of shaking.** Above that it opens a hair and works the neck. Whether it survives 3 g often enough has to be tested; if not, the neck has to be thicker, and with it the bracket.
- **The ball must not touch the chest's edge before the bolt breaks.** Else the edge takes part of the load. At 6.7 N·m the ball uses 0.55 to 0.91 mm of the gap: bracket 0.29 (computed at 1 mm cubes), the rest from lock and bolt (by hand). Up to 1.0 mm of tolerance comes on top: 0.3 for the printed edge, 0.5 for where the chest shell puts it (rose), 0.2 for chuk and ball (guess).
  - **Needed: 1.9 mm. There were 0.8.** A neck wide enough for that would be about 79 mm, but its front corner would then hit the turning coil at 38° down.
  - **Instead the edge gets hollowed inside round the ball's middle, to r 37.4,** the opening at the top is r 36.4 and the neck 76.8 mm wide (rose and the coordinator agreed; it was r 37 before, which left nothing if the edge also sags). **That gives 2.4 mm: about 0.35 to spare at worst,** with 0.5 mm of sag, which rose takes as the limit until a printed ring has been measured. With the edge as a separate ring on the neck plate, the 0.5 should drop to about 0.2.
  - **Gauge on every assembled neck: 1.2 mm has to fit all the way round,** head level and unloaded. That's the 0.91 plus 0.3 for what the gauge can't see. Less than that, and the edge gets filed or reprinted. Check it again after the neck has run warm.
  - In front the edge's top is 1.5 mm lower. Before, the turning coil passed only 0.5 mm above it at 38° down.
- **After the bolt breaks the head tips about 3° and rests on the very top of the edge,** where it's only 2 mm thick. Just leaning, that's about 17 N, 3 MPa: no problem. It breaks at roughly 100 to 250 N and takes up about 0.1 J, but in a knock of 2 m/s nearly 3 J are left (all rose, by hand). **So the edge doesn't count as holding the head, the bands do.**
  - **Planned with rose: the top becomes a soft ring (TPU) that bends away** instead of breaking, with a hook so it can't fall into the neck. Everything from z 280.5 up is soft, the hard part below gets r 39 inside (rose agreed).
  - **In a 2 m/s knock the ball still reaches that hard part,** after 4.3 mm. The bands have taken 1.3 J by then, so up to 2 J can go into the hard edge and crack it. To stop the head alone, the bands would need 9 mm. The head stays on either way. **So the hard edge becomes its own replaceable ring,** pinned to rose's neck plate instead of being part of the chest shell (rose agreed, not drawn).
  - After such a knock, coil and strips have to be checked too.
- A straight pull breaks it at about 430 N, so lifting the robot by the head slowly (177 N) doesn't.
- **A broken bolt switches both supplies off:** a thin wire of the SEAT loop runs across the joint and tears, like the pro's tear wire. nerv's firmware will also refuse to start until somebody confirms the repair; that isn't written yet. Still not drawn: the two short pins that keep the foot from turning and sliding.
- **Required for the drawing** (coordinator, nerv). nerv needs up to 3.3 ms from an open SEAT to the switch-off signal (planned, so short contact breaks don't end a walk), and counts on these:
  - about 20 mm of slack in the wires from the chuk to the lower board. **Drawn as the room they need, 19.3 mm by calculation** (`neck_mini_contacts.mjs order`): up to 16 wires, 1.5 thick, go out and back once behind the foot at -y. That room stays free over the whole nod. The single wires aren't drawn
  - the SEAT wires across the joint tear before any 48 V wire, within the first 8 mm. The 48 V then has the 12 mm it needs at 3 m/s, 2 of them for tolerances (guess). **Drawn:** SEAT1 on the foot's +x side and SEAT2 on its -x side, each straight across with 2.5 mm free, so whichever way the foot tips, one is pulled. When it has only tipped 3° and rests on the chest's edge, that's 0.76 mm at worst, 30 % of the free length. **Soft copper might just stretch that far, so it has to be hard wire or have a notch. Pull test: at least five pieces, each has to open at 3° of tipping** (audit). Until then a broken bolt only counts as switching off when the head comes right off. If the head comes off, both tear long before 8 mm
  - in the lock one SEAT pin beside the 48 V pins and one opposite, so SEAT opens first whichever way the plates tip. **Drawn** (`mini_contacts.loon`): SEAT1 at r 12.5, 126°, SEAT2 at r 21.5, 300°. SEAT comes before a whole pole, 48 V or ground, in every direction, but only just: 0.84 mm on the far side at least, 0.36 if SEAT is 0.3 mm late (audit had me add the ground pins). At 1 to 3 m/s that's 0.1 to 0.8 ms, **so plates torn apart can still make an arc, and the 45 mm stay necessary.** Single pins can open before SEAT; the twin carries on
    - **SEAT may stand at most 0.48 mm late against the power pins, all errors together,** worn too. With SEAT 0.3 late and power 0.3 early a pole goes first in 28 of 360 directions. **So the limit is 0.3 mm between the highest and the lowest of all pins, against their nominal heights, wear included.** Not ±0.3 for each, that would be too much (audit). Checked at assembly and at every service
    - If one pin of a pole is already dead, the pole can open before SEAT in 40 to 91 directions for each pole. **Only the deeper pin matters there** (1.4 mm: 95°, 140°, 247°, 337°): alone it still opens after SEAT in every direction, also with SEAT 0.3 mm late (audit). So these four matter most in the resistance check, see the contacts below
  - the two pins of each pole at different depths, 0.9 and 1.4 mm (nogn). Drawn
  - power doubled in two strips and SEAT wires that tear by travel, for coil and ball: see the wires' part above
- **If the head is torn off with the power on, an arc at the lock or the bolt stays at least 45 mm from the head's nearest gas opening or cell** (agreed with skul, calculated). The nearest wires above the bolt are 49 mm from the hole in the head's base at worst, the lock's contacts 70. **This only holds if:**
  - the head's cell tunnel is tight and no gas opening points down or at that hole (skul, hart)
  - the head's own 48 V wires are held at its base, because they run closer than that (skul)
  - a tear in the coil or inside the ball makes no arc. **Not met as drawn:** SEAT and 48 V lie less than 0.5 mm apart in the same strip, and nerv needs up to 3.3 ms. There's a plan (power doubled in two strips), not drawn. The 45 mm don't cover an arc there, nor are flying drops of hot metal or a head that tips while tearing off

## Taking the head off for a battery swap
A plan. Only the latch and its lever are drawn (`mini_lock.loon`). Without tools. hart's list (`battery/README.md`, rose#36) puts switching the head off before step 1, and says: don't touch the contacts under the head. **They're flat pads that a finger can reach,** and with one broken part in the head 11 to 12 V from the battery could be on them (nogn, calculated).
1. **Robot sits, arms hanging, motors off, power off at the switch.** Wait 10 seconds.
2. **Turn the head by hand to the neck motor's hard stop,** just past 57°. From there the stop carries the turn into the chuk, so nothing has to be locked or held.
3. **Press the latch with one hand and start turning with the other.** After about 3° the button can be let go, because the lever's tooth then slides on the smooth wall. Turn the rest, up to 45°, with both hands. In the lock it takes about 1 N·m, 1.8 with the springs at their strongest, 3 if the faces run dry (`neck_leaf.mjs`). **Limit: 2.5 N·m,** more is too much for flat hands on the shell (skul). So the faces need grease or a coating. The stop doesn't exist yet, see below.
   - The button sits in a deep hole in the chest's back, at about torso z 245, and pushes a rod about 20 mm long (rose). The rod turns a small lever on the chuk's wall, whose tooth leaves a notch in the head's half. 1.9 mm and 10 N at the rod. The lever also has to open SEAT once the tooth is 1.0 mm out, when it still holds, so a jammed or pressed button switches the neck off at once (planned with rose).
4. **Lift it straight up** with both hands behind the ear holes (skul), about 1.7 kg. Not by the base halves.
5. Turn it over, take off the base halves, swap.

- **The head can't fall when the latch opens:** the claws still hold it for the 45°, and after that the ball stands inside the chest's edge until it's lifted out by more than 45 mm.
- **The neck motor can't open the lock by itself.** It only turns the head against the neck, up to its hard stop, whatever angle it believes it's at. What reaches the lock is the push back when the head speeds up or stops, 6 N·m at most:
  - Normally the lever's tooth holds the lock against that.
  - With the button stuck, SEAT is open and the motors have no power.
  - If that fails too, SEAT opens a second time once the lock has turned a few degrees. The head's swing is then too weak to turn it the rest: about 0.2 J at 6 rad/s against 0.7 J of friction over 40° (estimate).
  - **The mini's pads are drawn now:** SEAT opens after 7.4° of the 45 at the latest, the first power pin after 12.0 at the earliest. So at least 4.5° lie between, 10 ms for a fast hand (450°/s, estimate), and nerv's 3.3 ms are met up to about 1,370°/s. By calculation; nothing measured.

**The lock's contacts, as drawn** (`mini_contacts.loon`, checked by `neck_mini_contacts.mjs`)
- Same pins as the pro, 4 + 4 for power and 8 for signals. No clashes from locked to 45° and lifted off. The pins themselves are drawn seated in every position.
- **Every power pin has a pad and a track of its own, so a dead pin shows.** On the pro the two pins of a pole share one pad, and a dead one hides behind its twin. For separate pads they have to stand further apart: GND at 72° and 95°, 48 V at 140° and 163°. EN moves to 330° (r 21.5), CAN to 220°.
  - **Head:** nogn's measurement of the four wires then covers the lock's pins too.
  - **Neck motors:** the check at the coil's outer end does the same, **but only if the halves stay apart all the way, also where the tilt motor takes its power** on the lower board. So the lower board gets the same as the coil's end (nerv): two diodes for 48 V and two for ground, a check of each half ahead of them that reports through the same SEAT2, and a clamp of its own. One clamp can't serve both motors, because each motor's diodes keep its energy in. Not laid out.
    - **The clamp, as at the turn motor** (nerv): starts at about 54 V, holds below 58, limited to 0.61 A, own fuse 1 A for more than 60 V DC, thermal cut-off or a resistor that opens safely. Each clamp takes the full 7 J of a fall plus its own motor, they don't share it. When the cut-off has tripped, the motor is unprotected until it cools down, so that has to show somehow (open).
    - **Does it fit?** Not flat on the board: diodes, clamp, fuse, 16 wires and a resistor for 7 J need more than its 19 x 19 mm (rough sum). Above the board, below the motor, there may be room for the resistor, about 22 x 8 x 8. To be drawn. Neither resistor nor fuse get smaller to make it fit (nerv); else the dead pin stays on the open list.
    - **What that clamp has to take:** about 0.1 to 0.2 J when the head is stopped from 4 rad/s, if the friction ring didn't help; with the ring it's less. Up to 0.26 J if someone pushes the head through its whole nod at 8 rad/s, 0.39 at 12. By hand, with 7 W of loss in the winding at 1.0 N·m; the motor's own losses in the board aren't in it. Plus what port 6 brings in a fall, as at the turn motor.
    - The ground diodes lift the motor's ground by about half a volt against its CAN. Usual CAN chips take several volts, but which one the EL05 has isn't known. Measure it.
  - Both look at the pins when the robot starts, not while it runs. So the pins' resistance is also on the service list, one by one.
- At the pro's 70° the GND pin's hole would have cut into the bore of the lever's spring.
- While the head is turned off, from about 27°, the SEAT2 pin slides over a T1 pad and the EN pin over SEAT2's. SEAT1 has been open for long by then. No harm: SEAT2 then reads about 3.0 V, which counts as open (nerv), and nogn's EN input is off by itself (nogn). nerv's EN output has 1k in series, so 0.3 mA flows into SEAT2's pad and that's fine (nerv).
- **No 48 V pin touches a signal or ground pad on the way,** and no other pin a 48 V pad. Two 48 V pins pass above flat pads with their tips fully out: the one at 140° over ground at 95° from 40° on, 0.85 mm, and the motor's at 157° over SEAT1's pad from 24 to 39°, 1.35 mm. 0.64 are wanted. That holds only while the head sits straight and no pin is bent or stuck. **On the service list: every tip straight and moving freely.**
- **All contacts on the head's side sit on one round board, 1.6 thick.** It leads them to one window at -y, where the wires come out. The board's tracks aren't laid out; eight of them carry power. **By hand they fit** (`neck_mini_board.mjs`): four layers, the head's four tracks 5.3 mm wide in 0.07 copper, 1.8 to 2.6 mΩ each at 105 °C, under 0.04 W each at 3.9 A. No power in T1's sector on any layer. Not in it yet: signals, the board's fixing, the solder joints' room. The copper stays at 0.07, and the 0.2 mΩ between the two tracks of a pole don't disturb nogn's measurement (nogn). Once it's laid out, nogn gets the figures again, with the narrow spots beside the vias and every via the current goes through. nogn's rules for it:
  - each of the head's four power contacts keeps its own track and wire, 3.9 A for good on each. Width, copper and resistance go to nogn; nerv wants to know if the whole ground path goes over 50 mΩ (about 33 counted so far)
  - T1: both tracks on one layer side by side, same width and gap, lengths within 2 mm, about 100 Ω. Unbroken ground under them that carries no power, joined to GND at the window only. No 48 V or power ground crosses under them. EN and SEAT at least 1 mm away. The two wires twist within 10 mm of the window, 48 V leaves on the far side
  - 48 V to other copper: 0.3 mm under solder mask, 0.5 at bare pads, 0.64 between bare outer tracks, 0.1 inside (0.2 used). Second-hand from IPC-2221C, to be compared with the standard. The raised pads need more to whatever they pass, over the whole turn
- **Strength of the head's half** with board, window and bolt hole, at 6.7 N·m: 105 MPa at the highest, in the sharp corner at the end of one lug, 0.011 mm of give (`neck_mini_plate.mjs`, six directions, 0.5 mm, linear). Aluminium 7075 yields near 500. The value in a sharp corner depends on the grid, and wear and fatigue aren't in it.
- **Not drawn:** what holds the insulating blocks and the boards, the screws to the chest, the wires on the chest's side.
- **Latch and lever, drawn:** `neck_mini_lock.mjs` moves them through 14 positions without a clash (0.1 mm grid), and in four more it checks that the tooth really blocks: 1° either way at rest, and still when it's 1.0 and 1.6 mm out. It lets go at about 1.8, the lever stops at 2.4.
  - Steel tooth, 6 × 3.5 mm, slides straight out in a solid block between two claws. It goes into the round wall of the head's half, not into a lug, where no lug ever passes. So the wall is smooth for the whole 45°, and the block takes the load instead of the lever.
  - At 15 N·m on the latch the tooth sees about 670 N and 83 MPa, the notch wall 96 MPa. At 30 N·m twice that.
  - **It doesn't open by itself in a knock** below about 240 g from the front and 510 g from behind (by hand; tooth 1.7 g, rod with cap and spring 4 g at most, rose's limit, 9.5 N at the rod). From the front it's more if the tooth's weight helps, which play in the lever may prevent. The spring is planned for 10 N at rest and 13 N at most when pressed; rose's button has its own spring for the rest of its travel. The lever's own weight isn't counted, it's nearly balanced on its pin.
  - **Also drawn:** the spring under the lever's other arm, its stop, and the SEAT switch: a pin on the lever pushes a springy strip off its contact by force. It opens at 1.0 mm and stands 1.05 mm open when the tooth lets go at 1.8. **Not drawn:** the wires, and the bevel on the head's half that pushes the tooth aside when the head goes on.
- **Turn motor: planned with the EL05** (coordinator; nothing bought, Cam is being told). The maker's 50 °C around the motor stays the limit in normal use. `mini_ring.loon` still has the larger RS00 body.

| | EL05 | RS00 |
|---|---|---|
| Own friction, from no-load current and torque constant (manuals) | 0.13 N·m | **0.74** |
| So is a 1.0 N·m limit enough? | yes, reserve 1.5 cold | **no,** about 1.1 needed even warm |
| Peak torque | 6 N·m | 14 |
| Size, mass, price | 46 mm, 242 g, $82 | 57 mm, 310 g, $152 |
| Rating of the output bearing | none from the maker | none |

  - **The EL05 has three 4 mm pins on its output,** on r 8.9, sticking out 3 mm (maker's 3D model, checked by skul and me). The turn post and the ball's boss on the tilt motor need holes for them. Neither has them yet, and the clash check doesn't see it, because it draws the motor as a plain cylinder.
  - Its four back M3 are 90° apart on r 19.25, 14.5° clockwise from a front hole, seen from the back of the motor (skul). The model stores the housing upside down, so check that on a real motor.

- **Power limit for the turn motor, on paper** (agreed with the coordinator; no firmware). A hot-swap controller such as TI's LM5069-1 ([datasheet](https://www.ti.com/lit/ds/symlink/lm5069.pdf)): with 0.1 ohm it limits the current to 0.48 to 0.61 A, and after 1.3 to 4.2 ms at the limit (47 nF) it switches off and stays off until port 6 is switched off and on.
  - **What's left then:** a motor that ignores both its limits brings about 0.35 J, with either motor and also when nerv hangs.
  - **Normal use** takes at most about 10 W at the full 1.0 N·m and 3 rad/s with a hot winding, 0.27 A at 36 V. The lowest limit is 1.8 times that. Calculated with 1.36 ohm for each phase, as for the tilt motor; to be measured.
  - **Switching on:** charging 100 uF at the limit would take 10 ms and trip it. So the voltage has to rise slowly, in about 0.1 s. The motor's real capacitance isn't known (nerv's test 7).
  - **A failed limiter:** accepted with a check at every service (coordinator). The fuse stays behind it, now 1 A.
  - **No trip test at power-up** (accepted by the coordinator): it needs more than 0.61 A behind the limiter. The motor would push the head for that, and a test load needs a signal with no spare contact.
  - **Perhaps a warning at power-up, without new parts:** a working limiter waits 24 to 63 ms (47 nF, 4 V, 3 to 8 µA) and then lets the voltage rise in about 0.1 s. If its transistor has failed short, the motor answers on CAN roughly 0.1 s too early, and the first current should be much higher. nerv could see either, to 1 or 2 ms, if port 6 was off long enough before. It would only warn, never block on one odd reading. It finds a shorted transistor, not a wrong limit. Nothing is programmed; the bench decides.
  - **Space:** about 15 x 10 mm by estimate, on a lower board with roughly 19 x 18 mm between its connectors, less the bolt's head. Not laid out.
- **nerv hangs and the motor ignores only its speed limit:** it stays under the power limit. The motor's own CAN timeout (`0x7028`) then has to end it. At 100 ms that hardly helps: 1.5 to 1.9 J, because the head crosses its whole range in about that time. **At 30 ms it's 0.42 J, at 40 ms 0.58.** nerv has taken 30 ms (`0x7028` = 600, `FIRMWARE.md`, 9673b8b6; not programmed yet) and rules out that old commands keep being sent while its program hangs. If the timeout fails too, 1.9 J are left: the ring runs into its solid end and the bolt may break. The bands then hold the head and the wire cuts the power.
- **Turn stop: a soft pad, then a ring that slips** (agreed with the coordinator, drawn in `mini_stop.loon`, moved and checked by `neck_mini_stop.mjs`). It replaces a strap that pushed with up to 31 N·m: with the head nodded down, 62 % of the twist tips the foot, and the break bolt breaks from 5.7 N·m.
  - **Pad:** hard polyurethane at both ends of a steel dog under the motor. It meets a lug at 50.5°, just past nerv's soft stop at 50, and gives by about 7°.
  - **Ring:** slips round the post at 3 to 5 N·m, for 9°. A waved strip of spring steel sets the friction, a tolerance ring as sold for overload couplings. At most 3.1 N·m then reach the foot from it.
  - **Solid end** at 66.5°: two teeth inside the ring. The post's aluminium sees about 290 MPa there at 30 N·m.

| energy at the stop | | ring slips by, at 3 N·m | with a pad gone hard |
|---|---|---|---|
| limp head, robot falls onto its side | 0.28 J | 1.5° | 5.3° |
| motor ignores both limits (power limiter cuts) | 0.35 J | 2.8° | 6.7° |
| nerv hangs, motor ignores its speed limit (CAN timeout cuts) | 0.42 J | 4.2° | 8.0° |
| **most it can take before the solid end** | **0.67 J** | 9° | 0.47 J |

  - **Used stop:** the wire in SEAT2 should break once the ring has slipped 4°. So a limp head in a fall doesn't trip it, unless the pad is hard from cold. The motor faults may stay under 4° too; then the wire doesn't show them. nerv also watches the angle: past 58.5° it reports "check the end stop", past 60° it blocks (planned, not programmed). Smaller slips add up unseen and leave less way in one direction, so the ring's mark is checked at every service.
  - **Way back:** a line on ring and post. Neck off, head turned by hand against the other stop until the lines meet, new wire. That takes 3 to 5 N·m, more than hands on the shell should give (2.5), so it needs a tool. Not drawn.
  - **Not solved:** how a tool reaches the six hub screws past the post; how the ring's washer is held; the wire. **Breakaway torque new, cold, greased and after a long rest has to be measured,** it's often higher than the slipping one.
  - All by hand calculation. The pad's figures are guesses for polyurethane of about 95 Shore A.

  - **When everything fails:** the ring's wire opens SEAT after 4° of slip, with the head at about 61.5°. Port 6 is off 5 ms later (nerv, calculated). At 50 rad/s the head reaches the solid end at 66.5° before that. If it broke through unslowed, it would be at 76° when the power goes. The coil's length only runs out far beyond that, roughly past 140° (by hand), so it isn't torn while it has power. The head can still arrive at the solid end with up to 5 J, and what breaks there isn't known.
  - **The coil at 67°:** by the formula in `mini_ring.loon` it still lies in clean turns there; at 68° they start to press on each other. **The clash check at 67° each way is clear at all seven tilt angles** (0.25 mm grid, `node neck_mini_ring.mjs 0.25 flex -67,67`), with the RS00's larger body as the turn motor and without the turn stop, which is a drawing of its own. The head's shell and base need no extra room at 67° (skul, every 2° of tilt). The real chest shape and the motor's cage aren't checked. Bench: turned to 70° many times.
  - **Not checked:** what 5 N·m while slipping, and more at the solid end, does to the tilt motor's bearing, the break bolt's foot, the bracket and the anti-turn pins.
  - **The motor's top speed:** 430 rpm ±10 %, up to 50 rad/s ([EL05 manual 260713](https://github.com/RobStride/Product_Information), page 10). A stiff stop would see about 90 to 250 N·m there. The bench test measures the real top speed.
  - **The motor's own speed limit works in one mode only:** `limit_spd` (0x7017) in position mode CSP, `run_mode` (0x7005) = 5 (page 48). In operation control mode, the default after every power-on, the manual names no speed limit.
  - **Proposal:** CSP mode, `limit_spd` 3 rad/s, `limit_torque` (0x700B) 1.0 N·m. nerv writes both and reads them back before every enable. Soft stop in firmware at 50°. nerv agrees to CSP (calculated, not measured).
  - **To test:** the manual writes `limit_spd` only after the enable (4.3.4), nerv wants it before. Does the motor accept that, does the value survive the enable, and does the 30 ms CAN timeout (`0x7028` = 600, off by default) work in CSP?
  - **What the head needs, against the 1.0 N·m limit** (estimate): 0.45 N·m warm, **0.68 cold, so a reserve of 1.5.** That's 0.16 for a body leaning 45° sideways, 0.14 for speeding up, 0.13 for the motor's own friction (0.14 A no-load current, manual page 9; 2.5 times that when cold is a guess) and 0.02 to 0.05 for the coil.
  - **nerv's cut above 4 rad/s:** about 12 ms in all if nerv asks the motor every 5 ms (calculated; bus load still to be checked), 22 ms at nerv's normal 10 ms. The motor answers every write with its speed (type 2 frame). 2.2 uF behind nerv's switch, the motors' own capacitors unknown.
  - **The head's inertia:** 0.0014 to 0.0021 kg m² (skul, calculated from parts, balance point 13 to 14 mm behind the axis). The motor's rotor comes on top, 0.0005 to 0.002 seen through the gears (a guess, the maker gives none). Counted here from 0.0019 to 0.0052, the upper end with skul's margin of 1.5 on the head.
- **If a wire in the coil tears,** from wear or after a broken stop, SEAT has to cut both supplies too. **As planned so far it doesn't in every case:** the coil's strips are separate, so one with 48 V could tear while SEAT stays whole.
  - **Laid out on paper** (`neck_mini_strips.mjs`): every SEAT wire passes three times. SEAT1 goes up one edge of the head's 48 V strip, down its other edge, and up again along the GND strip to the plug. SEAT2 does the same with the turn motor's strip and the other edge of the GND strip. So a tear from any edge of these three strips meets SEAT first, also in the GND strip.
  - **Between SEAT and 48 V lies a GND guard. It's tied to GND at its lower end only.** Tied at both ends, the guards would take over the head's current if the GND strip broke, get warm and hide the break.
  - Copper 0.035 mm, 0.12 for SEAT, 0.15 for the guard. It fits in 4.6 mm. The three passes add 3 ohm, which doesn't disturb nerv's reading. SEAT touching a guard switches both ports off. **A broken guard isn't noticed by anyone,** so guards are checked for continuity when the strip is made (nerv).
  - **Not covered:** a wire that breaks inside the strip without a tear from the edge, and the signal strip, which carries no 48 V. The coil isn't drawn with single conductors, no strip maker has looked at it, and no tear has been tested. **So this doesn't count yet.**
- **Unlocking has to go the same way as one of the stops,** locking the other way. Normal looking around can't open the lock, because the latch is a pin in a hole.
- **Button in a fall:** a fall on the back onto a flat floor doesn't press it (rose, by hand). A fall onto a stone or corner could. **Known and accepted** (coordinator): SEAT opens and the neck goes limp, but the turn in the lock keeps the head on. nerv reports the open SEAT as its own reason and refuses to start until a person confirms, also if SEAT closes again. **The robot then sits in a controlled way only if it's still standing with its feet side by side.** From a step, or when it's already falling or lying, nerv only damps (nerv; planned, firmware not written). The button is in SEAT1 and the break bolt in SEAT2, so nerv can say which one is more likely. In a fall forward the rod's weight pushes toward the lever, so its spring presses 10 N already at rest. The lever's own weight has to be checked the same way.
- **To check:** does the head clear chest and shoulders when it stands about 105° to the side? In rose's simple model it does with the arms hanging; skul checks it with the real head.
- **Covers:** skul plans a plastic cage and a ring under the turn motor. My upper board on the ball needs its own cover, because the gap round the ball is 8.8 mm and a child's finger might fit. Neither is drawn.
- **Battery:** the board's lead needs a clip near its plug, or it could reach below the base plate (skul).
- **Fault case, fan in the head stopped** (skul, calculated): the air in the head goes over the 50 °C the motor's maker allows for about 7 minutes in a 30 °C room, 14 in 35 °C (22 at worst), up to 62 °C (67 at worst). The turn motor's case gains 2 to 5 °C and reaches 72 at worst, its winding about 90 against our 100. A closed cage isn't included. The turn motor is an EL05 in this calculation.
- **Turn motor's heat in skul's cage** (35 °C room, fan running; skul's newest cage, 44 % open, by hand). The motor's own board adds 0.86 W:

| | winding makes | case, middle / harsh | winding, middle / harsh |
|---|---|---|---|
| held at 45° lean, 0.31 N·m | 0.6 W | – / 72 °C | – / 79 °C |
| the same, fan stopped | 0.6 W | 72 / 83 | – / 90 |
| limited to 0.4 N·m | 1.0 W | 69 / 80 | 81 / 92 |
| turning without a break, 0.45 N·m | 1.2 W | 74 / 86 | 88 / **100** |

  - At the full 1.0 N·m a blocked head would make 6 W and overheat. **So the limit has to drop when the motor gets hot.** It reports its winding temperature with every answer (type 2 frame). **Required (coordinator): it steps down by itself,** torque and speed first, then holding only, then limp. If the reading is missing, it counts as hot. Agreed with nerv and skul, not programmed:

| Motor's reading | Allowed | Way back |
|---|---|---|
| from 80 °C | 0.4 N·m and 1 rad/s | normal below 70 |
| from 85 | hold only | 0.4 N·m below 81 |
| from 95 | off | hold only below 81 |

  - **Until the bench shows that `limit_torque` can be lowered while the motor is enabled:** slower from 80 °C, hold only from 85, off at 90. The manual doesn't say. The limit then still stands at 1.0 N·m, so from 80 °C the head gives way instead: if the motor reports more than 0.4 N·m in one direction for 0.5 s (guess), its target follows the push, up to the soft stop at 50°. nerv switches that on only after the reported torque and its sign have been checked against a scale.
  - **After every restart** it starts at 0.4 N·m and 1 rad/s. The limit also counts when the tilt sensor is missing. Normal limits come after three fresh readings in a row below 70 °C. nerv writes the limits and the 30 ms CAN timeout and reads them back before every enable; the motor forgets them without power.
  - **In case the sensor sticks,** nerv also estimates the heat from the current, starting at 80 °C. Until that has cooled down, full torque is allowed only for a budget of 3 (N·m)² x s per start: 3 s at 1.0 N·m, 9 K more in the winding, 18 at worst (by hand from the maker's overload table). If the turn and tilt motors both read below 45 °C and within 15 K of each other, and the last long run showed that the reading moves with the load, the estimate starts at the reading instead.
  - **Off means the friction ring doesn't help:** it only holds the nod. The turn is held by the motor's own friction, see below.
  - **The head's battery sets the 85** (skul, by hand): it sits above this motor and takes at most 75 °C at the motor's case in a 35 °C room, 70 is the aim. In the harsh case the motor then alternates between turning and holding every few minutes, with the case at about 73 to 74 °C. **A stopped fan in the harsh case isn't covered:** holding alone gives 83 °C, so there the head shuts down cleanly. skul is looking at a heat shield.
  - nerv tells the head the state and the real angle; if that message is missing, the head counts it as hold only. Off can end in a swing to the stop, which the stop's load case covers: 0.28 J at most. A motor standing still heats one winding 1.4 times as much (manual, page 10), so 0.4 N·m can reach about 100 °C there.
  - **Least open area of the cage: 40 %.** skul's newest has 44, or 40.5 counting only openings with nothing within 5 mm behind them.
  - 0.4 N·m is enough for 45° of lean when warm. The 0.68 is only needed when it's cold.
- **When the head switches off or crashes, both neck motors lose power at once** (nerv, in hardware), also while the robot is still sitting down, 6 to 30 s. The friction ring holds the nod. **The turn is held only by the motor's own friction:** 0.13 N·m by the manual's no-load current holds up to 35° of sideways lean. At a real 0.05 N·m it would be 13°. Beyond that the head swings to its stop, at worst with 0.2 J and 9 to 15 rad/s (by hand, 45° lean, low friction). Accepted by the coordinator, because switching the neck off matters more. **In a fall it can be more: 0.35 J if the robot ends up lying on its side.** nerv only damps then. The stop's pad and ring take that with 2.8° of slip, under the 4° at which the wire should break. With a pad gone hard it's 6.7° and the stop counts as used.
  - **Normal sit** (rose, simulated: 6° sideways at most, 22° forward for good, up to 32°): at the manual's friction the head stays put at every turn. At 0.05 N·m it swings the last bit to its stop if it was already turned far to the side, with less than 0.02 J. That does no harm.
  - **Hitting the ground in a fall isn't covered.** The chest lands at 1.9 to 2.7 m/s (rose). The head's balance point is 14 mm off its axis, so the hit turns it too: up to 0.7 J when it lands flat on the chest with the head turned, 1.0 J at worst (by hand, head free to turn, chest stopped at once; a swing already going comes on top). Pad and ring take 0.67 J at the lowest friction, 0.47 with a pad gone hard. **Accepted as a known limit** (coordinator; the ring doesn't get stronger): after a hard fall the stop may count as used and the bolt may break, the bands hold the head, and nerv blocks the neck until a person has looked. Goes in the manual.
  - The friction with the power off has to be measured.
- **Turn motor's housing:** counts as covered by the plastic head (coordinator), if no finger reaches it with the base off either. Else it gets its own cover. It keeps its trace to the frame, **0.10 ohm at most, to be measured.**

**Spring and ring check at every start.** The head nods slowly down and up with the body upright. Half the sum of the two torques is the load, half the difference is the friction. So the ring doesn't fool the spring check, and the same nod finds a worn ring.

**Fingers under power.** The gap runs from 22 to 3 mm (5 at 30° down). A tilt limit that never closes below 25 mm isn't possible.
- The motor may push 0.4 N·m more than ring and load need, and closes at 30° a second at most. **Then a finger gets 10 N steady and 25 to 35 N at the first touch.**
- **At the neck's edge, front and behind** (`node neck_mini_pinch.mjs`, by hand, nothing measured). The lever to the tilt axis gets short near the end of the nod, so the same torque squeezes harder:

| | gap | lever | first touch, 0.3 N·m over need, 10° a second | same, 0.4 and 30° a second | motor at 2.8 N·m, limit not adapted |
|---|---|---|---|---|---|
| front, 30° down | 5.2 mm | 22 mm | 27 to 29 N | 40 to 48 N | **86 to 114 N** |
| front, 38° down with a 4 x 4 bevel | 5.3 mm | 3 mm | **222 N** | **296 N** | 700 N and more |
| behind, 20° back | 9.5 mm | 33 mm | 19 to 21 N | 30 to 40 N | **58 to 75 N** |

  - **So 38° can't be made harmless, 30° can.** **Decided (coordinator): 30° down for good.** From 15° down and 12° back the motor may push 0.3 N·m more than needed and close at 10° a second at most. nerv does it; with the tilt or motion sensor missing it gives no closing torque. That stays under 50 N, also if the ring's friction is 0.1 N·m lower than the last check said (38 N in front).
  - **Weight and ring alone:** with the spring whole, the ring holds the head at up to 45° of lean, nothing presses. With the spring broken it's 7 N at 45° of lean. Without any friction it would be 30 and 47 N.
  - **A trapped finger isn't freed by switching off:** the ring holds the head. Lifting it takes up to 52 N at the edge, or 9 N at the top of the head. Goes in the manual, and a mark on the head shows where to lift (skul).
  - **What stops the nod mechanically:** At 38° down nothing touches yet: the head's base still passes the chest's soft ring with 2.9 mm. What would touch first beyond 38° hasn't been worked out. **So there's a pin:** 4 mm steel, in the bracket's plate straight below the axis on r 18, standing in a curved slot in the ball's disc. Software stops at 30° down and 20° back, the pin 1.5° later. Checked at 0.05 mm: free at 31.4° and 21.4° back, blocked at 31.7 and 21.7. It has 0.3 mm play to each side, so it doesn't rub and disturb the spring check. At the motor's full 6 N·m it gets about 330 N: 100 MPa in the pin, about 350 at its hole in the 2 mm plate (by hand; 7075 yields near 500). The motor's four screws have to stay clear of it, and a motor running away at full speed isn't covered.
  - Edges a finger can reach get 2 mm radius where possible. The chest's ring takes 1.5 outside and 0.5 inside at most (rose). The hole in the head's base takes 1.0 without a real loss of strength; 2.0 needs a new strength run (skul).
- Bellows or a wider ball don't keep fingers out of the gap, and a damper strong enough has no room.
- This limit depends on tilt and lean. **nerv can do it:** new value every 10 ms, about 20 ms to react, no closing torque if the tilt or motion sensor is missing. Not written yet.
- **Torque limits, agreed with nerv** (proposed in its text, not programmed): ring at most 1.03, motor 0.13, load 0.87 (1.11 with a broken spring), plus 0.4: 2.4 N·m, 2.7 with a broken spring. After a failed check lean ends at 25°, so 2.5 is the most ever needed. **Clamp 2.4 N·m, off at 2.8 for 50 ms, off at 3.0 for 10 ms.** Near the ends nerv works out a lower ceiling, from the ring's friction in the last start check less 0.1 N·m, never more than 0.77. If the motor reads its torque 15 % high, 2.4 already looks like 2.8: bench.
- **The force is only as good as the friction figure.** A ring that lost 0.1 N·m since the last check adds 2.5 N steady. A soft chin edge barely lowers the first touch (22 instead of 25 to 35 N) and nothing after that.
- **What remains:** a spring that breaks during use and hasn't been noticed: 23 N steady, 50 to 56 N at first touch, or 48 to 51 at 20° a second. **It's noticed within the same nod:** at 30° a second the missing torque passes 0.2 N·m at 20° down and 0.29 at 25°, when the gap is still over 8 mm. The motor then stops, about 20 ms later. That makes at most about half a second from 10° down. After that the limit is lowered and it's back at 25 to 35 N. 0.2 N·m as the threshold is a guess until the ring has been measured.

**Heat,** with 60 °C in the chest. nerv asks for that until someone measures it; before, this page used 45. Rough estimate. The motor cuts out at 135 °C winding, our limit for steady use is 100.

| metal path of 15 K/W, motor holding by itself | winding | motor case |
|---|---|---|
| 25° lean, 0.49 N·m | 86 to 98 °C | 81 °C |
| then 45° lean for 30 s | 99 to **140 °C, over the cut-out** | about 82 °C |
| spring broken, upright, 0.57 N·m | 96 to **114 °C, too hot** | 90 °C |

- **So the motor mustn't hold the head at 45° by itself. The ring does it:** when the head stands still, the motor lets go, watches the tilt angle and catches the head if it creeps. Then holding makes no heat at any lean, and only moving does. This works with the 0.9 and 1.4 rings at every tilt, with 0.6 only at the tilts in the table above.
- **At 45° lean** the software counts down 30 s. It ends early and stops moving the head if the motor reads 100 °C, and it doesn't start above 85 °C. With the 0.9 ring "balanced position" just means standing still. How far the motor's reading lags behind the winding isn't known: bench test.
- **Not in any of these figures until 22 December: the motor's own board.** The manual gives up to 18 mA standby draw (page 12), so up to 0.86 W at 48 V, all the time the port is on. At 9 to 15 K/W that's 8 to 13 °C more in the neck. By hand, the head may then move 21 to 52 % of the time instead of 31 to 65 at 0 W of brake heat, 16 to 41 at 1 W, and **5 to 18 % at 3 W.** Standing still at 3 W the case would sit at 89 to 94 °C, **so up to 4 over the 90 for ASA.** **0.86 W for every powered motor is the planning basis** until the bench gives a real number (coordinator). The figures above and in the next point are without it.
- **Air at the neck: 45 °C is the limit to plan with, not 60 any more.** Two blowers, about 3 CFM together, are decided for the first mini (coordinator). In a 35 °C room, walking, rose then gets about 38 °C at the neck, 44 with one blower dead. Both dead: over 50 °C after 1 to 4 minutes, up to about 87 in the end if it kept walking. The robot sits down before that; seated, the chest settles at 50 to 55 °C (rose), still over the motor maker's 50. So both neck motors go off within a few minutes of sitting: head to the middle and level first if nothing speaks against it, else off at once. Asked of nerv, not confirmed.
- **Plate, 35 °C room, 3 CFM** (rose, rough; 5.9 W from the neck with the head moving, 1.9 still): 54 to 70 °C walking, so the 75 holds. **With repeated arm work 64 to 90 °C, so it doesn't hold.** Agreed with rose, to be checked on the bench: arms down once the tilt motor reads 80 °C at rest or 85 with the head moving.
- The heat table above still uses 60 °C, on the safe side while walking. It hasn't been worked out again.
- **Requirement for nerv: its brake board gives off about 1 W at most under our plate, steady.** 3 W isn't allowed with this plastic (coordinator).
- **nerv's brake board under our plate** heats the neck by up to about 7 °C per watt, counted in at our plate. nerv's guess is a few watts. With the 0.9 ring, upright, the head may then be moving 31 to 65 % of the time at 0 W, 26 to 54 % at 1 W, **15 to 31 % at 3 W.** Standing still at 3 W the motor case sits at about 81 °C, under the 90 allowed for ASA, if the ring holds. If the motor held 25° of lean itself, it would be about 102 °C: too hot. So 1 W all the time is fine, 3 W costs half the movement. It also has to leave the wire hole in the plate free, with a way out for the neck wires.
- **B passes at 60 °C only with the ring holding.** That's a new condition.
- **Path:** motor, bracket, head plate, chuk seat, rose's 10 mm milled plate, both side rails. About 15 K/W by my estimate, 9 together with the neck's own surface.

| joint | screws | assumed | K/W |
|---|---|---|---|
| motor to bracket | 4 M3 | 240 mm² pressed together, dry | 2.1 |
| bracket to head plate | 4 M3 | same | 2.1 |
| **chuk seat** | none, three leaf springs | **163 N, 124 to 283 with tolerances** | 1.5, at worst 2.0 |
| chuk to plate | 4 M3 | 240 mm² | 2.1 |
| plate to rails | 2 M4 on each side | 400 mm² | 1.3 |
| metal in between, rails to air | | | 5.8 |

- Screws at about 1,000 N each (M3). Contact value 2,000 W/m²K dry, a cautious guess. At the chuk seat heat flow goes up with force; still based on a guess (2.5 K/W at 100 N), so measure it. Leaf springs: `NECK-LAYOUT.md`. Heat paste on the fixed joints would help.
- **Plastic touching the motor or its mount: ASA.** PolyLite ASA softens at 105 °C (Vicat, [Polymaker](https://cdn.shopify.com/s/files/1/0603/6609/files/PolyLite_ASA_TDS_V5.1.pdf)), so 90 °C is allowed. PETG and PLA aren't.
- **1.1 N·m** is the manual's stall rating (EL05 manual 260713). It doesn't say which plate it was measured on, so each range covers a 70 x 70 and a 150 x 150 mm plate.

## Where the other numbers come from
- **A:** 0.82 N·m steady is "an estimated value for continuous torque, calculated at 20% of stall torque" ([ROBOTIS](https://www.robotis.us/dynamixel-xm430-w350-r/)). Possible but tight: it would hold 25° of lean with a spring, and just about 45° for 30 s. The friction ring would leave it little to move with.
- **Prices, one motor, no shipping:** EL05 and RS00 from OpenELAB, as in `arm/build/ORDER.md`. XM430-W350 from [ROBOTIS](https://www.robotis.us/). Nothing ordered.
- Rod mass and the chest heights of A and C are estimates.
