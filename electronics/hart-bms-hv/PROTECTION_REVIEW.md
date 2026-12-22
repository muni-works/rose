# Protection review: hart-bms-hv and hart-bms-lv (2026-12-22)

Every pin of the BQ76952, BQ77216 (HV), BQ7718 (LV) and SFH-1212A fuse (LV), checked in the loon against the maker's datasheet. Paper review only: nothing here has been built, simulated or measured. Not reviewed: the LV charger (BQ25713) beyond its pin numbers.

Sources: TI SLUSE13B and SLUUBY2B (BQ76952), SLUSE36L (BQ77216), SLUSAX1L (BQ7718), TI SLLSFF7B (ISOW1044), SNVSAU4D (LM5164), SLUSC16B (BQ76200), Sony/Dexerials SFH-1212A/1412A (03/08/22), Diodes DS33596 rev 6 (ZXMP10A13F).

**The main FETs are high-side** on both boards: N-channel, drains joined at `FET_MID`, driven above pack voltage by the BQ76952's charge pump. `battery/BMS.md` said low-side; corrected.

## Faults found

| # | board | fault | effect | state |
|---|---|---|---|---|
| 1 | HV | `Q9` (precharge) was N-channel; `PDSG` drives a P-channel FET | output live through `R40` after a trip | fixed in the loon |
| 2 | HV | `U2` (BQ77216) symbol had invented pin numbers, including `VC0`, `CD` and `CT` pins the part doesn't have | no backup overvoltage protection | fixed in the loon |
| 3 | HV | `U2` shared the AFE's 20 Ω cell filters | balance current shifts its readings; TI calibrates it with 1 kΩ | fixed: own 1 kΩ + 100 nF per cell |
| 4 | HV | `U2`'s 6 V output went straight to a pin limited to 5.5 V (AFE) and to the RP2350 | over-voltage on both | fixed: halved by `R74`/`R75` |
| 5 | HV | `U2` can only ask the AFE to open the charge FETs. No fuse or second switch | not independent: a dead or unconfigured AFE, or a shorted charge FET, defeats it | independent latch added in the loon, not simulated. A shorted charge FET: second charge switch designed, not in the loon yet |
| 6 | HV | `U5` (ISO1042) had `TXD` and `RXD` swapped | no CAN | fixed in the loon |
| 7 | HV | `C24` on `REG18` was 220 nF; minimum 1.8 µF | AFE's internal supply out of spec | fixed: 2.2 µF |
| 8 | HV | no diode at `BAT`, and the regulator's current ran through the `BAT` filter | AFE can brown out in a short; weaker gate drive | fixed: `D7`, `D10` |
| 9 | HV | no gate clamps on the main FETs (20 V limit); TI's reference design has them | gate damage if the output collapses in a short | fixed: `D8`, `D9`, 16 V |
| 10 | HV | logic supply: `Q10` drops about 45 V linearly in a SOT-23, and the isolated CAN supply draws from `REG2` (45 mA) | about 2 W at 45 mA; overheats, then CAN and MCU drop out | fixed in the loon, not simulated: LM5164 buck (`U7`) feeds `REGIN` and the CAN part |
| 11 | LV | `F5` footprint: fuse runs between terminals 2 and 4, heater ends at 3. Ours feeds pack current through 1 and 3 and ties 2 and 4 to the heater driver | pack current flows through the heater | open, LV rework |
| 12 | LV | `TAP_B3` reaches the board only through `J2` pin 4, not weld tab `TP_B3` | with weld tabs and no `J2` harness, the backup overvoltage chip has no supply | open, LV rework |
| 13 | LV | firmware writes only the cell count and `FET_ENABLE` | overcurrent, undervoltage, temperature, watchdog, `CFETOFF`/`DFETOFF` and AFE fuse output all off; short-circuit trip at its factory 10 mV (5 A) | partly fixed in the library: cell overvoltage, charge temperature, watchdog, and now overcurrent, undervoltage and short circuit (below). Those three stay on the do-not-order list until they pass on hardware. Overtemperature while discharging is in #89. Still open: `CFETOFF`/`DFETOFF`, AFE fuse output |
| 14 | LV | firmware sends `FET_ENABLE`, which toggles | an MCU restart without an AFE restart switches normal FET control off | fixed in the library, tested against a simulated chip |
| 15 | LV | `DESIGN.md` gives `OCD1` a 1 s delay; its maximum is about 0.43 s | 1 s tier must use `OCD3` | fixed in the doc and the library |
| 16 | LV | no gate clamps; FET limit 20 V, worst case about 24 V if the output collapses | gate stress in a short | open, LV rework |
| 17 | HV | `S3` (unplug sense) must be pulled to P− by the robot plug. nerv's connector doesn't do this | hart stays off, which is the safe side, but the pair won't work | decided: `S3` and `S4` are joined to P− inside the robot-side AS150U plug, no wire to nerv |
| 18 | HV | `S3` went straight to the AFE and RP2350. If the P− contact opens before `S3`, that pin rises to pack voltage | both chips damaged | fixed in the loon: `R98` 10 kΩ and `D24` |
| 19 | LV | firmware leaves the AFE's cell overvoltage at its factory 4.35 V, above the backup's 4.30 V | a high cell blows the fuse for good before the AFE stops charging | fixed in the library: 4.20 V, read back |
| 20 | LV | firmware starts the charger in `init`, before reading any cell or temperature, and has no check for a deeply discharged cell | can charge a cold, hot or damaged cell | fixed in the library |
| 21 | LV | no fuse in the pack on `PACK_CHG`. If `Q6` alone fails shorted, the pack feeds back through `Q7`'s and `Q3`'s body diodes to the connector | up to about 150 A (by hand, resistances partly assumed) into a short on that line, with only the 10 A `F1` in the way | approved, LV rework: fuse at the pack end (below). Not in the loon yet |
| 22 | LV | `D2` was SMBJ24A, clamping at 38.9 V; the charger's input limit is 30 V | charger damage in a surge | improved in the loon: SMBJ20A, 32.4 V at full surge, still above 30 V. Board and BOM not updated |
| 23 | LV | below 9.2 V the BQ25713 charges by itself at 128 mA for 30 min after power-up (`AUTO_WAKEUP_EN`, on from the factory), without any cell or temperature check | normally blocked, because the pack's FETs stay off until firmware turns them on. If the MCU dies with them on, it reaches the cells | fixed in the library: the watchdog opens both FETs 5 s after the firmware dies, and the bit is cleared |

**The head pack still may not charge (2026-12-22).** The rules below are in the firmware library and pass their tests, but there is no program for the board, and nothing has run on a real chip.

| rule | value |
|---|---|
| stop-charge in the AFE | 4.20 V ±15 mV after 0.25 s, 61 mV under the backup's lowest trip (4.276 V) |
| cell temperature | starts from 5 to 40 °C, stops outside 0 to 45 °C, in the firmware and in the AFE |
| cell under 2.0 V | no charging until the firmware restarts |
| cell from 2.0 to 3.0 V | 256 mA |
| highest cell at 4.17 V | stops; starts again under 4.10 V |
| charger | 12.45 V (12.448 V in its steps), set and read back before any current |
| before starting | every condition has held for 1 s |
| settings | all 36 read back at start and every 10 s; a wrong one keeps both FETs off |
| firmware dead for 5 s | the AFE opens both FETs. **The head loses power** |
| AFE can't be read | charging stops at once; the FETs stay as they are |

The cell limits are our own choices. Tests: `electronics/hart-bms-lv/firmware/tests/charge_safety.rs`. All 15 rule tests fail on the firmware before this change.

**Fuse at the pack end of `PACK_CHG`: not settled, do not order.** It goes between the lead and everything else on that line, `D2` included. The first choice was Littelfuse 0453004.MR (4 A). It carries enough: 2.88 A continuous at 70 °C (96 % by the curve, less the usual 25 %), against 1.8 A at any pack voltage, because the charger limits its input current. Its breaking rating is the problem: 300 A at 32 V DC, and a 75 V line that says 1,000 A in the 2013 sheet and 10,000 A in the 2021 one.

**Short-circuit currents, new cells at 12.6 V.** The earlier 290 A was too low as a worst case. In the first milliseconds the P50B's AC impedance counts, 6.5 mΩ typical, not the 12.8 mΩ DC figure (both from its public data sheet). By hand, no connector or wiring resistance counted:

