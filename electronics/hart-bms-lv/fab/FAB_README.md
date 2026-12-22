# hart-bms-lv rev C — Fabrication & Assembly Package

**The package was deleted on 2026-12-22 (Gerbers, drill files, zip, BOM and CPL): its files were wrong in themselves and the board has shorts. Commit `b2c627c1` had it.** Below: why, and what still applies to the next one.

**Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](../../../electronics/BEFORE_FIRST_SESSION.md).

> **DO NOT ORDER hart-bms-lv rev C, either variant (head or mini). On fab hold since 2026-12-22.**
> **Safety issue, not just a dead board:** the SWD pad row `J4` sits on top of `U1`'s pins and shorts the pins that drive the protection FETs: `AFE_CHG` to `+3V3` and `AFE_DSG` to `GND`. `AFE_FUSE`, which fires the backup chemical fuse, is shorted to `SWDIO`. Pack protection can't be trusted. Don't connect cells to a board built from these files.
> - KiCad 10.0.9 DRC (zones refilled) finds 14 shorts, all between overlapping pads: seven are `J4` on `U1`; the rest are `J1`/`SW2`, `R37` and `Y1` on `TP_B2`, `R34`/`D2`, and `D8`/`D10`/`D11`/`D12`. It also finds 65 unconnected items, 15 courtyard overlaps, 15 hole-to-hole errors, 4 copper-to-edge errors and 3 clearance errors (`J4` on unused `U1` pins).
> - `CELL_P` carries the full pack current from the cells to `F1` (10 A fuse on head, 20 A on mini), but it has no pour: only ten 0.09 mm tracks and 5 vias. Its inner-layer sections suit about 0.3 A (IPC-2221, 20 °C rise, 1 oz, calculated).
> - The pack's ground return is open: `J3` pin 2 (pack GND) to `R2` pad 2 (the shunt) has no copper, in the board file and in the Gerbers.
> - `VBAT_OUT` from `Q2` to `J3` runs through one 0.09 mm inner track: 273 mΩ, or 27 W at 10 A (calculated, 20 °C). Its pour doesn't join that path.
> - `VBAT_OUT` and `CHG_VSYS` pours overlap on `F.Cu` at equal priority (7.4 mm²), so fill order decides which net gets the copper. KiCad's DRC doesn't report it.
> - The chemical fuse `F5` is wired wrong. On the SFH-1212A the fuse runs between terminals 2 and 4 (the long sides) and the heater ends at terminal 3 (a short side). Our footprint puts pack current through the short sides, so through the heater, and ties both fuse ends to the heater driver.
> - The firmware is a library; no program for the board exists. It sets and reads back cell overvoltage and undervoltage, overcurrent, short circuit, charge and discharge temperature and the host watchdog, and keeps the FETs off if a setting doesn't hold. **Overcurrent, undervoltage, discharge temperature and the short-circuit level have only been tested against a simulated chip: don't order until they pass on hardware.** The `CFETOFF`/`DFETOFF` pins and the AFE's fuse output are still unused.
> - Charging stays off (head): the backup overvoltage chip blows the pack fuse for good. The rules that keep a cell away from it are in the firmware library (`firmware/tests/charge_safety.rs`) and pass against a simulated chip only. They have to pass on a real pack first. The charge line also needs its pack-end fuse (working choice Littelfuse 08853.15DR, not in the loon yet).
> - **The deleted Gerbers were wrong in themselves, folder and zip alike. Don't order from an old copy, even once this hold is lifted.** `fab_export` drops the shapes of free-form pads, so the drain leads of `Q1`–`Q6` and `Q8` are mostly under solder mask, and it flips back-side pads twice, so `J5`'s two pads are swapped. The tool now refuses to run. New files come from the board with KiCad 10.0.9.
> - The deleted zip carried the shorts too: all 322 front pads in its `F.Cu` match the board file. The placement is the same in `hart_bms_lv.loon`, so exporting again won't fix it.
>
> Lift this only when the placement and power copper, `F5` and the firmware's protection setup are fixed, the charging rules have passed on a real pack, the pack-end charge fuse is in, KiCad 10.0.9 DRC is clean on the re-routed board, new fab files are made, and Cam approves the order.

The deleted files came from `hart_bms_lv.kicad_pcb` through our own `fab_export`, which is faulty and out of use (see above).

## Board & JLCPCB stackup settings
- **Dimensions:** `66.0 x 20.0 mm` (single PCB or 5-up V-score/mouse-bite panel)
- **Layers:** 4 (`F.Cu`, `In1.Cu` GND plane, `In2.Cu` signal/power, `B.Cu`)
- **Thickness:** `1.6 mm` (`JLC04161H-3313` or equivalent 4L FR-4 TG155)
- **Copper weight:** **2 oz outer (`F.Cu` / `B.Cu`), 1 oz inner (`In1.Cu` / `In2.Cu`)**
- **Surface finish:** **ENIG-RoHS** (required for QFN-60 0.4 mm pitch `U3`, `J4` SWD pogo pads, and `TP_B0..B3` weld tabs)
- **Solder mask / Silkscreen:** Matte Black / White (Muni board family standard)
- **Min trace / space:** `0.10 / 0.10 mm` (`4 / 4 mil`), min via drill `0.25 mm` (`0.45 mm` pad)
- **Verify before upload:** Spot-check the new Gerber zip from KiCad in JLCPCB Gerber Viewer, confirming the 4 `F.Mask` busbar relief bars over `B_NEG`, `B_FUSED`, `FET_MID`, and `VBAT_OUT` appear exposed for reflowed busbar/heavy solder fillet.

