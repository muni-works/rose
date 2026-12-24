# Neck

**Drawing, do not make.** Drawn: the chuk plate, the milled tray between the motors with its stops. The printed arms are drawn, still without the rests for the head shell. Nothing is printed or measured on a real part.

- **Both motors fit inside the agreed outside** (`layout.mjs`, by hand). The turn motor's back sits 0.6 over the claws of the chuk's arm half, so the contact wires get out between them. Tightest: 0.3 of way for the contact wires over the claws; 0.5 at the turn motor's plug.
- **Plug:** the RS05's socket is 6.0 deep (RobStride's 3D file). Plug length 11.8 from a seller's listing. **To do: measure the real plug.**
- **Wires at the waist (`waist.mjs`, `waist.svg`):** they lie in six open slots in the shell and turn with it. Neutral-cure silicone or tape at a few spots along each slot holds them. Wire, silicone and tape stay below the shell's inner face, the wire by 0.36. Shell to motor 0.8 drawn, 0.5 at the worst print (0.3 off). Wire to motor 1.2, at the worst 0.9. Skin over a slot 1.2, at the worst 0.9. Wire: AS22759/32, 22 gauge for power (1.14 across at the most), 26 for USB and CAN (0.86), rated 150 degrees and 600 V ([sizes](https://nepp.nasa.gov/npsl/Wire/22759/22759_32.htm)). At 3.5 A, the most the kit's plug may carry, about 0.75 W per metre. Not tried: USB in an untwisted pair next to the power wires.
- **Cable for the turn, dropped:** one loop that rolls in the foot, for 190 degrees. Fold radius 3.6 to 5.4, 48 mm of wire goes through it on a full turn. **That's too tight to last:** about 600 to 1,000 full turns with this wire, about 10,000 at best with very fine strands (`loop.mjs`, a rough estimate). A desk head that looks around twice a minute for 4 hours makes about 500 moves a day. That rate is a guess.
- **Instead: a flat coil** of about 2.8 turns round the turn motor. It hardly bends the wire, no end in sight by the same estimate. It has to sit above the chuk: the contacts and everything under them stand still, only the shell above turns.
- **Outside as agreed, metal turn stops at ± 70 degrees, 67 in software** (`coil-room.mjs`, picture `coil.svg`, by hand). At ± 70 there are 4 degrees left before the coil is tight or on the wall, also with all of this at once: band 1.5 longer or shorter, wall printed 0.3 off, band 0.1 thicker, stop 1 degree off. Without those errors it would be 86. The wall costs the most, so measure it.
- **The band:** 428 long, 2.4 turns, inside radius 25.8 to 31.8. Four thick wires on top of each other, the four thin ones beside them, from 0.5 to 5.1 up. Fixed end tied to the motor beside the plug, moving end on the shell. Smooth tape round the whole band, so the wires don't wear on the printed wall.
- **The turn motor's own four plug wires** (26 gauge) leave the plug to one side, go back along it and down the motor right beside the band's fixed end, where the band has to climb anyway. Taped flat, nothing to catch on. Air under the band, wire 1 to 4: 1.5, 1.2, 1.0, 0.7 as drawn at the tight stop. At the worst 1.1, 0.8, 0.5, **0.3**. Air to the shell at their bend 0.48 as drawn, 0.18 with the wall 0.3 off. **No neck part gets made before the real plug, its wires and the bend of 2 were tried on a real motor.** The bend right at the plug is the bigger risk. If it doesn't work, the wire leaves the plug another way or the stop moves in, not the outside.
- **Foot's wall:** the band needs a straight inside wall, r 34. So it is 1.2 thick only at 5 up and gets thicker toward the edge. Just above the band a ledge all the way round, in to r 31.3, keeps it from riding up when it is loose. When it is tight only the plug is above it.
- **Foot pressed with 100 N on a 10 mm spot** (`foot-push.mjs`, PA12, about 48 MPa): 20 MPa at 5 up, 23 at the edge, 26 at the edge with the wall 0.3 thin. The wall moves in by 0.7 to 1.0 and touches the band when it is loose. Waist 24 to 27 with 1.2 all round instead of single slots, 39 at the worst print, where it also touches the motor. **A knock at the edge:** up to about 0.2 J it springs back, above that it stays bent. More material above the band hardly helps (0.20 instead of 0.19): a stiffer ring gives way less. 1 J pushes it in by roughly 4 to 5, to about 7 to 8 % of stretch; printed PA12 usually cracks above 10 to 15 %. So it should dent, not crack. That last part is a rough estimate. A fall is not covered. The ledge's edge is rounded, 0.5, where the band can touch.
- **Power off at the supply before the head or a hand comes off or goes on.** Power on only with the head locked in. An empty chuk has open contacts, and a loose spring leaf could short them.
- **Chuk plate (`plate.loon`, written by `plate.mjs` from the arm tool's plate):** 6.6 thick, four M3 x 12 flat heads into the motor's back, covered by the contact ring. **Lugs 2.35 thick,** like the arm tool's plate, so a lug 0.2 too thick doesn't jam. Sizes to hold: `arm/tool/gryp-chuk-plate.md`, only the plate here is 6.6 thick.
- **Its exported file:** closed, 11.77 cm3, nothing over 0.02 off the drawing. Contact check with both final arm halves (16.2 wire channel), straight and with 0.4 of side play and 1.5 degrees of twist: one way in, ground first, enable last, no wrong pairs. The arm tool's pads were used, the head's contact ring is not drawn yet.

## Tray between the motors (replaces the milled middle part below)

`tray.loon` from `tray.mjs`, `nod-block.loon` from `stops.mjs`. The folded steel tray, the steel turn-stop plate and its shim are dropped, git has them.

- **Tray:** one piece, 7075-T651 plate, **25 g.** Floor 3.5 thick, uprights 2.0. Every screw toward the arms and motors sits where it did, so the printed arms fit unchanged. The motor is held by four M3 on the left and three on the right.
- **Milling:** two set-ups on a machine that also tilts: held by its foot, everything above and both sides; then turned over, the underside. On a plain three-axis machine it takes more. Inside radii 2.5 at the floor and 3 at the groove's ends, no pocket deeper than 2 except the open gap between the uprights, 44 wide. No shop has seen it.
- **Nod stop:** two blocks of 5.0 aluminium plate, both the same part, one turned over. Each sits on one of the motor's M3 and on a second M3 tapped into the tray. The hole in the tray sets 20 down and 19 back. They stay over z 70, so the head hides them. The tray is as wide as the blocks behind them.
- **Turn stop at ± 70:** a low M3 head (5.5 across, **2.0 high**) on the turn motor's fixed front runs in a groove under the floor. The groove's ends have the 6 cutter's own radius, so they lie round the head. Motor at its peak on the stop: 41 MPa in the tray, about 320 at the contact (by hand). **Wear of plain aluminium there is not tested.**
- **Exported file:** closed, one piece, nothing over 0.05 off the drawing, sha256 `d7038d3a…`. Room: 0.34 to a 1.6 neck wall, 0.54 to the right arm and 0.59 to the left one over the whole nod, 0.5 to the stop screw on its way.
- **Strength** (`tray_push.rs`, 0.5 blocks, yield taken as 440, **to be confirmed on the plate's certificate**, goal 1.5):

  | Load | Worst | Reserve |
  |---|---|---|
  | 100 N forward or backward on the crown, motor at 5.5 Nm on its stop | 268, 271 MPa | **1.6** |
  | 100 N slanting, the same | 230 | 1.9 |
  | 100 N sideways | 100 | 4.4 |
  | motor alone running into the nod stop | 92 | 4.8 |

- **That needs tight screws.** It assumes the motor's M3 clamp 4.5 round each hole. If they hold only 3 round it, the first line is 358 MPa, reserve 1.2.
- **Hitting the nod stop many times:** 92 MPa from zero and back. Plain 7075 takes about 180 that way, 500 million times, with a third off for a milled surface (by hand). Without the running start of a hard hit.
- **Head tumbling on with both arms broken:** 290 N on the catch ring gives about 140 MPa. At the 600 N where the warm ring breaks, 295, reserve 1.5. **Not covered:** the whip of about 1,300 N, the tray would bend there too.
- **A hard fall can bend the tabs before a cold arm breaks.** By hand from the table: at about 300 N on the crown both are near their end. After such a fall the tray gets replaced with the arms.
- Block's screws by hand: 2,011 N across the worst one at 1,700 N on the finger, a 10.9 M3 gives at about 2,700.

## Printed arms

- `print-arm-left.loon`, `print-arm-right.loon` and the right arm's steel pin `pivot.loon`, all from `print-arms.mjs`. Each arm is one piece with two of the computer's four posts. **Exported files:** all three closed, one piece each, no point more than 0.005 off the drawing. Every hole was tested along its whole length: in the first version the rear posts filled part of the peg holes, and a file can match its drawing and still be drawn wrong. Air to the head shell away from screws and pegs: 0.36 or more left, 0.5 or more right.
- PA12. **31.5 MPa at 50 C across the layers is an estimate,** drawn on past the last measured point at 40 C.
- Left arm 10 thick, bar 17 high. In 0.5 blocks with the real steel sleeves in the screw holes: **12 MPa at 50 N on the crown with the motor on its stop, reserve 2.6 at 50 C,** 2.1 if warm strength is another 20 % lower. At 100 N about 19, 1.7 and 1.4 (scaled by hand).
- **Room between shell and computer, goal 0.4 at 50 N:** 0.45 or more in ten directions with four rests, two beside the front posts' tops and two at the rear ends of the bars. At 100 N 0.37 forward and 0.67 backward, no contact. Without rests the shell touches the computer when pushed from the side, without the rear ones 0.27 is left. **Calculated with the arms and tray before their last changes, to be run again on the final parts. The rests are not drawn yet:** the front ones put up to 46 N sideways into one of the computer's screws, which is not agreed. The edge of the fan's hood was cut back by 0.3 either way.
- **If both arms break** (`catch.mjs`): a printed ring round a step on the right arm's steel pin, 5 thick, 0.5 slack, holds the head. About 600 N warm. Head of 0.69 kg tumbling on at 5.3 m/s, 0.8 from the feet (a guess): about 290 N, reserve 2.1 with a stiff frame. **Open point, not covered:** the loose head whipping round the pin itself at that speed, about 1,300 N, breaks the ring. Our guess is that the shell meets the neck after a short tilt, so it can't get that fast. To be checked on the drawn parts. No extra strength for it now: after both arms broke, the head gets replaced.
- For moulding later: the 10 thick bodies would become 2 to 2.5 walls with ribs. Not redrawn.

## Middle part (milled, superseded)

`middle.loon`, written by `middle.mjs`. Aluminium 6061-T6 or 6082-T6, milled in one piece, **39 g.**

- Sits on the turn motor's disc (six M4 x 8 flat heads, sunk 0.9 below the plate so they reach 3.2 into the 3.5 deep holes, three pins), holds the nod motor between two uprights 3 thick (six M3 flat heads on the disc's side, three on the back).
- **Turn stop ± 70:** head of an M3 cap screw (5.5 across, 3 high) in the turn motor's fixed front, on r 20.75, in a groove underneath.
- **Nod stop 20 down, 19 back:** the arm on the motor's disc, 9.6 wide there, meets the two ends of the left upright. Inside the shell, out of reach.
- **Strength** (`middle_push.rs`, reads `middle.stl` itself), 100 N on the crown with the nod motor at 5.5 Nm on its stop, goal 1.5 on a yield of 276: **1.8 forward and backward** (152 and 154 MPa, 0.5 mm blocks), where the arm meets the stop and at the radius. With 0.33 mm blocks 158 MPa, **1.7**, on the shape just before this one (round radius, screw heads not sunk). The same run on this file is still going. Sideways, slanting and the turn stop: 31 to 112 MPa with 1 mm blocks. The first version, without feet and radius, failed with 322.
- **Radius 2.0** where feet and trough meet the uprights, in the file as five flats. On the plate beside the feet it is 1.7. A shop may mill both round.
- **Milling:** from above (plate, feet, inside of the uprights with a 4 mm ball or corner cutter), from below (groove, pins), from the left and the right (rings, outside of the feet, screws). Every inside corner is open to one of these, by looking at the drawing, no shop has seen it.
- **Assembly:** 1. chuk plate on the turn motor's back, from below. 2. Stop screw into the turn motor's front. 3. Middle part on the turn motor's disc, six M4 from above. The driver goes straight down between the uprights, the nod motor isn't in yet. 4. Turn the nod motor's disc by hand so that one pin points sideways, let the motor down through the gap between the nod stops: 1.05 left on each side (`middle-insert.mjs`). 5. Its six screws on the left, then three on the right, all from outside. 6. Arms, then the shell.
- **What turns:** both uprights hold the nod motor's still body, left on its front ring, right on its back. Only the disc inside the left ring turns, with the left arm on it. The right arm turns on the round stub outside the right upright.
- **So the motor isn't clamped:** 44.2 between the uprights, motor 44.0. Left screws first. Then fill the gap on the right with shim washers until 0.05 or less is left. Closing 0.05 by the screws pulls with about 70 N, by hand. Measure the real motor's length first.
- **Its exported file:** closed, nothing over 0.05 off the drawing (296 of 9.8 million points over 0.02), sha256 `4f46d2c6cb7944e1310310700a5defb71465e959f2860a45409c81398ea07e6e`. Nearest to a 1.6 shell wall 0.23, at the lower corners of the feet's outside, to the nod motor's body 0.70.
- Shell and middle part turn together, so touching there is harmless. They may touch at those corners and at the outside of the uprights. When nodding only the arms move, they need their own room, see there once drawn.
- The shell may be 1.8 thick at the most from 45 up, not 2.7 as at the waist.
- **Screws, grade 10.9** (`screws.mjs`, by hand). M4: at most 207 N of pull on one screw at 100 N on the crown. **Tighten to 0.6 Nm:** each then carries about 750 N, the joint stays closed with 605 N left on the worst one. Friction holds 8.1 Nm, the turn motor's peak is 5.5; the three pins alone hold it too, 193 N each, 16 MPa. The motor's thread then holds 2.0 times that in soft aluminium, 3.8 times in 6061-T6. **Measure thread depth and material on the real motor first, otherwise less torque.** Under the sunk heads 2.6 of the plate's 5.7 are left. Thread lock, no washers. M3 on the nod motor: M3 x 8 on the left (5 into 7), M3 x 10 on the right (about 7 into 10). Measure the hole depths first, no screw may touch the bottom.
- Open: how the shell is fixed to it, the two arms.

## Assembly checklist

- [ ] **Rests in the head, set with shims.** Four rests on the arms and the computer's posts face the shell, so a push on the head ends on a rest and not on the computer. They must not touch when nobody pushes. **Gap to set: 0.1 to 0.2 at every rest.**
  1. No computer in yet. Put a pea of soft modelling clay with cling film over it on each rest.
  2. Put both shell halves on and tighten their screws as for use. Wait a minute, take them off again.
  3. Measure each flattened pea in its middle with a caliper, film included. That is the gap.
  4. Glue on shims of 0.1 steps: shim = measured gap minus 0.15.
  5. Do it once more with fresh clay. Every rest must read 0.1 to 0.2. Then the computer goes in.
  Do it again whenever a shell half, a post or an arm is replaced.
- [ ] Pull on each wire at the waist: none may lift out of its slot or stand above the shell's inner face.
- [ ] Turn the neck by hand from stop to stop, motor supply off: nothing rubs, no wire pulls on a plug.
- [ ] Check the finished cable for shorts before any port is switched on.

## Bench tests

- [ ] Coil in the foot: turn it stop to stop, motor supply off, with every wire watched for breaks. Count the turns to the first break. Listen for noise, look whether it rides up and whether the tape or the insulation wears.
- [ ] Measure the real RS05 plug.
- [ ] Warm strength of the printed plastic: test bars from the printer that will be used, pulled at 50 C, along and across the layers. The arms count on 31.5 MPa across.
