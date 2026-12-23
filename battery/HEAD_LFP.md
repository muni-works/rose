# The head's battery with three LFP cells: plan

2026-12-22, by hart. **Cam decided it: three LFP cells in series, no capacitor buffer.** The Coordinator has accepted the cell, charging over the neck only, the charger on nogn's board and two boards in the corners. On paper: nothing drawn, ordered or measured. nogn's side is in `electronics/nogn/HEAD_LFP.md` (#54), the gas figures in `battery/HOT_GAS.md` (#36).

**[D]** maker's data sheet, **[C]** calculated by hand, **[E]** estimate.

## Short version

- **Cell: Lithium Werks APR18650M1B, three in series, one in parallel.**
- **Run time about 10 minutes at 47 W, plus a reserve to sit down and shut down.** Aged about 7. At 25 W 20 and 15.
- **It carries nogn's 70 W peak, new and aged, down to 20 % charge at room temperature.** Cold isn't known.
- **The neck charges, USB-C doesn't.** 10.65 V, 0.7 A, only from 0 to 45 °C.
- **Nearly every voltage limit in the pack's firmware is wrong for these cells.** Two of them are dangerous, two would switch the head off in normal use. One chip on the board changes.
- **The charger moves to nogn's board, ours is split in two.** By skul's sums both fit in the "whale" head; in the other two the front one has to be 60 mm long, which it can be.
- **On the do-not-use list until it's measured: walking with cells under 10 °C.**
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

**Before any order:** that an authorised seller really has it, and how old the stock is (date code). Not asked.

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
| `F5` | open, 30 or 45 A | still open | its heater now sees about 9 to 11.7 V when `U2` fires (one cell at 3.85, the others anywhere). That's inside the 9.0 to 12.9 V we already ask for. New: it has to break the current with 15.3 V behind it, nogn's worst charger fault |
| `U5`, charger, with 53 parts around it | BQ25713 | **goes to nogn's board as a plain step-down charger** (nogn's candidate: BQ24172) | room, and a step-down one can't push more than it gets |
| Charge contact | feeds the charger | **"may charge" line,** section 3 | |
| Button | holds `TS2` low | **pulse on `TS2`, and `RST_SHUT` after 2 s,** section 3 | off with a hung program |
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
| `charger_ibat_ma` | 2,000 | **700, by the level on the "may charge" line** | sheet: 1.5 A recommended, 4 A at most |
| new: 0 to 10 °C | the same as warm | **300 mA** | our choice |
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
| `HDQ_MAGIC` | 0xAA, 40 bytes (section 3) | **a new number,** so an old head program can't misread the frame |

