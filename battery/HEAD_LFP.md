# The head's battery with three LFP cells: plan

2026-12-22, by hart. **Cam decided it: three LFP cells in series, no capacitor buffer.** For the Coordinator, nogn, skul, multisim and audit. On paper: nothing drawn, ordered or measured. nogn's side is in `electronics/nogn/HEAD_LFP.md` (#54), the gas figures in `battery/HOT_GAS.md` (#36).

**[D]** maker's data sheet, **[C]** calculated by hand, **[E]** estimate.

## Short version

- **Cell: Lithium Werks APR18650M1B, three in series, one in parallel.**
- **Run time about 10 minutes at 47 W, plus a reserve to sit down and shut down.** Aged about 7. At 25 W 20 and 15.
- **It carries nogn's 70 W peak, new and aged, down to 20 % charge at room temperature.** Cold isn't known.
- **The neck charges, USB-C doesn't.** 10.65 V, 1 A, only from 0 to 45 °C.
- **Nearly every voltage limit in the pack's firmware is wrong for these cells.** Two of them are dangerous, two would switch the head off in normal use. One chip on the board changes.
- **The board has no place in the mini's head yet.** Best way so far: the charger moves to nogn's board, the rest is split in two.
- **The lab gas test is still needed before live cells go near people.** It isn't needed to build and test the electronics.

## 1. The cell

**APR18650M1B, part number 300749-006.** Data sheet of January 2019. In a web search it was for sale at several shops, at about 4 to 15 dollars; stock not confirmed.

| | one cell | three in series |
|---|---|---|
| Voltage, nominal | 3.3 V [D] | 9.9 V |
| Full, resting | about 3.33 V [E] | about 10.0 V |
| Charging, at most | 3.6 V [D], **we take 3.55** | **10.65 V** |
| Lowest allowed | 2.0 V [D], **we stop at 2.63** | 7.9 V |
| Capacity | 1.2 Ah typical, 1.1 at least [D] | the same |
| Energy | 3.63 Wh [D] | 10.9 Wh |
| Current, steady / 10 s | 30 / 50 A [D] | the same; we need 8.6 A |
| Inner resistance, 1 kHz | 12.6 mΩ [D] | 38 mΩ |
| Voltage drop per ampere after minutes | about 25 to 27 mΩ, read off the sheet's curves at 10 A [C] | about 80 mΩ |
| Discharging / charging / storing | −30 to 55 °C / 0 to 55 °C / −40 to 60 °C [D] | our limits in section 2 |
| Life at 10 A | over 2,000 full cycles at 23 °C, to 80 %; about 1,000 at 45 °C (curve) [D] | |
| Size | 18.3 ± 0.2 × 64.95 ± 0.2 mm [D] | plan 19 × 70 mm each, with sleeve and tabs [E] |
| Weight | 39.5 g [D] | 118.5 g; **pack about 215 g** with board, fuses and lead, without a case [E] |
| Vent opens at | 1.8 to 2.4 MPa [D] | |
| Papers | UN 38.3, UL 1642, IEC 62133-2 [D] | the pack needs its own UN 38.3 |

**Why this one:** it's the only 18650 LFP cell found with a full data sheet that carries the current easily. The maker's 1.8 Ah type (AER18650m2A2) is only allowed 5.4 A, the head needs 8.6. 26650 cells are too big for the mini.

**Voltage at nogn's plug, 23 °C [C].** 25 mΩ per cell new, 50 aged (double, assumed), 30 mΩ for board, fuses and lead.

| charge | new, 70 W | aged, 70 W | new, 47 W | aged, 47 W |
|---|---|---|---|---|
| full | 9.2 V | 8.5 V | 9.5 V | 9.1 V |
| half | 9.1 V | 8.4 V | 9.4 V | 9.0 V |
| 20 % | 8.9 V | **8.2 V** | 9.2 V | 8.8 V |
| 10 % | 8.8 V | **8.0 V, too low** | 9.1 V | 8.6 V |

