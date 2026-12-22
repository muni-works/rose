# hart BMS — our own battery management (rev A, paper design)

Status: design only. Nothing ordered or fabbed. Prices are estimates [est] unless cited.
The Daly K-series boards stay on the prototype packs until a hart BMS passes the test plan in §9.

## 1. Why build our own

- **Regen.** A Daly board drops the charge path with no warning when the pack is full, cold, faulted or pulled. The bus then has no sink (see the torc and nogn notes). hart warns the robot first, over CAN, and drives the regen limit itself (§5).
- **One protocol.** hart speaks the same CAN conventions as nerv and torc, instead of being polled on 0x90–0x98.
- **One family.** One BQ76952 AFE handles 3–16S, so mini, head, pro and max share one chip and one firmware.
- **Traceability.** Serial number, cycle count, fault log and an auth challenge are needed for the shop and for warranty.
- **Cost and fit.** About $20–35 per board at volume, against about $40–60 for a Daly, and the board is shaped to our case.

## 2. Variants

| variant | packs | cells | FETs | trip, 1 s / 100 ms (§4) | interface |
|---|---|---|---|---|---|
| hart-bms-hv | pro, max | 12S | 4+4 high-side N-channel, back-to-back | 28 A for 5 s on a 30 A lead, pro 68 / 80 A, max 104 / 120 A; same board, pro has fewer FETs and a lower fuse | isolated classic CAN 250 kbit/s + AS150U |
| hart-bms-lv | head (mini parked, below) | 3S | 1+1 | 10 / 20 A | HDQ/I²C + XT30 (head: nogn rev C pinout) |

Both variants use the same AFE, MCU and firmware, with different build options. The head pack's charger (BQ25713) stays a separate block on hart-bms-lv. It is fitted only on head boards.

**The mini variant is parked (2026-12-22).** It can't work as drawn:
- **Cell count.** The mini pack is 2S1P (`README.md`, `DESIGN.md`), but hart-bms-lv is wired for 3S and the BQ76952 covers 3–16S (§3). A 2S pack needs a different AFE.
- **Current.** The mini was meant to peak at 40 A, which is exactly the board's short-circuit trip (80 mV across 2 mΩ). Its 20 A continuous is above the 10 A / 1 s trip.

**Trip levels are not continuous ratings.** Four separate limits apply to pro and max:

| limit | pro | max | source |
|---|---|---|---|
| pack, continuous (sealed, +15 K) | 7.3 A | 12.2 A | estimate, `DESIGN.md` §2 |
| connector (AS150U-F, pack side) | 70 A; 140 A for 1 min | same | Amass sheet, `SOURCES.md`; the board-mount half is 80 A / 100 A |
| board copper, design target (not built or tested) | 60 A steady, 150 A peak | 100 A steady, 250 A peak | `electronics/hart-bms-hv/DESIGN.md` |
| BMS trip, on a 30 A lead | 28 A / 5 s, 68 A / 0.4 s, 80 A / 100 ms | 28 A / 5 s, 104 A / 0.4 s, 120 A / 100 ms | §4 |

The sustained trips keep the connector under 70 A with tolerance (`electronics/hart-bms-hv/PROTECTION_REVIEW.md`). nerv's own XT90(2+2) is rated only 30 A, 60 A for 1 min, so on a nerv robot the lead is the weakest part. Packs on that lead get a lower setting, 28 A for 5 s, and for now every pack is fixed at it; not final until nerv's limits exist (same file, "Packs on a 30 A lead"). Mini only: the full robot gets its own power layout and a bigger connector later.

## 3. Block diagram

```
cells ─┬─ BQ76952 AFE (V/cell, I, 3× NTC, FET drive, balance) ── I²C ── RP2350
       ├─ BQ7718 2nd-level OVP ── blows the 3-terminal chemical fuse (SFH) — no firmware in path
       └─ shunt 0.5 mΩ (hv) / 2 mΩ (lv)
P− ── shunt ── pack P−
P+ ── MIDI fuse (pro BF1 100 A / max BF1 125 A, DESIGN.md §3) ── 3-term fuse (lv only) ── CHG FETs ⇄ DSG FETs (high-side, common drain) ── AS150U P+
precharge: P-FET + 1.5 kΩ into the robot input, 500 ms timeout (proposed), before DSG on
RP2350 (PIO CAN) ── isolated CAN (ISO1042) ── classic CAN 2.0B 250 kbit/s to nerv ; S3 = first-break sense ; S4 = CAN_GND, joined to P− with S3 inside the robot-side plug
```

