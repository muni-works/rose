> **2026-12-22:** everything below was measured on the old 85 x 56 mm board. The 85 x 72 mm placement in `nerv.loon` has only some of these areas, and they must be redrawn for the new positions of `J1`, `J20` and the 5 V supply before routing.

# nerv: power-copper targets

Written before any copper moved (2026-12-22). A board that misses a target here is not orderable, even if DRC passes.

**Status: targets and a placement sketch. The board file is unchanged.** The inner-plane rule was revised the same day, still before any layout change: see "Temperature rise", item 3.

## Why the A2/A3 copper failed

- **Pours:** `fill_zones.rs`, in a throwaway router folder (`/tmp/nerv_card_route`), drew each high-current pour as a box around that net's pads plus 1.2 mm, all at priority 1. The nets interleave, so the boxes overlap: 29 pairs at equal priority on `F.Cu`. `VIN_F` fills 83-93 mm² of an 857 mm² outline, in 5 pieces.
- **Tracks:** the routers in that folder and in `/tmp/nerv_handroute` then joined the pieces with 0.11 mm tracks.
- **Not from Loon or vcad:** `nerv.loon` only declares the `GND`, `VBUS48` and `+3V3` planes.
- **Placement:** `Q1` sits between `Q2` and `Q3`, and `F1` faces away from `J1`, so wide pours could not have fitted anyway.

## Proposed placement (sketch, signals not routed)

![A3 today and the proposed layout, F.Cu](place/power_sketch.png)

- 22 parts move: `Q1`-`Q4`, `RS1`, `F1`, `FB1`, `C1`, `D1`, `D3`, `Q11`, `Q13`-`Q15`, `Q21`, `Q23`-`Q25`, `RS11`, `Q31`, `Q32`, `Y4`, `FB3`. None of the fixed parts move.
- Each net has its own pour in current order. No pours of different nets overlap, except inside the `GND`/`+3V3`/`VBUS48` planes, which have lower priority.
- `VIN_F` solves at 0.15 mΩ here and 0.32 mΩ in torc's solver, down from 300 mΩ or more.
- Not done yet: `P2_SRC` (1.05-1.07 mΩ) and `P4_OUT` (0.94-1.20 mΩ) are at or over the 1.0 mΩ limit, `Q2` takes about 59 % of the current against a 60 % limit, and `J15`'s `GND` pads need vias.
- 167 of 217 signal nets have to be re-routed. Whether they all fit is **not known yet**, and their vias will cut into these pours.

## Load cases

| Case | Current | Duration | Source |
|---|---|---|---|
| Pack input | 30 A | continuous | `VALUES.md`, XT90 rating |
| Pack input peak | 50 A | 0.5 s | `VALUES.md`, hot-swap trip |
| Port 1-5 | 10 A | continuous | `VALUES.md` |
| Port peak | 20 A | 0.2 s | `VALUES.md` |
| Port hard trip | 30 A | under 1 ms | `VALUES.md` |
| Inrush | about 1 A | 50 ms | `VALUES.md`; no copper concern, it is a FET SOA question |

All five ports at full load would be 45-50 A. The input limits the board to 30 A, so shared copper is sized for 30 A.

## Targets

Copper only, pad to pad, at 20 °C. Shunts, FETs, the fuse and connector contacts are separate. Copper is about 24 % higher at 80 °C.

| Path | Current | Max R | Drop | Loss |
|---|---|---|---|---|
| `VIN_RAW` J1 → F1 | 30 A | 0.4 mΩ | 12 mV | 0.36 W |
| `VIN_F` F1 → Q1 | 30 A | 0.4 mΩ | 12 mV | 0.36 W |
| `VIN` Q1 → RS1 | 30 A | 0.4 mΩ | 12 mV | 0.36 W |
| `VIN_S` RS1 → Q2 and Q3 together | 30 A | 0.5 mΩ | 15 mV | 0.45 W |
| `VBUS48` Q2/Q3 → each RS11-RS15 | 10 A | 2.0 mΩ | 20 mV | 0.20 W |
| `Pn_SH`, `Pn_SRC`, `Pn_OUT`, each | 10 A | 1.0 mΩ | 10 mV | 0.10 W |
| `GND` each port → J1 | 10 A | 1.5 mΩ | 15 mV | 0.15 W |
| `GND` all ports → J1 | 30 A | 1.0 mΩ | 30 mV | 0.90 W |

