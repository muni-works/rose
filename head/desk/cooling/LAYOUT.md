# Head layout rules agreed so far

Calculated, not measured. Positions are in the head frame: +x face, +z crown, neck axis at x 4.

## Plugs the user opens

- **Mini:** neck plug on the -y side of the yaw motor, battery plug on the +y side. The board's half of each stays fixed on the spine and goes into the shell with it. The other half is pushed on from below, with the base off.
- **Mini, neck plug (Micro-Fit 43020-1201 stays, positions open until nogn and gryp confirm):** upright. Space x -8 to 11.9, y -41 to -30, z 37 to 92, so 1.0 mm spare in width and 1.3 mm in thickness over 18.85 x 9.65. The latch isn't known yet. The mated pair takes z 57 to 92, and below it is room for the neck wires' bend. The battery plug has the same space on the +y side.
- **Mini, neck wires to the board:** up from the plug at y -41 to -37.5, then over the battery leg as a bundle, y -44 to -37, z 116.5 to 125, and over the board's y 56 edge at board x 69 to 78. **Not solved yet:** 17 wires need about 65 mm2 there, and only about 50 are free beside the pack box. It works if the pack box ends at y -31 on this side instead of -36.2. `wirepath.rs`.
- **Pro, neck wires:** over the same edge at board x 62 to 85 (z 130 to 153), then down between bulkhead and battery plug, x -44 to -36.5, y -40 to -29, to the plug under the board.
- **Fan:** its lead has a plug at the fan, on both sizes. Assembly: fan and collar into the shell, spine up to just below its seat, join the fan plug, push home, four spine screws, neck and battery plugs, base. Taking the fan out is the reverse. Open the fan plug before pulling the parts apart, never pull on the wires.
- **Pro:** battery plug beside the head board on the -y side, x -60 to -45, y -40.5 to -29, z 73 to 128. Neck plug under the board, x -60 to -37, y -5 to 35, z 49 to 67.
- **Requirement, pro:** the final base keeps a removable rear cap, so the battery plug can be reached without taking the head off its neck.
- **Conflict:** the one-piece base proposal joins the cap to the base. That works on the mini. On the pro it would remove the cap, so the pro needs a two-piece base or another way to the plug.

Space per side on the mini for a loose plug pushed up last, from z 37 to 90, wires' bend included. 1.5 mm to the shell, 1 mm to everything else. The narrowest point is the shell's bottom rim, so the length doesn't matter. `plugpath.rs`.

| Width (x), starting at x -8 | Thickest plug (y), starting at y 30.5 |
| --- | --- |
| 15 mm | 11.5 mm |
| 18.85 mm (Micro-Fit 43020-1201, 9.65 thick) | 11.1 mm |
| 21 mm | 10.8 mm |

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

Run time at 47 W, from hart, down to nogn's clean shutdown: about 31 min new and 25 aged with the pack's measured resistance, 21 and 17 with nogn's interim limit of 3.60 V per cell.

## Can it be put in and taken out?

Check every layout, mini and pro, with fan, plugs and cables in place:

- `putin.rs` against the exported mesh.
- `putin2.rs` straight from the numbers in the Loon source, without a mesh. Needed because vcad can export a wrong mesh that still passes a mesh check.
- Taking out is the same path backwards. Tilting the parts isn't tried. The battery leads are a guessed loop at the top end of the board, in `putin.rs` only.

| Shell | Result |
| --- | --- |
| Mini in #62 | Doesn't go in: fan against rear base posts and chin stop |
| Mini on this branch | Goes in with 1.5 mm to spare by the numbers. By the fresh mesh 1.3 mm, at the pack box corner, and 1.4 mm at the board's top corner. A small rounding of both corners gives 1.5. With the board's halves of both plugs in place |
| Pro in #62 | Doesn't go in: a 60 x 60 x 25 fan behind the cooler hits the rear base posts by about 7 mm |
| Pro on this branch | Goes in with 1.5 mm to spare, plugs attached, by the numbers and by the fresh mesh |

**The shells on this branch are trials and must not be printed.** They stay out of #62 until Cam answers on the base.

**The opening, and so the outside, is the same as in #62 on both sizes.** What makes the room:

- **The fan is fixed in the shell** and goes in first, alone. The rest slides up in front of it. Mini: x -63 to -53, z 67 to 117. Pro: x -92.5 to -67.5, z 82 to 142. That leaves 2 mm (mini) and 1.5 mm (pro) between fan and cooler, to be closed with a soft lip. How the fan is held isn't drawn yet, and its lead needs a plug.
- **Mini:** No rear base posts, no chin stop, front spine posts at x 19.5 instead of 16. The one-piece base is a condition, and it's then held at the back by the rear spine screws; the base file still shows its old rear posts. Battery legs at y 33.1 instead of 33.5.
- **Pro:** rear spine posts at y 48.5 instead of 46. Chin stop, rear base posts and two-piece base stay. The brake space ends at y -39.5 instead of -45, because it has to pass the front spine post.

## Drip lip

- **Mini:** `../loon/skul-mini-fan-collar.loon`, a soft ring between the fan and the round grille, about 1.9 cm3. It widens from 24 mm radius at the fan to 26-29 mm at the wall, so nearly all the holes stay open.
- Its floor slopes down to the grille at 30 degrees and meets the wall at z 64.0. The lowest holes reach down to z 62.4, so water runs out there.
- It's drawn for grille version B. It goes in with the fan, so it isn't in the way of the rest.
- **Pro:** all openings face down, so it needs no drip lip there, only a seal between intake and outlet.
- The ring must not swell or droop when hot, and must not reach the fan blades. It sits on the outside of the fan's frame and widens away from the blades. The material needs a heat rating well above 60 C and its own flame rating; a stiff backing ring at the fan side is the way out if it's too soft. To be shown on the bench: an hour at 60 C, then check the gap to the blades.

## Shutdown

- The computer that plans the body's motion sits in the head. The head does the sit before it shuts down.
- Shut down only after "done" from a sit: nerv's "joints still" and the head's "sitting". Wait for nerv's confirmation 3 s in total, not per try.
- Fan stopped: start the sit at once, cancel it if the fan comes back. Head off by 30 s, nogn's hardware cut at 40 s or later.
- Cell at 54 C: up to 50 s for the sit and 20 s for the shutdown.
- All these times are unproven. Nobody has measured a sit or a shutdown.
- Until a safe end without the head is proven, the robot walks only with an overhead support.
