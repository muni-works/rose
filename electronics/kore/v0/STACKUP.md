# kore v0: stackup, fanout and area

> **Made with a wrong memory footprint (rows 0.65 mm apart, the chip has 0.7).** The fanout and area figures at the memories have to be redone, see [FOOTPRINTS.md](FOOTPRINTS.md).

## Constraints
- **Card thickness ≈ 1.2 mm** [E]. Jetson SO-DIMM modules use a DDR4-SO-DIMM-style 260-pin edge, and the socket wants a 1.2 mm card. Check against the Orin Nano module mechanical drawing before ordering.
- **No 0.4 mm HDI.** The finest pitches are:
  - RK3588: 0.65 × 0.65 mm
  - LPDDR5 315-ball: 0.8 (columns) × 0.7 (rows) [S: Micron, package DS]. The footprint still has 0.65
  - eMMC: 0.5 mm, but only ~35 of its 153 balls carry signals
- **LPDDR5:** 6400 MT/s on the RK3588 [S, Rockchip brief], WCK at up to 3.2 GHz. DQ, WCK and RDQS need tight length and skew matching. This drives layer count more than the BGA pitch does.

## Proposed stackup: 10 layers, 1.2 mm, through-vias plus one laser layer as an option [E]
| L | use |
|---|---|
| 1 | top: SoC, DRAM ×2, PMIC, fanout, short DDR CA |
| 2 | GND |
| 3 | signal: DDR DQ byte lanes (stripline) |
| 4 | power: VDD_CPU_BIG/LIT, GPU, NPU, LOGIC regions under the SoC |
| 5 | GND |
| 6 | signal: DDR CA / WCK, PCIe, CSI |
| 7 | power: VDDQ / VDD2H / VDD2L, 1.8 / 3.3 V |
| 8 | GND |
| 9 | signal: low speed, RGMII, HDMI breakout to the edge |
| 10 | bottom: eMMC, PHY, decoupling under the BGAs, edge fingers |

**Impedances** (target, fab to confirm):
- 40 Ω single-ended / 80 Ω differential for LPDDR5 DQ/CA/WCK [E, Rockchip LP5 guide not in hand]
- 85 Ω differential for PCIe
- 100 Ω differential for HDMI, CSI and MDI
- 90 Ω differential for USB

**Copper:** 1.2 mm over 10 layers leaves ~0.09 mm dielectrics at 0.5 oz inner copper [E]. That's standard at JLC/PCBWay for 10L 1.2 mm.

## Fanout
> **Being reworked, 2026-12-22.** Blind vias may cross one dielectric only, so the DDR fanout needs two staggered laser layers on top, not the one assumed here. See [`ESCAPE.md`](ESCAPE.md). No fab has confirmed it.

- **SoC, 0.65 mm:** dog-bone with 0.20 mm drill / 0.40 mm pad through-vias in the diagonal channel between four balls.
  - The diagonal gap is 0.92 mm, so a 0.40 pad leaves ~0.26 mm clearance per side [E]. Fine at 4/4 mil.
  - One 0.075 mm (3 mil) trace passes between two 0.30 mm pads: 0.35 mm gap, 0.1375 mm clearance per side. Rows 1–2 escape on L1 and the inner rows by via.
  - If DRC shows the inner DDR rows can't escape, use **via-in-pad (VIPPO) on those balls only, mechanical 0.15 mm drill**, as brain did with laser vias. A 1+8+1 laser layer is the fallback.
- **LPDDR5 315-ball:** same dog-bone, planned for a 0.65 mm row pitch. The chip has 0.7, to be redone.
  - Place the DRAMs on **top, either side of the SoC, CH0 left and CH1 right**, so the byte lanes run straight across L3/L6.
  - Bits are 1:1 by name, as on [5B+]. Rockchip allows no DQ or CA swaps, and no full D0 route was found with the present gap; see [`ORDER.md`](ORDER.md).
- **Decoupling:** 0201 100n on the bottom under the SoC and DRAM ball fields; bulk 22u/47u at the PMIC/RK860 outputs.
- **Edge fingers:** hard gold, 30 µin [E]. Bevel per the socket spec. No copper pour within 1 mm of the fingers on inner layers [E].

## Area budget, 69.6 × 45 = 3,132 mm² per side
Strip off the ~4.5 mm finger band and the mounting-hole keep-outs, which leaves about 2,650 mm² per side [E].

| part | top mm² | bottom mm² |
|---|---:|---:|
| RK3588 23 × 23 + 1 mm keep-out | 625 | (decaps) |
| LPDDR5 ×2, 12.4 × 15 + keep-out | 420 | (decaps) |
| RK806 7 × 7 + 10 inductors + caps | 300 | |
| RK860 ×3 + MD-3030 inductors + caps | 180 | |
| eMMC 11.5 × 13 | | 170 |
| RTL8211F 5 × 5 + 25 MHz path + caps | | 60 |
| PI6C557 + XO, LSF ×2, eFuse, RTC + xtal, SY8089 ×2, SGM2576 | | 150 |
| test pads, fiducials, labels | 40 | 40 |
| **sum** | **~1,565** | **~420** |

- **Utilization:** ~60 % of the top, ~16 % of the bottom. It fits, with routing room [E].
- **Bottom height:** nogn's plate and socket set the bottom-side height. The eMMC (~0.8–1.0 mm) is the tallest part on the bottom. Confirm the socket's under-module clearance with nogn (OPEN.md).
- **Thermal:** the SoC is under nogn's module plate (top side up, Jetson style), at ~10–12 W sustained [E]. No separate heatsink on kore.
