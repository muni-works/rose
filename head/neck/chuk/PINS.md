# Chuk: holders for the spring pins

**Do not make or print.** Drawn and checked as files, nothing tried. For the chest half, which the desk base uses too. **The arm's two halves still have the old holes and can't be made like that** (last section).

**Why:** the pins sat in 2.0 holes in bare aluminium. The pin's flange is 1.83, so nothing insulating fits between, and the plus pins would touch the frame. The holes were also 1.2 too shallow: pins pressed in 1.8 to 2.0, with 1.4 to give.

**Now:** a pocket at each place in use, with one small printed holder for both pins. Four the same, seen from the motor side at 90, 150, 270 and 330. **Nothing at 210,** no wire goes there, so the metal stays whole. Pin positions as before.

`chest.mjs` writes both drawings. Heights are over the back face, the rest face is at 9.5.

| | |
|---|---|
| Pocket | 4.0 x 7.0, round ends, down to a ledge at 2.9. Below it a window 3.2 x 6.2. A 4 mm cutter from the claw side |
| Holder | 3.7 x 6.7, ends 0.15 under the rest face, four thin ribs press |
| Pin | Mill-Max 0908-1 as before, flange stands on the holder at 3.365 |

## Distance along the surface, by hand

| From | To | Distance |
|---|---|---|
| inner pin (motors' plus at 150) | metal at the face, set back 0.4 all round | 1.6 |
| outer pin (ground, 12 V, USB) | metal at the face | 1.5 |
| pin | the other pin in the same holder | 1.9 |
| bare end of the wire at the back | edge of the window | 1.6 |

An air gap under 1 is counted straight across. If the holder sits 0.1 to one side, 1.5 at the inner pin. Goal: 1.5 to 1.6, as on the ring. That goal is still from memory, not from the standard.

## What holds it

- **Down, away from the head:** the ledge. Eight pins push with 4.9 N together, 7.5 at full stroke, so about 1.9 N on one holder at most. A pull on the wires goes the same way. The ledge carries 3.8 mm2 of each holder.
- **Up:** nothing pulls that way when the head comes off, the pins only slide sideways. The four ribs hold it, and the locked head covers it. **To try: 10 N from behind, it must not move.** If it does, a drop of varnish as well.
- The pin stands loose in its hole. Its wire has to be tied right beside it.

## Height

The metal's ledge sets it, the holder adds 0.465.

| | off by |
|---|---|
| Ledge under the rest face | 0.05 |
| Holder, 0.465 between ledge and flange | 0.10, assumed |
| Pin's length, by its maker | 0.15 |
| Gold 0 to 0.2 behind the plate's rest face | 0.10 |

Pressed in 0.75, **0.35 to 1.15 with everything at its worst at once.** Wanted 0.4 to 1.1. The printer's own promise is only 0.25 for any size, so **measure every pin once it is in: its tip 0.60 to 1.10 over the rest face.** Otherwise swap holder or pin. That keeps the stroke between 0.4 and 1.1.

## Plastic

Printed in a flame-rated resin, [Arkema FR512, black](https://www.protolabs.com/media/a3ifr1bx/3dp_fr-black_data-sheet-051826.pdf): V-0 at 0.8 thick, softens at 170 °C under light load and 94 under heavy load, tears at 42 MPa. All by its supplier. **No limit for long-term heat is given.** Thinnest wall here 0.8, the ribs aside.

- **The holder keeps heat in.** By hand, with a guessed 0.2 W/mK and no heat leaving through wire or gold: 12 °C more at a good contact with 2 A, 31 at 50 mΩ, 62 at 100 mΩ. That fits the limits in `../PLUS-WIRE.md`: above 50 clean it, above 100 don't use it. Measure it on the bench.
- **If the print isn't accurate or stiff enough:** the same shape milled from Ultem 1000 (PEI), [rated for 170 °C for long use](https://protolabs.com/media/1020056/ultem-resin_1000_americas_technical_data_sheet.pdf). Its flame rating at 0.8 has to be looked up first.

## Strength

`lathe-push.rs`, blocks of 0.5, average over the worst 5 mm3:

| Load | Before | With pockets |
|---|---|---|
| claw at 220 lifted with 500 N | 78 MPa | 78 |
| claw at 340 lifted with 500 N | 86 | 86 |
| stop wall at 199, 1,000 N | 99 | 98 |
| stop wall at 319, 1,000 N | 104 | 104 |

Same loads as for the head's plate. 7075-T6 gives way at roughly 480 to 500, so reserve is over 4. Thinnest metal: **1.1, between the pocket at 150 and the slot behind the stop wall.** Hard falls are as open as everywhere else.

## Water

- The set-back edge catches it. Two notches in each ledge let it run into the wire channel, and a groove under each flange drains the pin's hole.
- **Desk base:** from there into the ring under the chuk half and out through its two drains.
- **Chest:** out through the wire exit at the rim. The chest plate's slot for the wires is sealed from below once the chuk half is on and every pin is checked: [`CHEST.md`](../../../body/loon/mini/CHEST.md).
- Bare metal at the back ends 2.4 over the chuk's back face.

## Putting it together

1. Trim the pin's tail to 1.0. Solder the wire on in line, 1.2 across at most, away from the plastic. Varnish or shrink tube over the joint.
2. Wires through the holder from above until both flanges stand on it. Wires through the pocket, holder pressed in.
3. Measure the tips. Bend the wires into the channel and tie them.
4. Every pin against the metal and against every other net: open. **Before the first power.**

## Checked on the exported files

- Both follow their drawings, the holder exactly, the chest half within 0.023 as before. One edge at the crown is shared by four triangles instead of two, the same as in the older file.
- `pin-fit.mjs`: in all four places only the ribs touch the pocket's wall, the pins touch no metal.
- The chest half differs from the older one only at the contact places.
- Head's plate with its ring turned in, holders in place, also with 0.4 of side play and 1.5 degrees of twist: goes in one way, same order of contacts, no wrong pairs. The lock stops where it did.

## The pin itself

It stays. One look through the maker's two catalogue pages for this family: the flanges are 1.83, one is 1.78. A slimmer one wouldn't give 1.5 to the metal anyway, the pin's body alone is 1.5 across. Their catalogue gives **2 A continuous, 3 A peak** for this family, the page for this pin 6.5 A. Our 2 A fits the lower one.

## Arm halves

Same holes, with 48 V. They need the same pocket and holder at the places with wires, 90, 150 and 210. Not drawn: first the chest half gets checked, and the loads there are the arm's. They face down or sideways, so the pins must not fall out either.

    sha256 pin-holder.stl 1a6718c011d0305437f8d0bab46d1a6070f9170cdd297962d87e81f0964b2087
