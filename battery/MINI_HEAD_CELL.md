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

Hottest cell above room temperature, with skul's formula (`head/desk/cooling/cells.rs`) and 25 % less air than designed. Aged means 1.5 times the resistance, which is a guess.

| | 35E | 30Q | VTC6 | P28A |
|---|---|---|---|---|
| New | 20 °C | 16 °C | 14 °C | 14 °C |
| Aged | 27 °C | 20 °C | 17 °C | 17 °C |
| Aged, warmest room before a cell reaches 48 °C | 21 °C | 28 °C | 31 °C | 31 °C |

**What it doesn't fix:** skul's airflow alone limits full power to a room of about 25 °C with any battery. A better cell brings the aged pack back up to that limit, not past it.

- **VTC6** is as cool and gives about 12 % more run time than the P28A. Murata sells only to companies that build it into a product, and its public one-page sheet has no current or temperature limits. It is the second choice.
- **30Q** gives slightly less than the VTC6 in both.

## In the cold

From the P28A sheet's discharge curves at 2.8 A, compared with its curve at 23 °C, for a new cell: about 60 mΩ at 0 °C and 125 mΩ at −20 °C. The cell warms itself during that test, so the first minutes are worse. For an aged cell, multiply by 1.5 (a guess): 90 mΩ at 0 °C, 190 mΩ at −20 °C.

## What changes in the pack

- **Capacity setting:** 2,800 mAh. The firmware has 5,000 mAh, for the 21700 pack.
- **Resistance the head expects:** the warning level for an aged pack has to be set again after measuring.
- **Nothing else.** The voltage limits, 57 °C cut-off, 10 A limit and 0 to 45 °C charging window all stay inside the P28A's sheet. So does the 2 A charge current: its standard is 2.8 A.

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

[P28A product data sheet](https://www.rosebatteries.com/hubfs/INR18650P28A-V2-80093.pdf) · Tests: [35E](https://lygte-info.dk/review/batteries2012/Samsung%20INR18650-35E%203500mAh%20(Pink)%20UK.html), [30Q](https://lygte-info.dk/review/batteries2012/Samsung%20INR18650-30Q%203000mAh%20(Pink)%20UK.html), [VTC6](https://lygte-info.dk/review/batteries2012/Sony%20US18650VTC6%203000mAh%20(Green)%20UK.html), [P28A](https://lygte-info.dk/review/batteries2012/Molicel%20INR18650-P28A%202800mAh%20(Gray)%20UK.html) · [VTC6 limits, reseller](https://www.18650batterystore.com/collections/sony-murata-18650-batteries/products/sony-vtc6)
