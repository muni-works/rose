# Lymb mini: sheet metal instead of milling

Proposal, 2026-12-23. **Do not make** any of it: not parts 2, 3, 4 or 5, neither sheet nor milled. Nothing here is drawn as a part yet. The milled version is paused in `one_motor.loon`.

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
| 1 chest plate | 6061-T6 plate, 4 mm, cut | unchanged, already flat. Countersinks drilled | 0 | rose's run is open | 91 → 91 g | yes, rear corner waits for rose |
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

## Plan since the evening of 2026-12-23: a stop that bends, 700 MPa sheet, no hardening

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

**J4's stop: fits in front of the motor (layout, not a drawing).** Measured in the cover model with a 1.5 mm wall. A 2 mm ring lies on the motor's front face, held by all six M3 and two pins. On it a curved block, r 19 to 27, up to 31 mm in front of J4's middle. At least 2.3 mm from the block to the outside of the cover, over the whole travel including 8 degrees of overrun. Part 5's foot gets 1.5 mm hollowed out over the ring, and its two sides are cut radially at 45 degrees so they meet the block square.
- Screws at 120 N·m: 1.25 kN each, 2.9 on shear. With a partial ring and three fasteners it would be 0.5 to 0.6, so the ring has to be complete. These screws don't hold the motor; its four rear ones do, 1.6 kN each at 120, 2.3.
- Part 5 at 120 N·m with the new foot: worst 441, average 377 MPa of 435 in the stop case (1.25 mm blocks), 377 and 369 in the fall cases (1.5 mm blocks). So 1.15 on yield at worst average, one grid each, and the corner at the block is just above yield. Open.
- Open: the bending tongue itself (only room for about 8 mm; two short links in a row by hand calculation), and whether the motor's housing carries 120 N·m from front to back.

Planned travel 6 to 113 degrees instead of 0 to 120. The covers touch at about -2.5 and 121.4.

**Wire from J4 to J7: a way that fits (layout, one wire simulated).** J4's second plug can't be used: turned to the middle of the travel it still comes out through the forearm's skin at both ends. Instead J7's wires leave from the same plug that feeds J4, two wires per contact: one plug at J4, one at J7, no splice. They run over the top and round behind the motor (r 25.5), come forward beside it at -48 degrees, parallel to J4's axis, and swing from there into the forearm. No opening in the visible skin.
- Free length 69 mm, clamped 65 mm in front of J4's axis. Bend radius at least 9.7 mm from -2 to 121 degrees. At least 3 mm from the wire's middle to the outside of the cover, more than 5 to part 5.
- Wires up to 1.3 mm thick fit as is. With 1.7 mm the hidden lip in the seam has to lose 0.5 mm. The bundle of all wires and its life in bending aren't checked.

**J1:** 8 mm tongue plus solid step at about 125 N·m.

**Before the rule "no raised arm" can go (added):**
- J1's stop: a fall from straight overhead uses up the short tongue and ends on the solid step at about 125 N·m. Parts 1, 2 and the stop block need their own run at that load.

**Build notes**
- After every hard fall: cover off, look at each tongue, replace a bent one, then check J1, J2, J3, J4 and J7 for play.
- A second fall on a bent tongue ends on a solid step at roughly 120 N·m.

**Shoulder plate too weak (2026-12-24, do not make).** Under the chest's load case, 199 N·m tilt plus 545 N, the 4 mm 6061 plate bends too much between the motor's rim and the M4 screws: block model 0.4 to 0.8 on yield at the rear screws, 0.5 to 0.9 in front, motor taken as stiff and the block's steel foot left out. The flat heads themselves don't pull through (2.2 on shear). Not changed yet.

**Stop block at 199 N·m:** 295 to 310 MPa average, 585 to 676 at the worst corner of 700, held only at screws and pins, without the spots directly at them. 4.2 mm to the chest cover.
