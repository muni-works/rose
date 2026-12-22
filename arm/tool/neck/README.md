# Neck power pins: 2 + 2 Mill-Max 0853 on local bosses (PROPOSAL)

**Draft. Nothing ordered. DO NOT MAKE anything from these files:** vcad exports `fixed_half` with wrong geometry and `shroud` with an open mesh, see `DO-NOT-MAKE-fixed_half.txt`. The Round 1 chuk3 base and kit stay on hold and aren't changed here.

**Not hot-pluggable:** don't connect or disconnect the neck cable at J15 or J800 with 48 V on. Remove the head by twisting it off at the chuk.

![Cut open through a 48 V pin: head off on the left, seated on the right](neck_pins.png)

Black is the half fixed in the torso, white the insulating shroud and boss, orange the head's plate, grey the rose pro neck flange, blue the torc mini.

## The neck doesn't fit as drawn today
This comes from the chuk3 seat height, not from the power pins.

| chuk seat | result over tilt -20 to 49°, yaw ±57° (12 poses) |
|---|---|
| today (`CHUK_DEPTH` 18) | **skul's tilt motor overlaps the head plate by 6.7 cm³ and the fixed half by 0.7 cm³**, in every pose |
| 7 mm deeper | both clear, but the head plate and motor nearly touch |
| 10 mm deeper | 3.5 mm between them. skul wants 5 mm or more, for the bracket that has to pass under the motor |
| **12 mm deeper** | **5.5 mm between them** |

- **Proposed: seat the chuk 12 mm deeper in the torso.** The outside doesn't change. The flange and torc mini move down with it. Whether the chest has room hasn't been checked, and the torso's owner has to agree.
- **Two problems no seat depth fixes:** the tilt motor's corners cut 56 mm³ into the top of the torso's Ø60 pocket, and there's no cable path past the yaw motor (see Cables).
- skul's neck is a layout, not a design: nobody has designed the parts joining the tilt motor to the columns and chuks. skul confirmed the alignment (skul z -27 = torso z 536) but not the motion limits for this head. They come from `body/fab/checks/rom.txt`.

## Design
| | |
|---|---|
| Power pins | 4x Mill-Max 0853-0-15-20-82-14-11-0, all at r 18.5: GND at 70° and 84°, 48 V at 140° and 154° |
| Signal pins | 8x Mill-Max 0906: EN 90°, CANH/CANL 210°, T1 270°, ESTOP 330° (r 18.5), SEAT1 330°, SEAT2 300° (both r 21.5) |
| Bosses | two, insulating: 4.5 mm deep for GND, 6.75 mm for 48 V |
| Neck height and look | no change |
| Gap to the torc mini | 10.25 mm |

**48 V pins are recessed.** With the head off, their tips end 1.0 mm below the face, in a 3.2 mm wide groove in an insulating shroud. A raised pad on the head drops into the groove and turns along it.
- A rigid 12 mm test finger reaches 0.2 mm into the groove. A soft fingertip could go deeper; that needs a real part to check.
- A loose screw lying across the face can't touch 48 V. **A thin screw standing on end in the groove still can**, so the interlock is the main protection and the groove is the second.
- The raised pad only drops in at one of the three lug positions, so the head can't go on 120° out.
- **This breaks the line-wide fit.** A flat tool plate gets no 48 V here, and the head won't seat on an arm's chuk.

## 48 V is off unless the head is seated
nerv switches it at port 5, so the neck needs no eFuse board. nerv agreed the circuit; its new board placement isn't confirmed yet.
- **Two contacts, two values.** SEAT1 goes to the head's GND through 4.7k, SEAT2 through 10k. nerv's hardware allows 48 V only when both read in range. The MCU has to ask as well.
- **One stuck or shorted contact can't turn it on.** Open, shorted to GND, 48 V, EN, ESTOP or each other: none gives two good readings.
- **The resistors go on nogn if it has room.** Then 48 V also needs both cables whole, both plugs in and GND connected. Otherwise they go on the head's contact plate.
- nogn's own eFuse and EN stay as a second layer.

**Order when the head is untwisted** (geometry, not tested):

| twist | what opens |
|---|---|
| 4 to 5.4° | SEAT1, SEAT2 and EN |
| from 15° | first 48 V pin |
| from 29° | second 48 V pin |
| 45° | GND, as the head lifts off |

That leaves at least 9.6° between SEAT and the first 48 V pin. nerv guarantees switch-off within 5 ms, so a hand would have to turn faster than about 1,900°/s to beat it. A fast hand is about 450°/s (estimate), or 21 ms.

