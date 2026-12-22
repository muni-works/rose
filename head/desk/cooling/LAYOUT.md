# Head layout rules agreed so far

Calculated, not measured. Positions are in the head frame: +x face, +z crown, neck axis at x 4.

## Plugs the user opens

- **Mini:** neck plug on the -y side of the yaw motor, battery plug on the +y side. The board's half of each stays fixed on the spine and goes into the shell with it. The other half is pushed on from below, with the base off.
- **Mini, neck plug (Micro-Fit 43020-1201 stays, positions open until nogn and gryp confirm):** upright. Space x -8 to 11.9, y -41 to -30, z 37 to 92, so 1.0 mm spare in width and 1.3 mm in thickness over 18.85 x 9.65. The latch isn't known yet. The mated pair takes z 57 to 92, and below it is room for the neck wires' bend. The battery plug has the same space on the +y side.
- **Mini, neck wires to the board:** up from the plug at y -41 to -37.5, then over the battery leg and the board's y 56 edge at board x 69 to 78. hart ends the pack box at y -31 on this side, which gives 67 mm2. With thin-wall wire (nogn: up to 1.32 mm outside for 7 power wires in 20 AWG, 0.99 mm for 10 signal wires in 24 AWG, SAE AS22759/32, from the maker's sheet) the wires need about 39 mm2 including room to put them in. Ordinary wire (I took 2.3 and 1.3 mm) needs about 95 and does not fit. The pack box keeps its +y end and long sides open for hart's wires. Keep at least 45 mm2 free, in case the power wires become 1.5 mm. Thin-wall wire only above the plug; through the neck gryp uses flexible fine-stranded wire.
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

- Charging always stops first. Then the module slows, then 10 W mode with slow head motion, then slow motion with pauses, then no head motion at all, then cameras off.
- Cameras go off only after nerv confirms the robot stands still or sits.
- Back up one step only after the cells have cooled about 3 C.
- Clean shutdown at a cell reading of 54 C. hart's pack cuts off at 57 C after 20 s, whatever else happens.

Working cell for the mini: Molicel P28A, 30 mOhm new and 45 mOhm aged. The aged figure is a guess, and no cell has been measured. `p28.rs`.

**The one room table for the mini. Use the first result column for decisions.** No charging, 25% less air, slow motion without a break, middle guesses for the motor's heat, new / aged battery. Rounded down. `spineplate.rs`.

| Case | Battery load | Air and module allow | **No plate: use this** | Only with an aluminium spine | Only with 60 cm2 a side of plate |
| --- | --- | --- | --- | --- | --- |
| 15 W mode, everything on, 33 W heat in the head | 41 W | 26 C | **26 / 26 C** | 26 / 26 C | 26 / 26 C |
| 10 W mode, realistic, 28 W | 36 W | 34 C | **32 / 29 C** | 33 / 30 C | 34 / 31 C |
| 10 W mode, worst case, 39 W | 47 W | 25 C | **25 / 21 C** | 25 / 22 C | 25 / 24 C |

The cells next to the motor count.

Run time at 47 W, from hart, down to nogn's clean shutdown: about 31 min new and 25 aged with the pack's measured resistance, 21 and 17 with nogn's interim limit of 3.60 V per cell.

## Yaw motor beside the battery legs, mini

`yawheat.rs`. From RobStride's manual: standby at most 0.9 W, 1.48 N m per A. Guessed: heat loss at the housing, air 5 C above the room beside the motor, friction when turning slowly. Heat flowing into the neck is left out, which makes the result too warm.

| Middle guesses | Motor heat | Housing, 25 C room | Housing, 35 C room | Cell beside it |
| --- | --- | --- | --- | --- |
| Standing still | 0.9 W | 38 C | 48 C | +3 C |
| Holding the heaviest mini head lying flat, 0.19 N m | 0.9 W | 39 C | 49 C | +3 C |
| Slow motion without a break | 1.5 W | 44 C | 54 C | +5 C |
| Slow motion, with an aluminium mounting plate of 60 cm2 a side | 1.5 W | 38 C | 48 C | +3 C |

