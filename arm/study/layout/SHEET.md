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
