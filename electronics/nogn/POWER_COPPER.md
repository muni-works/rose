# nogn: power-copper targets

**`U800` in this file is the old 48 V eFuse.** Since 2026-12-22 the netlist has `U32` (LM5069-1) and `Q44` in its place, see `MODULE_FIT.md`.

Written before any copper moved (2026-12-22), after nerv's `POWER_COPPER.md` ([PR #50](https://github.com/muni-works/rose/pull/50)). A board that misses a target here is not orderable, even if DRC passes.

**Status: targets, plus a placement and copper sketch for the main power rails. The board file is unchanged.** `nogn.loon` now holds the sketch, so it no longer matches `board/nogn_routed.kicad_pcb` until the re-route.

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

At 8 A, `M5_SW` alone would lose 0.8 V and 6.4 W. `GND` returns were not solved on this board: that job hit its time limit.

**Placement causes much of this.** `U5` (module 5 V buck) sits about 22 mm from its inductor `L2`, and `L2`'s output capacitors `C35`-`C37` are another 25-40 mm away. `U6`/`L3` are about 21 mm apart. The 12 V buck was worse than I first reported: `L1` sat about 17 mm from its FETs, and the input capacitors about 28 mm from `Q1`. Wider copper alone won't fix that; the parts have to move.

## Loads

Itemised worst-case and realistic loads, power against pack voltage, connector options and undervoltage are in [HEAD_POWER.md](HEAD_POWER.md). In short: 71 W worst case at the 48 V input, 59 W realistic with the module at 40 W, and 96 W with charging added.

Charging can't run alongside the worst case. That needs 90 W from the 12 V buck, which is designed for 60 W.

## Targets

Copper only, pad to pad, 20 °C. FETs, inductors, the fuse and connector contacts are separate. Copper is about 24 % higher at 80 °C.

| Path | Current | Max R | Drop | Loss |
|---|---|---|---|---|
| `CHUK_48V` J800 → U800 | 3 A | 20 mΩ | 60 mV | 180 mW |
| `VWIDE` U800 → Q1 | 3 A | 20 mΩ | 60 mV | 180 mW |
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
| `GND` buck Q2 → J800 | 3 A | 5 mΩ | 15 mV | 45 mW |

The 48 V copper is laid out for 3 A continuous. The eFuse stays at 1.5 A for now.

7 A on `V12` is the buck's current limit, not a normal load. `VSYS_OR` and `VBAT` are sized for a 9 V head pack, where currents are highest. The limits are engineering choices, not from a standard.

## Placement sketch 3: main power rails (for review)

Declared in `nogn.loon`. Signals are not routed. Drawings: [front](place/power_sketch_F.svg), [back](place/power_sketch_B.svg), [In3](place/power_sketch_In3.svg), [In5](place/power_sketch_In5.svg), [In6](place/power_sketch_In6.svg).

| Path | Committed board | Sketch | Target |
|---|---|---|---|
| `CHUK_48V` J800 → U800 | 303 mΩ | 10.6 mΩ, one contact | 20 mΩ |
| `VWIDE` U800 → Q1 | 117 mΩ | 5.2 mΩ | 20 mΩ |
| `WB_SW` Q1 → L1 | 253 mΩ | 0.61 mΩ | 2 mΩ |
| `V12` L1 → Q3 | 7.6 mΩ | 0.61 mΩ | 3 mΩ |
| `V12` L1 → Q19 | 6.9 mΩ | 0.30 mΩ | 10 mΩ |
| `VSYS_OR` Q3 → U5 | 405 mΩ | 1.1 mΩ | 5 mΩ |
| `VSYS_OR` Q15 → U5 | 171 mΩ | 3.3 mΩ | 5 mΩ |
| `VSYS_OR` Q3 → U6 | 211 mΩ | 3.0 mΩ | 8 mΩ |
| `VSYS_OR` Q15 → U6 | not solved | 1.5 mΩ | 8 mΩ |
| `VSYS_OR` Q3 → U7 | not solved | 4.5 mΩ | 8 mΩ |
| `VSYS_OR` Q15 → U7 | not solved | 4.9 mΩ | 8 mΩ |
| `M5_SW` U5 → L2 | 100 mΩ | 0.38 mΩ | 1.5 mΩ |
| `+5V_MOD` L2 → module | 22 mΩ | 0.59 mΩ | 2 mΩ |
| `P5_SW` U6 → L3 | not solved | 0.56 mΩ | 3 mΩ |
| `M2_SW` U7 → L4 | not solved | 1.4 mΩ | 3 mΩ |
| `+3V3_M2` L4 → J31 | 68 mΩ | 1.4 mΩ | 8 mΩ |
| `+3V3_M2` L4 → J701 | not solved | 2.6 mΩ | 8 mΩ |
| `CHG_VIN` Q19 → F1 | 70 mΩ | 18.9 mΩ | 20 mΩ |
| `PACK_CHG` F1 → J12 | not solved | 3.2 mΩ | 20 mΩ |
| `VBAT` J12 → Q15 | not solved | 0.17 mΩ | 3 mΩ |
| `+5V` L3 → U21, U22 (amplifiers) | not solved | 4.2, 3.6 mΩ | 15 mΩ |
| `+5V` L3 → U8, U20 | not solved | 8.9, 6.2 mΩ | 15 mΩ |
| `+5V` L3 → J30 (fan) | not solved | 5.9 mΩ | 30 mΩ |
| `GND` Q2 → J800 | not solved | 0.61 mΩ | 5 mΩ |
| `GND` U5 → J12 | not solved | 0.58 mΩ | 2 mΩ |
| `GND` module → U5 | not solved | 0.66 mΩ | 1 mΩ |

