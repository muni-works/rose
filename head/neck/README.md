# Neck

**Drawing, do not make.** One part is drawn, the chuk plate. Nothing is printed or measured on a real part.

- **Both motors fit inside the agreed outside** (`layout.mjs`, by hand). The turn motor's back sits 0.6 over the claws of the chuk's arm half, so the contact wires get out between them. Tightest: 0.3 of way for the contact wires over the claws; 0.5 at the turn motor's plug.
- **Plug:** the RS05's socket is 6.0 deep (RobStride's 3D file). Plug length 11.8 from a seller's listing. **To do: measure the real plug.**
- **Wires at the waist (`waist.mjs`, `waist.svg`):** they lie in six open slots in the shell and turn with it. Neutral-cure silicone or tape at a few spots along each slot holds them. Wire, silicone and tape stay below the shell's inner face, the wire by 0.36. Shell to motor 0.8 drawn, 0.5 at the worst print (0.3 off). Wire to motor 1.2, at the worst 0.9. Skin over a slot 1.2, at the worst 0.9. Wire: AS22759/32, 22 gauge for power (1.14 across at the most), 26 for USB and CAN (0.86), rated 150 degrees and 600 V ([sizes](https://nepp.nasa.gov/npsl/Wire/22759/22759_32.htm)). At 3.5 A, the most the kit's plug may carry, about 0.75 W per metre. Not tried: USB in an untwisted pair next to the power wires.
- **Cable for the turn, open:** drawn as one loop that rolls in the foot, for 190 degrees. Fold radius 3.6 to 5.4, 48 mm of wire goes through it on a full turn. **That's too tight to last:** about 600 to 1,000 full turns with this wire, about 10,000 at best with very fine strands (`loop.mjs`, a rough estimate). A desk head that looks around twice a minute for 4 hours makes about 500 moves a day. That rate is a guess.
- **Instead: a flat coil** of about 2.8 turns round the turn motor. It hardly bends the wire, no end in sight by the same estimate. It has to sit above the chuk: the contacts and everything under them stand still, only the shell above turns.
- **Not decided, the coil needs room.** With the outside as agreed it fits for a turn of ± 79 degrees, not ± 95. For ± 95 the foot has to be 1.1 fuller at 5 up. Both need a shell wall of 1.2 there, not checked for strength yet. **So the foot's shell isn't final.**
- **Coil, rules for the drawing:** the turn stop comes at least 4 degrees before the coil is pulled tight on the motor or pressed against the wall. 0.5 of air to the wall at the loose end. The four rows of wire are tied into one flat band. It can't ride up where the plug is, 0.5 above it; the rest needs a ledge in the shell. The motor's own plug wires have to come down between motor and coil. Not drawn yet. Whether it can be heard is not known.
- **Power off at the supply before the head or a hand comes off or goes on.** Power on only with the head locked in. An empty chuk has open contacts, and a loose spring leaf could short them.
- **Chuk plate (`plate.loon`, written by `plate.mjs` from the arm tool's plate):** 6.6 thick, four M3 x 12 flat heads into the motor's back, covered by the contact ring. **Lugs 2.35 thick,** like the arm tool's plate, so a lug 0.2 too thick doesn't jam. Sizes to hold: `arm/tool/gryp-chuk-plate.md`, only the plate here is 6.6 thick.
- **Its exported file:** closed, 11.77 cm3, nothing over 0.02 off the drawing. Contact check with both final arm halves (16.2 wire channel), straight and with 0.4 of side play and 1.5 degrees of twist: one way in, ground first, enable last, no wrong pairs. The arm tool's pads were used, the head's contact ring is not drawn yet.

## Assembly checklist

- [ ] Pull on each wire at the waist: none may lift out of its slot or stand above the shell's inner face.
- [ ] Turn the neck by hand from stop to stop, unpowered: nothing rubs, no wire pulls on a plug.
- [ ] Check the finished cable for shorts before any port is switched on.

## Bench tests

- [ ] Coil in the foot: turn it stop to stop, motor supply off, with every wire watched for breaks. Count the turns to the first break. Listen for noise, look whether it rides up or rubs.
- [ ] Measure the real RS05 plug.