- **AFE:** BQ76952. It covers 3–16S, has a built-in coulomb counter, and drives the CHG/DSG FETs directly, with hardware OV/UV/OC/SC protection that does not depend on the MCU. Short-circuit trip is under 200 µs [TI datasheet class].
- **Second level (lv):** BQ7718 (OVP-only), driving a Dexerials SFH-class 3-terminal fuse. This blows permanently if the cells overcharge while the AFE and FETs have failed.
- **Second level (hv):** BQ77216, which sets its own latch and opens both FET banks without the AFE or MCU. **The robot loses power and may fall when it trips**, and it stays off until someone clears it by hand. It doesn't protect against a shorted CHG FET. Not simulated or built: see `electronics/hart-bms-hv/PROTECTION_REVIEW.md`.
- **MCU:** RP2350, already used in mcu/, so the toolchain and Embassy are shared. It runs CAN, SOC estimation, the regen logic, logging and auth.
- **FETs (hv):** 8× 100 V, 1.5 mΩ-class TOLL MOSFETs, high-side. Combined R about 0.75 mΩ per direction. At 12 A continuous that is about 0.1 W; at 60 A about 2.7 W, spread across a copper plane.
- **Precharge:** done in the pack, so robot-side hot-swap inrush limiting becomes optional. nerv keeps its own for safety.
- **Balancing:** passive, through the AFE at 50 mA. Active balancing isn't worth it at 1–2P.

## 4. Protection table (P50B, robot mode)

| fault | level 1 (AFE + FW, recoverable) | level 2 (HW, permanent) |
|---|---|---|
| cell OV | lv: 4.20 V, 0.25 s → CHG off. hv: 4.25 V, 0.5 s, because the charger's full setting of 50.4 V is 4.20 V a cell. Regen is told to stop at 4.18 V before that (§5) | lv: 4.30 V → BQ7718 blows the 3-term fuse. hv: 4.30 V, 2 s → BQ77216 latches both FET banks off; the robot loses power |
| cell UV | 3.0 V at rest → DSG off after a warning (hv: §5a), by hart's own firmware (nerv has none yet, so nothing else holds this limit); AFE opens at 2.53 V without firmware; 2.5 V → ship mode | — |
| charge OC | 25 A pro / 50 A max for 1 s | MIDI fuse |
| discharge OC | 28 A / 5 s (really 27.0–29.0 A, 4.9–6.1 s); pro 68 A / 0.4 s, 80 A / 100 ms; max 104 A / 0.4 s, 120 A / 100 ms. hv also has an own stop at an average of 33 A ± 2 over about 3 s, without AFE or processor (drawn, not simulated). **The robot loses power and may fall** | MIDI fuse |
| short | AFE SCD under 200 µs | MIDI fuse |
| temp, charge | under 0 °C: limit to C/10 (P50B allows −20 °C); under −10 °C: CHG off; over 45 °C: CHG off | — |
| temp, discharge | hv: `sit_now` at 48 °C, DSG off at 50 °C in the hottest cell (§5a); lv: 57 °C | — |
| FET over-temperature | NTC on the FET plane, over 100 °C → off | — |

## 5. Regen contract (the main reason this exists)

**Today no regen reaches the pack.** nerv has no brake, and its input diode blocks current back into the pack, so braking energy raises the robot's bus instead. nerv is designing a hardware brake. The rules below are the requirement if nerv later gets a two-way input.

The pack never surprises the bus.

1. **Advertise the limit.** The pack broadcasts `charge_limit_A` at 20 Hz (every 50 ms), derived from SOC, cell V, temperature and FET state. Robots must cap regen to it. This replaces the fixed 5/10 A caps in nerv firmware. *Locked by Cam 2026-12-22.* 20 Hz is fast enough because:
   - torc treats the relayed limit as stale after 100 ms, so one lost frame is tolerated and two in a row clamp regen to 0.
   - The inputs that drive the limit (cell V, temperature) refresh about once per second in the BQ76952.
   - The 500 ms warning in step 2 dwarfs a 50 ms frame period.
