# Folded mini: readiness for fab files (2026-12-22)

**Verdict: not ready.** Source: `arm/lymb_mini_folded.loon` at 3f079c2. **C** calculated, **E** estimated, **Q** quoted (none).
"SCS" is SendCutSend's published limits for 5052-H32, .125", read 2026-12-22 from their
[bending calculator](https://sendcutsend.com/bending-calculator/), [bending guidelines](https://sendcutsend.com/guidelines/bending/),
[min/max chart](https://sendcutsend.com/materials/processing-min-max/) and [bend deformation](https://sendcutsend.com/guidelines/bend-deformation/) pages.

## Must fix before cut files
1. **Part 3 doesn't unfold.** 46% of the J3 bulkhead is on the far side of its bend, where 87% of it would land on the web (C). The bulkhead needs its own part or a different bend.
2. **The J2 screws clash.** The four M4 heads on part 3's web sit inside one J2 motor, so only one motor can be bolted as drawn.
3. **No screw holes are cut in any part.** The model draws screw heads only. The bores are there: Ø60 in the base, Ø32 in part 3, Ø20 in part 5.
4. **No bend reliefs.** On parts 3 and 4 the return flanges run right up to the next bend.
5. **Turret cheeks are too tall for SCS** (table below).
6. **Part 5 hits its shell**: 2.5 mm past the outer skin near J7 (C).

## Bends against SCS
| check | design | SCS | result |
|---|---|---|---|
| Inside radius | 3.175 mm | 3.175 mm | ok |
| K-factor | 0.44 | 0.44 | ok |
| Bend allowance, 90° | 7.182 mm (C) | formula only; it gives 7.18 | ok |
| Bend deduction, 90° | 5.518 mm (C) | 5.486 mm | 0.03 mm per bend; use theirs |
| Shortest flange, formed | 14.35 mm (C) | 12.09 mm | ok |
| Channel base ≥ 2 × flange, parts 3 / 4 / 5 | 3.9 / 2.2 / 2.2 (C) | 2 | ok |
| Channel base ≥ 2 × flange, base hat | 2.6 (C) | 2 | ok |
| Channel base ≥ 2 × flange, **turret** | **0.8**: 92.5 mm base, 114.5 mm cheeks (C) | 2 | **fails** |
| Hole edge to bend line, screw holes | 11 mm or more (C) | 8.0 mm | ok |
| Hole edge to bend line, **part 3's shell hole at x = 55** | **6.2 mm** (C) | 8.0 mm | **fails** |
| Bend relief depth | none drawn | 6.86 mm | **missing** |
| Bend relief width, Z-bend minimum, M3 PEM nut in this sheet | | not found on the pages read | open |
| Angle / position tolerance | | ±1° / ±0.38 mm, more with each extra bend | allow for it at the motor faces |

## Strength and stiffness
Beam estimates by hand from the drawn sections, including the arm's own weight. Not FEA. Motors, joints and screws are taken as rigid
and the shell as adding nothing. No rated payload is agreed, so both 0.5 and 1.0 kg are shown. 5052-H32 yield is taken as 193 MPa (E, handbook).

| arm straight out | 0.5 kg | 1.0 kg |
|---|---|---|
| J3 at 0°: sag from parts 3 to 5 | 0.04 mm (C) | 0.06 mm (C) |
| J3 at 90° (channels on their side): sag from parts 4 and 5 | **1.8 mm** (C) | **2.8 mm** (C) |
| Highest stress, J3 at 90° | 45 MPa (C) | 67 MPa (C) |

- **The weak spots** are the plain strips between the flanges and the motor lobes, 32 × 3.175 mm.
- **At J3's 17 N·m peak torque** (a crash or a hard stop) those strips reach about 316 MPa (C), past yield: they would bend. Longer flanges fix both this and the sag.
- The base and turret weren't calculated.

## Clearance
Model sampled on a 3 mm grid, one joint at a time, others at zero except as noted. Contacts under a few mm can be missed.

| joint | metal, motors and screws (C) |
|---|---|
| J1, J3 | clear for a full turn |
| J2 | clear to −180°; down, the tool meets the desk between 25° and 30° |
| J4, J3 at 0° | clear to −140° and +120° |
| J4, J3 at 90° | clear to ±140° |
| J4, J3 at 180° | clear to −120° and +140° |

- **Shells are worse.** With the cutaway shells, the forearm shell meets the upper shell by +10° and part 4 by −20° at J4. The turret already overlaps the upper shell at zero, and more so by −5° and +10° at J2. The sculpted shells in `lymb_mini.loon` weren't swept.
- **Not checked:** J2 and J4 moving together, cables, connectors, rose's body.

## Mass and payload
- **Mass:** metal 573 g (C; the audit says about 524 g). 2.42 kg moves past J2, with 3 mm shells as drawn (C). The whole arm comes to about 3.3 kg (E), because the base and turret shells were taken from the kit's; the audit says about 3.0.
- **Payload** is what each joint can hold straight out, continuously. Motor ratings are estimates scaled from RobStride's data. The heat derating comes from the kit's shell model (E).

| joint | holds (C from E inputs) |
|---|---|
| J2, twin RS02 | 1.57 kg |
| J3, RS02 | 1.55 kg |
| J4, RS00 | **1.20 kg**, the limit on a desk |
| J1 on a desk | yaw only, no gravity load |
| **J1 on rose, RS02** | **0.50 kg cold, about 0.41 kg if derated like J2: the limit on rose** |
| J1 on rose, RS03 | 2.79 kg |

The fastener audit's "1.28 kg minimum" leaves J1 out, and compares against the retired 6-DOF kit mini (4.66 kg, 0.50 kg). The 5-DOF kit mini was 4.38 kg and 1.12 kg.

## What the J1 bench test could change
- **On rose, holding torque decides it.** At 0.5 kg J1 needs 4.4 N·m, exactly the RS02's estimated 4.4 N·m continuous rating. A lower measured rating cuts the payload by about 0.28 kg per N·m.
- **On a desk, the bearing decides it.** J1 sees about 4.4 N·m of bending at 0.5 kg and 6.2 at 1.0 kg (C). RobStride publishes no limit, so test at 1.25 × that.
- **If the RS02 fails either test**, J1 goes back to an RS03: Ø107 × 56.6 instead of Ø78.5 × 41.5, and 0.5 kg heavier. That changes the base deck, turret floor, bolt patterns, J1 height, base shell and rose's shoulder socket. **Don't cut parts 1 and 2 before this test.** Parts 3 to 6 don't depend on it.

## Can vcad make the cut files?
Tried in scratch with the 05:21 Dec 22 build. No fab files were made.
- **As drawn, no.** The parts are boxes and bend pieces joined together, and vcad's solid-to-flat tool refuses all five.
- **Redrawn with vcad's sheet-metal functions, partly.** A two-flange bracket unfolded correctly, with SCS's K-factor and bend lines in the DXF.

Missing from vcad:
1. **Holes and shaped ends on a flange.** Only the base panel can have them. The turret's bolt circles and round cheeks, and every motor bulkhead, need this.
2. **Round holes as circles.** Holes are entered as point lists, so they come out as short straight lines.
3. **A command-line way to write the DXF.** `vcad export` has none; it only works through the MCP server.
4. **The 2:1 channel rule** in the SCS check. It passed a bracket that breaks it.
5. **A correct solid-to-flat tool.** A plain U-bracket came out L-shaped, 205 × 123 mm instead of about 311 × 48, with no error. **Don't use it for fab.**

Every export still gets a point-by-point check against the design.
