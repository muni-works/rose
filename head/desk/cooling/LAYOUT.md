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

| Mini, 15 W mode, everything on, no charging, 25% less air | Holds up to a room of about |
| --- | --- |
| Airflow alone, any battery | 25 C |
| With new battery, 60 mOhm per cell | 25 C |
| With aged battery, 90 mOhm per cell | 21 C |

The cell resistances are guesses until a real cell is measured.

| Mini, 10 W mode, 25% less air | New battery | Aged battery |
| --- | --- | --- |
| Realistic load, 28 W with slow head motion | 32 C room | 26 C room |
| Worst case, 39 W (nogn's 36 W and slow head motion) | 22 C room | 13 C room |

## Getting the electronics into the mini shell

`slide.rs` moves the spine, with motor, battery, board, heatsink and fan, up into the shell.

- **Shell in #62: it doesn't go in.** The fan hits the two rear base posts at x -51 by 5 mm, and the chin stop by 3 mm.
- **Trial shell, not committed:** no rear base posts, no chin stop, front spine posts at x 19.5. It goes in, but with only 0.2 mm at the rear corners of the base opening. Those corners need about 1.5 mm more.
- The base would then be held at the back by the rear spine screws instead of its own two.
- The pro hasn't been checked.

## Shutdown

- The computer that plans the body's motion sits in the head. If the head goes dark, the body can't finish a sit.
- Shut down only after "done" from a sit. Wait for a confirmation at most 3 s.
- Fan stopped: start the sit at once, cancel it if the fan comes back. Head off by 30 s, nogn's hardware cut at 40 s or later.
