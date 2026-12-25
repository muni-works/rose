# Lymb mini: putting one arm together

**DO NOT MAKE YET.** Worked out from the drawings, never built. Parts: [MINI-PARTS.md](MINI-PARTS.md). Reasons and strength: [SHEET.md](../study/layout/SHEET.md).
Written for the right arm. "Front" is the robot's front, "outside" is away from the body.

**Tightening.** Only three values are set: **2.9 N·m** for the shoulder plate's M4, **25 N·m** for J2's bearing pin (provisional), **0.8, then 1.5 N·m** for part 5's M3 on J4 (provisional). **Every other torque is open** until the threads in real motors are measured. It says "open" there.

**Every screw into a motor:** turn it down to its head by hand first. If it stops early, it's too long and clamps nothing. All 12.9, crosswise.

## Before
- Measure the thread depths in the real motors, then cut the hand's six M4x45 to 41.4 mm.
- Give each motor its CAN ID and let it turn once, alone on the bench.
- Cut the bush to 7 mm, take off the burr, press it into part 2's rear cheek.
- Press the four 3 mm pins into the cup.
- Tape on every metal edge the wires touch: part 2's slot, its hub and the radius under its floor, the rear cheek, both ends of the bearing pin, the front plate, the cup's notch.
- Wires are bare at both ends, no plugs yet. None fits through the slot or the pin.

## Shoulder
| | step | screws | torque |
|---:|---|---|---|
| 1 | J1's motor behind the shoulder plate | 9x M3x12 countersunk | open |
| 2 | Two hardened 4 x 10 pins through the stop block's foot into the plate. Plate and block onto the uprights. Screws, threads and the touching faces **free of oil**, Loctite 243 in the thread and under each head. Paint mark over each head | **all new:** 5x M4x20 plate only, 3x M4x25 through the block, 1x M4x12 block to plate | first 1.5, then **2.9** |
| 3 | Lay the four chest wires as a flat coil on the plate, about 585 mm of each. Push their ends through part 2's slot | | |
| 4 | Three 4 mm pins, then part 2 onto J1 | 6x M4x20 cap head, from between the cheeks | open |

## Upper arm
| | step | screws | torque |
|---:|---|---|---|
| 5 | On the bench: J3's motor into the cup from behind | 6x M3x10 countersunk | open |
| 6 | J2's motor onto part 3's front plate. Two of its nine threads stay empty | 7x M3x12 countersunk | open |
| 7 | Front plate onto the cup and its two pins | 2x M3x12 at the ring, 2x **M3x8** at the posts. Longer ones press into J3 | open |
| 8 | Slide this into part 2 from the open side, pushed 2 mm to the back. Only works without the rear plate | | |
| 9 | Rear plate in between J2's motor and part 2's cheek, onto its two pins | 2x M3x12, 2x **M3x8** | open |
| 10 | J2's six screws through part 2's front cheek, **only loose** | 6x M4x12 low head | not yet |
| 11 | Bearing pin from the back, through the bush into the rear plate. 10 mm hex key, thread locker, paint line over pin and plate | its own M16x1 | **25** |
| 12 | Now tighten J2's six screws | | open |
| 13 | Both soft arcs into the channel, hooks in their notches, lid on, thread locker | 4x M3x8 countersunk | open |
| 14 | Wires round the rear cheek, a flat coil over the lid (about 310 mm of each), through the bearing pin, between the motors to the front, through the cup's notch | | |

## Elbow and forearm
| | step | screws | torque |
|---:|---|---|---|
| 15 | Part 4 onto J3's output. J4 mustn't be on yet | 6x M3x18 low head | open |
| 16 | J4's motor onto part 4 | 4x M3x8 cap head, from the back | open |
| 17 | Stop ring onto J4, two 3 mm pins. The thread behind the solid block stays empty | 5x M3x6 countersunk | open |
| 18 | On the bench: J7's motor onto part 5. The key reaches two screws through the channels in the beam | 4x M3x16 cap head | open |
| 19 | Printed clip onto J7's front, saddle on the rim of part 5's disc, on the outer side. Left and right saddle are different | 2x M3x6 countersunk for the clip | open |
| 20 | Two soft elbow pieces into the ring, one at each end, each behind its small bump | | |
| 21 | Part 5 onto J4, a drop of thread locker each | 6x M3x12 low head | 0.8, then **1.5** |
| 22 | Crimps and plugs: short branches to J2 and J3, then J4's plug with the chest's wires and the four 300 mm wires to J7. J7's plug also takes the four 540 mm wires to the hand | | |
| 23 | Ties at the saddle and the clip. Spacer onto J7's pins, three 4 x 8 pins in its other end. Wind the wires round it, 420 mm, tie | | |
| 24 | Solder the hand's four wires to its pins (skul's part), then the hand's arm half and the spacer onto J7 | 6x M4, cut to 41.4 | open |

**Then by hand, no power:** every joint over its whole way, nothing rubs, no wire pulls. It should stop at:
| J1 | J2 | J3 | J4 |
|---|---|---|---|
| -80 and 185 | -12.5 and -190.5 | -137 and 137 | 6 and 113 |

## Covers, in this order
| | cover | arm held at | goes on from | held by |
|---:|---|---|---|---|
| 1 | shoulder, both halves | hanging | front and rear | 2 snaps |
| 2 | upper arm, shell | hanging | outside | |
| 3 | upper arm, lid | swung up sideways, J2 at -135 or further | body's side | 2x M2.5x10, 2 snaps |
| 4 | elbow, shell | elbow as straight as it goes | outside | |
| 5 | elbow, lid and small cap | the same | body's side | 1x M2.5x10, 3 snaps |
| 6 | forearm, shell | elbow bent as far as it goes, 113 | outside | |
| 7 | forearm, lid | elbow as straight as it goes, 6 | body's side | 1x M2.5x10, 3 snaps |

The shoulder comes first, its halves don't pass the upper arm's cover. The elbow's cover comes before the forearm's.

## Left arm
Same order, mirrored. Three things are different:
- **Part 5 and the stop ring have a left and a right version that almost fit the other side.** Check the mark.
- Turn J1's output by 60 degrees before step 4, then part 2's pins fit.
- Bearing pin, arcs, elbow pieces, spacer, clip and saddle are the same parts as on the right. The bearing pin's thread is right-handed there too. The winding round the spacer runs the same way as on the right, not mirrored.

## Power
**J4, J7 and the hand get no power yet,** not from the port and not from the battery. The written procedure for the bench supply doesn't exist yet: [LIMITS.md](../study/layout/LIMITS.md). A hand goes on or off only with pack and bench supply unplugged.

## Not settled
- All torques marked open.
- Which crimp barrels, and whether they fit beside the motors.
- Whether real wires pass the slot, the rear cheek and the front plate. The mock-up shows that before any metal is made.
