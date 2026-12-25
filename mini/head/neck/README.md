# Neck

**Drawing, do not make.** Drawn: the chuk plate, the milled tray between the motors with its stops, the printed cover. The printed arms are drawn, with the rests for the head shell. Nothing is printed or measured on a real part.

- **Both motors fit inside the agreed outside** (`layout.mjs`, by hand). The turn motor's back sits 0.6 over the claws of the chuk's arm half, so the contact wires get out between them. Tightest: 0.3 of way for the contact wires over the claws; 0.5 at the turn motor's plug.
- **Plug:** the RS05's socket is 6.0 deep (RobStride's 3D file). Plug length 11.8 from a seller's listing. **To do: measure the real plug.**
- **Wires at the waist (`waist.mjs`, `waist.svg`):** they lie in six open slots in the shell and turn with it. Neutral-cure silicone or tape at a few spots along each slot holds them. Wire, silicone and tape stay below the shell's inner face, the wire by 0.36. Shell to motor 0.8 drawn, 0.5 at the worst print (0.3 off). Wire to motor 1.2, at the worst 0.9. Skin over a slot 1.2, at the worst 0.9. Wire: AS22759/32, 22 gauge for power (1.14 across at the most), 26 for USB and CAN (0.86), rated 150 degrees and 600 V ([sizes](https://nepp.nasa.gov/npsl/Wire/22759/22759_32.htm)). At 3.5 A, the most the kit's plug may carry, about 0.75 W per metre. Not tried: USB in an untwisted pair next to the power wires.
- **Cable for the turn, dropped:** one loop that rolls in the foot, for 190 degrees. Fold radius 3.6 to 5.4, 48 mm of wire goes through it on a full turn. **That's too tight to last:** about 600 to 1,000 full turns with this wire, about 10,000 at best with very fine strands (`loop.mjs`, a rough estimate). A desk head that looks around twice a minute for 4 hours makes about 500 moves a day. That rate is a guess.
- **Instead: a flat coil** of about 2.8 turns round the turn motor. It hardly bends the wire, no end in sight by the same estimate. It has to sit above the chuk: the contacts and everything under them stand still, only the shell above turns.
- **Outside as agreed, metal turn stops at ± 70 degrees, 67 in software** (`coil-room.mjs`, picture `coil.svg`, by hand). At ± 70 there are 4 degrees left before the coil is tight or on the wall, also with all of this at once: band 1.5 longer or shorter, wall printed 0.3 off, band 0.1 thicker, stop 1 degree off. Without those errors it would be 86. The wall costs the most, so measure it.
- **The band:** 428 long, 2.4 turns, inside radius 25.8 to 31.8. Four thick wires on top of each other, the four thin ones beside them, from 0.5 to 5.1 up. Fixed end tied to the motor beside the plug, moving end on the shell. **Smooth tape goes on the printed wall and under its ledge, not round the band:** one layer of PTFE glass cloth, 0.14. Round the band it would cost 9 degrees of turning, on the wall 2: with everything above at once, 2 instead of 4 degrees are left at ± 70. Two layers don't fit.
- **The turn motor's own four plug wires** (26 gauge) leave the plug to one side, go back along it and down the motor right beside the band's fixed end, where the band has to climb anyway. Taped flat, nothing to catch on. Air under the band, wire 1 to 4: 1.5, 1.2, 1.0, 0.7 as drawn at the tight stop. At the worst 1.1, 0.8, 0.5, **0.3**. Air to the shell at their bend 0.48 as drawn, 0.18 with the wall 0.3 off. **No neck part gets made before the real plug, its wires and the bend of 2 were tried on a real motor.** The bend right at the plug is the bigger risk. If it doesn't work, the wire leaves the plug another way or the stop moves in, not the outside.
- **Foot's wall:** the band needs a straight inside wall, r 34. So it is 1.2 thick only at 5 up and gets thicker toward the edge. Just above the band a ledge all the way round, in to r 31.3, keeps it from riding up when it is loose. When it is tight only the plug is above it.
- **Foot pressed with 100 N on a 10 mm spot** (`foot-push.mjs`, PA12, about 48 MPa): 20 MPa at 5 up, 23 at the edge, 26 at the edge with the wall 0.3 thin. The wall moves in by 0.7 to 1.0 and touches the band when it is loose. Waist 24 to 27 with 1.2 all round instead of single slots, 39 at the worst print, where it also touches the motor. **A knock at the edge:** up to about 0.2 J it springs back, above that it stays bent. More material above the band hardly helps (0.20 instead of 0.19): a stiffer ring gives way less. 1 J pushes it in by roughly 4 to 5, to about 7 to 8 % of stretch; printed PA12 usually cracks above 10 to 15 %. So it should dent, not crack. That last part is a rough estimate. A fall is not covered. The ledge's edge is rounded, 0.5, where the band can touch.
- **Pack or bench supply unplugged before the head or a hand comes off or goes on. Stop isn't enough** (`first-power.md`). Power on only with the head locked in. An empty chuk has open contacts, and a loose spring leaf could short them.
- **Chuk plate (`plate.loon`, written by `plate.mjs` from the arm tool's plate):** 6.6 thick, four M3 x 12 flat heads into the motor's back, covered by the contact ring. **Lugs 2.35 thick,** like the arm tool's plate, so a lug 0.2 too thick doesn't jam. Sizes to hold: `shared/hand/gryp-chuk-plate.md`, only the plate here is 6.6 thick. The six wires go through one curved slot, r 17.4 to 22.6 from 153 to 179 degrees, and out sideways in a groove 10 wide and 2.4 deep.
- **Its exported file:** `plate.stl`, closed, 11.61 cm3, 0.006 off the drawing at most, sha256 `843479304a13…`. Contact check with both final arm halves (16.2 wire channel), straight and with 0.4 of side play and 1.5 degrees of twist: one way in, ground first, USB last, no wrong pairs. That is with the head's own ring, see `ring/RING.md`, also for where the wires are held.
- **Plate's strength at the slot** (`plate-push.rs`, held only round its four screws, average over the worst 5 mm3): the lug beside the slot, 500 N toward the arm half, 90 MPa, on its two ends 112. 1,000 N along the turn 175. The narrow straight slot before gave 109, 137 and 217, because it cut the rim right at the lug.
- **Contacts in the chuk, head's plan** (`contacts.mjs`, changed so that a wrong part does no harm): ground 90 both and 150 outside; motors' plus 150 inside, **one contact, no longer needed since the head has its battery (2026-12-24)**; charging plus for the head's battery 270, both; USB 330, both. **210 stays empty on purpose,** an arm and its tool have their CAN pair there. "Seated" is dropped, nothing read it.
  | Contact | Head on an arm: the arm's side | Arm tool on the neck: the tool's side |
  |---|---|---|
  | 90 inside, ground | ground | ground |
  | 90 outside, ground | no wire | enable, tied to ground |
  | 150 inside, motors' plus | 48 V, what these motors run on | 48 V plus of the tool's motor |
  | 150 outside, ground | no wire | no wire |
  | 210, empty | CAN pair, meets nothing | CAN pair, meets nothing |
  | 270, battery's charging plus, 16.8 V | no wire | no wire |
  | 330, USB | no wire | no wire |
  - **On paper nothing breaks, at any point of the turn.** The wrong part's motors get power but no commands, so they stay off. The head's computer stays dark, or the neck finds no head: that is how it shows.
  - Before, USB met the CAN pair. CAN may go up to 4.5 V by its standard, USB data stands about 3.6. That could have broken the computer's port.
  - **Only true while the arm tool's ring has no wire at 150 outside, 270 and 330.** A later tool with a motor on 150 and 330 outside, or a data pair at 270, needs this table again.
  - On the way in, the outer USB pin slides up the latch ramp and over the plate's bare metal onto the ring. Ring and plate must be level there.
  - The same plan goes to the desk base and the chest's wiring.
- **Limit for one contact: 2 A,** until a pin has been measured in the real chuk. The maker's sheet for this pin has higher figures, but for one pin alone in free air. By hand: the three grounds carry 1.5 A each with 2 A for the motors and 2.6 A for the computer. **If one contact fails, it's over 2 A:** 2.3 on each of the other two grounds, 2.6 on the other computer plus. The motors' plus and USB show it at once. A lost ground or computer plus only shows when it's measured, so that stays on the list.
- **An arm tool on the neck's chuk, or the head on an arm:** they fit each other mechanically and nothing on the robot reads which part is attached. With the contacts above it does no harm on paper. **The rule stays all the same: fit or swap only with the pack unplugged, and look at the part again before plugging it in.** The 16.8 V is there as soon as the pack is in, no program and not even Stop switches it off.

## Tray between the motors (replaces the milled middle part below)

`tray.loon` from `tray.mjs`, the stops' outline from `stops.mjs`. The folded steel tray, the steel turn-stop plate, its shim and the two loose nod stop blocks are dropped, git has them.

- **Tray:** one piece with both nod stops, 7075-T651 plate, **32 g.** Floor 3.5 thick, right upright 2.0. Left upright 2.0 at the foot, 3.0 round the lower screws, 4.5 up to and round the upper ones, 6.75 at the stops. Every screw toward the arms and motors sits where it did, so the printed arms fit unchanged. The motor is held by four M3 on the left and three on the right.
- **Why the stops are part of it:** as loose blocks they were held by screws in plain holes. With the 0.2 of play such holes have, the ring under them carried everything and came out at 471 MPa, reserve 0.9. More thickness alone didn't fix that. In one piece all four left screws sit in sunk seats, two parts and two screws are gone. **The price:** worn stops mean a new tray.
- **Milled, as planned since the folded version was dropped.** Two set-ups on a machine that also tilts: held by its foot, everything above and both sides; then turned over, the underside. A plain three-axis machine has to come from four sides. Inside radii 2.5 at the floor and 3 at the groove's ends. The left ring's outer edge goes in by steps of about 0.5, a shop may make one slope of it that stays inside them. No shop has seen it.
- **Tolerances for the four left screws:** plain holes 3.2 +0.1/0, sinks 90 degrees and 6.0 across. **Holes and sinks within 0.05 of their place, each sink within 0.05 of its hole's axis.** Measure where the real motor's four threads are before the tray is made; the places here are from the maker's drawing.
- **Nod stops, 20 down and 19 back.** They stay over z 70, so the head hides them. They touch the arm over 6.4 of its thickness.
- **Turn stop at ± 70:** a low M3 head (5.5 across, **2.0 high**) on the turn motor's fixed front runs in a groove under the floor. The groove's ends have the 6 cutter's own radius, so they lie round the head. Motor at its peak on the stop: about 320 MPa at the contact (by hand). **Wear of plain aluminium there is not tested.**
- **File checked:** closed, one piece, surface nowhere more than 0.02 off the drawing. Compared with the drawing by two more programs that don't use the drawing program's own geometry, on two grids: nothing missing, nothing extra beyond round holes being drawn with flat sides, deepest spot 0.013. The same for both printed arms and the pin. The strength runs read these files. sha256 of `tray.stl` `a989cb31…`.
- **Room:** 0.31 to a 1.6 neck wall up to z 70 (the neck's wall is never under 1.2; 0.3 of air where shell and part turn together, 0.5 where the shell turns past). **Above that the neck shell has to end or be cut out,** the stops stand there. 0.54 to the right arm, 0.48 to the left one just before it meets the stop, 0.5 to the stop screw on its way.
- **Strength** (`tray_push.rs`; real tightened screws, the tray may lift off and slide on the motor, friction 0.2). Yield taken as 435, **to be confirmed on the plate's certificate.** Goal 1.5 on the true average over the worst 5 mm3. The worst single block is given too, it depends on the blocks' size and place.

  100 N on the crown with the nod motor at 5.5 Nm on its stop:

  | Left screws | Blocks | Average | Reserve | Worst block |
  |---|---|---|---|---|
  | all seated, tightest, 1,300 N each | 0.5 / 0.4 | 248 / 248 MPa | **1.75** | 277 / 299 |
  | one not seated, loosest, 850 N, 0.13 of play | 0.5 / 0.4 | 266 / 268 | **1.6** | 341 / 361 |
  | two not seated, loosest | 0.5 | 264 | 1.65 | 336 |
  | one not seated, pushed forward instead | 0.5 | 263 | 1.65 | 341 |
  | all seated, screws oily, about 1,970 N each | 0.5 | 262 | 1.65 | 280 |

  Other loads, 0.5 blocks, the four screws at their loosest (850 N):

  | Load | Average | Reserve | Worst block |
  |---|---|---|---|
  | 100 N slanting forward, nod motor at 5.5 Nm on its stop | 207 | 2.1 | 234 |
  | 100 N sideways on the crown | 73 | 6.0 | 103 |
  | nod motor alone at 5.5 Nm on the back stop | 95 | 4.6 | 103 |
  | turn motor at 5.5 Nm on the turn stop | 74 | 5.9 | 103 |
  | right arm's pin, 1,000 N outward | 204 | 2.1 | 271 |
  | catch ring, 1,000 N forward | 286 | **1.52** | 467 |
  | catch ring, 1,000 N up | 316 | **1.38, under the goal** | 392 |

  The 1,000 N rows stand for a hard fall, not for use. Both catch ring rows peak in very few blocks in inside corners. **Falls stay open, see below.**
  **Not in these runs:** the rim of a sunk head, the model spreads the head's force over its seat.
- **Tighten the four left screws to 0.8 Nm:** M3 flat head, class 10.9 at least, screws and threads **degreased and dry,** medium thread lock, crosswise, 0.4 first. By hand each then pulls with 850 to 1,300 N. **Oil left on: up to about 1,970 N.** Worst screw by hand at 100 N: about 1,570 N of pull and 1,200 across, reserve about 1.8 without its own bending. Under the head about 80 MPa on average. In the motor's thread, 4.9 deep, about 41 MPa, 62 with oil. **The motor's metal isn't known,** see bench tests.
- **Hard falls, open points before it walks without the rope:** the whip of about 1,300 N on the catch ring is **not covered,** the tray would bend and the ring breaks at about 600. That the head stays on then is not shown. **A hard hit on the nod stop is not covered either.** After such a fall the tray gets replaced with the arms.

## Printed arms

- `print-arm-left.loon`, `print-arm-right.loon` and the right arm's steel pin `pivot.loon`, all from `print-arms.mjs`. Each arm is one piece with two of the computer's four posts. The left one takes four steel sleeves, 6 across and 5 long (`sleeve.loon`), one under each M4. **Exports checked closed,** one piece each, no point more than 0.005 off the drawing. Every hole was tested along its whole length: in the first version the rear posts filled part of the peg holes, and a file can match its drawing and still be drawn wrong. Air to the head shell away from screws and pegs: 0.36 or more left, 0.5 or more right.
- **A pad at each arm's rear end takes the shell's rear screw** (x -43, 26.5 out). Room: 1.3 to the neck's cover at any nod, 0.6 to the air duct, 0.15 from the arms to the computer, as before. 0.4 g more per arm.
- **PETG or ASA, 0.4 nozzle, better ASA. Print each arm lying on its side,** so the lines run along bar and posts. The figures here are for PA12 and stay as they are. Judged, nothing printed: across the layers ordinary plastic is clearly weaker, so an arm printed standing up has little or no reserve at 100 N.
- PA12. **31.5 MPa at 50 C across the layers is an estimate,** drawn on past the last measured point at 40 C.
- Left arm 10 thick, bar 17 high. In 0.5 blocks with the real steel sleeves in the screw holes: **12 MPa at 50 N on the crown with the motor on its stop, reserve 2.6 at 50 C,** 2.1 if warm strength is another 20 % lower. At 100 N 23, reserve 1.4 and 1.1 (1.0 blocks, the whole head in one model).
- **Rests:** four, on struts from the posts and bars, pad 5 across, drawn 0.70 short of the shell. Shims set them to 0.1 to 0.2. No air hole is blocked. Room: 0.66 to the cameras, 1.0 from the left arm to the computer, 1.7 from the right one, 4.3 under the plugs' sockets.
- **The computer's board sits on four small springs** (`SCREWS.md`), 10 N each. The right arm turns freely on its pin, so only the shell and this board hold the two arms together, and a push bends the board. Goal: stretch at its surface under about 500 millionths at 50 N, because small ceramic parts can crack above that. The board is a plate of 1.6 glass-epoxy, 22 GPa, its parts left out (`board.mjs`).

  | | Stretch beside the holes, 50 N | 100 N |
  |---|---|---|
  | Screws tight | up to 1,370 | 2,130 |
  | **On springs of 10 N** | **490 to 540: accepted for the first robot, not passed** | 720 to 820, the same |
  | On springs of 17 N | 550 to 600 | 750 to 840 |

  Range: arms tied together by the board as if it were tight, or by about half of what it does on springs. **The look at the board after a hard push stays on the list.**
- **Room between shell and computer: the newer figures, with four screws, are in `../shell/README.md`.** Before that, goal 0.4 at 50 N: arms without the rear pads, 12 pushes with the board on springs, the six that meet the stop on the final tray. **The shell never touches the computer.** With the play of 0.15 in the board's holes counted: 0.45 or more at 50 N, 0.32 at 100 N forward, 0.15 backward. If the board happens to sit against the wrong side of its holes at the start, at worst about 0.37 at 50 N and 0.07 at 100 N.
- **Tried and dropped:** the board firm on the left arm only. The shell then goes up to 0.84 into the computer.
- **If both arms break** (`catch.mjs`): a printed ring round a step on the right arm's steel pin, 5 thick, 0.5 slack, holds the head. About 600 N warm. Head of 0.69 kg tumbling on at 5.3 m/s, 0.8 from the feet (a guess): about 290 N, reserve 2.1 with a stiff frame. **Open point, not covered:** the loose head whipping round the pin itself at that speed, about 1,300 N, breaks the ring. Our guess is that the shell meets the neck after a short tilt, so it can't get that fast. To be checked on the drawn parts. No extra strength for it now: after both arms broke, the head gets replaced.
- For moulding later: the 10 thick bodies would become 2 to 2.5 walls with ribs. Not redrawn.

## Middle part (milled, replaced)

**Replaced by the tray above. Don't make it and don't use its numbers.** Its file `middle.stl` is wrong: 51 mm3 are missing where feet and trough meet the uprights, up to 1.5 deep at y 18 to 19, z 49 to 52. The strength figures below were run on that file, so they don't count. Nothing that is still used takes a number from it. The surface check missed it because the wrong faces lie on hidden faces inside the drawing; comparing the volume along straight lines through the part finds it. All parts in use passed that check.

`middle.loon`, written by `middle.mjs`. Aluminium 6061-T6 or 6082-T6, milled in one piece, **39 g.**

- Sits on the turn motor's disc (six M4 x 8 flat heads, sunk 0.9 below the plate so they reach 3.2 into the 3.5 deep holes, three pins), holds the nod motor between two uprights 3 thick (six M3 flat heads on the disc's side, three on the back).
- **Turn stop ± 70:** head of an M3 cap screw (5.5 across, 3 high) in the turn motor's fixed front, on r 20.75, in a groove underneath.
- **Nod stop 20 down, 19 back:** the arm on the motor's disc, 9.6 wide there, meets the two ends of the left upright. Inside the shell, out of reach.
- **Strength** (`middle_push.rs`, reads `middle.stl` itself), 100 N on the crown with the nod motor at 5.5 Nm on its stop, goal 1.5 on a yield of 276: **1.8 forward and backward** (152 and 154 MPa, 0.5 mm blocks), where the arm meets the stop and at the radius. With 0.33 mm blocks on this exact file 161 MPa, **1.7**; 131 MPa is passed by only 1 mm3. Sideways, slanting and the turn stop: 31 to 112 MPa with 1 mm blocks. The first version, without feet and radius, failed with 322.
- **Radius 2.0** where feet and trough meet the uprights, in the file as five flats. On the plate beside the feet it is 1.7. A shop may mill both round.
- **Milling:** from above (plate, feet, inside of the uprights with a 4 mm ball or corner cutter), from below (groove, pins), from the left and the right (rings, outside of the feet, screws). Every inside corner is open to one of these, by looking at the drawing, no shop has seen it.
- **Assembly:** 1. chuk plate on the turn motor's back, from below. 2. Stop screw into the turn motor's front. 3. Middle part on the turn motor's disc, six M4 from above. The driver goes straight down between the uprights, the nod motor isn't in yet. 4. Turn the nod motor's disc by hand so that one pin points sideways, let the motor down through the gap between the nod stops: 1.05 left on each side (`middle-insert.mjs`). 5. Its six screws on the left, then three on the right, all from outside. 6. Arms, then the shell.
- **What turns:** both uprights hold the nod motor's still body, left on its front ring, right on its back. Only the disc inside the left ring turns, with the left arm on it. The right arm turns on the round stub outside the right upright.
- **So the motor isn't clamped:** 44.2 between the uprights, motor 44.0. Left screws first. Then fill the gap on the right with shim washers until 0.05 or less is left. Closing 0.05 by the screws pulls with about 70 N, by hand. Measure the real motor's length first.
- **Its exported file:** closed, nothing over 0.05 off the drawing (296 of 9.8 million points over 0.02, measured with `../shell/measure-loft.mjs`, which reads lofts too), sha256 `4f46d2c6cb7944e1310310700a5defb71465e959f2860a45409c81398ea07e6e`. Nearest to a 1.6 shell wall 0.23, at the lower corners of the feet's outside, to the nod motor's body 0.70.
- Shell and middle part turn together, so touching there is harmless. They may touch at those corners and at the outside of the uprights. When nodding only the arms move, they need their own room, see there once drawn.
- The shell may be 1.8 thick at the most from 45 up, not 2.7 as at the waist.
- **Screws, grade 10.9** (`screws.mjs`, by hand). M4: at most 207 N of pull on one screw at 100 N on the crown. **Tighten to 0.6 Nm:** each then carries about 750 N, the joint stays closed with 605 N left on the worst one. Friction holds 8.1 Nm, the turn motor's peak is 5.5; the three pins alone hold it too, 193 N each, 16 MPa. The motor's thread then holds 2.0 times that in soft aluminium, 3.8 times in 6061-T6. **Measure thread depth and material on the real motor first, otherwise less torque.** Under the sunk heads 2.6 of the plate's 5.7 are left. Thread lock, no washers. M3 on the nod motor: M3 x 8 on the left (5 into 7), M3 x 10 on the right (about 7 into 10). Measure the hole depths first, no screw may touch the bottom.

## Printed cover of the neck (`neck-shell.loon`)

**Drawing, do not make.** One piece, PETG or ASA, 0.4 nozzle, about 38 g in PETG, better ASA because it lies close to a warm motor. **The figures below are for PA12 and stay as they are.** Judged, nothing printed: the 1.2 wall is three lines and works, but a hard knock at the foot more likely cracks it than dents it. Written by `neck-shell.mjs` from the agreed outside (`outside.mjs`), nothing changed there. Room for tray and arms from `neck-shell-room.mjs`, top edge in `neck-shell-edge.json`.

- **Ends under the head:** 74 up at front and back, down to about 61 at the sides where the arms swing. Worked out for every nod. Shell, tray, arms and head turn together, so turning changes none of these gaps. At the nod stops a bit of the arms shows in the dark gap beside the neck, so **the arms are printed in the head's colour.**
- **Wall:** 1.2 at the least (floor of the wire slots), 1.25 beside the motor's plug, 1.3 to 1.8 above 45 up, up to 2.7 at the waist. As drawn, a print can be 0.3 off.
- **How it's held, no change to the tray:** the tray goes in from above and lands on four sloping seats in the shell, under the lower edges of its uprights, 0.15 of air as drawn. Front and back, a block stands 0.3 beside the tray's floor. In each an **M3 x 4 with a washer 9 across** reaches over the floor's edge and pulls the shell up onto the seats. Square nut, 5.5 x 1.8, in the block. The block is 0.4 lower than the floor so that the seats close first. **Check with the screws tight: no seat may take a 0.05 feeler, and there must still be a gap between block and washer at the floor's side.** No gap: sand the block. **Never a longer screw: the motor's still front is right below, the shell turns over it.** With M3 x 4 and a 0.8 washer the tip ends 0.8 above the motor.
- **Order:** tray into the shell from above; turn motor from below, six M4 from above; the two shell screws; nod motor; arms; band and plugs from below. **So the shell only comes off again with the head, the arms and both motors out.** A broken shell means that whole job.
- **Band:** straight wall r 34 up to 4.6, then a ledge to r 31.3 that keeps it from riding up. The ledge goes all the way round, open over 100 degrees at the back where the band's end climbs into six open slots. Slots at 12, 26 and 40 degrees each side of the back, 1.26 and 1.85 wide.
- **Air on the exported file:** right arm 0.52, left arm 0.94, still turn motor 0.55, tray 0.49 outside its seats, nod motor 1.66, its plug 4.4, its wires 2.3, band 0.60, corners of the turn motor's plug 0.63 at any turn. The tray's way in from above is free, 0.48 at the least.
- **File checked:** closed, one piece, nowhere more than 0.03 off the drawing. sha256 of `neck-shell.stl` `396ee1d5e628…`.
- **Turn motor's plug:** wires soldered on sideways, cups wrapped in two layers of PTFE glass cloth tape, 0.14 each ([3M 5451](https://www.3m.com/3M/en_US/p/d/b40068298/), 260 degrees). That leaves 1.2 of air there, so nothing should rub on it. Within 5 of the cups the wires are tied to the plug's own housing with lacing tape, and a drop of neutral-cure silicone goes on the tie, not on the joints. So the wire bends behind the tie, not at the solder. **Not tried on a real plug.**
- **Head against the chest:** all nods, every turn angle: 40.7 of air to the chest top, 74.8 to the shoulder at any turn of its first joint. With the nod 5 degrees past both stops and the whole neck leaning 3 degrees: 34.5 and 68.7. **A straight arm lifted sideways reaches the head from about 185 degrees on** (180 is straight up): needs a limit in the arm's software.
- **Neck's foot in the chest's rim: 1.0 of air as drawn,** foot r 37.5 in an edge of r 38.5. If the neck leans about the turn motor's middle: 0.77 left at half a degree, 0.57 at one, 0.18 at two. With both prints 0.3 off it can rub. **Measure the rim and the lean with 100 N on the crown.**
- **Not in it: ridges against a wrong part on the chuk.** They can't work here: the foot turns, and an arm tool is 60 across, it never gets near the foot at r 34. The contact plan above solves it instead.
- **Strength** (`shell_push.rs`, this exact file, blocks of 0.6 and 0.45 agree). PA12 at 50 C: 31.5 MPa as for the arms, stiffness taken as 1,000, an assumption. Average over the worst 1 mm3:

  | Push | MPa | Reserve | Moves in at the waist, 0.8 of air there |
  |---|---|---|---|
  | **50 N, 6 across, at the waist,** six places, on the 1.2 skin over the slots too | 7 to 9 | 3.4 and more | **up to 0.39** |
  | 50 N at the shoulder, left front, near the edge | 27 | 1.2 | 0.02 |
  | 50 N at the shoulder, other places | 12 to 19 | 1.7 and more | 0.15 |
  | 100 N on the foot, 11 across, from the front, behind or the side | 22 to 26 | 1.2 to 1.4 | 1.4 to 1.5, lower down where there is more room; 0.3 left to the motor |
  | 100 N up on the foot's front edge | 12 | 2.7 | 0.20 |
  | Left front seat moved 0.2 by the tray | 17 | 1.9 | 0.28 |

  - **100 N on the head** goes through arms and tray, not through this cover. It only feels the tray bend, under 0.1 at the seats by hand, that is half of the last row, or the chest's rim at its foot.
  - **A hand on the waist doesn't press on the motor:** 0.4 is left as drawn, **0.1 with the wall printed 0.3 off.** The wires lie 0.36 deeper than the inner face and don't touch either.
  - **All of this needs the seats pressed on.** Each screw at 0.2 Nm gives about 70 N per seat by hand. A grab at the waist needs up to 22, a 100 N push on the foot from the side 65. If the plastic lets go of half of that when warm, such a push makes the cover rock and **rub on the motor's still body.** It doesn't break: 28 MPa, reserve 1.1.
  - At the left front shoulder the cover comes in by 0.6 and has 0.94 to the arm; at the right rear by 0.45 with 0.52 there.
  - Not covered: a fall, a blow, layers of the print, creep over months.

## Assembly checklist

- [ ] **Rests in the head, set with shims.** Four rests on the arms and the computer's posts face the shell, so a push on the head ends on a rest and not on the computer. They must not touch when nobody pushes. **Gap to set: 0.1 to 0.2 at every rest.**
  1. No computer in yet. Put a pea of soft modelling clay with cling film over it on each rest.
  2. Put both shell halves on and tighten their screws as for use. Wait a minute, take them off again.
  3. Measure each flattened pea in its middle with a caliper, film included. That is the gap.
  4. Glue on shims of 0.1 steps: shim = measured gap minus 0.15.
  5. Do it once more with fresh clay. Every rest must read 0.1 to 0.2. Then the computer goes in.
  Do it again whenever a shell half, a post or an arm is replaced.
- [ ] **Brass inserts for the computer, four M2.5.** Before the board is anywhere near:
  1. Melt them in straight. Let them cool.
  2. Straight edge over each post: the brass stands **0.1 to 0.2 over the post,** never level and never below. The board must rest on brass only, or it can't tilt. The posts are drawn 0.15 lower for this.
  3. Before the board goes on, try each insert with a plain M2.5 screw and a washer, 0.25 Nm: it must not turn or come up. **Never melt with the board near.**
  4. Board on, in the middle of its play. M2.5 x 8 through the small spring, turned until the spring is **3.2 ± 0.2 long** (`SCREWS.md`). Measure all four with a caliper and write them down. The thread lock is dry and only on the screw's last 3: none may reach the spring or the brass's top. Every cable at the board has 2 of slack. Push a corner of the board: it gives a little and comes back.
- [ ] **Gap between shell and computer, first assembly.** Clay with cling film at these five places on the computer (head frame), shell on and screws tight, off again, measure with a caliper. **Any place under its limit: sand the shell inside or print it again.** At 100 N 0.52 is left by calculation, 0.37 if the board has slid in its holes.

  | Place | Drawn | Limit |
  |---|---|---|
  | left front, (24, 45, 121), with its hollow | 1.65 | 1.35 |
  | right rear corner, (-57, -39, 58) | 1.00 | 0.95 |
  | left rear corner, (-56, 41, 64) | 1.17 | 1.10 |
  | right top, (-2, -46, 124), with its hollow | 1.85 | 1.45 |
  | top, (-14, -18, 122) | 1.74 | 1.60 |
- [ ] **Look at the real board, both sides, round its four holes.** Under it the brass ring, 4 across, may only touch bare board or a ground pad, never a track. On top the screw's head, 4.5 across, the same. The 3D file shows no copper. No part is nearer than 3.4 to a hole's middle.
- [ ] **Computer's power plug:** turn it so that its cable leaves toward the back. The left front rest's strut is right under it.
- [ ] **After a hard push, and after EVERY fall, on the hoist too, before power goes back on:** look at the board round its four holes and at its edges for cracks and lifted parts, at the four springs and their screws (length still 3.2 ± 0.2), at the cables, and at the tray. A bent tray gets replaced. **Look at the front half's left screw seat for cracks.** **Look at both nod stop faces for dents.** Any dent 0.1 deep or more, or a crack: new tray.
- [ ] Weigh the computer. The springs are worked out for 0.176 kg.
- [ ] Pull on each wire at the waist: none may lift out of its slot or stand above the shell's inner face.
- [ ] Turn the neck by hand from stop to stop, motor supply off: nothing rubs, no wire pulls on a plug.
- [ ] Check the finished cable for shorts before any port is switched on.

## Bench tests

- [ ] Coil in the foot: turn it stop to stop, motor supply off, with every wire watched for breaks. Count the turns to the first break. Listen for noise, look whether it rides up and whether the tape or the insulation wears.
- [ ] Measure the real RS05 plug. The RS00 and EL05 have the same one by the maker's manuals.
- [ ] **Neck's cover:** squeeze the waist with 50 N, motor supply off, and turn it: no rubbing. Check the two screws and the four seats after a day at 50 C.
- [ ] **Neck's foot in the chest's rim:** feeler all round, then again with 100 N on the crown, motor supply off. Under 0.3 anywhere: tell us before turning it with power.
- [ ] **Contacts in the chuk, power off:** resistance of each of the three grounds and of both computer plus contacts, one at a time. At first assembly and after every fall. Write them down, a failed pin doesn't show any other way.
- [ ] Warming of one pin at 2 A in the real chuk, with a written procedure.
- [ ] **Desk base's power part, no charger in:** put a caliper's depth rod on the USB-C socket's front face, at its middle, and measure to the board's front edge, left and right of the socket. Expected 1.11 or about 0.4. The mean goes into `OUT` in `../../base/base.mjs`. Note the board's length, width and thickness and the socket's height too. No holder gets printed before that.
- [ ] **Pin holders:** each tip 0.60 to 1.10 over the rest face, and 10 N from behind must not move a holder (`chuk/PINS.md`).
- [ ] **Switch-on surge and input capacitance of the RS05,** both motors. Needed to choose what protects the neck's plus wire once it leaves the bench supply ([PLUS-WIRE.md](PLUS-WIRE.md)). **Written procedure and a yes first, nothing gets powered before that.** The maker's manual gives neither.
- [ ] After the first hours of walking: look for rubbing on the inserts and round the board's holes.
- [ ] Warm strength of the printed plastic: test bars from the printer that will be used, pulled at 50 C, along and across the layers. The arms count on 31.5 MPa across.
- [ ] **Trial post, before any arm is printed, and only after a yes to printing it:** one front post alone in the real material. Melt an insert in, look for bulges and cracks at the thin corner (0.6 of plastic left). Tighten to 0.25 Nm, keep it at 50 C for a day, measure what is left of the torque.
- [ ] **Test ring of the neck's waist, 5 to 45 up, printed alone, only after a yes to printing it:** the wall is down to 1.2 there. Measure how round it is, turn it round a real motor: nothing may rub, 0.5 of air is drawn.
- [ ] **Turn stop's groove:** measure the width of both groove ends when new and after every 1,000 hits. The tray is worn out when either stop has moved by more than 0.3 degrees, that is 0.1 of dent, or when there is a burr.
- [ ] **Nod motor's screws in the tray:** paint a line across head and tray. After the first hour of running no line may have moved.
- [ ] **All four left screws seated?** Before the thread lock: tighten by hand, a 0.05 feeler must not go under any head. If it does, measure the holes.
- [ ] **Material of the RS05's front and depth of its threads,** before anything is tightened to 0.8 Nm.
- [ ] Measure the real motors' threads, thread depth and flat ring before any screw goes in (`SCREWS.md`).
