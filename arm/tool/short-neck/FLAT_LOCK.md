# Flat lock for neck 2a
**Not a drawing to build from. Do not make.** Nominal sizes, no tolerances. The inside is now drawn in 3D (`flat_lock.loon`), the neck's and disc's outside comes from skul. It will replace `lock_and_catch.loon`. The section below is the older rough sketch.

![The inside on robot and desk, cut from side to side and through the latch](flat_lock.png)

The picture is cut from the exported meshes (`flat_lock_picture.mjs`).

## Drawn in 3D and checked for clashes
`flat_lock.mjs`, 45 cases on a 0.2 mm grid: standing still on robot and desk, latch pressed, leaning up to 15.3 degrees in five directions, head looking to both sides up to its stops, turn motor 0.8 mm longer and shorter, turning out, lifting off, and whether latch and bolt really block. **No clashes, with one exception that's allowed:** if everything leans toward the latch in a hard fall, the latch's step presses on the bolt. The bolt bends and gets swapped afterwards.
- **It only shows overlaps, not how much air is left.** Anything smaller than the grid can be missed.
- **The latch is straight back now,** in line with the desk's USB-C (Cam), on the robot too, because it's the same head. Lugs, contacts, switches, bolt and coil turned along by 45 degrees, nothing changed between them. `lock_layout.mjs` still counts in the old angles, only the distances matter there. The older sketches show it at the back right. rose checks notch and screws.
- **Changed from the sketch:** the latch's tab is 11.2 mm wide instead of 12, its tongue has a narrower finger in to r 17.7 under switch A, and the post of switch B stands at r 11.6.
- **Not drawn:** threads, wires, coil winding, the springs' pockets, two springs under the latch, the joint between motor and neck, the turning sensor, the turning stops' rubber.
- **Turning stops,** at 95 degrees to each side (rose needs 90): a block hanging in the neck at the back, two noses on the hub. They have to take what the hands give when the head goes on, planned for about 20 Nm. By hand that's about 690 N on a nose, 216 MPa at its root, so plenty in 17-4PH. How the 1 mm sleeve carries it isn't calculated. They sit on the head's side of the clutch, so clutch and gears don't feel that.
- **Slip clutch for turning,** above the turn motor: a disc on the motor's output between two linings, r 15.6 to 21, pressed by a wave spring. 0.45 Nm nominal, never over 0.63. **7.3 mm more height, its lid now ends 48.7 mm above the surface.** The nod axis is at 74 and the nod motor's case ends at 51 (skul). With a holder of 1 mm and 0.2 mm of air under the motor 1.1 mm are left, **0.65 at worst** (lid 0.1, axis 0.15, motor 0.1, holder 0.1, all guesses). So the neck doesn't get taller.
  - **The disc isn't screwed on, it slides on the motor's three drive pins** (4 mm, on r 9.5). The motor is 44 +-0.5 mm long by the maker's drawing, with our own parts the face can sit 0.8 higher or lower at worst. Screwed on, the clutch's spring would pull at the motor's shaft. At worst 1.05 mm of pin stay in the disc, about 22 N on each, and 0.1 mm of air to the lower ring.
  - The lining has to stay free of oil and grease.
- **The head's cables** can't be coiled above the motor any more. Planned: flat strips in the ring under the stops, about 3.8 mm high, all round except at the plug, then up along the neck's wall. In the drawing that's only a kept space. How often the strips survive bending isn't known.

![Rough section: desk, robot, hard fall](flat_lock_section.png)

**Basis (coordinator, 22 December 2026):** disc 22 mm, neck stands on the chest's skin, 0 mm sunk, skin's hole 84 mm. Lock and catch ring at most 40 mm below the plate's top (rose).

**Newer than the sketch (rose):** the neck plate goes 14 mm lower. With the larger bearing its top is 19.5 mm below the skin's top, right under the lip. Lock, lip, skin and shoulder motors keep their places. Depths on this page still count from the old plate, 4.5 mm below the skin's top.
- The lip becomes a ring of its own that stands on the plate, screwed on from above, with a gap for the latch. See "Lip ring".
- **New depth limit, from the skin's top: about 46 mm, 44 are used.** The plate's hole sets it. The 40 mm below counted from the old plate.
- The flange swings through the plate's 80 mm hole with 1.4 mm of air, about 1.9 if it gets 0.5 mm smaller.
- The latch needs a notch only in the skin, not in the plate.
- The neck's foot stays at 75 mm across. At 77 only 0.15 mm would be left to the skin in a hard fall.

**It fits, and neither wires nor latch change the neck's shape.**

| | Result |
|---|---|
| Depth below the plate's top | 38.5 mm with a flange of 3 mm |
| Hard fall, 15.3 degrees | 8.4 mm to the shoulder motors (simple outline), 3.3 to the plate, 1.5 to the skin |
| Leaning point | 6 mm below the plate's top, 35.7 to the side |

