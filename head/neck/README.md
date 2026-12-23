# Neck

**Drawing, do not make.** Two parts are drawn, the chuk plate and the middle part. Nothing is printed or measured on a real part.

- **Both motors fit inside the agreed outside** (`layout.mjs`, by hand). The turn motor's back sits 0.6 over the claws of the chuk's arm half, so the contact wires get out between them. Tightest: 0.3 of way for the contact wires over the claws; 0.5 at the turn motor's plug.
- **Plug:** the RS05's socket is 6.0 deep (RobStride's 3D file). Plug length 11.8 from a seller's listing. **To do: measure the real plug.**
- **Wires at the waist (`waist.mjs`, `waist.svg`):** they lie in six open slots in the shell and turn with it. Neutral-cure silicone or tape at a few spots along each slot holds them. Wire, silicone and tape stay below the shell's inner face, the wire by 0.36. Shell to motor 0.8 drawn, 0.5 at the worst print (0.3 off). Wire to motor 1.2, at the worst 0.9. Skin over a slot 1.2, at the worst 0.9. Wire: AS22759/32, 22 gauge for power (1.14 across at the most), 26 for USB and CAN (0.86), rated 150 degrees and 600 V ([sizes](https://nepp.nasa.gov/npsl/Wire/22759/22759_32.htm)). At 3.5 A, the most the kit's plug may carry, about 0.75 W per metre. Not tried: USB in an untwisted pair next to the power wires.
- **Cable for the turn, dropped:** one loop that rolls in the foot, for 190 degrees. Fold radius 3.6 to 5.4, 48 mm of wire goes through it on a full turn. **That's too tight to last:** about 600 to 1,000 full turns with this wire, about 10,000 at best with very fine strands (`loop.mjs`, a rough estimate). A desk head that looks around twice a minute for 4 hours makes about 500 moves a day. That rate is a guess.
- **Instead: a flat coil** of about 2.8 turns round the turn motor. It hardly bends the wire, no end in sight by the same estimate. It has to sit above the chuk: the contacts and everything under them stand still, only the shell above turns.
- **Outside as agreed, metal turn stops at ± 70 degrees, 67 in software** (`coil-room.mjs`, picture `coil.svg`, by hand). At ± 70 there are 4 degrees left before the coil is tight or on the wall, also with all of this at once: band 1.5 longer or shorter, wall printed 0.3 off, band 0.1 thicker, stop 1 degree off. Without those errors it would be 86. The wall costs the most, so measure it.
- **The band:** 428 long, 2.4 turns, inside radius 25.8 to 31.8. Four thick wires on top of each other, the four thin ones beside them, from 0.5 to 5.1 up. Fixed end tied to the motor beside the plug, moving end on the shell. Smooth tape round the whole band, so the wires don't wear on the printed wall.
- **The turn motor's own four plug wires** (26 gauge) leave the plug to one side, go back along it and down the motor right beside the band's fixed end, where the band has to climb anyway. Taped flat, nothing to catch on. Air under the band, wire 1 to 4: 1.5, 1.2, 1.0, 0.7 as drawn at the tight stop. At the worst 1.1, 0.8, 0.5, **0.3**. Air to the shell at their bend 0.48 as drawn, 0.18 with the wall 0.3 off. **Tight, and the bend radius of 2 is small. Try it with the real plug.**
- **Foot's wall:** the band needs a straight inside wall, r 34. So it is 1.2 thick only at 5 up and gets thicker toward the edge. Just above the band a ledge all the way round, in to r 31.3, keeps it from riding up when it is loose. When it is tight only the plug is above it.
- **Foot pressed with 100 N on a 10 mm spot** (`foot-push.mjs`, PA12, about 48 MPa): 20 MPa at 5 up, 23 at the edge, 26 at the edge with the wall 0.3 thin. The wall moves in by 0.7 to 1.0 and touches the band when it is loose. Waist 24 to 27 with 1.2 all round instead of single slots, 39 at the worst print, where it also touches the motor. A knock takes about 0.2 J before it yields at the edge. That isn't much: a fall is not covered.
- **Power off at the supply before the head or a hand comes off or goes on.** Power on only with the head locked in. An empty chuk has open contacts, and a loose spring leaf could short them.
- **Chuk plate (`plate.loon`, written by `plate.mjs` from the arm tool's plate):** 6.6 thick, four M3 x 12 flat heads into the motor's back, covered by the contact ring. **Lugs 2.35 thick,** like the arm tool's plate, so a lug 0.2 too thick doesn't jam. Sizes to hold: `arm/tool/gryp-chuk-plate.md`, only the plate here is 6.6 thick.
- **Its exported file:** closed, 11.77 cm3, nothing over 0.02 off the drawing. Contact check with both final arm halves (16.2 wire channel), straight and with 0.4 of side play and 1.5 degrees of twist: one way in, ground first, enable last, no wrong pairs. The arm tool's pads were used, the head's contact ring is not drawn yet.

## Middle part

`middle.loon`, written by `middle.mjs`. Aluminium 6061-T6 or 6082-T6, milled, **39 g.**

- Sits on the turn motor's disc (six M4 x 8 flat heads, three pins), holds the nod motor between two uprights 3 thick (seven M3 flat heads on the disc's side, three on the back).
- **Turn stop ± 70:** head of an M3 cap screw (5.5 across, 3 high) in the turn motor's fixed front, on r 20.75, in a groove underneath.
- **Nod stop 20 down, 19 back:** the arm on the motor's disc, 9.6 wide there, meets the two ends of the left upright. Inside the shell, out of reach.
- **Strength** (`middle_push.rs`, 1 mm blocks, yield 276): 100 N on the crown forward or backward, with the nod motor at 5.5 Nm on its stop: 136 and 138 MPa, **2.0 in reserve.** Sideways 28, turn motor on its stop 30. Worst place: the sharp corner between plate and upright. Finer blocks give more there, that check is still running. Give the corner a radius when it is milled.
- **Its exported file:** closed, nothing over 0.02 off the drawing, sha256 `6a76e29cd01e549abe02dee9d8e03bc0ddd79203e5fa915814cfaea463431e73`. Nearest to a 1.6 shell wall 0.36, to the nod motor's body 0.70.
- The shell may be 1.8 thick at the most from 45 up, not 2.7 as at the waist.
- Open: how the shell is fixed to it, the two arms, thread engagement (M3 in 7, M4 in 3.5 deep holes), which screw grade.

## Assembly checklist

- [ ] Pull on each wire at the waist: none may lift out of its slot or stand above the shell's inner face.
- [ ] Turn the neck by hand from stop to stop, motor supply off: nothing rubs, no wire pulls on a plug.
- [ ] Check the finished cable for shorts before any port is switched on.

## Bench tests

- [ ] Coil in the foot: turn it stop to stop, motor supply off, with every wire watched for breaks. Count the turns to the first break. Listen for noise, look whether it rides up and whether the tape or the insulation wears.
- [ ] Measure the real RS05 plug.