- The guesses matter a lot: kind ones give 35 C for slow motion in a 25 C room, harsh ones 64 C.
- An earlier version used 0.48 N m, by mistake from the pro's 2.6 kg head. The mini's head is about 1.1 kg, at most 1.4 (`minimass.rs`).
- **45 C can't be promised.** In a 35 C room the air beside the motor is already near 40 C.
- An insulating sheet in the 1.5 mm gap takes only about a quarter off, because still air already insulates well. Taking the heat away through a metal mounting plate helps more.
- **Place for the plate:** a flat one of 60 cm2 a side has none. Best candidate is the spine wall itself in 2 mm aluminium, with the motor bolted to it: 34 cm2 a side between the battery legs, in the air channel. That brings the housing from about 44 to 41 C in a 25 C room, counting the motor side only. The leg holders must stay plastic, so the wall doesn't heat the cells. Not drawn yet.
- The temperature sensor on the cell next to the motor decides, not the one on the middle cell.
- Measure one RS00 on the bench before the pack is fixed.

## Can it be put in and taken out?

Check every layout, mini and pro, with fan, plugs and cables in place:

- `putin.rs` against the exported mesh.
- `putin2.rs` straight from the numbers in the Loon source, without a mesh. Needed because vcad can export a wrong mesh that still passes a mesh check.
- Taking out is the same path backwards. Tilting the parts isn't tried. The battery leads are a guessed loop at the top end of the board, in `putin.rs` only.

| Shell | Result |
| --- | --- |
| Mini in #62 | Doesn't go in: fan against rear base posts and chin stop |
| Mini on this branch | Goes in with 1.5 mm to spare by the fresh mesh, with pack box, wires and the board's halves of both plugs in place, and 1 to 1.5 mm rounding on the top corners of pack box and board. The numbers check now says 1.0 mm at the wire bundle and 1.25 at the board's top corner. It grows every part as a square block, which is too strict at slanted walls, so the mesh figure is the true distance there |
| Pro in #62 | Doesn't go in: a 60 x 60 x 25 fan behind the cooler hits the rear base posts by about 7 mm |
| Pro on this branch | Goes in with 1.5 mm to spare, plugs attached, by the numbers and by the fresh mesh |

**The shells on this branch are trials and must not be printed.** They stay out of #62 until Cam answers on the base.

**The opening, and so the outside, is the same as in #62 on both sizes.** What makes the room:

- **The fan is fixed in the shell** and goes in first, alone. The rest slides up in front of it. Mini: x -63 to -53, z 67 to 117. Pro: x -92.5 to -67.5, z 82 to 142. That leaves 2 mm (mini) and 1.5 mm (pro) between fan and cooler, to be closed with a soft lip. How the fan is held isn't drawn yet, and its lead needs a plug.
- **Mini:** No rear base posts, no chin stop, front spine posts at x 19.5 instead of 16. The one-piece base is a condition, and it's then held at the back by the rear spine screws; the base file still shows its old rear posts. Battery legs at y 33.1 instead of 33.5.
- **Pro:** rear spine posts at y 48.5 instead of 46. Chin stop, rear base posts and two-piece base stay. The brake space ends at y -39.5 instead of -45, because it has to pass the front spine post.

**Fan holder, mini, idea only:** a frame around fan and soft ring, two screws from below into shell posts under the fan (x -57, y +-17, up to z 66), two pins on top into ledges at z 119 to 124. The whole space x -63 to -53, |y| 25, z 55 to 125 was kept for it in both put-in checks: still 1.5 mm by the mesh.

## Space for nogn's input coil

Module side of the board, checked with everything else in place by the numbers:

- **Lower end of the board, on both heads:** up to 10 mm high over the whole width |y| 25 (14 mm for |y| 20 on the mini). It needs the module about 3.5 mm further up, because the strip is only 7.5 mm now. Best place: cool air comes in there, and it's below the fins.
- **Top end:** also 10 mm high, but neck wires and battery leads leave there on the mini.
- **Long edges, mini:** no. The spine's rear posts pass there, and tall parts block the air into the fins.
- **Back:** no spot with 6.5 mm of height on the mini. 3.4 mm at most.

