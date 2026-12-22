# nogn: power-copper targets

Written before any copper moved (2026-12-22), after nerv's `POWER_COPPER.md` ([PR #50](https://github.com/muni-works/rose/pull/50)). A board that misses a target here is not orderable, even if DRC passes.

**Status: targets, plus a placement sketch for the module 5 V stage. The board file is unchanged.** `nogn.loon` now holds the sketch, so it no longer matches `board/nogn_routed.kicad_pcb` until the re-route.

Labels: **[D]** datasheet or vendor spec, **[C]** calculated or solved, **[E]** estimate. **Nothing here is measured:** no nogn board has been powered.

## What is wrong today

`place/route.sh` declared the currents (`+5V_MOD=8`, `V12=7.5`, ...), but `vcad route` finished with "0 synthesized pours" and laid every power net at 0.1 mm. It gave no warning about the currents.

DC solve of the committed board, zones filled by KiCad 10.0.9, 20 °C, 0.05 mm grid, torc's solver **[C]**. **Every path below opens when tracks under 0.3 mm are removed**, so signal-width tracks carry all of the current.

| Path | R today | Target |
|---|---|---|
| `CHUK_48V` J800 → U800 | 303 mΩ | 20 mΩ |
| `VWIDE` U800 → Q1 | 117 mΩ | 20 mΩ |
| `WB_SW` Q1 → L1 | 253 mΩ | 2 mΩ |
| `V12` L1 → Q3 | 7.6 mΩ | 3 mΩ |
| `V12` L1 → Q19 | 6.9 mΩ | 10 mΩ, but opens without thin tracks |
| `VSYS_OR` Q3 → U5 | 405 mΩ | 5 mΩ |
| `VSYS_OR` Q3 → U6 | 211 mΩ | 8 mΩ |
| `VSYS_OR` Q15 → U5 | 171 mΩ | 5 mΩ |
| `M5_SW` U5 → L2 | 100 mΩ | 1.5 mΩ |
| `+5V_MOD` L2 → module | 22 mΩ | 2 mΩ |
| `+5V` L3 → fan J30 | 505 mΩ | 30 mΩ |
| `+3V3_M2` L4 → J31 | 68 mΩ | 8 mΩ |
| `CHG_VIN` Q19 → F1 | 70 mΩ | 20 mΩ |
| `PACK_CHG` F1 → J12 | 60 mΩ | 20 mΩ |
| `VBAT` J12 → Q15 | 5.1 mΩ | 3 mΩ |

At 8 A, `M5_SW` alone would lose 0.8 V and 6.4 W. `GND` returns are not solved yet: that job hit its time limit.

**Placement causes much of this.** `U5` (module 5 V buck) sits about 22 mm from its inductor `L2`, and `L2`'s output capacitors `C35`-`C37` are another 25-40 mm away. `U6`/`L3` are about 21 mm apart. Wider copper alone won't fix that; the parts have to move.

## Loads

| Load | Rail | Power | Source |
|---|---|---|---|
| Orin NX module, 40 W mode | `+5V_MOD` | 40 W | [E] `DESIGN-nxhat.md`; NVIDIA's datasheet was not read |
| Speakers, 2 × 3 W | `+5V` | 6.7 W | [E] 3 W each from `nogn.loon`, 90 % amplifier efficiency assumed |
| Fan | `+5V` | 1 W | [E] no fan chosen |
| Mic array (XVF3800) | `+5V` | 1 W | [E] |
| Hub, Ethernet, deserializer, sensors, CAN | `+5V` → `+3V3` | 3 W | [E] |
| NVMe SSD, 2230 | `+3V3_M2` | 5 W | [E] no drive chosen |
| Wi-Fi, AX210 | `+3V3_M2` | 2 W average, 5 W peak | average [E]; peak [D] 1.54 A at 3.3 V, ADLINK EWK-M2-AX210, not Intel |
| Cameras, 2 × AR0234 GMSL2 | `V12` | 2.5 W | [D] TechNexion, 1.25 W each at 1920 × 1200, 60 fps. e-con, our vendor, publishes none that I found |
| Head pack charging | `V12` | 24 W | [D] 2 A limit, `hart-bms-lv/DESIGN.md` |

Converters assumed 93 % each **[E]**.