2. **Give a warning first.** Before any planned charge-path opening (OV approach, temperature, cold), the pack sets `charge_limit_A = 0` and `regen_ending = true`, then waits 500 ms before turning CHG off. The robot brakes or derates during that window.
3. **Fail safe on unplanned events** (short, AFE hard fault). These can't be warned about. A robot-side brake or clamp is needed (nerv has none yet), sized for full regen. hart reduces how often the clamp is used; it doesn't remove the need for it. **The clamp belongs on nerv/limbic, which own the motors.** nogn drives no motors; it has an SMAJ58A + 59 V eFuse on its 48 V input and only reads hart-can.
4. **Keep 50 mV below the backup protection.** The backup can trip as low as 4.25 V (chip outside 0–60 °C), so no cell may pass 4.20 V while regen flows, at any temperature. `charge_limit_A` is worked out from the highest cell's resting voltage, in amps per cell (max has two in parallel, so double it):

   | coldest cell | cell at 4.05 V or less | 4.10 V | 4.15 V (robot full) | 4.18 V or more |
   |---|---|---|---|---|
   | 10 °C or more | 5 A | 4 A | 1.5 A | 0 |
   | 0 to 10 °C | 2 A | 1.3 A | 0.5 A | 0 |
   | −10 to 0 °C | 0.5 A | 0 | 0 | 0 |
   | under −10 °C | 0 | 0 | 0 | 0 |

   - Between columns, interpolate. Over 45 °C: 0.
   - These assume 20 mΩ per cell when warm (the sheet says 12.8 mΩ at half charge) and 60 mΩ from 0 to 10 °C. The cold figure is a guess: measure it before use.
   - Whatever the table says, the limit goes to 0 at once when any cell reads 4.18 V, and comes back below 4.15 V. The 20 mV to 4.20 V covers the AFE's reading error.
5. **A full or cold pack takes almost nothing.** The robot must be able to stop safely with `charge_limit_A` = 0. A missing or stale frame also means 0.

## 5a. Limits and warnings for the robot (hv, the mini's 12S1P pack)

*Proposed by hart, 2026-12-22, for torc, nerv and rose. No firmware, nothing measured. Every current is at the pack, with the head and nerv's own logic in it (about 4 A).*

**Warning before switching off**

| reason | what the robot sees first | from there to off |
|---|---|---|
| empty, or the weakest cell low | `discharge_limit_A` falls for minutes, then `sit_now` | **60 s or more** |
| cells too hot | a 5-minute heat warning, then `sit_now` at 48 °C | off at 50 °C (Coordinator), **but not in the first 20 s after `sit_now`:** a bad cell gets from 48 to 50 °C in 10 s at 18 A, in the middle of the sit. From 55 °C at once. After sitting down it draws little, so normally 60 s or more |
| pack's processor hung | its messages stop. nerv counts 300 ms | **20 s at least, under 24 s** (decided; was 40 s). The robot's worst case is 14 to 16 s, by lymb's and nerv's estimates |
| more than 28 A | `overload`, within about 0.5 s | **about 4 s, from the 28 A on.** Going under 27 A cancels it |
| average over 60 s too high | `overload` at 27 A | off at 28 A, depends on the load |

- **60 s is provisional:** it has to be at least 1.5 times putting a load down plus sitting, so 21 to 24 s. **Decided: 10 s after the warning both arms are down, load put down or not,** then the robot sits. The gripper may let go if there's nowhere to put it, hand as low as it gets, never over a person. 60 s at 15 A cost about 5 % of the charge.
- **During the first 20 s of it the pack allows, as running averages, 19 A over any 10 s, 23 A over any 4 s, 26 A over 0.3 s and 28 A over 0.2 s** (19 and 28 asked for by rose; no more than 630 W over 10 s and 900 W over 0.2 s). After that 15 A over any 10 s. **With an aged pack at 48 °C and 18 A for all 20 s, by hand: 50 °C at the end (52 with one bad cell), and 36.9 V at nerv now, 34.5 V with set B.** rose's simulated worst case: 14.4 A while the arms come down, then 15.3 A while sitting, 24.5 A for 0.2 s if both arms jam. Only then the limit goes to 0 and the FETs open. If the robot reports that it sits, sooner.
- **For overload no warning can be long enough to sit.** The answer to it is less current, within 3 s.

**No warning possible, off at once:** short circuit; 59 to 77 A for 0.4 s; 71 to 89 A for 0.1 s; a cell under 2.53 V for 0.25 s; a cell over 4.30 V for 2 s; the pack's 5 V or 3.3 V gone; an average of 33 A ± 2 over 3 s (how long that leaves: table in "Open before the robot walks freely"); the pack pulled out; a fuse; any broken part in series. **So the robot has to survive a sudden loss of power anyway.**

