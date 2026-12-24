# Chuk: holders for the spring pins

**Do not make or print.** Drawn and checked as files, nothing tried. For the chest half, which the desk base uses too, and for the arm's two halves.

**Why:** the pins sat in 2.0 holes in bare aluminium. The pin's flange is 1.83, so nothing insulating fits between, and the plus pins would touch the frame. The holes were also 1.2 too shallow: pins pressed in 1.8 to 2.0, with 1.4 to give.

**Now:** a pocket at each place in use, with one small printed holder for both pins. All the same. Seen from the motor side: chest at 90, 150, 270 and 330, arm at 90, 150 and 210. **Nowhere else,** no wire goes there, so the metal stays whole. Pin positions as before.

`pockets.mjs` writes the holder and the arm's halves, `chest.mjs` the chest half. Heights are over the back face, the rest face is at 9.5.

| | |
|---|---|
| Pocket | 4.2 x 7.2, round ends, down to a ledge at 2.9. Below it a window 3.4 x 6.4. A 4 mm cutter from the claw side |
| Holder | 3.9 x 6.9, ends 0.15 under the rest face, four thin ribs press |
| Pin | Mill-Max 0908-1 as before, flange stands on the holder at 3.365 |

## Distance along the surface, by hand

| From | To | Distance |
|---|---|---|
| inner pin (motors' plus at 150) | metal at the face, set back 0.4 all round | 1.7 |
| outer pin (ground, 16.8 V, USB) | metal at the face | 1.6 |
| pin | the other pin in the same holder | 1.9 |
| bare end of the wire at the back | edge of the window | 1.7 |

An air gap under 1 is counted straight across. If the holder sits 0.1 to one side, 1.5 at the outer pin. Goal: 1.5 to 1.6, as on the ring. That goal is still from memory, not from the standard.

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

Ordinary print plastic from a normal printer, PETG or ASA rather than PLA, in the colour of the part around it, no paint. **It can burn, so for now somebody stays with it while it runs.** Drawn for a 0.4 nozzle: walls 0.85 and more, claw side down on the bed. If the holes come out tight, a 2.0 and a 1.5 drill by hand.

## Strength

`lathe-push.rs`, blocks of 0.5, average over the worst 5 mm3:

| Load | Before | With pockets |
|---|---|---|
| claw at 220 lifted with 500 N | 78 MPa | 78 |
| claw at 340 lifted with 500 N | 86 | 86 |
| stop wall at 199, 1,000 N | 99 | 98 |
| stop wall at 319, 1,000 N | 104 | 104 |

Same loads as for the head's plate. 7075-T6 gives way at roughly 480 to 500, so reserve is over 4. Thinnest metal: **about 1.0, between the pocket at 150 and the slot behind the stop wall.** Hard falls are as open as everywhere else.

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

- Both follow their drawings, the holder exactly, the three halves within 0.023 as before. One edge at the crown is shared by four triangles instead of two, the same as in the older files.
- `pin-fit.mjs`: in all places only the ribs touch the pocket's wall, the pins touch no metal.
- The halves differ from the older ones only at the contact places.
- Head's plate with its ring turned in, and the arm tool's plate in the arm's halves, holders in place, also with 0.4 of side play and 1.5 degrees of twist: goes in one way, same order of contacts, no wrong pairs. The lock stops where it did.

## The pin itself

It stays. One look through the maker's two catalogue pages for this family: the flanges are 1.83, one is 1.78. A slimmer one wouldn't give 1.5 to the metal anyway, the pin's body alone is 1.5 across. Their catalogue gives **2 A continuous, 3 A peak** for this family, the page for this pin 6.5 A. Our 2 A fits the lower one.

## Arm halves

Same pockets, same holder, at the places with wires: 90, 150 and 210. `arm-rs00-lathe` and `arm-el05-lathe`, written by `pockets.mjs`. **They face down or sideways, and with the hand off nothing covers the holders.** What keeps them in: the pins' flanges stand on the holder, their wires are tied in the channel right behind, and the ribs press. A holder weighs 0.4 g, so even a hard knock of 1,000 g pulls with only about 4 N. By hand, not tried.

Wire openings are 1.5, so a wire up to 1.4 over its insulation goes through. The insulation ends 2.4 over the back face, only the bare end goes on to the pin.

    sha256 pin-holder.stl 4239adcc0ae053a7eee9d758f60c2321e754857cdf4eea47567645e1a5da82d8
