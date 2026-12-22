# Protection review: hart-bms-hv and hart-bms-lv (2026-12-22)

Every pin of the BQ76952, BQ77216 (HV), BQ7718 (LV) and SFH-1212A fuse (LV), checked in the loon against the maker's datasheet. Paper review only: nothing here has been built, simulated or measured. Not reviewed: the LV charger (BQ25713) beyond its pin numbers.

Sources: TI SLUSE13B and SLUUBY2B (BQ76952), SLUSE36L (BQ77216), SLUSAX1L (BQ7718), TI ISO1042 datasheet, Sony/Dexerials SFH-1212A/1412A (03/08/22), Diodes DS33596 rev 6 (ZXMP10A13F).

**The main FETs are high-side** on both boards: N-channel, drains joined at `FET_MID`, driven above pack voltage by the BQ76952's charge pump. `battery/BMS.md` said low-side; corrected.

## Faults found

| # | board | fault | effect | state |
|---|---|---|---|---|
| 1 | HV | `Q9` (precharge) was N-channel; `PDSG` drives a P-channel FET | output live through `R40` after a trip | fixed in the loon |
| 2 | HV | `U2` (BQ77216) symbol had invented pin numbers, including `VC0`, `CD` and `CT` pins the part doesn't have | no backup overvoltage protection | fixed in the loon |
| 3 | HV | `U2` shared the AFE's 20 Ω cell filters | balance current shifts its readings; TI calibrates it with 1 kΩ | fixed: own 1 kΩ + 100 nF per cell |
| 4 | HV | `U2`'s 6 V output went straight to a pin limited to 5.5 V (AFE) and to the RP2350 | over-voltage on both | fixed: halved by `R74`/`R75` |
| 5 | HV | `U2` can only ask the AFE to open the charge FETs. No fuse or second switch | not independent: a dead or unconfigured AFE, or a shorted charge FET, defeats it | **open, needs a decision** |
| 6 | HV | `U5` (ISO1042) had `TXD` and `RXD` swapped | no CAN | fixed in the loon |
| 7 | HV | `C24` on `REG18` was 220 nF; minimum 1.8 µF | AFE's internal supply out of spec | fixed: 2.2 µF |
| 8 | HV | no diode at `BAT`, and the regulator's current ran through the `BAT` filter | AFE can brown out in a short; weaker gate drive | fixed: `D7`, `D10` |
| 9 | HV | no gate clamps on the main FETs (20 V limit); TI's reference design has them | gate damage if the output collapses in a short | fixed: `D8`, `D9`, 16 V |
| 10 | HV | logic supply: `Q10` drops about 45 V linearly in a SOT-23, and the isolated CAN supply draws from `REG2` (45 mA) | about 2 W at 45 mA; overheats, then CAN and MCU drop out | **open, needs a small buck converter** |
| 11 | LV | `F5` footprint: fuse runs between terminals 2 and 4, heater ends at 3. Ours feeds pack current through 1 and 3 and ties 2 and 4 to the heater driver | pack current flows through the heater | open, LV rework |
| 12 | LV | `TAP_B3` reaches the board only through `J2` pin 4, not weld tab `TP_B3` | with weld tabs and no `J2` harness, the backup overvoltage chip has no supply | open, LV rework |
| 13 | LV | firmware writes only the cell count and `FET_ENABLE` | overcurrent, undervoltage, temperature, watchdog, `CFETOFF`/`DFETOFF` and AFE fuse output all off; short-circuit trip at its factory 10 mV (5 A) | open, firmware |
| 14 | LV | firmware sends `FET_ENABLE`, which toggles | an MCU restart without an AFE restart switches normal FET control off | open, firmware |
| 15 | LV | `DESIGN.md` gives `OCD1` a 1 s delay; its maximum is about 0.43 s | 1 s tier must use `OCD3` | open, doc and firmware |
| 16 | LV | no gate clamps; FET limit 20 V, worst case about 24 V if the output collapses | gate stress in a short | open, LV rework |
| 17 | HV | `S3` (unplug sense) must be pulled to P− by the robot plug. nerv's connector doesn't do this | hart stays off, which is the safe side, but the pair won't work | open, harness |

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
| `REG18` 24, `REG1` 35, `REG2` 34, `REGIN` 36, `BREG` 37 | supplies | `C24` corrected; `REG2` load, see fault 10 | Correct | `REG1` on (`-02` part) | on |
| `TS1..TS3` 21–23 | thermistors, wake | two thermistors share `TS3` (already open) | Correct | – | – |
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
| backup overvoltage (`U2`) | off, through the AFE only | on | discharge allowed |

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

