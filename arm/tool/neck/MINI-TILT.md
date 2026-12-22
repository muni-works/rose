# Mini neck: where does the tilt motor go?

**Sketch, do not make.** **The picture is out of date:** B now has a ball cover instead of bellows, and its chest height isn't agreed yet. Paper comparison only: no clash sweep, no brackets drawn. Cam picks, because some options change the look.

![Five options at one scale](mini_neck_options.png)

An RS00 lying across doesn't fit in today's 60 mm neck, and the pro's place for it, in the head, is taken by the mini's battery.

## Recommendation: B, an EL05 inside a 74 mm neck
It uses a motor and bus we already have and leaves the head's insides alone. **It needs a balance spring, a friction ring and a metal path for the heat, and about 23 mm more depth in the chest.** Where that depth comes from is being agreed with lymb and rose.

| | A. small servo | **B. EL05 in the neck** | C. RS00 in the neck | D. EL05 in the chest, pushrod | E. the pro's neck |
|---|---|---|---|---|---|
| Neck width | 60, as today | **74 at the rim, 46 at the head** | 84 (+24) | 60, as today | 74 (+14) |
| Fits with corners and wires? | yes | just | no, sticks out past the chin | not with the new chest options | no |
| Tilt motor | Dynamixel XM430-W350 | EL05 | RS00 | EL05 | RS00 (EL05 turns) |
| Torque needed, N·m, no spring / with spring, 45° lean | not worked out, a bit under B | **1.07 / 0.83** | about 1.1 / 0.8 | about 1.0 / 0.8 | about 0.3 |
| Motor steady / peak, N·m | 0.82 (ROBOTIS's own estimate, 20 % of stall) / 4.1 stall at 12 V | 1.1 / 6 | 3.6 / 14 | 1.1 / 6 | 3.6 / 14 |
| Looks down by about | 40° | 38° | 33° | 42° | not worked out |
| Moves in the head | nothing | nothing, the hole stays at r 31.5 | hole past r 39.5, breaks through the chin | nothing | battery and both plugs |
| Moves in the chest | 15 to 25 mm more height | about 23 mm more height | 25 to 35 mm more height | motor sits in the brake's space | reaches 70 mm down, into the brake's space |
| Tilt motor mass | 82 g | 242 g | 310 g | 242 g + about 80 g of rods | 310 g |
| Tilt motor price | $333.39 | $81.99 | $151.99 | $81.99 + rods | $151.99 |
| Also needs | 12 V supply, RS-485 or TTL bus | balance spring | | balance spring; rod joints wear and get play | new battery and plug layout |

## Can the pro's bellows neck be used?
**No, neither the parts nor the look.** The pro's tilt motor hits both battery legs by almost 4 mm and its arms hit both plugs (skul). Bellows on B are already squeezed to 8 mm at 20° down; 38° would need about 12 mm more neck.

## B in numbers
`node neck_mini_tilt.mjs <skul checkout>` prints these. Nothing in B is drawn yet: no arms, screws, spring or bracket.

**Fit.** Tilt axis at skul z 5. A ball cover of r 34 around it, cut off at z 30 where it is r 23.
- 3 mm to the head's base at every tilt and yaw. The ball tilts with the head and doesn't turn with it.
- Head to chest: 22 mm level, 7.5 at 35° down, 3.5 at 40°. **38° down keeps 5 mm.** Head outline is skul's, chest shape is an estimate.
- 0.7 mm between the motor's corners and the ball: tight.
- The 12 wires coil round a post of r 12 between the two motors. That needs z 33 to 42.4 free inside r 31.5; skul hasn't confirmed it.

**Load.** skul's 1.4 kg (their high end) at (-10, 0, 82), plus 0.12 kg of our parts that tilt (estimate). The chuk doesn't tilt in B.

| body lean | with spring | spring broken |
|---|---|---|
| upright | 0.02 N·m | 0.55 |
| up to 20°, no time limit | **0.38** | 0.85 |
| 45°, for 30 s | **0.83** | 1.07 |

The spring is chosen for the 20° case: 1.04 N·m/rad with a small preload. The two time limits are the coordinator's proposal; rose hasn't confirmed them.

**Heat,** 35 °C outside, rough estimate. The motor cuts out at 135 °C winding; our limit is 100.

| | winding | motor case |
|---|---|---|
| 0.38 N·m, plastic neck only | 55 to 61 °C | 53 °C |
| 0.38 N·m, metal path of 15 K/W | 49 to 55 °C | 46 °C |
| then 45° lean for 30 s | 61 to 94 °C | about 50 °C |
| spring broken, upright, metal path of 15 K/W | 65 to 80 °C | 60 °C |
| spring broken, upright, plastic only | 81 to 97 °C | 76 °C |

- **With the spring intact the heat is no problem.** The metal path is there for a broken spring.
- **Plastic touching the motor or its mount:** at 60 °C, 15 °C below softening rules out PLA and leaves nothing spare in PETG. Use ASA or better.
- **1.1 N·m** is the manual's stall rating (EL05 manual 260713). It doesn't say which plate it was measured on, so each range covers a 70 x 70 and a 150 x 150 mm plate.

**If the motor cuts out.** A friction ring of about 0.25 N·m on the bearing side is new. With the motor's own friction, 0.38 N·m holds the head by itself.

| | upright | 20° lean | 45° lean |
|---|---|---|---|
| spring ok | stays | stays | sinks in 0.2 to 0.4 s, 21 to 201 N on a finger |
| spring broken | stays | 0.4 to 0.7 s, 38 to 184 N | 0.2 s, 62 to 279 N |

**The low numbers assume the driver shorts the windings when it cuts out, the high ones that it lets go.** We don't know which, so it goes on the bench list. Without the ring, the head also sinks at 20° lean with a good spring. Published pain level: 160 to 170 N steady (NECK-LAYOUT.md); our own target is 39.

**Closing force at the chin.** The gap runs from 22 to 5 mm, so it's in the finger range all the time. A tilt limit that never closes below 25 mm isn't possible.
- Motor limited to 1.2 N·m: 38 N at 20° lean, 44 at 45°.
- **Limited to 0.7 N·m when closing and 1.2 when opening: 25 and 31 N.** Spring broken: 38 and 44 N.

**Noticing a broken spring:** a nod at every start with the body upright, comparing motor torque with the expected value; the same check while running, from tilt and lean; a motor temperature warning. Then the head goes to its balanced position and the robot reports it. The friction ring makes this less sharp.

## Where the other numbers come from
- **A:** 0.82 N·m steady is "an estimated value for continuous torque, calculated at 20% of stall torque" ([ROBOTIS](https://www.robotis.us/dynamixel-xm430-w350-r/)). It would hold the 20° case with a spring, and just about 45° for 30 s.
- **Prices, one motor, no shipping:** EL05 and RS00 from OpenELAB, as in `arm/build/ORDER.md`. XM430-W350 from [ROBOTIS](https://www.robotis.us/). Nothing ordered.
- Rod mass and the chest heights of A and C are estimates.
