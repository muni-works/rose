# nerv: power-copper targets

Written before any copper moved (2026-12-22). A board that misses a target here is not orderable, even if DRC passes.

**Status: targets only. No layout change yet.**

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

1. **Runs longer than 5 mm:** IPC-2221, `I = k · ΔT^0.44 · A^0.725` (A in mil²), k = 0.048 outer and 0.024 inner.

   | Current | Outer 1 oz | Inner 0.5 oz alone |
   |---|---|---|
   | 10 A | 4.7 mm | 24.6 mm |
   | 30 A | 21.5 mm | 111.8 mm |

   Inner 0.5 oz layers add little. They get credit only for the current the DC solve puts in them.
2. **Necks of 5 mm or less between wide copper or pads:** at most 3 A per mm of 1 oz width. Conduction to both ends dominates: `ΔT = ρJ²L²/8k`, about 1 °C for 5 mm at that density. That is 10 mm of width for 30 A and 3.3 mm for 10 A.
3. **Vias:** IPC-2221 with the inner k, on the plated barrel (20 µm).

   | Drill | Current each | Needed for 10 A | Needed for 30 A |
   |---|---|---|---|
   | 0.20 mm | 0.77 A | 13 | 39 |
   | 0.25 mm | 0.91 A | 11 | 33 |
   | 0.30 mm | 1.04 A | 10 | 29 |

   Current doesn't split evenly in an array, so the worst via is checked in the DC solve too.

## Pulses

- **Copper, 50 A for 0.5 s:** no heat loss assumed, `ΔT = ρ(I/A)²t/c`. 17 mm of 1 oz rises 18 °C and 10 mm rises 51 °C. A run narrower than 16 mm must therefore be a short neck, where conduction holds it down.
- **Copper, 20 A for 0.2 s:** 4 mm of 1 oz rises 20 °C.
- **RS1, 50 A for 0.5 s:** 2.5 W and 1.25 J in a 1 W part. The April 2022 WSK2512 datasheet lists a short-time overload test of 5 × rated power for 5 s. The December 2023 revision drops that figure and points to Vishay's calculator. Likely fine, **not confirmed**: run the calculator or bench it.
- **Hot-swap FET SOA:** set by `Q2`/`Q3` and the `dv/dt` start, not by copper. Not re-checked here.

## Layout rules

- Power runs on pours and via arrays. No signal-width track may be the only link in a power path.
- Thermal spokes on power pads count as part of the path. Use solid connections where the spokes miss the target.
- Fixed: `J1`, `J5`, `J7`, `J11`-`J15`, `H1`-`H4`, the board outline and the copper weight.

## How it is checked

DC solve on KiCad-filled copper, including vias, spokes and the `GND` return. Assumes 1 oz outer at 0.50 mΩ/sq, 0.5 oz inner at 1.13 mΩ/sq and 20 µm plating. The solver reads low on thin tracks, so each path is run at 0.05 and 0.025 mm grids and passes only if both meet the target.

## Known limits outside the copper

- **`J15` neck connector:** JST GH is rated 1.0 A per contact (AWG 26). Two 48 V contacts give 2 A. `VALUES.md` asks 5 A continuous and 10 A peak on the neck, and `SPEC.md` says 2.5 A. Copper can't fix this.
- **`F1`:** `VALUES.md` asks for slow-blow, but the BOM part `0456040.DR` is listed as very fast. One of them is wrong.
