# Flat lock for neck 2a, rough section
**Not a drawing to build from. Do not make.** Nominal sizes, by hand, one cut from side to side, nothing checked in 3D. The finished drawing starts once Cam has picked the neck. audit has answered on the head's underside. It then replaces `lock_and_catch.loon`.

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
| Gap for the latch | 16 mm wide, back right at 45 degrees |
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

## Side by side: contacts, springs, latch
By hand and with `lock_layout.mjs`, angles only, no tolerances. **They fit.**
- **Contacts:** 11 connections on three rings (r 16, 11.5, 7), the four power ones doubled. Each pin only leaves its own pad, at least 1.0 mm stays to other nets. **The power pads run on for 26 degrees** (audit asked for 22). Switch B opens at 3 degrees, with tolerances perhaps only at 6. Then 23 ms are left at 15 rad/s, about twice a quick hand by guess.
- **For the finished drawing (audit):** at least 0.5 mm to other nets with all tolerances, a worn bearing and a slightly bent pin. No bare copper between the rings.
- **Switch B:** 13 x 5 mm, across the two inner rings where no pins are, r 6.5 to 11.5, its post just ahead of it. 3 degrees are only 0.47 mm there, so it needs a precise switch or an adjustable post. Only 0.3 mm to switch A.
- **Latch:** its tongue sits in the part that no pin and no lug passes while it's up. While turning it's down.
- **Springs:** 0.7 mm thick, about 15 mm long, one in each gap between the lugs. Notch 0.37 mm deep. By hand 7.3 Nm for all three, 4.9 with one missing, 5.3 with the notch worn by 0.1 mm. Friction and grease aren't in it, and at this depth every tenth of a millimetre counts. Each one gets a closed pocket.

**Switches for hart's battery**
- **First heads, without a cell:** none, for nogn neither. A and B only go to nerv. Room stays for swapping in switches with a second contact.
- **Later heads with a cell: A and B each get a second, separate contact for hart. audit agrees, with conditions, and reads hart's page before the switch is chosen.** They tell the battery whether the head is on a neck, they don't switch it off. Pressed = closed, 0.3 mA at 3.3 V, so contacts made for small signals. No terminal shared with nerv, two separate plugs, and the desk base presses both too. If A and B disagree at hart, or hart and nerv read different things: no start, nothing from the cell to the neck. "Head on a neck" alone never puts the cell's voltage on the pads, it takes a second sign.

**Coil (requirements, none chosen):** fed from both ports, a diode for each, sits in torso or disc. At most 0.05 A at full voltage, pulls in at 27 V at the latest, lets go below 10 V. A diode across it.

## Hard stops of the nod (audit, through rose)
For a chin 12 mm longer, which Cam hasn't chosen yet. Not drawn.
- **Separate parts that can be swapped.**
- **First robot:** 20 degrees down, 19 back.
- **Before people may get close to the head:** 17 down, 16 back. 20 and 19 may stay if a 40 mm block slides through freely at chin and back on the real parts, with the head pushed against the stop with 50 N.

## Not solved
- Whether switches, bolt with coil and the edge against pulling off fit, with real parts.
- The maker's own rating for the bearing.
- The plug's wires within r 33, with a real plug.
