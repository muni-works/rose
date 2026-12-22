# Mini head pack: which 18650 cell

2026-12-22. Calculated from published figures. No cell has been measured here.

**Recommendation: Molicel P28A**, if about 18 % less run time is acceptable. It is the only one of the four whose maker publishes both a DC resistance and temperature limits. By this calculation an aged P28A pack runs cooler than a new one with the Samsung 35E it replaces. Decide after measuring a few cells of each.

## Compared

Resistance under load, capacity and energy come from one independent tester who measured all four the same way (lygte-info.dk, two cells each, new). The tester rounds resistance to 10 mΩ.

| | Samsung 35E (today) | Samsung 30Q | Murata VTC6 | **Molicel P28A** |
|---|---|---|---|---|
| DC resistance, maker's public sheet | none found | none found | none found | **20 mΩ** (10 A for 1 s) |
| DC resistance, independent test | 60 mΩ | 40 mΩ | 30 mΩ | 30 mΩ |
| Capacity at 3 A, to 2.8 V | 3.30 Ah | 2.86 Ah | 2.94 Ah | 2.62 Ah |
| Energy at 3 A, 3 cells | 34.7 Wh | 30.8 Wh | 31.8 Wh | 28.5 Wh |
| Discharge temperature, maker | no public sheet found | no public sheet found | 60 °C, from a reseller | −40 to 60 °C |

The maker's 20 mΩ is after 1 s. Resistance keeps rising for minutes, and heat depends on the longer figure, so the heat table uses 30 mΩ.

## Run time and heat

Run time: full cells to 2.8 V at a steady load, no reserve, new cells. The real pack stops charging at 4.15 V a cell and so gives a little less.

