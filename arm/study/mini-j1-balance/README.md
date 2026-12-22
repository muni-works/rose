# Mini J1: a spring to carry part of the arm? (2026-12-22)

**No, not for the first mini.** It would save real heat, but it doesn't fit in the shoulder as drawn. **Holding the load with a bent elbow saves about as much and needs no parts.**
On paper only: calculated or estimated, nothing measured or drawn. RS02 at J1, arm level, 0.35 kg, unless noted.

## What it would save
| J1 carries | heat per arm | windings above the mount | rails, both arms out for long |
|---|---:|---:|---:|
| 6.3 N·m, no spring | 29 W | 104 °C | 92 °C |
| 4.3, spring takes 2 | 13 W | 49 °C | 68 °C |
| 3.8, spring takes 2.5 | 10 W | 38 °C | 63 °C |
| 3.3, spring takes 3 | 8 W | 29 °C | 59 °C |

The rail temperatures are a straight line through rose's two rough results (57 W gives 92 °C, 13 W gives 57 °C; fan, 35 °C room). Our limit is 60 °C. Even 3 N·m only just gets there.

## Does it fit? No
- **A plain coil spring round J1 is the wrong shape.** It has to push hardest at level and not at all when the arm hangs. A plain spring that gives 2.5 N·m at level pushes with about 5 N·m on a hanging arm, so J1 makes 18 W while resting.
- **The right kind** is a spring pulling a cable between a point above J1 and a point on the arm. For 2.5 N·m, with both points 40 mm from the axis, that's about 1.6 N/mm, 80 mm of travel, 125 N and 5 J.
- **The cable is in the way:** when the arm hangs, it has to run straight across J1's axis, where J1's output and part 2 are. It would need a crank or gears beside the shoulder.
- **The spring is about 150 mm long with its travel** (estimate). The planned end-stop springs already need the space round J1, and rose has only about 9 mm between an RS02's back and the pack.
- **Weight:** about 0.15 to 0.3 kg per arm (guess), plus a spring, cable, crank, bearing and guard.

## The coordinator's other questions, for 2.5 N·m
- **End stops:** it helps in a fall. From +170° to −65° the arm brings 5.3 J instead of 8.9 into spring C. It makes the front stop slightly worse, because it pushes the arm up.
- **Sudden sit:** no problem on paper. Gravity still wins, 3.8 against 2.5 N·m, and swinging down from level in 1 s takes only about 2 N·m (estimate).
- **If it breaks:** the arm doesn't drop, because J1 can hold 6.3 N·m by itself (the holding limit is 8.5). J1 heats up as today, so the controller has to notice and go back to the 1-minute rule. A loose cable could jam J1.
- **Power off, arm straight:** it still falls and hangs, only more slowly.
- **Power off, elbow folded more than about 105°, nothing in the gripper:** the spring is stronger than the arm's weight, so **the arm can rise by itself.** That's a new hazard.

## What keeps an RS02 cooler instead
**1. Bend the elbow. Recommended.** No parts.
| pose, 0.35 kg | J1 | heat in J1 | windings above the mount | rails, both arms |
|---|---:|---:|---:|---:|
| straight out | 6.3 N·m | 29 W | 104 °C | 92 °C |
| upper arm level, forearm straight up or down | 3.6 | 9 W | 34 °C | 62 °C |
| **upper arm hanging, forearm level** | **2.8** | **6 W** | **21 °C** | **56 °C** |

- Rose's own sum gives about 55 °C for the last pose. Both sums are rough (±50 %), so it isn't safe until measured.
- **In that pose J4 becomes the limit, not J1.** It also carries 2.8 N·m and makes about 10 W, which stays in the arm. See below.
- So: carry things with the elbow bent, and reach straight out only for the moment it's needed. The 1-minute rule covers that.
- These poses still have to be checked against the body and the sudden-sit rule. A forearm held level in front is one of the poses the sit has trouble with if it points inward.

### How long J4 can hold the forearm
One RS00 with 0.35 kg, in a 35 °C room. Rough: the motor and part 4 as one lump, 10 W/m²K outside, 5 inside a shell, 2 W for its electronics. **Not measured.** Our limit for the windings is 120 °C.

| forearm | J4 | heat in J4 | no shell: windings after long | closed shell: time to 120 °C |
|---|---:|---:|---:|---:|
| level | 2.8 N·m | 10 W | 115 °C, almost no margin | **about 30 min** |
| 45° up or down | 2.0 | 5 W | 81 °C | about 90 min |

- **Proposed until measured: forearm level with 0.35 kg for at most 10 minutes,** starting cool, then let it hang. J4's metal is then at about 60 °C.
- **For longer, raise or lower the forearm to 45°.** That halves the heat in J1 and J4 alike. In a closed shell even that isn't unlimited.
- **The elbow needs moving air or openings in the shell** if the arm is to carry things for long. A closed plastic shell keeps the heat in.
- **Hot to touch:** held for long, the bare metal at the elbow gets well over 60 °C.
- J4's temperature has to limit this in software, like J1's.

**2. A better heat path from the mount into moving air: useful, but not enough alone.**
- Straight out with 0.35 kg, the windings sit about 104 °C above the mount. To stay under our 120 °C, the mount would have to stay at 16 °C. **No heat sink does that in a warm room.** It only makes the allowed time longer.
- For an **empty** arm straight out (4.7 N·m, 16 W) it does help: the rails would reach about 72 °C, and it takes about a third less thermal resistance to get to 60.
- Cheap steps when the chest is drawn: bare metal and thermal paste between motor and rail, no paint there, and the fan's air over the rail beside J1.
- Air straight over the motor's back might cool the windings more directly. RobStride gives no figure, so measure it with the bench test of J1 holding 6.3 N·m ([MINI-POWER.md](../../build/MINI-POWER.md), bench list 6).

**Look at the spring again** only if Cam wants loads held straight out for minutes at a time, and then together with a new shoulder.
