# Neck power pins: 2 + 2 Mill-Max 0853 on local bosses (PROPOSAL)

**Draft. Nothing ordered. DO NOT MAKE anything from these files:** `fixed_half` has wrong geometry in export and `shroud` isn't cleared, see `DO-NOT-MAKE-fixed_half.txt`. The Round 1 chuk3 base and kit stay on hold and aren't changed here.

**Not hot-pluggable:** don't connect or disconnect the neck cable at J15 or J800 with 48 V on. Remove the head by twisting it off at the chuk.

![Cut open through a 48 V pin: head off on the left, seated on the right](neck_pins.png)

Black is the half fixed in the torso, white the insulating shroud and boss, orange the head's plate, grey the rose pro neck flange, blue the torc mini.

## The neck motors don't fit as drawn
This isn't caused by the power pins. skul's tilt motor is too big for the neck collar and also overlaps the chuk's head plate. Every layout that fits changes the outside, so Cam has to choose first: see [NECK-LAYOUT.md](NECK-LAYOUT.md).

The chuk sits 17 mm deeper than today: 12 as first agreed with rose, 5 more for thicker claws. rose agrees from the drawing. The options all assume it.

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
nerv switches it at port 5, so the neck needs no eFuse board. nerv has placed the circuit but not routed it.
- **Two contacts, two values.** SEAT1 goes to the head's GND through 4.7k, SEAT2 through 10k. nerv's hardware allows 48 V only when both read in range. The MCU has to ask as well.
- **It's done in hardware.** Checked in nerv's netlist (branch `nerv-power-copper`, bb0d4fe1): comparator U33 pulls P5_EN low through D41 unless both lines are in range, whatever the MCU does. With no firmware, a 10k resistor holds P5_EN low, so 48 V stays off.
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

**This order only holds for turning.** If claws, lugs or lock break and the plates tip apart, both 48 V pins can open before SEAT, because both SEAT pins sit on the opposite side. That's so for about a quarter of all directions. Pulled straight apart, nothing is left of SEAT's lead with tolerances. One SEAT pin beside the 48 V pins might fix the tipping; not drawn.

That leaves at least 9.6° between SEAT and the first 48 V pin. nerv guarantees switch-off within 5 ms, so a hand would have to turn faster than about 1,900°/s to beat it. A fast hand is about 450°/s (estimate), or 21 ms.

## Connectors
**One latched 12-way plug at each end, wired pin number to pin number.** Agreed with nerv and nogn.
- **nerv, J15:** Molex Nano-Fit 1053141112. Placed in nerv's layout, not routed yet. **Its rating with 12 circuits, 20 AWG and heat isn't confirmed.** It has to carry 1.5 A per contact, and 3 A with one open.
- **nogn, J800:** Molex Micro-Fit 43045-1200. 5 A per contact at 20 AWG with 12 circuits and 30 °C rise (nogn, from an older Molex sheet, partly interpolated). Placed on the back of nogn, cable exit about 41 mm along the bottom edge; no shorts or clearance errors in KiCad 10.0.9 with signals unrouted. nogn still has to check the footprint against Molex's drawing.
- **Why not XT30(2+2):** nerv's limb ports and nogn's 12 V head pack (J12) use it, so the neck cable would plug into either.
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

## If the head loses GND
There are already two GND pins in the chuk. Both make first and break last. **Keep them as two separate wires from J15 to J800, with no shared joint**, so one failure leaves GND connected. A third pin fits in the chuk (at 56°), but the 12-way plugs have no contact for it.

If both open, the head's GND rises towards 48 V until nerv switches off (guaranteed within 5 ms):