| Case | At 12 V | At the 48 V input | 48 V | 36 V |
|---|---|---|---|---|
| Everything on, no charging | 66 W | **71 W** | 1.47 A | 1.96 A |
| Everything on, plus charging | 90 W | 96 W | 2.0 A | 2.7 A |
| Module at 25 W, no charging | 49 W | 53 W | 1.11 A | 1.48 A |

This replaces the 59 W I gave nerv, which left out the cameras and Wi-Fi.

- **Full load only just fits 1.5 A at 48 V**, and doesn't fit below about 47 V.
- **At 36 V, 1.5 A gives about 50 W at 12 V.** That fits only with the module at 25 W, with almost nothing to spare.
- **Charging can't run alongside full load at any pack voltage.** 90 W is also over the 12 V buck's 60 W (5 A) design.

## Targets

Copper only, pad to pad, 20 °C. FETs, inductors, the fuse and connector contacts are separate. Copper is about 24 % higher at 80 °C.

| Path | Current | Max R | Drop | Loss |
|---|---|---|---|---|
| `CHUK_48V` J800 → U800 | 1.5 A (3 A for 31 ms) | 20 mΩ | 30 mV | 45 mW |
| `VWIDE` U800 → Q1 | 1.5 A | 20 mΩ | 30 mV | 45 mW |
| `WB_SW` Q1 / Q2 → L1 | 7 A | 2 mΩ | 14 mV | 98 mW |
| `V12` L1 → Q3 | 7 A | 3 mΩ | 21 mV | 147 mW |
| `V12` L1 → Q19 | 2 A | 10 mΩ | 20 mV | 40 mW |
| `VSYS_OR` Q3 or Q15 → U5 | 5 A | 5 mΩ | 25 mV | 125 mW |
| `VSYS_OR` Q3 or Q15 → U6, U7, each | 2 A | 8 mΩ | 16 mV | 32 mW |
| `M5_SW` U5 → L2 | 8 A | 1.5 mΩ | 12 mV | 96 mW |
| `+5V_MOD` L2 → module | 8 A | 2 mΩ | 16 mV | 128 mW |
| `P5_SW`, `M2_SW` | 3.5 A | 3 mΩ | 11 mV | 37 mW |
| `+5V` L3 → each amplifier, U8, U20 | 2 A | 15 mΩ | 30 mV | 60 mW |
| `+5V` L3 → fan J30 | 0.5 A | 30 mΩ | 15 mV | 8 mW |
| `+3V3_M2` L4 → J31, J701 | 3.5 A | 8 mΩ | 28 mV | 98 mW |
| `VBUS_C` J11 → U12, `VBUS_PD` U12 → Q18 | 5 A | 5 mΩ | 25 mV | 125 mW |
| `CHG_VIN`, `PACK_CHG`, each | 2 A | 20 mΩ | 40 mV | 80 mW |
| `VBAT` J12 → Q15 | 7.5 A | 3 mΩ | 23 mV | 169 mW |
| `GND` module → L2 / U5 return | 8 A | 1 mΩ | 8 mV | 64 mW |
| `GND` J12 → converters | 7.5 A | 2 mΩ | 15 mV | 113 mW |
| `GND` buck Q2 → J800 | 1.5 A | 5 mΩ | 8 mV | 11 mW |

7 A on `V12` is the buck's current limit, not a normal load. `VSYS_OR` and `VBAT` are sized for a 9 V head pack, where currents are highest. The limits are engineering choices, not from a standard.

## Placement sketch 1: module 5 V stage (for review)

Declared in `nogn.loon`. Signals are not routed. Copper, courtyards and pours: [front](place/power_sketch_F.svg), [back](place/power_sketch_B.svg).

| Path | Today | Sketch | Target |
|---|---|---|---|
| `M5_SW` U5 → L2 | 100 mΩ | 0.28 mΩ | 1.5 mΩ |
| `+5V_MOD` L2 → module | 22 mΩ | 0.56 mΩ | 2 mΩ |

Solved **[C]** as in "What is wrong today"; removing tracks under 0.3 mm changes nothing. These are best cases, because signal routing will cut into the pours.

