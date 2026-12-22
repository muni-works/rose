# Neck power pins: 2 + 2 Mill-Max 0853 (PROPOSAL)

**Not approved, not for fabrication, nothing ordered.** Cam decides. The Round 1 chuk3 base and kit stay on hold; this doesn't change them.

**Not hot-pluggable:** don't connect or disconnect the neck cable at J15 or J800 with 48 V on. Those connectors have no contact order. Remove the head by twisting it off at the chuk.

![Both options, cut open through a 48 V pin](neck_pins.png)

A is on the left, B on the right, on the rose pro neck flange (grey) with the torc mini below (blue). Orange is the head's plate. Model: `neck_pins.loon`.

## Recommendation: B, the local boss
| | A: longer fixed half | B: local boss |
|---|---|---|
| change | whole back 4.5 mm thicker | two insulating bosses, 4.5 mm deep, under the power pins only |
| head height | **up 4.5 mm**, so the exposed neck goes from 54 to 58.5 mm | unchanged |
| look from outside | longer neck | **no change** |
| metal mass (modelled) | 63 g | 40 g |
| clearance to torc mini | 17 mm | 12.5 mm |

B clears the neck's motion. This half is fixed in the torso, and both neck motors sit above the chuk, so nothing moves past the bosses. They hang between the flange's four tabs. The half is turned 18° so that the power pins miss the tabs.

It grows 4.5 mm, not the 8-10 mm first estimated. That figure assumed the 15.2 mm solder-cup pin (0854); the board-mount 0853 is 9.6 mm long.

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
| price | $1.32 (Mouser) to $2.14 (DigiKey) each, so $5 to $9 for four | same |

**Our derating (estimate):** 9 A x 0.75 (enclosed) x 0.71 (contact resistance doubled by wear) = **4.8 A per worn pin**. With one contact open, the other carries the full 3 A.

## Spring force
| | |
|---|---|
| 4 power pins x 120 g | 4.7 N |
| 7 signal pins x 60 g (Mill-Max 0906) | 4.1 N |
| **total, pushing the head off** | **8.8 N** |
| leaf springs holding it on | about 300 N (estimate) |
| extra twist from pin friction | 0.05 N·m at friction 0.3, 0.09 at 0.5 |
| twist to lock today | about 1.2 N·m (estimate) |

- **Latch:** fine. The pins push straight along the axis, and the latch only stops rotation, so they put no load on it.
- **Twist:** about 4 to 7 % harder.
- **Seating:** the head must be pressed down with about 9 N before it turns. Its own weight helps; the head hasn't been weighed.

## Contact map on the neck
Angles are the line-wide map's.

| net | angle, radius | pin |
|---|---|---|
| GND | 84° and 70°, r 18.5 | 0853 |
| 48 V | 150°, r 18.5 and 160°, r 21.5 | 0853 |
| EN | 90°, r 21.5 | 0906 |
| CANH, CANL | 210° | 0906 |
| T1_N, T1_P | 270° | 0906 |
| ESTOP | 330°, r 18.5 | 0906 |
| SEATED (proposed) | 330°, r 21.5, short pad | 0906 |

- Head pads: GND from 22° to 86°, 48 V from 120° to 152° and from 130° to 162°.
- GND moves from 90° to 84° to clear EN. An existing tool's GND pad still covers both GND pins.
- The second 48 V pin runs in the MOT_A track. At lock it sits clear of a tool's MOT_A pad, **but it crosses that pad while turning**. So 48 V must be off until the head is seated.

## Checks
- Loon parts against their exports, point by point with meshcheck (vcad `990ec30`): 19 of 20 match. `fixed_half_b` matches in shape but its mesh has 20 unpaired edges, so **don't export it for fabrication**.
- Clashes, tested without vcad's boolean kernel on a 0.25 mm grid: none.

## Open
- 48 V is live on the bare pins when the head is off. Proposed fix: an eFuse in this fixed half, switched by SEATED. Its board isn't drawn here.
- Connectors at J15 (nerv) and J800 (nogn): one 3 A family to agree. JST GH is out (1 A per contact, 50 V).
- Not drawn: mounting screws to the flange, wire exits, the leaf springs and the harness channel.
- Rose mini isn't covered: its neck bore is Ø46, and its head doesn't fit J800.
- Contact life under the 45° wipe is unknown. Bench-test before committing.
- The current [0906 datasheet](https://www.mill-max.com/products/datasheet/0906-0-15-20-76-14-11-0) says 8 A at 30 °C rise, 6.4 A derated. An older distributor copy said 2 A. If the new figure holds, 2 + 2 of the small 0906 might also carry 3 A with no boss, but it has 0.99 mm of travel against 2.29 and half the force.