**Drawing**
- **26 A for as long as it likes, at most 4 s above it, at most 1 s above 38 A, never more than 55 A.** Less when empty, old or cold.
- **New: the limit keeps nerv's input at 35 V or more.** Later 33 V, see "Two sets of levels" below. The table in `PROTECTION_REVIEW.md` ("Falling limit") allows 2.7 V a cell, so **31.9 V** at nerv, too low for nerv and the head. It stays only as the cells' own limit.

  | pack at rest | new, warm (157 mΩ) | aged, 10 °C or more (243 mΩ) | 0 to 10 °C (723 mΩ, a guess): no walking |
  |---|---|---|---|
  | 48 V | 55 A | 45 A | 15 A |
  | 46 V | 55 A | 38 A | 13 A |
  | 44 V | 47 A | 31 A | 11 A |
  | 42 V | 37 A | 24 A | 8 A |
  | 40 V | 26 A | 17 A | 6 A |
  | 38 V | 16 A | 10 A | 4 A |
  | 36 V | 5 A | 3 A | 1 A |

  (rest voltage − 35 V) / (1.15 × resistance + 10 mΩ for lead, FETs and fuse). 157 and 723 mΩ are 13 and 60 a cell, 243 is 20.
- **So `sit_now` comes while the sit's 23 A are still possible:** at 39.8 V at rest new and 42.1 V aged, half a volt of it for the 60 s (estimate). That replaces 36.0 and 38.0 V as the point where the robot has to be sitting. Walking stops at 42.1 and 45.8 V as before.
- **No limit from the pack (no message):** nerv may go on with its last value for 300 ms, then sit with at most 23 A in all, so about 19 A for the motors. **24 A isn't safe then:** an aged pack at 42 V only allows 24 A in all.
- **Lowest voltage at nerv's input with a healthy pack and the robot inside its limit: 35 V, later 33 V and 32 V while sitting down.** Aged, cold and nearly empty too, because the limit falls instead. **At the pack's own plug a few tenths more.** If the measured resistance is off by more than the 15 %, lower: 31.9 V is the floor the cells set.

- **What sitting earlier costs, read off the public P50B curve, ±3 points:**

  | | charge left at the new point | at the old one | cost |
  |---|---|---|---|
  | new, 39.8 instead of 36.0 V | 24 % | 9 % | **15 % of a charge** |
  | aged, 42.1 instead of 38.0 V | 39 % | 17 % | **22 %** |

  **Walking loses nothing by it,** because it stops at 42.1 and 45.8 V anyway. Standing and arm work lose it. The walking limits themselves already contain the 35 V: with 33 V walking gains about 3 minutes (20 to 23 new, 9 to 12 aged).