- **Q2/Q3 sharing:** neither FET carries more than 60 % of the current, with both FETs at 1.5 mΩ.
- **Total copper loss at 30 A in, three ports at 10 A:** under 4 W.
- These limits are engineering choices, set so copper loss stays small beside the FETs, shunt and fuse. They don't come from a standard.

## Temperature rise: 20 °C or less

1. **Outer runs longer than 5 mm:** IPC-2221, `I = k · ΔT^0.44 · A^0.725` (A in mil²), k = 0.048. That is 4.7 mm of 1 oz for 10 A and 21.5 mm for 30 A.
2. **Necks of 5 mm or less between wide copper or pads:** conduction to both ends dominates, `ΔT = ρJ²L²/8k`. Limit 5 °C. For scale, 30 A through a 5.6 mm wide, 2 mm long neck rises about 0.5 °C.
3. **Inner 0.5 oz planes (`GND`, `VBUS48`):** IPC-2221 inner (k = 0.024) asks for 24.6 mm at 10 A and **111.8 mm at 30 A, wider than the board**. No layout meets that rule at this copper weight. The planes are judged instead on solved loss plus a heat-spreading estimate (10 W/m²K from each face).

   | Net, best case (solid plane, 30 A, worst three ports) | Loss | Rise from that loss | Worst single port |
   |---|---|---|---|
   | `VBUS48`, In3 0.5 oz | 0.62 W | 8 °C | 1.3 mΩ |
   | `GND`, In1 0.5 oz alone | 0.84 W | 11 °C | 1.4 mΩ |

   So the resistance targets are reachable at 0.5 oz, with little to spare. The estimate covers copper loss only, in open air. FET, shunt and fuse heat, and the enclosure, come on top and are not modelled.
4. **Vias:** IPC-2221 with the inner k, on the plated barrel (20 µm).

   | Drill | Current each | Needed for 10 A | Needed for 30 A |
   |---|---|---|---|
   | 0.20 mm | 0.77 A | 13 | 39 |
   | 0.25 mm | 0.91 A | 11 | 33 |
   | 0.30 mm | 1.04 A | 10 | 29 |

   Current doesn't split evenly in an array, so the worst via is checked in the DC solve too.

## Pulses

- **Copper, 50 A for 0.5 s:** no heat loss assumed, `ΔT = ρ(I/A)²t/c`. 17 mm of 1 oz rises 18 °C and 10 mm rises 51 °C. A run narrower than 16 mm must therefore be a short neck, where conduction holds it down (limit 20 °C at 50 A).
- **Copper, 20 A for 0.2 s:** 4 mm of 1 oz rises 20 °C.
- **RS1, 50 A for 0.5 s:** 2.5 W and 1.25 J in a 1 W part. The April 2022 WSK2512 datasheet lists a short-time overload test of 5 × rated power for 5 s. The December 2023 revision drops that figure and points to Vishay's calculator. Likely fine, **not confirmed**: run the calculator or bench it.
- **Hot-swap FET SOA:** set by `Q2`/`Q3` and the `dv/dt` start, not by copper. Not re-checked here.

## Layout rules

- Power runs on pours and via arrays. No signal-width track may be the only link in a power path.
- Thermal spokes on power pads count as part of the path. Use solid connections where the spokes miss the target.
- Fixed: `J1`, `J5`, `J7`, `J11`-`J15`, `H1`-`H4`, the board outline and the copper weight.

## How it is checked

DC solve on KiCad-filled copper, including vias, spokes and the `GND` return. Assumes 1 oz outer at 0.50 mΩ/sq, 0.5 oz inner at 1.13 mΩ/sq and 20 µm plating. This solver reads low on thin tracks and torc's (`torc_a27_power.rs`) reads high, so each path must pass in both. They bracket the old `VIN_F` at about 325-350 mΩ. Each path is also solved with tracks under 0.3 mm removed; if that opens it, it fails.

## Known limits outside the copper

- **`J15` neck connector:** JST GH is rated 1.0 A per contact (AWG 26). Two 48 V contacts give 2 A. `VALUES.md` asks 5 A continuous and 10 A peak on the neck, and `SPEC.md` says 2.5 A. Copper can't fix this.
- **`F1`:** `VALUES.md` asks for slow-blow, but the BOM part `0456040.DR` is listed as very fast. One of them is wrong.