| 48 V bus | after 5 ms (nogn's estimate) | worst case |
|---|---|---|
| 50.4 V, battery full | 27 V | 50.4 V |
| 55.6 V | 32 V | 55.6 V |
| 60 V | 37 V | **60 V** |

- **Check chips against the worst case,** which is the full bus.
- **nogn's feed** is changing to come straight from the pack side, so braking no longer reaches it: 52.2 V at most plus spikes (nerv).
- **CAN:** nerv and nogn are both changing to TI TCAN1042HGV, ±70 V on the bus pins. **RobStride gives no limit for its motors' CAN pins.**
- **T1:** nogn's PHY allows only -0.3 to 4 V on its pins, so nogn is adding a clamp.

## Neck motor power (PROPOSAL, waits for the layout)
The neck motors get their own feed, nerv's port 6. STOP and SEAT both turn it off; nogn stays on after STOP. Motor current never goes through nogn's pins.

- **Contacts:** 2x 48 V and 2x GND, same 0853 pin, on an inner ring at r 12, one in each gap between the flange tabs. In a trial model they clear the flange, torc mini and the other pins. The signal bundle has to move a few mm.
- **Strength with these cuts: fine.** A stress simulation of the disc gives at most 21 MPa per 10 N·m, with or without them ([NECK-LAYOUT.md](NECK-LAYOUT.md#loads-on-the-chuk-estimates)). The claws are the weak part. My older hand estimate was much higher: the disc's plain bending stress goes from about 134 to 145 MPa at 33 N·m, but about 2.6 times that at the edges of the holes. 6061 isn't enough; see the chuk table in [NECK-LAYOUT.md](NECK-LAYOUT.md).
- **Turning the head on:** by angle, no pad or ridge crosses another net's pin at r 12. Not modelled.
- To see the cuts, set `MOTOR` to 1 in `neck_pins.loon`. The pins, boards and pads aren't drawn.
- **Plug on nerv:** J19, Molex Nano-Fit 2x2 1053141204, pins 1 and 3 are 48 V, 2 and 4 GND.
- **CAN protection next to the motors:** about 15 x 20 mm to be kept free (nerv's guess), only if the bench test shows the motors need it.
- **Current (calculated upper bound):** 2.7 A at 50.4 V, 3.8 A at 36 V, both motors peaking, with firmware limits of 4 N·m tilt, 3 N·m turn and 4 rad/s. Without those limits a motor could ask for 13.4 A (RS00) or 9.5 A (EL05), so nerv's trip has to protect the contacts.
- **nerv's trip:** about 4.8 A after 0.2 s, and 7 A (6.1 to 7.9) within microseconds. So a pin can see up to about 8 A for 0.3 s. **I can't show a worn pin survives that; it goes in the bench test.**
- **CAN:** shared with nogn on port 5's bus, classic 1 Mbit/s. Unpowered motors on a live bus need a bench test.

## Cables
- **Torso side:** the wires go straight down past the torc mini at r 23. Nothing there moves relative to them.
- **Head side:** waits for the motor layout. skul's layout has no route past its yaw motor.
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
| Pins, bosses and torso cables against skul's placeholder neck, 12 poses, 0.5 mm grid | clear, with the old chuk and the old depth. Not repeated |
| Neck motors, skull and collar, 56 poses per option | see NECK-LAYOUT.md |
| Exported mesh against the design | 14 of 16 parts match (`torc_mini` at 0.25 mm because of facets, the rest at 0.1). **`fixed_half`: DO NOT MAKE, wrong geometry in export.** `shroud` isn't cleared either |

**Not checked:** turning the head on or off.

**Every part here stays do-not-make** until its own export has been checked against the design.
- The overlap, pose and stress checks don't use vcad's meshes. They read the design tree from the `.vcad` file and work out the shapes themselves. Five exports of `neck_pins.loon` gave the same tree (`f9d308853ee04bd2`), only with the keys in a different order.
- **They only cover the design, not a made part.** Once the fix is merged, export once, note that file's checksum, compare the mesh with the design point by point, and rerun the pose check on that same file.

`neck_motion.mjs` is the older check against skul's simple blocks. With the thicker head plate those blocks no longer fit (they never did with real motors), so the check that counts is `neck_options.mjs`. It needs `VCAD`, and `CLASH` set to the `clash` program from gryp-meshcheck.

## Open
- Cam: is the neck OK like this?
- Neck motor layout: [NECK-LAYOUT.md](NECK-LAYOUT.md). The bracket, stops, loads and yaw cable follow from it.
- Neck motor contacts: pins, boards and pads to draw; pulse test at nerv's trip.
- Nano-Fit rating at J15.
- Bench test: `CONTACT-TEST.md`. Not run.
- Not drawn: screws to the flange, leaf springs, wire strain relief.
- Rose mini isn't covered: its neck bore is Ø46.

## For the build docs
- **Do not lift the robot by its head.** Put this on a label too. What happens if someone does: [NECK-LAYOUT.md](NECK-LAYOUT.md#nobody-should-lift-the-robot-by-its-head).
- What to measure and test first: [BENCH.md](BENCH.md).
