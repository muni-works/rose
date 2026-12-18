# kore v0: RK3588 on an SO-DIMM 260

kore v0 is muni's compute module: an RK3588 board, 69.6 × 45 mm, in the Jetson / Turing RK1 pin map. It drops into nogn in place of the RK1. It is the dry run for kore v1 (RK3668); see `../SPEC.md` §12.

Status, 2026-12-17: **schematic exported (`kore.kicad_sch`, `kore.pdf`), not laid out.**
- `build.sh` runs with the vcad CLI from ~/Developer/vcad/.frog/worktrees/tang-expr-bump (`VCAD=.../target/release/vcad sh build.sh`).
- netcheck passes: 2971 pins, 452 nets.
- ERC: 0 errors (32 rails carry a PWR_FLAG, since they come through passives and the edge connector). Warnings remain: missing `vcad`/`kore` library entries in the KiCad config, Bidirectional-to-Power-out pin types, and EFUSE_PG left unconnected on purpose.
- All 14 symbols come from pin tables in `lib/`. The six small parts (PI6C557-05B, LSF0108, LSF0102, TPS25947, HYM8563, RTL8211F) are read from their vendor datasheets; each csv names its source.
- The netlist checks in "Checks" below ran against `kore.loon` directly.

Labels: [S] sourced · [E] estimate · [G] guess. Source tags in the code: [5B] ROCK 5B v1.423, [5B+] ROCK 5B+ v1.2, [RK1] mainline rk3588-turing-rk1.dtsi, [brain] `../../brain`, [nogn] nogn `module_pins.csv` @ 74ce4c8, [kore] our own choice.

## Files
| file | what |
|---|---|
| `pinmap.csv` | the deliverable pin map: SO-DIMM pin → Jetson name → nogn net → kore net → RK3588 ball / function / GPIO (generated) |
| `gen_kore.py`, `kore_ddr.py` | the circuit as data; they write `kore.loon`, `pinmap.csv` and `soc_unused.txt` |
| `kore.loon` | the schematic, in brain's loon format (generated: edit the .py) |
| `lib/gen_lib.py` | symbols (`lib/kore.kicad_sym`) and footprints (`kore.pretty/`) from the pin tables |
| `lib/rk3588_pins.csv` | 1088 balls, parsed by `lib/rk3588_parse.py` from the RK3588 datasheet Rev 1.1, Table 2-1 (HYY mirror on GitHub, industrialtablet/RK3588-POE-SBC); 6 watermark-split rows were fixed by hand: J15/J16, Y22/Y23, V14/V15 |
| `lib/lpddr5_pins.csv` | Micron MT62F2G32D4DS 315-ball map: Micron Y42M datasheet Fig. 11, parsed by bbox; types cross-checked against the ROCK 5B+ symbol |
| `lib/nogn_module_pins_74ce4c8.csv` | read-only copy of nogn's contract |
| `BOM.md`, `STACKUP.md`, `OPEN.md` | BOM with stock, the stackup/fanout note, the open questions |
| `research/` | the reference reads behind the values (ROCK 5B / 5B+, LPDDR5) |

Regenerate everything:
```bash
cd electronics/kore/v0 && python3 lib/gen_lib.py && python3 gen_kore.py
```