| short | resistances, mΩ | total | current |
|---|---|---|---|
| back through the charger, `Q6` shorted | cells 19.5, `F1` 5.6, `F5` 3, `Q1`+`Q2` 7.2, `R50` 10, `Q6` 3.6, `L1` 15 (assumed), `R37` 10, new fuse 16, shunt 2; two diode drops | 92 | 120 A |
| **a cell wire touching `PACK_CHG` inside the pack, and the lead shorted** (two faults) | cells 19.5, new fuse 16 | 35.5 | **355 A** |
| the pack's main output shorted | cells 19.5, `F1` 5.6, `F5` 3, `Q1`+`Q2` 7.2, shunt 2 | 37.3 | **338 A** |

- **The new fuse needs at least 530 A at 12.6 V DC or more** (1.5 times 355 A). No 4 A surface-mount part found reaches that.
- **Working choice: Littelfuse 0885004.DR, 4 A, surface mount.** Its sheet (02/05/18) gives **1,500 A at 125 V DC, 4.2 times 355 A.** 10.86 × 4.78 × 4.78 mm, 15 mΩ, V-0 body, −40 to 85 °C. The curve reads about 96 % at 70 °C, so 2.9 A continuous after the 25 % rule, against 1.8 A. It's slow: 2 minutes at most at 8 A, and at 5 A it has to hold for at least an hour (see the slow fault below). nogn's eFuse is the fast one. A newer sheet (2023) exists and is unread.
- **Slow fault, with nogn's eFuse failed: not survived today.** The 4 A fuse may pass 5 A for an hour or more and 8 A for up to 2 minutes, so everything has to carry 8 A.

  | part | at 8 A | result |
  |---|---|---|
  | board copper | `PACK_CHG` runs in 0.09 mm tracks, good for about 1 A (IPC-2221, 2 oz outer, 20 K) | **fails.** The rework needs at least 1.4 mm on 2 oz outer copper or 2.7 mm on 1 oz (30 K); 3 mm planned |
  | connector signal pin | Amass's XT30(2+2) sheet rates only the power pins (15 A). The bigger XT90(2+2)'s signal pins are rated 3 A | **not shown, probably fails** |
  | lead | 26 AWG: about 8.5 W/m, too hot. 22 AWG: about 3.4 W/m, roughly 40 K | needs 22 AWG or thicker |

  **Agreed: the 3.15 A version of the same fuse.** Its own row in the sheet (02/05/18): **1,500 A at 125 V DC**, 4.2 times 355 A; 19.6 mΩ. It carries 3.15 × 0.96 (curve at 70 °C, read by eye) × 0.75 (usual margin) = 2.27 A, against 1.8 A. It may pass 3.9 A for an hour or more and 6.3 A for up to 2 minutes. The part number still has to be read from the sheet's ordering table.

  nogn (2026-12-22): from its 12 V rail a second fault can draw about 7 A, 8 to 9 A with tolerance; from USB-C, 5 A or more. So the fuse is what limits it.

  **The signal pin isn't relied on.** Ways to a rated contact, for nogn to choose from:

  | way | for | against |
  |---|---|---|
  | **a second, plain XT30 for the charge line** | power contacts rated 15 A; nothing else changes | needs room at nogn's edge and in the lead |
  | charge through the main power pins | no extra contact | output and input share a line: nogn has to switch between feeding the pack and being fed by it, and a pack fault takes both |
  | two signal pins, the fuse sized for one | same connector | still no rating for one pin, and the data line loses its contact |

  I prefer the first.

- **`F1` has the same problem.** The 0453010 is rated 300 A at 32 V DC, against 338 A; it needs at least 510 A. It also carries only about 7.5 A continuously. **Candidate: Littelfuse SMD Autofuse, 15 A (317 series),** 1,000 A at 18 V DC, 3.0 times; about 11 A continuous. Its ratings come from search extracts of the 09/24/2024 sheet, and the 15 A row, its size and its curves are unread. 18 V is enough on the cell side, but not on `PACK_CHG`, which can be up to 20 V.
- **Parked 2S pack:** about 273 A by the same sum, so at least 410 A before un-parking.
- **The FETs opening first never counts,** and neither do leads or connectors. All short-circuit figures here use the AC resistance. HV's already did: 610 and 1,200 A.


| wire | protected by |
|---|---|
| lead, fed from nogn | nogn's eFuse, then nogn's fuse |
| lead, fed back from the pack | the new pack-end fuse |
| inside the pack, after the new fuse | the new fuse for current from nogn; `F1` (10 A) for current from the cells |

**Power coming back (decided by the Coordinator, 2026-12-22; not built).** The pack switches itself back on once the cells have cooled to 50 °C. So whenever the head gets power, for any reason, the neck motors stay off (no torque, no homing) until a fresh command arrives. An old or repeated command doesn't count. The head reads the pack's fault bits first and stays in low power while a heat or sensor bit is set.
- **nerv** cuts the neck motors' 48 V when the head loses power, and keeps it off until its firmware enables it again. In its source, not built or tested.
- **nogn** agrees; its part is software and not written.
- **Still open: the motors must stop when the head goes quiet.** nogn can't guarantee that. It takes a command timeout in the motors and nerv acting on ESTOP.

**Heat, agreed with skul in outline.** From 48 °C at the cell sensor the head lowers its power in steps. At 52 °C (our warning) it goes to its lowest mode and stops moving. At 57 °C we cut off after 20 s. skul puts the hottest cell up to 3 K above the sensor, so 57 °C can mean 60 °C, the cell's limit, with nothing to spare.

## Pin review

"Off at power-up" and "MCU dead" describe the output. HV has no firmware yet, so "configured" there means what the firmware must set.

| pin(s) | driver type | HV wiring | LV wiring | at power-up | MCU dead |
|---|---|---|---|---|---|
| `CHG` 45 | charge pump, N-channel high-side | `Q1..Q4`, source on `B_FUSED`. Correct | `Q1`, source on `B_PROT`. Correct | off (`FET_EN` = 0 from the factory) | holds its state; AFE protections still act, if enabled |
| `DSG` 43 | charge pump, N-channel high-side; off level is `LD` | `Q5..Q8`, source on `PACK_POS`. Correct | `Q2`, source on `VBAT_OUT`. Correct | off | same |
| `PDSG` 39 | P-channel gate, 7.5–9.7 V below the higher of `LD` and `BAT` | was N-channel; now `Q9` P-channel | unused, floating. Correct | off, `R59` holds it off | off once `DSG` is on, or after a trip |
| `PCHG` 40 | P-channel gate | unused, floating. Correct | same | off | off |
| `CFETOFF` 29 | input, active-high, ignored until configured | from `U2` through a divider | from MCU, no pull resistor | ignored | HV: `U2` still works if configured. LV: pin floats |
| `DFETOFF` 30 | input, active-high, ignored until configured | `S3`, pulled up: unplugged = off. Also turns `PDSG` off | from MCU, no pull resistor | ignored (FETs are off anyway) | HV: unplug still turns the output off if configured |
| `FUSE` 38 | active-high output and sense | unused, floating. Allowed, but see fault 5 | through `R15` and `D6` to `Q8`. Correct, needs `PF_FUSE` set | low | low unless configured |
| `PACK` 42, `LD` 41 | sense, 85 V max | 10 kΩ each to `PACK_POS`. Correct | 10 kΩ each to `VBAT_OUT`. Correct | – | – |
| `BAT` 47, `CP1` 46 | supply, charge pump | diode added | diode already there. Correct | – | – |
| `VC0..VC16` | cell sense | 12S, spares tied to `VC11`, top cell on `VC16`. Correct | 3S, spares tied to `VC2`, top cell on `VC16`. Correct | – | – |
| `SRP` 18, `SRN` 20 | current sense | `SRP` cell side, `SRN` pack side: discharge reads negative. Correct | same. Correct | – | – |
| `RST_SHUT` 33 | input, high for 1 s = shutdown | 10 kΩ pull-down. Correct | 10 kΩ pull-down. Correct | low | low, stays running |
| `REG18` 24, `REG1` 35, `REG2` 34, `REGIN` 36, `BREG` 37 | supplies | `C24` corrected; `REGIN` and `BREG` tied to the 5 V buck, `REG2` unused | Correct | `REG1` on (`-02` part) | on |
| `TS1..TS3` 21–23 | thermistors, wake | `TH1` moved to `DCHG` (31); `TS3` is the second pack bead only | Correct | – | – |
| BQ77216 (HV) | `COUT` active-high 6 V, not latched | all 24 pins redone | – | low | works without the MCU |
| BQ7718 (LV) | `OUT` active-high 6 V, not latched | – | pins correct; `V3..V5` tied to the top cell. Correct | low | works without the MCU or AFE |
| SFH-1212A (LV) | heater to ground through `Q8` (N-channel, low-side) | not fitted | driver correct, footprint wrong (fault 11) | intact | still fires from the BQ7718 |