nogn needs 8.1 V at 8.6 A for 3 s. **So 20 % is the floor for normal running,** and what's below it belongs to sitting down and shutting down in the 20 W mode.

**Run time from full, 23 °C [C]**

| | 47 W | 30 W |
|---|---|---|
| new, down to 20 % | **about 10 min** | about 17 min |
| new, everything | about 13 min | about 21 min |
| aged to 80 %, keeping the same reserve | **about 7 min** | about 12 min |

The reserve is 0.22 Ah or about 2 Wh. nogn counts about 1 Wh for a sit and a clean shutdown.

**Cold:** the sheets we have give no curve below 23 °C for this cell. LFP sags a lot when cold. **Until it's measured, under 10 °C the pack doesn't count as ready to take over,** so no walking.

## 2. What changes on hart LV

### On the board

| part | today | new | why |
|---|---|---|---|
| **`U2`**, backup against overcharge, blows `F5` | BQ771800, 4.30 V | **BQ771824DPJR, 3.85 V** [D] | same package, pins, output and 4 s |
| Cell pads, sensors, board outline | for 21700 | for 18650, with skul | |
| `R2`, `Q1`, `Q2`, `F1`, clamps | | **stay** | same currents or less |
| `F5` | open, 30 or 45 A | still open | its heater now sees about 9 to 11.7 V when `U2` fires (one cell at 3.85, the others anywhere). That's inside the 9.0 to 12.9 V we already ask for |
| `U5`, charger | BQ25713 | **stays** | steps up and down, so 11.2 to 12 V in and 10.65 V out works |
| Texts and part names in the loon | 9 to 12.6 V, 12.45 V, P50B | new figures | |
| Heartbeat and gate check | on hold | go on, section 5 | |

### In the firmware

Every limit made for the old cells, from the library on main. **All new values are proposals.** The chip's steps are already counted in.

**Would damage the cells or stop the backup from working:**

| setting | today | new | |
|---|---|---|---|
| `cell_full_mv`, charge voltage | 4,150 mV, 12.45 V | **3,550 mV, 10.648 V** | sheet: 3.6 V |
| `CELL_STOP_MV` | 4,170 | **3,600** | highest cell |
| `cell_ovp_mv` (AFE) | 4,200 | **3,694** (73 steps) | under `U2`'s 3.85 V |
| `CELL_RESTART_MV` | 4,100 | **by counted charge: under 95 %** | a full cell rests at 3.33 V, so voltage can't say "charge again" |
| `charger_ibat_ma` | 2,000 | **1,024** | sheet: 1.5 A recommended, 4 A at most |
| new: 0 to 10 °C | the same as warm | **256 mA** | our choice |
| `OCC` (AFE), charging too hard | 5 A | **3 A** | over the cell's 4 A today |
| `OTD` (AFE), discharge off | 57 °C | **53 °C,** back at 48 | **over the sheet's 55 °C today** |
| `OTC` (AFE), charge off | 52 °C, back at 48 | **50 °C,** back at 47 | sheet: 55 °C |

**Would switch the head off, or never let it start:**

| setting | today | new | |
|---|---|---|---|
| `cell_uvp_mv` (AFE) | 3,000 set, acts at 2,985 | **2,650 set, acts at 2,631** (52 steps), 1 s | an aged LFP cell is at 2.8 V at 70 W |
| `CELL_EMPTY_MV`, 10 s | 2,800 | **2,700** | same |
| `CELL_LOW_MV`, gentle charge below | 3,000 | **2,500** | |
| `LOW_CELL_RECOVERED_MV` | 3,100 | **3,000** at rest | |
| `CELL_HOT_DC`, warning | 52 °C, off at 49 | **50 °C,** off at 47 | 3 K before the cut |
| `RESTART_CELL_DC` | 50 °C | **48 °C** | has to match `OTD`'s way back |
| `BURST_CUTOFF_MV` | 3,000 | **2,700** | today it would report almost no power left |

**Would show or report nonsense:**