## Blocks
| block | choice | source |
|---|---|---|
| SoC | RK3588, FCBGA1088, 0.65 mm | |
| power in | VDD_IN 5 V → TPS259472 eFuse (EN from POWER_EN, divided ÷2: on at ~2.4 V; I_LIM ~4 A) → VCC_SYSIN | [kore], thresholds [E] |
| PMIC | RK806-1 + RK860-2 (BIG0) + RK860-3 (BIG1) + RK860-2 (NPU), SY8089 1.1 V NLDO, SGM2576 3V3_S0 switch; auto power-on through VDC | [brain]/[5B] |
| DRAM | 2 × Micron MT62F2G32D4DS-020 (8 GB LPDDR5 x32, 315-ball) = **16 GB x64**; CH0 → U_DRAM0, CH1 → U_DRAM1, bits 1:1 | [5B+] |
| DRAM rails | VDD1 1.8 (BUCK10), VDD2H 1.05 (BUCK6, 110k/100k on VFB 0.5 V), VDD2L 0.9 (own SY8089), VDDQ 0.5 (BUCK9, FB = VOUT), SoC VDDQ_CKE = VDD2H through a bead | [5B+], VFB [S RK806 ds] |
| storage | eMMC 5.1 64 GB, HS400, 1.8 V I/O | [brain] |
| NVMe | PCIe3 x4 (PORT0 lanes 0–1, PORT1 lanes 2–3), 220n TX caps on kore | [RK1 pcie3x4] |
| Wi-Fi | PCIe2 x1 on combo PHY 2 (pcie2x1l1) | [RK1] |
| refclk | PI6C557-05B HCSL generator (25 MHz crystal) → PCIe3 PHY PORT0/1 and the NVMe slot; Wi-Fi slot ← SoC PCIE20_2_REFCLK | [5B] split (the 5B uses an XO + Au5426 buffer) |
| GbE | GMAC1 RGMII at 1.8 V → RTL8211F-CG (PHY address 1, 25 MHz from the SoC's ETH1_REFCLKO) → MDI 0–3. Supplies, L and caps from the ROCK 5C sheet 16 | [RK1], [5C] |
| HDMI | HDMI TX0 → DP1 lanes, DC to the edge. Lane order L0..L3 = TMDS D2, D1, D0, CLK, which matches nogn's jack; nogn has the 100n caps, 499R and DDC 2.2k. DDC/HPD/CEC on the M0 pins at 1.8 V | [5B] pins, [S nogn.loon] |
| USB | USB0 = OTG0 (maskrom), VBUSDET tied high; USB1 = HOST0 | [RK1]/[5B] |
| CSI | CAM0 → MIPI_CSI0 lanes 0–1 + CLK0; CAM1 → MIPI_CSI1 lanes 0–1 + CLK0 | [kore] |
| 3.3 V I/O | LSF0108: PCIe WAKE / CLKREQ ×2 / PERST ×2 plus I2C1. LSF0102: CAM_I2C. 2.2k to 3.3 V on kore | [nogn] |
| I2C | I2C3_M0 → nogn I2C1; I2C8_M2 → CAM_I2C; I2C0_M2 / I2C1_M2 → RK860s (internal); I2C6_M0 → RTC | [RK1] for the internal buses |
| RTC | HYM8563 on I2C6, backup = PMIC_BBAT OR VCC_3V3_S3 through a BAT54C (BBAT is never driven); CLKOUT NC | [RK1]/[5B] |
| boot | FORCE_REC (214) → 1k → SARADC_IN0_BOOT (100k to 1.8 V); low = USB maskrom | [5B] |
| I/O domains | PMUIO1 1.8 V, PMUIO2 3.3 V, VCCIO1/3/4/5/6 1.8 V, VCCIO2 = SD rail | [5B], except VCCIO5/6 at 1.8 V [kore] |
| debug | UART2_M0 on test pads | [kore] |

## Checks run
- Every pin nogn uses (163 of 260) is driven, and every pin nogn leaves NC is unassigned. `gen_kore.py` asserts both.
- Every SoC function lookup matches exactly one ball, and no ball is assigned twice (asserted). 888 balls are used; the 200 left are in `soc_unused.txt` (spare PHYs, SARADC, GPIO).
- No SoC signal net reaches more than one SoC ball, except DDR_RESET (4 balls, intended).
  - This check caught an I2C1 name clash between nogn's bus and the NPU-PMIC bus; it's fixed.
- Single-pin nets: only PHY_LED2, PHY_CLKOUT, PHY_XO (25 MHz is driven into XTAL_IN) and EFUSE_PG, all intended.
- Export, netcheck and ERC: see Status.

## Placement (2026-12-17)
`python3 place.py`, then `VCAD_KICAD_SYMBOLS=$PWD/lib VCAD_KICAD_FOOTPRINTS=$PWD vcad export kore.loon kore.kicad_pcb`, then `python3 models3d.py`, which attaches VRML box models (heights [E]) to the packages KiCad has no model for. Renders: `render/place_{top,bottom}.png` (2D) and `render/iso_{top,bottom}.png` (3D).
- **Top:** both LPDDR5s above the SoC. The left M2.5 hole blocks CH0's natural (left) side, so DRAM0 sits in the top-left corner. RK806 and the RK860s are top-right; SoC rail bulk caps ring the SoC.
- **Bottom:** eMMC, PHY, LSFs, eFuse, PCIe clock, RTC and the 0201 SoC decoupling under the ball field.
- **Fill:** courtyard fill is 75 % front and 38 % back. The front is tight for routing.
- **DRC:** no courtyard overlaps. The only `copper_edge_clearance` hits are the gold fingers, which reach the card edge by design. Not routed: 499 unconnected.
- **Holes:** positions come from nogn's standoffs (H5/H6) mapped through the socket's pin 1, about 22 mm in from the fingers [G]. Confirm against the Jetson/RK1 mechanical drawing (OPEN #25).