## State after each trip

HV, as redesigned and with the settings below. "Off" on discharge means `DSG` and `PDSG` both off.

| trip | charge FETs | discharge FETs | path from cells to output |
|---|---|---|---|
| short circuit | off | off | none |
| overcurrent, any tier | on | off | none |
| cell undervoltage | on, so it can be recharged | off | none |
| cell overvoltage | off | on, by design | discharge allowed; the AFE turns the charge FETs on if current flows out |
| discharge temperature | on | off | none |
| charge temperature | off | on, by design | discharge allowed |
| FET or chip over-temperature | off | off | none |
| host watchdog (must be enabled) | off | off | none |
| unplugged (`S3`) | on | off | none |
| shutdown or deep sleep | off | off | none |
| backup overvoltage (`U2` and the latch) | off | off, latched | none; **the robot loses power and may fall** |

## Off-state leakage

**Limit (our choice): 0.5 mA** from the cells into a shorted output with the discharge side off, at 25 °C.

| path | worst case | note |
|---|---|---|
| `Q9` + `R40` | 1 µA | datasheet maximum at 100 V, 25 °C |
| `Q9` gate bias | none | gate sits at most about 0.7 V below source (`D7`'s drop); it starts to conduct at 2.0 V |
| `Q5..Q8` | a few µA expected | value to confirm from the Infineon sheet, and hot |
| `R39` 10 MΩ | 5 µA | |
| AFE load-detect current, from `LD` | 172 µA | only while a latched trip waits for the load to be removed |
| **total** | **under 0.2 mA** | under the limit |

`S3` is separate: its 10 kΩ pull-up can put 0.33 mA at 3.3 V on that signal pin when unplugged.

Still to do: run this in the circuit simulator, and measure it on the first board for every trip in the table above.

## Precharge

**Gate limit.** `Q9` allows ±20 V; `PDSG` drives 9.7 V at most. At pack plug-in `FET_MID` can step 50 V before the AFE is up, so `D6` clamps at 15 V with `R60` (100 kΩ) in series. The 1 MΩ `R59` draws 10 µA of the driver's 30 µA. In a load dump the TVS clamps the bus at up to 93.6 V; gate to source stays clamped, but that is above the AFE's 85 V pin limit, so the bus must be held lower. nerv has no brake today, so nothing does that yet.

**Reverse current.** `Q9`'s body diode points from `R40` to `FET_MID`, so a charger can feed `FET_MID`. It can't reach the cells: the charge FETs' body diodes point the other way. So with the charge FETs off there is no charging path, and no series diode is needed. The main discharge FETs' body diodes already do the same thing. This fails only if a charge FET shorts (fault 5).

**`R40`, 1.5 kΩ, 3 W, 2512.** A permanent short with `Q9` stuck on is 50.4² / 1500 = 1.7 W, 56 % of rating. The TE 3522 series is 3 W at 70 °C with a 155 °C limit. Assuming the usual straight-line derating, it is good for 2.5 W at 85 °C, so 1.7 W is 69 %. The maker's own curve still has to be checked. 1.7 W in a 2512 also runs hot, so keep plastic and cells clear of it. Its neighbours in the pack are not checked yet.

**Time.** τ = 1.5 kΩ × C. Exit is within 2.5 V of the pack, which takes 3 τ.

| bus | C | 3 τ |
|---|---|---|
| nerv before its own hot-swap (2.2 + 0.1 + 2.2 µF) | about 5 µF | 22 ms |
| nerv with its hot-swap failed short | about 55 µF | 250 ms |
| one torc direct, no nerv | 107 µF | 480 ms |
| nerv's design ceiling | 1 mF | 4.5 s, longer than the AFE's 2.55 s maximum |

**Rule: close on voltage only.** The AFE's timer is 0 (none) and it closes within 2.5 V of the pack, checked every 250 ms. After 2 s without that, the firmware opens everything, reports it, and stays off until a deliberate start, at least 1 s later. The earlier 500 ms timer would have closed the main FETs into a low bus.

The rule and its tests are in `hart-bms-lv/firmware/src/precharge.rs`: a bus that never rises (0, 6 and 40 V), one that rises slowly (up to 300 µF), one that is too slow, and a planted timer and a precharge that was never switched on (`PDSG_EN`), both of which the test must catch. Simulated only; no HV firmware exists to use it yet.

**It will probably give up with nerv attached.** nerv's 5 V converter starts at about 6 V on the bus. 1.5 kΩ can deliver at most 0.42 W, so if nerv's logic draws more than that the bus stalls low. Raising that converter's start voltage to about 30 V (nerv's `R21`) would fix it.

**What the old timer would have done,** closing into a discharged bus:

| bus | surge (calculated) | short-circuit trip (120 A pro / 200 A max, 30 µs)? |
|---|---|---|
| about 5 µF | up to about 110 A for a few µs | no |
| about 55 µF | up to about 320 A pro, 630 A max; above the trip for about 10 µs | no |
| 1 mF | same peak, above the trip for over 100 µs | yes: turns off at about 30 µs, tries again after 5 s |

The peaks assume 157 / 79 mΩ and 1 µH, and ignore the FETs' turn-on time, which lowers them. Energy into 55 µF is 70 mJ. This looks safe but needs a scope check on the first board.

## Proposed AFE settings (HV), to be agreed with nerv

Both variants now use 0.5 mΩ, so one table covers both.

| protection | pro | max | register |
|---|---|---|---|
| overcurrent, sustained | 60 A for 1 s | 66 A for 10 s | `OCD3` (AFE hardware, average of 250 ms) |
| overcurrent, about 0.4 s | – | 100 A (50 mV) | `OCD2`, threshold code 25, delay code 127 |
| overcurrent, about 100 ms | 80 A (40 mV) | 120 A (60 mV) | `OCD1`, threshold code 20 / 30, delay code 28 |
| short circuit, 15 µs | 120 A (60 mV) | 200 A (100 mV) | `SCD` |
| undervoltage, 251 ms | 2.53 V/cell (30.4 V) | same | `CUV` code 50, delay code 74 |
| undervoltage recovery | 3.24 V/cell (38.9 V) | same | hysteresis code 14 |
| host watchdog, `CFETOFF`, `DFETOFF` | on | on | all off from the factory |

**Sustained current against the connector (70 A).** The pack side of the connector, Amass AS150U-F, is rated 70 A on 8 AWG (under 60 °C rise after 4 h) and 140 A for 1 min. Its own wiring table says 80 A, and the board-mount half is rated 80 A; we use the lowest.

| error | size | at 66 A |
|---|---|---|
| shunts, 1 % each, both low | 1.0 % | 0.66 A |
| shunt drift, 100 ppm/K over 60 K (assumed, no part chosen) | 0.6 % | 0.40 A |
| AFE gain, −0.46 / +0.67 % | 0.46 % | 0.30 A |
| AFE non-linearity, ±22.3 LSB of 7.6 µV | 0.17 mV | 0.34 A |
| AFE offset and its drift | 0.02 mV | 0.04 A |
| **highest real trip** | | **67.8 A** |

- **Max:** trips between 64.1 and 67.8 A, under the connector's 70 A and the hot MEGA's 90 A (125 A part, 85 °C).
- **Pro:** set to 60 A, trips at 61.6 A at most. Its 100 A MEGA carries 75 A at 85 °C.
- **Not covered:** a load that keeps dipping below 66 A restarts the 10 s timer, so a pulsing load can average more than 70 A. Firmware has to add a running heat estimate for that.
- **When max's trip opens, the robot loses power and may fall.** The pack sends a CAN warning when the timer starts, at most about 1.5 s after the current crosses 66 A, so nerv has about 8 s to cut the load. nerv has no firmware for this yet.
- **Coming back:** the AFE closes discharge again only when it sees charging current, and nerv's input diode blocks that. It needs a charger, or a reset from our firmware that a person asked for. No automatic retry.

