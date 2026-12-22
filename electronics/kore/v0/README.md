# kore v0: RK3588 on an SO-DIMM 260

**Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](../../../electronics/BEFORE_FIRST_SESSION.md).

> **Unrouted. Do not order.** The committed `kore.kicad_pcb`, checked with KiCad 10.0.9 with zones refilled, 2026-12-22:
>
> - **Unrouted:** no tracks, and at least 499 unconnected items (KiCad stops counting at 499).
> - **No power copper:** the only pours are three GND planes. Nothing carries VDD_IN, whose eFuse limit is set for about 4 A [E].
> - **Three footprints are wrong:** the memory's rows are 0.65 mm apart instead of 0.7, every finger of the module edge misses its contact, and U4 would short IN to OUT. See [FOOTPRINTS.md](FOOTPRINTS.md).
> - **0 shorts,** which means little until the board is routed.
>
> `kore.loon` has newer power and decap copper that this board file predates. It isn't ready to order either: the DDR is unrouted and the power rails on In3 are split.

kore v0 is muni's compute module: an RK3588 board, 69.6 × 45 mm, in the Jetson / Turing RK1 pin map. It drops into nogn in place of the RK1. It is the dry run for kore v1 (RK3668); see `../SPEC.md` §12.

**kore is not a replacement for [nogn](../../nogn).** nogn is the robot's brain board: power input, cameras, network and connectors. kore is only the compute module that plugs into nogn's module socket. It doesn't work without a carrier like nogn.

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
| `ESCAPE.md` | how the DDR signals leave the chips without deep blind vias (paper check) |
| `ORDER.md` | whether the DDR signals can be untangled and matched between the chips (paper check: not yet) |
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
```
python3 gen_kore.py && python3 place.py
VCAD_KICAD_SYMBOLS=$PWD/lib VCAD_KICAD_FOOTPRINTS=$PWD vcad export kore.loon kore.kicad_pcb
python3 models3d.py && python3 art.py
```
`models3d.py` builds VRML models for the packages KiCad lacks: a ball field, substrate, die and land-side caps on the SoC, and dot-matrix laser markings. Heights are [E]. After changing a model, clear `~/Library/Caches/kicad/9.0/3d`, or KiCad renders the old one. `art.py` sets the black mask, ENIG and the silk art. Renders: `render/place_{top,bottom}.png` and `render/iso_{top,bottom}.png`.
- **Mechanics** come from the Jetson Orin Nano module drawing (DS-11105-001 v1.5 §5.5) [S].
  - The SoC sits on the module's GPU centroid, so a Jetson thermal plate lands on it.
  - Holes: 4× Ø3.2 plate holes and 2× Ø2.75 standoff holes on the far edge.
  - The back keeps clear of the thermal bracket: an X of 5 mm arms plus a 6 mm bar.
- **Top:** DRAM0 left of the SoC, DRAM1 right, between the plate holes. The PMIC is in the top band; the RK860s and passives fill the rest.
- **Bottom:** eMMC, PHY, LSFs, eFuse, PCIe clock, RTC and the SoC decoupling, all around the bracket. Parts there are ≤ 1.4 mm tall.
- **Silk:** KORE wordmark, a core emblem (8 ticks for 4 big + 4 little cores), a spec strip, and pin 1/2/259/260 markers.
- **DRC:** no overlaps or shorts. The only `copper_edge_clearance` hits are the fingers, which reach the edge by design. Not routed: 499 unconnected.