## Drip lip

- **Mini:** `../loon/skul-mini-fan-collar.loon`, a soft ring between the fan and the round grille, about 1.9 cm3. It widens from 24 mm radius at the fan to 26-29 mm at the wall, so nearly all the holes stay open.
- Its floor slopes down to the grille at 30 degrees and meets the wall at z 64.0. The lowest holes reach down to z 62.4, so water runs out there.
- It's drawn for grille version B. It goes in with the fan, so it isn't in the way of the rest.
- **Pro:** all openings face down, so it needs no drip lip there, only a seal between intake and outlet.
- The ring must not swell or droop when hot, and must not reach the fan blades. It sits on the outside of the fan's frame and widens away from the blades. The material needs a heat rating well above 60 C and its own flame rating; a stiff backing ring at the fan side is the way out if it's too soft. To be shown on the bench: an hour at 60 C, then check the gap to the blades.

## Shutdown

- The computer that plans the body's motion sits in the head. The head does the sit before it shuts down.
- Shut down only after "done" from a sit: nerv's "joints still" and the head's "sitting". Wait for nerv's confirmation 3 s in total, not per try.
- Fan stopped: start the sit at once, cancel it if the fan comes back. Head off by 30 s, nogn's hardware cut after 40 to 53 s.
- The fault message for a stopped fan says "let the head cool". A spot on the shell may briefly reach 50 to 52 C.
- `fanstop.rs`, 35 C room, highest load kept up to the cut at 53 s: the shell's average rises to about 46 C on the mini and 43 C on the pro. A hot spot may be about 6 C higher on the mini, so briefly around 52 C. With the load dropped to 20 W it's about 44 and 50. The later cut adds about 1 C.
- Cell at 54 C: up to 50 s for the sit and 20 s for the shutdown.
- All these times are unproven. Nobody has measured a sit or a shutdown.
- Until a safe end without the head is proven, the robot walks only with an overhead support.

## Base stiffness, mini one-piece base

`basestiff.rs`, beam estimates by hand. 50 N push, printed PC, 60 C. The base carries no neck load on the mini: the neck holds the yaw motor on the spine.

| 3 mm plate | Gives way by | Stress |
| --- | --- | --- |
| Rear edge with air holes, no ribs | 1.1 mm | 42 MPa, too close to what a print holds |
| Rear edge with air holes, three ribs 3 x 4 mm | 0.1 mm | 10 MPa |
| Strips beside the neck hole, no ribs | 3.7 mm | 25 MPa |
| Strips beside the neck hole, one rib 3 x 4 mm each | 0.7 mm | 13 MPa |

- **So: ribs 3 mm wide and 4 mm high on the inside,** three across the rear and one on each side. On the -y side the rib is open from x -7.5 to 11.5, where the neck wires cross; that strip gives way by up to 4 mm there if pushed with 50 N, and holds.
- **Neck hole:** top edge bevelled by 1.5 mm all round, for the neck wires. Drawn, and read back from the exported mesh. ASA gives about 15% more.
- They reach z 40. The battery legs start at 41.5, so there's 1.5 mm left. In front, under the spine's ears, the side ribs are 1 mm lower. The neck wires cross over the side rib, so their bend starts at z 40, not 37.
- **Print direction: flat on z 33, ribs up.** It's noted in the Loon file. Bending then runs along the layers. Across the layers there's only 1.2 MPa of shear at the ribs' roots and 1.6 MPa of pull in a front post. Even at 10 MPa across layers (guess, about a fifth of the solid material) that's six times enough. Printed standing up, the rear edge without ribs would fail.
- The rear screws are shared with the spine: base post, spine ear, shell post. So with the base off, only the two front screws hold the spine.
- The factors for the holes are guesses. The ribs are drawn in `../loon/skul-mini-base-proposal.loon`, the air holes aren't.
- The pro isn't covered: there the load goes through metal strips, see `LIFT.md`.
