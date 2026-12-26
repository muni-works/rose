# Overhead support for the mini

**Bow and lugs are dropped (Cam, 2026-12-23). A handle for a hoist replaces them, drawn in [`HANDLE.md`](body/HANDLE.md).**

**There is no valid support right now, so the robot doesn't hang from anything and there is no session.** That holds until the falls and loads are simulated again with the handle's lifting point, and it's made and tested with weights.

- **Outdated:** "Bow and lugs", all pulls, knee heights and strap lengths on this page that were worked out with the bow, and the distances to the head. They stay here only for comparison. The 2,000 N has to be confirmed for the new lifting point.
- **For the handle:** a hoist only, nobody carries the robot by it by hand. The strap must not touch the head, and the second strap should get its own fixing.
- **Still holds:** only one raised arm at a time. It comes from the chest and the waist bearing, not from the lugs.

> **State of 2026-12-23:** hart, gryp and audit no longer exist; the coordinator decides instead. The neck is motors only, without a slipping clutch: **rows with a "free head" come from the old neck.** Joint friction isn't measured on a bench, so the falls without any friction count.

**DO NOT MAKE, DO NOT BUY YET.** This page says what the support has to do. Only the bow and its lugs are drawn; nothing is ordered or tested. All forces are simulated for a **28 kg** robot (it weighs 27.6 by the drawings) with a rigid frame, or worked out by hand.

**In short**
- A frame with a clear 0.8 m around the robot, one fixed point above it, and a **stretchy strap: at most 50 mm of slack for standing, 10 mm while a slow squat moves, none for a held squat.** It was 50 to 100 before; with the taller, narrow body a knee touches at 100.
- **Calculated for one line:** anchor 1.0 m above the lifting points, so about 1.9 m above the floor. The strap from the top of the bow to the anchor is **0.70 m, plus 50 mm of slack: 0.75 m.** The whole line stretches 25 to 50 mm under 100 kg.
- Every single part in the line carries **2,000 N on its own** as its rated load, at the angle it is really pulled. It was 1,650 for 26 kg.
- Slow squats: a **winch with its own brake**, cranked from outside the 1.5 m circle while the robot stands still, **hands empty.** **Nobody ever holds the robot's weight or lets strap out by hand.**
- A second, fixed strap catches the robot if the winch slips.

## 28 kg and the shock of a fall
**The weight alone is 275 N. A fall into the strap pulls up to 1,190 N, more than four times that.** Simulated on 2026-12-23: motors off, no joint friction, with the bow, line stretching 33 mm under 100 kg, 24 falls per row.

| Start | Slack | Highest pull | Highest on one pin | Lowest knee |
|---|---:|---:|---:|---:|
| Standing, mid-step, one leg, turning, pushed at 0.4 m/s | 50 mm | 1,104 N | 766 N | 126 mm |
| Same, one leg or arm dead first, arms down, out or up | 50 mm | **1,187 N** | 1,037 N | 126 mm |
| **Out of real walking at 0.3 m/s,** up to 0.36 m from the middle, half of the runs also pushed | 50 mm | 979 N | 608 N | 142 mm |
| Same, legs lock up instead of going limp | 50 mm | 426 N | 308 N | 171 mm |
| Held squat, knees 64 to 80 degrees, some with a dead leg and arms up | none | 887 N | 596 N | 123 mm |
| same | 10 mm | 961 N | 846 N | 92 mm |
| Moving squat | 10 mm | 782 N | 463 N | 150 mm |
| Standing, mid-step, one leg, pushed: **too much slack** | 100 mm | 1,387 N | 920 N | **62 mm** |
| **Second strap** catches the robot, arms down or up | 300 mm | **1,521 N** | 1,367 N | on the floor |

**The line's stretch counts as much as the slack** (50 mm, pushed):

| Whole line stretches under 100 kg | Highest pull | One pin |
|---|---:|---:|
| 65 mm | 835 N | 511 N |
| **33 mm** | **1,104 N** | 766 N |
| 16 mm | 1,497 N | 1,377 N |
| 10 mm, like a steel cable or chain | **1,945 N, not allowed** | 2,155 N |

- **2,000 N rated** is the second strap's 1,521 N times 1.29 for what the simulation leaves out (a guess). That also covers a first line that stretches only 16 mm.
- **A higher anchor or longer strap** pulls about the same but swings further, so it needs more room and a new check.
- These rows replace the older ones for 26.8 kg below wherever they're higher.