- **Moved:** `U5` now sits beside `L2`, and `C35`-`C37` sit below the module's 5 V pins. `U8`, `U11` and their small parts take `U5`'s old corner. 23 parts move in all.
- **Cost:** `C21` and `C23`, two of the 12 V buck's six output capacitors, trade places with `U5`'s input capacitors. They end up about 25 mm away, so the 12 V stage sketch must bring them back or show they aren't needed.
- **KiCad 10.0.9, zones refilled:** 0 `shorting_items`, 0 `clearance`, 0 `tracks_crossing`. Two `courtyards_overlap` remain, the module socket over `H1` and `H2`, as on today's board. 499 unconnected, as expected with nothing routed.
- **Pours of different nets overlapping at equal priority:** none.
- **Not covered yet:** `VSYS_OR` into `U5`, `GND` returns, temperature rise, and every other rail. Whether the signals still route is not known.

## Temperature rise: 20 °C or less

IPC-2221, k = 0.048 outer and 0.024 inner; vias on a 20 µm barrel **[C]**. Outer copper is 0.035 mm, inner 0.0152 mm.

| Current | Outer width | Inner width | 0.2 mm vias | 0.3 mm vias |
|---|---|---|---|---|
| 1.5 A | 0.35 mm | 2.1 mm | 2 | 2 |
| 2 A | 0.51 mm | 3.1 mm | 3 | 2 |
| 3.5 A | 1.1 mm | 6.7 mm | 5 | 4 |
| 5 A | 1.8 mm | 10.9 mm | 7 | 5 |
| 7 A | 2.9 mm | 17.3 mm | 9 | 7 |
| 8 A | 3.5 mm | 20.8 mm | 10 | 8 |

- **Paths of 5 A and up run on outer layers.** Inner layers may share the load but can't be the only path, unless the solve shows less than 20 °C.
- **Necks of 5 mm or less** between wide copper are judged by conduction, `ΔT = ρJ²L²/8k`, limit 5 °C.
- **Via arrays** get at least 1.5 times the count above, because current doesn't split evenly. The worst via is checked in the solve.

## Layout rules

- Power runs on pours and via arrays. No track under 0.3 mm may be the only link in a power path.
- Pours, via arrays and net classes are declared in `nogn.loon` (`EcadPourRect`, `EcadVia`, `EcadClass`, `EcadInClass`), not drawn on the board file.
- No two pours of different nets overlap at the same priority. This is a separate check: KiCad DRC doesn't cover it.
- Each buck's switch node, input capacitors and inductor sit together: switch-node copper 5 mm or shorter.

## Before any new route is installed

1. KiCad 10.0.9 DRC, `--refill-zones`, scratch copy, read by type: 0 `shorting_items`, 0 `tracks_crossing`, 0 unconnected, and every `clearance` error explained. vcad DRC and `fab-prep` don't count.
2. Every path above solved with torc's power solver on KiCad-filled copper, with and without tracks under 0.3 mm. Both must meet the target.
3. No equal-priority overlap between pours of different nets.

## Keeping charging off full load (proposal)

Cutting the enable of `U18` is not enough: `Q19`'s body diode would still pass current into the charge path.

- **Hardware:** a load switch in the `V12` leg ahead of `U18`, off by default. The TPS22810 already used for camera power is a candidate; its 2 A rating against a 2 A load needs checking.
- **Firmware:** turns it on only when measured input current leaves room for 24 W.
- **Backstop:** a comparator on the eFuse's current output (`EF_IMON`, a test point today) forces it off without software.

## Open

- **Undervoltage:** waiting for hart's sag voltage and duration. For scale, holding 60 W from 34 V down to 14 V takes about 125 µF per millisecond **[C]**. A 10 ms sag would need about 1,250 µF, so capacitors alone suit only short sags. The eFuse has no reverse-blocking FET, so stored charge would also flow back to the bus.
- **Module contacts:** `+5V_MOD` puts about 0.8 A through each of ten SO-DIMM contacts at 8 A. The socket's rating is not checked.
- **`GND` returns:** baseline not solved.

## Sources

- ADLINK AX210 card: <https://www.mouser.com/datasheet/3/966/1/20230511_EWK_M2_AX210_Series.pdf>
- TechNexion AR0234 GMSL2 camera: <https://www.technexion.com/wp-content/uploads/2025/10/product-brief_uvls-gm2-ar0234.pdf>
- TPS2663 eFuse: TI SLVSE94G