- **Two sets of levels (Coordinator, 2026-12-22).** Only a head without charged cells needs the 35 V (nerv). With charged cells in the head nerv takes 33 V walking and getting up, 32 V sitting down.

  | pack at rest | set A: 35 V | set B: 33 V, sitting 32 V |
  |---|---|---|
  | `sit_now`, new / aged | 39.8 / 42.1 V | **37.4 / 39.7 V** (was 36.9 / 39.2) |
  | walking stops | 42.1 / 45.8 V | 40.1 / 43.8 V |
  | getting up allowed from | 41.3 / 44.0 V | 39.3 / 42.0 V |
  | charge left at `sit_now` | 24 / 39 % | about 15 / 25 % |
  | **cost for standing and arm work, against 36.0 / 38.0 V** | 15 / 22 % of a charge | **about 6 / 8 %** |

  - **A is the start and the fallback.** B counts only after nerv's bench row 82 has passed, and only while nerv tells the pack that the head's cells can carry it. Message missing for 1 s, cells empty, cold or not there: A. *Proposed:* one bit in 0x370, with a running number.
  - **If the head's cells drop out while the pack is already between the two sets,** `sit_now` comes at once. The head may then go dark during the sit, and nerv sits the robot down alone. That takes two things at once, an almost empty pack and a failed head pack.
  - **The weakest cell counts, not only the sum (nerv, 2026-12-22).** `sit_now` also comes as soon as any cell at rest is under 2.7 V + 23 A × 1.15 × its own measured resistance: 3.23 V at 20 mΩ, 3.36 V at 25, 3.76 V at 40. **Or under 2.6 V + 28 A × the same, if that's higher** (3.89 V at 40 mΩ), for the moment both arms jam. Otherwise a 40 mΩ cell would fall to 2.35 V during the sit, and the pack switches off under 2.53 V after 0.25 s. The falling limit uses the same rule.
  - **Both arms jam while they come down (lymb): 860 W for 0.2 s, an upper bound.** At constant power, by hand, with half a volt already gone since `sit_now`:

    | | set A, new / aged | set B, new / aged |
    |---|---|---|
    | voltage at nerv | 34.6 / 34.4 V | 31.7 / 31.2 V |
    | current | 24.9 / 25.0 A | 27.1 / 27.5 A |
    | 30.7 V reached at | 45 / 38 A | 33 / 29 A |

    **900 W for 0.2 s, the new limit:** set B aged ends at 30.7 V and 29.3 A, new at 31.4 V. **No margin left there;** with set B the head's own cells carry a dip like that, which is why it's allowed. Set A stays at 33.9 V or more. **Both arms jamming during the sit without lowered arm limits (rose: 36.2 A, 1,160 W) doesn't fit:** 26.6 V with set B aged. So nerv lowers the arms' torque limits at the start of the sit and reads them back, 10 to 20 ms (nerv). Then it's between 23.6 A (nerv, 755 W) and 27.7 A (rose's worst case, 887 W) at 32 V. The 900 W stay the limit. lymb: with the lower limits the arms still get down in 3 to 6 s, simulated.

    **nerv accepts 30.7 V for 0.2 s only with charged cells in the head** (2026-12-22): the head's 48 V switch is at its edge there. Cells empty or missing: 35 V, set A.

    30.7 V is where the head's input switch may let go. B was 0.5 V lower before, and an aged pack would have ended at 30.6 V. None of the pack's stops trips: the first needs 27 A for 4.9 s.
  - **Under 10 °C this doesn't hold.** With the guessed 723 mΩ even a full pack gives only about 630 W at 30.7 V. So under 10 °C: no walking, **no getting up and no load on the arms,** and `sit_now` if it gets that cold while standing. Until the resistance is measured in the cold.
  - B stays above the cells' own floor (31.9 V at nerv), by 0.6 V while sitting; only the jam goes under it, for 0.2 s. So B needs the pack's real resistance measured first.
- **When normal walking reaches 48 °C, by hand:** 11 A warms the cells by 1.0 to 1.3 K a minute new, 1.6 to 1.9 aged. With cells at room temperature at the start, a whole walk down to the voltage limit (20 min new, 9 aged) fits **up to about 22 to 28 °C new and 31 to 34 °C aged.** Above that heat ends the walk first. A pack that comes warm off the charger has less.

**Charging back (braking)**
- **Today 0 A.** nerv's input blocks it. The table in §5 (5 A at most, falling to 0 when full, cold or over 45 °C) counts only once nerv lets current in.

**How fast the limits fall**

| | falls | rises |
|---|---|---|
| `discharge_limit_A`, charge, temperature, age | at most 2 A per second | at most 2 A per second |
| the same, with `sit_now` | in one step to 23 A for 4 s, 15 A otherwise | not before a restart |
| the same, at the end of the warning | to 0, 500 ms before the FETs open | |
| `charge_limit_A` | may drop to 0 in one step, 500 ms before the FETs open | at most 1 A per second |

- **The robot should follow within 300 ms.** Frames come every 50 ms. No frame: charging 0 after 100 ms, drawing: sit after 300 ms.
- **Two new flags in 0x300,** five of its eight are in use. *Proposed:* bit 5 `sit_now`, bit 6 `overload`, bit 7 stays free.

**Open before the robot walks freely (Coordinator, 2026-12-22): the whole robot off instead of one limb**
- Accepted only while it hangs from its overhead support. nerv opens a limb's port before the pack's earliest trip where it can.
- **How long the pack holds at the least with the 33 A ± 2 stop (drawn, not simulated),** by hand:

  | total | from 11 A before, walking | from 18 A | from 26 A |
  |---|---|---|---|
  | 33 A | 5.5 s | 4.6 s | 2.9 s |
  | 36 A | 3.7 s | 2.9 s | 1.6 s |
  | 40 A | 2.7 s | 2.1 s | 1.0 s |
  | 45 A | 2.0 s | 1.5 s | 0.7 s |
  | 55 A | 1.4 s | 1.0 s | 0.44 s |

  From 27 A up the AFE opens after 4.9 s at the least.