| setting | today | new |
|---|---|---|
| `design_capacity_mah` | 5,000 | **1,100** |
| `estimate_soc` | by voltage | **by counting current,** set to 100 % at each full charge. By voltage a full LFP pack would show 29 % |
| `P50B_FRESH_RINT`, `P50B_EOL_RINT` | 15 / 45 mΩ | **25 / 50 mΩ, provisional.** The firmware measures 1 s after a step, so the bench has to give the real ones |
| `CAN_TAKE_OVER` | its test is made for the old cells | charge over 20 %, cells 10 to 48 °C, measured resistance, no fault |
| `HDQ_MAGIC` | 0xAA | **a new number,** so an old head program can't misread the frame |

**Looked at, stay as they are:**
- `CELL_REFUSE_MV` and the AFE's own shutdown, 2,000 mV: that's the sheet's lowest voltage.
- Discharge trips: 10 A for 1 s, 8 A for 10 s, 20 A for 0.1 s, 40 A for 30 µs. They protect the board and the fuse; the cells stand 30 A.
- Charging window 0 to 45 °C, starting again from 5 to 43 °C after 5 minutes. FET, chip and missing-sensor limits.
- The charger's lowest input, 10.5 V, and its `MAX_MIN_SYSTEM_MV`, 9,216. Below about 3.07 V per cell it holds the current to 384 mA by itself, which is fine.
- `charger_iin_ma`, 1,800: 1.1 A is enough at 1 A of charge. **Lower it to 1,300.**

**Has to be adjusted with them:**
- `DEAD_CELL_RANGE_MV`: top from 4,300 to **3,900.**
- `low_charge::LIMIT_MIN`, 60 minutes for a cell under 3.0 V: **20 minutes** under 2.5 V. An hour at 256 mA is a quarter of these cells' charge. 20 is an estimate, the bench decides.
- **`EMPTY_CUT_MS`, 1 s, matters more now.** After an empty cut the AFE lets go by itself at 3.13 V after 3 s. An LFP cell recovers past that every time. So the pack has to be off before those 3 s, or the head starts and stops for ever. Needs its own test.
- **The old three-cell setting comes out of the firmware altogether.** On these cells it would charge to 4.15 V, and only `U2` would stop it, by blowing the fuse for good.
- The rules for walking and the pack test in `PROTECTION_REVIEW.md` (3.10 V plus current times resistance, the resistance by temperature) and the storage advice ("60 % on the display") are void for this pack. New: charge counted, resistance measured, 10 °C or more.

**Balancing, new, there is none today:** only while charging, only for cells over 3.40 V, when they differ by more than 15 mV, until under 8 mV. Lower down LFP's voltage says nothing about charge. With about 50 mA through the AFE, 2 % of difference takes about half an hour.

**Who writes it:** one new firmware, tested as a whole. #206's stays on main until then. None of it goes into one-time memory before the bench test.

## 3. With nogn

| | nogn asks | the pack gives |
|---|---|---|
| Lowest voltage under load | 8.1 V at 8.6 A for 3 s | met from 20 % up at 23 °C, new and aged [C]. **Aged by only 0.1 V** |
| | 5.8 A for a minute | 8.4 V or more down to 10 % [C] |
| Start of the head | `U23` starts at 8.8 to 9.5 V, after two new resistors | a pack rests at 9.6 V or more from about 10 % up [E]. **Not checked in the cold** |
| `U23` lets go | 6.8 to 7.4 V | our cut comes first: 7.9 V at the cells after 1 s, about 7.6 V at the plug |
| Who charges | the neck only | **agreed.** 10.65 V, 1 A, about 12 W at the input, so 1.1 A |
| Charging in the cold | | none under 0 °C, 256 mA up to 10 °C, 1 A up to 45 °C |
| Charge time | | about 75 minutes from empty [C] |
| In the message | counted charge, "enough for a sit" | yes, both |
| Button to the outside | two wires to a pinhole | yes. **With a hung program a long press doesn't reach the shipping state today.** Needs a way in hardware, open |

