# Neck motor layout: needs a decision (STUDY)

**skul's layout doesn't fit, at any chuk depth. The one that fits changes how the neck looks.** Nothing here is for fabrication, and no bracket is drawn yet.

![Today outside and cut open, the alternative outside, cut open, and at 45 degrees down](neck_layouts.png)

Left to right: today outside, today cut open, the alternative outside, cut open, and at 45° down. Motors are blue, posts orange.

| | skul's layout | alternative |
|---|---|---|
| Tilt | RS00 inside the collar | RS00 up in the head, 63 mm above skul's zero |
| Turn | RS00 in the head | **EL05 inside the collar**, output down |
| Fits in the collar | **no**: the motor's corners reach r 38.6 and the collar is r 36 at its waist, so they poke out | yes |
| Range without clashes | none. The post also hits the collar from 30° down | **tilt -20 to 45°, yaw ±57°** (56 poses, 1 mm grid) |
| Collar | as today, 61 mm tall | **24 mm shorter**, or the chin hits it from 25 to 30° down |
| Look | as today | **a 35 mm open gap under the head** (11 mm today), with the post and motor visible |
| Chuk seat | 12 mm deeper | today's depth works |
| Tilt torque to hold the head at 45° (1.7 kg, estimate) | 1.4 N·m | 0.5 N·m. RS00 holds 3.6 |
| Yaw cable slack | no space | an 11 mm ring around the EL05. Looks enough for one loose turn, not drawn yet |

At 49° the skull touches the yaw motor by 10 mm³, so the limit is 45° unless something is trimmed.

**Other ways out:** a collar of about r 42 or more around skul's layout, which also needs a wider top for the post, or a soft cover over the gap in the alternative. Neither is modelled.

**What the sweep includes:** real motor bodies from `shared/robstride.loon`, skul's skull shell and collar, the torso pocket and the head plate. **What it doesn't:** motor plugs, brackets, screws, cables in the alternative, and the skull's internals. The RS00 in the head takes about the space skul's yaw motor had, but skul has to confirm that.

## Loads (estimates)
The head has never been weighed. I used 1.7 kg for pro, with its centre 144 mm above the chuk face. Robot: 22 to 32 kg.

| case | load at the chuk | result |
|---|---|---|
| Lifting the robot by the head, 32 kg, doubled for a jerk | 630 N pull | **chuk OK**: claws at about 70 MPa, 6061 yields at 276 |
| Knock or whiplash | 2.4 N·m per g | claws yield at about 33 N·m, or **14 g sideways**. That's 9 g with a 1.5 safety factor |
| Robot topples and lands on its head, 6.3 m/s, 20 mm to stop | 1.7 kN from the head alone, about 10 kN with 10 kg of robot behind it | **not survivable**. Something should be chosen to break first |

- **Unknown, and it could be the weakest link:** RobStride gives no load rating for the output bearings. The EL05's output threads are only 3 mm deep.
- The claws were checked in simple bending only. The leaf springs and motor screws aren't checked yet: that needs the bracket.
- Mini isn't covered: it has no chuk or neck design yet.

## Rerun
`node neck_study.mjs 1 -20,-10,0,10,20,30,40,45 -57,-38,-19,0,19,38,57 10` (about 2.5 min). Layout 0 with no other arguments is skul's. `node neck_layouts.mjs` redraws the picture.