- **nerv shortens its limb ports from 2.4 to 1.1 s at most, 0.62 s at the least** (planned, not drawn; whether the timer empties between two stumbles is open). A port only counts for one limb over 14.9 to 16.5 A. **So one faulty limb is off first up to about 39 A in all, from 26 A before;** from walking up to 55 A.
- **What's left open:**
  - from about 39 A in all the pack or nerv's input breaker (0.44 s at the least, from about 30 to 34 A behind it) can go first;
  - several limbs together, each under 15 A: no port opens at any total. Only the firmware's torque limits help;
  - nerv's ports can't get faster, a stumble of 0.3 s has to pass.
- **The pack's 5 V gap isn't passed yet:** when its 5 V dies, a short in the next tenth of a millisecond is only covered up to about 0.6 A of load on that 5 V. Highest by hand 0.46 A. Open until multisim has run the real highest load and the bench has measured it.
- **Braking current while the pack's processor hangs:** more than 2 A on average over 3 s into the pack looks like charging, and the pack then cuts after 1.4 to 3.0 s instead of 20. **A sit doesn't get there (rose, 2026-12-22, calculated, not measured):** 0.02 A at most in the simulated sits, 0.41 A without any losses, 0.7 A with both arms coming down from straight up as well. A fall reaches 1.6 A without losses. Not covered: walking, stumbling, a person pushing the robot.
- **Two stumbles of 55 A within 3 s, starting from 26 A, trip the pack.** rose: **stumble guessed, frequency unknown, needs the walking simulation and tests in the support.** Getting up and sitting stay at 22 A or less in all of rose's runs.
- **The arms' torque limits have to go down before anything moves.** nerv writes the low limits before every enable and reads them back: **no match, no start.** **They stay low all the time (Coordinator), for the support, sitting and first tests.** For lifting later lymb has to show what the arm still carries, and nerv may only raise them by a deliberate, checked step, never while a warning is on.

## 6. CAN protocol (hart-can v0)

- **Classic CAN 2.0B, 250 kbit/s, 8-byte frames, 11-bit IDs** in the hart block 0x300–0x37F; pack index n = 0..3 (two-bay robots use 0/1). *Locked by Cam 2026-12-22.*
  - **Its own bus.** It runs from nerv's hart port (`J1` signal pins, MCP251863 `U20`) to the pack(s). It is not one of nerv's 1 Mbit/s limb buses. nerv relays the limit to torc (§12).
  - **Why classic and not FD:** hart-bms-hv's MCU is an RP2350, which has no CAN controller. Its CAN runs on PIO, and the PIO CAN implementations that exist (can2040-class) are classic CAN 2.0 only. Everything else on the link can do classic: nerv's MCP251863 (CAN-FD controller, also classic) and the pack's ISO1042 transceiver (FD-capable). 250 kbit/s is what nerv (`nerv.loon`, SPEC) and torc (`a25-concept.md`) already document for hart.
  - **Bus load:** about 5 kbit/s per pack, so under 5% of the bus with two packs.
  - **Moving to FD later:** this needs a CAN-FD controller on hart (e.g. an MCP251863 on SPI, the same part nerv uses). nerv's hardware wouldn't change.
- Messages:

| ID | period | contents |
|---|---|---|
| 0x300+n | 50 ms (20 Hz) | one 8-byte frame: pack_V u16 (mV), pack_I i16 (10 mA), charge_limit_A u8 (0.5 A), discharge_limit_A u8 (1 A), flags u8 (regen_ending, chg_on, dsg_on, precharging, fault), rolling counter u8 (freshness for the nerv → torc relay) |
| 0x310+n | 100 ms | SOC %, SOH %, temps (cell min/max, FET), cycle count. Proposed for nerv: a count in the last free byte that goes up, and wraps around, only when every fitted cell sensor was read fresh and plausible. nerv treats one that stands still for 2 s like a missing message: no walk |
| 0x320+n | 500 ms | cell V min/max + index |
| 0x350+4n+k | 500 ms | full cell array, k = 0..2: cells 4k..4k+3 as u16 mV (12S in 3 classic frames) |
| 0x330+n | on event | fault code, latched faults, timestamp |
| 0x360+n | 1 s, and at once after waking | removal check, for nerv's start (agreed on paper with nerv, 2026-12-22): serial number u32, state u8 (0 unknown, 1 removed and checked fine, 2 not removed since the last start, 3 removed and check failed), running number u8, checksum u8 (below), 1 byte free (sent as 0, not checked) |
| 0x340+n | on request | identity: serial, hw rev, fw version, capacity, auth challenge/response |
| 0x378 | nerv → all packs, 100 ms | "motors blocked": state, running number, checksum. Proposed, see `electronics/hart-bms-hv/CHARGE_SOCKET.md` |
| 0x379 | nerv → all packs, 1 s | date and crash. Agreed on paper with nerv, 2026-12-22; until the head can send it the date is 0xFFFF: date u16 (days since 2026-01-01, 0xFFFF unknown), crash report number u8 (0 none), serial number of the pack it's for u32, checksum u8. nerv keeps the report until the pack with that serial has confirmed the number, separately from the mark a person clears |
| 0x368+n | pack → nerv, 1 s | battery service. Agreed on paper with nerv, 2026-12-22: state u8 (0 unknown, 1 fine, 2 warning, 3 waiting for the date, 4 overdue, 5 service needed after an event, 6 partial: only in the overhead support), days left u8, starts left u8, confirmed crash number u8, missing steps u16 (bit n = step n), running number u8, checksum u8. nerv lets the robot stand up only with 1 or 2, and with 6 only in the support. A board without test pads never sends 1 or 2. See `battery/SERVICE.md` |
| 0x370+n | robot → pack | commands: ship mode, robot/storage charge target, clear fault (only if no hard fault), wake ack |

