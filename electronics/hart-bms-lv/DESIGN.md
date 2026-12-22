# hart-bms-lv (rev C) — 3S smart battery management board

> **DO NOT ORDER hart-bms-lv rev C, either variant (head or mini). On fab hold since 2026-12-22.**
> **Safety issue, not just a dead board:** the SWD pad row `J4` sits on top of `U1`'s pins and shorts the pins that drive the protection FETs: `AFE_CHG` to `+3V3` and `AFE_DSG` to `GND`. `AFE_FUSE`, which fires the backup chemical fuse, is shorted to `SWDIO`. Pack protection can't be trusted. Don't connect cells to a board built from these files.
> - KiCad 10.0.9 DRC (zones refilled) finds 14 shorts, all between overlapping pads: seven are `J4` on `U1`; the rest are `J1`/`SW2`, `R37` and `Y1` on `TP_B2`, `R34`/`D2`, and `D8`/`D10`/`D11`/`D12`. It also finds 65 unconnected items, 15 courtyard overlaps, 15 hole-to-hole errors, 4 copper-to-edge errors and 3 clearance errors (`J4` on unused `U1` pins).
> - **That count ran without net classes, so its clearance errors don't count.** The Loon has them since 2026-12-22 (`POWER` 0.2 mm, `CHARGE` 0.15 mm, `RETURN`, `KELVIN`; our own choice for at most 21 V). With them this old board has 410 clearance errors and, with holes at least 0.25 mm apart, 23 hole-to-hole errors. That the rules apply was tried with `CHARGE` at 5 mm: 481 findings for that class. The board gets a new layout.
> - `CELL_P` carries the full pack current from the cells to `F1` (10 A fuse on head, 20 A on mini), but it has no pour: only ten 0.09 mm tracks and 5 vias. Its inner-layer sections suit about 0.3 A (IPC-2221, 20 °C rise, 1 oz, calculated).
> - The pack's ground return is open: `J3` pin 2 (pack GND) to `R2` pad 2 (the shunt) has no copper, in the board file and in the Gerbers.
> - `VBAT_OUT` from `Q2` to `J3` runs through one 0.09 mm inner track: 273 mΩ, or 27 W at 10 A (calculated, 20 °C). Its pour doesn't join that path.
> - `VBAT_OUT` and `CHG_VSYS` pours overlap on `F.Cu` at equal priority (7.4 mm²), so fill order decides which net gets the copper. KiCad's DRC doesn't report it.
> - The chemical fuse `F5` is wired wrong on this board: pack current runs through its heater, and both fuse ends are tied to the heater driver. The Loon is corrected, the board isn't. **Open:** the current Dexerials sheet (pinout, land, still made?), and its breaking capacity of 50 A against a short of up to 338 A.
> - The firmware is a library; no program for the board exists. It sets and reads back cell overvoltage and undervoltage, overcurrent, short circuit, charge and discharge temperature and the host watchdog, and keeps the FETs off if a setting doesn't hold. **Overcurrent, undervoltage, discharge temperature and the short-circuit level have only been tested against a simulated chip: don't order until they pass on hardware.** The `CFETOFF`/`DFETOFF` pins and the AFE's fuse output are still unused.
> - After a heat or sensor cut-off the pack stays off until a person taps its button (30 ms to 3 s) with the cells below 50 °C, FETs below 65 °C, chip below 80 °C and both sensors reading sensibly. Plugging in a charger doesn't restart it. The stop is kept in the flash sector at `0x3BF000`, so nothing else may use that sector, the program loader included. Between the chip's own recovery and the button only the firmware holds the FETs off: if the firmware is dead, the chip's 5 s host watchdog does. Bench: repeat the tests in `firmware/tests/heat_latch.rs` on a real board, with power cuts during the flash write.
> - Bench checks for the temperature trips: an FET overtemperature trip clears by itself after cooling (TI says only "if configured for autonomous recovery", and doesn't name the setting); what the chip reports with the cell or FET sensor missing, and shorted; and how warm the chip itself gets in normal use, before its 85 °C cut-off is trusted.
> - Charging stays off (head): the backup overvoltage chip blows the pack fuse for good. The rules that keep a cell away from it are in the firmware library (`firmware/tests/charge_safety.rs`) and pass against a simulated chip only. They have to pass on a real pack first. The charge line also needs its pack-end fuse (working choice Littelfuse 08853.15DR, not in the loon yet).
> - The Gerber zip carries the shorts: all 322 front pads in its `F.Cu` match the board file. The placement is the same in `hart_bms_lv.loon`, so exporting again won't fix it.
>
> Lift this only when the placement and power copper, `F5` and the firmware's protection setup are fixed, the charging rules have passed on a real pack, the pack-end charge fuse is in, KiCad 10.0.9 DRC is clean on the re-routed board, new fab files are made, and Cam approves the order.

Schematic & placement source: `hart_bms_lv.loon` (exported to `hart_bms_lv.kicad_sch` via `vcad`, 167 parts, 111 nets; 66 × 20 mm 4-layer PCB `hart_bms_lv.kicad_pcb`).
Custom symbols & footprints: `lib/hart_bms.kicad_sym` and `lib/hart_bms.pretty/` (`SFH_1212A`, `WeldTab_21700_3x1.5mm`, `AMASS_XT30PW22_M`, `PowerPad_1x02_P3.0mm`, `SWD_Pogo_1x06_P1.27mm`).

## Scope and build options

Implements the `hart-bms-lv` architecture from [`battery/BMS.md`](../../battery/BMS.md) and the head-pack rev C/D decisions in [`battery/SKUL-PACK.md`](../../battery/SKUL-PACK.md) (3S1P Molicel P50B, 66 × 20 mm board over cells, single XT30PW 2+2 lead to nogn J12).

| variant | cells | charger block (`U5` BQ25713 + `Q3`–`Q7`, `L1`, `D2`, `R36`–`R52`, `C35`–`C56`) | external bus |
|---|---|---|---|
| **head** (skul / nogn) | 3S1P P50B | **FIT** (5–20 V in, 2 A input limit, charges to 12.45 V = 4.15 V/cell) | `J3` XT30PW(2+2) S2 = `PACK_HDQ` (`J5` DNP) |
| **mini** (parked) | pack is 2S1P, board is wired for 3S: doesn't fit, see [`BMS.md` §2](../../battery/BMS.md) | **DNP** (pack charged externally through XT30) | `J5` 2-pin JST-GH I²C (`EXT_SDA_HDQ`, `EXT_SCL`) |

## Architecture and key design choices

1. **Two-level hardware protection (no firmware in safety path):**
   - **Level 1 (`U1`: TI `BQ7695202PFBR`, TQFP-48):** I²C + CRC enabled, `REG1 = 3.3 V` enabled by default. 3S cell mapping per SLUSE13B Table 16-3 (`Cell 1 = VC1–VC0`, `Cell 2 = VC2–VC1`, `VC3..VC15` shorted to `VC2`, `Cell 3 = VC16–VC15`). 20 Ω 0603 cell filter resistors allow 50 mA internal passive balancing.
   - **High-side 1+1 protection FETs (`Q1` CHG, `Q2` DSG: `BSC007N04LS6` 40 V 0.7 mΩ):** Common-drain back-to-back in the positive rail (`B_PROT` ↔ `VBAT_OUT`), keeping pack `GND` continuous with only the 2 mΩ shunt `R2` between `B_NEG` and `GND`.
   - **Level 2 (`U2`: TI `BQ771800DPJR`, WSON-8):** Independent 4.30 V / 4 s hardware OVP (3S wiring per SLUSAX1L Fig 9-10: `V3`–`V5` shorted to `B3_F`). Drives `Q8` via Schottky OR-diodes (`D5`, `D6`) to permanently blow `F5` (`SFH-1212A` 12 A 3-terminal chemical fuse). `Q8` returns directly to `B_NEG`.
   - **Primary fuse (`F1`):** 10 A 125 V SMD fuse (`0456010`) in series with `CELL_P`. **Tap fuses (`F2`–`F4`):** 0.5 A 0805 on `B1`–`B3`.

2. **Current sense (`R2` = 2 mΩ, 1%, 50 ppm, 2 W, 2512):**
   - BQ76952 coulomb counter ±200 mV range covers ±100 A.
   - Trip levels, set by firmware at every start and not burned into OTP: `OCD3` 10 A (1 s; `OCD1` stops at 0.43 s), `OCD2` 40 mV = 20 A (100 ms), `SCD` 80 mV = 40 A (30 µs), `OCC` 10 mV = 5 A (100 ms), `CUV` 2.985 V (1 s).
   - RP2350A returns to `GND` (pack side of `R2`), so MCU quiescent current is tracked by the coulomb counter; at 5 A head load the `GND`–`B_NEG` offset is 10 mV (negligible for 3.3 V I²C/HDQ).

3. **MCU and power (`U3`: `RP2350A` QFN-60 + `U4`: `W25Q32JVSSIQ` 4 MB flash):**
   - Powered by its own regulator `U7` (TPS70933, 3.20 V or more in every case) straight from the cells through `D4`. BQ76952 `REG1` only switches it on. When BQ76952 enters `SHUTDOWN` (ship mode), `REG1` drops to 0 V, `U7` goes off (0.15 µA typical) and total pack quiescent draw falls to ~1–3 µA. See "Processor supply" in `../hart-bms-hv/PROTECTION_REVIEW.md`.
   - Shared I²C0 bus (`GPIO0`/`GPIO1`, 4.7 kΩ pull-ups) talks to both `BQ76952` (`0x08`) and `BQ25713` (`0x6B`).
   - `SW1` tactile button pulls `TS2` low to wake from `SHUTDOWN` and is sensed on `GPIO10` (`BTN_SENSE`) for long-press ship mode. Plugging in `PACK_CHG` (S1) generates an AC-coupled ~100 ms pulse via `C18`/`Q9` to wake `TS2` without holding it low.
   - 12 MHz crystal (`Y1`, ABM8-272-T3 only), reset chip (`U6`, 120 ms), internal 1.1 V core buck (`L2` 3.3 µH, polarity marked, `C19` 4.7 µF out, `C23` 10 µF in, filter `R57`/`C58` on `VREG_AVDD`; layout as in the RP2350 datasheet, figure 26), 6-pin SWD + BOOTSEL header (`J4`), and status LED (`D8`).

4. **Head-only charger block (`U5`: TI `BQ25713RSNR`, WQFN-32):**
   - 4-switch buck-boost (`Q3`–`Q6` `CSD17578Q5A`, `L1` 2.2 µH 8 A, `Q7` `AO3401A` P-FET BATFET).
   - **Feeds `VBAT_OUT` (pack side of `Q1`/`Q2`)**, never bypassing the primary AFE protection FETs or coulomb counter.
   - Hardware limits per SLUSD83C:
     - `ILIM_HIZ` divider (`R41` 249 kΩ / `R42` 100 kΩ from `VDDA`, which may be 5.7 to 6.3 V): **1.58 to 2.01 A** input current limit with `R37` = 10 mΩ, before resistor and chip tolerance. nogn's charge switch may trip from 2.31 A.
     - Charge current sense `R50` is on the battery side of `Q7`, as in TI's figure 10-1: `SRN` is also the battery voltage reading.
     - **Open:** `Q7` runs in linear mode below 9.2 V and gets 0.82 W at 6.0 V and 256 mA, too much for a SOT-23.
     - `CELL_BATPRESZ` divider (`R43` 82 kΩ / `R44` 100 kΩ = 54.95% `VDDA` → **3S** default).
     - `IADPT` `R45` = 137 kΩ (2.2 µH inductance setting).
     - `COMP1`/`COMP2` network per SLUSD83C Fig 10-1.
   - Before enabling charge it sets the input limits: 1.8 A, and 10.5 V on the neck's 12 V (in the firmware library). RP2350A programs `ChargeVoltage = 12.45 V` (4.15 V/cell), `ChargeCurrent ≤ 2 A` (256 mA with a cell under 3.0 V, none under 2.0 V; off outside 0 to 45 °C by the hottest and coldest cell sensor, on again from 5 to 43 °C after at least 5 minutes; the BQ76952 opens the charge FET by itself at 52 °C), and services the BQ25713 watchdog.

5. **Rev B physical, electrical, and firmware upgrades:**
   - **Zero-wire 21700 structural top-cap:** 4 perimeter SMD weld-tab pads (`TP_B0`–`TP_B3`, `hart_bms:WeldTab_21700_3x1.5mm`) on `B_NEG`, `TAP_B1`, `TAP_B2`, `CELL_P` allow direct nickel-strip spot-welding onto the PCB while retaining `J1`/`J2` as wired fallback.
   - **2 oz outer / 1 oz inner 4-layer stackup:** Solid `In1.Cu` GND plane, high-current `F.Cu`/`B.Cu` copper pours on `B_NEG`, `B_FUSED`, `B_PROT`, `FET_MID`, `VBAT_OUT`, `CHG_VSYS`, `CHG_SW1`, `CHG_SW2`, `F.Mask` solder-mask relief bars over the main 10 A discharge busbars for reflowed copper busbar / heavy solder fillet, widened gate-drive traces (up to 0.25 mm), thermal/power via farms under `U5`, `U3`, and power pours, and a stitched `F.Cu` GND guard ring around `Y1`.
   - **One-button 4-LED edge fuel-gauge bar:** `D8`, `D10`–`D12` + `R34`, `R53`–`R55` on `RP2350A` `GPIO11`–`GPIO14` along the bottom-right edge next to `J3`. Short tap on `SW1` shows 4-segment SoC; 3 s hold enters BQ76952 `SHUTDOWN` ship mode; active faults blink deterministic fault codes on `D8`.
   - **Flight-recorder BMS firmware (`firmware/`):** `#![no_std]` Rust crate `hart-bms-fw` with 100 ms pre-trigger fault ring buffer + CRC-32 `W25Q32` 4 KiB flash sector codec (`recorder`), online per-cell DC internal resistance estimator \(R_{\text{int}} = \Delta V / \Delta I\) and remaining burst-power calculation (`rint`), 1-button 4-LED UI state machine (`ui`), and SMBus CRC-8 `PACK_HDQ` telemetry frame codec (`hdq`). Verified with `cargo test --manifest-path firmware/Cargo.toml`.

6. **Rev C mechanical pack-fit and routing upgrades (skul 72 × 66 × 26 mm envelope):**
   - **Outward-facing balance connector (`J2`):** Flipped `JST_GH_SM06B-GHS-TB` 180° at `(8.0, 2.5)` so the cable mouth exits flush off the `-Y` board edge instead of into the interior passives.
   - **Low-profile right-angle output (`J3`) & inductor (`L1`):** Replaced vertical 9.2 mm `XT30PB` with right-angle 5.0 mm `AMASS_XT30PW22_M` exiting sideways (`+X`) at `(60.2, 14.35)`, and swapped 4.5 mm `SRN6045TA` to 2.0 mm molded `Coilcraft XAL5020` (`5.3 × 5.5 × 2.0 mm`) at `(54.6, 5.0)`. Total board stack height fits cleanly inside the 26 mm `skul` pack envelope above the 21.0 mm 21700 cells.
   - **Flat underside (`B.Cu` < 1.6 mm) and zero-overhang SMD pads:** Moved `SW1`/`SW2` to `F.Cu` as 1.6 mm Omron `B3U-1000P` micro tactile switches; converted `J1` to flat SMD `PowerPad_1x02_P3.0mm`, `J4` to 0 mm ENIG `SWD_Pogo_1x06_P1.27mm` target pads along the top edge, and `J5` to DNP 1.27 mm SMD pads on `B.Cu`. Re-indexed `TP_B0`–`TP_B3` weld tabs to match the 3S1P 21700 cell positions.
   - **RP2350A right-edge GPIO pinout and 4-layer route:** Moved `CHG_OK`, `CHG_PROCHOT`, `LED_STAT`, `LED_SOC2..4`, and `BTN_SENSE` to right-edge GPIOs `19..25` (pins `31..37`) facing `U5` and the LED bar. Built with the 5-step Rust pipeline (`vcad route` → `hart-route --post-only` → `finish_4l` → `fill_zones` → `drc_render`): 3,286 segments, 484 vias, 11 filled zones (1,218.3 mm²). **Correction (2026-12-22):** this line used to claim 0 unconnected nets, 0 shorts and 0 clearance errors. That came from our own `drc_render`, which never compares pads with pads, so it missed every overlapping-parts short. KiCad 10.0.9 finds 14 shorts, 3 clearance errors and 65 unconnected items; see the notice at the top.

## Space for the next layout (mini)

skul's pack box, 2026-12-22: 26.4 mm wide, 67.2 mm long (y −31 to 36.2), 11 mm high, top corners rounded by 1 mm. The neck wires pass the −y end.
- **The next board is at most 63 × 24 mm**, 1,512 mm² against 1,320 today. Today's 66 × 20 mm board doesn't fit with a wall around it.
- **Rough check, 2026-12-22: it should fit.** 163 parts with their keep-clear areas take 1,427 mm², which is 47 % of both sides of a 63 × 24 mm board. Today's board is at 54 %. This counts area only; it isn't a layout.
  - `J3` (93 mm²) goes. Still to add: the fuse at the pack end, the precharge FET and its resistor, the new output stage with its clamps (short circuit, see `PROTECTION_REVIEW.md`), the right `F5`, and wide copper. With `Q7`, `U6` and the 8-way `J2` in, today's parts fill 49 %.
  - `TH1` goes between `Q7` and `Q2`.
  - **No layout before the output stage passes the short-circuit simulation.**
  - Tall parts have to stay on one side for the 11 mm.
- **`J3`'s footprint was wrong** (audit, 2026-12-22): signal holes 2.2 mm off, power holes too small, body too small. Now the same drawing as nerv's. The body ends 5.9 mm past the board edge; that stays, because the plug goes in the next layout. **The plug's place is marked as wrong for this board** (Coordinator); its land record comes from kore.
- **Cell connections in the next layout (decided after kore's review):**
  - **No weld tabs.** `TP_B0` to `TP_B3` were for the old 21700 lid, which isn't to be printed, and welding straight onto board copper is untested.
  - **`J1` becomes two plated holes** for stranded 14 AWG silicone wire (conductor about 1.9 mm), at least 6 mm apart, each marked + or − in the silkscreen, with a strain relief. Today's pads are 1.0 mm apart, unmarked, and ahead of `F1`.
  - A B− wire between the top cell tap and the first sensor on `J2`.
- The output lead and the cell taps leave at the +y end or the long sides, not at the −y end.

## Storage, and a dead cell

**Storage rule (calculated 2026-12-22, nothing measured):**
- **Putting a pack away:** charge it to about half, then hold the button for 3 s to switch it off. **Charge it every 6 months.**
- **A pack that switched itself off empty:** charge it **within a month**.
- **Don't store it switched on.** The board then uses about 22 mA (the RP2350 busy on one core; the firmware has no sleep mode), so a full pack is empty in about 5 days. The month starts then.

Where the month comes from. The pack switches itself off at 2.8 V per cell, and a cell below 2.0 V ends its life.

| drain with the pack off | typical | highest |
|---|---|---|
| BQ76952 in shutdown (TI) | 1 µA | 3.1 µA |
| second-level overvoltage chip (TI, BQ7718 family) | 1 µA | 2 µA |
| leakage of `Q1`, `Q8` and the resistors on the cells' side | about 1 µA, guess | 3 µA |
| **board** | **3 µA** | **8 µA** |
| the cell's own self-discharge | not known | 10 µA, guess |

A P28A gives about 50 mAh between 3.0 and 2.8 V (lygte-info.dk, 0.2 A). Nobody publishes the part from 2.8 to 2.0 V. Assumed: 40 mAh new, 20 mAh aged.

| from 2.8 to 2.0 V | time |
|---|---|
| new cell, typical board, no self-discharge | about 18 months |
| aged cell, highest board drain | about 3.5 months |
| **aged cell, highest board drain and self-discharge** | **about 1.5 months** |

**To measure on the bench:** the current with the pack off, the charge a P28A has left between 2.8 and 2.0 V, and its self-discharge (voltage of three cells at 2.8 V, left alone for a month).

**A dead cell is remembered for good.** The FETs go off at once at start-up, or after 1 s while running. The permanent record waits until all of this has held for 10 s, and not in the first 3 s after a start:
- a cell reads 0.5 to 2.0 V and no cell reads above 4.3 V;
- no cell moves by more than 50 mV, and no reading is lost;
- less than 100 mA flows either way, and both temperature sensors read sensibly;
- the cells add up to the chip's separate reading of the whole stack, within 0.6 V. TI specifies that reading to 0.5 V only.

**The sum check alone can't find a loose sense wire.** One between two cells moves voltage from one cell to the other and the sum stays right. A loose wire at the top lowers both readings. What finds them is the 0.5 to 4.3 V window: TI's open-wire test pulls a loose wire down until a cell reads about 0 V or its neighbour reads too high. So a cell that reads below 0.5 V is held off but not marked.

- **What the user sees:** five flashes. **What the head gets:** stop code 7 (`0x87` while active) and fault bit 13. It means "replace the pack".
- **The button, a charger or the head can't clear it.** No code in the firmware does. At a bench, after measuring or replacing the cell: erase the 4 KiB flash sector at offset `0x3BF000` over the debug pads `J4`, then restart. That also erases a heat stop.
- **A record that can't be read** is an unknown stop, which the button clears. That doesn't erase the record.
- The chip's own shutdown below 2.0 V now waits 30 s, not 1 s, or the board would be off before the record is written. If the firmware dies, the chip's 5 s watchdog still opens the FETs.
- Not tested on a real pack.

**A cell that won't come back above 3.0 V ends the pack's life too** (Coordinator, 2026-12-22). Under 3.0 V the pack charges at 256 mA, and for one attempt it does so for **60 minutes in total**. By our figures a new P28A needs about 21 minutes from 2.0 V.
- **Only real charging counts:** current into the cells while one reads under 3.0 V. Every minute is written to its own flash sector, `0x3BE000`, so a restart or another head doesn't start it again. A restart loses the minute that was running.
- **Back to 0** only when every cell has stayed at 3.1 V or more for 10 minutes without charging. So deep discharges over the years don't add up.
- **A count that can't be read or stored allows no such charge.** Normal charging isn't affected.
- **What the user sees:** five flashes. **What the head gets:** stop code **11** (`0x8B` while active) and fault bit 13. The text for it: "don't charge, replace". No button clears it.
- nogn's charge switch stops after 65 minutes by itself, as the backup.
- At a bench, after replacing the cell: erase `0x3BF000` and `0x3BE000`, then restart.
- Tested in simulation only.

**The output is checked before the FETs close** (Coordinator, 2026-12-22). A shorted discharge FET shows nowhere while the pack runs, and then nothing can switch the head off any more.
- **When:** at every start, and after every stop before the button works again. Not when only the processor restarts and the head is running.
- **How:** both FETs off, two full rounds of measurements, then the output has to be at least 1.5 V under the cells' sum. A shorted FET leaves about 0.7 V, the charge FET's body diode. And less than 0.1 A may leave the cells. The head's own capacitors get 5 s to fall.
- **If it stays live:** the pack stays off and says why. **What the user sees:** five flashes. **What the head gets:** stop code **12** (`0x8C` while active) and fault bit 13: "replace the pack". The button only makes it look again.
- **The head has to shut down at once on code 12.** With the discharge FET shorted the pack can't switch it off, and the load runs through the charge FET's body diode: about 3 W at 4.7 A, by hand.
- **Not found: a leak of up to about 0.1 A at the plug,** into whatever is connected at that moment. The board's own 22 mA are part of the reading, so the leak itself can be 78 mA before it's seen, give or take the reading's error. With nothing plugged in, no current flows, but the voltage shows a much smaller leak: microamperes are enough to lift an open output. **0.1 A at 12.6 V is about 1 W in the FET and empties a full P28A pack in about a day.** A leak that starts while the pack runs is found at the next start.
- **Also not found:** a shorted charge FET.
- **The start takes about 0.4 s longer,** two rounds of 189 ms.
- **To measure:** the output voltage with both FETs off, hot, with nothing connected, and with a charger plugged in.

**A dead protection chip ends with the FETs off** (Coordinator, 2026-12-22). Every other way to the gates goes through that chip. The processor has its own now: `AFE_DEAD` (GPIO9) high opens both FETs for as long as it stays high (circuit: rose#36). Tested in simulation only.
- **It counts as dead** after 2 s without a valid answer, 3 s without a new round of measurements, or 1 s with its discharge FET on although it has to be off. After 1 s without a round the firmware first looks whether the chip has only restarted.
- **What the user sees:** five flashes, if the chip still answers. **What the head gets:** stop code **13** (`0x8D` while active) and fault bit 13: "replace the pack". From a silent chip there are no frames at all.
- **It stays off** until the button, also after a restart: the reason is in flash, and the pin goes high again within the first millisecond of normal running.
- **The button gives it one more try:** the pin goes low, the chip has to keep its FETs off and finish two rounds, then the pack comes back. A chip stuck on connects the head for about 1 s then, without precharge.
- **A restart of the processor alone** leaves the pin low and the head running.
- **If the processor hangs with the pin low,** the chip's own trips and its 5 s watchdog are left.
- **A dead chip can't switch the pack off for storage.** The board's 22 mA would empty a full P28A pack in about 5 days, so take it out and replace it.
- **Still missing: the test of this path at every start.** An open `R83` shows nowhere. Needed before the first board runs, together with the test of the 3.3 V cut-off.

**A second, slower overcurrent step** (Coordinator, 2026-12-22): 8 A for 10 s, on top of the chip's 10 A for 1 s. It protects the fuse from ageing; see `FUSES.md` (rose#36).
- Time over 8 A adds up, and time under it takes it off again. So 3 s of load with 1 s of rest trips after about four rounds, and equal load and rest never does.
- It counts in memory only: a restart in between starts it again. The trip itself is in flash and stays until the button, like any overcurrent.
- The head may draw up to 7.8 A while it shuts down. That is 0.2 A below the step, so the current reading has to be right to 2 % there. To be measured.
- If the processor hangs, this step is gone. The chip's 5 s watchdog opens the FETs then.

Both tested in simulation only.

## Build and verification

```sh
./build.sh
cargo test --manifest-path firmware/Cargo.toml
```

- Uses `vcad export hart_bms_lv.loon hart_bms_lv.kicad_sch` and `vcad route` + `tools/hart-route` (Rust, no Python).
- `tools/hart-route/` contains the reusable Rust 3-layer transactional rip-up/reroute finisher, gate-drive widener, thermal/power via-farm stitcher, `Y1` guard-ring generator, `F.Mask` busbar relief emitter, and independent DRC + PPM renderer — structured to fold directly into `vcad-ecad-pcb` when `vcad/main` is ready.
- **Tooling note (Python migration flag):** Legacy board folders (`limb-controller/`, `brain/`) still run `netcheck.py` (Python) and KiCad CLI (`kicad-cli sch erc`) for netlist/ERC checks. `build.sh` does not add new Python; netlist checking and ERC should move into `vcad` (Rust) as native subcommands.
