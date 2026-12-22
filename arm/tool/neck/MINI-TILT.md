# Mini neck: where does the tilt motor go?

**Sketch, do not make.** Paper comparison only: no clash sweep, no brackets drawn. Cam picks, because some options change the look.

**Recommended neck with chest option 2, beside today:**

![Neck B and chest option 2 beside today, side and front](mini_neck_and_chest.png)

**All five options at one scale:**

![Five options at one scale](mini_neck_options.png)

An RS00 lying across doesn't fit in today's 60 mm neck, and the pro's place for it, in the head, is taken by the mini's battery.

## Recommendation: B, an EL05 inside a 74 mm neck
It uses a motor and bus we already have and leaves the head's insides alone. **It needs a balance spring, a strong friction ring and a metal path for the heat.** With chest option 2 and the brake split left and right of the neck, the robot gets no taller (rose). nerv hasn't confirmed the split. Fallback: 22 mm taller.

| | A. small servo | **B. EL05 in the neck** | C. RS00 in the neck | D. EL05 in the chest, pushrod | E. the pro's neck |
|---|---|---|---|---|---|
| Neck width | 60, as today | **74 at the rim, 46 at the head** | 84 (+24) | 60, as today | 74 (+14) |
| Fits with corners and wires? | yes | just | no, sticks out past the chin | not with the new chest options | no |
| Tilt motor | Dynamixel XM430-W350 | EL05 | RS00 | EL05 | RS00 (EL05 turns) |
| Torque needed, N·m, no spring / with spring, 45° lean | not worked out, a bit under B | **1.11 / 0.87** | about 1.1 / 0.8 | about 1.0 / 0.8 | about 0.3 |
| Motor steady / peak, N·m | 0.82 (ROBOTIS's own estimate, 20 % of stall) / 4.1 stall at 12 V | 1.1 / 6 | 3.6 / 14 | 1.1 / 6 | 3.6 / 14 |
| Looks down by about | 40° | 38° | 33° | 42° | not worked out |
| Moves in the head | nothing | nothing, the hole stays at r 31.5 | hole past r 39.5, breaks through the chin | nothing | battery and both plugs |
| Moves in the chest | brake split | brake split | brake split, about 10 mm deeper than B | motor sits in the brake's space | reaches 70 mm down, into the brake's space |
| Tilt motor mass | 82 g | 242 g | 310 g | 242 g + about 80 g of rods | 310 g |
| Tilt motor price | $333.39 | $81.99 | $151.99 | $81.99 + rods | $151.99 |
| Also needs | 12 V supply, RS-485 or TTL bus | balance spring | | balance spring; rod joints wear and get play | new battery and plug layout |

## Can the pro's bellows neck be used?
**No, neither the parts nor the look.** The pro's tilt motor hits both battery legs by almost 4 mm and its arms hit both plugs (skul). Bellows on B are already squeezed to 8 mm at 20° down; 38° would need about 12 mm more neck.

## B in numbers
`node neck_mini_tilt.mjs <skul checkout>` prints these. Nothing in B is drawn yet: no arms, screws, spring or bracket.

**Fit.** Tilt axis at skul z 2.5. A ball cover of r 34 around it, cut off at z 30 where it is r 20.
- 3 mm to the head's base at every tilt and yaw. The ball tilts with the head and doesn't turn with it.
- Head to chest: 22 mm level, 8 at 35° down, 4.3 at 40°. **38° down keeps 5 mm.** Head outline is skul's, chest shape is an estimate.
- 0.7 mm between the motor's corners and the ball: tight.
- The 12 wires coil round a post of r 12 between the two motors. skul has r 31.5 free up to z 40 and plans r 29.5 from there to 42.4. The coil is 8.5 mm high and gets 8.9, **which is why the axis sits at z 2.5.** The hub's flange is 3.5 mm thick with six sunk M3 on the turn motor's screw circle; its strength isn't checked.

**The chest's front edge matters.** If option 2 moves the whole front out by 25 mm, the flat ledge reaches under the chin and only 32° down keeps 5 mm. For 38° the chest has to slope away in front of the neck as it does today. Asked rose.

**Load.** skul's 1.4 kg (their high end) at (-10, 0, 83), plus 0.12 kg of our parts that tilt (estimate). The chuk doesn't tilt in B.

| body lean | with spring | spring broken |
|---|---|---|
| upright | 0.02 N·m | 0.57 |
| up to 25°, no time limit | **0.49** | 0.94 |
| 45°, for 30 s | **0.87** | 1.11 |

**skul's middle estimate is 1.12 kg, 20 % less.** So weigh the printed parts before adding cooling. Moving parts in the head gains at most 2 mm, and only with a new battery layout (skul).

rose asked for 25°, because a deep squat rests at 20. The spring is 1.08 N·m/rad with a small preload.

**Falling head: a friction ring of 1.4 N·m.** It's more than the head's worst load, 1.11 N·m, so the head stays where it is when the motor cuts out: at any lean up to 45°, with a broken spring, whatever the driver does.

| | works for the target of 39 N? | cost |
|---|---|---|
| Keep fingers out of the gap | no. Bellows don't fold to 5 mm. A ball wide enough to fill the gap makes the neck about 100 mm wide | the look |
| Damper | only if it holds the head to about 29° a second. Then the motor has to push against it in every nod. No room found | about 1.1 N·m at 1 rad/s |
| **Stronger friction ring** | **yes, the head doesn't fall at all** | 1.4 N·m on top when moving, see below |

- **Allowed range: 1.2 to 1.6 N·m.** Below 1.2 it needs replacing.
- **What it takes from the motor:** up to 2.7 N·m for a moment, of 6 peak. Holding still costs nothing extra. But moving heats the motor: the head may be in motion about 10 to 14 % of the time at 25° lean, 17 to 24 % upright, on average. That's a real limit for lively head movement.
- **Wear (estimate):** two linings of 10 to 15 mm radius pressed with about 375 N. With 2,000 nods of 30° a day for 5 years they slide about 24 km and lose 0.01 to 0.2 mm, depending on the lining. A wave spring has to take that up. **Needs a life test.**
- **Room:** it only just fits beside the bearing, with a 2 mm steel arm instead of 3.5 mm. **Not drawn, so not proven.**
- **It makes small movements jerky.** The motion software has to handle that.

**Spring and ring check at every start.** The head nods slowly down and up with the body upright. Half the sum of the two torques is the load, half the difference is the friction. So the ring doesn't fool the spring check, and the same nod finds a worn ring.

**Fingers under power.** The gap runs from 22 to 5 mm. A tilt limit that never closes below 25 mm isn't possible.
- The motor may push 0.4 N·m more than ring and load need, and closes at 30° a second at most. **Then a finger gets 10 N steady and 25 to 35 N at the first touch.**
- This limit depends on tilt and lean, so nerv has to calculate it all the time. nerv hasn't agreed yet.
- **What remains:** a spring that breaks during use and hasn't been noticed: 23 N steady, 50 to 56 N at first touch, or 48 to 51 at 20° a second. After it's noticed, the limit is lowered and it's back at 25 to 35 N.

**Heat,** with 45 °C in the chest (the coordinator's figure; rose suggested 50 °C, nobody has calculated it). Rough estimate. The motor cuts out at 135 °C winding, our limit for steady use is 100.

| metal path of 15 K/W | winding | motor case |
|---|---|---|
| 25° lean, 0.49 N·m | 69 to 81 °C | 65 °C |
| then 45° lean for 30 s | 82 to 121 °C | about 65 °C |
| spring broken, upright, 0.57 N·m | 79 to 96 °C | 74 °C |
| spring broken, plastic neck only | 96 to 115 °C, **too hot** | 92 °C |

- **B still passes with the metal path.** The friction ring can take over the holding, so these are the cautious figures.
- **Path:** motor, bracket, head plate, chuk seat, rose's 10 mm milled plate, both side rails. About 16 K/W by my estimate, 9 together with the neck's own surface.

| joint | screws | assumed | K/W |
|---|---|---|---|
| motor to bracket | 4 M3 | 240 mm² pressed together, dry | 2.1 |
| bracket to head plate | 4 M3 | same | 2.1 |
| **chuk seat** | none, springs only | 100 N on 400 mm², **force not known yet** | 2.5 |
| chuk to plate | 4 M3 | 240 mm² | 2.1 |
| plate to rails | 2 M4 on each side | 400 mm² | 1.3 |
| metal in between, rails to air | | | 5.8 |

- Screws at about 1,000 N each (M3). Contact value 2,000 W/m²K dry, 1,000 at the chuk seat, both cautious guesses. Heat paste on the fixed joints would help.
- **Plastic touching the motor or its mount: ASA.** PolyLite ASA softens at 105 °C (Vicat, [Polymaker](https://cdn.shopify.com/s/files/1/0603/6609/files/PolyLite_ASA_TDS_V5.1.pdf)), so 90 °C is allowed. PETG and PLA aren't.
- **1.1 N·m** is the manual's stall rating (EL05 manual 260713). It doesn't say which plate it was measured on, so each range covers a 70 x 70 and a 150 x 150 mm plate.

## Where the other numbers come from
- **A:** 0.82 N·m steady is "an estimated value for continuous torque, calculated at 20% of stall torque" ([ROBOTIS](https://www.robotis.us/dynamixel-xm430-w350-r/)). Possible but tight: it would hold 25° of lean with a spring, and just about 45° for 30 s. The friction ring would leave it little to move with.
- **Prices, one motor, no shipping:** EL05 and RS00 from OpenELAB, as in `arm/build/ORDER.md`. XM430-W350 from [ROBOTIS](https://www.robotis.us/). Nothing ordered.
- Rod mass and the chest heights of A and C are estimates.