Solved **[C]** at 20 °C on a 0.1 mm grid. The new `J800` changed the paths near it, which were re-solved; the ground paths and those farther away were solved just before it. The sketch has no tracks, so thin tracks carry nothing. These are best cases: signal routing will cut into the pours.

- **12 V buck:** `Q1` and `Q2` now sit under `L1`, and three of the five input capacitors are beside them. All six output capacitors are back around `L1`, including `C21` and `C23`. The control parts sit behind `U3`.
- **Other stages:** `Q3` sits between `L1` and `U5`, `L3` sits over `U6`, and `L5` sits beside `U8` (they were about 45 mm apart). `C53` and `C55` are closer to `U7` and `L4`.
- **112 parts have moved, and 8 are new,** compared with the committed board.
- **KiCad 10.0.9, zones refilled:** 0 `shorting_items`, 0 `tracks_crossing`, 0 `clearance`. Two `courtyards_overlap` remain (module socket over `H1` and `H2`), as on today's board. **Assembly note: use 5.5 mm screw heads and no washers at `H1` and `H2`.** That clears the socket body by about 0.45 mm, from the footprint. Check with a real socket before ordering, and put the note on the fab drawing. 499 unconnected, as expected with nothing routed.
- **Equal-priority overlap between pours of different nets:** none. Every new pour has its own priority.

**Weak points**

- **`VBUS_C` and `VBUS_PD` have no copper yet, and need a placement change first.** `U12` is about 23 mm from its USB-C connector, and its supply and bulk capacitors (`C72`-`C76`, `C98`, `C791`) are up to 20 mm from it. Moving that group next to `J11` is the next job.
- **`CHG_VIN` is just inside its target,** with nothing left for routing. It gets re-planned with that move.
- **`U7`'s small parts** (`C50`-`C52`, `R42`-`R46`) are still 6 to 11 mm away. The boot capacitor `C52` should move closer.
- **The `GND` pour covers both outer layers,** including the antenna, camera, USB and T1 areas. Those need their own review before routing.
- **`VSYS_OR` now fills much of the left side of In3 and In6,** and In5 carries power there too. In6 is a signal layer, so signals have less room. Whether they still route is not known.
- **The hot FETs sit under the M.2 card.** Clearance and heat there are not checked.
- **Not sketched:** `VBUS_C`, `VBUS_PD` and the charging switch.

### Copper temperature rise

Hottest point of the copper above its end pads **[C]**. This is an upper bound: it assumes no heat leaves through the board, so real figures are lower. It uses `ΔT = V²/(8kρ)`, with the solved resistance raised 24 % for 80 °C.

| Path | Current | Rise, at most |
|---|---|---|
| `CHUK_48V`, one contact | 3 A | 23 °C |
| `VWIDE` | 3 A | 6 °C |
| `V12` L1 → Q3 | 7 A | under 1 °C |
| `VSYS_OR` Q15 → U5 | 5 A | 6 °C |
| `VSYS_OR` Q15 → U7 | 2 A | 2 °C |
| `+5V_MOD` | 8 A | under 1 °C |
| `WB_SW` | 7 A | under 1 °C |
| `+3V3_M2` L4 → J701 | 3.5 A | 2 °C |
| `+5V` L3 → U8 | 2 A | 7 °C |
| `VBAT` | 7.5 A | under 1 °C |
| `PACK_CHG` | 2 A | under 1 °C |
| `CHG_VIN` | 2 A | 33 °C |

The bound is over the 20 °C limit for `CHG_VIN`, and for `CHUK_48V` with one of its two contacts open. Both need a finer check. **This does not cover how hot the pads get** from the FETs, inductors and converters, which needs a thermal model or a bench test.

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

## Keeping charging off full load (eFuse in the netlist, backstop not yet)

Cutting the enable of `U18` is not enough: `Q19`'s body diode would still pass current into the charge path.

- **Hardware (`U19`, in the netlist, not placed):** one TPS25947 eFuse in the `CHG_VIN` → `PACK_CHG` line, off by default. See [HEAD_POWER.md](HEAD_POWER.md).
- **Firmware:** turns it on only when measured input current leaves room for 26 W.
- **Backstop:** a comparator on the eFuse's current output (`EF_IMON`, a test point today) forces it off without software. Proposed trip about 1.25 A at 48 V, which is 45 W at 36 V and 63 W at 50.4 V. It needs hysteresis wider than the 0.6 A step charging makes, or it will cycle on and off.
- **If both fail:** the 12 V buck reaches its current limit (about 7 A, 84 W) and `V12` drops. The pack's charger (BQ25713) cuts its own input current once its input falls to a set voltage, so it would back off first. hart will set that to 11.0 V for a 12 V source (it acts at about 10.6 to 11.3 V) and about 18 V for 20 V USB-C, before charging starts. This is a firmware requirement, not tested.
- **Without charging,** the 40 W worst case still puts about 66 W on a 60 W design. Today's buck can't carry that with margin. See [BUCK_12V.md](BUCK_12V.md).

## Open

- **Module contacts:** `+5V_MOD` puts about 0.8 A through each of ten SO-DIMM contacts at 8 A. The socket's rating is not checked.
- **Head feed, undervoltage and seating:** see [HEAD_POWER.md](HEAD_POWER.md).

## Sources

Datasheet links are in [HEAD_POWER.md](HEAD_POWER.md). Load sources:

- ADLINK AX210 card: <https://www.mouser.com/datasheet/3/966/1/20230511_EWK_M2_AX210_Series.pdf>
- TechNexion AR0234 GMSL2 camera: <https://www.technexion.com/wp-content/uploads/2025/10/product-brief_uvls-gm2-ar0234.pdf>
- TPS2663 eFuse: TI SLVSE94G