## Slack: one rule for standing, others for squats
**Decided by rose, 2026-12-22. Slack is always measured in the pose the robot is held in.** Simulated only, nothing tested.

| | Slack | Why |
|---|---|---|
| **Standing, mid-step, on one leg** | **at most 50 mm** | lowest knee 119 mm above the floor |
| **Held squat, knees bent up to 80 degrees** | **none: the strap is tight and the load cell shows that it pulls** | lowest knee 95 mm. With 20 mm of slack only 63 |
| **Deeper than 80 degrees** | **never held** | past 90 degrees a knee can come under 60 mm even on a tight strap |

- **Pass mark on paper (audit): in every fall the lowest knee stays 60 mm or more above the floor.**
- **While the robot is moving in a slow sit or squat: at most 10 mm** (23 December, was 50). If a leg motor fails on the way down, 20 mm left a knee at 47 mm; 10 mm kept 62, a tight strap 75 ([`sit/SIT.md`](sit/SIT.md)). Still only as a squat test: own written procedure, dummy head without battery, padded floor.
- **The one exception is the squat at full speed (test 8),** with its own written procedure.
- The second strap is 0.3 m longer and doesn't count as slack.

**Simulated:** narrow body, 26.8 kg, motors off, line stretching 33 mm under 100 kg, lifting points 0.87 m above the floor, anchor 1.0 m above them. **No friction in the joints at all,** which is the worst case here. Floor friction 0.3 to 2, start pose varied slightly each time.

| Start | Slack | Push | Falls | Lowest knee | Highest pull | Touches the floor |
|---|---:|---|---:|---:|---:|---|
| Standing | 50 mm | 0.4 m/s | 48 | 130 mm | 1,072 N | nothing |
| Mid-step | 50 mm | 0.4 m/s | 48 | 119 mm | 1,009 N | nothing |
| On one leg | 50 mm | 0.4 m/s | 48 | 125 mm | 1,089 N | nothing |
| Standing / mid-step / one leg | 60 mm | none | 48 each | 127 / 116 / 117 mm | 1,127 N | nothing |
| Held squat, knees 64 to 80 degrees | strap carries all | none | 48 | 107 mm | 585 N | nothing |
| **same** | **tight, no slack** | none | 48 | **95 mm** | 699 N | nothing |
| same | 10 mm | none | 48 | 83 mm | 734 N | nothing |
| same | 20 mm | none | 48 | 63 mm | 840 N | nothing |
| Held squat, knees 78 to 94 degrees | tight, no slack | none | 48 | **41 mm** | 796 N | nothing |
| same | 20 mm | none | 48 | **8 mm** | 991 N | nothing |
| same | 50 mm | none | 48 | **0** | 1,078 N | **a knee, 6 times** |

