# hart-bms-lv (rev A) — 3S smart battery management board

Schematic source: `hart_bms_lv.loon` (exported to `hart_bms_lv.kicad_sch` via `vcad`, 155 parts, 105 nets).
Custom symbols: `lib/hart_bms.kicad_sym` (hand-authored, verified pin-for-pin against TI and Raspberry Pi datasheets).

## Scope and build options

Implements the `hart-bms-lv` architecture from [`battery/BMS.md`](../../battery/BMS.md) and the head-pack rev C/D decisions in [`battery/SKUL-PACK.md`](../../battery/SKUL-PACK.md) (3S1P Molicel P50B, 66 × 20 mm board over cells, single XT30PW 2+2 lead to nogn J12).

| variant | cells | charger block (`U5` BQ25713 + `Q3`–`Q7`, `L1`, `D2`, `R36`–`R52`, `C35`–`C56`) | external bus |
|---|---|---|---|
| **head** (skul / nogn) | 3S1P P50B | **FIT** (5–20 V in, 2 A input limit, charges to 12.45 V = 4.15 V/cell) | `J3` XT30PW(2+2) S2 = `PACK_HDQ` (`J5` DNP) |
| **mini** | 3S P50B | **DNP** (pack charged externally through XT30) | `J5` 2-pin JST-GH I²C (`EXT_SDA_HDQ`, `EXT_SCL`) |

## Architecture and key design choices

1. **Two-level hardware protection (no firmware in safety path):**
   - **Level 1 (`U1`: TI `BQ7695202PFBR`, TQFP-48):** I²C + CRC enabled, `REG1 = 3.3 V` enabled by default. 3S cell mapping per SLUSE13B Table 16-3 (`Cell 1 = VC1–VC0`, `Cell 2 = VC2–VC1`, `VC3..VC15` shorted to `VC2`, `Cell 3 = VC16–VC15`). 20 Ω 0603 cell filter resistors allow 50 mA internal passive balancing.
   - **High-side 1+1 protection FETs (`Q1` CHG, `Q2` DSG: `CSD17578Q5A` 30 V 3.6 mΩ):** Common-drain back-to-back in the positive rail (`B_PROT` ↔ `VBAT_OUT`), keeping pack `GND` continuous with only the 2 mΩ shunt `R2` between `B_NEG` and `GND`.
   - **Level 2 (`U2`: TI `BQ771806DPJR`, WSON-8):** Independent 4.35 V / 3 s hardware OVP (3S wiring per SLUSAX1L Fig 9-10: `V3`–`V5` shorted to `B3_F`). Drives `Q8` via Schottky OR-diodes (`D5`, `D6`) to permanently blow `F5` (`SFH-1212A` 12 A 3-terminal chemical fuse). `Q8` returns directly to `B_NEG`.
   - **Primary fuse (`F1`):** 10 A 125 V SMD fuse (`0456010`) in series with `CELL_P`. **Tap fuses (`F2`–`F4`):** 0.5 A 0805 on `B1`–`B3`.

2. **Current sense (`R2` = 2 mΩ, 1%, 50 ppm, 2 W, 2512):**
   - BQ76952 coulomb counter ±200 mV range covers ±100 A.
   - OTP trip targets: `OCD1` 20 mV = 10 A (1 s), `OCD2` 40 mV = 20 A (100 ms), `SCD` 80 mV = 40 A (<200 µs), `OCC` 10 mV = 5 A.
   - RP2350A returns to `GND` (pack side of `R2`), so MCU quiescent current is tracked by the coulomb counter; at 5 A head load the `GND`–`B_NEG` offset is 10 mV (negligible for 3.3 V I²C/HDQ).

3. **MCU and power (`U3`: `RP2350A` QFN-60 + `U4`: `W25Q32JVSSIQ` 4 MB flash):**
   - Powered directly from BQ76952 `REG1` (3.3 V, 45 mA, preregulated by `Q10` `MMBT5551L` on `BREG`). When BQ76952 enters `SHUTDOWN` (ship mode), `REG1` drops to 0 V and total pack quiescent draw falls to ~1–3 µA.
   - Shared I²C0 bus (`GPIO0`/`GPIO1`, 4.7 kΩ pull-ups) talks to both `BQ76952` (`0x08`) and `BQ25713` (`0x6B`).
   - `SW1` tactile button pulls `TS2` low to wake from `SHUTDOWN` and is sensed on `GPIO10` (`BTN_SENSE`) for long-press ship mode. Plugging in `PACK_CHG` (S1) generates an AC-coupled ~100 ms pulse via `C18`/`Q9` to wake `TS2` without holding it low.
   - 12 MHz crystal (`Y1`), internal 1.1 V core buck (`L2` 3.3 µH + `C19` 22 µF), 6-pin SWD + BOOTSEL header (`J4`), and status LED (`D8`).

4. **Head-only charger block (`U5`: TI `BQ25713RSNR`, WQFN-32):**
   - 4-switch buck-boost (`Q3`–`Q6` `CSD17578Q5A`, `L1` 2.2 µH 8 A, `Q7` `AO3401A` P-FET BATFET).
   - **Feeds `VBAT_OUT` (pack side of `Q1`/`Q2`)**, never bypassing the primary AFE protection FETs or coulomb counter.
   - Hardware limits per SLUSD83C:
     - `ILIM_HIZ` divider (`R41` 232 kΩ / `R42` 100 kΩ from 6 V `VDDA` = 1.807 V → **2.02 A** input current limit with `R37` = 10 mΩ `RAC`).
     - `CELL_BATPRESZ` divider (`R43` 82 kΩ / `R44` 100 kΩ = 54.95% `VDDA` → **3S** default).
     - `IADPT` `R45` = 137 kΩ (2.2 µH inductance setting).
     - `COMP1`/`COMP2` network per SLUSD83C Fig 10-1.
   - RP2350A programs `ChargeVoltage = 12.45 V` (4.15 V/cell), `ChargeCurrent ≤ 2 A` (derated to 1 A above 45 °C on `TS1` middle-cell NTC), and services the BQ25713 watchdog.

## Build and verification

```sh
./build.sh
```

- Uses `vcad export hart_bms_lv.loon hart_bms_lv.kicad_sch` (no Python).
- **Tooling note (Python migration flag):** Legacy board folders (`limb-controller/`, `brain/`) still run `netcheck.py` (Python) and KiCad CLI (`kicad-cli sch erc`) for netlist/ERC checks. `build.sh` does not add new Python; netlist checking and ERC should move into `vcad` (Rust) as native subcommands.