- **nerv has room for it:** 18 to 20 W at its port, only while sitting or standing.
- **The pack uses about 22 mA while it's on.** Off the neck that empties it in about 2 days. On the neck it means one small recharge every few hours.
- **Switched off it loses about 0.04 mA** (cautious sum from #36), so 20 % of a full charge in about 8 months. **After running empty it has to be charged within about 3 weeks,** if 2 % is left (guess).
- **Helping through a dip in the neck:** that's what the cells are for. nerv may go down to 33 V walking and 32 V sitting only while the head reports `CAN_TAKE_OVER`.

## 4. For skul

- **Cells:** three of 19 × 70 mm. They fit in all three head shapes (skul).
- **The board has no place yet, and it's bigger than the 64 × 23 mm I first told skul.** By part area, both sides, filled to 55 %, which is what a trial placement reached for the old pack:

  | | parts | board |
  |---|---|---|
  | everything | 2,220 mm² | about 2,010 mm², such as 64 × 31 mm |
  | **without the charger, moved to nogn's board** | 1,750 mm² | about 1,600 mm², such as 64 × 25 or 50 × 32 mm |
  | two boards in the corners beside the upper cell, 16 × 68 mm each | 2,220 mm² | 2,180 mm², fits by area, tight in height |

  **I'd go for the charger on nogn's board and two boards in the corners.** The whole current stays on the first one: fuses, switches, shunt, AFE, backup, cut-off (about 1,300 mm², 60 % full). The second has processor, memory, lights and button. Between them only signals. The gate and shunt lines must not cross. **Nothing is placed, and nogn hasn't been asked whether there's room for about 470 mm² of charger parts.**
- **Thickness:** 8.2 mm with the 5.4 mm high fuse and a 1.0 mm board, in corners of 10 mm less liner.
- **Weight:** about 215 g.
- **Gas opening: plan with 14 cm² per end.** By hand 2 to 3 cm² are enough [C]: 1.5 l in 0.3 s, doubled, at 450 to 700 °C and 0.1 bar. But the 0.3 s come from other cells, and nobody has published the flow for these. skul has 17 to 19 cm² per side, which is plenty.
- **Direction:** backwards. Away from the face, the neck cable and hands. **Both cell ends need a way out,** because we don't know which one opens.
- **Walls where gas or a cell can touch:** thin steel, or plastic behind a mineral liner. Not plastic alone. Hold 0.2 bar, closed towards the head board.
- **Heat:** 48 °C on the cell is fine for as long as the head likes. Warning at 50, off at 53. Charging up to 45.

  | head load | current | cell heat, new / aged | run time to 20 %, new / aged | warming until then, no cooling, new / aged |
  |---|---|---|---|---|
  | 47 W | 5.1 to 5.3 A | 2.0 / 4.4 W | 10 / 7 min | 11 / 17 K |
  | 30 W | 3.2 A | 0.8 / 1.6 W | 17 / 12 min | 7 / 10 K |
  | 25 W | 2.7 A | 0.5 / 1.1 W | 20 / 15 min | 5 / 8 K |
  | 18 W | 1.9 A | 0.3 / 0.6 W | 28 / 21 min | 4 / 6 K |

  [C], with 26 mΩ per cell new and 52 aged, 1 J per gram and kelvin (assumed). **skul expects resting cells at 32 to 37 °C in a 25 °C room and 37 to 42 °C in a 30 °C room.** So an aged pack at 47 W reaches the 50 °C warning before it's empty. **Slowing the computer to 25 or 30 W on battery solves that** and doubles the run time.

## 5. Short circuit and heartbeat, for multisim

**Short at the output [C]**

| | old cells | LFP |
|---|---|---|
| Voltage behind it | 12.6 V | 10.0 V resting, 10.65 V while charging |
| Inner resistance, three cells | 24 mΩ | 38 mΩ [D], as the lowest case 24 mΩ [E] |
| Rest of the path | 11 mΩ | 11 mΩ |
| **Current** | about 360 A | **about 205 to 220 A, at most about 305 A** |

- **That's below what multisim already ran** (35 and 26 mΩ, 12.6 V), so `Q1`, `Q2` and `F1` have more margin. I'd still like one run with these figures.
- **`F1` needs longer to open if the AFE is dead:** about 20 ms at 210 A instead of 6 at 400 [C].
- **Cold and aged:** the current may fall under the 40 A trip. Then the 20 A and 10 A trips have to do it. Resistance at −20 °C isn't known; please try 100 to 400 mΩ for the three cells.

**Heartbeat: a FET that's only half on**

The load sets the current here, not the cells. What helps is the lower voltage: about a fifth less heat, so by hand about 1.5 times as long until 150 °C.

| | multisim's limit, old cells | LFP, by hand | what we have |
|---|---|---|---|
| `Q2` half on, 8 A | 23 ms | about 35 ms | gate check, about 10 ms: **enough** |
| the same, 20 A | 4 ms | about 6 ms | 10 ms: **not enough** |
| only `Q1`'s gate low, 8 A | 0.22 s | the same (its diode doesn't care) | firmware, about 0.6 s: **not enough** |