**Gate limit.** `Q9` allows ±20 V; `PDSG` drives 9.7 V at most. At pack plug-in `FET_MID` can step 50 V before the AFE is up, so `D6` clamps at 15 V with `R60` (100 kΩ) in series. The 1 MΩ `R59` draws 10 µA of the driver's 30 µA. In a load dump the TVS clamps the bus at up to 93.6 V; gate to source stays clamped, but that is above the AFE's 85 V pin limit, so the bus must be held lower by nerv's brake (60 V).

**Reverse current.** `Q9`'s body diode points from `R40` to `FET_MID`, so a charger can feed `FET_MID`. It can't reach the cells: the charge FETs' body diodes point the other way. So with the charge FETs off there is no charging path, and no series diode is needed. The main discharge FETs' body diodes already do the same thing. This fails only if a charge FET shorts (fault 5).

**`R40`, 1.5 kΩ, 3 W, 2512.** A permanent short with `Q9` stuck on is 50.4² / 1500 = 1.7 W, 56 % of rating. The TE 3522 series is 3 W at 70 °C with a 155 °C limit. Assuming the usual straight-line derating, it is good for 2.5 W at 85 °C, so 1.7 W is 69 %. The maker's own curve still has to be checked. 1.7 W in a 2512 also runs hot, so keep plastic and cells clear of it. Its neighbours in the pack are not checked yet.

**Time.** τ = 1.5 kΩ × C. Exit is within 2.5 V of the pack, which takes 3 τ.

| bus | C | 3 τ |
|---|---|---|
| nerv before its own hot-swap (2.2 + 0.1 + 2.2 µF) | about 5 µF | 22 ms |
| nerv with its hot-swap failed short | about 55 µF | 250 ms |
| one torc direct, no nerv | 107 µF | 480 ms |
| nerv's design ceiling | 1 mF | 4.5 s, longer than the AFE's 2.55 s maximum |

**Proposed: 500 ms timeout, 2.5 V exit.** The AFE checks the exit voltage every 250 ms.

**It will probably time out with nerv attached.** nerv's 5 V converter starts at about 6 V on the bus. 1.5 kΩ can deliver at most 0.42 W, so if nerv's logic draws more than that the bus stalls low. Raising that converter's start voltage to about 30 V (nerv's `R21`) would fix it.

**If it does time out**, the main FETs turn on into a discharged bus:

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
| overcurrent, 1 s | 60 A | 100 A | `OCD3` |
| overcurrent, about 100 ms | 80 A (40 mV) | 120 A (60 mV) | `OCD1`, threshold code 20 / 30, delay code 28 |
| short circuit, 30 µs | 120 A (60 mV) | 200 A (100 mV) | `SCD` |
| undervoltage, 251 ms | 2.53 V/cell (30.4 V) | same | `CUV` code 50, delay code 74 |
| undervoltage recovery | 3.24 V/cell (38.9 V) | same | hysteresis code 14 |
| host watchdog, `CFETOFF`, `DFETOFF` | on | on | all off from the factory |

The normal cutoff stays 3.0 V/cell (36 V), held in firmware through `discharge_limit_A`. The AFE's 2.53 V is the hardware backstop, just above the P50B's 2.5 V limit.

## Custom symbols and footprints

Every symbol and footprint we drew, on both boards, against the maker's datasheet. `LOON.md` wants the checker to be someone other than whoever drew the part. The parts marked "corrected here" were fixed and checked in the same review, so they still need a second checker. This is a summary, not the per-pin record `LOON.md` asks for next to each part; those still have to be written.

| part | board | kind | result | source |
|---|---|---|---|---|
| BQ76952 | both | symbol | matches, 48 pins | TI SLUSE13B |
| RP2350A | both | symbol | matches, 60 pins + pad | RP2350 datasheet, figure 2 |
| BQ77216 | HV | symbol | was wrong; corrected here. **Needs a second checker** | TI SLUSE36L |
| ISO1042DWVR | HV | symbol | `TXD`/`RXD` were swapped; corrected here. **Needs a second checker** | TI ISO1042 datasheet |
| ISO1042DWVR | HV | choice of KiCad footprint | **wrong:** 5.3 mm body assigned, the `DWV` package is the 7.5 mm wide body (`SOIC-8_7.5x5.85mm_P1.27mm`) | same |
| B0505S-1WR3 | HV | symbol, footprint | pins and 2.54 mm pitch match; hole is 0.9 mm, maker suggests 1.0. **Body is 10.16 mm tall and can't fit the 11 mm pocket: replace** | Mornsun B_S-1WR3, 2026.09.07-A/7, p. 6 |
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