**Where the settings live.** Production: programmed into the AFE's one-time memory at end-of-line test, then read back. It can be written only once, so it waits until the values have been tested. Until then the firmware writes every setting, reads it back, and leaves the FETs off if anything differs.


The normal cutoff stays 3.0 V/cell (36 V), held in firmware through `discharge_limit_A`. The AFE's 2.53 V is the hardware backstop, just above the P50B's 2.5 V limit.

## Packs on a 30 A lead: mini only (approved basis, not final)

Approved by the Coordinator on 2026-12-22 for packs whose lead ends in nerv's XT90(2+2). Not final until nerv confirms it can stay inside it. If nerv can't, or a robot needs more than 25 A on average, the connector gets bigger; the trip doesn't go up. **For the mini only.** The full robot draws too much and gets its own power layout and a bigger connector later (Coordinator, 2026-12-22). The mini takes one cell in parallel, so the pro column is the one in use; max is kept for reference.

**Rating.** Amass gives both halves, nerv's XT90PW(2+2)-M and the cable's XT90(2+2)-F, the same figures: 30 A (under 60 °C rise after 4 h; the cable half on 12 AWG), 60 A for 1 min (under 80 °C), 0.40 mΩ, −20 to 120 °C. Another Amass sheet gives 45 A on 10 AWG; we use the lower.

| tier | pro | max | real trip, with tolerance |
|---|---|---|---|
| sustained, `OCD3` | 28 A for 5 s | same | 27.0–29.0 A, 4.9–6.1 s |
| about 0.4 s, `OCD2` | 68 A (34 mV) | 104 A (52 mV) | pro 59–77 A, max 94–114 A |
| about 0.1 s, `OCD1` | 80 A | 120 A | pro 71–89 A |

**Why not the first basis (28 A for 50 s, 60 A for 0.4 s):**
- A 60 A `OCD2` really trips anywhere from 51 to 69 A. Its delay can't exceed 0.425 s, and nerv's breaker takes about 0.48 s, so the pack would drop the robot first.
- 69 A for 52 s is about 15 % more heat (I²t) than 60 A for 1 min.

**Against the rating, by hand (I²t scaling, not measured):**

| case | connector |
|---|---|
| 29.0 A for ever | under 30 A. About 56 °C rise, so good to about 64 °C around it |
| max, nerv's limits all failed: 114 A for 6.1 s | 37 % of the 1 min heat |
| pro, same: 77 A for 6.1 s | 17 % |
| max, same, starting hot from 29 A | about 86 °C rise in total: reaches 120 °C if the air around it is above about 34 °C |

**The last row is open, not accepted.** It needs nerv's firmware limit and its breaker to have both failed. nerv is adding a temperature sensor next to its connector, to lower the current so the contacts stay under 90 °C before any fault. It reads the board, not the contacts, so the offset has to be measured first. At 25 A (42 °C rise, scaled from the rating) that starts to matter above about 48 °C air; at 26 A, about 45 °C. Reading "under 80 °C" as a rise, the 60 A for 1 min rating itself only holds up to about 40 °C.

**Order.** nerv acts first; the pack is the last resort, because **its trip drops the robot**.
- **About 4 A bypasses nerv's breaker** (the head's port and nerv's own logic; nerv, 2026-12-22). The pack and the connector carry that on top of what the breaker sees.
- nerv's breaker opens above about 32 A (36 A at the pack), after 0.69 s typical and 0.44 s at least: nerv is raising it from 0.48 s so that a stumble doesn't trip it. It opens at once at about 80 A (70–90 A), so up to about 94 A at the pack. That trip stays as it is.
- **Max (reference):** the fast tier starts at 94.5 A, so nerv is first, with almost nothing to spare.
- **Pro:** above 59 A the pack can open first. The robot therefore has to hold its total to **55 A** (rose, 2026-12-22): nerv hands each port a share, and the shares add up to 55 A or less. That is firmware only, on nerv, and not written. If it fails, the pack opens and the robot falls. The P50B is rated 60 A with no pulse rating.
- **From 27 A to about 36 A only nerv's firmware is in the way.** nerv reads the total to about ±0.6 A (its estimate) and the pack can trip from 27.0 A, so nerv's limit has to be **26 A**, for at most 4 s above it. That firmware isn't written. If it gets this wrong, the pack opens and the robot falls.

**Average.** A load that dips below 28 A restarts the 5 s timer. So nerv's firmware and ours both have to track a running average of I² over 60 s: nerv limits at 25 A rms, the pack warns at 27 A and opens at 28 A. The pack also warns when the 5 s timer starts, which leaves about 3 s.

**Every pack is fixed at the 30 A setting** (Coordinator, 2026-12-22), until the full's connector is designed. The higher pro and max settings in the table further up are not to be used on a robot. Nothing goes into the AFE's one-time memory, on any part, before it has been bench-tested.

### Discharge protection of the head pack

In the firmware library and tested against a simulated chip only. **On the do-not-order list until it has passed on hardware.** `F1` (10 A) and `F5` stay behind it.

| rule | value |
|---|---|
| overcurrent | 10 A for 1 s (`OCD3`); 20 A for 0.1 s (`OCD2`) |
| short circuit | 40 A (80 mV across 2 mΩ) for 30 µs |
| overcurrent while charging | 5 A for 0.1 s; also stops the charger |
| undervoltage | 2.985 V a cell for 1 s. Back on at 3.49 V, so a resting empty cell doesn't switch the head on and off |
| after an overcurrent | stays off until a charger feeds the pack for 15 s, or someone taps the button |
| after a short circuit | stays off until someone taps the button, and no charging until then |
| cell under 2.8 V for 10 s, no adapter | the pack switches itself off, before its own electronics drain the cell to 2.0 V |