- **`Q2`: the 10 ms are enough up to about 14 A.** The head draws 8.6 A at most. More than that and a half-dead gate at the same moment is two faults. Still, I want the check under 5 ms, by a smaller `C75`; multisim has to say whether false trips stay away.
- **`Q1`'s driver alone stays an open hole.** Proposal: a second gate check like `Q2`'s, which the processor may only quiet while `Q1` is meant to be off. Not drawn.
- **All thresholds in that circuit were set for a pack of 9 to 12.6 V.** To run again from 7.5 to 10.65 V: `Q15` starting from the output, `U9`'s supply, the clamps.

**Data for the runs:** rest 9.6 / 9.9 / 10.0 V at 10 % / half / full, 10.65 V charging. Cells together 24 mΩ lowest, 38 at 1 kHz, 75 after minutes new, 150 aged; cold 400 as a guess. Path 11 mΩ in the pack plus the lead. Inductance as before.

## 6. Is the lab gas test needed for these cells?

**Yes, before live cells go into a head near people. No for everything before that.**

**Why still:**
- **Nobody has published how fast this gas comes out.** Amount and temperature are known, so our opening rests on a guessed time.
- **LFP is milder, not harmless.** In one study 18650 LFP cells didn't burn by themselves but did with a spark [1]. The gas is poisonous and can burn.
- **Whether one cell sets off the next depends on our tunnel.** Reports on other LFP packs go both ways: in one the first cell wasn't enough, in another 6 to 8 of 12 went off (from search results, papers not read). Three cells in a small closed tunnel aren't in any of them.
- The maker's "passed" for nail and overcharge says the cell behaves in the open air, not in our case.

**What's easier than with the old cells:** about a quarter to a third of the gas per cell, by our figures, at 450 instead of 750 °C, and an opening several times larger than the sum asks for. **So I expect it to pass, but that's an expectation.**

**What may go on without the test:** circuit, layout, firmware, and the bench with a lab supply instead of cells. **First tests with real cells:** outdoors or in a fire-safe box, pack open, nobody beside it.

The test itself, one page for chest and head: `battery/GAS_TEST.md` in #36.

## Open

1. Cam or the Coordinator: OK for this cell, and for neck-only charging.
2. Bench, with a few cells once an order is allowed: voltage at 8.6 A and 5.8 A at 0, 10 and 23 °C, new and aged; resting voltage at 10, 20 and 50 %.
3. skul and nogn: a place for the board, and whether the charger can move to nogn's board. **The biggest open point.**
4. Hardware way into the shipping state with a hung program. Whether transport needs a real break in the line.
5. `F5`: still no sheet for a part above 12 A.
6. `Q1`'s gate check, the faster `Q2` check, multisim's runs.
7. **Then** the loon, the trial placement and a new layout. The board on main stays do-not-order.

[1] Lugaresi et al., Fire Safety Journal 162 (2026) 104750, open access.