## Wires past turning and nod: tight
By hand, not drawn. On the desk 12 have to get past the turning (supply, CC1 and CC2, A, B, turn motor, motors' data line, 2 each) and 20 through the nod (nod motor 2 and later the turning sensor 6 on top). The nod sensor's board sits on the head's side.
- **Turning is the bottleneck.** Flat strips in a rolling loop in the ring under the stops, 8.3 wide, about 3 high. The plug blocks the ring in front, so no winding round several times. About seven strips, four of them only for a supply of 5 A. The bend is then about 3 mm in radius. **It fits, whether it lasts isn't known.** Under about 3 A two strips go away.
- **Nod:** two channels in front, beside the springs, about 6 x 5 mm each. Behind it the coil is in the way. About 18 mm of slack over the whole nod, under the fan, where 4.8 mm are free (skul keeps them free). The holder's feet still need channels.
- **Current:** 2.3 A normally, 2.9 at worst for the computer, 0.42 at most for the motors (nogn and hart, calculated). Laid out for 3 A for good, both at their worst come to 3.0 to 3.1. **Without danger, no time limit: 3.8 A** (program fault). In a short the charger can give 5 A, audit decides what the wires have to take. So two variants: five strips, and seven for 5 A.
- **Plus and ground never lie on each other** (skul). Order in the stack from inside the bend to outside: plus, a blank strip, the thin lines and the motor's, a blank strip, ground. Then plus never faces the steel walls either, only ground does. Insulation that doesn't keep burning.

**Test for the strips' life (draft, needs the coordinator's yes, nothing gets bought or printed yet)**
1. The real strips in a ring with the real sizes: 8.3 wide, 3.2 high, the plug's block in front. Once with seven strips, once with five.
2. Turned from stop to stop, 190 degrees, at 20 degrees per second. There and back takes 19 seconds, so about 4,500 a day.
3. 3 A flow, and once 3.8 A until the temperature stays level. They come from a supply with a current limit. Nobody has to be near, it switches off by itself at the first fault or above 60 degrees at the strips.
4. Every line's resistance is recorded all the time. **So is the insulation between plus and every other line, and between plus and the steel.** **Stop at the first jump, or 10 % above the start** (my suggestion). Also stop as soon as the insulation drops noticeably.
5. Afterwards look at every strip in the bend: cracks, rubbed spots, creases.
6. **How many turns: all guessed** (rose), for 3,600 hours, so 4 hours a day, 300 days a year, 3 years. There and back each, at 20 degrees per second without a pause:

   | Movement | In 3,600 hours | Days on the test |
   |---|---:|---:|
   | small, about 15 degrees round the middle | 1,100,000 | 19 |
   | medium, 45 degrees | 110,000 | 6 |
   | from stop to stop, 190 degrees | 22,000 | 5 |

   - **Step 1, for the first robot (300 hours), with a factor of 2:** 180,000 small, 18,000 medium, 3,600 full. About 5 days.
   - **Step 2, the desk head:** first the full ones with a factor of 2, about 10 days. Then two weeks of small ones, about 800,000, which covers about 2,700 hours without any factor. The medium ones after that.
   - **Not in it:** trembling while the head holds still. Has to be measured once a motor runs. skul may have a better figure for how lively the head is.
7. If it fails: a wider ring or less turning, not more strips. skul decides on that first.

## Wires past the bearing: fits
- They go inside the bearing, through slots in its 1.8 mm seat. With the motor's gap that's 2 mm of depth, enough for round wires up to about 1.6 mm outside. No flat strip needed there.
- From the plug they run round beside it, above the bearing, and then into the slots.
- Further up, beside the motor, only 1.2 mm are left. The head's wires stay flat strips there, as planned.
- **Open:** whether the plug's wires can turn within r 33. That needs the real plug.

## Latch: fits
- One piece that slides straight down by 2.2 mm. Its tongue stands beside a lug, its tab comes up at r 38.5 to 41.5, right beside the foot, 12 mm wide.
- **Gap in the lip: 16 mm wide instead of 22,** almost through its full height.
- **Notch in the skin at that spot: out to r 45.5, 16 mm wide,** because the tab leans out to r 44.1.

## Strength in a hard fall
80 Nm, one of three lugs not carrying, straight pull on top. 17-4PH, 1,000 MPa.

| | Stress | Factor |
|---|---:|---:|
| Lug | 197 MPa | 5.1 |
| Claw | 241 | 4.2 |
| Flange, 3 mm | 276 | 3.6 |
| Shoulder on the lip, at the latch's gap | 192 | 5.2 |
| **Torso's wall beside the lugs, 2 mm, if it bends alone** | **784** | **1.3** |
| **Tube at the flange, 1.8 mm, if it bends alone** | **767** | **1.3** |