## Assembly variants (`head` vs `mini`)

| Variant | Target Pack | Cells | Placed Parts | Charger (`U5`, `Q3`–`Q7`, `L1`, etc.) | Primary Fuse (`F1`) | External Bus |
|---|---|---|---|---|---|---|
| **`head`** | `skul` head pack | 3S1P P50B | 151 FIT, 7 DNP/pad | **FIT** (`BQ25713`, 20 V PD -> 12.45 V / 2 A) | `0453010.MR` (10 A 125 V NANO2) | `J3` XT30PW(2+2) S1=`PACK_CHG`, S2=`PACK_HDQ` (`J5` DNP) |
| **`mini`, parked: don't build** | `kywy` mini brick | 2S1P P50B | 104 FIT, 54 DNP/pad | **DNP** (kywy carrier charges externally) | `0456020.ER` (20 A 125 V NANO2) | `J3` XT30 power + `J5` 2-pin I2C (`EXT_SDA_HDQ`, `EXT_SCL`) **FIT** |

**The `mini` variant is parked** (`battery/BMS.md` §2): the BQ76952 covers 3–16S, so the 2S strap below is outside its range. Kept for reference only.

Note for `mini` 2S bring-up: on a 2S1P stack, tie `TAP_B2` to `TAP_B1` at `J2` (or jump `VC2` to `VC1` and `BQ7718` `V3` to `V2`) per TI SLUSE13B Table 16-3 (2S cell strap) and set BQ76952 `VCell Mode = 0x8003` (cells 1 and 16 active).

## Verified sourcing & BOM catches (checked 2026-12-20)
- **`U1` (`BQ7695202PFBR`):** JLCPCB `C3038665` / DigiKey `296-BQ7695202PFBRCT-ND`. Must be the `-02` suffix (I2C + CRC + `REG1 = 3.3 V` enabled by default); base `BQ76952PFBR` (`C2862742`, 7,745 in stock) ships with `REG1` disabled and cannot boot `U3` without external 3.3 V OTP programming first.
- **`L1` (2.2 uH, 2.0 mm height):** Coilcraft `XAL5020` tops out at 1.2 uH (`XAL5020-122MEC`). Populate **`XGL5020-222MEC`** (Coilcraft direct, $2.55 ea, exact same `5.3 x 5.5 x 2.0 mm` footprint, 2.2 uH, 16.3 mOhm, 7.6 A Isat, 10.7 A Irms) or **TDK `SPM5020T-2R2M-LR`** (`5.4 x 5.1 x 2.0 mm`, 2.2 uH, 7.0 A Isat, in stock at DigiKey & Mouser) so `R45 = 137 kOhm` stays exact.
- **`U5` (`BQ25713RSNR`):** LCSC `C2878935` (2,822 in stock, $5.45) / DigiKey `296-50953-1-ND`.
- **`U3` (`RP2350A`):** LCSC `C42411118` (~5,338 in stock, ~$1.65).
- **`U4` (`W25Q32JVSSIQ`):** LCSC `C179173` (10,924 in stock, $0.25).
- **`J3` (`XT30PW(2+2)-M.G.B`):** LCSC `C19268030` (49,202 in stock, $0.62); mating wire plug `XT30(2+2)-F.G.B` is LCSC `C19268028` ($0.38).
- **`J2` (`SM06B-GHS-TB(LF)(SN)`):** LCSC `C133065`.
- **`SW1`, `SW2` (`B3U-1000P`):** LCSC `C231329` (79,030 in stock, $0.16).
- **`F5` (`SFH-1212A`):** Dexerials/Sony Chemicals 12 A 3-terminal chemical fuse (7.4–13.8 V heater operating range covers both 2S `mini` and 3S `head`); hand-populate or consign to assembly house.
- **`Q1`–`Q6` (`CSD17578Q5A`):** Active at TI/DigiKey (`296-48512-1-ND`); if assembling turnkey at JLCPCB without consignment, `AON6512` / `SIR880DP` in 5x6 DFN-8 are pin-compatible 30 V alternatives.

## Polarity, supply-parts, copper and bridge checks

Required before any order: [LOON.md](../../../LOON.md), "Before a board can be ordered", items 6 to 9. A blank or outdated row blocks the order. If the board changes, run them again.

| Check | Board commit | Check's commit | Result | Read by |
|---|---|---|---|---|
| `shared/polarity-check` | – | – | **not run on this package** | – |
| multisim `hart-check run=clamps` | – | – | **not run on this package** | – |
| `shared/supply-parts` | – | – | **not run on this package** | – |
| `shared/bridge-check` | – | – | **not run on this package** | – |
| `shared/copper-check` | 8c8e645 | 05b1057 | No via or trace is laid by hand in the Loon. All 484 vias, 3286 traces of the board are in the (now deleted) fab files. Areas: the Loon's only one is on the board and filled. **10 more are only on the board**, among them `FET_MID`, `B_PROT` and `VBAT_OUT`. How well they're filled isn't checked | – |