- **Checksum, for 0x360, 0x368, 0x378 and 0x379:** CRC-8 as in SMBus, the one the head pack's code already has (`crc8_smbus` in `electronics/hart-bms-lv/firmware/src/hdq.rs`): polynomial 0x07, start 0x00, no reflection, no final XOR. Over the CAN identifier first (2 bytes, low byte first), then all data bytes before the checksum. With the identifier in it, a frame of zeros doesn't pass and one message can't stand in for another. All other messages rely on CAN's own.
  - Test value for 0x360, serial 0x12345678, state 1, number 5: over `60 03 78 56 34 12 01 05` it's **0x72.** The plain CRC over the text "123456789" is 0xF4.
  - Test value for 0x379, 2026-12-22 (355), crash 5, serial 0x12345678: over `79 03 63 01 05 78 56 34 12` it's **0x51.**
- **Heartbeat:** if a robot's 0x370 heartbeat stops for over 1 s while discharging, the pack keeps DSG on (never strand a moving robot) but drops `charge_limit_A` to the safe default.
- **Auth:** the pack holds an ed25519 key in RP2350 OTP. Robots can verify genuine hart packs, and the robot never refuses to run on an unverified pack (log only).
- The protocol is documented in this file so firmware sessions can implement it. Encodings: little-endian; V in mV, I in 10 mA signed (+ = discharge), temperature in 0.1 °C.