| | 35E | 30Q | VTC6 | P28A |
|---|---|---|---|---|
| 47 W (skul's worst case) | not worked out | not worked out | not worked out | 35 min |
| 41 W | 50 min | 45 min | 46 min | 41 min |
| 20 W | 107 min | 93 min | 97 min | 86 min |

**What the head really gets at 47 W with the P28A.** It starts at 4.15 V a cell, and nogn's rule shuts it down before the cells are empty. Read off the tester's 0.2 A curve, so give or take a few minutes. Warm room.

| nogn shuts down at | new | aged to 80 % capacity |
|---|---|---|
| 3.32 V per cell at rest (measured resistance, or the table for a warm, aged cell) | about 31 min | about 25 min |
| 3.60 V per cell at rest (until the pack's new firmware is in, or when values are missing) | about 21 min | about 17 min |

**Room temperature limits:** only skul's table counts, `head/desk/cooling/LAYOUT.md`. It includes the yaw motor between the battery legs. **Withdrawn (2026-12-22):** the table that stood here, with 31 °C for an aged P28A and VTC6, 28 for the 30Q and 21 for the 35E. It left the motor out.

- **VTC6** is as cool and gives about 12 % more run time than the P28A. Murata sells only to companies that build it into a product, and its public one-page sheet has no current or temperature limits. It is the second choice.
- **30Q** gives slightly less than the VTC6 in both.

## In the cold

From the P28A sheet's discharge curves at 2.8 A, compared with its curve at 23 °C, for a new cell: about 60 mΩ at 0 °C and 125 mΩ at −20 °C. The cell warms itself during that test, so the first minutes are worse. For an aged cell, multiply by 1.5 (a guess): 90 mΩ at 0 °C, 190 mΩ at −20 °C.

## What changes in the pack

- **Capacity setting:** 2,800 mAh. The firmware has 5,000 mAh, for the 21700 pack.
- **Resistance the head expects:** the warning level for an aged pack has to be set again after measuring.
- **Nothing else.** The voltage limits, 57 °C cut-off, 10 A limit and 0 to 45 °C charging window all stay inside the P28A's sheet. So does the 2 A charge current: its standard is 2.8 A.

## Temperature and charging, for skul's room table

- **The maker's limits** are 0 to 60 °C for charging and −40 to 60 °C for use, both as ambient temperature. **45 °C is our own limit.** Charging stops at 45 and starts again at 43, after a pause of at least 5 minutes (rose#156, tested in simulation only; it was 40 before. skul: on USB-C in a 30 °C room the cells only cool to 40.6, so charging would never come back).
- **Sensor error around 45 to 50 °C: about ±1 °C** for sensor and chip together, by hand: sensor 1 % and 1 % B-value (0.5 to 0.6 °C), the chip's pull-up drift (0.3 °C), the rest rounding. How well the sensor touches the cell isn't in that and isn't measured. **Use 2 °C.** The pack uses the hottest of its three readings.
- **Heat from charging at 2 A:** cells 0.4 W new, 0.5 W aged (30 and 45 mΩ each), and about 1.5 to 2.5 W in the charger (24 W out at 90 to 94 %). TI's typical curves give about 94.5 % from 20 V and 96.5 % from 12 V, on TI's board, before our fuse, shunts and `Q7`. By hand, not measured.
- **On the neck** the head runs from nogn's 12.0 V rail, not from the cells, once the pack has fallen to about 12.0 V (nogn). Above that the cells still carry it.
- **2 A is a limit on everything the charger puts out,** head included: 18 to 25 W, depending on the pack's voltage. So 20 V on USB-C brings no more than 15 V would, unless that setting goes up. The cell's standard charge current is 2.8 A.
- **On USB-C** everything goes through the pack. The charger gives 2 A at most and the cells the rest: at 47 W about 2.3 A instead of 4.3 A, so 0.5 W of heat instead of 1.7 W (new cells). With charging paused the cells carry it all.

## Housing of the head pack

Agreed with skul, not drawn: closed plastic all round every cell, 1.2 mm wall (V-0), 21.6 mm outside at most, tolerances included. The pack is held only by its housing, on two shoulders on the box: one to stand on, one for the bar that holds it down. Fall: calculate with 150 times gravity, the shock from the UN 38.3 transport test for small batteries, about 325 N at 220 g, and twice that for the plastic.

**Answer to skul's first drawing (2026-12-22, two seats at z 70, x -28 to -20). By hand, nothing drawn or tested:**

- **The seats are too far back.** The pack's balance point is near x -13, about 7 mm in front of them, so it tips forward. The seats have to reach from behind x -13 to well in front of it.
- **The plain 1.2 mm wall can't carry a shoulder.** 325 N, 4 to 8 mm away from the wall, bends it with roughly 150 MPa or more, several times what printed plastic takes, and presses it onto the cell. The shoulder has to be a rib that joins leg, middle cell housing and box.
- **Bar:** two hard pads on the box, over ribs that go down past the board. Never on the tops of the legs, where the welds are.
- **Trapped wire:** height alone doesn't show a 1.0 mm wire, because the tolerances add up to more. So each seat is a post in a pocket of the housing, with less gap at the side than a wire is thick. A wire across it keeps the pack up by the depth of the pocket.

**Second round with skul (2026-12-22): four posts on the motor cage's top plate, z 88.4. A sketch, by hand. Final only after skul's frame calculation.**

- **Posts:** 9 mm across (7 would see about 40 MPa in a sideways fall), top at z 92.5, in pockets 9.8 mm wide and 4 mm deep. Printed by skul; a steel screw goes through if the test piece fails. The pack's ribs end at z 88.9.
- **Rear pair** at x -22 (asked for; skul had -21), y ±14, for about 2.4 mm to the nearest screw head instead of 1.5. A rib runs from each leg over the post to the middle cell's housing and up to the box, so the load doesn't end on the 1.2 mm wall.
- **Front pair** at x +4, y ±21 (agreed), midway between two screw heads. The rear posts carry about 65 %.
- **Bar pads** at x -26 to -16, y -30 to -20 and y 22 to 32, top at z 127.5 at most.
- **Weight: use 240 g.** Ribs and pads add about 10 g to the 220 g. That's 353 N at 150 times gravity, 710 N doubled.

## Measuring a cell

Needs: 3 cells of each type, an electronic load with separate sense wires, a voltmeter that shows 1 mV, a thermocouple, and a warm box. Do it on a surface that can't burn, with someone present. Stop at 60 °C on the cell or 2.8 V.

1. Charge to 4.15 V. Take out half the capacity at 0.5 A.
2. Tape the thermocouple to the middle of the cell. Leave it in the box at 35 to 40 °C for 2 hours with no load.
3. Connect the sense wires to the cell's own ends, not to the holder. Write down voltage **V0** and temperature.
4. Load with 4.0 A. Write down the voltage after 1 s (**V1**), after 30 s (**V30**) and after 5 min (**V300**), and the temperature.
5. Switch the load off. After 30 min write down the voltage (**Vr**).
6. Repeat with 80 % and 20 % left, and once at 25 °C with half left.
7. Highest load: at 25 °C with half left, load with 4.5 A (47 W on the whole pack, skul's worst case) for 30 min. Write down the voltage at the start and every 5 min, and the temperature. Use 4.5 A instead of 4 A in the formulas.

| Result | Formula | Used for |
|---|---|---|
| R at 1 s | (V0 − V1) / 4 A | comparing with the maker's sheet |
| R at 30 s | (V0 − V30) / 4 A | comparing with what the pack reports |
| **R long** | (Vr − V300) / 4 A | **heat.** Using Vr takes out the charge used during the test |

Send skul the highest R long of the three cells at 35 to 40 °C. For an aged figure, repeat after 200 full charges.

## Sources

[P28A product data sheet](https://www.rosebatteries.com/hubfs/INR18650P28A-V2-80093.pdf) · [103AT sensor](https://static.rapidonline.com/pdf/30167_v2.pdf) · Tests: [35E](https://lygte-info.dk/review/batteries2012/Samsung%20INR18650-35E%203500mAh%20(Pink)%20UK.html), [30Q](https://lygte-info.dk/review/batteries2012/Samsung%20INR18650-30Q%203000mAh%20(Pink)%20UK.html), [VTC6](https://lygte-info.dk/review/batteries2012/Sony%20US18650VTC6%203000mAh%20(Green)%20UK.html), [P28A](https://lygte-info.dk/review/batteries2012/Molicel%20INR18650-P28A%202800mAh%20(Gray)%20UK.html) · [VTC6 limits, reseller](https://www.18650batterystore.com/collections/sony-murata-18650-batteries/products/sony-vtc6)