**One limb without power, everything else off 50 ms later** (nerv: any instant trip at a limb's port switches everything off, arms included; audit agreed, only in the support). `strapfall.ts` with `ARM` and `DEAD`, 55 cases of 24 falls, with the bow, no joint friction. Arms hanging, both forward 90 degrees, both out 60, both up at 150, and one forward.

| Start | Slack | Lowest knee | Highest pull | Highest on one pin |
|---|---|---:|---:|---:|
| Standing, mid-step, one leg, pushed at 0.4 m/s, a leg or an arm dead first | 50 mm | 111 mm | 1,229 N | 1,217 N |
| Moving squat, 0.9 to 2.7 s in, a leg dead first | 10 mm | 146 mm | 657 N | 453 N |
| Held squat, knees 64 to 80 degrees, a leg dead first | none | 108 mm | 906 N | 781 N |
| same | 10 mm | 99 mm | 967 N | 725 N |

- **Every pose tried passes:** knee over 60, pull and pin under 1,650, so under today's 2,000 too, nothing touches the floor. **So a held squat may be hit by this trip with up to 10 mm of slack.** It's still never dropped on purpose.
- **Not checked: what limp arms hit.** They swing up to 100 degrees back, and arms that hung down swung up to 90 forward. In the model they pass through bow, strap and frame. So the 0.8 m of room round the robot stays a must, and the drop test is filmed from the side.
- With the arms up, one pin gets the most, 1,217 N, and the bow swings to 45 degrees.

**An earlier version of this page allowed 50 mm in every pose, with 68 mm left under the knee. That was wrong for a held squat:** those runs had friction in the joints and started from a moving squat.

At 50 mm the strap tilts against the trunk by up to 22 degrees sideways and 32 front to back; with joint friction, up to 36 front to back.

**When nerv holds a pose** (audit: at most 60 s, then motors off): a person tightens the strap with the winch from outside the 1.5 m until the load cell shows a pull, then switches off. **If nobody comes, the drop is only covered when standing or in mid-step. Nobody lets the robot drop into the support from a held squat.**

**So for every squat and every slow sit one person stands ready at the winch,** outside the 1.5 m, with the load cell's display in view, and does nothing else. The robot can't read the load cell (nerv), so only that person can tell whether the strap is tight. No person there: no squat. **That person also holds the stop button and watches the legs the whole time, and presses at the first leg that gives way, sticks or shakes.** That holds for every drop, squat and walking test. Until nerv can notice a leg motor that still answers but is limp or jammed, nobody else does.

If nobody acts within 60 s, the motors go off anyway, also in a squat (audit). That drop isn't covered: a knee can hit the floor and break something on the robot. Nobody gets hurt, because nobody is within 1.5 m.

### So that the head doesn't hit the straps: a hinged bow instead of a bar
**A spreader bar isn't enough.** With the real head shape, a bar 0.45 m wide leaves about 6 mm. For 50 mm it would have to be 0.9 m wide. The straps would then pull about 50 degrees sideways, with about 2,570 N on one eye, and an M10 eye isn't enough for that.

**Drawn: a stiff bow over the head, like the handle of a bucket.** See "Bow and lugs" below; the points here are what it was drawn to.
- **Hinged on a pin at each shoulder,** 124 mm left and right of the middle. It swings front to back only. The line hangs from its top.
- **At least 50 mm to the head** at every turn and nod and at any swing of the bow, also while it bends under the pull.
- **With a loose line it must never touch the head, also after a drop.** A light spring or elastic holds it up. Its weight and that spring belong in the drawing.
- **It gets a stop at 70 degrees of swing, to the front and back,** strong enough for a fall. In the falls with 0.3 m of slack it swung up to 55. **The bow against the robot's own shoulders and arms** (by hand geometry for an earlier bow; measured angles for this one are under "Bow and lugs"):
  - **Shoulders: free at every swing.** The closest spot is at the pin itself, 6 mm to the arm's stop ring.
  - **Arms: free as long as they hang.** With straight arms up to 105 degrees forward the bow can swing to its stop at 70 with 20 mm to spare. With the elbow bent 90 degrees only up to 50 forward, bent 120 only up to 20.
  - **So for every test in the support: upper arms at most 20 degrees forward, or elbows straight.** Raised or strongly bent arms get hit by the bow. How far limp arms swing up in a fall isn't checked.
- **Each pin alone carries 2,000 N.** A sideways pull adds about 650 N up on one pin and down on the other (by hand).
- **The second strap never hangs from the bow or its pins** (audit). It gets two anchor points of its own on the chest, each good for 2,000 N alone, and only light ties that tear off hold it along the bow. **Whenever the second strap catches the robot, it can lie against the head:** if the bow or a pin breaks, and also if the winch slips or the main line breaks, because the light ties tear then too. Straps straight from the shoulders to the frame don't change that: at 20 degrees of tilt they touch the head too (by hand). **So after every catch by the second strap the head counts as damaged, whatever broke** (audit).
- **Simulated with a bow that is stiff sideways** (305 mm from pins to top, swings front to back, no weight of its own), no joint friction:

| Start | Slack | Falls | Lowest knee | Highest pull | Highest on one pin | Bow swings | Touches the floor |
|---|---:|---:|---:|---:|---:|---:|---|
| Standing, pushed | 50 mm | 48 | 136 mm | 1,057 N | 643 N | 31 degrees | nothing |
| Mid-step, pushed | 50 mm | 48 | 125 mm | 1,016 N | 603 N | 30 | nothing |
| On one leg, pushed | 50 mm | 48 | 132 mm | 1,071 N | **831 N** | 28 | nothing |
| Squat, knees 64 to 80 degrees | tight | 48 | 122 mm | 541 N | 307 N | 18 | nothing |

That's no worse than with the free strap.
- **Open:** what keeps the bow off the head while the line is loose: the simulation always points it at the anchor.

The drawing shows at least 50 mm to the head at every turn and nod, see "Bow and lugs". The test asks for 30.

The strap's stretch is measured: 25 to 50 mm under 100 kg, the whole line.

### What the head does with 0.3 m of slack
**It touches neither the floor nor the frame in any of 288 simulated falls,** plus 48 with the bow. Slack counted from standing, as for the second strap and test 8 below. Pushed at 0.4 m/s from standing, mid-step, one leg and three moments of a moving squat, half of them without joint friction and half with 0.3 to 2 N.m.

| | |
|---|---|
| Head's lowest point | **0.50 m above the floor** |
| Head's outermost point, from the middle | 0.62 m. The frame's free space is 0.8 |
| Knees | on the floor in 177 of 288 |
| Hands | on the floor in 4 |
| Seat | at least 58 mm up |

- **With the free strap the strap lies against the head** in many of them, so that isn't allowed. With the bow it stays 50 mm away or more, and the bow swung 56 degrees at most.
- **The head counts as free to nod between its stops,** 20 down and 19 back, because the old neck's clutch slipped. **From the old neck;** without power the new one may drop to its stops too. 84 falls, with 50 mm, tight and with 0.3 m, repeated with a free head (1.25 kg on 0.26 N.m of friction, by hand from hart): it hits both stops, and the other figures stay the same to within a few mm. Whether the new neck's stops survive that isn't checked.
- **Which head may be on (audit):**
  - **Dummy only, until the bow has passed its test.**
  - After that a real head, **without a battery.**
  - **A battery in it only after one more test:** the strap, with the highest force it can put on the head, doesn't press on the cells, and the head stays on. That force isn't known, the simulation doesn't have it.

### Bow and lugs
**DO NOT MAKE.** Drawn, calculated, and the exported files of both parts match the drawing (2026-12-23). Nothing built or tested. Drawing: [`support_mech.loon`](https://github.com/muni-works/rook/blob/mini-look-locked-2026-12-25/body/loon/mini/support_mech.loon).

| Part | Made from | Weight |
|---|---|---:|
| Lug, one per side, both the same | milled 7075-T6 | 519 g each |
| Bow | cut from 24 mm 7075-T651 plate, 340 mm wide, 329 high | 1,100 g |
| Pin, one per side | hardened steel, 12 mm, about 40 mm long, head outside, split pin inside | about 40 g |

**The head keeps 50 mm at every turn and nod** (checked at 95 degrees each way, 19 back to 20 down; skul's neck now stops at 70 each way, 67 in software). The head file and its lowest axis height, 89 mm above the neck plate, are skul's. The gaps without a pull were measured on both exported files:

| Smallest gap | |
|---|---:|
| Head to bow, upright | 55 mm |
| Head to bow, swung anywhere up to 70 degrees | 53 mm |
| **Same, with 2,000 N on it, 30 degrees to the side:** the bow bends 9 mm, 0.3 mm of play at each foot | **52 mm** |
| Head to lug | 50.4 mm at the expected height of 89.5, 50.0 at the lowest |
| Head to the lug's screw heads, lowest height | 47.1 mm outer pair, 47.3 inner pair (46.8 if its round head is counted as a full cylinder) |
| Neck to lug (outline, neck not final) | 11.5 mm |

- **The first version had only 30 mm.** Its legs stood too close at the bottom. The pins are now 27 mm further out on each side, and the bow is narrower on top. The strap hangs from the same height as before.
- **The lug stands on the neck plate** and is held by four M5x25 from above, which also hold the neck plate. Their tips stop 1.1 mm above the bottom of the 9 mm holes, with 7.9 mm of thread in the uprights:
  - **Outer pair (y 50), the ones that carry:** normal head, class 12.9, no washer.
  - **Inner pair (y 30):** flat button head, 10.9, **always with a 1 mm washer.** Without it the tip reaches the bottom. The flat head keeps the distance to the robot's head; a normal one there would leave 44.6 mm.
- **The foot is 136 mm wide** and its top rises in steps away from the head.
- **The bow swings about the pin** (124 mm to the side, z 363.5) and stops at 70 degrees to the front and back, on the sloped floor of the lug's slot.
- **Inside it's 236 mm wide at the pins and 300 further up, its underside at z 640.** The shackle's hole is 13 mm wide, 297 mm above the pins.
- **The second strap** goes through a 13 mm hole in each lug, not through bow or pins. Under it there are 13 mm of room for a shackle. It shares the lug and its four screws with the bow, though: if a lug comes off, both are gone on that side.
- **Room to the shoulder** (lymb, on the exported files): 5.7 mm to the turning cap at every angle, 6.6 to the shoulder plate, 12.5 between cap and bow. The cap stays within 74.5 mm of the shoulder's axis.
- **Falls,** 17 cases of 24, repeated with the new pins: pull at most 1,242 N at 50 mm of slack, 1,522 N on the second strap with one arm up. One pin gets 973 and 1,303 N. Lowest knee standing 134 mm, mid-step 122.

**Strength at 2,000 N on one lug,** pulled straight up, up to 60 degrees to the front and back, 30 out and 30 in, and four mixed directions. Lowest margin until it bends:

| Lug | Neck plate | Front plate | Rear plate | Deck |
|---:|---:|---:|---:|---:|
| **2.2** | 3.7 | 4.8 | 5.6 | 12 |

All of them 7075-T6. With arms hitting their stops at the same time: [`CHEST.md`](body/CHEST.md), "Together with the strap of the support".

**The lug was redrawn on 23 December.** The first one had 1.0: an earlier sum said 1.7, but with its foot glued to the neck plate. In truth the foot lifts off at its outer edge and hangs on the two outer screws. All figures here now have the foot free to lift, the four screws as parts of their own, and nothing from the tightening counted.

- **The worst case is the bow pulled 30 degrees to the side:** 2,110 N up and 570 N inward on one pin. The lug keeps 2.3 with 1.25 mm blocks and 2.2 with 1 mm blocks; pulled straight up it's 2.7.
- **Left out, as before:** the most stressed 30 mm3, because sharp inside corners read too high in a block model. Leaving out only 8 mm3 gives 1.8 in the worst case. Those spots are the bottom edge of the inner notch and the rims of the outer screw holes; the real part gets rounded there (1 mm).

**The four screws of each lug.** Bow and second strap both hang on them. Worst case as above:

| | Load or limit | Margin |
|---|---:|---:|
| Each of the two outer screws (y 50) | **4.7 kN,** 4.0 pulled straight up | |
| Each of the two inner screws (y 30) | about 0.1 kN | |
| Outer screw, class 12.9, until it stretches | 15.6 kN | **3.3** |
| Same in 10.9 | 13.3 kN | 2.8 |
| Thread in the 7075 upright, 7.9 mm in it, 7.1 counted | 20.6 kN | **4.4** |
| **Thread, tightening and strap together** | 9.0 kN | **2.3** |
| Neck plate straight under the screw heads (M5x18, no lug) | 210 MPa | 2.4 |

- **Outer pair: class 12.9, tightened to 7 N.m, dry.** That's about 7 kN, between 6 and 9 depending on friction. With the strap's pull the screw then has up to 9.0 kN, of 13.8 it's rated for. At the slippery end (9 kN from tightening) it's 10.7, and the thread keeps 1.9. **Inner pair: 4 N.m,** they only hold the foot down.
- **The tightening sum is a beam by hand,** the 4.7 kN comes from the block model. Without tightening the two agree within 17 %, the beam is higher.

- **The chest isn't clamped in this sum, because it isn't in a fall:** arms, head and battery hold back by their weight. The waist takes 75 N.m, a good deal more than the fall simulation showed at the moment of the pull (about 55 when scaled to 2,000 N).
- **The bow:** 6.3 straight up, 4.4 at 22 degrees to the side, 3.6 at 30 degrees. By hand formula, as a frame. Sideways one pin gets up to 2,110 N up, 6 % more than the 2,000 of the other directions. That case is in all figures above.
- **Hands stay away from bow and head while the neck has power.**
- **Keep the 44 mm between the lugs at the back open:** the button that releases the head is reached there.

**The lugs come off when the support isn't needed.** With them on, an arm can't go straight up, even without the bow. First touch, counted from the hanging arm (lymb, 5 degrees taken off already, no gripper):

| Arm goes | Lug alone | Bow upright | Bow swung 35 or 70 degrees |
|---|---:|---:|---:|
| sideways, elbow straight / bent 90 / 120 | 145 / 145 / 145 | 155 / 120 / 105 | 155 / 145 / 110 |
| forward, elbow straight / bent 90 / 120 | 125 / 125 / 120 | 155 / 145 / 110 | 125 / 85 / 75 |
| backward, elbow bent 120 | no touch | no touch | 75 |

- **Off:** one side at a time, because the same screws hold the neck plate. Its four long screws out, lug off, four M5x18 in. Then nothing of it stays on the chest except screw heads, 5 mm high, within 55 mm of the middle.
- **Never put the long screws back in without the lug:** their holes are 9 mm deep, so they would hit the bottom and leave the neck plate loose.
- **The cover gets one flush lid per side** in its slope to the neck, because the screws sit under it. Lid off, lug in, four screws. The lids keep rain out like the rest of the cover. Agreed as the plan (coordinator, 2026-12-23), drawn together with the cover. Cam sees a picture first, lid closed and lid off.
- **Full arm range is never tested in this support,** but seated: step in [`TO-WALKING.md`](TO-WALKING.md), "Testing a raised arm".
- The stricter limits further up stay.

### Test before the first walk
**Not done. Until it's passed, no walk.** It is step 10 of the first tests below. It needs the written procedure and the yes from Cam and the coordinator like every powered run.

- **Robot with a dummy head** of the same size, weight and fixing. Both hands empty, padded floor, nobody within 1.5 m. Load cell in the line, two cameras (front and side), a ruler in the picture.
- **Three poses, held by the motors, then off by the stop button. Nobody pushes.**
- **Hip arms checked for cracks after every single drop.**

| Pose | Drops, in this order |
|---|---|
| Standing | 20 mm once, 50 mm three times, 60 mm once |
| One foot a step forward, both down | 20 mm once, 50 mm three times, 60 mm once |
| Squat, knees at 72 degrees, never past 80 | strap tight four times, 10 mm once |
| The pose where the head came closest to anything | two more with that pose's normal slack: dummy head fully forward, then fully back |

**Every drop has to pass all of this:**

| | Pass |
|---|---|
| Lowest point of both knees | at least 40 mm above the floor |
| Dummy head to line, bow and frame | at least 30 mm |
| Hands, seat | don't touch |
| Pull | at most 1,300 N |
| Compared with the figures below | no knee more than 20 mm lower, no pull more than 15 % higher |
| Afterwards | nothing bent, loose or cracked, strap's stretch unchanged |

**Predicted for 28 kg with the bow, written down before the test.** 24 falls per row and friction, no push.

| Pose | Slack | Lowest knee, with / without joint friction | Highest pull, with / without | **Counts as failed: knee under** | **pull over** |
|---|---:|---:|---:|---:|---:|
| Standing | 20 mm | 165 / 161 mm | 718 / 776 N | **141 mm** | **892 N** |
| Standing | 50 mm | 141 / 139 mm | 994 / 1,070 N | **119 mm** | **1,231 N** |
| Standing | 60 mm | 136 / 133 mm | 1,071 / 1,148 N | **113 mm** | **1,300 N** |
| Step | 20 mm | 153 / 148 mm | 699 / 766 N | **128 mm** | **881 N** |
| Step | 50 mm | 136 / 126 mm | 892 / 937 N | **106 mm** | **1,078 N** |
| Step | 60 mm | 131 / 121 mm | 954 / 1,005 N | **101 mm** | **1,156 N** |
| Squat | tight | 140 / 125 mm | 492 / 558 N | **105 mm** | **642 N** |
| Squat | 10 mm | 130 / 92 mm | 642 / 679 N | **72 mm** | **781 N** |

The limits are 20 mm below the lowest and 15 % above the highest predicted value. Before the test everything is predicted again with the robot's real weight and the line's measured stretch, and the limits count from that. Friction stays unknown, so both columns are kept.

- **Outside those limits the test isn't passed, even if nothing touched:** the simulation is wrong, and all falls run again.
- A knee too low: less slack, then all of it again. The head too close: a wider or higher bow, then all of it again.
- **A pass only counts for this body, this weight, empty hands, this line and this bow.**

## What each part must carry
**2,000 N rated load,** from the table for 28 kg above. The rating must be the maker's, with its usual factor of 5 to breaking, so about 10,000 N.

- **No steel cable, chain or lifting sling on its own.** The stretch has to be measured: 25 to 50 mm under 100 kg, the whole line.
- **No absorber needed** if the line stretches that much.
- **Not in the simulation:** the frame bending, the strap wrapping round the head, a second push, faster walking, a person falling against the robot.
- **Each of the two pins and every single part of the line must carry all of it alone,** because a tilting robot loads one side first.
- **If eye bolts are used anywhere: they lose rating when pulled sideways.** For one maker's metric eye bolts, pulled at 45 degrees, 30 % is left: M10 gives about 1,880 N and M8 about 1,180 N, **neither is enough.** Straight up, M10 is rated about 6,300 N.
- The chest around the pins: checked, see "Bow and lugs".
- **A stiff bow over the head on two pins, one each side,** so that no strap touches the head or neck. See above.

## The frame
- **Floor: flat and level, checked by a person before each session.** The one wording is box 6 in [`../PRE_SESSION.md`](../PRE_SESSION.md). Why: [`sit/SIT.md`](sit/SIT.md).
- **Fixed point about 1.8 m above the floor:** the lifting points are at about 0.8 m, plus 1.0 m of strap. **With the narrow body it's 0.87 m, so about 1.9 m.** A longer strap swings further.
- **0.8 m clear in every direction** from the point below the anchor, at every height. The body swings up to 0.37 m when it falls out of walking, 0.41 on the second strap, and the arms stick out. Anything closer gets padding: 50 mm of foam at least, also on the posts behind and beside.
- **Tipping:** the strap pulls at up to 21 degrees from vertical, so up to about 425 N sideways at the top and 1,110 N down.

| Anchor height | Half the width between the feet | Frame weight needed for a margin of 1.5 |
|---|---|---|
| 1.9 m | **0.8 m** | about 41 kg |
| 1.9 m | 0.6 m | about 93 kg |
| 2.08 m | 0.43 m (about the size of the Unitree G1 frame sold by RobotShop) | about 201 kg |

- This takes the highest pull and the largest swing together, which is too strict. It holds for the narrowest direction, for a robot in the middle.
- **So a bought frame of that size isn't enough as it is:** too narrow, and no load rating was given.
- **Wheels locked or removed.** The first walking stays within **0.25 m** of the middle: further out, the strap's slack is used up. Longer walks need a rail or trolley above, which isn't designed.
- **The stop cable** hangs from the top of the frame with a loop of slack. It must not pull on the robot by its weight or when the robot swings.

## Brace for taking off the head or pulling the battery
**Required (audit, 2026-12-22), not drawn, not built. Until brace and block exist, nobody takes a head off a robot or pulls a battery with the head on.** The robot can't stand upright on the straps with its motors off, and a sitting one can tip at 20 N.

**Order:** robot sits, motors and battery off, brace on, block in, only then the head or the battery.

- **It holds the trunk front, back and sideways.** Both straps stay on.
- **It goes on from the side or back,** without anybody reaching between head, neck and chest.
- **Test before use:** pull at shoulder height in every direction with twice the force that head and battery really need to come out, at least 100 N (audit's own figure). The trunk must not tip or slide.
- **It fits the sitting pose:** trunk 10 to 25 degrees forward, up to 8 sideways, simulated figures plus margin. The block at the head has to fit the same range. **Measure the lean on the real robot before anybody relies on the block.**
- **It may only press on frame metal,** not on skin, neck or arms, and must not cover the battery's face, its gas openings or the stop cable's plug. Where it grips is open.

## Strap and winch
| Device | Verdict |
|---|---|
| **Winch with a brake that holds by itself,** hand-cranked | **Yes.** Rated for 2,000 N on the line. If the hand lets go, it stays where it is |
| Fixed strap | Yes, for standing, walking and as the second line |
| Self-locking fall arrester for people | **No.** The US standard covers users of 59 to 140 kg |
| Automatic climbing belay | **No for now.** Some makers allow 10 to 12 kg and up, but it lowers the robot instead of holding it, and it pulls upward all the time. Only with the maker's written agreement |
| Someone holding a rope | **Never** |

**A slow squat goes in steps.** The lifting points sink 0.23 m in the whole squat. **Steps of 5 mm** (audit; it was six of 40 mm). First measure how exactly the winch really pays out:
1. The robot stands still, **both hands empty** (with something in a hand the circle is 2.5 m from the shoulder). The strap is tight. Crank out 5 mm, from outside the 1.5 m circle.
2. The robot lowers itself until the strap is tight again, 5 mm, and stops.
3. Look at the load cell, then repeat.

While it moves the real slack is at most 10 mm, with every error in it: winch, stretch, how the robot stands. Nobody has to keep pace with the robot. **Never held with the knees past 80 degrees, so these steps end there.** **Deeper than that isn't allowed for now.** A strap that stays tight all the way doesn't help: past 90 degrees a knee came down to the floor in simulated drops, however tight it was ([`sit/SIT.md`](sit/SIT.md)). This is a squat test: own written procedure, dummy head, padded floor.

**If something fails**
- **The winch jams:** the strap goes tight early and carries the robot. The robot must notice the missing weight or be stopped by the button. Nothing falls.
- **The winch slips or its line breaks:** the second strap catches the robot. It's fixed to its own point on the frame and set 0.3 m longer than the standing height needs, so the robot can sit fully but not fall over. Knees and hands can then touch: padded floor.
- **Power fails in mid-squat:** with at most 10 mm of slack the lowest knee was 150 mm in 144 simulated falls out of a healthy moving squat, no joint friction, and 62 mm after a leg motor had failed. Still padded floor and dummy head.

## Does the strap help too much?
A squat only counts if the robot did it alone. **Load cell in the line, recorded with the motor data.**
- Any pull above **5 N** at any moment (2 % of the weight): the run counts as helped, not as passed. 5 N is a guess at what a cell in this size can resolve.
- Any pull at the end means the robot isn't sitting. At the end the strap must hang visibly loose.

## Order of the first tests
Each step only after the one before has passed.
1. **Support alone.** Hang 205 kg for 10 minutes: nothing bends. Take 95 kg off, then pull sideways at the anchor with 425 N in the narrow direction while the other 110 kg hang: no foot lifts.
2. **Drop 28 kg** through 100 mm of slack, five times. Pull at most 1,850 N each time. Worked out by hand: about 1,590 N if the line stretches 33 mm under 100 kg, about 2,640 N if only 10. A dead weight is harder on the strap than the robot.
3. **Stop button on its cable** tested, as in [`BENCH.md`](BENCH.md), section 8.
4. **Robot hanging, motors off.** Lift it 50 mm, turn it, let it swing gently. Nothing hits the frame, no wire goes tight, no joint is forced past its stop. **Not simulated:** what the limp legs do to their end stops.
5. **Standing, 20 mm of slack.** Motors on, then off by the button. This is the first drop of step 10 as well, if everything there is recorded.
6. **Slow squats in steps, with most of the weight on the strap.** This needs a soft spring in the line, about 2 kN/m: 180 N then stretches it 90 mm, so the load doesn't jump at every millimetre. The fixed second strap stays beside it.
7. The same with half the weight, then a quarter, then with steps of 5 mm.
8. **Powered squat at full speed,** loose strap, 0.3 m of slack, padded floor, dummy head, own written procedure.
9. **Squat with the power cut at the end,** as the last step. Only after 6 to 8 have passed, several times each. Dummy head, own written procedure.
10. **Drop test before the first walk,** above.
11. **Walking on the strap.** Falls out of real walking are simulated now (`walk/rope.ts`, table above). It still needs its own written procedure and the yes from Cam and the coordinator. Until then: not allowed.

After every fall or drop into the strap: check pins, bow, strap and frame, and look for cracks in the hip arms. Replace the strap if its stretch has changed.

## Still open
- Which frame, winch, strap and load cell. Nothing is chosen or priced.
- The spring or elastic that holds the bow up, and the light ties of the second strap.
- The lids in the cover over the lugs' screws, once the cover is drawn.
- A frame that bends: it probably softens the pull but swings longer.
- Falls while someone stands inside the circle. Nobody does while the motors have power.

## Sources
- [ANSI/ASSP Z359.14 questions, MSC](https://www.mscdirect.com/betterMRO/safety/faqs-ansiassp-z35914-2021-safety-requirements-self-retracting-devices-personal-fall-arrest): users of 130 to 310 lb
- [TRUBLUE iQ+](https://headrushtech.com/trublue-iq-plus-auto-belay) and [Perfect Descent](https://perfectdescent.com/?p=2294): smallest user, lowering speed
- [Crosby catalog, p. 417](https://www.thecrosbygroup.com/wp-content/uploads/catalog/2022/en-US/417.pdf) and [lifting point warnings](https://kitocrosby.com/wp-content/uploads/2025/08/17_Warnings-Applications_403_Lifting-Points.pdf): eye bolt ratings and angles
- [Unitree G1 frame, RobotShop](https://www.robotshop.com/products/unitree-g1-gantry-support): size