**lv variant:** the same register map over HDQ (head pack, nogn S2) or I²C (mini, parked). Data is read on demand, with no periodic broadcast. Regen doesn't apply to the head; kywy servos are too small to matter.
- **Battery service on the head's data line** *(agreed on paper with nogn, 2026-12-22; not in the firmware, see `battery/SERVICE.md`)*:
  - **Head → pack,** in the same gap after our frame as "battery swap", 6 bytes: `0x5D`, kind u8, value u16, counter u8, CRC-8. Kind 2 = date (days since 2026-01-01, 0xFFFF unknown). Kind 3 = crash report number (1 to 255). As with "battery swap", two with different counters within a second have to agree. One kind per gap, repeated until confirmed, at any time while the pack is awake.
  - **Pack → head,** the telemetry frame `0xAA`, **40 bytes, 41.7 ms on the wire** (30 and 31.3 today, so both sides' windows move; corrected by nogn, an earlier version forgot bytes 29 and 30). 0 to 28 as in `0xA9`, 29 number of the last press, 30 flags (started by button, too low, "may charge" line on). New: 31 service state (as in 0x368), 32 days left, 33 starts left, 34 confirmed crash number, 35 and 36 last accepted date u16 (0xFFFF none), 37 and 38 missing steps u16, 39 CRC-8. Crash number and date are the confirmations.

## 7. Firmware

- **Stack:** Rust + Embassy on RP2350, the same as mcu/. Crate: `mcu/crates/hart-bms` with the AFE driver, protocol, SOC (coulomb count + OCV correction at rest) and log ring in flash.
- **Hardware does not depend on firmware:** the AFE thresholds are set in OTP at end-of-line test, but not on any part before they have been bench-tested. If the MCU hangs, the AFE still protects at level 1 and the BQ7718 at level 2. A watchdog resets the MCU; DSG stays in the AFE's last state.
- **Updates:** signed images over CAN, A/B slots. Never update while discharging above 1 A.

## 8. Cost [est, qty 1k]

| item | hv | lv |
|---|---|---|
| BQ76952 | $3.50 | $3.50 |
| BQ7718 + 3-term fuse | $3.00 | $2.00 (fuse only on head) |
| RP2350 + flash | $1.50 | $1.50 |
| isolated CAN transceiver (ISO1042) and iso 5 V supply (UCC12050) | not checked | — |
| FETs | $8.00 (8×) | $1.00 |
| shunt, precharge, NTCs, passives | $3.00 | $1.00 |
| PCB (4-layer, 2 oz; hv 2 oz outer) + assembly | $6.00 | $2.50 |
| BQ25713 charger block (head only) | — | +$4.00 |
| **total** | **~$28** | **~$11 (~$15 head)** |

Against the Daly (~$40–60 qty 1), the BOM saves about $15–30 per pro/max pack. NRE is much bigger: about 3 board spins plus abuse testing, roughly $15–25k in parts, boards and lab time [est]. Certification is extra; see §10.

## 9. Test plan before replacing Daly

**First, on bare cells: P50B resistance at 0, 10 and 25 °C.** It decides whether the mini can walk on a cold pack; today that rests on a guess (60 mΩ a cell at 0 to 10 °C).
   - At least 3 cells, soaked at each temperature for 3 h, at 100, 50, 20 and 10 % charge.
   - 0.1 s, 1 s and 10 s pulses at 10 A and 30 A, stopping at 2.7 V. Record the voltage at rest and at the end of each pulse, and the cell's surface temperature.
   - The same cells also give the resting-voltage curve, so the 80 % usable charge stops being a guess. Repeat with aged cells later.

1. **Bench:** each threshold in §4 checked with a programmable PSU/load and a cell simulator. AFE-only mode with the MCU held in reset.
2. **Short circuit:** a dead short on a charged pro pack. SCD must trip under 200 µs and the FETs must survive 10 shots.
3. **Overcharge:** with level 1 disabled, drive a cell to the backup trip (4.30 V, at most 4.35 V). The 3-terminal fuse must blow.
4. **Regen contract:** on frog with nerv, a hill and e-stop at 100% SOC and at −5 °C (cold room). nerv has no brake yet; this test needs one, and its limits. The bus must stay under them and the warning must come ≥500 ms before CHG opens.
5. **Thermal:** 12 A continuous for 2 h in a sealed case at 35 °C ambient. FETs must stay under 80 °C.
6. **EMC pre-scan,** then a 100-cycle soak on 3 packs.
7. **UN38.3** on the final design, because the BMS is part of the tested design.

## 10. Certification and regulation

- **UN38.3:** needed whichever BMS we use, and it must be redone when the BMS changes. Do the Daly → hart switch before the first UN38.3 run, not after.
- **UL 2271** (LEV batteries) or **UL 2580** is the likely listing path for selling packs. It is needed with the Daly too, because the pack is listed as a whole, not the BMS. A firmware-based protection layer adds a functional-safety review (UL 991 / UL 1998 class) [unverified, ask the NRTL]. The hardware level-2 path in §3 is there so that safety doesn't depend on firmware.
- **FCC:** the RP2350 isn't a radio here, so Part 15B unintentional radiator only.

## 11. Plan

| phase | what | exit |
|---|---|---|
| P0 (now) | packs on Daly; nerv/torc/nogn adopt the §5 regen contract as the interface target, and nerv firmware emulates it from Daly data | robots run |
| P1 | hart-bms-hv rev A, 5 boards, bench §9.1–3 | protection proven |
| P2 | rev B on frog/rose protos, §9.4–6 | regen contract proven |
| P3 | freeze, UN38.3 + UL 2271 submission, Cleveland EOL test adds BMS OTP programming | production |
| lv | hart-bms-lv after hv rev A (it's the same core); head pack rev C board becomes it | head (mini parked, §2) |

## 12. Open

- The P1 fab, parts and lab spend all need Cam's go.
- NRTL quote for UL 2271 (vendor contact, needs a go).
- Decide whether auth stays log-only (current proposal) or gates anything.
- ~~torc on bus X?~~ Decided (torc, 2026-12-18): nerv relays min(charge_limit_A) across packs to torc with a freshness counter. Stale for more than 100 ms → torc clamps regen to 0. torc keeps a local bus-OV dump/brake as the backstop.