- **Undervoltage and overcurrent no longer block charging.** With the first version of the charging rules, an empty pack could never have been charged again.
- **The button needs one more setting.** The AFE holds an overcurrent until it sees +200 mA of charge, latch or not. That level is now -100 mA, so only the latch holds it, and the button works without a charger.
- Tests: `firmware/tests/discharge_safety.rs`. 13 of 15 fail on the firmware before this change; the other two guard against going too far.
- **To check on the bench:** the latches hold for as long as nobody resets them; the FETs survive 40 A for 30 µs and a dead short; starting up doesn't trip it. nogn estimates a peak of 55 to 140 A into its empty 85 µF, above 40 A for 8 to 21 µs. That happens at every cold start, whether the plug or `Q2` closes the circuit, so the margin is thin. Plugging in with the pack asleep only avoids the spark.
- **For the LV rework:** a precharge FET and resistor on the AFE's `PDSG` pin, so the output comes up gently (about 0.13 A at 100 Ω). The finish rule is below. Slowing the main FET's gate instead would slow the short-circuit turn-off.
- **Too hot, or a broken sensor (#89):** a warning to the head at 52 °C (FETs 70 °C), then the chip cuts off at 57 °C (FETs 80 °C) after 20 s. A missing cell sensor cuts off after 60 s. Simulated chip only.
- **Latch, on the bench:** a short has to stay off for well over 30 s, both with the load still attached and after it is removed. TI's manual doesn't settle it.
- **Blocks un-parking the 2S pack:** its 1 s limit stops at 16.4 A, below its 20 A rating, and the current reading clips there too. Fix: set DA Configuration (0x9303) to 10 mA units and rescale both.

**Precharge finish rule, agreed with nogn.** On paper: not in the loon, the netlist or the firmware.

1. The pack feeds the output through the precharge FET and about 100 Ω. The main FET stays open.
2. **The main FET closes only when the output is within 0.5 V of the pack.** The AFE checks this every 250 ms, so it normally closes within about 0.5 s.
3. **The AFE's own precharge timer is set to 0 (none), read back like every other setting.** When that timer runs out it closes the main FET whatever the output voltage is. If the setting can't be confirmed, both FETs stay off.
4. After 0.75 s without reaching 0.5 V, the firmware opens everything, reports a precharge fault, and stays off until someone taps the button. No automatic retry, and at least 1 s off before any reclose, so nogn's delay can start again from zero.
5. If the firmware is dead, the watchdog opens everything after 5 s. The resistor has to survive that into a dead short (about 1.6 W at 100 Ω).
6. nogn holds its converters off for at least 1.1 s after the rail appears (TPS3760, 1.9 s typical), and draws under 1 mA until then (calculated).

**It must never close into a rail that didn't rise.** Bench test: a shorted output, a 100 Ω load, and firmware stopped during precharge. The main FET must stay open in all three.

### What the robots draw

rose's estimates, 2026-12-22: calculated or scaled from slow-walking recordings, ±30 %, nothing measured. Pack at 36 V, the worst case.

| | mini | full |
|---|---|---|
| highest average (stairs) | 11.5 A | 25.9 A; 34 A at +30 % |
| longest time above 28 A | 0.45 s | 1.05 s |
| highest peak | 64 A for 0.3 s (46 A at 50 V) | 109 A for 0.3 s or more, being redone |
| verdict on the 30 A lead | fits, with the robot's total capped at 55 A | **doesn't fit: bigger connector** |

- **The mini's full stumble needs about 2.3 kW,** and a 55 A cap gives at most that, on a full pack only.
- **The full's requirement, noted only, nothing designed:** 26 A average and 26 A rms over 60 s (34 A at +30 %), 60 A for 1 s, 109 A for 0.3 s (142 A at +30 %). That needs max: 109 A is 55 A a cell, against a 60 A rating. Max's own 120 A tier really trips from 108 A, so it needs another look then.
- **Near empty, undervoltage trips first** (2.53 V a cell, 251 ms), so the limit has to fall with charge and temperature.

**Falling limit for the mini's pack, for peaks up to 1 s.** The current that leaves 2.7 V a cell, capped at 55 A. The 26 A and 25 A rms limits still apply to anything longer.

| cells at rest | pack at rest | new cells, warm | **use this: aged cells, 10 °C or more** | 0 to 10 °C (guess) |
|---|---|---|---|---|
| 4.17 V | 50 V | 55 A, 2,280 W | **55 A, 2,020 W** | 24 A |
| 3.83 V | 46 V | 55 A, 2,060 W | **55 A, 1,800 W** | 19 A |
| 3.67 V | 44 V | 55 A, 1,950 W | **48 A, 1,550 W** | 16 A |
| 3.50 V | 42 V | 55 A, 1,840 W | **40 A, 1,280 W** | 13 A |
| 3.33 V | 40 V | 48 A, 1,570 W | **31 A, 1,010 W** | 11 A |
| 3.17 V | 38 V | 36 A, 1,160 W | **23 A, 750 W** | 8 A |
| 3.00 V | 36 V | 23 A, 740 W | **15 A, 480 W** | 5 A |

- Calculated with 157, 243 and 723 mΩ for the pack (13, 20 and 60 mΩ a cell). The cold figure is a guess and has to be measured. Under 0 °C there is no figure: don't walk on it until there is.
- **At rest, not under load.** At 55 A a new pack drops 8.6 V.
- In service the pack works this out from its own measured resistance and sends it as `discharge_limit_A`. The table is for simulation, and as the fallback.

**Too low to walk (agreed with rose in outline, 2026-12-22).** The mini keeps the single 12S1P pack. It sheds load instead of tripping the pack: arms first (about 470 W of rose's worst case), then the waist, the lighter leg, and the loaded leg last. Whether it may walk depends on the power the pack can give for 1 s, so one rule covers cold and old packs.

| pack can give for 1 s | at rest, new, warm | at rest, aged, 10 °C or more | what the mini does |
|---|---|---|---|
| 1,300 W or more | 38.7 V and up | 42.2 V and up | walks |
| under 1,300 W, **or under 10 % charge** | 38.7 V | 42.2 V | stops walking and starts to sit down |
| under 750 W | 36.0 V | 38.0 V | must already be sitting, leg motors off |

- 1,300 W is rose's figure (±30 %): walking averages 406 W with 606 W over the worst second, and sitting down takes up to about 500 W.
- **The 10 % floor is ours, for new packs.** They still give 1,300 W when almost empty, where the voltage falls so fast that little is left for sitting down.
- **Do not walk below 10 °C cell temperature.** Provisional and calculated. The pack reports its lowest and highest cell temperature (0x310), and the body enforces it. If that message is missing, it doesn't walk.
- **Product limit: the mini doesn't walk on a pack at 0 to 10 °C.** Even a full one gives only about 790 W. This rests on a guessed 723 mΩ, so cell resistance at 0, 10 and 25 °C is an early bench test (`battery/BMS.md` §9). Under 0 °C there is no figure.
- The pack should send this as `discharge_power_1s_W`, next to `discharge_limit_A`. **Not written yet, there is no HV firmware.** If the message stops, the robot treats it as 0 W and sits.
- **Run time counts only down to these levels:** about 24 minutes new and 19 aged (80 % of its capacity left), instead of 29. That uses 80 % of the charge, rose's guess. Typical curves for this kind of cell suggest 85 to 90 % at 42 V, but the P50B's own curve has to be measured.

**Warming the mini's pack before walking.** Calculated from 0 °C surroundings, with about 1.2 kJ/K for the pack (1.2 kg) and 0.75 W/K lost to the frame. The energy comes from the pack.

| | to 10 °C | to 15 °C, for margin |
|---|---|---|
| 40 W heater film | 5.5 min, 3.7 Wh (1.7 %) | **9 min, 5.9 Wh (2.7 %)** |
| 100 W heater film | 2 min, 3.5 Wh (1.6 %) | 3 min, 5.3 Wh (2.5 %) |
| no heater, robot sitting and wasting 340 W in its motors | 11 min, 65 Wh (30 %) | not practical: about 40 min and more than a full charge |

- **So it takes a heater.** The board has no output for one and the pack has no film, so both would be new. 40 W is gentler: at 100 W the cells next to the film get much warmer than the rest.
- Once walking, an aged pack warms itself with about 21 W and loses 7.5 W at 10 K above the frame, so it should stay warm. Standing by needs about 7.5 to 11 W of heating, or 3.5 to 5 % of the pack an hour.
- Cheaper where it works: keep the robot indoors or on its charger, and warm the pack from the wall.

**Supercapacitors for the missing 0.3 s peak: dropped.** By hand, with Maxwell 2.7 V 100 F cells (12 mΩ, 21 g):

| | 20 in series: 5 F, 0.24 Ω |
|---|---|
| mass, volume | about 420 g and 510 cm³, about 35 % of the 1.2 kg pack |
| price | about $120 to 200 in cells |
| effect | holds the pack to 30 to 43 A in a 2.3 kW stumble, but the bus falls to 32 V from 42 V |
| inrush | needs its own charging circuit: hours through our 1.5 kΩ precharge, about 50 s at 5 A |
| short circuit | adds about 210 A, on the robot's side of the pack's FETs, where the pack can't switch it off |

1 F would be smaller, but with 1 Ω the bus collapses at 42 V, and even with low resistance the pack still peaks at 42 to 70 A.

**Coming back after a trip** takes a deliberate action: a charger, or a reset asked for by a person at the pack. Never an automatic retry, and never over CAN. The AFE recovers by itself only when it sees charging current.

## HV short circuit: fails as drawn

multisim, 2026-12-22, on 49a372a. Predicted, with FETs built from the datasheet. **The re-route stays on hold** until the turn-off circuit passes from an 85 °C start with margin and one slow FET, and Cam has answered on the lugs. **Nothing below is in the loon.**

| one slow FET | junction (limit 175 °C) | times over the limit curve |
|---|---|---|
| max as drawn, 25 °C | 189 °C | 2.9 |
| max as drawn, 85 °C | 260 °C | 5.8 |
| pro as drawn, 85 °C | 193–214 °C | 1.9–4.2 |
| max with the four changes, 85 °C | 117–166 °C | 0.66–**1.63: still fails** |
| pro with the four changes, 85 °C | 106 °C | 0.55 |

- **Why:** the slow FET turns off last and takes all 748 A. Then the load's inductance pulls P+ below the AFE's ground, so the AFE can't pull the gates down and the FETs stay half on.
- **The four changes, only together:** a strong freewheel diode from P− to P+; `R34`–`R37` 47 → 4.7 Ω; `R78` 4.7 kΩ → 1 kΩ; six SMDJ51A instead of three. The FETs then reach 96–99.6 V of their 100 V.
- **The real board is probably worse than this.** multisim's 664 A at switch-off matches 15 µs alone. The shunt filter (two shunts, 100 Ω per line each, 100 nF across and 100 nF from each side to `B_NEG`: 15 µs) delays the trip further: **about 840 A on max and 530 A on pro** (a small model of ours, 1 µH). Until multisim has run it with the filter, no pass or fail above counts.

**What counts as a pass (Coordinator):** 1,200 A on max and 610 A on pro, 85 °C start, one slow FET, at least 20 % under the limit curve, and no FET above 90 V. The latch must win over any stuck AFE output. If max can't pass, it gets a lower limit.

**Two ways to get there, both on paper:**

| | faster trip, 100 V FETs | 150 V FETs, discharge bank only |
|---|---|---|
| part | IPT015N10N5, as now | Infineon IPT034N15NM6 (sheet 1.0, 2024-12-09) |
| resistance, max at 25 °C | 1.5 mΩ | 3.4 mΩ |
| heat in both banks at 25 °C: pro 28 A / pro 60 A / max 66 A | 1.2 / 5.4 / 3.3 W | 1.9 / 8.8 / 5.3 W; about 1.6 to 2 times that when hot |
| limit curve at 50 V, 25 °C: 10 µs / 100 µs | about 400 / 50 A | about 260 / 54 A |
| threshold voltage | 2.2 to 3.8 V | **3.0 to 4.0 V** |
| gate charge, typical | 169 nC | **69 nC** |
| board space | – | none, same TOLL land |
| price | about $1 in our cost table | not found; the older IPT039N15N5 is €2.16 at 1,000 |
| helps with | less current: about 200 A at the trip instead of 667 A after 15 µs (max) | voltage margin; turns off faster; FETs share better; stays nearer off when a gate floats at 2.5 V |
| doesn't help with | voltage margin | the energy itself: at 10 µs it takes a third less current |

**Direction (Coordinator, 2026-12-22): both together,** 150 V FETs on the discharge side and a faster trip. To be settled with nerv and multisim before anything is drawn.

**Trip level and delay.** A limb short has to open nerv's one port and leave the pack on, and there must be 25 % between nerv's worst spike and our lowest real trip. The AFE's trip level is ±15 % (TI).

| | pack current | what the AFE sees after the 15 µs filter |
|---|---|---|
| nerv's input breaker, latest start | 94 A, steady | 94 A |
| one limb shorted (nerv's rough model) | up to 140 A, 3 to 5 µs after the short | 84 to 96 A |
| nerv's own bus shorted, current off within 4 µs of 94 A | 238 A at 1 µH, 435 A at 0.3 µH | 68 A, 99 A |
| same, 5.4 µs (nerv's sense capacitor as drawn, 1 nF) | 279 A, 489 A | 85 A, **132 A: too close** |

| pro setting | lowest real trip | against 99 A | current when the AFE trips, 610 A short at 1 µH / 0.3 µH, highest real trip |
|---|---|---|---|
| 120 A, no delay | 102 A | 3 %: **too close** | 408 / 541 A |
| **160 A, no delay, filter as it is** | **136 A** | **37 %** | 450 / 566 A |
| 160 A, 15 µs | 136 A | 37 % | 549 / 599 A |
| 160 A, no delay, filter halved (47 nF) | 136 A | none: a short on nerv's bus reads 159 A | 380 / 511 A |

- **Accepted as the design to simulate (Coordinator): 160 A, the AFE's fastest setting, filter untouched, four 150 V discharge FETs.** It passes only if multisim's joint run passes at 570 A from 85 °C with one slow FET.
- **Two conditions:** nerv's breaker is off within 4 µs (nerv plans 220 to 470 pF), and a limb short stays near 140 A at the pack. At 210 A the AFE sees up to 125 A, which leaves 9 %, not 25 %.
- **The filter can't be made smaller.** The filter is the delay: at 140 A it takes at least about 68 µs to trip, and at 200 A about 19 µs, against nerv's 5 µs.
- **The price is current.** The FETs must turn off about 450 A at 1 µH, and up to 570 A with a short, stiff cable.
- **Max, 200 A, same settings:** 604 / 881 A when the AFE trips. If one FET can't take that, the choices are:

  | choice | current when the AFE trips | price |
  |---|---|---|
  | lower trip, 160 A | 549 A at 1 µH, 823 A at 0.3 µH | hardly helps: the current rises too fast |
  | more inductance, 2 µH in all | 480 A | the clamps have to absorb about 230 mJ instead of 180, and the voltage spike gets worse; 1 µH is roughly 1 to 2 m more cable (estimate) or a coil that carries the full current |
  | **split the pack into two pro halves, each with its own FETs and trip** | **450 A per half, 566 A at 0.3 µH, the same as pro** | a second board or a second set of FETs, shunt and AFE, and a rule for joining halves at different voltages |

  Splitting is the only one that really solves it, by reusing pro. multisim first finds the highest current max survives.
- **Four FETs don't slow the turn-off on paper:** each has its own gate resistor, and four 150 V parts hold 276 nC (344 at most) against 338 nC typical for today's two 100 V parts on pro. multisim checks it.
- **Not settled:** nerv's spikes and the pack-side inductance are estimates, and the AFE's fastest delay is only given at two overdrives (8 µs at 3 mV, 0.6 µs at 25 mV); in between is our interpolation. FET turn-off comes on top.
- **Slower overloads** stay with `OCD1` and `OCD2`, as now.

**FET temperature on the discharge side, pro, 150 V.** Board under the FETs at 65 °C, 10 K/W from each FET's case into it (a deliberately high guess), one FET taking 20 % more than its share. Resistance rises 1.55 times at 100 °C (sheet).

| pack current | how long | 2 FETs, as fitted | 4 FETs (`Q7`, `Q8` too) |
|---|---|---|---|
| 28 A | for ever | 78 °C, 1.8 W | 68 °C, 0.8 W |
| 60 A | 0.7 s, nerv's own limit | about 80 °C | about 69 °C |
| 60 A | 6 s, nerv failed, our 28 A tier opens | about 95 °C | about 72 °C |
| 60 A | for ever (nothing allows it) | 156 °C, 12 W | 81 °C, 4.1 W |

- The short times assume a 25 s warm-up of the spot around the FET, also a guess. The board has to be measured.
- **Two in parallel is what pro has. Four are to be fitted (accepted for the simulation):** the places exist, it costs two more FETs, and the heat drops by more than half. For the short circuit only one FET counts either way.

**Charge side stays at 100 V.** It only blocks when the charge FETs are off and P+ is above the pack.

| case | across the charge FETs |
|---|---|
| charger or motor spike, clamp `D1` at its 93.6 V limit, pack at 30.4 V, discharge side on or off (its body diodes conduct this way) | 63 V |
| same, plus the charge current (28 A) being cut in 0.5 µs through 0.3 µH of pack wiring | about 80 V |
| the discharge side opening on a short | none: the current runs through the charge FETs' body diodes |

By hand, under the 90 V limit. Below 30.4 V the pack is out of use: at 3 V or less left in it, the first case would pass 90 V. For multisim to confirm. Nothing on today's robot can push current back.

**Plug-in with the pack on.** nerv: head and neck have a seat check; the limb plugs (XT30) and the brake board don't, with about 20 µF assumed behind a limb plug, ramped by the port to about 1 A.

- **The overvoltage latch leaves the discharge FETs half on** when the AFE output is stuck high: 2.4–3.7 V on the gates, and one FET past 300 °C within 60 ms. The latch has to disconnect the AFE from the gate drive instead of fighting it. Opening only the charge FETs is no way out: the robot's current would run through their body diodes, about 90 W at 100 A.
- **At plug-in the discharge gates float up to about 2.5 V.** `R39` at 10 MΩ is too weak; 1 MΩ or lower to be simulated.

## Custom symbols and footprints

Every symbol and footprint we drew, on both boards, against the maker's datasheet. `LOON.md` wants the checker to be someone other than whoever drew the part. This is a summary, not the per-pin record `LOON.md` asks for next to each part; those still have to be written.

| part | board | kind | result | source |
|---|---|---|---|---|
| BQ76952 | both | symbol | matches, 48 pins | TI SLUSE13B |
| RP2350A | both | symbol | matches, 60 pins + pad | RP2350 datasheet, figure 2 |
| BQ77216 | HV | symbol | was wrong; corrected here. Second check by the Loon audit, 2026-12-22: all 24 pins match, and the BQ7721603 has the same pins | TI SLUSE36L |
| ISOW1044DFMR | HV | KiCad library symbol, our footprint `TI_DFM0020A_SOIC-20W_8.1mm` | symbol's 20 pins match. Land now drawn from TI's: 8.1 mm between the rows, KiCad's had 7.25. Record in `lib/U5_ISOW1044_pins.md`, **waiting for a second check** | TI SLLSFF7B |
| LM5164DDAR | HV | KiCad library symbol and `Texas_HSOP-8-1EP_3.9x4.9mm_P1.27mm_ThermalVias` | 8 pins and pad match. Land changed to TI's size (2.95 × 4.9 mm pad, 2.71 × 3.4 mm opening) after the Loon audit | TI SNVSAU4D |
| R_2512_Kelvin | HV | footprint | not checked against the shunt's datasheet: no exact shunt part chosen | – |
| M5_Lug, Busbar_BB1..BB4 | HV | footprint | our own metalwork, no datasheet; being redrawn with the lug layout | – |
| Fab_Note, HV_Power_Keepouts | HV | footprint | no pins | – |
| TDSON-8-1_GSD | HV | footprint | not used any more; remove | – |
| BQ7718 | LV | symbol | matches | TI SLUSAX1L |
| BQ25713 | LV | symbol | matches, 32 pins | TI BQ25713 datasheet |
| SFH-1212A | LV | symbol, footprint | **wrong:** pack current goes through the heater (fault 11) | Dexerials SFH-1212A/1412A |
| AMASS XT30PW(2+2) | LV | footprint | **wrong, the connector won't fit** (below). Not used on HV, which has M5 lugs | Amass drawing, as recorded in `electronics/nerv/LAYOUT_NOTES.md` |
| PowerPad_1x02, WeldTab_21700, SWD_Pogo | LV | footprint | bare copper pads, no part to match | – |

**XT30PW(2+2), LV `J3`.** Positions in mm from pin 1, along the power row and then toward the mating face:

| pin | Amass drawing (nerv's footprint) | ours |
|---|---|---|
| 1 | 0, 0 | 0, 0 |
| 2 | 5.0, 0 | 5.0, 0 |
| 3 | 8.85, 1.23 | 8.75, −1.0 |
| 4 | 8.85, 3.23 | 8.75, 1.0 |

Both signal holes are about 2.2 mm out. nerv's `AMASS_XT30PW22_M` has the right handedness for `J3` on the top side when rotated 180° in KiCad terms: pin 2 and the signals run up the board, mating face to the right. Two things stop a straight swap:

- **Position.** The pin row sits 11.73 mm behind the mating face. For the face to stay where the pack CAD puts it, the row has to move about 4 mm inboard, next to `L1` and into the charger parts.
- **Height.** The body is 5.2 mm and stands on the board. The CAD draws it sunk through the board, which a hole in the footprint doesn't allow. In `pack-head-open.loon` the board top is at 23.4 mm, so the connector reaches 28.6 mm in a 26 mm bay. In `pack_head_parts.loon` it reaches 29.9 mm in a 30 mm case, leaving nothing for the lid. **The connector can't be mounted on this board as drawn in either CAD file.**

nerv's notes also say one dimension in the Amass drawing is ambiguous, and nobody has checked it on a real part.

The connector itself is dropped: the Coordinator approved solder pads and a short lead. The pack end is the female half. Agreed with nogn, and checked against the Amass drawing (XT30PW(2+2)-M.G, LCSC file A815AE62…): looking into nogn `J12`'s face with nogn's board below it, `VBAT` is left, `GND` middle, `PACK_CHG` the upper signal pin (away from the board) and `PACK_HDQ` the lower. Swapping those two puts up to 20 V on the data pin. A real mated pair must be metered before any order.

## Lugs

See `renders/lug-proposal.png`. On paper only; nothing has been test-fitted.

| question | answer |
|---|---|
| thread and torque | stock M5 clinch nut (PEM type S, shank 2) pressed into the 2 mm bar from below; M5 × 6 screw, about 3.2 mm of thread, **2.5 N·m** (about 2.5 kN of clamp, K = 0.2) |
| what stops it spinning | the nut's teeth in the copper. PEM's figure for this nut is 5.3 N·m in 1.5 mm copper. The screw pulls the nut into the bar, not out of it |
| what stops it loosening | medium threadlocker, a paint stripe across head and ring, and a torque recheck after 24 h, because copper and tin settle |
| what the ring clamps on | the copper bar directly. No spring washer; one flat steel washer under the screw head. The nut sits 0.6 mm below the bar's top face, so it can't hold the ring off. The board isn't in the clamped stack |
| what is under the nut | 0.6 mm to the pocket floor, of which 0.25 mm is an insulating sheet bonded to that floor. The gap pad and any metal plate stop at least 5 mm short of every lug, so the pad is never the insulation |
| `BB2` (P+) to `BB3` (B−) | was 1.5 mm, and 0.7 mm from `BB2` to the shunts. Now 3.0 mm and 2.2 mm, with a 1 mm rib of flame-rated (V-0) plastic between the bars and polyimide tape on their tops and facing edges |

Costs: PEM's edge rule (7.1 mm from hole centre) grows the bar eyes from 10 to 14.2 mm. The nut's dimensions and copper figures come from search extracts of PEM's sheets, not the sheets themselves, so they need confirming before the bars are drawn. The rib and the sheet aren't in Loon yet.

## Short circuit: what has to survive

The FETs must interrupt the short themselves. The fuse can't save them: its melting energy (42,500 / 62,500 A²s for BF1) takes at least 40–400 ms at these currents, and the FETs have to open in tens of microseconds. The fuse is there for FETs that have already failed short.

**It isn't shown that they survive.** At turn-off each FET can carry about 230–280 A with 50–100 V across it. The IPT015N10N5's limit curve allows roughly 400 A at 50 V for 10 µs but only about 50 A for 100 µs, at 25 °C. The AFE turns `DSG` off in up to 20 µs with 20 nF; four of these FETs are about 64 nF. Turning off faster raises the voltage spike from the pack's inductance instead: 1 µH at 920 A stores 0.42 J.

Now in the loon, **not simulated**: a local PNP turn-off transistor per bank (`Q11`, `Q12`) and cell-side clamps (`D21..D23`). The `SCD` delay becomes 15 µs, which gives 470–670 A instead of 570–920 A. This has to pass in simulation at 1,200 A with one slow FET before the re-route, or the FETs change.

## Backup overvoltage latch

**When it trips, the robot loses power at once and may fall.** It stays off until someone opens the pack and shorts `TP4` to `TP5`. If a cell is still too high, it trips again.

- `U2` turns on a two-transistor latch (`Q15`, `Q16`) fed from the cells, so it needs neither the AFE nor the MCU.
- The latch ties both gate drives to their sources through `Q13` and `Q14`. 4.7 kΩ from each AFE pin lets it win against an AFE output stuck high (2.3 mA against about 5 mA available, by hand).
- Both banks open, because robot current through the charge FETs' body diodes would be about 90 W at 100 A.
- Latched drain on the cells: about 0.4 mA, about 10 mAh a day.
- It doesn't cover a charge FET that has failed short.

**One failed part.** A latch part that fails "on" opens the output: noticed at once. One that fails "off" is silent, so production has to trip the latch once and check it. A leaking `Q13` could hold the charge bank off while the AFE reports it on: firmware must compare `BAT` and `PACK` and raise a fault at a drop of about 0.5 V or more. The RP2350 reads the latch on GPIO8, but that doesn't find a silent failure.

**Threshold.** Our design limit is that the backup acts before any cell passes 4.35 V, tolerance included. It is deliberately conservative. `U2` is therefore the BQ7721603: 4.30 V, 2 s.

| | chip at 0–60 °C | −40–110 °C |
|---|---|---|
| main protection, AFE `COV` 4.25 V, 0.5 s | 4.235–4.265 V | 4.225–4.275 V |
| backup, BQ7721603 4.30 V, 1.8–2.2 s | 4.28–4.32 V | 4.25–4.35 V |

- **Order.** The main protection acts at least 1.3 s before the backup. Outside 0–60 °C the two bands overlap by 25 mV: a cell held at 4.25–4.275 V could trip the backup alone. Setting the AFE one step lower (4.20 V) would remove the overlap, but then the 50.4 V "full" charge setting would trip it.
- **What can push a cell that high.** Today only a charger. nerv has no brake, and its input diode lets no regen into the pack.
- **If nerv becomes two-way,** the limits in `battery/BMS.md` §5 hold every cell at or under 4.20 V, 50 mV below the backup's lowest trip at any temperature.
- **Warning.** If a cell is still above 4.28 V after the AFE should have acted, the pack sends a fault frame, about 1 s before power is lost.

**A broken cell-sense wire also trips it** (4 s delay): the robot then loses power because of a loose sense lead. The firmware has to warn when a cell reading jumps.

**Head pack.** Same limit, so its `U2` changes from BQ771806 (4.35 V) to BQ771800DPJR: 4.30 V, 4 s, same package, same pins and same active-high output.
- Highest trip 4.324 V at 60 °C and 4.344 V at −40 °C. By interpolation it stays under 4.35 V up to about 100 °C; TI's figure at 110 °C is 4.354 V.
- It covers 2 to 5 cells; our 3-cell wiring is TI's.
- The charger is set to 12.45 V ±0.5 %, at most 4.17 V a cell. If firmware never sets it, its 3-cell default (12.6 V) gives at most 4.22 V. The lowest trip at 0–60 °C is 4.276 V, so there is 55 mV or more if the cells are equal. This trip blows the fuse for good, so imbalance matters:

| charger setting | charger's highest total | a cell trips the backup if it runs above the other two by |
|---|---|---|
| 12.45 V, set by firmware | 12.512 V | 158 mV |
| 12.6 V, chip default | 12.663 V | 82 mV |

- **The charger doesn't react to one high cell.** The BQ25713 sees only the total, so it keeps charging.
- **What should stop it first:** the AFE, now set to open charge at 4.20 V after 0.25 s, well before the backup's 4 s. The firmware used to leave it at the factory 4.35 V, above the backup's 4.30 V, so the fuse would have blown first (fault 19).
- **Now in the firmware library:** the AFE stops charge at 4.20 V, and the firmware at 4.17 V on the highest cell. Balancing isn't switched on yet.

## Stopping charge permanently

For a charge FET that has failed short. The interrupting fuse is Littelfuse MEGA 70 V, 100 A (pro) and 125 A (max): 2,500 A at 70 V DC in Littelfuse's sheet (09/07/2023, read from a reseller's copy), twice the 1,200 A estimate. The sheet gives no time constant for that rating; ours is about 24 µs with 1 µH assumed. The 125 A part carries 101 A at 65 °C and 90 A at 85 °C. Max now opens at 67.8 A at most when sustained, in the AFE's hardware, so that is enough. Pro: 84 and 75 A against 61.6 A.

**Decided (Coordinator, 2026-12-22): a second charge switch, on both packs,** instead of a Setfuse. The Setfuse couldn't be shown safe on max: it may open before the MEGA, above its 1,000 A rating.

**Open item: the MEGA's time constant.** Its sheet gives none for the 2,500 A at 70 V rating. Our worst L/R is about 24 µs (1 µH and 42 mΩ, both assumed). DC fuses are usually tested with time constants in milliseconds, which is harder on them, but that isn't stated for this part, so it proves nothing. **24 µs is not a pass:** the simulation has to run a range, up to milliseconds. Ask Littelfuse when Cam allows it.

## Second charge switch

Designed on paper. **Not in the loon yet:** it splits the B+ bar, so it goes in with the new lugs and bars.

`J1` (B+) → **`Q19`, `Q20` (new)** → `CHG_MID` → `Q1..Q4` → `FET_MID` → `Q5..Q8` → P+

| new part | connection |
|---|---|
| `Q19`, `Q20` IPT015N10N5 | sources on `B_FUSED`, drains on `CHG_MID`, 47 Ω per gate, 16 V zener and 10 MΩ gate to source |
| `U8` BQ76200PW, high-side driver with its own charge pump | `BAT` (2) and `PACK` (11) from `B_FUSED` through a diode and 100 Ω, 1 µF and a 75 V zener; `VDDCP` (1) 470 nF to `BAT`; `CHG` (16) to the gates; `DSG_EN`, `PMON_EN`, `PCHG_EN` to `B_NEG`; `CP_EN` to `CHG_EN` |
| `CHG_EN` (4) | pulled up from `B_FUSED` by 2.2 MΩ, clamped at 5.1 V. Pulled low by the latch (BAT46, from `LAT_N`) or by the MCU's test transistor |
| `CHG_MID` | replaces `B_FUSED` on `Q1..Q4` sources, `D8`, `R38`, `Q11`, `Q13` and the right-hand part of `BB1` |
| test reading | `FET_MID` through 4.7 MΩ / 300 kΩ to RP2350 pin 40 (ADC); test transistor on pin 14 |

**Independence**

| | first switch | second switch |
|---|---|---|
| sense | AFE `U1` | `U2`, own filters |
| driver and gate supply | AFE charge pump | `U8`, own charge pump |
| supply diode and filter | `D7`, `R23` | own |
| latched off by | – | `Q15`/`Q16`, needs no MCU or AFE |
| MCU can | open and close (through the AFE) | only open |

- Nothing on CAN can clear the latch.
- The latch also opens the first switch and the discharge FETs, as before: otherwise robot current would run through the body diodes.
- **Still shared:** the cell harness `J2` (a broken wire trips `U2`, so it fails open), the cells and the B+ lug. I found no single part whose failure closes both switches.

**Test at every start.** Charging stays off (`charge_limit_A` = 0) until both switches pass. Each is opened in turn while the other stays on:
- **On a robot:** with a small load, the drop from B+ to `FET_MID` must rise by about 0.5 V, the FETs' body diodes. A shorted switch shows no change. That is about 36 steps of the RP2350's converter, compared with a reading taken just before.
- **On a charger:** the current must fall to zero while P+ stays above B+.
- No result counts as a failure. The minimum load for a clear reading has to be measured.

**One surge, both switches**

| event | first switch | second switch |
|---|---|---|
| short on the output | carries the current, blocks nothing: `DSG` opens it | same |
| B+ kicks up to about 82 V as the short opens | AFE pins limited by 4.7 kΩ and 75 V zeners (85 V maximum) | `U8` limited by 100 Ω and a 75 V zener (`BAT` 86 V maximum, because its output sits 14 V higher and may reach 100 V) |
| surge or wrong charger on P+, up to 93.6 V at `D1` | one switch may take all of it: about 63 V with the pack at 30.4 V, FETs rated 100 V | same |

They share the FET type, but not the driver, clamp, supply filter or place on the board. **The shared FET type is a weakness:** a surge that kills one can kill the other. By hand only so far. Simulation has to show that one event can't short both, and has to run the surge again with one FET already shorted.

**Cost:** about $8–9 a pack at 100. Two FETs at $3.23 (DigiKey, undated listing), driver $0.5–2 (LCSC to Mouser listings), small parts about $0.5 [est].
**Loss:** 0.1 W at 12 A; about 3.3 W cold and 5 W hot at 66 A.
**Board space:** the FETs need about 21 × 12.5 mm. A home for everything, on paper only, not tried in the layout tool:

| part | place (mm) | what has to move |
|---|---|---|
| clamps `D21..D23` | stacked at x 2–12, y 30–50, between the B+ and B− lugs | `R55`. Tight: the B− eye starts at y 51.4 |
| `Q19`, `Q20` | stacked at x 15–27, y 18–39; current runs left to right into `BB1` | – |
| driver `U8` and its parts | x 22–27, y 40–52 | `D9`, `R39`, `R34` |

## 5 V supply and isolated CAN

In the loon, not simulated or built.

- **`U7` LM5164**, 100 V buck, 5.0 V, 303 kHz. Feeds the AFE's `REGIN` (which makes 3.3 V) and the CAN part. Replaces `Q10`, which would have run about 2 W in a SOT-23.
- **Input surge.** `R90` (4.7 Ω) with 4.4 µF is well damped against 1 µH of wiring (about 1 Ω would be enough), so plugging in shouldn't ring towards 100 V. `D21..D23` hold the cell side near 82 V. The part's limit is 100 V.
- **`U5` ISOW1044** replaces `U5` + `U6`: transceiver and isolated supply in one part, 3.55 mm tall instead of 10.16 mm.
- **Storage.** The buck idles at 10.5 µA typical, 25 µA maximum, and stays on. The CAN part would draw 0.23 mA even when disabled, so `Q17` cuts its supply until the MCU turns it on.
- **Isolation:** the `In1.Cu` plane still runs under `U5`. It has to be cut back in the layout.

## Still planned, not in the loon

- **Second charge switch:** above. Goes in with the new lugs and bars.
- **Undervoltage:** nerv has no firmware, so hart's firmware must open the discharge FETs at 3.0 V/cell (36 V). The AFE's 30.4 V trip stays behind it.
- Placement of the new parts is provisional; it gets redone with the lugs.