**The last two are too thin if they bend alone.** The rings beside them help, by how much isn't known. If they take half, the tube has 2.6. Plan: wall 2.4 mm with the lugs another 0.4 mm inwards, and a thicker foot on the tube at the flange. Both grow inwards, not outwards. To be calculated properly on the finished part.

## Bearing: a second one instead of a backup edge
- **A backup edge under the bearing would come too late:** the balls are overloaded before a gap of 0.2 mm closes. It would also cost 2 mm of height.
- **Better: a slide ring at the upper end of the motor's sleeve,** 1 mm thick, about 37 mm above the ball bearing. The two share the tilting, and it costs no height.
- By hand the ball bearing then gets about 3,000 N, the slide ring about 12 MPa. **The 50 x 62 x 6 bearing in the sketch isn't enough:**

| Bearing | Static rating, from sellers' pages | Alone | With slide ring |
|---|---:|---:|---:|
| 50 x 62 x 6 (6710) | [2.7 kN](https://loyal.sg/product/s10246/988-61710-2RS.html) | 0.8 | 0.9 |
| **50 x 65 x 7 (61810-2RS1)** | [6.8 kN](https://uk.rs-online.com/web/p/ball-bearings/2076972) | 2.1 | **2.3** |

- **So 50 x 65 x 7.** It still fits within r 35 and needs 1 mm more height. If the lock sits 1 mm deeper, 39.5 mm on the robot, the neck stays as high as planned. The sketch still shows the smaller one, the section was repeated with the larger one and stays clear.
- Another version of that bearing (2RZ) is listed with only 4.15 kN. The maker's own sheet has to settle it.
- If the ball bearing gives way, slide ring and seat still hold the neck roughly in place, but not against being pulled off. That needs an edge of its own, not placed yet.
- **The motor's shaft may only turn the neck, not hold it.** So it needs a joint with some play. Otherwise its own bearing takes the fall first.

## Lip ring on rose's plate
17-4PH, stands on the plate's top, 19.5 mm below the skin's top. By hand (`lip_ring.mjs`), one side taking 2,000 N: about 1,200 from the leaning, 800 from the straight pull.

| | |
|---|---|
| Ring | r 30.7 to 35.7, 8 mm high |
| Edge that stands on the plate | out to r 52, **4 mm thick,** factor about 3.2. 3 mm would only have 1.8 |
| Gap for the latch | 16 mm wide, straight back |
| Screws | **12 x M5, class 8.8 or better, at r 47** (rose), heads at most 3 mm high, at most 2 mm out at the plate's underside. The first ones 17.5 degrees to each side of the gap's middle, then every 29.5 |
| Load on the worst screw | about 4,000 N, because the edge levers on it. Factor about 2 for the screw, 3 for 8 mm of thread in 6061 |
| rose's plate | holds it on paper, factor about 2.5 in 6061. Stress peaks at holes and the arms pulling at the same time aren't in it |

12 x M4 would only have 1.3.

## Ideas for the last three parts, not checked in the section
- **Two switches that feel the neck:** in the middle under the motor, between the contacts. They take about 12 % of the area there. A post on the torso's half presses them in the last bit of the turn.
- **Bolt:** it no longer goes into the head's half, it slides sideways under the latch's tab. While the pads are live the latch can't be pressed. Its coil lies beside the latch, in the disc on the desk and between plate and skin on the robot, where there are about 12 mm above the lip ring's edge. A jammed bolt could then be reached from above. **The catch:** if the latch itself breaks, the bolt no longer holds anything. See "Conditions for the bolt".
- **Edge against pulling off:** the slide ring gets put in from above and held by a retaining ring, and the neck's wall has a small step under it. The straight pull of about 800 N is held by the ball bearing anyway, the step only counts if that breaks. No extra height.

## Conditions for the bolt (audit)
audit says yes for the first robot on the bench, and looks at it again before it walks free. nerv has said yes too.
1. **A latch that isn't fully up gets noticed.** Switch A feels the latch's tongue, switch B the last bit of the turn. If either is missing: no 48 V on the pads and no start. While running, the head's power goes and the nod stops. Possible on paper: the tongue reaches through a notch in the head's hub.
2. **Without the latch the head doesn't turn out by itself: at least 4 Nm,** measured with the latch taken out, on the worn and greased lock after at least 500 swaps. With one of three springs removed still 2 Nm. A runaway motor isn't counted, because switch A cuts its power. Three flat springs that snap into notches in the head's hub (audit agrees), see "Side by side". No broken piece may jam the lock or reach the contacts, and service checks and replaces them.
3. **At least 20 ms from switch B opening until the first power contact parts,** with switch A stuck closed, at the fastest turn by hand. The power pads run on for 26 degrees for that, see "Side by side". To measure: how fast people really turn it, and how long the pads take to go dead on both halves. It only holds for turning, so the lock has to prevent pulling off or tipping.
   - nerv reads A and B separately. At every swap both have to open, A before B, otherwise no start until a person has looked at it. A new or unknown head, or 10 starts without seeing both open: one press and turn with the ports off.
   - While turning, no contact may slide over a neighbour with a different voltage. Holds on paper, see "Side by side".
   - **The 20 ms mean no current,** that takes 5 ms at most (nerv, by hand). **Voltage:** below 10 V before the head can be lifted off, after 1 s at most (audit). By hand, port 5 takes about 0.1 s to get below 10 V on both halves, about 0.3 s if both of nogn's switches are shorted. Port 6 has next to nothing on the head's pads while nogn's switch is open (not drawn yet). If that one is shorted, the motors' capacitors stay on the pads, about 0.5 J, for an unknown time. nogn's resistor has to empty them to under 10 V within about 10 s in that case, and nogn's start test has to find the shorted switch at every start (audit).
   - **The bolt follows the voltage at the pads, never a fixed time.** A shorted switch then only keeps the lock locked longer.
   - A on `SEAT1`, B on `SEAT2` with the tear wire for a hard fall in series. Both only open their wire, never to ground.
4. **Service list:** press the latch with voltage on the pads, it must not move.

If 5 Nm turn out too low after wear, a deeper notch or thicker lugs come first (audit). If 2 can't be done at all, the bolt has to hold the lock itself, and that's a question for Cam.

## Desk base, simple (Cam, 23 December 2026)
Only a base for the head: the lock's lower half, the latch, the contacts, and wires to the USB-C. No other board, no bolt, no coil. audit's yes to the electronics is still open. Disc 24 mm high.
- **Wires:** from under the contact board straight back, on the floor at -22 under the latch. With the latch pressed 4.4 mm of height stay free there, 12 wide. Drawn, clear.
- **Switches A and B stay,** they sit in the head's half and only feel latch and turn. On the desk the head itself has to read them.
- **Pressing the latch is meant to be the fast stop** (audit, skul): A opens before anything turns and cuts the motors, nothing else. The computer stays on. **Until someone builds the part that cuts the motors, it isn't a stop.** One hand, at most 15 N, also while the head moves.
- **Taking the head off isn't a fast stop.** One hand holds the base, its thumb presses the latch, the other turns the head. First freely to the stop, 95 degrees when it looks straight ahead, 190 at worst, then 45 more. The latch only has to be pressed at the start, then the hub's ring holds it down. Putting the head on needs no press.
- **Weaker flat springs in the desk's half: about 2 Nm** (audit, skul). 0.45 mm thick, 3.6 high, by hand 2.2 Nm, 1.5 with one missing, 1.6 and 1.1 with the notch worn by 0.1 mm. **Limits, latch taken out, worn and greased after 500 swaps: at least 1.5 Nm with all three, at least 1.0 with one removed, at most 3 by hand.** And 1.0 has to stay at least 1.5 times above what the finished turning clutch really passes on. The robot keeps 4 and 2 Nm.
- **The two lower halves can't be mixed up** (audit): the robot's has a tube 26 mm longer that doesn't fit over the desk's floor. The desk's has no flange, so nothing can hold it on a robot. The springs differ too: the desk's are higher than the robot's pocket, the robot's thicker than the desk's. Pockets still have to be drawn that way, both halves get a stamped mark as well.
- **Lifting everything by the head** (audit): 100 N straight up and 3 Nm of turning at once, nothing lets go. The latch's tongue takes that easily by hand (about 130 N). **What keeps the neck on:** a snap ring in the lock's sleeve, over the slide ring. Pulled up, the neck's step takes the slide ring along until it sits against the snap ring, after about 0.4 mm of play. So the bearing's fit doesn't have to hold it. It goes in from above, before the clutch. The groove takes 100 N easily by hand. Whether the plastic slide ring takes a hard pull isn't calculated, nor the screws of the nod joint above it.
- **13 contacts instead of 11:** two new ones at r 19.7 for the USB-C's wake-up lines, CC1 and CC2. They fit, 1.2 mm to the power pads, 0.9 to the ledge. The robot's board has no pads there, so none of its voltage gets onto them. Only the head's power pair and these two are used on the desk (nogn).
  - **They part at 6.5 degrees, the power pads at 26.** The head's board needs 10 ms in between to stop drawing current. With 1.5 degrees lost on each side: 19 ms at 15 rad/s, and 10 ms up to 29 rad/s. If the head jumps out by itself with 3 Nm it's 16 ms, with 7 Nm just 10. By hand, head's inertia guessed at 0.004 kg m2, without friction and the hand's weight. Has to be measured.
  - **If one wake-up line sticks or is bridged, nobody notices.** Proposal: the head also stops drawing current when switch B opens.
  - The power pads may still carry up to 20 V when they part, without current from the computer.
  - Up to 5 A at 20 V. No pin is chosen, so not shown, tested with one contact of a pair missing.
- **Held from below:** four M3 with spacers at r 25.4, at 45 degrees to the latch, pull the lower half onto its shoulder. Drawn as posts.
- **Water:** the floor at -22 is the lowest spot, the board's lower edge 2.6 above it, the pads 4.2. Two drains, 6 wide and 2 high, run on the steel plate to the outside, one in front from 25 mm on, one back from the wires' channel (skul). Solder joints under the board have to be sealed. nogn reads more than about 100 ohms at A as open.

## Side by side: contacts, springs, latch
By hand and with `lock_layout.mjs`, angles only, no tolerances. **They fit.**
- **Clutches get set one by one** (hart agrees): after running in, with thin shims, nod to 0.30 to 0.36 Nm, turning to 0.36 to 0.42. The slip test only runs with the motor at 40 degrees or less (audit). Whether they stay there with wear and heat only the bench shows.
- **Port 5's contacts and wires have to take 4.3 A for good** with one contact of a pair missing (nerv, audit agrees). Neither pins nor wires are chosen, so not shown above 3 A. Tested after the 500 swaps.
- **Contacts:** 11 connections on three rings (r 16, 11.5, 7), the four power ones doubled. Each pin only leaves its own pad, at least 1.0 mm stays to other nets. **The power pads run on for 26 degrees** (audit asked for 22). Switch B opens at 3 degrees, with tolerances perhaps only at 6. Then 23 ms are left at 15 rad/s, about twice a quick hand by guess.
- **For the finished drawing (audit):** at least 0.5 mm to other nets with all tolerances, a worn bearing and a slightly bent pin. No bare copper between the rings.
- **Switch B:** 13 x 5 mm, across the two inner rings where no pins are, r 6.5 to 11.5, its post just ahead of it. 3 degrees are only 0.61 mm there, so it needs a precise switch or an adjustable post.
- **Switch A is two tiny switches side by side,** one for hart's motor board, one for nerv, electrically separate, both pressed by the latch. Candidate Alps SPVE110600: 3.4 x 3.0 x 2.3 mm, at most 0.3 N, 50 µA at 3 V to 0.1 A at 30 V, 50,000 presses (maker's page). hart needs 5 V, 5 mA. They open after about 0.7 mm of the latch's travel by nominal sizes, limit 1.0. **Open:** it only goes to 60 degrees, right under the turn motor. No seal is stated, so the terminals have to be sealed after soldering, water across them could look like "closed". Second choice Omron D3SH: 85 degrees, but only 1 mA.
- **Latch:** its tongue sits in the part that no pin and no lug passes while it's up. While turning it's down.
  - **Guide:** a block on the lower half behind the shoulder, with a T slot. A rib on the latch slides in it, 10 mm high in use, 0.15 mm of play in all. Pressed 7.5 mm off centre it doesn't jam by hand calculation (friction 0.3), but just under half the force is lost. So the springs may push back with about 7 N at most, for 15 at the thumb.
  - **Stop under the inner end,** so a tilted latch still frees the head. A feels the same end, so it opens first.
  - **Still open:** where its two springs sit, and what holds it up when there's no head on.
- **Springs:** 0.7 mm thick, about 15 mm long, one in each gap between the lugs. Notch 0.37 mm deep. By hand 7.3 Nm for all three, 4.9 with one missing, 5.3 with the notch worn by 0.1 mm. Friction and grease aren't in it, and at this depth every tenth of a millimetre counts. Each one gets a closed pocket.

**Switches for hart's battery**
- **First heads, without a cell:** none, for nogn neither. A and B only go to nerv. Room stays for swapping in switches with a second contact.
- **Later heads with a cell: A and B each get a second, separate contact for hart. audit agrees, with conditions, and reads hart's page before the switch is chosen.** They tell the battery whether the head is on a neck, they don't switch it off. Pressed = closed, 0.3 mA at 3.3 V, so contacts made for small signals. No terminal shared with nerv, two separate plugs, and the desk base presses both too. If A and B disagree at hart, or hart and nerv read different things: no start, nothing from the cell to the neck. "Head on a neck" alone never puts the cell's voltage on the pads, it takes a second sign.

**Coil (requirements, none chosen):** fed from both ports, a diode for each, sits in torso or disc. At most 0.05 A at full voltage, pulls in at 27 V at the latest, lets go below 10 V. A diode across it.

## Nod joint, drawn in 3D
![The nod joint, cut along and across the axis](nod_joint.png)

Drawing `nod_joint.loon`, check `nod_joint.mjs`, springs `nod_springs.mjs`, picture `nod_joint_picture.mjs`. Nothing gets made (audit: on paper only).

**No overlaps in ten cases on a 0.2 mm grid:** level, everything under the motor at its worst, motor 0.6 mm longer and shorter, nodding to 19.7 down and 18.7 back. At 21.5 down and 20.5 back the stops on both sides block. It only shows overlaps, not air or tolerances.
- **The motor stays in the neck,** lying across in a holder that stands on the lid of the turning clutch. Head's left side: axle 12 mm, bearing 12 x 18 x 4, sensor. Right side: slip clutch, shaft, second bearing.
- **The right bearing's seat** is a half ring that goes from the holder round the clutch, above the axis only. It has to be put on after the clutch, its joint isn't drawn. By hand about 14 MPa at 1.6 kN.
- **Two arms carry the head,** beside skul's shoulder, up from there. Each has its own steel stop faces as a separate part, how they are fixed to the arms is not drawn. The lugs on the holder run along the motor's shell.
- **Balance: four pull springs, no cables.** Two in front (0.4 mm wire, 4.1 outside), two behind (0.34, 4.04). Each hooks onto a steel bar between the arms and onto a pin low on the holder. Numbers from `nod_springs.mjs`, by hand, no friction:
  - **Made for 0.916 kg of nodding head,** balance point 44 mm above the axis and 8 behind. Left over at most 0.04 Nm (audit, nogn): 0.005 nominal, 0.025 with springs 10 % too weak. If the balance point is also 2 mm further back it's 0.042, just over, so springs only pass once they're matched and measured.
  - With exact springs it holds from 0.8 to 1.05 kg, from about 1.1 kg on it needs others. **Every head gets weighed and balanced and its springs matched** (rule, audit).
  - **What counts is the torque left over, not the weight:** on the finished head with the clutch disconnected, at 19 back, level, 10 and 20 down, at most 0.04 Nm each. Measured both ways and averaged, so friction drops out, and with the head's cable fitted as in use, because it pulls too. The cable isn't in the sum above.
  - **With any one spring unhooked at most 0.04 Nm may be left after the motor's drag,** at every angle, warm, measured on every finished head too (audit, nogn). This one decides.
  - **The motor has to drag at least 0.10 Nm, warm and while moving** (audit, nogn), also measured on every head. At 0.08 a broken front spring already gives 52 N at the finger. By hand the drawn springs leave about 0.12 on skul's expected head. The motor drags about 0.13 by the maker's figure.
  - **And at most 8 mJ added up over the way,** after the drag (audit, nogn). By hand with a drag of 0.10 Nm and matched springs, for skul's newer weights: expected (942 g) 0.6 mJ, light (703) 0, back heavy (881) 4.3, front heavy (1,090) 0, heavy (1,268) 7.2 but with a peak of 0.049 Nm, so it fails. If all four springs already leave the allowed 0.04 backward, the expected head comes to 0.047 Nm and 10 mJ and fails too. So **the target when picking springs is at most 0.015 Nm left over with all four,** 0.04 stays the limit (audit).
  - **A finished head that misses a limit with its best springs doesn't go near people.** No exception by calculation (audit).
  - **Springs are picked from a small kit after weighing,** no adjusters. skul expects 907 g, 8.7 behind and 45.6 above, but by estimate it can be 666 to 1,236 g. The drawn springs leave 0.014 Nm on the expected one, up to 0.084 on the others. With other wire (0.36 to 0.43 in front, 0.32 to 0.38 behind) and turns, same size outside, all five of skul's cases come to 0.013 or less. A very heavy head would still have 0.15 Nm with a spring unhooked, and that's too much if the motor drags little.
  - **A broken spring stays put:** a short pin from each end reaches about 8 mm into it and turns freely on bar or peg, because the spring tilts while nodding. Wherever it breaks between the hooks, each piece keeps its hook and its pin. If a hook itself breaks, a small bit of wire can come loose. So the hooks are closed loops, and the cover toward the 2 mm gap has to hold back a bit of 0.3 mm wire. audit reads the cover before the drawing is final. A rod all the way through doesn't work, the spring goes from about 20 to over 40 mm. Not drawn.
  - Anything that changes the head's weight or balance (cover, camera, cable, board) means measuring again. Spring type and the four values get written down with the head's number.
  - **Least stretch** at the stops 1.45 mm, tolerances take 0.9 (rate 10 %, length 0.5, pin and bar 0.2 each). At least 0.3 has to stay (audit).
  - **Smallest distance** from a spring or its hook to anything else about 1.0 mm (lower hook to the shoulder's wall), about 0.5 with all tolerances. The springs' bodies have 1.4. The holder has small windows for that. Wires stay at least 3 mm away or in a fixed guide (audit), not drawn.
  - **Highest stress** 666 MPa. The wire maker's figure for lasting load is missing.
- **Slip clutch for nodding:** two linings, r 13 to 18. For 0.36 Nm a wave spring has to press with about 77 N if the friction is 0.15, which is a guess.
- **skul's shoulder** ends 2 mm below the axis, no lower (skul). The rear bar has 1 mm of air to it at the hard stop.
- **Tight:** 1.8 mm from the rear bar to the coil on nogn's board. Coil, fan and second board are skul's boxes, not measured. The arms are drawn for skul's softer chin, about 1 mm of air to the head's wall below the axis.
- **Head against shoulder:** about 0.3 mm in each direction from my parts, 0.45 diagonally, by hand. The shells' shape comes on top, skul wants to stay under 1 mm in all. Plan: 0.5 mm of room in the arms' screw holes, head set with a gauge in the gap at 20 down, level and 19 back. Then two dowel pins on each side go through arm and head frame, drilled in place, so it can't slip after a knock.
- **Where the head gets fixed (skul: solid block from 15 mm above the axis up):** each arm widens to 54 mm there, 28.5 in front of the axis and 25.5 behind. M4 at 24 in front, 38 above the axis and at 21.5 behind, 20 above. Dowel pins of 4 mm at 24 in front, 20 above and at 21.5 behind, 38 above. Screwed from outside with the shell off, flat inside. The holes aren't drawn. At 80 Nm on one side about 1,600 N on each pin, so the block is aluminium (skul). Moved by 0.5 the arms still have about 0.6 mm of air toward the front.
- **My parts that nod along** weigh about 97 g by volume (arms in aluminium), without screws.
- **By hand at 80 Nm:** 1,633 N on each lug, 294 MPa at its free end, twice that if one side takes it all. Axle about 48 MPa. The bearing's static rating for about 1.6 kN isn't checked.
- **Stops with rubber:** 2 mm thick, half of it in a pocket. It touches about 2.3 degrees before the steel, so from about 17.7 down and 16.7 back. Wear part.
- **Not drawn:** screws, wires, covers for bearing, sensor and springs against dust, water, fingers and hair. The strain relief for the six wires of the sensor board.

## Turning and nodding on the desk next to people
Cam wants it, audit's limits are in `DECISIONS.md` (#261), the common design in rose#221, 6b. By hand, nothing measured, nothing powered before audit has passed it. My part:

| | nodding | turning |
|---|---|---|
| Slip clutch | 0.36 Nm nominal, 0.26 to 0.50 with a guessed scatter of -28/+39 % | 0.45 nominal, 0.32 to 0.63. audit wants it, at most 0.7 |
| Balance | four pull springs, matched to 0.916 kg, about 0.40 Nm per radian, centred on 10 degrees down | none |
| Most at the axis | 0.60 Nm, 0.70 with a front spring broken, 0.64 with a rear one, at most 0.75 (audit) | 0.63 Nm |
| Inertia of what moves | 0.0056 kg m2 | 0.0026 to 0.0041, estimated |
| Fault with the older cut-off at 30 degrees/s, torque gone after 3 ms | about 48 degrees/s | 56 to 71 degrees/s, about 28 N at 74 mm |

- **Springs:** they cancel the head's weight, because it balances at 10 degrees down (centre of mass 44 mm above the nod axis and 8 behind it, skul, from before the new chin).
- **Broken spring: someone looks at all four at every service, and before every run in the test phase** (audit, nogn). They have to be visible with at most one cover off. The start test can compare both ends of the nod as an extra, but not as protection: a front one shifts them by about 0.09 Nm, a rear one by 0.04, and the motor alone loses about 0.13.
- **If a front spring breaks while nodding,** the motor's drag has to hold the head. If it drags too little, the head speeds up backward, it doesn't lean slowly (nogn, audit). That's why the limit with one spring unhooked is measured on every head.
- **The built joint gets measured:** torque over the whole travel, both ways, with all four springs, then with each one unhooked once. Over 0.75 Nm the clutch gets set lower, but not under 0.26 at its lowest.
- **Slip test by motor at every start and after 2 hours at the latest, nobody near** (audit). Both directions, at both stops, nod and turning. No check by hand, nobody touches the head before the clutch has slipped that day.
  - **Passed only if, once the torque has built up, the motor turns at least 5 degrees further and the head less than 0.5** (audit). Turning needs its sensor on the head's side for that. Until it's there, no turning near people.
  - **Against the nod's rubber, by hand with a guessed rubber:** the head first goes 1 to 2 degrees into it, then the clutch slips before the steel is reached. So the head's angle only counts once the torque has built up. The rubber gives back at most about 7 mJ, the head then moves back up to about 3 degrees. So letting go slowly is part of the procedure (audit).
  - **Wear for the endurance test:** seven tests a day (three starts, four after 2 hours), 10 degrees of slip each way, three years, times two: about 850 full turns or 84 m on the nod's lining. Starts, hours, slip and years are guesses, fine as a starting point (audit). **Passed if afterwards the clutch still slips between 0.26 and 0.50 Nm and all springs are whole.**
- **Nod speed on the desk:** about 10 degrees per second, cut-off at 15. Turning about 20, cut-off at 25 (audit). Whether it runs smoothly that slowly has to be seen on the built joint, cold and warm.
- **Why turning needs a clutch:** nogn's power limit doesn't hold back what's in the motor's capacitors. Without a clutch a finger would get about 49 to 54 N.
- **On the robot** the nod's weakest clutch slips when the body leans about 17 degrees or at a sideways jolt of 0.3 g.
- **Not checked:** the angle sensors' tolerances with real parts, every scatter.

**Angle sensors, on the head's side of each clutch** (audit). The nod's is drawn as a space only.
- **Nod:** TMAG5170 on a small board on the left arm, opposite the axle's end. Magnet 6 x 2.5 mm, magnetised across, flush in the aluminium axle. Gap 1.0 mm, may stray by 0.55 (nogn).
- **Turning:** place kept for a ring on the lock's sleeve, r 24.3 to 25.9, 2 mm high. Sleeve, motor housing and ball bearing are steel right beside it, so nogn tests first whether a chip can read it. The ring takes about 0.6 mm from the cables' space.

**Settings for the motors** (nerv, by hand, about 0.13 Nm of each is lost inside the motor)

| | Turning | Nodding |
|---|---|---|
| Normal, at most | 0.45 Nm, about 20 degrees/s | about 10 degrees/s, torque not set yet |
| Slip test, on the way at 5 degrees/s | 0.35 Nm | 0.34 Nm |
| Slip test, at the stop | 0.85 Nm | 0.70 Nm |
| Angle at the stop may be off by | 3 degrees | 2 degrees |
| Soft stop | 90 degrees to each side | not set yet |

## Hard stops of the nod (audit, through rose)
For the chin 12 mm longer that Cam chose. Drawn in `nod_joint.loon`, without the rubber.
- **Separate parts that can be swapped.**
- **First robot:** 20 degrees down, 19 back.
- **Before people may get close to the head:** 17 down, 16 back. 20 and 19 may stay if a 40 mm block slides through freely at chin and back on the real parts, with the head pushed against the stop with 50 N.

- **The nod's clutch slips on the robot** (allowed for the first robot, coordinator), so the head runs into its stops again and again. By hand, stop 25 mm from the axis, body leaning 27 degrees forward: 0.35 J at a jolt of 1 g for 0.2 s, 1.0 J at 3 g for 0.1 s. Bare steel would see about 45 and 79 Nm, with 1 mm of rubber 17 and 52.
  - So the stops get buffers as wear parts, and stops and axle are made for 80 Nm. The lock below is already calculated for 80, see "Strength in a hard fall": its two thin walls are still the weak spots.
  - The buffers start about 2 degrees earlier, so that the head stays within the angles above.
  - After a slip nothing moves by motor until the position is found again.

## Wiring, conditions (nerv, audit)
Not drawn.
- Both motors are RS05. The nod's power never runs through the turn motor, so the turn motor can be unplugged alone.
- The bus runs from nerv through the neck to nogn's board, both motors on branches as short as possible. Both terminations are there already, the wiring adds none. Measure on the real motor whether it has one inside.
- **Until clutch and end stops for turning are fitted and tested, the turn motor stays unplugged whenever port 6 has power.** Best not to fit its cable at all.

## In progress, 23 December 2026
- **Slit between foot and skin on the robot:** 4.5 mm, fine for the first robot up to 5 (audit), 4 or less or closed before people get near a robot's head. Agreed with rose and skul: skin's hole 82.4 +-0.2 mm across, centred on the outside of the lip ring's edge (r 52, within 0.1 of the lip's middle), foot 75 -0.1/+0. That gives 3.7 mm, about 4.15 at worst, and in a hard fall 0.5 mm of air, about 0.1 at worst. The drawing still has 84.
- **Latch:** a strip of 11 x 3 mm that has to go 2 mm below the surface is hard to press with a fingertip. Proposal: a soft rubber cap, about 15 x 7 mm, fills the notch level with the surface and pushes the tab. skul agrees: level with the surface, slightly dished, no mark. Cam decides how it looks. How hard it presses only a real part shows.
- **Nod sensor, for nogn:** aluminium axle, 12 mm across, its end 3 mm past the bearing, magnet flush in it. Board 8 x 20 mm on the left arm, two brass M2 at +-8.8 mm from the axle's centre. From the bearing's face 5.9 mm, with a bearing of 5 mm that's 10.9 of the 15 mm on that side.
- **Nearer than 55 mm to the turning axis nothing may catch a finger** (audit, until the motor's capacitor is measured). By the drawing nothing does: round foot, stops inside, latch level with the surface.
- **Nod joint:** drawn, see below. One simple clutch and 16 V for the nod motor (audit).
- **For the bench list:** loss inside the RS05 cold and warm, CAN H to CAN L without power, whether a new `limit_torque` acts while enabled in CSP, how fast the winding cools in the neck, real scatter of both clutches, the motor's real length, whether an RS05 runs smoothly at 10 degrees per second.

## Not solved
- Whether switches and bolt with coil fit, with real parts.
- The maker's own rating for the bearing.
- The plug's wires within r 33, with a real plug.