## Connectors
**One keyed 12-way Molex Micro-Fit 3.0 at both ends.** Agreed with nogn for J800, if its placement trial works. nerv hasn't answered for J15 yet.
- **Why not XT30(2+2):** nerv's limb ports and nogn's 12 V head pack (J12) already use the male XT30PW(2+2), so the neck cable would plug into either. Amass lists no female board version that we could find.
- **Rating:** 5 A per contact at 20 AWG with 12 circuits, 30 °C rise (nogn, from Molex PS-44300-001 rev L3, an older revision and partly interpolated). 3 A through one contact is inside that. 22 AWG isn't enough margin.
- **No separate return pin:** if the main GND opened, up to 3 A would go through it.

Pin n sits across from pin n + 6. 48 V only touches 48 V and GND, including diagonally.

| pin | net | pin | net |
|---|---|---|---|
| 1 | 48V | 7 | 48V |
| 2 | GND | 8 | GND |
| 3 | CANH | 9 | CANL |
| 4 | EN | 10 | ESTOP |
| 5 | SEAT1 | 11 | SEAT2 |
| 6 | T1_P | 12 | T1_N |

If GND opens, the head's ground can rise towards 48 V until nerv switches off. nogn is adding a 2.2k series resistor on ESTOP and 100 V capacitors on T1. Its CAN chip is rated ±58 V, and nerv still has to check its own.

## Cables
- **Torso side:** the wires go straight down past the torc mini at r 23. Nothing there moves relative to them.
- **Head side, tilt:** single wires side by side, up both sides of the tilt motor, crossing its axis so they only bend. Clear in every pose, given 9 x 3 mm notches in the column and top chuk.
- **Head side, yaw: no route exists.** Only 0.5 mm separates the yaw motor (r 28.5) from skul's yoke ring (r 29). A notch in the ring lets the cable through, but ±57° also needs about 63 mm of spare cable, and the drawing has nowhere for it. skul will notch the ring but has no space for the slack yet.
- Wire: 20 AWG, two each for 48 V and GND. About 0.25 m in the torso and 0.25 m in the head (estimate).

## Pin: Mill-Max 0853-0-15-20-82-14-11-0
| | value | source |
|---|---|---|
| current | 9 A at 10 °C rise, free air | Mill-Max catalog p. 28 |
| | 12 A at 30 °C rise, free air; 9.6 A with Mill-Max's 20 % derating | [datasheet](https://www.mill-max.com/products/datasheet/0853-0-15-20-82-14-11-0) |
| stroke | 1.14 mm mid (rated), 2.29 mm max | datasheet |
| force | 25 g initial, 120 g at mid stroke | datasheet |
| resistance | 20 mΩ max | datasheet |
| life | 100,000 to 1,000,000 cycles at mid stroke, pressed straight | datasheet |
| vibration, shock | no break over 1 µs at 20 g, 10-2000 Hz; 50 g shock | datasheet |
| stock | Mouser 16,577; DigiKey 48,086 | listings via search, undated |
| price | $1.32 (Mouser) to $2.14 (DigiKey) each | same |

**Our derating (estimate):** 9 A x 0.75 (enclosed) x 0.71 (contact resistance doubled by wear) = **4.8 A per worn pin**. With one contact open, the other carries the full 3 A.

The current [0906 datasheet](https://www.mill-max.com/products/datasheet/0906-0-15-20-76-14-11-0) says 8 A at 30 °C rise, 6.4 A derated. An older distributor copy says 2 A. We only use it for signals.

## Spring force
| | |
|---|---|
| 4 power pins x 120 g + 8 signal pins x 60 g | **9.4 N** pushing the head off |
| leaf springs holding it on | about 300 N (estimate) |
| extra twist from pin friction | 0.05 to 0.09 N·m, on about 1.2 N·m (estimate) |

The latch only stops rotation, so the pins put no load on it.

## Checks
| check | result |
|---|---|
| Overlaps in the seated chuk, 16 parts, 0.25 mm grid | none, apart from pins in their own boards and the 0.1 mm pad recess |
| Neck motion, 12 poses, 0.5 mm grid | pins, bosses and torso cables clear. The clashes are listed at the top |
| Exported mesh against the design | 14 of 16 parts match (vcad `990ec30`; `torc_mini` at 0.25 mm because of facets, the rest at 0.1). **`fixed_half` is wrong**: about 3.3 mm³ off round the pin holes, 9 open edges. `shroud` has the right shape but 111 open edges |

**Not checked:** the skull shell and collar fairing in motion, positions between the 12 poses, the real motor shapes, and turning the head on or off.

Rerun with `node neck_motion.mjs 12` (seat 12 mm deeper). It needs `VCAD`, and `CLASH` set to the `clash` program from gryp-meshcheck.

## Open
- Cam: is the neck OK like this?
- Seat depth, the pocket clash and the yaw cable route, with skul and the torso.
- Connector: nerv's answer for J15, and placement trials at both ends.
- Bench test: `CONTACT-TEST.md`. Not run.
- Not drawn: screws to the flange, leaf springs, wire strain relief.
- Rose mini isn't covered: its neck bore is Ø46.
