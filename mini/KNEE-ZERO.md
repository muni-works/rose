# Setting the knee's zero by touching the stop

**DRAFT. Not approved, never tried.** This moves a motor under power. Nobody does it before Cam and the coordinator have both said yes in writing, for this procedure and this robot. It also needs a valid hoist handle, and none exists yet.

**Why:** the knee's metal stop starts at 110.5 degrees and the program must end before it. Only a touch shows where the stop really is on this leg.

**When:** once after assembly. Again after every fall, after a new knee motor or new bars, and after any touch of the stop at full motor torque. Always both knees, one after the other.

## Before
- [ ] Every box of [`PRE_SESSION.md`](../PRE_SESSION.md) that applies is ticked.
- [ ] The robot hangs on the hoist, **both feet off the floor,** also with the knees straight. Arms hang down, hands empty.
- [ ] **Nobody within 1.5 m.** One person at the stop button and one at the battery cut-off, both outside.
- [ ] Bars and pockets of both knees looked at, covers whole, nothing between thigh and calf.
- [ ] Written into both knee motors and read back: **torque limit 5 N.m.** The program's speed limit is 5 degrees per second.

## One knee
1. Lift the thigh forward to about 90 degrees and hold it there. The lower leg then hangs nearly straight down, so 5 N.m are enough. With the thigh hanging down they might not be.
2. Bend the knee at 5 degrees per second. The other knee stays below 90.
3. It has touched when the knee has stood still for 0.5 s (less than 0.1 degrees) at the 5 N.m limit. Read the angle.
4. Go back 10 degrees. Do it three times.
5. Straighten the knee, lower the thigh. Then the other knee.

**Stop at once, press the button,** if the knee gets past 113 degrees by its own reading, stops anywhere before 105, jerks, or anything else moves.

## Is the value good?
| Check | Good | Otherwise |
|---|---|---|
| Three touches of one knee | within 0.2 degrees | don't store, look for play or something loose |
| Each knee against the drawing, 110.5 | **at most 1.5 degrees off** | **don't store, look for the cause** |
| Left against right | **at most 1 degree apart** | **don't store either, look for the cause** |
| Against the last value of this knee | at most 0.2 degrees changed | look for a dent in bars and pockets: 0.1 mm is about 0.2 degrees |

**Only when all four are good:** store the middle one of the three. Limit = that angle minus 3.5, never more than 107. Put the torque limits back and read them back.

| Date | Robot | Left, three values | Right, three values | Stored left / right | Why it was done | Names |
|---|---|---|---|---|---|---|
| | | | | | | |

**Open:** whether the knee motor still knows its angle after the power was off. Until that is checked, every start compares the angle with a leg hanging straight, and more than 1 degree off means no movement past 90.
