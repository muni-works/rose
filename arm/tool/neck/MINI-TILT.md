# Mini neck: where does the tilt motor go?

**Sketch, do not make.** skul hasn't confirmed the wider neck hole yet. Paper comparison only: no clash sweep, no brackets drawn. Cam picks, because some options change the look.

![Five options at one scale](mini_neck_options.png)

An RS00 lying across doesn't fit in today's 60 mm neck, and the pro's place for it, in the head, is taken by the mini's battery.

## Recommendation: B, an EL05 inside a 72 mm neck
It uses a motor and bus we already have, leaves the head's insides alone and keeps the outside change to 12 mm. With a bellows it looks like the pro's option 2. **It needs a balance spring and skul's OK for the wider hole.** If the neck has to stay at 60 mm, take A.

| | A. small servo | **B. EL05 in the neck** | C. RS00 in the neck | D. EL05 in the chest, pushrod | E. the pro's neck |
|---|---|---|---|---|---|
| Neck width | 60, as today | **72 (+12)** | 84 (+24) | 60, as today | 74 (+14) |
| Fits with corners and wires? | yes | just | no, sticks out past the chin | not with the new chest options | no |
| Tilt motor | Dynamixel XM430-W350 | EL05 | RS00 | EL05 | RS00 (EL05 turns) |
| Torque needed, N·m, no spring / best spring | about as B | 1.01 / 0.74 | 1.08 / 0.79 | 0.99 / 0.72 | 0.29 |
| Motor steady / peak, N·m | **steady not found** / 4.1 stall at 12 V | 1.1 / 6 | 3.6 / 14 | 1.1 / 6 | 3.6 / 14 |
| Looks down by about | 40° | 38° | 33° | 42° | not worked out |
| Moves in the head | nothing | hole to r 36, front rim cut inside, about 3.5 mm of chin wall left | hole past r 39.5, breaks through the chin | nothing | battery and both plugs |
| Moves in the chest | 15 to 25 mm more height | 15 to 25 mm more height | 25 to 35 mm more height | motor sits in the brake's space | reaches 70 mm down, into the brake's space |
| Tilt motor mass | 82 g | 242 g | 310 g | 242 g + about 80 g of rods | 310 g |
| Tilt motor price | $333.39 | $81.99 | $151.99 | $81.99 + rods | $151.99 |
| Also needs | 12 V supply, RS-485 or TTL bus | balance spring | | balance spring; rod joints wear and get play | new battery and plug layout |

## Can the pro's bellows neck be used?
**The look yes, the parts no.** The pro's tilt motor hits both battery legs by almost 4 mm and its arms hit both plugs (skul). It also reaches about 70 mm below the neck's rim, where both new chest options have their brake. So one choice of look can cover both robots, with different parts inside.

## Where the numbers come from
- **Load:** head at most 1.4 kg, balance point at skul (-10, 0, 82), both from skul. Worst lean 45° any way. Torque is weight times the sideways distance from the tilt axis. Speeding the head up isn't included, the peak rating covers that.
- **Margin in B and D:** without the spring the motor would hold 1.01 of its 1.1 N·m, so the spring isn't optional. With it, about two thirds.
- **Not worked out:** the balance spring's room in B, the mini's own chuk and pins, the finger gap at the chin, how hot the EL05 gets in a closed neck. The extra chest height and rod mass are estimates.
- **Prices, one motor, no shipping:** EL05 and RS00 from OpenELAB, as in `arm/build/ORDER.md`. XM430-W350 from [ROBOTIS](https://www.robotis.us/). Nothing ordered.
