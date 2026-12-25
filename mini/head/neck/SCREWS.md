# Every screw in the head and at the nod joint, against its hole

Read from the drawings, nothing tried on real parts. Threads and depths of the motors are from the maker's drawing: **measure them first.**

| Where | Screw | Goes through | Goes into | In thread | Result |
|---|---|---|---|---|---|
| Computer, 4 | **M2.5 x 8** cap head (4.5 across) with thread lock already on it, **on a small coil spring,** see below | spring 3.2 long when set, board 1.6, hole about 2.75 | brass insert M2.5, hole 4.0 x 3.7, room for the tip to 4.7 | about 3.2 | **was wrong:** 2.5 holes meant for M3, which doesn't pass the board |
| Shell's front half, 2 | **M3 x 16, low head** (5.5 across, 2.0 high) | its lug, arm, 3.4 holes, seat at z 45.5 | plain nut in the arm's pocket, 5.6 wide, washer 9 across under it | whole nut, tip to z 61.5, pocket open to 65 | new: hidden, the rear half covers it |
| Shell's rear half, 2 | **M3 x 20, low head** | its post, 3.4 hole, seat at z 38; pad on the arm | plain nut from above in the pad, washer 7 across pushed in from behind | whole nut, tip to z 58 | new: under the head, behind the neck |
| Cameras, 4 each | **2.0 x 6** for plastic | camera board, 2.2 holes | shell's posts, 1.7 pilot | about 5 | **was wrong:** 2.2 doesn't pass a 2.2 hole freely. A 2.0 screw bites less in 1.7: try one in the real plastic |
| Battery's rear holder, 2 | **M3 x 8** self-cutting | holder's ear 3.2, 3.4 hole | shell's posts, 2.5 pilot, 9 deep | about 4.8 | new, not tried |
| Left arm on the motor's disc, 4 | M4 x 8 cap head | steel sleeve 5 long, 6 across, in a 6.06 hole; head in a 7.66 hole | motor's disc, 3.5 deep | 3.0 | fits, 0.5 left before the bottom |
| Right arm's pin, 1 | M4 x 8 flat head | tray 2.0, hole 4.4, sunk from the inside | the steel pin, 8 deep | 6 | fits |
| Nod motor, left, lower 2 | M3 x 8 flat head | tray 3.0, hole 3.2 | motor's front, 7 deep | 4.9 | fits. 0.8 Nm, degreased, see the README |
| Nod motor, left, upper 2 | **M3 x 10** flat head | tray 4.5, hole 3.2 | motor's front, 7 deep | 5.4 | fits. The same |
| Nod motor, right, 3 | M3 x 10 flat head | tray 2.0, hole 3.4, shim washers | motor's back, about 10 deep | 8 | fits |
| Tray on the turn motor's disc, 6 | M4 x 8 flat head | tray's floor | motor's disc, 3.5 deep | 3.2 | fits, only 0.3 before the bottom |
| Turn stop, 1 | M3 low head, 5.5 x 2.0 | nothing | turn motor's fixed front | by its depth | length after measuring |
| Neck's cover, 2 | **M3 x 4** cap or button head, washer 9 across, 0.8 thick | cover's block 1.2 thick, 3.2 hole | square nut 5.5 x 1.8 in the block | whole nut | **no longer screw,** the tip ends 0.8 above the still motor. Thread lock, 0.2 Nm, not tried |

**Spring under each of the computer's four screws.** In a push the two arms move against each other, and a board screwed down tight gets bent by them. On springs it can tilt.

- **Spring: Murphy and Read (Mr. Spring) MCE02001, stainless,** from the maker's 2015 catalogue, not ordered: 4.57 across, wire 0.51, free length 6.35, about 2.39 pressed flat, 3.12 N/mm (all ± 10 %). The maker wants it used between 15 and 85 % of its travel.
- **Set by length, not by torque: 3.2 ± 0.2, that's 9.8 N ± 0.6,** 80 % of its travel, 85 at the short end. The screw stops nowhere, thread lock that is already on it holds it.
- Its outside with the most tilt and slide, and off centre on the screw, stays within 2.9 of the hole's middle. The nearest part is 3.4 away. **Pads can't be seen in the 3D file, look at the real board.**
- The brass stands 0.1 to 0.2 over the plastic, so the board rests on brass only and can tilt.
- A flat wave washer is too stiff for this: by hand a few degrees of screw turn change it by several newtons.
- **Shaking and falls, by hand:** the four hold the computer down (0.176 kg by a review, not weighed) to about **23 g.** Sideways it slides by up to 0.15 from about 4.6 g on. Lifted 0.8 the springs are flat and the screws hold it. A stop from more than about 0.6 m/s, that is a drop of 20 mm onto the head's back, gets it there. Then 0.50 is left to the shell, slide included, if the shell isn't pushed in at the same time. **A real fall on the head does both, that isn't covered.** Plugs ride with the board; every cable needs 2 of slack.
- **Walking, simulated at the top of the neck:** a normal step up to 3 g, a hard heel strike 12 g up and down and 9 sideways for 2 ms. So it holds down with about twice to spare, but at a hard heel strike it can slide its 0.15 now and then. **Look for rubbing on brass and board after the first hours of walking.** Falls, simulated at the same place, highest of 48 each: on the hoist 37 g over 2 ms and 29 over 5, only 1 of 144 goes over 23 g for 5 ms. Free fall up to 154 g over 2 ms, nearly every one goes over 23. There the springs go flat and the screws catch the board, by hand with up to about 130 N on each (0.176 kg, 150 g, doubled for the gap). Whether the board survives that isn't shown: **accepted on the hoist only, open before the robot ever leaves it.**
- The board can slide by the play in its holes, about 0.15 each way. That is counted in the room to the shell, see the README.

The speaker is held by silicone, the CAN adapter by a strap, the head's rear pegs by their fit.
