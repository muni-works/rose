# Head layout rules agreed so far

Calculated, not measured. Positions are in the head frame: +x face, +z crown, neck axis at x 4.

## Plugs the user opens

- **Mini:** neck plug on the -y side of the yaw motor, battery plug on the +y side. Both are opened with base and spine out.
- **Pro:** battery plug beside the head board on the -y side, x -60 to -45, y -41 to -29, z 73 to 128. Neck plug under the board, x -51 to -37, y -5 to 28, z 50 to 66 (proposal).
- **Requirement, pro:** the final base keeps a removable rear cap, so the battery plug can be reached without taking the head off its neck.
- **Conflict:** the one-piece base proposal joins the cap to the base. That works on the mini. On the pro it would remove the cap, so the pro needs a two-piece base or another way to the plug.

Largest box per side on the mini, wires' bend included in the length. 1.5 mm to the shell, 1 mm to everything else:

| Length (z) | 12 thick (y) | 13 thick | 14 thick |
| --- | --- | --- | --- |
| 30 mm | 31 wide (x) | 29 | 25 |
| 35 mm | 30 | 26 | 22 |
| 45 mm | 18 | 18 | 18 |
| 50 mm | 18 | 18 | 8 |
| 55 mm | 18 | 6 | 2 |

## Heat

- Charging always stops first. Then the module slows, then 10 W mode with slow head motion, then cameras off.
- Cameras go off only after nerv confirms the robot stands still or sits.
- Back up one step only after the cells have cooled about 3 C.
- Clean shutdown at a cell reading of 54 C. hart's pack cuts off at 57 C after 20 s, whatever else happens.

Working cell for the mini: Molicel P28A, 30 mOhm new and 45 mOhm aged. The aged figure is a guess, and no cell has been measured. `p28.rs`.

| Mini, no charging, 25% less air | Battery load | Air and module allow | New cells allow | Aged cells allow | Room limit, new / aged |
| --- | --- | --- | --- | --- | --- |
| 15 W mode, everything on, 33 W heat in the head | 41 W | 26 C | 34 C | 31 C | **26 / 26 C** |
| 10 W mode, realistic, 28 W | 36 W | 34 C | 37 C | 34 C | **34 / 34 C** |
| 10 W mode, worst case, 39 W | 47 W | 25 C | 31 C | 26 C | **25 / 25 C** |

Rounded down. With this cell the airflow sets the limit, also with an aged pack; the two are about equal at 28 W.

## Can it be put in and taken out?

Check every layout, mini and pro, with fan, plugs and cables in place:

- `putin.rs` against the exported mesh.
- `putin2.rs` straight from the numbers in the Loon source, without a mesh. Needed because vcad can export a wrong mesh that still passes a mesh check.
- Taking out is the same path backwards. Tilting the parts isn't tried. The battery leads are a guessed loop at the top end of the board, in `putin.rs` only.

| Shell | Result |
| --- | --- |
| Mini in #62 | Doesn't go in: fan against rear base posts and chin stop |
| Mini on this branch | Goes in, 0.6 to 0.7 mm to spare with plug boxes of 45 x 16 x 12 mm. 0.4 to 0.5 mm with 18 mm wide boxes |
| Pro in #62 | Doesn't go in: a 60 x 60 x 25 fan behind the cooler hits the rear base posts by about 7 mm |
| Pro on this branch | Goes in, 0.6 mm to spare from the numbers and 1.2 mm from the mesh, with the two limits below |

**The shells on this branch are trials and must not be printed.** They stay out of #62 until Cam answers on the base.

- **Mini:** no rear base posts, no chin stop, front spine posts at x 19.5, rear corners of the opening at y 25.6 instead of 24.1. The one-piece base is a condition. It is then held at the back by the rear spine screws; the base file still shows its old rear posts.
- **Pro:** rear base posts at (-70, 37) instead of (-74, 26), rear spine posts at y 48.5 instead of 46, rear edge of the opening 1.6 mm further back. The chin stop stays.
- **Pro limits:** the brake space ends at y -39.5 instead of -45, because it has to pass the front spine post. The battery plug ends at y -40.5 instead of -41. The fan stands at x -91.5 to -66.5.

## Shutdown

- The computer that plans the body's motion sits in the head. The head does the sit before it shuts down.
- Shut down only after "done" from a sit: nerv's "joints still" and the head's "sitting". Wait for nerv's confirmation 3 s in total, not per try.
- Fan stopped: start the sit at once, cancel it if the fan comes back. Head off by 30 s, nogn's hardware cut at 40 s or later.
- Cell at 54 C: up to 50 s for the sit and 20 s for the shutdown.
- All these times are unproven. Nobody has measured a sit or a shutdown.
- Until a safe end without the head is proven, the robot walks only with an overhead support.