**Looked at, stay as they are:**
- `CELL_REFUSE_MV`, 2,000 mV: that's the sheet's lowest voltage. (The AFE's shutdown now gets its own value, below.)
- Discharge trips: 10 A for 1 s, 8 A for 10 s, 20 A for 0.1 s, 40 A for 30 µs. They protect the board and the fuse; the cells stand 30 A.
- Charging window 0 to 45 °C, starting again from 5 to 43 °C after 5 minutes. FET, chip and missing-sensor limits.
- The program for the BQ25713 (`bq25713.rs`, its input limits and `MAX_MIN_SYSTEM_MV`) goes out with the chip.

**Has to be adjusted with them:**
- `DEAD_CELL_RANGE_MV`: top from 4,300 to **3,900.**
- `low_charge::LIMIT_MIN`, 60 minutes for a cell under 3.0 V: **30 minutes a round, two rounds at most, counted in flash.** nogn's charger gives only about 0.07 A down there and stops by itself after 30 minutes. About 0.05 A reaches the cells, 24 mAh a round. The order of steps is in `PROTECTION_REVIEW.md` (#36), "Charging a very empty pack". The bench decides whether two rounds are enough.
- **New: warn early that it's getting too warm for the rest (asked by skul).** Once a second: temperature expected at 20 % charge = hottest cell + current² × resistance × time left ÷ heat capacity, without any cooling. Aged cells assumed until the resistance is measured. A flag on CAN from an expected 46 °C, off again under 44.
- **`EMPTY_CUT_MS`, 1 s, matters more now.** After an empty cut the AFE lets go by itself at 3.13 V after 3 s. An LFP cell recovers past that every time. So the pack has to be off before those 3 s, or the head starts and stops for ever. Needs its own test.
- **The old three-cell setting comes out of the firmware altogether.** On these cells it would charge to 4.15 V, and only `U2` would stop it, by blowing the fuse for good.
- The rules for walking and the pack test in `PROTECTION_REVIEW.md` (3.10 V plus current times resistance, the resistance by temperature) and the storage advice ("60 % on the display") are void for this pack. New: charge counted, resistance measured, 10 °C or more.

**Balancing, new, there is none today:** only while charging, only for cells over 3.40 V, when they differ by more than 15 mV, until under 8 mV. Lower down LFP's voltage says nothing about charge. With about 50 mA through the AFE, 2 % of difference takes about half an hour.

**What's left of the old cells in the hardware (Coordinator: has to go too):**
- `U2`'s 4.30 V: replaced above.
- The charger's strap for three lithium-ion cells (`R43`, `R44` on `U5`, 12.6 V as its own default): goes with the charger. **nogn's charger gets its voltage from two resistors,** so no program can set 12.45 V.
- The AFE has no cell type of its own, everything comes from the firmware at each start. Before that its switches are off.

**The AFE's own shutdown goes from 2,000 to 2,500 mV, after 30 s.** That's what saves the cells when the program hangs, see section 3.

**Who writes it:** one new firmware, tested as a whole. #206's stays on main until then. None of it goes into one-time memory before the bench test.

## 3. With nogn

| | nogn asks | the pack gives |
|---|---|---|
| Lowest voltage under load | 8.1 V at 8.6 A for 3 s | met from 20 % up at 23 °C, new and aged [C]. **Aged by only 0.1 V** |
| | 5.8 A for a minute | 8.4 V or more down to 10 % [C] |
| Start of the head | `U23` starts at 8.8 to 9.5 V, after two new resistors | a pack rests at 9.6 V or more from about 10 % up [E]. **Not checked in the cold** |
| `U23` lets go | 6.8 to 7.4 V | our cut comes first: 7.9 V at the cells after 1 s, about 7.6 V at the plug |
| Who charges | the neck only | **agreed.** 10.65 V, 0.7 A, about 8 W. USB-C is for data and service |
| Charging in the cold | | none under 0 °C, 0.2 A up to 10 °C, 0.7 A up to 45 °C |
| Charge time | | about 1.7 h from empty (nogn, by hand). Slower than planned, because nogn's limit has to hold 1.5 A at 7.5 V |
| In the message | counted charge, "enough for a sit" | yes, both |
| Button to the outside | two wires to a slot | yes, **three:** button, ground, and 3.3 V for its light |

- **17.4 V left standing at the plus contact (Coordinator accepts it for longer than 5 ms, up to 3 mJ, only with the 48 V off).** For the LFP board, so without today's charger. From the sheets and the drawing at `efea8388`, by hand, not simulated or measured. **Audit: yes on paper, for 3 mJ and without a feeding source.** Any contact voltage above 17.4 V voids it: `U9` pin 6 has 0.6 V left then. **All parts but one take 17.4 V for good. The exception is our clamp `D1`: it takes the 3 mJ, but not 17.4 V from a source that keeps feeding.**

  | part at the contact | sees at 17.4 V | allowed |
  |---|---|---|
  | **`D1` SMBJ15A** | made for 15 V for good; starts to conduct at 16.7 to 19.2 V (Diodes; 18.5 at another maker), lower when cold | **3 mJ is no problem** (about 0.6 J in 1 ms). **Fed for good it can overheat** |
  | `C17` | 17.4 V | 25 V for good, the lowest of the rest |
  | `Q2` off, `Q1` behind its body diode | up to 17.4 V, also with a dead pack at 0 V | 40 V [name] |
  | `Q11` | 17.4 V | 40 V [name] |
  | `U1`: PACK and LD through 10 kΩ, DSG | 17.4 V | 80 V in use, 85 V at most [sheet] |
  | `D14`, `D15`, `D21` | 17.4 V | 250 V [name] |
  | `Q12`; gate of `Q2` | the gate follows through `D20`, so under 1 V between them | 100 V; 20 V |
  | `Q19`, gate to source | up to 17.4 V for a moment while plugging in | 20 V |
  | `R72`, `R82`, then `Q15`'s gate and `U9` pin 6 | 13.4 V; 17.4 V with `R73` open, about 15 V with `R72` shorted | 20 V; 18 V in use |
  | `R75`, once `Q15` is on | about 3.6 mA, 0.06 W | 0.1 W |
  | `J3` | 17.4 V | 500 V test voltage |

  The "may charge" contact and the gas wire don't see this voltage. A short between two contacts isn't covered here.
  - **Plugging in, pack asleep or off:** `Q1` keeps it from the cells. `C17` charges from what's left at the contact, so the voltage only goes down. It can wake the pack (LD, from 0.8 to 2.25 V) and turn on `Q15`, which holds both FETs off. Safe, but the pack may be awake until it switches itself off again.
  - **Switching on, or closing the FETs for charging:** the leftover charge (`C17`, 10 µF, plus nogn's 1.1 µF: 2.0 mJ with 20 % tolerance, allowed are 3) would go into the cells in some 10 µs, by hand up to about 60 A. The parts take that; the AFE's short trip could react to the ringing. **New rule for the firmware: don't close the FETs while the contact stands above 11.5 V.** The reading may be off by 0.4 V at most (audit), so that nogn's 11.05 V never blocks and its 12.3 V rail always does. Normal is 10.72 V at most, nogn's own stop is at 11.05. Still above after 10 s: stay off and report. **nogn's board gets there by itself (by hand, not measured):** about 80 kΩ stay on the contact, so well under 1 s from 17.4 to 11.5 V, about 3 s if its `Q15` is shorted and 75 µF come on top. Only with nothing feeding it. More than 11.5 V for good means something is broken.
  - **Charging itself starts with the FETs already closed.** Then the cells hold the contact, and 17.4 V can't stand there.
  - **Today's drawn board isn't covered:** its charger pins (`Q13`, `Q14`) take the voltage, but `R61` would get 0.09 W for good, too much for its size. It goes with the charger.
  - **Void if** `D1`, `C17` or the FET types change, or anything new is joined to `VBAT_OUT`. `C17` stays at 10 µF: from about 15 µF the 3 mJ are used up.
- **Charger fault (agreed with nogn):** at worst 15.3 V at our output, with two faults on nogn's side.
  - `Q1` blocks it, 40 V type. The AFE opens it at 3.69 V per cell without our program. If `Q1` is shorted, `U2` blows `F5` at 3.85 V. **None of the three needs nogn's board or a program.**
  - Program hung: both switches open, by the heartbeat within 0.6 s (drawn, not simulated), by the AFE after 5 s.
- **"May charge" line:** 0 V off, **about 0.7 V for 0.2 A,** about 2.5 V for 0.7 A (nogn's levels, charger drawn at `1b655c37`; until 2026-12-22 0.3 and 1 A). At nogn's contact it needs 0.65 to 0.75 V, 2.5 V, and under 0.12 V for off. **Planned on our side, so that nogn's pull-down (44.8 kΩ now, 31.5 before) hardly matters:** 4.7 kΩ to ground, 15.8 kΩ to the switched 3.3 V for 0.70 V, 1.5 kΩ more beside it for 2.50 V. By hand 0.67 to 0.73 V with 1 % resistors and 3 % on the supply. Below about 7.35 V the charger gives a tenth. It comes from our 3.3 V through a switch that only the living heartbeat holds closed. Dead pack, hung program, cut wire: off. The program takes it down under 0 and over 45 °C, by our sensors at the cells.
- **Charger's current setting failed (nogn's earlier figures: 0.9 A instead of 0.3, or 1.3 instead of 1).** The program sees it: it knows what it asked for and measures through the 2 mΩ shunt. **More than 0.5 A when it asked for 0.2, or more than 1.2 A at 0.7, for 5 s: line off, stays off until a person looks.** Worst case in those 5 s: about 1.9 A into a pack at 5.9 V (nogn's 40 mΩ resistor shorted, audit). That's under 3 mAh and accepted; the sheet allows 4 A. **Only if current still flows 1 s later the charge switch opens, and then the whole pack goes off** (its gate check, see #36). The AFE alone doesn't see it, its lowest charge-current limit is about 2 A here. nogn's input switch alone would let up to 1.85 A through at 7.5 V (their audit); nogn sets it lower, so that no more than 1.5 A reaches the pack, the cell sheet's recommended charge current. It does stop charging under 0 °C and at 3.69 V per cell by itself.
- **"Fully off", also with a hung program (nogn's proposal, accepted):** the button held for 2 s drives `RST_SHUT`. After 1 s more the AFE opens the switches and cuts our 3.3 V (TI SLUSE13B, 12.6).
  - The button may only give `TS2` a short pulse, and bouncing on release mustn't wake it. `LD` has to be under about 0.8 V, so the body goes off first.
  - **Its light needs no program:** an LED from 3.3 V to the button's line. Lit while somebody holds the button, dark when the 3.3 V are gone. Text: "Hold until the light goes out."
- **nogn's board waits for this button after a possibly shorted `Q1` on its side** (`e4b95def`, 2026-12-22): it holds its 48 V switch open, kept in flash, until the pack was off for 1 s and is on again. No charging until then. **Agreed with nogn, 2026-12-22, on paper. nogn's side is written in its model (`444d88d1`), ours not yet. Audit's first reading (`ec031eab`): the idea is right, a yes comes only with nogn's commit. Its points are in here:**
  - **After each start of our program, a watchdog restart too, the output stays off for at least 4 s** (audit; 2.5 was too tight). nogn calls the pack gone under 6.0 V at its contact and wants 1 s of that; with its `Q15` shorted it takes up to 1.35 s to get there (nogn, by hand), so 2.35 s at worst.
  - **Gap 1: with a cell under about 2.63 V at rest our output stays off,** so nogn's hold never clears and the pack can never be charged. Over 2.7 V the button works, in between for about 10 s.
  - **Gap 2: off and on isn't always a person.** A watchdog restart (three at most without 10 clean minutes) or a wake-up by voltage at the contact looks the same.
  - **So only a message counts as the button, for all of nogn's rules that wait for a person.** Frame `0xAA`, 40 bytes since the battery service was added (32 before): 29 the number of the last press, 30 bit 0 "started by button", bit 1 "too low for output" (low cells only, not a stop), bit 2 "may charge line is on" (measured at the pin), 31 to 38 the battery service (`battery/BMS.md` section 6 on rose#36), 39 the checksum. The rest as in `0xA9`. The number is in flash before the output comes on. **In doubt the button bit is 0.** A frame goes out every 100 ms.
  - **The number goes up by one with:** a press that wakes the pack, also a too low one; a press that ends a stop; a press while the pack is awake and too low. **Not** with a tap that only shows the charge, a watchdog restart or a wake-up by voltage. It wraps round after 255, so only "different" counts.
  - **The button bit goes back to 0 after 60 s, and at once with any restart that isn't a press.** Then a frame from the middle of a run can't look like a new press.
  - **nogn stores the pack's number together with the hold** (audit), and only a different one ends it. If none had arrived by then, the first one heard is only the starting point.
  - **Stuck on purpose:** with a broken data line or our program dead no press helps. Needs its own text on the head, "no message from the pack", and a way for service to clear it. For a too low pack: "Put the head on the robot first, then press."
  - nogn wants two frames that agree and a new number. From a healthy pack also 1 s gone within the last 10 s.
  - **The line has to be driven high,** from 10 ms before the first byte to the end of the frame, and let go within 4 ms. With only 48 V there, nogn's pull-up hangs on a dead supply. Through `R35` and nogn's 1 kΩ about 3.1 V arrive, by hand. `OWN_FRAME_MS` and the head's answer window move with it.
  - **Every charge (nogn, `444d88d1`):** close the switches, set "asks for charge", and **only 5 s later the "may charge" line.** nogn tests its cut-off in that time and can't with the line on. Once on, it stays on as long as current flows; bit 2 of byte 30 follows it. No current for 10 s: line off for 5 s, then again; with a too low pack until 60 s after the press, then everything off.
  - **Can nogn wake a sleeping pack with a pulse of about 30 ms on the contact? Probably, not proven.** `U1` wakes when `LD` rises from below 0.8 V to over 2.25 V. TI gives no shortest time (SLUSE13B, SLUUBY2B 7.5). `C17` helps: from about 11 V it takes about 0.25 s down to 2.25 V, with nogn's 22 kΩ on the contact (by hand). The contact has to be under 0.8 V before. The pulse reaches about 11.25 V for a few ms, behind 1 kΩ (nogn, by hand): fine with our switches open, all parts there stand 20 V or more, and our own limit for closing them is 11.5 V. `U1` then needs 200 to 300 ms, our program longer: nogn sends one pulse only, after 10 s without a frame, and then waits for our first frame. The next one takes a press or a restart of its chip. It isn't a press, so the button bit stays 0. **The pulse may last up to 3 s at about 11 V** (nogn, 2026-12-22, with an open contact): fine for us on two conditions. nogn ends it right after our first complete, valid frame, and our start-up test, which needs the output at 0 V, waits until the contact has been under 0.5 V for 1 s. `Q2`'s body diode lets the 11 V through to `Q1`, which blocks. If `Q1` is shorted, about 1 mA goes into the cells through nogn's 1 kΩ: harmless. Bench: 10, 30 and 100 ms, cold and warm.
  - **Leakage may hold the contact up while the pack sleeps, open:** nogn's `Q15` stands at 12.3 V on the neck and leaks into it when hot, our `Q2` leaks from the cells. Over 0.8 V the pack may not fall asleep or wake by itself. Asleep, `U1` pulls the contact down with about 90 kΩ (80 inside, typical, TI gives no limits, plus `R21` 10 kΩ). So 10 µA are too much for certain. **nogn has drawn 22 kΩ to ground (`R1147`, `232876e2`),** about 0.5 mA while the pack is on: about 17 kΩ in all on nogn's side, 14 with our 90, so 10 µA make about 0.15 V. Bench: both leakages at the warmest temperature.
  - nogn starts only if its contact is within 1.0 V of the sum of the cells, above or below, and stands still within 150 mV for 1 s (`5e9fc06d`). So nothing on our side may load or lift the contact between closing the switches and switching the line on. That doesn't prove both our switches are closed: a diode alone drops about 0.5 V at so little current. A too low pack with a sum of 6.0 to 7.0 V can start too (nogn, tested in its model).
  - **Too low:** send for at least 5 s with both switches open, only then close them for the slow charge. Awake for 60 s after the press. A charging round counts once current flows.
  - Still to find out: whether the program can tell a very short tap from a wake-up by voltage. If not: "hold for one second to switch on" (fine with nogn). With nogn's `Q15` shorted the button may have to be held for about 6 s, until `LD` is under 0.8 V.
- **What if nobody presses it:**

  | what hangs | what happens | cells |
  |---|---|---|
  | the head's computer | nogn's `U36` resets it or switches it off. Otherwise it runs on until our empty cut, 10 to 60 minutes | survive |
  | **our program** | its watchdog restarts it. If that fails too: switches open within 0.6 s, the head goes dark. The board goes on drawing about 22 mA | from full about 2 days, from 20 % about 10 hours, until the AFE switches itself off at 2.5 V. **They survive if they're charged within about 10 days after that** (1 % left, 0.04 mA; the 1 % is a guess) |
  | the AFE's own trip and shutdown broken as well | nothing stops the 22 mA | **lost,** and never charged again (under 2.0 V counts as dead) |

- **nerv has room for it:** 18 to 20 W at its port, only while sitting or standing.
- **The pack uses about 22 mA while it's on.** Off the neck that empties it in about 2 days. On the neck it means one small recharge every few hours.
- **Switched off it loses about 0.04 mA** (cautious sum from #36), so 20 % of a full charge in about 8 months. **After running empty it has to be charged within about 3 weeks,** if 2 % is left (guess).
- **Helping through a dip in the neck:** that's what the cells are for. nerv may go down to 33 V walking and 32 V sitting only while the head reports `CAN_TAKE_OVER`.

## 4. For skul

- **Cells:** three of 19 × 70 mm. They fit in all three head shapes (skul).
- **The board is bigger than the 64 × 23 mm I first told skul.** By part area, both sides, filled to 55 %, which is what a trial placement reached for the old pack:

  | | parts | board |
  |---|---|---|
  | everything | 2,220 mm² | about 2,010 mm², such as 64 × 31 mm |
  | **without the charger, moved to nogn's board** | 1,750 mm² | about 1,600 mm², such as 64 × 25 or 50 × 32 mm |
  | two boards in the corners beside the upper cell, 16 × 68 mm each | 2,220 mm² | 2,180 mm², fits by area, tight in height |

  **Decided: the charger goes to nogn's board, and two boards sit in the corners** (Coordinator, if skul confirms the space). The whole current stays on the first one: fuses, switches, shunt, AFE, backup, cut-off (about 1,300 mm², 60 % full). The second has processor, memory, lights and button. Between them only a flat cable with 12 to 14 signals, about 0.3 mm thick. The gate and shunt lines must not cross. If it burns, the pack switches off. The second board may be 50 to 60 mm long and has parts on one side only. **By part area, nothing is placed.**
- **A closed wall between the tunnel and both boards,** steel towards the gas, insulating mineral towards the board. The gas test has to show it.
- **The same wall towards nogn's board (2026-12-22, by hand, nothing measured or placed).** `Q1`, `Q2` and `Q44` there can burn through: nogn plans with 130 W for 1 s, 130 J. `Q1` and `Q2` sit on its back at x 23.5, y 30 to 35 (nogn's board), `Q44` has no place yet.
  - **Proposed wall, 2.5 mm: 0.5 mm stainless steel towards the cells, 2 mm mineral board towards nogn's parts.** Closed, no cable hole or seam in front of the three parts.
  - **3 mm of air between steel and any cell,** held by the cells' holder, also after a fall. The steel touches neither cell nor wrap nor wire.
  - **9 mm from nogn's parts to the wall.** So 14.5 mm from part to cell. If that doesn't fit, tell us, don't shorten it.
  - **The steel at 9 mm gets to about 135 °C if the heat spreads evenly, about 270 °C straight in front of the part;** at 5 mm about 430 °C and more (nogn, corrected 2026-12-22, by hand, without the mineral board). A jet of sparks isn't in any figure. **So nogn burns one on the bench first (row 127): 130 W for 1 s and 10 s, this wall at 9 mm, a dummy cell behind it. No cells go in before that.**
  - **What the cells take:** all 130 J in one cell of about 39 g warm it by about 3 °C on average. Only touching or a hot spot is dangerous. **After 10 s it's 1,300 J and about 33 °C, on top of up to 50: too much. So the power has to be gone within about 1 s,** and without a cut no wall is enough.
  - Without a wall: nogn's 20 mm (35 at 10 s) to every cell, wrap, wire and plastic.
- **Thickness:** 8.2 mm for the first board, with its 5.4 mm high fuse and 1.0 mm of board. The second about 4 to 5 mm. About 8 mm free behind one end for the thick wires.
- **Weight:** about 215 g.
- **The head's look is still open** (skul, 2026-12-22). Side opening for the gas with a light cover, air inlet elsewhere, probably front and low: agreed as a direction, no places or sizes yet.
- **Air inlet: not on the same side face as a gas opening, nor straight above or below one** (2026-12-22). No distance on the head is safe by itself: thinning 1.5 l of gas to 1.1 % takes about 136 l of air. Both ends of every cell count as vent ends. skul's CO2 test decides.
  - **The air's outlet counts the same (skul asked, 2026-12-22).** As drawn it sits about 75 mm straight below the gas slot. The fan goes off at "gas" and can stop by itself, and then the outlet is just a hole: a cold leak sinks into it, hot gas gets in with the head on its back. Behind it are fan, motor and nogn's board. **So: not straight below or above the gas slot, sideways as far as the shell allows.**
    - **Plan: the outlet moves forward along the sides, out from under the gas slot (skul and hart, 2026-12-22). No moving part.** Only for a head with a cell. It costs about 5 °C of room temperature (skul, by hand), because there's only about half the area. **So such a head is for rooms about 5 °C cooler,** unless the heat test shows more. The cell's own limits don't change. **It's one more price of the battery, on the Coordinator's list for Cam.**
      - No part of the outlet lies under any part of the slot, the rear sides included, also with the head on its back or side.
      - **On its back the outlet is above the slot, 20 mm further towards the face (skul). Not enough as it is:** hot gas rises straight past it. **So the last part of the slot on each side points the gas backwards, away from the outlet, and a closed wall inside separates the two ways.** More distance if there's room. The hot test on its back, fan stopped, decides. If it fails, the slot ends earlier or the outlet moves further.
      - **New shell with ears (skul's questions, 2026-12-22; hart's answers, only for a head with a cell, nothing drawn or tested):**
        - **Ears:** ovals of small holes on both sides, x −23 to −5, z 100. The slot runs to x −10, so they overlap. **Allowed as a place, no minimum distance, if they're closed behind by a solid wall that also holds in the hot test.** Microphones sit in front of it, only their sealed wires go through. A sealed microphone alone isn't the wall: its seal is soft. No inlet, no outlet.
        - Cutting the slot back to x −23 would leave about 5.4 cm² instead of 7.4 at 8 mm, under the 6.4 planned. So either it gets about 10 mm high, or it stays and its ends point backwards, past the ears.
        - **Outlet as a narrow upright slot in the seam near x 17: not ruled out.** It's 27 mm further forward than the slot's end. The rules above stay: under no part of the slot in any position, a closed wall inside between the two ways, slot ends pointing backwards. On its back the outlet is still above the slot, so the hot test on its back, fan stopped, decides.
        - **skul, by hand: the last 30 mm on each side turned back by 45° and 10 mm wide instead of 8 leave 6.8 cm² with the middle half covered,** 6.4 are needed. At 8 mm it's 6.0, too little. The turn itself costs pressure too, that isn't in it: the air test has to show it stays under 0.2 bar.
      - The warm air must not get back into the inlet: skul checks it.
      - **Dropped: a flap that power holds open and springs close.** One piece doesn't fit, 3.6 cm² of about 5. Two slats come to about 5 cm² before springs, bearings and position sensors, and with 2 mm of space round them it falls short (skul, by boxes). A part that has to move in an emergency is worse than a hole in the right place anyway.
    - **The test decides:** test gas at the cell, fan stopped, upright, on its back and on each side: under 1.1 % everywhere inside the head. And once with hot gas.
- **Condition before any cells go into a head (Coordinator, 2026-12-22): a path in hardware that cuts the head's power within 1 s** when a part on nogn's board burns through. nerv's program alone isn't enough. nogn and nerv put it into the first version of both boards.
  - **The same for a burn with the supply pulled low (Coordinator and audit, 2026-12-22):** a part on nogn's board burns, fed from nerv's port 5 through a bad neck contact, and pulls nogn's supply under 22 V. Then nogn's heat guard has no supply, and under about 3.5 A no hardware on nerv switches the port off, only its program. **No cells in a head until hardware ends this case within 1 s too.** nogn has to show it: either the guard still works at lower voltage, or losing its supply cuts by itself.
  - **No cell in a head on a robot with today's nerv. Decided (Coordinator, 2026-12-22, from kore's recommendation).** Only with the nerv board that carries the direct gas wire to the panel. Until then the blowers go to full speed if nerv falls silent before it has passed "gas" on. Also in `BEFORE_FIRST_SESSION.md` (kore).
- **Nod motor and fan under the cells (skul's layout, 2026-12-22, hart's ruling on paper, fixed requirements: audit agrees on paper, with its additions below):**
  - **Neither without a gas-tight floor between them and the cells.** Near the cells the gas can always burn, so 45 mm of open air wouldn't make a motor safe either. The 45 mm were for the arc at the neck coil and stay there.
  - **A brushless motor doesn't spark in normal use, but it can when a winding, plug or its electronics fail.** A sealed winding alone isn't enough.
  - **With the floor and the two cut-offs below, 23 mm from the winding to the cell are enough.** Without any of the three the motor has to move.
  - **Against heat, in hardware and not only in a program:** a fuse or current limit of its own in the motor's supply, so that a fault brings at most 130 J more than normal use (26 W for 5 s, for example; all of it in one cell would be about 3 °C). And a temperature switch at the winding for the slow fault that stays under the limit, off at about 100 °C. The head then has to come to rest on its stop without power.
    - **After a trip the current limit stays off until a person has looked.** No retries by itself: 130 J each would add up.
    - **The temperature switch fails to "off", or it's tested at each start.** If it's a sensor, open and shorted both mean off.
    - **The motor's electronics follow the same rules** if they sit under the cells.
    - 100 °C is a guess. Test: winding held at 100 °C for an hour, the cell stays under 50 °C.
  - Floor: 0.5 mm stainless steel towards the cells, 2 mm mineral board towards the fan, 3 mm of air from steel to cell. 5.5 mm in all.
  - **Tight all round,** joined to the tunnel's walls and to the wall behind nogn's parts. No hole, cable or screw through it. Seams folded or welded; a soft seal only where the hot gas doesn't reach it. It holds 0.2 bar, about 80 N on 60 × 70 mm *(too little for the way out as drawn now, see the requirement in 6h)*, so it needs beads or supports, and it may not touch cell or fan then.
  - **What the steel is connected to (audit and skul agree on paper, nogn to check):** to nothing directly, only over about 100 kΩ to the head's minus, two resistors in series (2 × 47 kΩ), each good for 61 V alone. All steel of floor, wall and tunnel is one piece electrically. So one bare wire on it, 48 V or a cell's, makes no short, and a second one is what must not happen: no 48 V part within 3 mm of the steel without the mineral board or fixed insulation in between. Each service measures that the steel has no contact to 48 V or to a cell.
    - **No second connection by accident:** no screw, standoff, motor or fan housing, cable shield or connector shell ties the steel to minus or to the robot's frame (skul and nogn to confirm).
    - **The cells count too:** two worn sleeves on the same steel short a cell, and the resistor doesn't help. So fixed insulation between cells and steel, or 3 mm that are still there after the shake and drop test. Whether this cell's can is plus or minus isn't in its sheet: measure one. The rule is the same either way.
    - **Service measures steel against the head's minus, about 100 kΩ,** against 48 V and against every cell tap. Near 0 or open: failed.
    - Nice to have: a board that reads the steel's voltage all the time.
  - **Proof, cold:** skul's test gas in the tunnel, fan at full speed and no alarm helping, head straight and turned and nodded to its limits: under 1.1 % at motor, fan, boards, **neck coil and neck plug.** Again after the shake and drop test.
  - **Proof, hot (audit):** this floor against real hot gas or a flame, 450 to 700 °C, for as long as a cell burns, with the temperature measured on the back of the mineral board. Nothing plastic touches the back, fan and motor cable don't catch fire. The gas test with a real cell is done with this floor too. **All of them come before any cells go into a head.**
  - **The 45 mm at the neck coil only stand for the arc's heat,** nobody has checked the number. Against the gas only the tight tunnel helps, and the alarm doesn't count there: a slow, cold leak isn't noticed and the coil stays live.
  - **Not covered: a fall that breaks the tunnel and tears the coil at the same time.** The drop test has to show that the tunnel stays tight. If it can't, the Coordinator decides about what's left.
- **A RobStride as nod motor, 46 × 44 mm, case about 28 mm under the cell (skul's question, 2026-12-22, hart's answer on paper):** **28 mm are the plan. audit agrees on paper (2026-12-22, by reading), with the four conditions and five points more.** It lifts nothing: no cell goes in before the tests. If the motor or its place changes, this yes is gone. The four together: tight steel floor, current limit outside the motor, temperature switch on the case, heat test before any cell.
  - **audit's five points:**
    1. **A number for the current limit,** or nothing can be tested. Just above the most the motor needs for nodding, latching, off until a person has looked. **The numbers aren't fixed yet: a corrected figure for a stuck motor is coming from gryp.** gryp's figures for the RS05 at 48 V (2026-12-22, by hand from its manual, not measured, without the motor's own electronics and idle losses):

       | | power | for |
       |---|---|---|
       | holding the head at an angle | 0.7 W | always |
       | fast nod | 3 W | 0.25 s |
       | nod with a 3 g jolt | 39 W, 0.8 A (gryp, corrected for a 1.5 kg head; was 27 W) | 0.3 s |
       | stuck at gryp's 2 Nm, which is only a program | 33 W | until something switches off |
       | stuck and gryp's limit fails, 5.5 Nm | about 250 W, 5 A | the same |

       **Proposal, two steps on a supply line only for this motor, both in hardware and latching: over 45 W within 0.3 ms (was about 1.25 A, see below), and over about 0.15 A (7 W) as an average that follows with a time constant of about 10 s.** All upper bounds from the torque curve (gryp), nothing measured, for audit to read.
         - **An average, not a timer that starts over (gryp's question, 2026-12-22):** a fault that comes in pulses would reset such a timer for ever.
         - **By hand,** stuck at gryp's 2 Nm, and just under the upper step (gryp's new figures from the winding's published 2.72 Ω; the table above stays as the upper bound):

           | power | trips after | heat until then |
           |---|---|---|
           | 60 W | 1.2 s | 74 J |
           | 33 W, upper bound | 2.4 s | 79 J |
           | **18 W, motor cold** | **4.9 s** | **89 J** |
           | 10 W | 12 s | 120 J |

           **The less power, the more heat in all:** just over 7 W it passes 130 J, and just under 7 W it never trips (audit). But then it comes slowly, so what counts is the lasting test below, not the 130 J.
         - One nod with a 3 g jolt lifts the average by about 1.2 W, so it doesn't trip. **3 g at every step would average about 23 W and trip after about 4 s.** That's right for the cell, but then the head motor goes off while walking. Nobody expects that much, and nobody has measured it: walking has to show it.
         - Somebody pressing on the head: gryp's program gives way first, at most 5.3 W. If that fails, this trips.
         - **At switch-on it has to see nerv's slow ramp,** at least 12 ms for 300 µF (gryp), nerv plans 70 ms. Never a switch closing onto a live line.
         - **This line hangs on nerv's port 6, the motor side (skul, `electronics/BUS_VOLTAGE.md`):** up to 57.6 V in strong braking, 64 to 94 V in a fault, and 94 only as long as nerv's clamps live. So the limit's parts are chosen for that side, with room above 94 V. The joules above are for 50.4 V: at a lasting 70 V they grow to about 110, still under the 130; at 94 V to about 150, over it. **So the threshold has to follow power, not current (audit agrees on the aim).** The cheap way (audit): one resistor from the bus into the threshold, so that it falls as the voltage rises.
           - Example by hand, a straight line of 0.233 A minus 1.94 mA per volt: 5.9 W at 36 V, 6.8 at 50, 7.0 at 60, 4.8 at 94. **Never over 7 W, and always over the 2.3 W for holding,** but the electronics' share isn't measured yet.
           - **Agreed line (nogn's proposal, `NOD_SUPPLY.md`, hart checked the sum, 2026-12-22): 0.26 A minus 2.6 mA per volt.** 6.0 W at 36 V, 6.5 at 50, 6.35 at 57.6, 1.5 at 94. With tolerance never over 7.0 and never under 5.7 at 36 V. In an overvoltage fault it lets less through than holding takes, so it switches off. That's the safe side.
           - **Owner: nogn draws it, hart owns the requirement here and checks the drawing against it (audit, 2026-12-22).** nogn shows 36, 50 and 94 V with tolerances, and that every part of it stands 94 V.
         - **The motor itself is only made for 15 to 60 V (gryp, RS05 manual), and strong braking already reaches 57.6 V as drawn.** Above 60 V nothing is promised: its driver may fail. **For the cell that's covered only if the limit keeps working then, on its own, with a dead driver behind it, up to 94 V and with room above, as long as nerv's clamps live.** 94 V isn't a guaranteed ceiling: if the clamps fail open, nobody knows how high it goes. **Above what the limit's parts are rated for: not covered.** The limit itself can then fail and let the motor side's full current into the motor. That takes a dead brake board and nerv's clamps failed open together. Cutting the motor off just under 60 V would save the motor too, but leaves only about 2 V of room; for nogn to weigh up.
         - **7 W for good is still a lot for a motor this size without air,** so the test with the switch bridged decides about the lower step. It has to stay over holding, 0.7 to 2.3 W, plus the electronics, to be measured. nogn's 2 A switch covers both head motors together, so it doesn't replace this. Tolerances aren't in it. **That test runs at the highest threshold the tolerances allow, not at 7 W, in the warmest air allowed, until nothing rises any more (audit).** Plate at 65 °C at most, winding within the motor's limit. When tolerances are added: trip at the lowest threshold, damage at the highest.
       - **With gryp's friction ring the limit has to be worked out again (audit). First sum by hand (hart, 2026-12-22), final once the ring's torque is measured.** Heat in the winding about 8.25 W per Nm squared (from the 33 W at 2 Nm, upper bound), plus friction times 110°/s, upright, weight 0.3 Nm, without the motor's electronics:

         | ring | nodding up | nodding down | nodding without a pause, average |
         |---:|---:|---:|---:|
         | 0.6 Nm | 7.8 W | 1.9 W | **4.9 W** |
         | 0.8 Nm | 11.5 W | 3.6 W | **7.5 W: over the 7, it would switch off in normal use** |

         - **Two things were missing (audit, 2026-12-22), and with them it doesn't fit even at 0.6:** the motor's gears take about 0.13 Nm on top, so 0.6 becomes about 6.5 W and 0.8 about 9.7. And the threshold in the example above is only 5.9 W at 36 V, before tolerance.
         - **So nodding needs pauses from the start, with any ring (audit, hart). The 7 W stay, they protect the cell.** Nodding at most half of the time, by hand: about 3.3 W at 0.6 and 4.8 at 0.8, plus the electronics, not measured. At 0.8 and a low battery that leaves about 1 W for electronics and tolerance, so it's tight. skul: half of the time is enough. Only movement counts, as long as the ring does the holding and the motor doesn't; gryp agrees; following a face up and down for long isn't possible that way. Never more than about 5 s of nodding in one go, because the limit averages over about 10. **A program does the pauses. If it fails, the limit in hardware trips, so the cell stays protected.**
         - Leaning far over with a ring at 0.8, lifting takes about 17 W, so it trips after about 5 s.
         - **The upper step gets a second job: stop the head when the clutch is stuck and the program runs away (nerv, gryp, 2026-12-22). hart's requirement now, in place of 1.25 A: 45 W at most, tolerance included, opens within 0.3 ms, latches.** For the cell lower and faster is only better.
           - **Power, not current:** gryp asks for 0.9 A, nerv for 1.2 to 1.3. A fixed 0.9 A is 43 W at 48 V but only 32 W at 36 V, and there a 3 g jolt (39 W) or the clutch check (about 40 W with a hot motor, gryp) would trip it. As current: about 1.2 A at 36 V, 0.94 at 48, 0.78 at 57.6.
           - **39 W through, 45 W off (nogn's proposal, fine with hart).** That leaves 4.4 % for all parts together. gryp's clutch check goes up to 2.2 Nm only, about 34 W with a hot motor; a clutch that hasn't slipped by then counts as failed (gryp, 2026-12-22). If a hard jolt trips it now and then, the nod locks and a person enables it again. That's accepted.
           - It opens both switches, sets the lock and turns on the discharge, and it's tested at every start (nerv).
           - **Never blind at switch-on:** the capacitors are filled with a steady 0.1 A in 0.2 to 0.35 s, and the switches close only after that (nogn). Through a resistor it doesn't work once the motor's electronics wake up.
           - **It protects against the blow, not against pressing (hart, by hand).** 45 W are up to 3.2 Nm in a cold motor standing still, with the head's weight about 62 N at 56 mm, until the slow step trips after about 1.7 s. To stay under 40 N there it would have to be about 17 W, less than nodding needs. **So the rear gap still has to have room for a whole hand at the hard stop. No limit replaces that.**
         - Holding gets easier, the ring does it. Its heat is new, up to 1.5 W at the axis, and goes into the heat test.
    2. **The heat test twice:** as written below, and once with the temperature switch bridged, because that's a single fault. The cell stays under 50 °C both times. If not, the limit comes down or a second switch goes in.
    3. **The switch's temperature comes from that test.** Thermocouples on the winding and at the switch: it has to open before the winding or the driver goes over the maker's limit. Measured where it lags most, driver and winding may be on different sides of the case.
    4. **The hot-gas test is done with this motor fitted** and its cable where it will really run. Its housing has openings and grease.
    5. **Moved by hand it's a generator.** With its supply off or its limit tripped, somebody nods the head fast by hand and the voltage on its supply line is measured. It must not go over what nogn's board is rated for on that line, and nothing may get back past the limit. By hand up to about 140 rpm at the output, in a fall at most about 490 (skul, a guess). So also once at 490, turned by a drill.
  - **28 mm are enough, with everything above:** tight floor, current limit, temperature switch. The winding and the driver are inside the case, so further away than the 23 mm above. The 45 mm belong to the arc at the neck coil, not to this motor.
  - **Its strength doesn't matter to the cell, its supply does.** So the limit sits outside, in a supply line of its own. It has to: the driver inside is one of the parts that can fail. A failed driver then gets no more than the limit lets through.
  - **The limit has to fit normal use:** at most 130 J on top of it. So skul gives the most the motor needs for nodding, and for how long.
  - **The temperature switch goes outside on the case,** beside the driver, with its contacts in the hardware cut-off. The case lags behind the winding, so it switches lower than 100 °C. **About 80 °C was a guess to start with, the test gives the real figure.** The motor's own temperature reading is a program, so it's only an extra.
  - **Test before any cell goes in:** the motor blocked and held right at its limit until the temperature stands still, fan off, warmest allowed room. The cell stays under 50 °C.
  - **Not a battery question, but open: fingers.** A power limit isn't a force limit. A geared motor can push hard while standing still on little power. **skul owns it,** with gryp for the gap and nerv for a torque limit in the drive. A limit only in a program doesn't count as the protection (Coordinator).
    - **What force is acceptable? Decided (Coordinator, with audit, 2026-12-22).** No standard was read, the usual robot table costs money.
      - **Published, adults:** 109 people had a finger held in a car window until it hurt too much: 43 ± 20 N at the index finger's middle joint, **37 ± 18 N near the tip.** The authors want less than the 100 N the law allows for car windows, because of children [36]. Another study with 112 people gives 150 to 160 N on the forefinger for blunt pinching, as the pain limit [37, table by summary, to check]. **They differ four times over, so I take the lower one. For children nobody measured anything I could find.**
      - **At most 40 N on an adult's finger, 20 N where a child can reach.** The highest the joint can ever reach, new, worn, cold or warm, not the nominal value. **An upper bound, never a target.**
        - **The 40 N come from what adults said was enough to stop. That's pain, not injury.**
        - **The child's figures are our guesses, half of the adult's. We found no measurement.**
      - **Pressure counts too:** 40 N on an edge hurts far more than on a flat pad. Proposal: 60 N/cm² for adults, the lowest value in [37] for a hand, 30 for children, a guess again. No edges under 3 mm radius.
      - **So 1.8 Nm at 30 mm, 60 N, is too much. But a weaker clutch isn't the answer:** 20 N there would be 0.6 Nm, hardly more than holding and nodding take, and the head would swing when the robot stumbles (skul: 1.0 Nm gives about 49° at 4 g for 50 ms).
      - **Requirement, not an option: the squeeze spot goes. The clutch stays at 1.8 Nm only then (Coordinator).** Either at least 25 mm stay free everywhere, in every position of the head, or a cover or skirt that never pushes back on a finger with more than 20 N. That counts under the chin too.
      - **Not met with today's neck (skul, by boxes, 2026-12-22):** between head and turn motor's edge 4 mm nodded fully down, 8 at the back, 19 level, 41 mm from the axis: about 60 N at 2.5 Nm, about 130 with a stuck clutch. skul's proposal: turn motor about 24 mm deeper, then about 28 mm before tolerances. The wedge at the stem above still needs a soft cover, room not checked. **Decided (Coordinator, 2026-12-22): yes, 24 mm deeper;** the desk base grows from 30 to about 54 mm. **Conditions:** rose shows at least 15.5 mm above the body pack, 20.5 wanted, with the shield in between, and the motor's heat. skul shows a cover at the bars and the wedge that really fits.

        | spot, today's neck (skul, calculated) | gap | less 2.8 mm of tolerance (gryp, estimate) | from the nod axis | force at 2.8 Nm / stuck clutch, 5.8 Nm |
        |---|---|---|---|---|
        | chin to turn motor's edge | 4 mm | 1 | 41 mm | 68 / 141 N |
        | underside to that edge, side | 18 | 15 | 18 | 156 / 322 N |
        | underside to that edge, back | 8 | 5 | 38 | 74 / 153 N |
        | hard-stop bars to gryp's holder, front and back | 0 | 0 | 23 to 26 | 122 / 252 N |
        | underside to the slim stem, all round | narrow wedge | 0 | not calculated | |
        | chin to chest | 31 | 28 | 49 | 57 / 118 N |
        | back of the head to chest | 28 | 25 | 56 | 50 / 104 N |

        - Only the two chest gaps have 25 mm, the back one with nothing to spare. The deeper motor solves the three edge spots. **The bars and the wedge still need the soft cover, and it isn't shown that one fits.** **Both are open for hands (audit):** a finger is free there, an adult's whole hand may not be, and 50 and 57 N are over the 40. **Decided: they have to be solved, not accepted (below).**
        - **Withdrawn with the ribbed cover, kept as a record.** **Soft cover at the bars and the wedge (skul, by geometry, 2026-12-22): fits only with the deeper motor.** From the motor's edge up to the head's underside, round the outside of both. In the worst spot 27 mm are left after tolerance; pressed folds (8, a guess) and an adult's finger (16) take 24. So a stuck clutch doesn't press it solid, with 3 mm to spare. **Not proven: that it stays under 20 N, and that nobody can push a finger in past it.** Only a test with the real material shows that.
        - **The rule for children is in `LOON.md`, "Before a part can touch a person"** (merged, #238): nod axis locked by default, and locked with a child in the room. "Without power" counts only if the head can't sag (audit): holding it takes up to 0.65 Nm.
        - **The ribbed soft cover is out (Cam, 2026-12-22: "i don't want the flexi-neck"). So as of now: no powered nod near people.** Everything below that relies on it is open again: the bars, the wedge at the stem, and catching a falling head. The nod stays off by default. On the desk base too.
          - **hart's proposal to skul for the smooth neck, not drawn: no closing gap at all instead of a cushion.** Head's underside and neck as two round surfaces, one gliding in the other, round the point where nod and turn axis cross. The gap is then small and the same in every position, so nothing closes on a finger there, also when the head falls. It needs no give. **Doesn't fit (skul, 2026-12-22, by hand): the ball would need a radius of about 45 mm, and the boards start 32 mm from the axis.** A smaller round joint works right at the axis only, the wedge outside it stays.
          - **What that doesn't solve:** head against chest, front and back. A whole hand has to have room there at the hard stops, or the nod range gets smaller. And a head that lands on somebody from outside.
          - **Cam's direction, 2026-12-22, not final: the hard flared neck, with a much thinner desk base.** The turn motor 24 mm deeper and the 54 mm base below were planned before that and are open again.
          - **So with a hard, smooth neck the answer is no: no powered nod near people.** Of the shapes skul shows Cam only the soft smooth sleeve could change that, and only after a test. The head can still turn; whether that's fine for fingers is a question of its own, not checked here.
          - **On the desk the head has to turn and nod by motor next to people (Cam, 2026-12-22).** So the "no" above holds only until a design passes audit. Nothing is powered until then. The ban on a cell in a head near people isn't touched.
            - **audit's limits for the desk, adults (2026-12-22, second version, these count; `DECISIONS.md`, #261):**
              - Peak at most 40 N, measured, every single value. 20 wanted.
              - Steady push at most 15 N on paper, motor and weight together, gone within 0.5 s. That's 0.6 Nm at 40 mm, 0.8 from about 53 mm out.
              - Nodding and turning at most 40°/s, held by hardware, also with a hung program or a stuck clutch. Turning at 60 only if the steady push is at most 10 N at the outermost point, about 1 Nm at 100 mm. **In a fault nodding never over 50°/s, turning never over 75, everything included, and always at most 40 N (audit, later the same day).** That's final only once the real head has been weighed and swung.
              - Closer than 40 mm to the nod axis no gap that closes: always at least 25 mm, or always at most 4.
              - **Further out it may not simply close either:** the squeeze spot goes first. A spot where that can't be done goes to audit with its lever and force.
              - Without power something has to slow or hold the head, shown at 40 N or less, not left to the test.
              - Before anybody relies on these figures, the first real head is weighed and swung: its inertia and the finger's stiffness are guesses.
              - **skul's idea for the gap (2026-12-22, by hand, not drawn):** the neck widens into a round shoulder of about r 40 round the nod axis, the head's floor slides along it with about 2 mm. What still closes starts about 42 mm out. Inside the head it needs r 42 free; SSD (27) and boards (32) are in the way. Chin to disc: 57 mm level, about 42 at 20° down, 52 mm from the axis.
            - **hart's proposal before that, by hand, nothing measured:**

              | | accepted |
              |---|---|
              | peak on a finger | at most 40 N, 20 wanted. 16 mm tip, every spot, every single value |
              | steady push | at most 20 N, gone within 0.5 s, and the finger comes free by hand |
              | speed | at most about 40°/s wherever a gap closes, kept by hardware. 110 is too fast |
              | under 40 mm from the nod axis | no closing gap: always at least 25 mm after tolerance, or always at most 4 mm and not changing by more than 1. A force limit isn't enough there |
              | 40 mm and further out | a gap may close if peak and steady push hold. At 41 mm that's about 0.8 Nm at the axis, motor and head weight together |
              | turning | the same forces, wherever something that isn't round passes something fixed |
              | motor off or power gone | the falling-head test, upright only: 40 N |

            - **Why both, peak and steady push:** a push that keeps acting while the finger gives way can double itself. 20 N steady and 40°/s come to about 42 N by hand, 15 N to about 33 (head 0.01 kg·m², finger 20 N per mm, both guesses). So 20 is the edge, 15 the aim.
            - **What the "no" rested on, and what changes it:**
              - *Closing gaps of about 0 mm right at the axis, with a hard neck.* A closed gap changes that, a force limit doesn't: 0.8 Nm are 40 N at 20 mm.
              - *A clutch of 1.8 Nm, up to 2.8, and 5.8 when stuck.* It's that strong for stumbling, which a desk doesn't do. A lower limit for the desk only changes that.
              - *A head that falls while the robot leans.* On the desk it stays upright: 0.05 to 0.08 J instead of up to 0.52. That's still about 45 to 57 N without any friction, so it has to be tested.
              - *Children.* Not in these figures.
            - **The weight fits, also with a cell or the block (hart, corrected 2026-12-22).** The 0.54 and 0.32 Nm are what the head pulls lying on its side. That was wrongly used for the desk at first. **On an upright base the heavy head with block pulls 0.18 Nm at 20° of nod, 0.23 at 25°, 0.27 at 30°.** The motor needs that plus about 0.13 for its gears, so 0.31, 0.36 and 0.40. Pushing down, motor and weight make 0.49, 0.59 and 0.67. **So 0.6 Nm just works up to 25°, 0.8 beyond.** A friction ring doesn't fit: the motor has to overcome it, and once it's worn or oily that force lands on the finger.
              - **More exact with skul's balance point (2026-12-22, by hand, 1.25 kg, before the new chin and shell): 44 mm above the nod axis and 8 mm behind it.** hart's 0.18 and 0.23 left out the 8 mm. Upright: **0.09 Nm at 20° down, 0.10 level, 0.27 at 19° back.** The head balances at about 10° down, not level. **So nodding back is the hard side:** without springs lifting takes about 0.40 Nm there, and pushing back down onto the stop makes 0.67. These figures count.
            - **gryp's proposal, balance springs plus a weak clutch (2026-12-22, by hand):** clutch 0.4 Nm nominal, 0.29 to 0.56 with scatter, at most 0.1 Nm of weight left, so about 0.66 at the axis. **hart: with the upright weight it gets easier.** The springs carry 0.23 instead of 0.54. If one of two breaks, 0.56 + 0.12 make 0.68 Nm instead of 0.93: 17 N at 40 mm, slightly over 15, so it's still noticed and stops the nod. Without springs the clutch alone needs about 0.5 nominal at 25° and makes up to 0.93: too much.
            - **Cell and block hardly matter for this (gryp's question):** 40 g at 60 mm are 0.02 Nm lying down, half of that or less upright. The tray and the gas way, 200 g, are the larger part. So taking the block out gains almost nothing here.
            - **The limit has to sit in hardware.** The motor's own torque setting is a program. A supply limit isn't a force limit by itself, and the motor's capacitors alone hold 0.1 to 0.35 J, several times what a finger takes at 40 N (about 0.04).
            - **Can the desk base hold the motors so low that a stuck one can't press too hard? (audit's question; hart, by hand, nothing measured.)** Turning: yes on paper. Nodding: perhaps, it depends on what the motor's electronics draw.
              - **The limit sits in the base, one per motor, on power:** a stuck motor turns all of it into heat in the winding. For the nod motor about 4.5 W per Nm squared from the winding's published figure, about 4.2 at 10 °C, 8.25 at worst when hot. **So at most about 4.2 W in the winding for 1 Nm.** The turn motor's figures are still needed from gryp.
              - **For nodding it's far less: about 1 W in the winding.** A warm motor needs 0.36 Nm at 25°; the same power in a cold one gives up to about 0.5. With the weight that's 0.74 downwards, so under audit's 0.8 but not under 0.6.
              - **What the motor's own electronics draw isn't known, and it may be more than that 1 W.** Then a supply limit can hardly tell a hard push from normal running. It decides whether this works for nodding, so it's measured first. For turning, at about 4 W, it matters less.
              - **Where it's enough:** nodding down with 0.74 Nm: 15 N steady from 49 mm out. Turning with 1 Nm: 15 N from 67 mm, 10 N from 100 mm.
              - **The motor's own capacitors are the bigger problem:** 0.16 to 0.47 J at 56 V. That's enough for more than 300°/s after the cut-off. At 24 V it's 0.03 to 0.09 J, still 140 to 240°/s. **So a second contact has to empty them at the same moment, right at the motor.** That's the contact that shorts plus and minus. A lower voltage alone isn't enough, but it helps. The nod motor is made for 15 to 60 V. **Catch:** the nod's memory clears under 30 V, so below about 36 V that has to change for the base.
              - A supply limit works with a hung program and with a stuck clutch. **It does not replace the clutch for turning,** because of the capacitors (corrected, see below).
            - **ONE DESIGN FOR THE DESK (hart, put together from nogn's, gryp's and audit's parts, 2026-12-22; on paper; gryp's three changes and the clutch for turning are worked in). audit: good enough on paper as the basis for drawing (read at `61822404`, its points are worked in). Nothing gets made or powered on it; it rests on guessed weights, inertia and finger stiffness. Missing before audit looks at it as a whole: skul's gap from stop to stop, gryp's turning clutch, the motor measurement at 20 V:**

              | | what | who |
              |---|---|---|
              | supply | **16.2 V for the neck motors** (was 20), ±1 %, regulated right before the plug to the head, about 6 W for both; clamp 17.0 V ±2 %; separate latching cut-out 18.2 V ±2 %. **audit agrees (2026-12-23)**; regulated behind the losses, foot switches without the motor current, ±1 % with temperature and ageing. The clamp is tested at every start | base, skul |
              | base lifted or leaning | the motor supply goes off in hardware: a switch in every foot, in series. The weight figures only hold upright (audit) | base, nogn, skul |
              | foot switch stuck closed | a chip in the base reads each one; it sits behind resistors, so that a fault in it can't bridge the chain. One foot lifting is enough to switch off; when the base is lifted all must open, otherwise the motors stay off until a person has looked. The acceleration sensor in the head locks the nod too, by program, as an extra | nogn |
              | power limit per motor | turn 1.5 to 3 W, nod about 1.5 W, plus what the electronics draw, once measured | head, nogn |
              | nod's force | centring spring 0.55 Nm per radian, centred on about 10° down, where the head balances; **three springs** (gryp), at most 0.1 Nm left over; clutch 0.36 Nm nominal, 0.26 to 0.50. **At most 0.6 Nm at the axis,** heavy head with block; 0.68 with one spring broken, just under 40 N at 40 mm. The light head needs its own spring | gryp |
              | turn's force | **slip clutch, at most 0.63 Nm, scatter included** (audit; 0.7 just misses the 75°/s in nogn's model). gryp plans 0.45 Nm nominal, 0.32 to 0.63 with a guessed scatter. Needed 0.25 to 0.35 at the motor, about 0.13 of it stays inside the motor. Power limit 1.5 W behind it. End stops at about 95° to each side. **Room: by hand it fits under the nod motor with about 1.6 mm left, so the neck doesn't get taller; nod axis 74 mm above the disc.** gryp's clash check passes in all 39 cases, 0.2 mm grid, only overlaps, no tolerances (`FLAT_LOCK.md`, #234) | gryp, nogn |
              | speed | rate sensor on the head for each axis, comparator, latch. **Nod: off at 15°/s true speed (audit, 2026-12-23, was 30), runs at about 10.** Turn: off at 30°/s at most, never over 75 in a fault (audit) | nogn |
              | cutting off | both switches open, a transistor empties the motor's capacitors, all within 3 ms of the speed being reached | nogn |
              | motor supply falls to 15.3 V | cut off for good, in hardware: a bad program that presses slowly from the capacitors has to lower their voltage (audit, 2026-12-23) | head, nogn |
              | power gone | spring and gear friction hold the head, no brake | gryp |
              | gaps | round shoulder, 2 ±1 mm, within 40 mm of the axis; nothing that catches a finger within 45 mm of the turning axis (audit) | skul |

              - **Open points (work goes on since 2026-12-23), with hart's recommendation:**
                1. *nogn's board in the new head.* The board moves or changes shape, shoulder and gap stay (Coordinator, 2026-12-23). Cam has seen the new neck top and likes it.
                **Changed on 2026-12-23: no electronics in the desk base (Cam, from skul). The low motor voltage moves into the head.** Where the lines above and below say base, clamp or foot switch, this counts instead. On paper, owner is hart, plan in #272 (`electronics/neck-power/PLAN.md`), place reserved by skul, nothing drawn.
                   - **Charger that can only give 20 V;** the head never asks for more. Open: whether the head runs from 20 V at all.
                   - **Converter 16.2 V ±1 % for the neck motors only.** Desk is the default; only real 48 V at the robot's contacts switches over, in hardware. Nothing flows backwards to the other contacts. The motors' capacitors are emptied when the head leaves the robot.
                   - **No clamp. Latching cut-out at 17.0 V ±1 % instead of 18.2,** 17.2 V at most with all tolerances (audit). Converter and cut-out share no part. Tested at every start by raising its input. Leaving out the clamp with the cut-out still at 18.2 V isn't allowed (audit).
                   - **33 mm from the nod axis counts, not 40** (audit; skul's finger test: 34.8 mm centred, 31.0 at worst). Clutch stuck, 500 µF assumed, nogn's model: 18.6 V 37.8 N at 40 mm and **41.1 at 33**; 21 V 41.8 and 45.5. At 17.2 V about 39 to 40 N at 33 mm, scaled by hand: **has to be run in the model first,** at 33 and 31 mm.
                   - 21 V needs two faults at once, converter and cut-out. Accepted by audit.
                   - **To measure:** what the motors' electronics always draw (over about 0.33 W a push by hand doesn't raise the voltage). Then push the head by hand, both axes, slowly and quickly, 20 times each: no false trip.
                   - Foot switches are gone, whether the head's motion sensor is enough is with audit. These figures don't cover the robot, where the motors may get 48 V.
2. *Supply voltage of the neck motors (hart, by hand, 0.4 A, 2026-12-23).*

                   | | 16.0 V | 16.2 V |
                   |---|---|---|
                   | converter at its lowest, ±1 % | 15.84 | 16.04 |
                   | wires, plug, neck contacts 0.2 Ω, and 0.3 V of dip (a guess) | −0.38 | −0.38 |
                   | left at the head | 15.46 | **15.66** |
                   | cut-off at its highest, 15.3 V ±1 % | 15.45 | 15.45 |

                   So 16.0 has no room, 16.2 has 0.21 V. Only if the converter regulates behind its own losses and the foot switches don't carry the motor current; without that about 16.7. What counts for the force is the clamp, 17.35 V at most, 18.6 if it fails. In normal use never under 15 V at the motor; while the cut-off acts it may fall below (audit).
                   - **audit (2026-12-23): yes.** The failed clamp, 18.6 V, may reach 40 N, not over.
                   - **nogn's figures (`a2a785ae`, by model, 500 µF assumed, nod clutch stuck, 40 mm, cut-off at 15°/s): 36.0 N at 17.35 V, 37.8 with a failed clamp at 18.6.** With 0.1 instead of 0.05 Nm of leftover weight 37.5 and 39.3. All under 38 and 40.
                   - Turning at 55 mm needs its cut-off at 25°/s instead of 30 (nogn, with audit).
                   - ±1 % for the 15.3 V cut-off is possible by hand, without reserve. Everything has to be gone within 1.5 ms, so it can't wait out a longer dip: **the voltage has to stay above it even while motors start.** While it acts, the voltage falls to 13.4 to 15.0 V.
                   - **For the first bench run:** the voltage at the head while both motors start, contacts new and with 0.5 Ω more. The 0.3 V dip is a guess and bigger than the room of 0.21 V; too deep a dip only trips for nothing.
                   - **The program reports the voltage at the head** and keeps the last value when the cut-off trips (nogn: yes; it still needs a place in a message to the computer, on the desk there's no nerv). Worn contacts show as the head switching off for no reason. Then look at the plug first, never raise the supply.
                3. *Kind of angle sensor for turning.* nogn's row 140 decides.
                4. *Latch tab at 38.5 to 41.5 mm from the turning axis.* gryp confirms that nothing turns past it closely enough to catch a finger.
                5. *Finger test, only 3° to spare.* Redo it with the opening 1 mm off to one side and with the soft cover, once the shape stands.
                6. *Air and gas in the new shell (skul, 2026-12-23, by hand).*
                   - **First head, no cell:** air in through the gap round the shoulder, under the chin and behind the neck, out under the back step. At 36 W good for a room of about 28 °C clean, 27 with a dirty filter, 12 in the harsh sum; 30 was the goal. At 25 W 35, 34 and 22.
                   - **Head with a cell:** no inlet behind the neck and none in the back part of the gap, because both lie under the gas slot; the ears are no outlet. Air out only through a 4 mm seam near x 17. 21 °C at 36 W before the wider board was counted, so less now.
                   - Slot 9 mm high, room for 10, ends at x −23: 7.1 cm² of the 6.4 planned.
                   - **This head isn't ready for a cell.** The wall, a place for hart's board and the air need their own round of work. Nobody calls board or shell ready for a cell.
                7. *nogn's drawing of the nod sensor.* audit then checks pins and limits.
                8. skul leads the desk base, inside and out (audit, 2026-12-23).
              - **The gap round the nod axis (skul, 2026-12-22, from the new shell's formula, nothing measured, the shape can still change and Cam hasn't seen it):** the neck's top is a round shoulder, 41 mm in radius, 31 mm to each side, the head's opening 2 mm bigger. **2.0 to 2.1 mm at every angle from 21° back to 22° down,** without tolerances; the ±1 mm has to be shown on real parts.
                - Finger test, fingers of 8 to 20 mm, all the way round: smallest opening angle 68°, audit asks for 65. It passes on paper with a flat floor, with 3° to spare.
                - **Not solved: nogn's board is in the way by about 10 mm inside, at the back.** So not ready for audit's look at the whole.
                - 45 mm rule: the neck turns with the head and the slit is down at the disc, where the foot is round (skul's reading, gryp to confirm). Still to check: the latch tab beside the foot, at 38.5 to 41.5 mm.
              - **Stuck clutch: the power limit only holds back a steady push, about 0.6 to 0.7 Nm on the nod. It doesn't protect against a moving head,** because the capacitors get around it (audit). What protects there is the slip test, **at every start and after 2 hours at the latest.** Tested at every start, for both axes, in this order (audit): first motor and rate sensor have to agree while the head moves, then the clutch slips against the stop. Otherwise a sensor stuck at zero looks like a good clutch.
              - **With a stuck clutch the nod reaches 66 to 98°/s after the cut-off (nogn), about 50 to 53 N (audit), so over 40.** With a good one 35 to 44°/s. **The hit test is also run with a blocked clutch and the normal program, and has to stay under 40 N there too (audit).**
              - **Blocked nod clutch together with a hung program: settled on paper (audit, 2026-12-23)** with about 16 V, the cut-off at 15.3 V, the nod's cut-off at 15°/s and at most 0.05 Nm of leftover weight with all springs whole. Then 500 µF in the motor give 38 N at 40 mm. **500 µF is an assumption, measured once an RS05 is here.** Two clutches in a row are out: gryp has no room, and both can block from one cause. What came before:
                - Turning then stays at about 34 N at 74 mm. **At 45 mm it's 40 to 41 N** with the assumed 300 µF, so there too the capacitors decide.
                - **The nod at 40 mm doesn't: 44 to 45 N, however fast the cut-off is,** because a bad program can press slowly from the motor's capacitors, always under the trip speed. With 150 µF instead of 300 it's 38 to 40. The 300 is a guess, **so the motor is measured first** (nogn's row 138, not run). audit decides.
              - **Turning speeds up faster than nodding (gryp, by hand):** 0.0026 to 0.0041 kg·m². With the clutch and the cut-off at 30 it reaches 56 to 71°/s, about 28 N on a finger at 74 mm. audit gets 30 to 32 N. **nogn's model (`fddd106c`), cut off after 2.7 ms, 0.62 Nm:** 71 and 56°/s, 21 to 28 N. With 0.7 Nm 76°/s and up to 30 N.
              - **Why turning needs a clutch:** the power limit doesn't hold back what's in the motor's capacitors (nogn, `DESK_NECK_LIMIT.md`, `d3bea003`). Without a clutch, or with a stuck one: 71 to 102°/s at 0.01 and 0.0056 kg·m² (nogn), 128 to 185 with the smaller inertia, 49 to 54 N at 74 mm (gryp), so over 40. **So the slip test at every start is a must here too.**
              - **Checked first (Coordinator, 2026-12-22): an absolute angle sensor on the head's side of the clutch, one per axis,** a small magnet on the joint and a sensor chip beside it, good to 1 to 2°. It knows the angle at every start and after every slip without moving anything, shows a slip directly against the motor's angle (the rate sensor misses a slow one, nogn), and the nod angle doesn't depend on the body's tilt sensor. gryp checks the room, nogn the chip, the pins and what a loose or lost magnet looks like. **If it fits, it's preferred,** and the search run below is only the fallback for the first robot in its support. It doesn't replace the slip test: that still goes to a stop at every start, but with the position known. **With the sensor, steps 1, 2, 3 and 5 of audit's order below stay and step 4 goes (audit): one stop per axis is enough.** On the way there its change in angle has to match rate sensor and motor. At the stop it has to show that stop's known angle, within a tolerance gryp gives; if something is in the way, the angle is wrong: motor off, a person looks. The nod still goes near both ends for the spring test, so its angle is compared there too.
                - **audit prefers it too, on these conditions:**
                  1. It measures the head against the fixed part, past the clutch: turning against neck foot or base, nodding against the neck.
                  2. A wrong but believable angle gets noticed (magnet slipped or loose, chip stuck, a foreign field). At the slip test it has to show the stop's known angle, and while moving it has to agree with the rate sensor. Otherwise motor off.
                  3. The way to the stop stays slow, enabled by a person, with nobody within reach until the start test is over: the clutch is still untested then.
                  4. It's not a protection. Clutch, speed cut-off and hard stops hold even if it shows nonsense.
                  5. If it fails in use: motor off, position unknown, a person looks. No falling back to a search run by itself.
                - **Does it fit (gryp, 2026-12-22, by hand, no sensor drawn)? Nodding probably, turning unclear.**

                  | | nodding | turning |
                  |---|---|---|
                  | magnet | small, on the end of the axle, which is fixed to the neck | ring about 50 mm across, 1.6 × 2 mm thick, round the motor's sleeve, on the lock's half that stays with the head and stands still once locked |
                  | chip | in the head, opposite | in the neck, beside the block for the turning stops |
                  | room | about 3.5 mm beside the bearing, no height | no height, but it takes space from the head's cables |
                  | magnetic nearby | nod motor, over about 10 mm away | **motor housing about 1 mm, ball bearing about 2 mm** |
                  | play | about 0.1 mm, a guess | about 0.1 mm, a guess; the lock's own play, about 1°, isn't in the reading |

                - No wires cross the turning joint, and desk base and robot need no magnet.
                - **The chip (nogn, 2026-12-22, on paper).** Nodding: TI TMAG5170, about 2.9 of the 3.5 mm, about 1° after adjusting. The board goes on gryp's bearing holder; worst case 0.55 mm of tolerance in 0.6 mm of room, so it just fits. **Turning can't be settled on paper:** a table takes out what the steel bends the same way every time, but not what changes with the motor's own magnets. nogn's row 140 is the test. If it fails: a resistance track or a printed code read by light, neither checked.
                - **Not "known" straight after a start (nogn):** the angle counts only after the slip test has confirmed it at the stop. Both checks miss a magnet that slipped while the head was off (found at the next stop), errors under about 2 to 3°, and a field that's right at the stop and wrong in between. A slow creep shows as a difference to the motor, from about 3 to 5°, but not whether clutch or magnet moved: both count as slipped.
                - **DECIDED (audit, 2026-12-22):**
                  1. Nodding: the sensor. The TMAG5170 may be drawn in on paper; audit checks pins and limits against TI's sheet then.
                  2. Turning: a sensor, which kind only after nogn's row 140. **Until then the turn motor stays unplugged, on the desk too.**
                  3. "Known" only after the slip test at the stop. Before that only the start test, enabled by a person, with everyone out of reach.
                  4. The run to both stops only as the fallback on the robot in its support, and only for the nod for now. For turning the clutch could slip during the search.
                - **No limit depends on the angle: gaps, clutch, speed cut-off and stops have to hold over the whole travel.** That's why the faults both checks miss are acceptable (audit). It has to stay true: if somebody later uses the angle to allow more speed or force somewhere, this has to be decided again.
                - **Next are measurements, nothing more on paper:** the motor's capacitors (without power; for the nod it has to be an RS05, and by the bench list there's none here), nogn's rows 139 and 140.
                - *Only a helper for turning:* the motor knows its angle in steps of about 46°, and a coarse sensor says which step. But that measures through the clutch.
                - **How closely a stop repeats (gryp, rubber guessed):** nodding about 0.1° new and 0.5° more when worn, turning 0.3 and 0.4. The rubber gives about 0.1 mm when the clutch slips, so it isn't squeezed flat.
              - **Finding the head's position again (without the angle sensor).** After every start it isn't known, because the clutch can slip while somebody carries the head (nerv). An acceleration sensor alone isn't enough: it can't see turning, and on the robot it needs the body's tilt sensor as its reference, so afterwards it can't check that sensor for the same angle.
                - **A slow search run to both stops, nod and turn one after the other, as part of the start test (audit, 2026-12-22: yes, on desk and robot).** To both, because with one a hand or a cup in the way looks like the stop. The distance between them has to match the drawing, within a tolerance gryp gives. If not: motor off, and a person looks. The nod angle then doesn't depend on the body's tilt sensor. The acceleration sensor checks the result.
                - **audit's order at every start:**
                  1. Motor off: test sensor chain, power limit and cut-off.
                  2. A person enables it by hand and keeps everybody out of reach until the start test is over. On the desk too, because the clutch hasn't been tested yet.
                  3. One axis at a time, 5 to 10°/s, the motor's own current limit as low as it still moves. Sensor and motor have to agree.
                  4. Both stops, compare the distance.
                  5. Slip test against the stop, then slowly back off it and take the position from there.
                - After any slip in use: stop, then the same again from 2. On the robot only standing still in the support, with nobody within reach of the head.
                - nerv's angle limits can't protect the stop during the run, only the torque does (nerv). **Light push (gryp):** nodding about 0.2 Nm against 0.26 for the weakest clutch. **Turning hardly works:** the head may need 0.22 Nm to move and the weakest clutch holds 0.32, so about 0.27 with little margin either way. One more reason for the sensor. Both stops compared, worn: within about 1° nodding, 1.5° turning.
                - **audit gives this run an exception from "nothing moves until the position is known", only as the fallback in point 4 above.**
                - Until the position is known nogn's board holds the lock with its own switch and reports "not known"; nerv sends no movement, marks its nod angle as not valid and doesn't compare. A missing message counts as "not known" (nerv agrees). **On the robot nogn's board only has a switch for the nod; the turn motor hangs on nerv's port 6, so there nerv holds the lock (nogn). For the first robot in the support a program may do it (audit): slip, unknown position or no word from the head means port 6 off, until a person enables it.** nerv does it like this: slipped or no valid message for 150 ms, port 6 off, which takes the nod's power too. **Only at "not known" the port may stay on,** with the turn motor not enabled, because nogn's start test needs the power. audit agrees (`DECISIONS.md` #263): no movement there except the start test a person has enabled. **Until the turning clutch and the end stops are fitted and tested, the turn motor is unplugged whenever port 6 has power (audit).** On the desk the cut-off stays in hardware for both axes. The desk head gets a switch per axis.
              - **The turning sensor reads about 9 % low when the head nods 25° (nogn),** so its threshold sits lower by that. The threshold is fixed by resistors; the test adds a signal on top, so a fault there trips too early, never too late.
              - **A broken spring is noticed at the start (gryp):** the head nods slowly near both ends, up and down. Friction drops out of the average, and with one of three broken the ends differ by about 0.11 Nm. A base that isn't level shifts both alike. Whether the motor reports 0.11 Nm reliably has to be measured. A program does this test; force and speed stay limited in hardware.
              - **No angle sensor for the slip test (audit):** the rate sensor is enough.
              - **On the robot (gryp):** the weakest clutch slips when the body leans about 17° or at 0.3 g sideways, the nominal one at 29° or 0.5 g. The head then nods onto its stop. rose's simulated starts lean up to 27°. **Accepted for the first robot (Coordinator, 2026-12-22): one head, one clutch, no second setting.** It hangs in the support, nobody is within reach of the head, and nothing on it may depend on the head holding its gaze. Looked at again before a robot walks without support. Conditions:
                1. The hard stops survive the head slipping into them again and again, and the head stays on. **By hand yes, if stops and axle are made for 80 Nm and have rubber buffers (gryp, `FLAT_LOCK.md`, #234).** With 1 mm of rubber about 17 Nm at a 1 g jolt and 52 in a 3 g fall, bare steel 45 and 79. The buffers are wear parts, checked at service, and start about 2° earlier. The lock's two thin walls get thicker in the drawing. **In such a slip the head reaches about 640°/s, 1,100 in a fall, far over 40 N: one more reason for nobody within reach.**
                2. After a slip nothing moves by motor until the position has been found again.
                3. rose counts the head as free between both stops in drops and sit-downs, not as fixed, when showing that it touches nothing.
                4. nerv may check its own tilt sensor against a motion sensor in the head only while the nod's own sensor shows no slip.
              - **Rate sensor without a program (audit's questions, from makers' sheets and search excerpts, nothing tried):**
                - *Can it be bought?* Two families with a plain voltage output: Analog Devices ADXRS642 (listed by the maker as recommended for new designs) [38] and Silicon Sensing CRM100/CRM200 [39]. Stock and price not checked. **ADXRS642 first (audit):** the CRM is too slow for a cut-off in 1.5 ms (nogn). It stays a candidate until somebody has read its sheet; before that nobody draws it in.
                - *How fast?* ADXRS642 up to 2,000 Hz, set by a capacitor, so about 0.2 ms at 1,000 Hz. CRM100/200 up to 160 Hz, about 1 ms. With 0.3 ms for the capacitors and up to 1 ms for the winding (a guess) that's about 1.5 and 2.5 ms. **Both fit in 3, the second barely.** Noise and knocks at the housing may ask for a slower filter.
                - *One axis each.* The CRM comes in two forms, one for turning in the board's plane and one across it, so both sit on one board. For the ADXRS642 a second board at a right angle is needed.
                - *Stuck at "standing still"?* Two tests at every start, before the lock can be opened. First the self-test input (the ADXRS642 has one, about 0.3 V up and down): it has to trip the whole chain. Then each axis moves at 5 to 10°/s with nogn's test signal added on top, so that it should trip at about 3; the threshold itself stays fixed by resistors (audit): the cut-off has to come, in both directions. That finds a dead, a stuck and a wrongly mounted sensor. In use the second chip compares it with the motor's own report, as an extra.
                - *30°/s means the head's true speed (audit).* The 9 % when turning and the drift of the zero point with temperature both come off it, so the threshold is set lower by both. The drift still has to be read from the sheet, which I couldn't open.
            - **Split for the desk (nogn's proposal, #54 `4f4d4717`, `DESK_NECK_LIMIT.md`; hart agrees, audit and gryp still to answer).** It replaces "the limit sits in the base, one per motor" above:

              | | where |
              |---|---|
              | about 20 V for the neck motors, about 6 W at most for both, as a plain current limit | base |
              | a second, separate cut-out over about 24 V or for too much power for too long, latching | base |
              | one power limit and one speed cut-off per axis, each empties its motor's capacitors | head, nogn |
              | the nod's force: clutch, balance springs | gryp |

              - **The base can do its part, on paper:** a small converter, under 1 W of heat, parts about 5 mm high, so it doesn't decide the height of a 22 mm disc. Nothing drawn.
              - **What comes back needs a clamp at about 22 V, between 20 and 24.** A head going down gives back up to 0.07 J. Without a clamp that lifts 600 µF from 20 to about 25 V, and the cut-out trips in normal use.
              - **6 W has to start the motors too.** At 20 V that's 0.3 A for both. Whether their electronics start on that isn't known: measured first.
              - **If a limit in the head fails,** one motor gets the whole 6 W: about 1.25 Nm, 15 N only from 83 mm out. So each limit is tested at every start.
              - **With the upright weight the nod nearly fits (hart, nogn's method):** 25°, heavy head, lifting takes about 0.9 W, that's 0.48 Nm cold and stuck, 0.60 with 0.5 W of doubt about the electronics. With the weight 0.71 to 0.83 Nm. With half the weight on springs 0.47 to 0.61.
            - **Speed cut-off for turning (audit's question, hart, by hand).** The power limit doesn't replace it: free, the motor gets fast on 4 W too.
              - **It has to measure the head itself, not the motor's own report.** Proposed: a rate sensor with a plain voltage output on the head, a comparator, a latch, no program. One with two axes covers nod and turn. On the desk that works because the base stands still; on the robot the body's own movement would be in it. Whether such a sensor can still be bought isn't checked. The other way is a ring of teeth or magnets on the axis.
              - **Time is short:** with 0.6 Nm a free head gains 7 to 11°/s in 2 ms and 17 to 28 in 5 ms (inertia 0.01 or gryp's 0.0056 kg·m², both guesses).
              - **Can the nod motor's torque be gone within 2 ms (gryp's question)? After the switch gets the command, yes on paper; with noticing the speed included, no. Count on 3 to 5 ms.** Emptying 300 µF through 0.3 Ω takes about 0.3 ms, the current in the winding probably dies in under 1 ms (its inductance isn't known to us). Both need transistors, a relay takes several ms. Noticing takes the rest: sensor and comparator 1 to 3 ms, a guess.
              - **Plan (audit, 2026-12-22): torque gone within 3 ms, cut-off at 30°/s at the most, tolerance included, nod at about 25.** With 0.6 Nm and gryp's inertia 3 ms add about 18, so 48. With 5 ms it would be 12°/s, too slow to be useful.
              - It opens both switches, empties the capacitors, stays off until a person enables it, and is tested at every start.
            - **When the supply goes (hart, by hand, upright, heavy head with block, 25° of nod):**

              | | hits a finger with |
              |---|---|
              | nothing slows it, gears without friction | about 45 N (57 at 30°): fails |
              | gears with half of their expected friction | about 32 N |
              | motor's plus and minus shorted, gears without friction | about 38 N. The diodes in the motor let the head reach about 150°/s first |
              | **a brake that closes without power** | **it doesn't fall** |

              - **Shorting is under 40, but with nothing to spare, and it rests on guesses.** So it isn't what holds the head. The contact is still needed, for the capacitors.
              - **Proposed: a small brake on the nod axis, closed by a spring, opened by a magnet, that slips at 0.4 to 0.6 Nm.** It holds the head (0.23, 0.27 at 30°), presses nothing on a finger by itself, and a person can push the head: with weight and gears up to about 1 Nm, so 20 N from 50 mm out. Open in use, so it takes nothing from the motor's limit, unlike the friction ring. Tested at every start: closed, the motor at a small torque must not move the head. gryp has to say whether it fits. **Left out for now (gryp, 2026-12-22): no room, and with the centring spring at most 0.1 Nm is left, less than the motor's own friction of about 0.13.** With one of two springs broken the light push left is about 0.09 to 0.12 Nm. By hand, falling onto the back stop with one spring broken, that gives at most about 37 N without any friction, about 20 with half of what is expected. So it's under 40, but close (with skul's balance point). It comes back if the measurement shows otherwise.
              - Or a head balanced so well that the gears hold it. Parked until parts are weighed.
              - A store in the base that lowers the head slowly helps only when the plug is pulled, not when the motor or its cable fails.
            - **The cameras are a good extra: slow down or stop when a hand comes near.** They don't count as the protection until it's shown that they see a finger behind and under the head, in the dark too, and that a hung program stops the motor.
        - **Nodding near adults: allowed once all five are met (Coordinator, 2026-12-22, through audit). Today none is:**

          | condition | today |
          |---|---|
          | **closer than 27 mm to the nod axis no finger gets in at all, also when pushed; a soft cover alone doesn't count there** (Coordinator, 2026-12-22). Everywhere else gaps of at least 25 mm, or covered | **not met:** the rear gap to the chest has 0.1 mm to spare, which isn't a margin, so it counts as not met until a cover is measured (Coordinator). about 22 at the cap after tolerance (skul asks gryp whether it can get 3 mm lower), about 0 at the stem and the bars |
          | cover measured at 20 N at most | nothing measured |
          | **the two chest gaps solved for a whole hand, not accepted** | open: 57 and 50 N there. skul |
          | a highest nod speed | gryp's 110°/s is only a program, see below |
          | clutch check at every start, spring scale at every service | on paper |

          - **Required before any powered nodding near adults (Coordinator, 2026-12-22): a cut-off in hardware for too much nod speed, within about 5 ms.** gryp and nerv own it. gryp's 110°/s is a program; if it fails, only the clutch is left, and the head gets much faster within 20 ms (audit). It can open the same two switches as the lock. **With a stuck clutch 5 ms are too slow (gryp): the head still reaches about 400°/s.** **Not accepted (Coordinator): a stuck clutch with a runaway has to stay under 40 N too.** The clutch check comes on top, not instead. gryp and nerv look for a way.
          - **A child comes in during a session: press stop.** That locks it.
          - **For gryp and skul, how (hart's additions, proposed):** no power means locked, by a spring or because the axis holds or rests by itself, not by a program. **If the head moves while it locks, then only by its own weight, slowly, and with under 20 N everywhere. A finger that's caught has to come free by hand, without tools and without power.** Enabling needs something a child doesn't do by chance.
          - **skul's proposal (2026-12-22, by hand): the head rests on its front hard stop with the nod motor's power off.** It can't sag further. Sinking there without power its weight pushes with 0.3 Nm: 7 N at the chin's edge, 13 at the bars, 17 at the tightest side spot. A caught finger comes free by lifting the head. **hart: safe enough on paper, and simple. What it needs:**
            - the motor's power is off **in hardware,** and off is the normal state. The simplest place is nogn's supply limit for this motor, with an enable that a person has to set;
            - gryp: how fast the head sinks when power fails halfway, also after somebody lifts it and lets go. The 20 N count for the moment it lands too, so it's measured with a finger-sized tip; **This figure decides whether "it can't sag onto a finger" is true. A slow settle is fine, a drop isn't (Coordinator).**
            - **gryp's answer, by hand: it's a drop. So the resting head isn't good enough by itself.** From level it hangs in the gears' friction, but past about 14° a light touch lets it fall onto the front stop in 0.4 s. On a finger about 13 N on average, **42 without friction, over the 20,** the peak higher. It would need extra braking.
            - the soft cover and the deeper motor all the same.
            - **The head then looks down whenever nodding isn't enabled.** Cam decides that from skul's picture.
          - **gryp's proposal (2026-12-22, on paper, skul checks the room): the motor's power off by default as above, plus a friction ring that's always on,** at the nod axis on the head's side of the clutch, about 0.45 Nm, 0.3 to 0.6 over its life (guessed). **hart prefers this one: the head stays where it is, level too, nothing has to switch or move, and a finger comes free by pushing, about 0.9 Nm or 9 N at the crown.** The resting head is no fallback any more, it drops (above). What has to be right:
            - **Never under 0.4 Nm, for life. Below that the ring has failed, it isn't "a bit worn" (Coordinator, 2026-12-22):** no nodding until it's replaced. gryp agrees and now plans 0.6, at most 0.7. Freeing a finger then takes at most about 13 N at the crown, 15 with the body leaning. **What sets the lower end (gryp): oil or grease on the lining most of all, that can halve the friction, then wear and heat. No figures, only a test shows it.** A flat disc spring makes wear matter little, but oil still gets in, so it needs a seal. With friction alone no design is sure to stay over 0.4. The ring is unproven. **Nothing that depends on it may be called settled anywhere (Coordinator).**
            - **The check at every start only says yes or no, and too little (hart):** head 30° down, supply off, it must not move. The weight there pulls about 0.25 Nm and the motor's gears help with about 0.13, so **a ring down to about 0.12 would pass. It doesn't prove 0.4.**
              - Better, for gryp to check: the motor turns the head slowly up and slowly down through the same angle, and half the sum of the two torques is ring plus gears, the weight cancels out. It reads the motor's current, so about ± 20 %. **For a sure 0.4 it has to read at least about 0.66** ((0.4 + 0.13) / 0.8). A ring set to 0.6 reads about 0.73, so there's little room and good rings will fail now and then. The gears' share is a guess too, and more friction there would hide a worn ring.
              - **The ring alone can only be measured with the motor uncoupled,** with a spring scale: when it's built in and at every service.
              - **audit's proposal to gryp: new at least 0.6 Nm, replaced below 0.5 at service.** Both are placeholders until the wear test with oil, not requirements (Coordinator). The aim: 0.4 still holds until the next service. With at most about 0.7 from the motor's limit, that leaves 0.6 to 0.7 for a new ring. Tight, gryp has to say whether it can be built. **0.1 Nm is as much as the wear audit allows for, so a new ring is already at the edge (Coordinator). Open, one of three:** a measured wear figure, more power that the cell can stand, or nodding with pauses. No number from the middle.
                - **gryp can't promise 0.4 to 0.7 for life (2026-12-22).** Any such window works only with a wear test, oil included. **At most 0.7:** leaning far over, lifting then takes 1.23 Nm, and the clutch may slip at 1.3. **Pauses are needed with any ring** (sums at the motor's current limit, point 1). The pause is in gryp's program; if that fails, the limit switches the nod off. **Oil halves 0.6 to 0.3, that's a failed ring. So its design has to keep oil out, a test alone isn't enough (audit).**
                - **More power for the cell:** nothing to defend it with before the heat test. It's 7 W because nobody has measured yet.
              - About 20 g, 3 mm thick, 25 to 30 across. **It fits (skul, by boxes):** on the right beside bearing and wire loop, 1.7 mm of air to the shell.
            - **Leaning far over it doesn't sag, it falls (gryp, 2026-12-22, by hand). Open.** The weight pulls with up to 0.53 Nm there. Forces are averages if the finger stops it within 2 mm:

              | ring | gears help | pull left at 30 mm | if it falls all the way |
              |---:|---|---:|---|
              | 0.4 Nm | yes | holds | |
              | 0.4 Nm | no | 4 N | about 60 N |
              | 0.3 Nm | yes | 3 N | about 45 N |
              | 0.3 Nm | no | 8 N | about 105 N |

              - **So 0.4 is enough upright, not leaning or lying down.** There "without power" doesn't count as safe. About 60 N is over the 40 for adults too.
              - **Standing rule (Coordinator, 2026-12-22): until the neck's finger protection has passed its test (below), nobody within reach of the head, in any pose on the robot.** It replaces "leaning far over or lying down". On the desk base audit's conditions apply as before.
                - **The only exception (audit, 2026-12-22): taking the head off or pulling the battery, with a block that holds the head.** Not a person: hands slip while somebody else has their fingers there. The steps belong in kore's `PRE_SESSION.md` and rose's `SIT.md`. **The block isn't drawn yet (skul). Until it exists and has been tried with the real weight, nobody takes a head off a robot or pulls a battery with the head on.** **The robot sits, and a brace on the support holds its trunk (audit, rose);** the brace doesn't exist either. The battery needs the brace but not the block, if its handle sits at least 200 mm from the nearest gap that can close (audit; conditions in `UPRIGHT_TRIAL.md`, #36). **Until that's built and measured, the ban covers the battery too.**
              - **A tighter ring doesn't solve it (hart):** at 0.8 the motor needs up to 0.53 + 0.8 = 1.33 Nm to lift the head while leaning, and the clutch may slip at 1.3.
              - **The cell stays in (Cam, 2026-12-22, asked by the Coordinator with the figures below): keep pursuing it.** No money is approved by that. **So the gap is closed with the cell in:** weigh the parts, 55 mm neck, brake the fall without power, a cover that passes the falling-head test, fingers kept out altogether near the axis. All five are open.
              - **Balancing the head would, but not with the cell in it (skul, 2026-12-22, by hand, nothing weighed).** Wanted: its weight never pulls more than 0.3 Nm in any position. **skul's corrected table, the earlier 0.22 compared a light head with a heavy one:**

                | nodding part | light | expected | heavy |
                |---|---:|---:|---:|
                | with tray, gas way and cell | 0.31 Nm | **0.40** | 0.54 |
                | without them | 0.18 | **0.24** | 0.32 |

                - Taken out: tray 120 g at 60 mm above the axis, gas way 80 g at 80, cell 40 g at 60. **Without them 0.3 is likely, not certain.** Only weighed parts settle it. Until then hart calculates with the heavy head.
                - **Nothing has been weighed (skul).** From the drawing's volume: shell 183 g, base 23. By hand from sheet area: tray and gas way. The rest is guessed, about 430 g. The frame is the biggest unknown, 46 to 122 g. Computer module, SSD, camera, speaker and fan can be weighed if there's one on the shelf, the others only once they're made.
                - **Counterweight: no.** About 850 g for the expected head, 2 kg for the heavy one (skul, hart).
                - Moving tray, cell and gas way down: no place. Computer 8 mm lower: under a tenth of what's needed. Cell below the turn motor: upright it reaches the body pack, lying it's too wide. A spring only helps while the robot stands upright.
                - A ring that holds 0.65 for sure: over the about 0.7 at most from the motor's limit once its spread is added, and more force to free a finger. No.
                - **Slow the fall without power (hart's idea, gryp's sums, 2026-12-22, nothing measured).** Lying down, heavy head, no ring, no gear friction:

                  | | speed at the end | energy |
                  |---|---:|---:|
                  | nothing brakes | about 13 rad/s | about 0.5 J |
                  | windings shorted inside the motor (it would have to be opened) | 2.5 | 0.018 J |
                  | **plus and minus of its supply shorted from outside** | **4.3** | **0.052 J** |
                  | the same through 1 Ω | 5.2 | 0.076 J |

                  - The manuals don't give anything to count on. The outside way uses the diodes in the motor's output stage, and it works only if nothing in the motor's input blocks current flowing out. Not known. **Easy to try on a motor on the table, unplugged:** turn it by hand, then again with plus and minus bridged. Cam has been asked. That one is an EL05, so a yes is only a good sign, an RS05 has to repeat it.
                  - It needs a contact that's closed without power, on the motor's side of the two switches. **New fault: closed while the switches are on, it shorts port 6.** Conditions (audit, gryp, nerv, hart):
                    1. The hardware signal that opens the switches lets the contact close, after a pause. Never the other way round.
                    2. Before the switches close, the contact has been seen open. A welded one shows as almost no resistance, then nothing switches on.
                    3. A small resistor in series that takes one mistake or opens. **Not nerv's 4 Ω discharge resistor (nerv, by hand):** through it the head settles at about 9 rad/s instead of 5, one part would carry both protections, and a stuck contact would put up to 580 W into it.
                    4. If both switches are on and the contact sticks: the 45 W limit opens first, otherwise port 6 trips and stays off, the rest stays on and the robot sits (nerv, by design, **not simulated for port 6**). With both switches shorted nogn's limit can't help.
                    - **Paused (Coordinator):** nothing is sized until the nod protection has a new shape.
                  - It works through the gears and the clutch: a gear that breaks or a clutch that slips too easily takes the brake away. The clutch check covers the second.
                  - **52 mJ against 60 in the cover is no margin, so no proof.** And a head at rest still presses: 0.54 Nm are 18 N at 30 mm and 30 N at 18 mm. **Closer than 27 mm to the axis that's over 20 N without any fall,** so there the cover has to keep fingers out altogether.
                  - Other dampers: silicone oil brakes every nod as well, too much for clutch and cell. Magnet and copper: far too weak.
                - **A test with a falling head takes the place of the 0.3 Nm, for adults (hart's proposal, audit agrees, 2026-12-22).** For children nothing changes.
                  - Let go from the highest point, robot leaning and lying, **without the ring and without the gears' friction,** because the ring may be worn or oily.
                  - **As the peak: over 40 N it fails, 20 N is what we want (audit; adults only),** finger-sized tip, at every spot where a finger gets in. Cover new, aged, cold and warm. At the two chest gaps also with a hand-sized block; if a hand has room at the hard stop, that's solved too.
                  - **How hard it falls (skul, by hand, heavy head, without ring and gears; hart gets the same).** Give is what the cover needs at 20 N, measured with a finger in it. Today it has 3 mm; about 8 more if the turn motor stays as deep as with the 47 mm neck, not checked.

                    | robot | 47 mm neck | 55 mm neck |
                    |---|---|---|
                    | upright | 0.08 J, 4 mm | 0.05 J, 3 mm |
                    | lying | 0.52 J, 26 mm | 0.42 J, 21 mm |

                  - **Upright a cover can do it, just. Lying down none can:** the fall has to be braked, or "nobody within reach" stays.
                  - **Newer figures (rose, 2026-12-22, 105 simulated starts, still no upper bound, joint friction guessed): going down up to 27° forward, 20° back, 7° sideways; sitting still up to 20° forward; getting up up to 24° forward.** The table below is from the first 9 starts and was for the ribbed cover, it isn't worked out again.
                  - **How far the mini leans (rose, 2026-12-22, simulated from 9 random starts, floor sloping up to 3°, so not an upper bound):** and what the cover would need, 55 mm neck, heavy head, by hand:

                    | | lean | energy | give at 20 N |
                    |---|---|---:|---:|
                    | standing | 7° forward, 10° back, 3° sideways | 0.10 J | 5 mm |
                    | controlled sit | 23° forward, 20° back, 5° sideways | 0.17 J | 8 mm |
                    | sitting at rest | 12 to 20° forward, 6° sideways | up to 0.13 J | 7 mm |
                    | walking, stumbling, picking something up | not known, from the floor certainly far more | | |

                  - **No longer holds either:** hart's 15° is withdrawn, sitting goes over it. **The cover was designed for 23° forward and 20° back, 8 mm of give.** skul has 10.8 on paper, so about 2.6 to spare, before material and the head's own speed while the robot moves.
                  - **hart's proposal, not decided (Coordinator): once it has passed, allow standing and sitting. Not walking, stumbling or picking things up,** there "nobody within reach" stays. A cover alone isn't relied on (rose, hart): the brake without power is still wanted. On the desk base the head doesn't lean, about 3 mm. Decided when the cover is measured and rose has lean figures from enough runs to call them an upper bound, walking and picking up included.
                  - **No longer holds, the ribbed cover is out (skul):** at 55 mm there was room for it on paper, the turn motor stays as deep as at 47. In front, the tightest spot, 37.6 mm less 2.8 tolerance, 8 folds (a guess) and 16 finger leave about 10.8 mm of give, 8 needed. At the back 17.6. **Tightest now: 9.9 above the cap, because the stiff guard round the axis reaches further down (skul). If the folds turn out thicker than about 10 mm, it no longer fits,** so step 1 of the cover test measures them first. Whether it stays under 20 N is up to the material.
                  - **Closer than 27 mm (skul's idea, not drawn): a smooth round shield of about r 30 round the nod axis, fixed to the stem.** The head's floor glides past with about 1 mm of gap, the same in every position, so nothing closes on a finger. Room is short: 3 mm to the second board, and **the SSD is in the way by about 3.5 mm (skul, corrected), so it only works if nogn can move it.** The axis runs across the whole head, so it grows: a stiff barrel of r 27 over the head's width, the shield over the slot, the soft cover round both. hart adds: a gap that stays the same can still pull in a thin finger, cloth or hair, so that's tried with a child-sized tip too. The wedge at the stem below it still needs the soft cover.
                  - **TEST OF THE FINGER PROTECTION (hart, 2026-12-22). ON HOLD until skul has a new neck shape.** Steps 1 and 2 and the silicone sample tested the ribbed cover, which is out: don't make or buy them. They get rewritten for whatever protects fingers then. Steps 3 to 6 stay. Nothing made, nothing bought. Cheapest first, a fail stops it. **Every single value counts, no averages.**

                    | step | what is done | pass |
                    |---|---|---|
                    | 1 and 2. material and ageing | for a cover that's no longer planned (Cam) | to be rewritten for the new shape |
                    | **3. falling head** | dummy head with 0.54 Nm or the real one if heavier; ring out, motor uncoupled; let go from the highest point and from each stop; body upright, 30° forward, 25° back (rose's highest with some margin); 16 mm tip, at every spot where a finger gets in; 5 times each, new and aged, cold and warm | **peak over 40 N: fails. 20 N is what we want.** Every time |
                    | **4. near the axis** | 16 mm tip pushed in with 50 N (our own figure, audit agrees) in every position of the head, head turned too | never closer than 27 mm to the nod axis, nothing pulled in while it moves |
                    | **5. whole hand at the chest** | a block 40 mm thick (37 mm hand, 95th percentile, plus rounding; audit) and 100 mm wide (a guess), long enough to reach right through, in both chest gaps, head at each hard stop | it lies there without being pressed |
                    | **6. motor pushing** | clutch at its highest, then stuck, up to the limits in force by then | blow and pressing under 40 N everywhere, 20 N wanted |

                    - **Needs:** a force sensor that shows a peak of a few milliseconds for steps 3 and 6. A kitchen scale does for step 1 only. Dummy head, tips and tilting stand can be printed or made of wood.
                    - Written down each time: weight and balance point of the head, material and its batch, temperature, highest value.
                    - A heavier head, another neck or more lean: do it again. **Children: not allowed near it, so there's no child's tip (audit).**
                  - **PARKED here (Coordinator, 2026-12-22).** The next facts are skul's new neck shape, weighed head parts, and the braking test on a motor. No more sums until one of them is in.
                  - A head landing on somebody from outside isn't covered by it. "Nobody within reach" stays for leaning and lying down, until the test has passed.
            - It isn't rigid: a child can push the head by hand. Accepted, a rigid pin would hold a finger caught.
            - The ring's friction comes off the force the motor can put on a finger, but it's no protection to count on.
          - **skul's brake** round the clutch's motor side, spring closes, magnet opens: needs more to go right than the ring, and a finger stays squeezed with the force it had. Not pursued unless the ring fails.
          - **Not the app (skul's idea for enabling):** an app is a program, reachable from the next room, and one tap by habit.
          - **Enabling the nod, second version (hart, 2026-12-22, not drawn, for the Coordinator, audit, nogn, nerv, skul). Desk first, no key.**
            - **The real risk on the desk:** the head runs for hours, the adult looks at the screen or leaves for a moment, a child reaches up. It's a finger under the chin, up to 61 N today and 141 with a stuck clutch. The adult's own fingers count too, but adults know the head moves. **What protects is the shape and the soft cover. The enabling only keeps the nod off when nobody has thought about it.**
            - **Desk, two or three seconds, several times a day:** two sunk flat buttons at the rear sides of the head, about half height, below the gas slot (skul: there's room, about 95 mm apart; in the middle there isn't). **First the right one for 1 s, let go, then the left one for 1 s within 2 s. Never both at once.** A tone, a light, and it nods. No key, no waiting.
              - **Why one after the other (hart, corrected 2026-12-22):** "both together" was meant to need two hands. At 95 mm one hand spans it, and **whoever takes hold of the head at the sides to turn or lift it presses both at once.** That would have enabled it. Now it locks it.
              - Still to check by skul: the new air outlet runs along the same sides and stays free; rain stays out. The buttons are visible, so Cam decides on the look, from skul's picture through the Coordinator. **skul: right fits, left only a flat switch, both sunk 2 to 3 mm under a closed rubber skin. Not settled until the outlet is drawn.** That a palm doesn't reach them, only a test shows.
              - Not in the chest or the desk base: the enable would need a wire of its own to the head, and there's none left (nerv).
            - **Locking is easier than enabling: one press on either button, or both at once,** at once and in hardware. It also locks by itself when the supply goes off, when the head is taken off, and after 30 minutes without interaction (next point). **A program may lock, never unlock.**
            - **Two clocks in hardware (Coordinator, 2026-12-22; nogn has it): locked after 30 minutes without interaction, with a warning a few seconds before, and after 2 hours in any case.** Neither number is calculated. **The robot's own program may not restart either clock.**
              - **No restart (Coordinator, 2026-12-22): after 30 minutes it locks, and the two buttons enable it again.** Speech, camera and app all go through the program. Chosen on purpose. A touch sensor may come later, once ring and cut-off are proven.
            - **Robot, the same two buttons, plus the start that exists anyway:** in the same order, with the motors off, then the normal start at the stop box within 2 minutes. Two places, two deliberate steps.
            - **Why no key:** a key left in the lock is the normal case. One that can't stay in would have to come out before every nod, and on the robot the stop box already is the thing a child doesn't have.
            - **Same circuit in both cases:** hardware memory on nogn's board, always starts at "locked". It's set only while the nod's supply (port 6) is dead, **under 10 V,** and used up if that supply doesn't come within 2 minutes. **It's cleared as soon as port 6 is under 30 V,** well before it's empty; the bus never goes that low in use (36 V at the least). The desk base keeps that supply off until then and switches it on right after the two buttons.
              - **How long that takes (nerv's figures, hart's sum, from 56 V, nothing measured):** without a load 100 µF of motor capacitors need about 2 s to 30 V and 5.5 s to 10 V, 300 µF about 6 and 17 s. So after switching off, up to 17 s until the buttons do anything.
              - **A neck motor turned by hand doesn't hold port 6 up (gryp): about 0.8 V per rad/s, 6 V with a quick hand,** far under the 30. It can come near the 10 V, then the buttons do nothing while somebody turns the head. A dead detector is still possible, that's why there's no new arming until the memory reads "locked". **Exactly (nerv): "locked" has to be seen at least once after port 6 last went off.** At the start itself it may already read "enabled", because the buttons are pressed before.
              - **When port 6 goes off (nerv, `FIRMWARE.md`, #50):** stop button, head stop and head taken off: at once, in hardware. Planned swap: by program. Power button held 3 s: right after "motors off" (nerv's proposal, hart agrees). **Controlled sit: it stays on, on purpose, until up to 2 minutes after.** Both port transistors shorted: stays on until the main breaker opens.
              - **So at a controlled sit the nod is locked in two separate ways (audit, 2026-12-22; one program alone isn't enough, if it hangs the nod stays on for 2 minutes).** nerv reports the start of the sit over CAN, no new wire:
                1. The head's computer and `U37` on nogn's board both hear it, and each can lock by itself. **A second chip that locks by itself is required (Coordinator).** nogn: yes, `U37` can, and nogn writes its program. **On the desk base the second lock is open,** until it's shown what `U37` listens to there.
                2. If nerv hasn't heard "nod is locked" within about 1 s, it switches port 6 off, right from the start of the sit (nerv, #50). The turn motor goes with it. **Condition: rose checks that a loose turn axis and a head held only by the ring don't upset the sit.** The ring is unproven, so nobody within reach of the head then either.
                - Stop button, head stop and the speed cut-off work all the time in between. For adults only.
            - **A shorted contact or a taped-down button is a fault and stays locked:** each has to be seen open, then closed, then open again. Closed for more than 10 s: fault. Each has its own wire, broken means locked.
            - **What it doesn't stop:** a child old enough to copy what it has seen, and a child coming in during a session. **So with children in the home the rule above stays: it isn't enabled at all.**
            - **Two switches in series in the motor's plus (audit, taken over),** each with its own way of being locked, each tested alone at every start. No single part in that path can then free the nod. The button wires and the detection of port 6 aren't shared between them without a check either.
            - **Single faults that could leave it enabled unnoticed (audit, on paper, there's no circuit yet).** Written for key and button, hart carried it over to the two buttons:

              | fault | what finds or stops it |
              |---|---|
              | a switch transistor shorted | the motor's line must read dead at every start, with each switch tested alone |
              | memory stuck at "enabled" | the same check, plus reading the memory itself |
              | **the part that notices port 6 going off is dead (the worst one):** with a cell in the head the memory never loses its supply | after every stop, no new arming until the memory has been read as "locked" |
              | port 6 doesn't really fall: capacitors or the turning motor hold it up, or the break is too short | fixed limits for voltage and time, tested with the motor being turned |
              | the 2 minute timer hangs, and a start hours later enables the nod | timer in hardware; "prepared" must read "no" at every start |
              | the button wires short to each other or to a supply | each contact has its own resistor value; a short between them reads as "both at once" and locks |
              | the line's measurement always says "dead" | it has to read "live" once enabled, or the nod goes off again |
              | light or tone dead | not dangerous alone, but nobody sees that the nod is on: both tested at every start |

            - **The lock may drop while the head is nodding (gryp):** safe for the motor, and the ring stops the head within about 5° from 110°/s.
            - Open: whether the desk base can switch that supply by itself (nogn); both port transistors shorted, only the start check and the main breaker cover that.
        - **When the deeper motor is drawn, this table is repeated with the new numbers (Coordinator),** same spots, same columns.
          - **skul's new table, by boxes, nothing measured (`head/desk/cooling/LAYOUT.md`, branch `claude/skul-cooling`):** 28 mm at the motor's edge, 25 at the cap, down to about 0 at the stem and the bars. **25 without any tolerance isn't "25 at the worst tolerance",** and at the stem and the bars the cover has to protect: at most 20 N with 2.8 Nm, and with 5.8 if the clutch is stuck. Not shown yet.
      - **The clutch isn't exact (gryp, 2026-12-22, a guess without a source): set to 1.8 Nm it slips anywhere from 1.3 to 2.5,** new, worn, cold or warm. hart's "never above 2.0" can't be promised and is withdrawn. Setting it to 1.4 would keep it under 2.0, but then it can slip at 1.0 and the head swings in a stumble.
      - **So the shape has to protect the finger, not the clutch.** Everything is judged and tested with the clutch at its highest, 2.5 Nm until it's measured (confirmed by the Coordinator), plus up to 0.3 Nm from the head's own weight: **with 2.8 Nm, 40 N are reached at 70 mm from the axis, 20 N at 140 mm.** Closer than that there's no place where a finger can be squeezed.
        - **"No place" means at least 25 mm free at the worst tolerance (audit). That still isn't enough for a child's hand:** skul lists every such spot with its gap and its distance from the axis.
        - **A stuck clutch lets the motor's 5.5 Nm through (audit).** A check at every start has to find it. **So the chin is designed against 5.5 Nm (Coordinator, audit):** a soft cover stays within 20 N in that case too.
        - **gryp's check at every start, on paper (2026-12-22):** nobody near; head slowly onto its rear hard stop, torque up in steps; it has to hold at 1.2 Nm and slip by 2.5. Failed: stored, no nodding until a person clears it. **It only sees the motor's current, so about ± 20 %:** a clutch that really slips at 3.0 can pass. It doesn't see one that sticks later, warm, or in another position. So it comes on top of the shape and doesn't replace it; a spring scale at every service is the better measurement. **Until the Coordinator decides, a stuck clutch counts as a failed point; a check at every enable, not only at the start, isn't a rule until the next point is solved (audit).**
          - **At an enable somebody's hands are right there (hart):** the person has just let go of the two buttons, and the check pushes the head backwards with up to 2.5 Nm, about 45 N at the rear gap.
          - **audit's way round it (2026-12-22, gryp checks): push hard only once the head stands at its hard stop.**
            1. The head moves back slowly at a steady speed, and stops when it suddenly takes more than 0.5 Nm extra or gets slower (gryp). **A finger then gets about 9 N at the rear gap, whatever state the ring is in.** A fixed torque limit doesn't do: moving takes up to 1.12 Nm, and with a worn ring about 22 N of that would reach the finger, about 30 without one. To be measured.
            2. The encoder at the nod axis shows whether it has reached the stop's angle. Stopped earlier: something is in the gap. Back off, locked, message.
            3. Only then does the torque go up. The head can't move further, so no gap gets smaller. The rubber in front of the stop has to be flat before that: 3° of give are another 3 mm at the rear gap.
            - **The spots near the axis have to be closed by the cover first (hart, audit, gryp):** with 0.5 Nm still 22 N at the bars and 28 at the side. Without a cover there's no check with people in reach.
            - **A program does the slow part.** If it fails, the clutch is all that's left, so "hands off" with a tone stays on top. A second, lower step in nogn's limit helps, but it limits power, not torque, so it counts only once measured on the motor (audit).
            - Only with the body upright: leaning far over takes 1.37 Nm, and a weak clutch may slip at 1.3 (gryp). The rubber has to be flat at 0.5 Nm. Against the front stop, once chin and bars are covered (audit, gryp); a face may be there, so the tone stays.
            - Good about it: with the encoder on the head's side, a slipping clutch shows directly, the motor turns and the head stands still.
          - It's short enough: about 0.5 s (gryp). At 2.5 Nm, about 52 W, the 7 W average would trip after about 1.4 s, at a low battery about 1.2.
        - A soft cover must not be pressed flat at the end of the head's travel, or the clutch's whole force comes through.
      - gryp's program that gives way to 0.8 Nm after half a second helps, but doesn't count as protection.
      - **Test:** a force gauge with a finger-sized tip, an adult's and a child's, at every place it fits in.
      - **For the cell:** a slipping clutch turns the motor's power into heat, in a new place. The motor's current limit covers it, and it goes into the heat test: clutch slipping at the limit until the temperature stands still. First figures (gryp): 1.8 W at 1 rad/s, about 7 W at a fast nod's 4 rad/s, the motor's own heat on top. The 7 W limit is on what the motor takes from its supply, so in the long run it covers both together. The test doesn't rely on the program stopping it.
- **Hot neck plate under the head (rose's question, 2026-12-22, by hand, nothing measured).** 10 mm of aluminium, shared with the shoulder motors, 45 to 55 °C while walking (rose). About 50 mm of air to the head, 100 mm down to the body pack.

  | plate | the head's cell gets warmer by | so in a 30 °C room at most | body pack warmer by |
  |---|---|---|---|
  | 55 °C | 1 to 3 K | 45 °C | under 1 K |
  | 65 °C | 2 to 6 K | 48 °C | about 1 to 2 K |
  | 81 °C | 3.5 to 10 K | **52 °C: over our warning at 50, 1 K under the cut at 53** | 1.5 to 3 K |

  - Assumed: the cell at 42 °C without the plate, the top of skul's 37 to 42; 100 to 150 cm² facing each other; 0.04 to 0.1 W/K through the neck; the head gives off 0.6 to 1.2 W/K. **The neck's figure is a guess and counts for a lot.**
  - **Limits at the plate: 55 °C for as long as you like, 65 °C in a fault.** Not "until somebody switches off": the power module switches itself off before that. **A condition (Coordinator, 2026-12-22): in hardware or in its own firmware, not through the main computer, and testable on the bench.**
    - **For the panel's sensor on the plate (kore asked, 2026-12-22): 55 °C for a minute, arms down and warning; 60 °C, controlled sit 10 s later.** In place of 65 and 70, so the robot is down before 65. Real plate temperature, so the sensor's 1.3 °C are taken off. rose expects 45 to 55 while walking, so the first one can come on a hot day; rose has to say whether the plate can meet it. **rose, 2026-12-22, a guess until the heated-box test: in a 35 °C room it can't, 50 to 60 °C, more with the arms held out.** Then the arms come down sometimes, and at 60 it sits. Accepted for the first robot, in rooms up to 30 °C, rather than a higher limit.
    - **The limits belong to the plate, not to kore's module,** because the shoulder motors heat it too. If the module moves away, they stay, and the module keeps its own cut-off. **The panel's sensor 2 stays on the plate, the panel measures it and nerv reads it** (kore, #231).
    - **Plate sensor broken or shorted (rose's idea, nerv asked, 2026-12-22):**
      - **No cell in the head:** arms down, warning, no new walk, no new arming, no sit at once. Arms down takes away the plate's main heat. **It sits after 15 minutes at the latest** (hart's figure, a guess), and at once if a blower or another chest sensor is bad too.
      - **With a cell in the head: it counts as too hot, so it sits,** as today.
  - **Requirement (Coordinator): no surface a person can reach may be hot enough to burn,** whatever the cells do. If the plate can get to 65 to 80 °C, it's covered, out of reach or held lower. For rose and skul.
  - **The chest's warm air (rose, 2026-12-22, a plan, not built or tested):** the chest sucks room air in through slots round the neck, front and sides, and lets it out low at one side, under the shoulder. **So with the blowers running the head doesn't get the chest's warm air.** Still open until those slots are drawn for the new neck and the higher plate.
    - **With the blowers dead warm air can rise at the neck.** By hand the chest settles at about 50 °C after sitting down in a 30 °C room and 55 in a 35 °C room, ± 50 % on the warming, so 60 or more is possible. The robot has to sit within a minute. **After that the head and the 48 V have to be switched off too, within about 15 minutes, not depending on the main computer (Coordinator agrees):** air of 50 °C at the head's inlet brings a cell to its cut.
    - **New, for a head with a cell: the chest's slots sit right under the head and suck.** A cold leak sinks, and the chest would pull it in, past motor, brake board and body pack. **So the test with the test gas also measures inside the chest,** blowers at full speed and off: under 1.1 % everywhere. **At "gas" the blowers don't stop by themselves (nerv):** they hang on the pack's side, and only a program could stop them through the panel's fan chip. For a head with a cell that has to work in hardware. A slow, cold leak isn't noticed anyway, so that alone isn't enough.
  - **Touching (rose, by hand):** the plate stays covered, 5 mm of foam and a small air gap. About 40 °C on top with the plate at 55, 44 at 65, in a 30 °C room; 3 K more in a 35 °C room, then slightly over 45. The module gives off under 1 W in normal use (kore, to be confirmed). If the motors alone bring the plate over 65, they get a limit of their own, nerv lowers the arms first.
  - **Chest blowers dead: the head may breathe up to about 65 °C for up to 15 minutes (rose, 2026-12-22). Is the cell all right switched off?** By hand, nothing measured. **Assumed:** cell, steel and gas way take about 140 J/K, and still air passes about 0.12 W/K, so it follows in about 20 minutes. From 45 °C it gets to about 56, from 50 to about 58. A cell without its steel follows faster.
    - **No fire risk by published figures:** LFP cells of this size opened at 157 to 168 °C [3]. **But it's over our 53 °C and over the sheet's 55 for use, so it isn't allowed as a normal case:** the maker's limit for storage still has to be checked against it, and it ages the cell.
    - **Conditions:** the head goes off as soon as the robot sits, not after 15 minutes. Its cell neither charges nor discharges then: our cut at 53 °C stays as it is. Charging only under 45 °C again. The pack stores that it was over 55 °C, and after that the cell is checked before the next use.
    - **Without a cell none of this counts,** and the first heads have none. The heated-box test measures it with a dummy cell.
  - **The head's own inlet:** skul's candidate is slots in the head's underside, facing down, under the chin and beside the neck, about 47 mm above the chest. **For a head with a cell the rule above stays: not on the same side face as the gas opening, nor straight above or below it.** The test gas decides, warm and cold.
  - **Not in these figures:** hot air from the plate or the chest blowers that the head sucks in at the neck, and rooms over 30 °C, which add their part one to one. The body pack's column is only what the plate radiates, not the chest's air.
  - Test: plate held at 55 and at 65 °C until the temperature stands still, with a dummy cell in the head.
- **Motor inside the neck post instead (skul's idea, 2026-12-22): the same rules.** Current limit, switch at the winding and gas test at that spot stay, because the air inlet beside it can pull gas down there. The floor stays as well, for the fan. What gets easier is the heat: 52 to 64 mm and a floor in between. The hour at 100 °C is still done once. **New there: people touch the post.** The switch then has to act early enough for skul's 45 °C touch limit, or the post is insulated. **The switch can't guarantee the surface (audit): motor at its current limit in the warmest allowed room until the temperature stands still, post under 45 °C.** On the desk both have to work without nerv.
- **Where the pack's leads leave the steel tray (skul asked, 2026-12-22):**
  - **Best from our boards' own compartment,** which the inner wall closes off from the tunnel, not from the tunnel itself. Upper back wall: yes. Not opposite a cell's end, not beside an opening.
  - **Plus, minus and the thin wires each through its own hole.** Plus and minus never share a gland: a burnt one would short the pack.
  - Metal gland with mineral packing and an insulating lining of ceramic or mica that stays when the wire's insulation has burnt off. The wire is held on both sides, so nothing rubs after a fall.
  - **The same for the cells' wires through the inner wall to our board.** They're the worse ones: nothing before the board has a fuse. As short as possible.
  - The glands are in the hot test, the cold gas test and the drop test. Pass: tight, and no contact between wire and steel.
  - **The clamp sits on the wire beside the ceramic, not on it,** or it cracks in a fall. Mica or a glass sleeve as a second layer (audit).
  - **The inner wall's glands are tested alone as well.** If they leak, the gas is at our boards.
  - **Each thin cell wire gets a small fuse or fusible link at the cell, before the wall.** Whether one fits into the main current too is open.
  - After the hot test: wire to steel over 1 MΩ at 100 V, with the 100 kΩ taken off. *(audit's proposal.)*
  - **Air inlet at the neck, facing down: allowed if the same test passes.** There's no distance that's safe by itself. The gas opening points backwards with a lip, never down.
- **Cover over the gas opening, 2026-12-22, by hand. skul takes it as the basis; Cam hasn't picked a look, nothing is drawn:**
  - **Free area 14 cm² per side,** counted with the cover open and any bars taken off. For example 38 × 38 mm, centred on the cells. **Never under 7:** that covers a cell that empties three times faster than assumed, at 700 °C and 0.1 bar. Anything under 14 needs the Coordinator's yes.
  - **First check against a rough sketch of the mini (skul):** a hole of 42.2 mm fits outside, and that's exactly 14.0 cm² with nothing in it. So the finger bars go into the end of the tunnel (about 16 cm² there, 14.4 with two bars of 2 mm), steel edge, mica and hinge beside the hole, and the cover gets about 45 mm. The tunnel's end has to widen about 5 mm downwards.
  - In front of the cell ends 8 mm free, 6 at the tightest point: that leaves one cell 3.6 cm² round its end, 2.3 are needed in the bad case. Whether the cover clears shoulder and arm at 45° isn't checked.
  - **Opens by itself at 0.02 bar at most.** On 14 cm² that's 2.8 N in the middle, or 1.4 N at the free edge, about 140 g. Kitchen scale is enough to check it.
  - Hinge at the front edge, so the gas goes backwards. At least 45° at the first push. Held on a tether, 10 g at most, no motor or latch with power.
  - Gap of about 0.5 mm all round, no glue, paint or tape across it. Not airtight: a slow leak may get out.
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

**New load figures from nogn (2026-12-22, estimates): own 20 W mode as the plan, NVIDIA's 25 W mode as the fallback. 40 W is out.** 47 W stays the plan's highest, so the table above holds. **Fallback, 52 W:** about 9 minutes new and 6 aged to 20 %, cell heat 2.4 / 5.4 W, warming about 12 / 18 K, all [C], scaled. **Resistance:** 8.1 V at 6.4 A allows about 230 mΩ at half charge and about 215 at 20 %; the aged pack has 180, warm. In the cold it isn't met, as before. 70 W and 8.6 A stay the worst case until the bench has shown that the module limits itself.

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
- **`Q1`'s driver alone:** drawn on 2026-12-22, a second gate check like `Q2`'s, about 10 ms by hand (`PROTECTION_REVIEW.md` in #36). Not simulated, not audited.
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

## 6b. One head for robot and desk, carried by hand

**Cam, 2026-12-22 (from skul): one head, always with its battery. It's swapped between robots while it stays on, and stands on a desk for hours, charging, beside people.** On paper, by hand, nothing measured. All of this is hart's proposal, audit hasn't read it. **The Coordinator takes 6b's four additions as fixed once audit has read it: the base's hardware cut, the head's own alarm, the drop test, the rules for swapping. Charging with nobody there or overnight: no, Cam decides separately after the gas test.** **audit has read it (2026-12-22): the leads and the motor in the neck post are agreed on paper with additions. 6b isn't, until the cut within 1 s works in the hand, the lock after "gas" travels with the head, and the gas question is decided.** **The Coordinator has accepted audit's changes as a minimum, not a release. Nothing here lifts the ban.** The base's circuit belongs to nogn.

**The rules so far don't cover this.** They assume a robot with nerv, which cuts the 48 V and gives the alarm, and nobody close by. **Until the full gas test has passed with this head, nothing changes: no cells in a head near people, not carried, not on a desk, no charging indoors with nobody there** (`GAS_TEST.md` in #36).

**1. Gas near a face**
- **The openings are at ear height, and at a desk a face is less than a metre away.** Hot gas goes backwards, but the poisonous part spreads in the room. No opening solves that.
- **Too low, corrected 2026-12-22: a newer study burnt what's almost certainly our own cell and got 34 mg/Wh when full, up to 81 at other charges [21], [22]. So 123 to 294 mg per cell, not 87 to 189.** The table below still has the older figures; 6h and 6i have the new ones.
- **HF, from the paper itself (2026-12-22)** [6]. It's scaled by energy, mg per Wh. **The 200 came from pouch cells. The two kinds of round LFP cells gave 24 and 52 when full,** one test each, larger cells than ours (about 10 and 26 Wh). A third value of 12 at half charge was too low by the paper's own note.

  | | HF | closed room, 30 m³ | small room, 10 m³ | the first 1 m³ around the head |
  |---|---|---|---|---|
  | **one cell, 3.63 Wh** | 87 to 189 mg | 3 to 6 mg/m³ | 9 to 19 | 87 to 189 |
  | **all three, 10.9 Wh** | 260 to 570 mg | 9 to 19 | 26 to 57 | 260 to 570 |
  | one cell, cautious: 100 mg/Wh (audit) | 363 mg | 12 | 36 | 363 |
  | limits [7], [12] | | **US 5 for 15 min, about 25 immediately dangerous. UK 2.5 for 15 min, 1.5 for 8 hours** | | |

  - **Assumptions:** all the HF comes at once and mixes evenly; no air change; nothing sticks to walls. With the air changed twice an hour the 15-minute average is about a fifth lower, at half a change hardly at all. The 1 m³ is a guess for a face at about half a metre, for the first moments. Nobody has measured it.
  - **What it doesn't say:** the paper burnt the cells over a propane flame. **How much comes without a fire isn't known, and it may not be less:** a review says that a more complete fire can use up HF [2]. **My earlier "without a fire probably less" was wrong.** (audit: that's a theory there, so "not known".) Two single tests aren't a range: the review's median for all LFP cells is 52 full and 102 empty.
  - **HF isn't all.** The same review names a study in which one 18650 of any kind spoils 100 to 400 m³ of air, LFP about 300, with solvents, CO and the rest counted [2]. CO alone is small here: about 70 mg per cell by its median.
  - **So: one cell in a normal room is around the 15-minute limit, all three or a small room are over it, and right at the head it can be immediately dangerous.** Leaving the room at once is what helps.
  - **So I expect it to fail its own pass mark (audit, I agree).** 5 mg/m³ in 30 m³ is 150 mg in all, in the first cubic metre it's 5 mg. One cell gives at least 87 by the figures above. No battery that can run the head is small enough for that. **So either a filter or duct that catches about 95 % is part of the design from the start, or there are no cells beside people.** A filter isn't known to work here (6c).
- **The gas test for this head also measures at a seated person's face,** 0.5 m in front, beside, behind and above, sitting and standing height. Closed room of a stated size, no ventilation, fan on and off, with and without the spark. **Pass:**
  - **HF, the mark (Coordinator, 2026-12-22):**
    > Adults: at most 5 mg/m³ HF at the face, no flame or jet to the front. Source: NIOSH pocket guide, 15-minute ceiling, 6 ppm (5 mg/m³), read 2026-12-22 [7]. Anywhere with children: 1.5 mg/m³ over 15 minutes. The mark isn't moved to make a test pass.

    **Never over 5 at the face, not even for a moment, also where children are (Coordinator, 2026-12-22). This is our own mark, stricter than its source on purpose.** The source allows 5 over 15 minutes. **That's no reason to loosen ours:**
    - The source's figure is for healthy adults at work who know the risk and can leave. A person next to the robot is not that.
    - A cell vents within seconds. An average over 15 minutes would hide exactly the peak that matters.

    The earlier "never over 25" is withdrawn: 30 ppm, about 25 mg/m³, is NIOSH's "immediately dangerous" level.
  - On the 1.5: the review [2] calls 1.5 the UK's short limit. In the UK's own list it's the one for 8 hours, the short one is 2.5 [12]. So the pass mark is stricter than both, which is right for people who aren't workers.
  - **CO never over 200 ppm (229 mg/m³)** [8].
  - The other poisonous gases are measured as well, limits to be set with the lab.
  - These limits are for healthy workers. For children and visitors somebody has to set stricter ones.
  - HF sticks to hoses and walls, so the lab needs a method made for it, with gas-washing bottles as a second one.
  - If it fails, "next to people" is off with these cells.
- **What people have to know:** alarm or smell means put it down, leave, close the door, air the room from outside, don't touch it. Never carry it out. **Call the fire brigade.** Whoever breathed it or touched residue: rinse with water, see a doctor, also without symptoms. Nobody goes back in just to open a window.

**2. Alarm and cut-off without nerv**
- **On the desk the base has to do nerv's part, in hardware:** 48 V off when `SEAT1` goes to ground, stays off until a person clears it, and the cut within 1 s for a part that burns through.
- **Not solved, the most important one (audit): in the hand the pack itself is the source.** A part on nogn's board that burns with 5 to 7 A is under our 8 A trip, and neither nerv nor the base can cut it. **The path that cuts within 1 s has to open our two switches too, in hardware, with nothing on the neck.** hart's proposal: a line from nogn's board that has to be held up for our switches to stay closed, and heat sensors beside `Q1`, `Q2`, `Q44` and any other part that can burn from the pack's side let it go. A broken wire means off. nogn has to say which parts those are.
- **The lock after "gas" or a burnt part travels with the head (audit).** Today it sits in nerv, so another robot would start it again. It's stored in the pack, blocks its switches, and nerv and the base refuse such a head until a person has cleared it.
- **In the hand nobody warns today:** at "gas" the head goes dark and silent. **New: a beeper and a light in the head that run without the computer,** on our side of the wall, never where gas can reach. Fed from in front of our switches or from a small store of its own, a piezo without contacts, tested at each start, and it also beeps for "dead".
- **The alarm doesn't count as protection for hours beside people:** a slow, cold leak gives none. Only the gas test counts.
- **The base's circuit belongs to nogn (Coordinator), reviewed like every board.** Contacts dead without a head on it, an overvoltage cut that survives one fault, and a broken `SEAT1` wire is found each time a head is put on.
- An opening at the back blows hot gas at whatever is behind the desk: the base keeps a distance to walls and curtains, or the gas goes upwards (audit).
- **Off the neck the head's contacts have to be dead,** also with the pack on (nogn, gryp to show).

**3. Openings and hands**
- **The places to hold it are away from both openings,** and the shape shows that. A hand over an opening gets 450 °C.
- **No gas opening behind a side cover, not even as a second one (Coordinator, 2026-12-22): it would blow into a hand.** **skul's proposal: two in the middle of the back, one high on the slope to the crown, one low under the edge.** Agreed as a direction, nothing drawn. **Conditions:**
  - Every cell's end reaches both, each has the full area and its own flap, with that area all the way, and under 0.2 bar. The test includes one of them covered.
  - **In every position on a flat table at least one stays free.** For an opening of 7 cm² 15 mm in front of it are enough, if it's open all round: that's twice its area.
  - **No hand covers both at once.** skul shows it with the size of a large hand.
  - A soft surface closes any opening: never lay it on a bed or sofa while it's on.
  - Its way is separate from the fan's air, by a tight wall.
- The gas test includes one run on its back on a table.

**4. A drop from the hand**
- **Standards drop portable things under 7 kg three times from 1.0 m onto a hard floor** (from summaries, not read in the standards). **Our test: 1.5 m onto concrete, because it's carried at chest height,** at least six drops: both openings, face, back, crown, neck. With dummy cells first.
- **Pass:** tunnel and floor tight (test gas again), no cell touches steel, no lead loose, both flaps open, no 48 V part nearer to the steel. **Then the same drops with real, full cells, in the lab. Once cold and once warm, all six on the same head, and the gas test on that dropped head (audit).**
- **After any real drop:** off, off the neck, not charged and not used until the service is done. **For 24 h outdoors or in a fire-proof place without people** (audit; an hour was too short, a damaged cell can react much later), then each cell's voltage twice, a day apart. A judgement. On stone indoors doesn't help against the gas.
- **A head that's on should notice a drop itself:** free fall over 0.3 s, so about 0.45 m (nogn's `U701`; today it only reports to the computer). One that's off doesn't. **If nobody can say, it counts.** A hard knock counts too, because free fall misses a robot that tips over. **A shock sticker inside the head** works when it's off as well, and service reads it (audit).

**5. Charging beside people for hours**
- Same limits as on the robot: over the neck only, so the base makes the neck's 48 V from USB-C. 0.7 A, 45 °C, audit's signature first.
- The base limits its own current in hardware. Its power supply's faults may not get past it to the neck.
- **While people sleep or nobody is there: not until the full gas test has passed, and then it's the Coordinator's decision.**

**6. Swapping while it's on**
- Only while the robot sits and its legs are off. Not under 20 % charge, and with the computer slowed down: about 10 minutes at 47 W, 17 at 30 W, new cells.
- Service, starts and drops belong to the head and go with it, whatever robot it's on.
- Charging has stopped and nogn's load on the 48 V is off before the power contacts part.
- **Bag, cupboard, blanket, hot car: only switched off, never charging, openings never covered.**
- In the hand the nod motor has no power: skul checks that the head can't flop and pinch fingers.

**7. The neck breaks on purpose in a hard fall (gryp, 2026-12-22, on paper)**
- A part below the neck's bearing gives way at 20 to 25 Nm, a catch holds the head, about 11° leaning in a free fall, with the joint open by about 11 mm on one side (gryp's third figure, it can still change). The joint is in the torso, so lock and turn motor lean along. **It counts as a crash:** no use and no charging, 24 h as above, then service, also if everything still works. By rose's sum the pack sees 100 g or more.
- **From how many g it counts as damaged: 50 g for about 10 ms or longer** *(proposed)*. That's a stop from about 3 m/s, a fall from about half a metre. **There's no published limit for a pack like this;** it's meant to catch a drop from the hand and not every knock on a table. A sticker for 50 g that can be seen from outside. **A broken or bent joint always counts, whatever the sticker says:** at its 80 Nm limit the ring gives only about 54 g at the head (gryp). The sticker sits in the head near the store.
- The head's own tunnel sits above the joint and moves with the head. Its opening has to stay free with the head leaning to any side, 30 mm.
- At the torso: 10 mm free all round the joint and everything hanging below it, counted from the leaning position. **That's towards the battery and its shield.** Towards a shoulder motor's case 5 mm to the ring that stays put are enough, if 3 mm are left in the worst position and no wire runs through the gap. It's about the body's pack, so capacitors in the head don't change it. It never touches the shield over the body pack and never comes into the 20.5 mm above it.
- 48 V goes off, but the head runs on from its pack. No wire in the neck may carry the pack's voltage.

## 6c. Less risk: what would help, and how small the pack can get

Asked by the Coordinator, 2026-12-22. On paper, no redesign, no cell chosen, no maker asked. HF for one cell and for all, with the 24 to 52 mg/Wh from 6b.

| way | HF, one cell | HF, whole pack | what it costs | worth it? |
|---|---|---|---|---|
| today: 3 × 3.63 Wh, 10.9 Wh | 87 to 189 mg | 260 to 570 mg | – | – |
| **A. one of today's cells, 3.6 Wh** | 87 to 189 mg | **the same: there's no second cell to follow** | new converter, protection and charger. **Not enough for 36 to 47 W once it's aged,** see 6d | **only if the head goes down to about 18 W** |
| **B. three small LFP cells, about 1.2 to 1.9 Wh each** | 29 to 99 mg | 86 to 300 mg | same circuit idea, new limits. They have to give 5 to 6 A, about 10 to 15 times their capacity per hour. Not searched whether such a cell exists | good, if there's a cell |
| C. another cell with published gas data | unknown | unknown | one 1.5 Ah 18650 LFP has its gas published [3], no HF figure found | gives a better number, not less gas |
| D. filter in the tunnel | less, unknown | less, unknown | the gas passes a 2 cm thick bed in about 6 ms, at 450 °C, and the bed must not hold up the pressure. It would clog the way out that everything else rests on. Doesn't hold CO | **not to count on** without a test of its own |
| E. capacitors instead of cells | no such figure looked up | – | by a typical size, not looked up: about 60 g for 0.25 Wh usable, so only with the computer asleep. Some have a poisonous solvent too. Cam decided against them | only for about a minute, or asleep |
| F. no battery for the swap: a supply lead plugged in before the head is lifted | none | none | not what Cam wants, and no reserve if the neck's supply fails while walking | the only one without gas |

**How many Wh the head needs for a swap**

Nominal = (power × time + 1 Wh for a sit and clean shutdown, nogn's figure) ÷ 0.8 for an aged pack. Room temperature. Loads are nogn's estimates at the pack, nothing measured. The converter in A takes about 10 % more. **Too low (audit): the voltage lost inside the pack isn't in it. With today's resistances about 10 % more: 4.7 Wh instead of 4.2.**

| load | 1 min | 3 min | 5 min | 10 min |
|---|---|---|---|---|
| 47 W, 20 W mode with everything on | 2.2 | **4.2** | 6.1 | 11 |
| 36 W, speakers and microphones off | 2.0 | **3.5** | 5.0 | 8.8 |
| 5 W, computer asleep (a guess, nobody has measured it) | 1.4 | 1.6 | 1.8 | 2.3 |

- **So about 3.5 to 4 Wh for 3 minutes, 5 to 6 Wh for 5.** A third to a half of today's 10.9. **That's only the energy. The power asks for more, see 6d.**
- **A single cell: my first "2 minutes at 47 W, aged" was wrong.** It has the energy, but aged it can't give the power at all (6d).
- **The reserve of 1 Wh stays in every version:** the robot has to be able to sit down when the neck's supply fails.
- Not covered: cold cells, peaks of 70 W in the 40 W mode. That mode would be blocked on battery.
- **A smaller pack doesn't make it safe near people.** Right in front of the head even one small cell can go over the limit for a short time. The full gas test stays, it only gets easier to pass.
- **Which one: 6d.** Nothing on today's LFP plan gets drawn before Cam has decided.

**Gas opening for a smaller pack:** 6d. It's 7 cm² for a single cell, not 14.

## 6d. One of today's cells or three small ones?

**Continued in 6h, with Cam's decision for a battery and with real small cells.**

Asked by the Coordinator, 2026-12-22, together with skul. By hand with a small step model, nothing measured. **Assumed:** 26 mΩ per cell after minutes, new; double when aged, with 80 % of the capacity; at 10 °C three times and at 0 °C six times the *new* value, with 80 and 75 % of the capacity (guesses, no sheet has cold curves). **Corrected 2026-12-22: it said "the aged value" here, so the cold rows are better than I claimed. For an aged cell in the cold they're too good**; converter 90 %; the cell heats without any cooling, from 35 °C (25 °C room) or 40 °C (30 °C room), off at 53 °C; under 2.5 V counts as empty; 1 Wh kept back. **The small cells are assumed to be as good as today's for their size. Usually small ones are worse, and none has been looked for.**

**What limits it is power, not energy.** 47 W out of one cell are about 19 A, and that heats a new one by about 15 K a minute.

| minutes until heat, voltage or the 1 Wh stops it | **one of today's, 3.6 Wh** | three of 1.2 Wh, 3.6 in all | three of 1.9 Wh, 5.7 in all | today's three, 10.9 |
|---|---|---|---|---|
| 47 W, new | 1 | 1 to 1.5 | 3 to 4.5 | 12 |
| **47 W, aged** | **not at all** | **not at all** | 1 to 2 | 6 to 8 |
| 36 W, new | 1.5 to 2.5 | 2 to 3 | 6 to 7 | 15 |
| **36 W, aged** | **not at all** | 1 | 2.5 to 3.5 | 10 to 12 |
| 25 W, aged | 1.5 to 2 | 2 to 3 | 6 to 7 | 17 |
| **18 W, aged** (lowest step with cameras, planned) | **3.5 to 4** | 4 to 5 | 11 | 24 |
| 18 W, aged, 10 °C | 4 | 5 | 10 | 24 |
| 18 W, aged, 0 °C | not at all | not at all | 8 | 21 |
| 11 W, aged | 7 | 9 | 18 | 40 |

**Gas**

| | **one of today's** | three of 1.2 Wh | three of 1.9 Wh |
|---|---|---|---|
| everything that can follow | **1.5 l** | 1.5 l | 2.4 l |
| HF, 24 to 52 mg/Wh | **87 to 189 mg** | 86 to 187 mg | 137 to 296 mg |
| a second cell can follow | **no** | yes, barriers and gaps needed | yes |
| free opening, planned | **7 cm²** | 5 cm² | 7 cm² |
| tunnel | one cell, 8 mm in front of each end, both ways lead to the one opening, 7 cm² all along | three cells, six ends, steel or mineral between them | the same, larger |

- **The 14 cm² are too much for a single cell; 7 are right, as a plan.** By hand 1.7 cm² for 1.5 l in 0.3 s with twice the average as peak, at 450 °C and 0.1 bar. Emptying three times faster at 700 °C takes 6. The rest of the 14 was for a second cell at the same time, and there is none. **Never under 7.** One small cell of 1.9 Wh takes about 3 in the same bad case, two at once about 6.5, so the small ones don't need less. **audit agrees on paper:** gas alone needs 1.8 cm², 6.4 in the bad case. With about 5 g of electrolyte vapour on top *(a guess)* it's 5 and 4 cm² normally, 18 and 13 in the bad case, at 0.1 and 0.2 bar. So 7 is the smallest size to plan with. **The flap must be fully open within 15 mm of travel, counted with the head's own weight on it.**
- **The 7 only become final when the flow from a single cell has been measured** (gas test, step A). Until then keep the space for 14. The cell is weighed before and after, that gives the vapour.

**What the single cell needs (none of it drawn)**
- **A converter from 2.5 to 3.6 V up to about 10 V** at nogn's contact, about 8 to 10 A from the cell for 18 to 25 W. Its own limit in hardware at about 25 W. No single broken part may put more than 15 V on nogn's contact, or the cell on a short without a fuse.
- **New protection.** Today's AFE and backup chip are made for at least three cells in series, so both go: a one-cell protection chip, and a second independent one for overcharge. A fuse right at the cell, about 25 A.
- **A new charger setting.** nogn's charger makes 10.65 V for three cells. **On one cell that would be a severe overcharge,** so the old and new head parts may not fit together mechanically either. 3.55 V, about 0.7 A.
- Our processor and gate drive need a supply of their own that works from 2.5 V.
- By far most of the present board, its firmware and its tests start again.
- **What stays:** steel tray, wall towards nogn's parts, floor over fan and motor, hot test, cold gas test, drop test, HF and CO at the face. **What goes:** barriers between cells, and "does the next cell follow" in the gas test. So fewer cells are burnt per run.

**What decides between them**
1. **Can the whole head go down to 18 W for the swap?** nogn plans such a step and hasn't measured it. If not, the single cell is out.
2. **What happens when the neck's supply fails while walking?** The head then takes up to 47 W for up to 3 s until it slows down, and 36 W while the robot sits down. **An aged single cell can't give either: the head goes dark at once.** Three of 1.9 Wh can, for a minute or two. So with a single cell the robot has to sit down without the head, in every situation. nerv does that only from some positions today (`SERVICE.md`), **otherwise it falls.** A cut to 18 W in hardware within milliseconds would solve it too.
3. **Under 10 °C** neither is ready to take over.

**If it's cells at all, hart and skul both pick one of today's cells, because it's the least gas and no cell can follow, but only if points 1 and 2 are solved. If one of them can't be: three small cells of about 1.9 Wh, with half as much gas again.** Neither makes the head safe near people by itself.

## 6e. Capacitors, one LFP cell, or a supply lead?

Asked by the Coordinator, 2026-12-22. **This comes before 6d.** By hand with a small model, nothing measured, nothing chosen or asked for.

**Taken as the example: Maxwell BCAP0100 P270 S19** [9]. 100 F, 2.7 V, 22 × 46 mm, 21.1 g, 12 mΩ at most. End of its life by the sheet: 80 F and 24 mΩ. Charged to 2.5 V each, not 2.7, because heat and voltage age them: 1,500 h at 2.7 V and 65 °C, 1,000 h at 2.3 V and 85 °C. **In a head at 40 °C I'd expect about two years, at 50 °C one** (6f). Converter 90 %. Kept back: 470 J for a clean shutdown (13 s at 36 W).

| | 6 pieces, 127 g | **8 pieces, 169 g** | 12 pieces, 253 g |
|---|---|---|---|
| stored, new / aged, at 2.5 V | 1,880 / 1,500 J | 2,500 / 2,000 J | 3,750 / 3,000 J |
| given out, aged, 5 W | 1,180 J | 1,560 J | 2,380 J |
| asleep, 5 W, new / aged, **without going to sleep and waking** | 3.4 / 2.4 min | **5.0 / 3.6 min** | 8.4 / 6.4 min |
| awake, 18 W, aged | 37 s | 58 s | 1.7 min |
| awake, 25 W, aged | 25 s | 40 s | 73 s |
| awake, 47 W, aged | 12 s | 20 s | 37 s |
| space as boxes | 134 cm³ | 178 cm³ | 267 cm³ |

**For planning a swap use the times in 6f, part 5: about 2 minutes aged, not 3.6.** This table lets the converter run down to 5 V for six and twelve, and 3.5 V for eight.

The Coordinator's 2,200 J for six are right for new ones at 2.7 V. Aged and at 2.5 V about half of that comes out.

- **Power is no problem,** unlike with one LFP cell, and neither is cold: made for -40 °C. The sheet has no cold curve, so check it.
- **If the neck's supply fails while walking,** the head needs about 970 J: 3 s at 47 W, 10 s to sit, 13 s to shut down. **Six aged ones aren't enough** as three pairs: about 850 J when the converter stops at 4 V. **Eight give 1,380 J, about 40 % over what's needed.**
- **Needs:** a converter that takes 10 V down to about 4 V, eight as 4 in series and 2 in parallel. How low it still works decides how much comes out: stopping at 4.0 instead of 3.5 V costs about 4 %. A charger with a current limit: 1 A fills them in about 4 to 6 minutes. Balancing for each pair. **Two independent overvoltage cut-offs, because overcharging is what makes them burst** (audit's conditions):
  - Each opens **its own switch in the charging line,** two in series, neither part of the charger. Asking the charger to stop isn't enough.
  - Each watches every pair, not only the sum. With one pair shorted, the full charging voltage puts 3.3 V on each of the other three, after about 170 s at 1 A, and the sum looks normal. **A pair 0.3 V below the others blocks charging** *(proposed)*.
  - Nothing shared: reference, divider, supply, sense wires. A broken sense wire trips. No supply: no charging. They're fed from the neck's side, because an empty block can't.
  - The later one trips below the sheet's surge voltage, with all tolerances. A resistor or fuse at each sense wire, right at the can. Both switches tested one by one at every start.
  - **A fuse right at the block,** new ones give about 400 A into a short. The heartbeat, over-discharge limits and charging temperatures of the battery go.
- **They can be emptied to 0 V** for service, shipping or a robot that's put away. A battery can't.

**What they give off when they fail**
- **They hold no fuel that keeps a failure going by itself.** One full piece holds 365 J. A short inside warms it by about 10 K, about 18 K when its partner in parallel empties into it too. **Not by its own energy, but with the charger running it can, so each pair is watched. A test has to show the rest:** a nail or crush test on a full piece in the real block. If all eight emptied into one, it would warm by about 72 K, from 40 to 112 °C. Acetonitrile boils at 82 °C. **An LFP cell holds 13,000 J and adds its own chemistry.**
- **They still can burst and burn.** Oxford overheated and overcharged small ones: vents opened or cans burst near 200 °C, **and in 40 % and 62 % of the tests the vent didn't open** [10]. It takes overcharging or strong heat from outside.
- **The liquid is acetonitrile with a fluorine salt:** 10 to 20 % and 5 to 15 % of the weight by the maker's safety sheet [11]. So 2 to 4 g of acetonitrile per piece.
  - All of it in the air of 30 m³: 70 to 140 mg/m³. The UK limit for 15 minutes is 102 [12]. **Near the head it's over that at once.** In 10 m³ one piece gives 210 to 420, against 230 for "immediately dangerous" (NIOSH, by audit from a search). **So one burst can probably fails the test at the face, even without HF. The case for capacitors isn't that the vapour is harmless, it's that no single fault makes one burst, and that has to be shown.** Pass mark: 102 mg/m³ over 15 minutes, never over 230.
  - **It burns, and it's heavier than air** (1.4 times): 1.3 to 2.5 l of vapour per piece, enough to make 42 to 84 l of air burnable. For the gas of one LFP cell it's 33 l. It sinks, towards fan and nod motor, and it can leak without any fault or alarm. **So no spark and no fan where it can reach, and the way out has to work downwards too.**
  - **Poisoning can start hours later,** because the body turns it into cyanide slowly: about 2 to 13 h in published cases [15]. **Whoever has breathed it sees a doctor, also without symptoms.**
  - In a fire also hydrogen cyanide and HF. Only traces of cyanide were found in tests [10]. **Nobody seems to have measured the HF. By the salt alone up to 0.4 to 1.2 g per piece would be possible if all of it turned to HF, so it isn't "no HF".** That's 13 to 39 mg/m³ in 30 m³, more than was measured on LFP cells.
- Capacitors with another liquid exist, I believe, but I've found no sheet that says so.

| | **8 capacitors** | one LFP cell | supply lead, plugged in before lifting |
|---|---|---|---|
| on during a swap, aged | asleep 3.6 min; awake under 1 min | 18 W about 4 min, 25 W about 2; 36 W and more: no | as long as you like, awake |
| neck's supply fails while walking | **enough for a sit and shutdown** | **no, dark at once** when aged | no, dark at once |
| 0 °C | yes, to be checked | no | yes |
| can one fail by itself? | it can leak. **Bursting takes overcharging or about 200 °C** | **yes, also from a fault inside** | – |
| worst case beside a person | one piece: 2 to 4 g of poisonous, burning vapour; HF in a fire not measured | 1.5 l of gas at about 450 °C, 87 to 189 mg HF measured on similar cells | nothing from the lead |
| does the next one follow? | unlikely by hand, to be tested; in a fire, yes | no second one | – |
| gas opening, tunnel, hot wall | a way out for vapour, size open. No 450 °C jet by itself, so probably less wall | all of it, 7 cm² | none |
| weight and space without circuit | 169 g, 178 cm³ | 40 g, about 25 cm³ | plug and lead |
| circuit | converter, charger, balancing, 2 cut-offs | converter, charger, 2 protections, firmware | a second supply input that takes over without a gap |
| catch | wears out in a warm head. Computer has to sleep | power, cold, gas test at the face probably fails | somebody has to plug it in. It hangs on the head while it's carried. Not a power bank: that's a battery again |

**hart's recommendation: eight capacitors, with the computer asleep during the swap.** They get rid of the cell that can go off by itself, and they carry the robot through a failed neck supply, which one LFP cell can't. **If the head has to stay awake for minutes, add the lead, not more cells.**
- **nogn plans with 5 W asleep for the whole head, 3.5 to 7. An estimate, not measured,** and nobody has shown that it wakes reliably. The size isn't fixed before that's measured (nogn's bench row 130).
- **It isn't "harmless".** Before they sit beside people: overcharge, overheat and drop tests with the real build, vapour, cyanide and HF measured at the face. **Without a fire I expect that to be easier to pass than with LFP, but nobody has shown it. With a fire I can't say,** because the HF isn't measured.
- Cam decided against capacitors before, for a head that had to run for ten minutes. This is for another job.

## 6f. If it's capacitors: what that means

**Plan on paper since 2026-12-22 (Coordinator), Cam has the question. Cells are parked: 6c, 6d, tunnel and gas opening rest until Cam has answered. The first heads run without any store. No capacitors in a head near people before their own overcharge, heat and drop tests have passed.**

**audit, 2026-12-22: 6d agreed on paper, 6e agreed as a direction.** Before anything is chosen: the watts asleep measured, cut-offs for each pair, another liquid looked for. The ban beside people stays, for capacitors too, until the tests with the real build have passed. **6f agreed as a plan on paper too, with the changes that are now in the text. No signature for people nearby.**

**Eight don't fit in the mini's head (skul, 2026-12-22): see 6g for what does.** Parts 1 to 6 are worked out for eight and stay as the reference.

**1. Wear in a warm head**
- **The maker's curve is for its large cells, not for ours:** at 65 °C they lose 15 % in 5,500 h at 2.5 V and about 28 % at 2.7 V, and every 10 °C less doubles the time [13]. Read off that curve, 20 % are lost after about 7,700 h at 2.5 V and 3,900 h at 2.7 V.
- **Ours is given 1,500 h at 2.7 V and 65 °C [9], so about 0.4 of that.** Scaled, always charged to 2.5 V:

  | in the head | 40 °C | 50 °C | 55 °C | 60 °C |
  |---|---|---|---|---|
  | **until 20 % are lost** | about 1.9 years | **1 year** | 8 months | 6 months |

  An estimate from two sheets. The maker gives no figure for this can at 2.5 V. **Plan with 9 months at 50 °C** (audit: 0.8 to 1.8 years there, depending on which points of the sheet you use), 5 to 6 months at 60 °C. Twice the resistance also ends the life, and the curve doesn't show that. The measurement at each start decides.
- **What helps:** the coolest place in the head, not over the computer, and less voltage while nothing is planned (part 5).
- **Noticing it:** at each start the board takes a known current for a few seconds and reads the voltage: the jump gives the resistance, the slope the capacitance, the temperature is read with it. **From that it works out how long it could sleep, and refuses a swap or a walk if it's too short.** Under 80 % or over twice the resistance: "swap at service". Each pair in series is compared, one that's off by more than 10 % counts as failed *(proposed)*.
- **A module of its own, swapped at service from outside,** behind a screwed cover: all eight at once, never single ones, because a new one between old ones changes the voltages. It's emptied to 0 V first, and a light or a meter pad shows that. Its contacts are covered. skul and nogn to say whether that fits.

**2. Without acetonitrile**
- **Propylene carbonate: about 30 % less energy for the same farads (2.1 instead of 2.5 V), clearly more resistance in the cold, boils far higher, so hardly any vapour. It still burns, and the salt still has fluorine: HF stays possible.** The only one found with a sheet is KYOCERA AVX's flat SCP series, 3.5 to 15 F [14]. Eight of our cans would take about 75 of the 15 F pieces. **So today no real alternative,** unless somebody has a round one with 50 F or more. **Nesscap's round 2.3 V series (20 to 220 F, catalogue of 2011) isn't one either:** by a search summary it holds propylene carbonate *and* acetonitrile. The catalogue itself isn't read. No maker asked.

**3. Space for skul.** Can: 22 × 46 mm, up to 23 × 47 with tolerance. By boxes, 1 mm between the cans, without board, holder and walls.

| | size | |
|---|---|---|
| one block, 2 × 4 standing | 47 × 95 × 47 mm | |
| one row of eight | 23 × 191 × 47 mm | hardly |
| **two groups of four** | 47 × 47 × 47 mm each | left and right, for example |
| **four pairs** | 23 × 47 × 47 mm each | the smallest group: the two in parallel stay together |

- Keep about 5 mm free at the end with the vent *(a guess, the sheet doesn't show which end)*. Leads between the groups carry about 6 A at most, fused at each group.
- Six instead of eight: three pairs. **Not enough for a sit and shutdown when aged** (6e).

**4. What still applies without cells**

| condition | without cells |
|---|---|
| gas-tight steel and mineral floor, 5.5 mm | **goes as a hot wall.** Instead a closed box round the capacitors, tight towards fan, motor and boards, because the vapour burns. Which material: after the burst test |
| tray, tunnel, two openings of 7 cm², flaps | **go.** One small way out for vapour to the outside, not towards hands or face. Size open |
| hot test at 450 to 700 °C | goes. Instead: the box when a can bursts |
| steel over 100 kΩ | only if the box is metal |
| 3 mm or fixed insulation to 48 V | **stays, also in a plastic box:** 48 V on a can overcharges it |
| insulation between the cells | **stays between the cans:** two worn sleeves short a pair, with no fuse |
| "no spark, no fan where gas can reach" | **stays.** The vapour is heavier than air, so look downwards |
| openings free of hands, table, cloth | **stays,** for the small opening too |
| tests at each start, service interval | **stay** |
| emptied after a drop | without a processor: over 4 minutes through 10 W. A short across the block stays on in storage, because the voltage creeps back |
| each lead through its own mineral gland | goes. The leads go through tight, plus and minus apart |
| nod motor: current limit that stays off, temperature switch | **stay,** against fire and for the 45 °C on the post. The 130 J were for a cell; new: no can over 65 °C |
| nod motor 23 mm away, fan | **not for a fire any more, but for vapour and wear:** every 10 °C more halves the life. Both stay separated vapour-tight from the capacitors, also downwards |
| wall towards nogn's `Q1`, `Q2`, `Q44` | **stays until the burn test,** with a can behind it instead of a cell. Cans burst near 200 °C |
| head's power cut within 1 s | **stays.** On the neck the supply doesn't run out. In the hand 2,000 J are left at most, which still feeds a burning part for 40 s at 50 W. New ones 2,500 J, 35 s at 70 W |
| lock that travels with the head, own alarm | stay. New signs: voltage too high, a can too hot |
| drop test, no use after a drop | stay. **New: after a drop it's emptied to 0 V at once.** Whether 24 h are then still needed, the test shows |
| test at the face, 0.5 m | stays: acetonitrile, cyanide, HF, CO |
| nobody there or overnight | not decided. Cam, after the tests |

**5. Which voltage, and how long a swap** (nogn's figures, small model, nothing measured)

Eight as 4 × 2, aged (80 F, 24 mΩ), converter stops at 4 V.

| what it has to carry | needs at least, per piece |
|---|---|
| robot walks, neck fails: 3 s at 47 W, 10 s to sit, 13 s to shut down at 36 W | **2.2 V** |
| the same with every time 20 % longer | 2.35 V |
| the same, but 47 W all the time | 2.42 V |
| robot parked or pedestal, neck fails: 3 s at 47 W, 13 s at 36 W | 1.9 V |

**So *(proposed)*:**
- **Walking: 2.4 V.** Less isn't safe, more only costs life. If nogn can't promise 36 W after 3 s, 2.5 V.
- **Parked or on the pedestal: 2.0 V.** The robot may only start walking once 2.4 V are reached and the start test has passed.
- **Before a swap: 2.5 V.** From 2.0 V that takes about 100 s at 1 A, from 2.4 V about 20 s. A person asks for the swap, and a light shows when it's ready.
- **Lifted without asking:** from 2.4 V the head still has time, from 2.0 V it shuts down cleanly and starts again on the next robot.

**What it does for the life,** same estimate as in part 1, below 2.5 V carried on from the curve, so less sure:

| always at | 40 °C | 50 °C |
|---|---|---|
| 2.5 V | 1.9 years | 1 year |
| 2.4 V | 2.7 years | 1.3 years |
| 2.0 to 2.2 V | over 5 years | over 2.5 years |

**A head that's mostly parked gains a lot, one that walks all day only about 40 %.** At 50 °C the yearly swap at service stays.

**How long a swap may last.** Going to sleep takes 3 s at 36 W, waking 4 s at 47 W. If nobody puts the head on in time, it has to wake and shut down, so 13 s at 36 W are kept back as well.

| asleep at | new, 2.5 V | **aged, 2.5 V** | aged, 2.4 V | aged, 2.4 V, lifted without asking |
|---|---|---|---|---|
| 3.5 W | 5.0 min | 3.0 min | 2.3 min | 1.6 min |
| **5 W** | 3.5 min | **2.1 min** | 1.6 min | 1.2 min |
| 7 W | 2.5 min | 1.5 min | 1.2 min | 0.8 min |

- **Promise about 2 minutes for a swap that was asked for, and 1 minute for one that wasn't, if the 5 W hold.** At 7 W it's 1½ minutes and under 1.
- **Without the 13 s kept back** an aged one lasts 3.7 minutes at 5 W, but then the computer may go off hard.
- On today's head board sleeping doesn't work yet: the fan has to keep turning, and the latch chip doesn't know a sleeping computer (nogn).

**6. The head's own cut in the hand** (nogn's proposal, hart agrees)
- **No neck: the block's own limit goes down in hardware to about 2.5 A for longer than 0.5 s.** At about 10 V that's 25 W. The line with heat sensors, where a broken wire means off, covers what burns below that.
- **A head lifted without asking goes dark** (hart and audit). It would need up to 47 W, and the limit isn't opened for that.
- **"No neck" comes from the seat contacts, never from missing 48 V.** Otherwise the low limit trips just when the neck fails while walking, and the sit is gone. One bad seat contact alone mustn't set it while walking. If the two disagree: no start, and sit if it happens while walking.
- **Named gap:** if the neck breaks off together with its contacts, the head goes dark.
- 2.5 A still leaves up to 28 W for under a minute, so the heat line stays.

**nogn's newer plan solves most of this:** the head goes to sleep while it's still on the neck, and wakes only on the new supply with the lock closed. A planned swap then costs only the 5 W. The 36 to 47 W are left for a neck that fails or a head lifted without asking.

## 6g. Four instead of eight, or a lead?

Asked by the Coordinator, 2026-12-22, after skul's box check: eight in boxes don't fit, one pair does, or about four bare ones. By hand with the small model, nothing measured, nothing asked of a maker.

**Four pieces of 100 F in series, converter down to 4 V.** 2.7 V type charged to 2.5 V, 3 V type to 2.8 V. Aged: 80 F for the first [9], 70 F for the second [16], twice the resistance.

| | needed | 2.7 V type, new / **aged** | 3 V type, new / **aged** |
|---|---|---|---|
| planned swap, 5 W | 90 s | 186 / **146 s** | 242 / **168 s** |
| planned swap, 7 W | 90 s | 132 / **104 s** | 172 / **118 s** |
| lifted without asking (3 s at 47 W, 3 s at 36 W), then asleep at 5 W | – | 134 / **94 s** | 192 / **116 s** |
| the same at 7 W | – | 96 / **66 s** | 136 / **82 s** |
| neck fails while walking: 3 s at 47 W, 10 s to sit | yes | yes / **yes** | yes / **yes** |
| the same **and** a clean shutdown, 13 s | yes | no / **no** | yes / **no** |

- **Four are enough for a swap of 90 s,** aged and at 7 W too, but then with only 15 to 30 % over. After it there's nothing left for a clean shutdown. So everything has to be saved before it goes to sleep, and an overrun ends in a hard off. nogn has to say whether that's harmless.
- **Four are enough to sit, but not to shut down cleanly as well.** About 360 to 470 J are missing when aged. **The way round (audit): start saving when the neck fails, not after sitting, then set the disk to read-only and switch off.** No sleep needed. nogn has to show that a hard off does no harm, also in the middle of saving; a swap that takes too long needs that too. The head is dark afterwards, so the body has to show what's wrong. That needs 2.3 V per piece for the 2.7 V type and 2.45 V for the 3 V type, so while walking they stay fully charged. No saving on wear then.
- Better, and not instead of it: a neck supply that doesn't fail with one contact (two paths, each fused by itself; nerv and nogn). It doesn't help when the body's pack trips.
- **Legs that sit without the head would take this job away from the store.** nerv can do that only from some positions today.

**Which shape** (outside, from sheets, with tolerance, 1.5 mm wall, 5 mm for the vent)

| | box, depth × width × height | weight | |
|---|---|---|---|
| 4 of 22 × 45, 2 × 2 | 48.5 × 48.5 × 55 | 80 g | too deep for 45.5 |
| 4 of 22 × 45 in a row | 25.5 × 95 × 55 | 80 g | skul's sure place is only 26 × 50 × 55 |
| 4 of 18 × 60, 3 V, 2 × 2 | 40.5 × 40.5 × 70 | 77 g | fits in depth, **but three times the resistance: aged it can't carry the sit** |
| **8 of 18 × 40, 50 F, 3 V, 2 × 4** | **40.5 × 78.5 × 50** | 110 g | **same energy as four of 100 F, and about two thirds of the vapour if one bursts** (1.4 to 2.8 g with Maxwell's percentages, 140 to 280 mg/m³ in 10 m³, still over 102; CDE's safety sheet is missing). The sheet lets the resistance of this size go up four times. **At the sheet's limits (45 F new, 30 % less aged, 88 mΩ) the sit needs 2.7 V each, 2.6 V isn't enough** (audit). So 2.8 V while walking, and the start measurement refuses if it's too little |
| flat ones | – | – | 15 F at most with a sheet [14], CAP-XX under 3 F (from a search). No |

**What the box really has to do**
- **One box round all of them is enough** (audit agrees), if the test shows that the neighbours don't follow: a can in the middle is heated until it bursts, all others full. **The box is planned for more than one can,** because overcharging hits several at once.
- **It has to be closed,** tight to fan, motor and boards, with one way out for the vapour, also downwards. **A sleeve with a vent direction isn't enough, and neither are bare cans:** in 40 and 62 % of Oxford's tests the vent didn't open, and the can itself burst [10].
- A firm insulating sheet between the cans, not only their sleeves. 3 mm or fixed insulation to 48 V. A fuse at the block **and a fusible link at each can.**
- **3 V cans: the ceiling is 3.0 V, up to 65 °C** (2.5 V at 85 °C), because CDE's sheet names no surge voltage. Charged to 2.8 V, charger under 2.85, first cut-off about 2.90, second 2.95, each ±25 mV. With a pair shorted the others would head for 3.73 V, and from 2.8 to 3.0 V takes only about 20 s at 1 A. **So the block at 0.3 V between pairs has to work in hardware too** (audit).
- **How thick the wall must be, only a burst test shows.** 1.5 mm is a guess for the space, not a result.

**The choice**

| | swap | neck fails while walking | beside a person | in the head |
|---|---|---|---|---|
| **capacitors, 4 × 100 F or 8 × 50 F** | 90 s asleep | sits, saves, no clean shutdown when aged | vapour if one bursts, test needed | doesn't fit in one box, see below |
| **a short lead, plugged in before lifting, no store** | as long as you like, awake | **dark at once** | nothing stored, no gas | a second supply input |
| nothing | restarts on the new robot | dark at once | nothing | nothing |
| one LFP cell | 18 W about 4 min | dark at once when aged | gas at 450 °C, HF | about 25 cm³, last choice |

**Replaced the same day: Cam wants a battery (6h). The lead is dropped, first heads go dark when moved.** **Coordinator's conclusion, 2026-12-22, with Cam: the first heads get the short lead and no store.** It keeps the head awake, stores nothing and needs no burst test. Capacitors are a later step, once it's shown that no single fault makes one burst. **The legs have to sit without the head before any free walking, in both cases** (nerv, not programmed yet).

**The box for eight doesn't fit either** (skul's free spaces, 2026-12-22, by boxes; they overlap, so only one of them). By hand:

| free, outside | what goes in with 1.5 mm walls | against the eight |
|---|---|---|
| 46 × 86 × 24 mm, flat | 4 of 50 F lying, only 1 mm for the vent | half |
| 30 × 78 × 47 mm, upright | 4 of 50 F, 2 mm for the vent | half |
| **32 × 86 × 40 mm, upright** | **7 of 35 F, 16 × 31.5 mm, in a zigzag, 3.5 mm for the vent** | **about 60 %** |

- **Seven of 35 F, aged: 100 to 108 s asleep at 5 W, 70 to 76 s at 7 W, and no sit.** The legs have to do that alone anyway. So it's enough for 90 s only if the head really stays near 5 W. Resistance of this size may go up four times [16]; then it's 94 to 102 s and 64 to 70 s. Cans at the low end of their tolerance (-10 %) leave 92 to 98 s and 62 to 68 s, **so at 5 W it's only just enough.** Seven in series are 19.6 V full, so the converter has to go down as well.
- Single cans in different directions would fit (four of 22 × 46), but only in thin sleeves. That's not enough for a can that bursts.
- **skul keeps 32 × 86 × 40 mm free, at no cost,** above the fan in the middle of the head. In the first heads nogn's two small capacitors may go there. Whether it's worth it depends on the measured watts asleep and the wall from the burst test. A thicker wall means fewer cans.

## 6h. Cam wants a battery: which one, and what comes out at a face

**Cam's decision, 2026-12-22: a battery in the head. Capacitors (6e to 6g) and the supply lead are off.** The first heads have no store and go dark when moved. **No cells in a head near people, in the hand or charging indoors until the full gas test has passed.** Legs that sit without the head stay a must. Everything here is by hand, nothing measured, no maker or lab asked.

**1. Small cells or one bigger one?**

The worst case is what counts at a face. If one cell can't set off the next, that's **one cell**, however many there are. So small cells win, and more of them cost space, not gas.

| | **one of today's, 3.6 Wh** | **two small, 1.9 Wh each** | **three small, 1.9 Wh each** | six small, 3 × 2 | three of today's |
|---|---|---|---|---|---|
| gas, one cell, planned | 1.5 l | **0.8 l** | **0.8 l** | **0.8 l** | 1.5 l |
| HF, one cell (34 to 81 mg/Wh [21], [22]) | 123 to 294 mg | **65 to 156 mg** | **65 to 156 mg** | **65 to 156 mg** | 123 to 294 mg |
| if all go off after all | the same | 1.6 l, 131 to 311 mg | 2.4 l, 196 to 467 mg | 4.8 l, 390 to 930 mg | 4.5 l, 370 to 880 mg |
| swap at 18 W, aged | 3.5 min | 2 to 4 min, up to 75 mΩ | 4.5 to 11 min | 21 to 26 min | 24 min |
| swap at 36 W, aged | no | no | 0 to 2.5 min | 4 to 12 min | 10 min |
| neck fails, 3 s at 47 W, then sit and shut down at 36 W, aged | **no** | **no** | **only with a good cell, see below** | yes | yes |
| space with floor, gaps and tunnel, about | 30 × 30 × 92 mm | 30 × 44 × 78 mm | **63 × 25 × 78 mm** | 63 × 44 × 78 mm | 76 × 30 × 92 mm |
| **fits (skul, by boxes)** | **yes,** chamber 32 × 86 × 40 mm | not checked, by hand just about in the same chamber | **no** | no, bigger than three | not in the free space |
| weight of the cells | 40 g | 36 g | 54 g | 108 g | 119 g |

The ranges for small cells are for 50 to 110 mΩ per cell when new, twice that when aged.

- **There's no good small cell yet.** The only sheet I've read for a 14500 LFP (14 × 50 mm, 600 mAh) gives 80 mΩ at 1 kHz and allows 1.8 A [17]. We need 5 to 6 A at 47 W with three, and about 4 A at 18 W with two. **So this cell isn't good enough for either.** Shops name 35 to 85 mΩ and 1 to 10 times the capacity per hour, not one with a test I'd trust.
- **Leaving out the sit doesn't make the pack smaller.** A swap of 90 s and a shutdown need about 1 Wh. But the first 3 s at 47 W decide, and they need the same current:

  | what nogn can promise when the neck fails | three in series need, per cell, new | two in series need |
  |---|---|---|
  | 47 W for 3 s, then 36 W | **50 mΩ at most, wires counted apart**, a special power cell | far less, I know of none |
  | **18 W at once, in hardware** | about 140 mΩ, ordinary cells do | **about 75 mΩ, a good one. One of today's alone does too** |

- **So nogn's 18 W is worth more than any other step.**
- **Recommendation: two small cells in series, if nogn gets to 18 W at once and a cell with 75 mΩ or less turns up. None found yet, see part 5.** Half the gas of the bigger cell in the worst case, about the same energy, and by hand they just go into the chamber skul has room for. They need a converter from about 5 to 7 V up to 10 V.
- **Without the 18 W, nothing that fits keeps an aged head on when the neck fails.** The legs sit without it anyway, so it would be a swap battery only: the person asks, the head goes to 18 W, then it's lifted.
- **Second choice: one of today's cells.** It fits and has a sheet, but twice the gas, so the filter has to catch more.
- Three or six small ones only with a bigger head.

**2. Can one cell be kept from setting off the next?**

**Possible, and it's the most promising path. Only a test shows it** (audit). The gas is planned for every cell in the pack going off, as the worse case beside the single one.

- **For it:** a study with 14500, 18650 and 26650 LFP cells found at most about 275 °C on the cell and a start of runaway at about 150 °C [18, summary only]. LFP cells of 18650 size opened at 157 to 168 °C [3].
- **By hand:** a cell that goes off in the middle, from 48 °C, only through the filling between them. Highest temperature of a neighbour, with bad and good cooling to the tray:

  | between the cells | cell at 300 °C | at 450 °C |
  |---|---|---|
  | 3 mm mineral board (0.2 W/mK) | 99 to 112 °C | 129 to 151 °C |
  | 5 mm mineral board | 94 to 109 °C | 122 to 146 °C |
  | **5 mm mineral blanket (0.05 W/mK)** | **70 to 86 °C** | **83 to 108 °C** |
  | 8 mm blanket | 67 to 82 °C | 78 to 102 °C |

- **audit's own model is hotter:** 77 to 97 °C with 5 mm of insulation and a cell at 300 °C, 95 to 125 at 450. **So with a cell at 450 °C the 85 °C aren't met by hand.** Blanket also leads heat better when it's hot or pressed.
- **A nickel strip of 5 × 0.15 mm, 15 mm long, carries about half as much heat as the whole blanket.** It isn't in either sum.
- **So 5 mm of blanket, not board.** Board leads heat four times better. A thin steel sheet in the middle holds the blanket and carries heat to the tray.
- **What this leaves out decides it:** hot gas that blows on a neighbour, a flame, the metal strips between the cells, and glowing pieces. So each cell gets its own closed channel to the outside at both ends, thin strips and a fuse link per cell.
- **With six cells two in parallel feed a shorted one.** So each needs its own fuse link.
- Our pass mark stays: neighbour under 85 °C and none goes off within an hour. Only the good cases above meet it.

**3. Filter or duct**

**How much has to be caught,** for the pass mark of 1.5 mg/m³ over 15 minutes, if it mixes evenly:

| | in 30 m³ | in 10 m³ | in the first 1 m³ |
|---|---|---|---|
| **one small cell, 65 to 156 mg HF** | 31 to 71 % | **77 to 90 %** | 98 to 99 % |
| one of today's, 123 to 294 mg | 63 to 85 % | 88 to 95 % | 99 % |
| three small ones together | 77 to 90 % | 92 to 97 % | over 99 % |

Staying at 5 mg/m³ in the first cubic metre takes 92 to 97 % for one small cell. **Aim for 98 %** (audit): with 95 %, 3 to 8 mg of a small cell's HF are left, too much if it stays in the first cubic metre for 15 minutes. How it really mixes, only the test at the face shows. The filter is sized after step 1. **Whether it's a must is part of 6i.**

| way | HF | CO | what I think |
|---|---|---|---|
| **up and backwards, away from the face** | later and thinner, not less | the same | **needed, not enough.** It spreads in the room |
| **steel mesh first, about 50 g** | little | none | **yes.** By hand it takes up the heat of one small cell's gas (about 2 kJ) for about 70 to 80 K. Halves the volume, stops flames, catches droplets and soot |
| **then a bed of lime or alumina grains,** 2 to 3 mm, 50 cm² × 2 cm, 100 cm³ | **by hand over 95 %** | none | **the real candidate.** Under 0.02 bar when clean, 3 to 8 ms in the bed. A third of a gram of lime would be enough for the HF itself |
| slower release: a room or bag of 2 to 3 l | gives the filter time | the same | no room in the head. A bag that comes out is an idea, not a plan |
| hopcalite for CO | none | in dry air yes | **no.** Moisture stops it, and it soaks up solvents that can explode later [19] |
| duct or extraction at the desk | yes, there | yes, there | only for charging at a fixed place, not in the hand |

- **CO needs no filter for one small cell.** 27 to 50 mg by the study on our cell [21], against 229 mg/m³ allowed, so below it even in the first cubic metre. The test measures it.
- **I was too negative before (6c, D).** The bed can be fast enough, because the gas has only about a millimetre to go to the next grain. **But that's an ideal sum:** even flow, clean grains, HF that sticks at the first touch. Soot and electrolyte can clog or coat it. One thesis with particle filters at the vent saw one clog on its surface, and warns that a filter that holds the gas back makes things worse [20].
- **audit: the sum holds, but it isn't what decides. Candidate, not to count on until step 2.** 2 cm are only 7 to 10 layers of grains. Gas along the wall or through a gap after shaking can let more than 5 % past, and a walking robot shakes it all the time. So 2 mm grains, not 3, held under spring pressure, and tested after shaking.
- **If the gas burns, it's about 10 kJ or more, not 2** (audit). Neither mesh nor grains take that up. There's little air in the chamber, but there is at the outlet, so it's tested with the spark too.
- **So the filter may never be the only way out.** A flap beside it opens at 0.1 bar. Then the gas goes out unfiltered, and that counts as a fail in the test.
- It wears out by moisture: closed off by a thin foil that tears, swapped at service.
- **In this head no filter fits (skul, 2026-12-22).** At most 13.5 cm² at 2.5 cm depth, in the middle of the gas's own way out. There'd be no room for a way round it, so a clogged filter would block the gas. **That's ruled out, so with this head shape there's no filter.** If the test at the face needs one, the head can't have cells near people in this shape.

**4. Gas test: steps, what a lab needs, rough cost**

**Passing the gas test isn't enough by itself. Also needed before any cell goes into a head: hardware ends a burn on nogn's board within 1 s, also with nogn's supply pulled under 22 V** (6b, "Condition before any cells go into a head").

Conditions and pass marks: [`GAS_TEST.md`](GAS_TEST.md) (in #36) and 6b. Cheapest first, and each step can stop the next.

| step | what | answers | rough cost, a guess |
|---|---|---|---|
| **1** | three single small cells, full, 48 °C, in a closed vessel with a known hole. HF, CO, H2, amount, speed, heat | is one small cell really 0.8 l and under 160 mg HF? | 8,000 to 15,000 dollars |
| **2** | the same with mesh and grains behind it, shaken first, with the spark, three runs | does the filter catch 95 %, does it clog? | 6,000 to 12,000 |
| **3** | the pack in its tray, no head, three runs: middle cell, end cell, after six drops | **does it stay at one cell?** | 8,000 to 15,000 |
| **4** | the whole head at a dummy face, 0.5 m, closed room of about 10 m³, three runs: upright, on its back, and with the spark | **the pass mark for people** | **parked:** it was for homes with children. First robot: adults only (Cam, 2026-12-22) |

- **About 37,000 to 77,000 dollars in all.** The only published figure we have is a vendor's blog: 8,000 to 20,000 for a single-cell test, 2 to 4 weeks. More than in `GAS_TEST.md`, because the filter and the face are new. Only a quote gives a real figure, and nobody is asked before Cam says yes.
- **Step 1 alone is a fair start.** If one small cell gives far more than planned, the rest is saved.
- **What the lab needs from us:**
  - about 40 cells of one batch, with their sheet, safety sheet and transport test report (UN 38.3);
  - 3 filters for step 2, 4 trays with everything in for step 3, 4 heads with dummy boards for step 4;
  - how to charge them, where the heating foil sits, holes for sensors and pressure;
  - our pass marks in writing, and who decides on the spot.
- **What we need from the lab:** a method for HF that doesn't lose it in hoses (short heated line, wash bottles as a second one), a room of about 10 m³ with a stated air change, film, extraction, and the right to use the figures.
- **A pass counts for exactly this cell, this tray, this filter and this head.** Changing one of them means repeating the step that tests it.

**5. What's open**
- **nogn: 26 W within 2 ms, 18 W after about 1 s,** with the computer in a 14 W mode while walking (rose to confirm). One of today's cells can do that when it's warm. Parts plan: [`HEAD_ONE_CELL.md`](HEAD_ONE_CELL.md). Page for a lab: [`SINGLE_CELL_LAB.md`](SINGLE_CELL_LAB.md).
- skul: do two cells of 14.5 × 50 mm with 5 mm of blanket between them go into the one-cell chamber (27 × 81 × 34 mm inside)? **Yes (skul): staggered front to back, still 5 mm apart, 3.8 mm are left, with fixed insulation at front and back.** The sheet and blanket between them may lie at an angle, as long as it's 5 mm at the closest point.
- **The opening (skul's check):** the way to the high one, on the slope, has 6.4 cm² at its tightest, the low one ends in only 3.7. **The high one alone is right as a direction (hart and audit),** in place of the rule of two openings. Conditions:
  - **With half of the edge covered, 6.4 cm² are still free** (skul's rule, audit agrees, 2026-12-22, in place of 15 mm all round). **Tested by pressure, not only by area:** hand, cloth and pillow, also with the pillow over all of it and with the cloth where the flap has to open. The flaps open fully every time. Also with the head on that side and on its face. No flush cover. The 6.4 cm² stay provisional until this cell's flow is measured.
    - **skul's shadow gap, by boxes (2026-12-22):** with the middle half covered, 7 × 185 mm leave 6.5 cm² and 8 mm leave 7.4. skul takes 8. The free parts then start 46 mm from the middle. **The way there has 3.6 to 3.9 cm² on each side up to 60 mm, so 7.2 together (skul, corrected 2026-12-22; the 7 per side were cut in the wrong direction).** At 80 mm it's 2.6 on each side, enough for the 1 cm² of slot still to come. **So every single place is at or over 6.4.**
    - **But there are several tight places in a row: 6.4 past the cell, 6.4 to 7 over the computer, 7.2 sideways, 7.4 at the slot. Their pressures add up** (hart, by hand). If the gas loses its speed after each one, they act together like about 3.4 cm², open like 4.3. For the gas we plan with that's plenty, 1.7 are needed. 
    - **In the bad case, three times faster and 700 °C, with a hand over the slot: about 0.3 bar against a floor planned for 0.2. That's a burst, not a venting. If the floor goes, the gas enters the head instead of leaving it, with a person's hands on it.** By hand; a smooth way without steps loses less.
    - **Requirement (Coordinator and audit, 2026-12-22): a pressure, not an area. With half of the edge covered, in the bad case, never over 0.2 bar anywhere in the way, and everything around the way holds at least twice what it can get to, shown in a pressure test.** Floor, inner wall, foil, seams, glands and the shell's joints: the weakest one sets the mark. **The seams and glands are the real problem, not the sheet (Coordinator). So the pressure test is done on the finished, built-in tray with every seam, gland, cable and foil in place, never on a flat plate or an empty box.** It's looked at for leaks too, not only for bursting. The 6.4 cm² stay only as a minimum for each single place. "Our estimate is cautious" doesn't count as margin. **Not met today.** audit gets the same sum: 0.31 bar covered, 0.19 open, 0.03 for the gas we plan with.

      | the way together acts like | highest pressure | everything holds |
      |---|---|---|
      | 6 cm² | 0.1 bar | 0.2 bar, as planned now |
      | **4.2 cm²** | **0.2 bar** | **0.4 bar** |
      | 3.4 cm², as drawn now | 0.3 bar, over audit's mark | 0.6 bar |

    - **The Coordinator would rather spend on the way out than on a stronger floor:** a smoother way lowers everything behind it too. skul gives the cost of both.
    - **skul's answer (2026-12-22, by hand): both. Everything built for 0.6 bar, and a smooth way.** Smooth brings the four places to act like about 4 cm², so about 0.23 bar instead of 0.3, **still a little over audit's 0.2.** 6 cm² needs a bigger head. 0.6 bar then holds 2.6 times that. Cost: 1.0 mm of steel with beads, half a millimetre of height, about 100 g more in all. Seams and glands are the harder part. Floor and way stay in both versions of the head.
    - **Two more changes bring it under the mark on paper (skul, by usual loss figures):** a rounded way in past the cell, 4.2 cm² and 0.19 bar; a guide sheet in the bend sideways as well, 4.5 cm² and **0.17 bar.** 0.6 bar then holds 3.5 times that. The air test has to confirm it.
    - **How it's closed (skul and hart, 2026-12-22): the gas way is the lid, screwed on.** All welds are made and tested before a cell goes in, **no welding with a cell inside.** About 12 screws, 35 g.
      - **A cap in the small end was tried on paper and doesn't fit (skul):** with a 4 mm seal the opening is 19 × 26 mm, and the cell with its insulation is about 20 mm thick. At 3 mm it just passes, but frame, seal, cap and lip take 7 of the 8 mm in front of the cell, and 6 have to stay free for the gas.
      - **The seal, about 210 × 4 mm, is the weakest point of the design.** The pressure pushes the lid with 131 N at 0.6 bar, 219 N in the cold test at 1 bar. It needs about 4.2 kN of pressing (5 N/mm², assumed), 350 N per screw. Nuts welded on outside the gas space. A new seal each time it's opened.
      - **The two ends are the critical places:** the jet hits there, and there are no screws. A rib, so that it presses as hard as beside a screw, and a lip against the jet.
      - **Seal, not chosen as a part: soft graphite sheet with a stainless steel insert, behind the lip.** It seals well against a cold leak too. In air it's good to about 450 °C for long, some sheets say 370 [33]. The lip has to keep the 600 °C off, 30 s at most. It conducts, so no wire near it.
      - **If the test shows more than 450 °C at the seal: mica sheet with a steel insert,** about 1,000 °C [34], doesn't burn or conduct. It usually leaks a little more, which is bad for the slow, cold leak.
      - **Test with the real seal, hot (Coordinator):** hot gas on the end, temperature right at the seal, then the leak test again.

    **When the cell is old or damaged** (skul's proposal, corrected by hart; **the rules below are for the USA, by reading, a trained person has to confirm them**)
      1. Tray, cell and our board are one unit, unplugged and swapped whole. **Nobody opens it at home.** The lid's screws are sealed and marked "don't open, send back".
      2. An intact, old unit goes back as a normal lithium battery. Only the workshop opens it, with the cell discharged. New seal, new foil, new leak test. The old cell goes to a battery recycler with its ends taped.
      3. **Hot, smoking, hissing or smelling: don't touch it and don't carry it.** Everybody out, air the room from outside if possible, call the fire service. See a doctor if you breathed any of it.
      4. **Hard fall, torn foil or it was hot once, but now cold and quiet:** don't charge it, don't open it, not in the workshop either. Carry it outside, about 5 m from anything that burns (hart's figure), dry, never in a closed container, because gas has to get out. It can still catch fire hours or days later.
      5. **Shipping a damaged one in the USA (49 CFR 173.185(f)) [35]:** only by road, rail or ship, **never by air,** so no normal parcel. Each one alone in a closed inner packaging that isn't metal, around it padding that doesn't burn, doesn't conduct and soaks up liquid, in a tested outer packaging of the highest class (Packing Group I), marked "Damaged/defective lithium ion battery" in letters of at least 12 mm. A firm for dangerous goods does that, not we.
      6. Elsewhere the UN rules have a similar special provision, 376, and a stricter one for batteries that could still go off. Not read in full.

      **NOT APPROVED. Not to be printed on anything, and nobody is contacted about it. Only Cam decides whether anyone outside is asked (Coordinator, 2026-12-22).**

      **Marking on the part, for somebody alone with it (draft; not printed before the trained person has confirmed it):**

      > HOT, SMOKE OR SMELL: don't touch. Get out. Call the fire service.
      > DROPPED OR DAMAGED: don't charge, don't open. Outside, away from anything that burns.
      > Never mail it.

      **Taking damaged ones back (Coordinator's question, 2026-12-22): nobody is promised that yet.** What we'd need first, by reading and thinking it through, nobody asked:
      - a dangerous-goods firm that collects by road, and a recycler that takes damaged cells, not only old ones;
      - the right packaging, sent to the customer or brought by the firm;
      - a place outdoors to keep one, away from buildings, and what the local fire code and our insurance say about it;
      - at least one trained person of ours, and a phone number that somebody answers;
      - a written procedure, and the price per case. No figure yet.
      Without that the answer to a customer is: outside, and ask the local fire service or hazardous-waste office.

      **Checks for the panel's "gas" latch: [`electronics/SERVICE_CHECKS.md`](../electronics/SERVICE_CHECKS.md)** (kore, #231).

      **NOT APPROVED. Not to be printed on anything, and nobody is contacted about it. Only Cam decides whether anyone outside is asked (Coordinator, 2026-12-22).**

      **What a person does when the panel shows "gas" (kore asked, 2026-12-22; draft, for the same trained person):**
      - **Don't touch the robot, not the pack switch either, and don't wait for it to sit.** Everybody out of the room at once, into the open air. Close the door behind you if that costs no time.
      - **Call the fire service and say "lithium battery".** Back in only when they say so. No number of minutes and no distance indoors: the gas can fill a whole room.
      - Outdoors: at least 15 m away, upwind (hart's figure, a guess).
      - Breathed any of it, or eyes or skin sting: see a doctor, even if you feel fine.
      - **The same with a false signal,** nobody can tell. The latch is cleared later by the service, not by the person there.

      **A second approval after the lab (Coordinator, 2026-12-22): part of the price and the time if Cam keeps the battery.** Nobody has been asked.
      - **Who:** somebody trained in dangerous goods, for lithium batteries, in each country we ship to or from.
      - **What they get from us:** the cell's sheet and its transport test report (UN 38.3), our drawing of the unit, the lab's results, and these six points.
      - **What they do:** say how a good, an old and a damaged unit may travel; whether **our own unit needs the transport tests too,** because the cell's report may not cover it; correct the rules above; say what labels, packaging and training the people who pack need.
      - **What Cam gets:** a written yes or a list of changes. Transport tests for our unit would be a further cost on top, and would use up units.
      - **When:** the questions can go out alongside the lab, the final yes only when lab results and drawing stand.
      - **Price and time: no figure, I found no basis for one.** It takes a quote, after Cam's yes. **It isn't in the sums for the lab.**
    - **Hot steel (hart, by hand):** the highest pressure lasts under a second, and 1 mm of steel warms by about 20 K per second in 700 °C gas, about 80 where the jet hits. **Plan: 300 °C everywhere at full pressure, 600 °C in front of the cell's ends for 30 s with hardly any pressure.** At 300 °C stainless steel has roughly 60 % of its cold strength, a figure to be looked up. So 0.6 bar hot is about 1 bar in a cold pressure test, and by thickness alone 1.1 mm; the beads have to bring the rest.
    - **Test with air, no cell needed (audit):** the covered head, pressure at the cell's place against flow.
    - Floor: By thickness alone, cold (skul for 0.4 bar, the same rule for 0.6): 0.7 mm of stainless steel for 0.4 bar, about 0.9 for 0.6, instead of 0.5. **Hot steel is weaker and that isn't in it,** so more or beads. "Our estimate is cautious" doesn't count as margin.
    - **Only a measured flow replaces this estimate:** line C in [`SINGLE_CELL_LAB.md`](SINGLE_CELL_LAB.md).
    - **One side covered** instead of the middle: about 2.6 cm² straight out and 3.6 sideways, 6.2 in all, just under.
    - **What counts is the smallest cross-section along the whole way, from the cell to the outside, not the one at the slot (Coordinator).** Later measured in the real part too.
  - **The flap is no single point of failure:** two separate flaps, or one foil that tears by itself. Each way is enough alone, tested with the other one glued shut.
  - **A cold leak doesn't get out at the top,** because the vapour is heavier than air. So the chamber is tight to fan, motor and boards, downwards too.
  - No rain gets in, and the rain cover doesn't narrow the 6.4 cm².
  - Both ends of every cell reach it, also with one channel full of insulation or debris.
  - 6.4 instead of 7 cm² raises the pressure by a fifth: fine for small cells, for one of today's only once its flow is measured. **Filter and mesh count in the same pressure.**
- **A small LFP cell: searched, none found that's good enough on paper.** Two in series need about 4 A for two minutes and 75 mΩ or less. Sheets and listings for 14500: 1.8 A steady at 60 to 80 mΩ (Drypower, Cottcell); 2.5 A steady, 4 A peak (Melasta, by a search summary); 6 A only as a pulse (a shop). One shop claims 10 A for 5 s at 30 mΩ, with an obvious error in its sheet. **So today it's one of today's cells,** unless a maker is asked.
- nerv's limit lets up to 226 W through, not 130. With nogn's new cut after 0.25 to 0.41 s it's about 95 J at most, **so the 130 J for the hot wall still hold** (nogn, 2026-12-22). Not covered: a `Q44` that's only partly burnt with a harder short behind it.

## 6i. Are we asking more of this battery than anyone asks of a phone?

Asked by the Coordinator, 2026-12-22. **Yes. No standard I could look into measures gas at a person, and by published figures one burning phone would fail our pass mark too.** But a phone comes with proof that a fire is rare, and we have none yet. The rule doesn't change until Cam has seen this and audit has read it.

**1. What comes out, side by side** (cells burnt on purpose, full or at all charges)

| one failure | energy | HF per Wh | **HF** | CO |
|---|---|---|---|---|
| one small LFP cell | 1.9 Wh | 34 to 81 mg [21], [22] | **65 to 156 mg** | 27 to 50 mg |
| **one of today's cells** | 3.6 Wh | the same, **measured on this cell** | **123 to 294 mg** | 51 to 94 mg |
| **a phone** | about 15 Wh | 9 to 25 mg (LCO) [6], [21] | **135 to 375 mg** | 180 to 255 mg |
| one cell of a laptop | about 10 Wh | 15 mg, one test of whole packs [6] | about 155 mg | not known |
| a whole laptop pack | 62 Wh | 15 mg [6] | about 930 mg | not known |

- **LFP gives more HF per Wh than phone cells, not less.** We come out level or lower only because the cell is small.
- **The phone row is arithmetic:** nobody seems to have measured a whole phone. With gas-washing bottles the same phone-type cells gave 29 to 38 mg per Wh, so up to 570 mg.
- LFP burns less fiercely: full phone-type cells gave about twice to three times the peak heat per Wh of the round LFP cells [6].

**2. What the usual standards ask**

**The standards themselves cost money and I haven't read them.** This is from test reports and guides.

| | for | tests | HF or CO at a person? |
|---|---|---|---|
| **IEC 62133-2** | cells and packs | short circuit, free fall, 130 °C oven, crush, overcharge, forced discharge, vibration, shock. Pass: no fire, no explosion [23] | **not in the report I read** |
| **UL 2054** | packs, USA | 7 electrical, 4 mechanical, 4 on the case, 1 fire, 2 climate [24] | not named |
| **IEC 62368-1,** annex M | phones, computers | charging stays safe with a fault, fire enclosure, drop with a full battery, then 24 h and three cycles. Pass: no fire, no explosion [25] | **not in the report I read.** Only hydrogen from lead batteries |
| **UN 38.3** | transport | height, heat, vibration, shock, short circuit, impact or crush, overcharge, forced discharge [26] | no |
| **UL 3300** | robots near the public | movement, stability, collisions, together with a base standard [27]. **Its battery part I haven't seen** | not known |
| IEC 62115 | electric toys | rechargeable cells to IEC 62133, by a search summary. **A toy for children has rules of its own** | not known |

**None of them asks "what if a cell burns beside a face?" They ask "does it burn when it's abused?"** None of those I could check tests whether one cell sets off the next, either.

**3. What a phone relies on, and what we have**

| | a phone | our head |
|---|---|---|
| cell | made in millions, tested to IEC 62133-2. An estimate: one internal short in 5 to 10 million cells [28]; a patent says 1 to 5 in a million | a maker's cell. **By the maker's documents it's tested to UL 1642 and IEC 62133-2** [30]. A person has to open the certificates |
| protection | two stages, tested with faults | on paper, two stages and a fuse. **Nothing built** |
| charging | tested with one fault | on paper. Off in hardware until audit signs |
| strength | drops from 1 m with a full battery | six drops from 1.5 m planned. **Nothing tested** |
| one cell doesn't light the next | mostly one cell | barriers on paper, test planned |
| gas | goes wherever it goes | way out, filter and pass mark: **more than a phone has** |
| production | every piece checked, recalls possible | **built by hand, no check list for making it yet** |

**4. Where our head is worse than a phone**
- **It's our own pack.** That's the biggest difference, bigger than the gas.
- 18 to 47 W out of 3.6 Wh: 5 to 13 times its capacity per hour. A phone draws a few watts out of 15 Wh.
- Warm place, 40 to 50 °C, for years.
- It's heavier, carried by hand and falls with a robot. The hit is harder.
- A fan inside can spread gas or feed a flame.
- **Children come close, and it talks to them face to face.**
- One person can put a phone down and walk away. A robot may stand between a person and the door.

**Better than a phone:** less energy, a cell type that burns less fiercely, a planned way out, nobody sleeps with it, and charging alone isn't allowed.

**5. Two ways**

| | **A: our strict rule** | **B: like a normal product** |
|---|---|---|
| what | filter, and HF and CO measured at a face when a cell burns | a certified cell or finished pack, and the usual tests |
| shows | **what happens if it goes wrong** | **that it rarely goes wrong** |
| rough cost | 37,000 to 77,000 dollars, a guess | IEC 62133-2 5,000 to 12,000, UN 38.3 2,000 to 7,000 [29]: **7,000 to 19,000.** UL 2054 on top 15,000 to 30,000. The whole robot (62368-1 or UL 3300): no public price found |
| time | not known | 6 to 10 weeks for IEC 62133-2 alone [29] |
| **leaves open** | **how rare a failure is.** Three good runs say nothing about one in a million | **HF at the face, the next cell, our shell with its fan and opening, 47 W in the warm.** If a cell burns beside someone, it's about like a burning phone |
| fits the head? | room only for a small filter | a finished pack that fits and gives 18 W: not searched. Our own pack would need all tests itself |

- B's prices are one battery seller's. Suppliers' lists start lower, others go to 40,000 and more.
- **B isn't "certified cell and done".** The certificate covers the cell, not our pack around it. A pack that's opened or changed loses its own.

**Option C: a finished, certified small LFP pack** (Coordinator, 2026-12-22). It would take away our biggest weakness, the own pack. **Searched in public sheets, none found that does the job:**

| | why not |
|---|---|
| Honcell 1S2P, 12.8 Wh, sheet names IEC 62133-2 and UN 38.3 [31] | 2 A steady. 18 W need about 6 |
| 6.4 V, 600 mAh packs of two 14500, several sellers | 0.6 to 1.2 A steady, one seller says 3 A. 18 W need about 3.5. None with a certificate I could see |
| medical and industrial standard packs (RRC and others) | certified, but not LFP and 44 to 98 Wh |

- **It isn't a surprise:** small LFP packs are made for emergency lights, not for power.
- A maker could build and certify one round our cell. **Then it's their certificate for exactly that pack,** which is B with somebody else's hands. Nobody is asked before Cam says yes.
- **What helps already: our cell seems to have the cell tests.** So B wouldn't have to repeat them, only the pack's.

**Cam's answer, 2026-12-22: "thats fine. we need a battery".** The question was whether "very unlikely to burn, but about as bad as a burning phone if it does" is good enough for a head near people, without a filter, in the shape Cam picked. **So the way below is the plan.** What that doesn't change:
- **No cells in a head near people, in the hand or charging indoors until the tests below have passed** and audit has read this page.
- **First robot: adults only, on the bench and under the support (Cam, 2026-12-22).** Children near a head with a cell: not allowed. The measurement at the face for that case is parked, with its price.
- No lab or maker is asked and nothing is ordered on the strength of this answer. Cam gets asked for that separately.

**The way, by hart and the Coordinator: neither A nor B alone. B, plus the two parts of A that B leaves out and that our design rests on:**
1. three single cells (step 1), so we know what we have;
2. **three runs with the pack in its shell (step 3): it stays at one cell, and flame and gas go out only at the back.**

**Line C on the lab page, the flow of one cell, is worth more than when it was written (Coordinator, 2026-12-22):** the pressure in the head's gas way rests on an estimate, and in the bad case the floor would burst. Only that measurement can replace it. **hart recommends taking it with A and B.** **Price, a guess without a quote: 4,000 to 12,000 dollars together with A and B, up to 20,000 alone.** Only one public figure was found, a seller's guide with 8,000 to 20,000 for a whole test on one kind of cell with gas analysis [32]. C needs no gas analysis. It isn't in the sum below. **A and B are six cells now, so 12,000 to 25,000 instead of the 8,000 to 15,000 for three, also a guess.**

**What it costs, all in one place (2026-12-22). All guesses, no quote, nothing approved, nobody asked:**

| line | what it buys | dollars |
|---|---|---:|
| lab, lines A and B, six single cells | how much gas, HF and heat one cell gives, and how fast | 12,000 to 25,000 |
| lab, line C, together with A and B | how fast the gas flows. The gas way's pressure rests on an estimate until then | 4,000 to 12,000 |
| lab, step 3, three runs in the real tray | flame and gas go out only at the back, nothing else catches fire | 8,000 to 15,000 |
| usual tests for a battery product (IEC 62133-2, UN 38.3) | may be sold and shipped. Perhaps less, if the cell's own certificates count | 7,000 to 19,000 |
| **together** | | **31,000 to 71,000** |

- **The first two lines, 16,000 to 37,000, come first and can stop the rest.** If one cell gives far more than planned, nothing else is spent.
- **No figure at all yet for:** the dangerous-goods review after the lab, skul's own test-gas rig, the hot-floor test, trays and heads that get used up, and approval of the whole robot.
- This replaces the earlier 23,000 to 49,000, which had three cells instead of six and no line C.

The filter is no longer a condition then. **In this head shape there is none.** **What Cam would accept with it: in the rare case that a cell burns, it's as bad for people beside it as a burning phone. Put it down, get out, air the room.** With children there I'd still want step 4, the measurement at the face, before saying yes.

**audit has read this page (2026-12-22, at `fe226ea4`): agreed, with conditions. It lifts nothing: no cells near people, in the hand or charging indoors until the tests have passed.**

- **For children the measurement at the face will most likely fail, and we know that now.** One cell's 123 to 294 mg HF, spread evenly and without a filter:

  | room | HF in the air | our mark, 1.5 over 15 min |
  |---|---|---|
  | 30 m³ | 4 to 10 mg/m³ | 3 to 7 times over |
  | 10 m³ | 12 to 29 mg/m³ | 8 to 20 times over |

  **So in this shape there's most likely no battery near children.** Fresh air lowers it, standing close raises it. The study's own chamber fits: up to 50 ppm, about 41 mg/m³.
- The total can be higher: nobody measured the gases with phosphorus and fluorine.
- **The comparison with a phone is fair for the amount, not for how likely it is.** A phone's pack is tested and made in millions, ours is built by hand.
- **Adults need a mark that can be met, or step 4 decides nothing.** **Decided: at most 5 mg/m³, near children 1.5.** The mark and its source are in 6b.
  - **At 5 a room of 10 m³ fails in every case,** 12 to 29 mg/m³. 30 m³ can go either way, 4 to 10. Spread evenly and without fresh air it takes 25 to 59 m³ to get down to 5, and 82 to 196 m³ for 1.5.
  - **A mark that only holds in a big room isn't a pass for a home (Coordinator).** Bathrooms, small bedrooms and halls are often about 10 to 30 m³.
- **The three runs in the shell are done full and half full,** so six. With one cell they no longer show "stays at one cell" but where gas, flame and heat go. The costs above count three.
- **Three good runs prove little:** up to about 60 % could still fail. **The main protection is that it doesn't start.** So also: every single electrical fault tried on the real board, drops, crush, 26 W warm and with an aged cell, each cell checked on arrival, a check list for building.
- **Rule for people if it smokes or smells:** put it down, get out, air the room, see a doctor even if you feel fine. **Not in cars, lifts or small closed rooms.**

## 7. A cell that lets gas out: noticing it, and what then

2026-12-22, asked by skul and the Coordinator. On paper, nothing measured. **nerv, skul and nogn agree, audit says yes on paper with two additions (below). Not released until multisim and nogn are through too (Coordinator).**

**A slow, cold leak isn't noticed. The head has to be safe without any alarm: no spark and no fan where the gas can reach. The alarm only comes on top.** And even that isn't everything: the cell itself can light its gas.

**How much gas [C]**

| | per cell | from |
|---|---|---|
| lowest | about 0.5 l | median of published LFP tests, 126 l per kWh [2] |
| 18650 LFP, full | about 1.0 l | 0.84 l per Ah [3], for our 1.2 Ah |
| highest | about 1.5 l | up to 61 mmol from a 1.1 Ah 18650 LFP [4, paper not read, charge unknown], at 25 °C. A later review is said to give 32 mmol, 0.8 l, for a full one (search summary, audit) |
| **plan with** | **1.5 l per cell, 4.5 l if all three go** | |

- **It burns from about 4.5 % in air.** Measured 4.5 % with a gas mixed like that of a big LFP cell [5]; calculated 4.7 % for 18650 [3] and 6.2 % as a median [2]. Electrolyte vapour isn't in these figures and may lower it. **Limit for skul's test: 1.1 %,** a quarter of it.
- **So one cell can make about 33 l of air burn.** No head holds that much, so near the cells the gas can always burn. The answer is getting it out and no spark in its way, not thinning it inside.
- **How long it takes: nobody has published it for these cells.** For the test: the 1.5 l once in 1 s, once in 10 s, once in 60 s.
- **CO2 alone sinks, this gas mostly rises:** about 20 g per mol by its make-up, air has 29. **One run with 40 % CO2 and 60 % helium,** which weighs the same, and one with pure CO2, for the heavy electrolyte vapour. Both cold. The real gas is hot and rises more.

**What the board can notice**

| sign | how fast, by hand | how sure |
|---|---|---|
| **hot gas in the tunnel:** a small bead sensor at each end, over 90 °C | about 1 s after the gas comes | good for a hot, fast release, **blind for a cold one.** Nothing else gets that hot there. **New: two sensors, four thin wires** |
| **a cell over 75 °C** (one sensor per cell; off at 53 °C long before) | before the gas, if it heats slowly: LFP cells opened at about 157 to 168 °C [3]. A sensor on the outside lags 10 to 30 s, so after it in a fast case | good |
| one cell drops 0.5 V against the others within 1 s, without a load step | 0.3 to 0.5 s | weak alone: a loose sense wire looks the same. With slow heating it can come first: in one study the voltage dropped at 131 to 141 °C, before the cells opened [3, table 4, to check] |
| a flap opens (contact, skul) | at once | weak alone: a hand or a fall opens it too |
| pressure | – | no: the tunnel is open at both ends, and doors make pulses too |
| gas sensor | seconds to a minute, depends on the place | not as the only one: needs a heater and warm-up, drifts, reacts to cleaning spray |

**Two levels**
1. **"Maybe": one weak sign. Only the fan stops,** for 30 s at most. Costs nothing if it's wrong.
2. **"Gas": one good sign, or two weak ones within 10 s.** Everything below, and it stays until a person has looked at it.

A sensor that's broken or unplugged reads out of range. That's a fault with a message, never "gas".

**How often a false alarm: no figure, nobody can calculate it.** By design no single broken wire gives level 2. To count on the bench and in the first 100 hours of running. If level 2 ever comes wrongly in that time, the levels change.

**What happens at "gas", without the Orin**

| when | who | what |
|---|---|---|
| 0 | our board | the gas wire goes to "gas" |
| at once | nogn | straight from the wire: fan off, a seat wire to ground. `U37` sends "gas" on CAN, the rest of the head goes off about 0.3 s later |
| a few ms later | nerv | its hardware switches the head's 48 V and the neck motors off (3.3 ms, nerv confirms), so the neck coil is dead too. **By CAN as a second way, within 0.2 s.** It stays off across a restart, until a person confirms |
| 0.5 s, not earlier | our board | opens both switches, without current by then |
| after that | nerv | **stops walking, arms down, sits down where it is.** The chest pack is fine, so there's time: nerv's own hardware timer cuts the limbs after 60 s. *Proposed by nerv, I agree:* the body's blowers go off too, so they don't spread the gas |
| at once | nerv or body | "keep away": **the head is dark and silent by then, so light or sound has to come from the body.** nerv drives the panel's light and beeper by itself, no text. The pattern is for nerv and kore to agree. Dark if the chest pack fails too |

**The wire: one more in the pack's lead (second version, after audit's review, 2026-12-22)**

| voltage at nogn | meaning | what nogn does |
|---|---|---|
| under 0.45 V | cut, or pack dead | no start. While running: **fan off for 30 s, once,** no new step, sit, report. The cell may have killed our board before "gas" got out |
| 0.45 to 1.2 V (0.96) | fine | |
| 1.2 to 1.7 V | fault on the wire | as "maybe" |
| **1.7 to 2.15 V (1.92)** | **gas** | everything off |
| over 2.15 V (2.87) | maybe | fan off, 30 s at most |

- **Made by a small two-channel buffer, not by the processor's own pins.** Reason 1: a pin of this processor without a driver can sit at about 2.2 V by itself (RP2350 sheet, erratum E9), and that would be "gas". Reason 2: only a separate chip can lose its supply with the heartbeat. Candidate: TI SN74LVC2G34, which allows signals on its inputs while it has no supply; its two inputs and its two outputs aren't neighbours. Inputs with 4.7 kΩ to ground. Sheet read by audit: signals allowed at 0 V supply, 10 µA at most each.
- **Its supply has to go away quickly (audit):** on the way down "maybe" passes through "gas", between 2.47 and 1.95 V of supply. Less than 5 ms for that, so a discharge resistor and only a small capacitor there.
- **`A` through 2 kΩ, `B` through two 2 kΩ side by side, 4.7 kΩ to ground, on our side of the plug.** Fine: A high, B low. Gas: A low, B high. Maybe: both high. With 1 % resistors, 3 % on the supply and nogn's 100 kΩ: 0.92 to 1.00, 1.87 to 1.96, 2.79 to 2.96 V.
- **Why the 4.7 kΩ sit on our side:** then a bad contact in the plug hardly changes the level at nogn. With them at nogn 1.5 kΩ of contact would turn "gas" into "fine" (audit).
- **Single faults, by hand (audit's table, with the doubled resistor):** none turns "fine" into "gas". One of the two resistors at `B` open: 1.35 V, a fault. The two outputs shorted together: 1.45 V, a fault. Wire to 3.3 V: maybe.
- **What still looks "fine": `A` stuck high or `B` stuck low.** Then "gas" comes out as "maybe" or "dead", and the fan still stops. Only the test at each start finds them.
- **A hung program reads as "dead" after 0.20 to 0.6 s,** because the buffer hangs on the heartbeat's switch. **The main loop may only make its heartbeat if the gas readings are fresh, 0.5 s at most.** Otherwise a hung sensor reading would say "fine" for ever.
- **From nogn:** a window of two comparators for "gas", because it's a middle level now, and the 10 ms delay in hardware. The program that measures the wire has to be behind a buffer or a low resistance too, so that its own pin can't lift a cut wire.
- **"Maybe" and then "dead" within 1 s is gas:** nogn does it by program (`U36` or `U37`), no memory in hardware. It's the second way only, and the fan is already off. Audit agrees, on condition of a test with `U37` stopped on purpose at "maybe" and at "dead".
- **Not beside the "may charge" wire in the plug,** which can sit at 2.5 V. What a short between the two does gets worked out once both circuits exist.
- **Test at each start, without a bypass:** our board sends "gas" for 5 ms, then "maybe" for 5 ms, both shorter than nogn's 10 ms, so nogn's hardware must not react. Our processor measures the voltage on our side, nogn's `U37` on theirs. Our side checks against narrow limits, 0.92 to 1.00, 1.87 to 1.96 and 2.79 to 2.96 V (audit): an open 4.7 kΩ gives 1.09 V, which looks fine at nogn, but then "gas" arrives as "maybe". Our pulses are 4 to 6 ms, nogn's delay at least 7 ms at its worst. nogn wants to test its comparators at every start and proposes how. **It doesn't test nogn's comparators and their delay;** those need their own test with nerv's agreement. Open.
- "Gas" needs three readings in a row, 0.1 s apart.
- One weak sign that stays, such as a flap left open, gives "maybe" once and then only a message.
- **What stays charged on nogn's board: about 43 mJ** (nogn), enough to light this gas if something shorts. No contact opens there.

**The chest pack gets the same question later.** There the pack can't just switch off, because the robot stands on it.

## Open

1. **`Q1`'s gate check and the faster `Q2` check: before any layout** (Coordinator). `Q1`'s is drawn, audit and multisim are next.
1. Gas: levels, wires and times with nogn, nerv and skul (section 7).
2. An authorised seller with fresh cells.
3. Bench, once an order is allowed: voltage at 8.6 and 5.8 A at 0, 10 and 23 °C, new and aged. nogn's highest total resistance at half charge: 174 mΩ for 70 W, 209 for 58, 259 for 47, 338 for 36, 675 for 18. Resting voltage at 10, 20 and 50 %.
4. skul: the final place for both boards, after Cam has picked the shape. The button's slot with its light.
5. `F5`: still no sheet for a part above 12 A. New demand: 15.3 V.
6. Whether transport needs a real break in the line.
7. **Then** the loon, the trial placement and a new layout. The board on main stays do-not-order.

[1] Lugaresi et al., Fire Safety Journal 162 (2026) 104750, open access.

[2] Bugryniec et al., Journal of Energy Storage 87 (2024) 111288, open access: <https://eprints.whiterose.ac.uk/id/eprint/227052/>. All shapes and sizes of cell together.

[3] Howard et al., Batteries 12 (2026) 394, open access: <https://www.mdpi.com/2313-0105/12/10/394>. 1.5 Ah 18650. 0.84 l per Ah and the calculated 4.69 % confirmed in the text by audit. **Opening temperatures, voltage drop and gas mix are from a machine reading of tables 3, 4 and 6: a person has to check them.** It doesn't say at which temperature the litres count.

[4] **NOT READ.** Golubkov et al., RSC Advances 5 (2015) 57171: <https://doi.org/10.1039/C5RA05897J>. The figure comes from a search result. It counts as unconfirmed until somebody has read the paper.

[5] Wang et al., Batteries 10 (2024) 423, open access: <https://www.mdpi.com/2313-0105/10/12/423>. 120 Ah cell, gas mixed again from bottles, without CO2.

[6] Larsson et al., Scientific Reports 7 (2017) 10018, open access, read: <https://www.nature.com/articles/s41598-017-09784-z>. Tables 1, 2 and 4, figure 2a. Types D (3.2 Ah) and E (8 Ah) are the round LFP cells.

[7] NIOSH pocket guide, hydrogen fluoride: <https://www.cdc.gov/niosh/npg/npgd0334.html>. 6 ppm (5 mg/m³) for 15 minutes, 30 ppm immediately dangerous, 1 ppm = 0.82 mg/m³.

[8] NIOSH pocket guide, carbon monoxide: <https://www.cdc.gov/niosh/npg/npgd0105.html>. 200 ppm (229 mg/m³) at no time to be exceeded, 1,200 ppm immediately dangerous.

[9] Maxwell data sheet 3003123-EN.2: <https://maxwell.com/wp-content/uploads/2024/05/3003123-EN2_ds_Std.-2.7V-100F_20200908.pdf>.

[10] Mazloomian et al., Energy Storage Materials 76 (2025) 104115: <https://ora.ox.ac.uk/objects/uuid:cc45ddb4-9c28-4ce6-953e-5d6790bebac7>. Read in parts. 25 F cells. The cyanide is from an older study it quotes (Hund et al.), not read.

[11] Maxwell safety sheet 3000389-EN.2, an older one for the family, not for this exact part.

[12] HSE, EH40/2005, table 1: <https://www.hse.gov.uk/pubns/priced/eh40.pdf>. HF 1.5 mg/m³ for 8 hours, 2.5 for 15 minutes; acetonitrile 68 and 102; hydrogen cyanide 1 and 5.

[13] Maxwell BOOSTCAP product guide 1014627.1 (2009), 5.2, figure 4: <https://maxwell.com/wp-content/uploads/2021/08/PG_boostcap_product_guide.pdf>. For the MC cells.

[14] KYOCERA AVX PrizmaCap overview: <https://kyocera-avx.com/docs/FastFacts/prizmacap-fastfacts.pdf>. Cold: a search summary of a study in which the resistance rose from 135 to 876 mΩ between 60 and -40 °C, not read.

[15] **Read only as a search summary.** The 2 to 13 h are from a review of cases; the UK incident guide gives 3 to 12 h after swallowing: <https://assets.publishing.service.gov.uk/media/6749d89324108edc3c8cecb6/Incident_management_acetonitrile.pdf>. For breathing it in there's little.

[16] CDE (Knowles) DSF series, 3 V: <https://www.cde.com/resources/catalogs/DSF.pdf>. Sizes, weight, resistance, end of life after 1,000 h at 65 °C and 3 V: 30 % less capacitance, twice the resistance from 100 F up; for the smaller ones the sheet allows up to four times.

[17] Cottcell IFR14500, 600 mAh, sold by Conrad: <https://asset.conrad.com/media10/add/160267/c1/-/en/001890082DS01/datenblatt-1890082-beltrona-fr14500-spezial-akku-14500-lifepo-4-32-v-600-mah.pdf>. Read in part.

[18] **Summary only, paper not read.** Comparative study on 14500, 18650 and 26650 LiFePO4 batteries, Journal of Energy Storage: <https://www.sciencedirect.com/science/article/abs/pii/S2352152X19312976>.

[19] **Search summary only.** Catalytic oxidation of CO at high humidity, US report ADA087206: <https://apps.dtic.mil/sti/tr/pdf/ADA087206.pdf>.

[20] Thesis, KTH, read in part: <https://kth.diva-portal.org/smash/get/diva2:1798314/FULLTEXT01.pdf>.

[21] Claassen et al., part 3, Batteries 12 (2026) 193, open access: <https://www.mdpi.com/2313-0105/12/6/193>. Cells heated on a hot plate until they went off, at least three of each. **LFP: round 18650 from LithiumWerks, 3.63 Wh; part 1 lists the APR18650M1B sheet, so it's almost certainly our cell.** HF 34 mg/Wh when full, 67 to 73 at all other charges; CO 14 to 26. LCO pouch, 9.25 Wh: HF 9 to 15, CO 12 to 17. Solvent vapour of LFP 555 to 924 mg/Wh when not full. Read by machine in part, a person should check the tables.

[22] The same, part 2, Batteries 10 (2024) 366: <https://www.mdpi.com/2313-0105/10/10/366>. HF by another method: 39 to 81 mg/Wh for LFP, 10 to 14 for LCO.

[23] Test report of a pack to IEC 62133-2:2017: <https://cdn.flipperzero.one/TSZ22010003-Amd01__IEC_62133-2017_TR-2.pdf>. An example.

[24] MET Labs, 2018: <https://metlabs.com/battery/top-3-standards-for-lithium-battery-safety-testing/>.

[25] Test report of a hand-held device to IEC 62368-1: <https://cdn.socketmobile.com/sitefinity-assets/docs/default-source/downloads/product-support/s700-safety-test-report.pdf>. An example, marked "children likely present".

[26] <https://www.spilma.com/en/guides/iec-62133-un-38-3-battery-safety-transport>.

[27] <https://keeprobots.com/notes/ul-3300-service-robot-certification/>. A service firm's page.

[28] **Search summary only.** <https://www.sciencedirect.com/science/article/abs/pii/S0378775311006185>. An estimate, not counted.

[29] A battery seller's guide, 2026: <https://www.ufinebattery.com/blog/essential-guide-to-battery-certification-types-costs-timeframes-and-standards/>.

[30] **Search summary only, documents not opened.** LithiumWerks' UL 1642 certificate and EU declaration for the APR18650M1B, both on lithiumwerks.com.

[31] Honcell 1S2P 3.2 V 4,000 mAh pack: <https://www.honcell.com/Public/Uploads/uploadfile/files/20240823/DATASHEETHCF18650ZC1S2P3.2V4000mAhPACK2024EDRE01.pdf>. Read in part.
[36] Hohendorff and others, J. Biomech. 2011, abstract only: <https://wbldb.lievers.net/10023916.html>.
[37] Behrens and others, Frontiers in Robotics and AI 2022, people of 16 to 67: <https://www.frontiersin.org/articles/10.3389/frobt.2021.667818/full>.
[38] By search summary, sheet not opened: ADXRS642, <https://www.analog.com/en/products/adxrs642.html>.
[39] Silicon Sensing CRM100/CRM200, flyer: 5 to 160 Hz, analogue output, both directions, 10 mm square: <https://sensorsandpower.angst-pfister.com/fileadmin/products/datasheets/191/CRM100-200_1640-21436-0008-E-1018.pdf>.
[33] By search summary, sheets not opened: 450 °C in air, <https://blog.projectmaterials.com/quick-answers/gaskets-bolts/what-is-graphite-sheet-gasket/>; 370 °C for Flexicarb RGS3, <https://www.scribd.com/doc/300941648/Flexicarb-RGS3-Datasheet>.
[34] By search summary: Trelleborg HMF60, mica on expanded stainless steel, <https://www.trelleborg.com/en/seals/products-and-solutions/flat-gaskets/hmf60-series>; Durlon HT1000, <https://gasketresources.com/durlon-ht1000-high-temperature-gasket/>.
[35] <https://www.law.cornell.edu/cfr/text/49/173.185>, read 2026-12-22.
[32] Sunlith Energy, guide to UL 9540A, 2025, no method given for its prices: <https://sunlithenergy.com/2025/09/page/2/>.
