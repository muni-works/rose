# nx-hat status (2026-12-16)

**NOT ready for fab.** Layout does not route to completion (92.3 %); DRC not clean; open items in OPEN.md. Nothing ordered or quoted.

| check | result |
|---|---|
| `./build.sh` (head variant) | ERC **0 errors**, no exclusions (`kicad-cli sch erc --severity-error`); 333 warnings: 319 "library 'vcad' not in config" (vcad-export artifact), 13 bidirectional strap pins tied to rails (TPS25751 unused GPIO to GND per SLVSH93A, USB2514B port-disable straps), 1 footprint not in KiCad libs (J31 M.2) |
| `VARIANT=nerv ./build.sh` | ERC 0 errors |
| netcheck.py | 1248 pins on 272 loon nets, none merged, none missing, no single-pin nets; 178 unwired pins listed in `nc_pins.txt` (reviewed: SO-DIMM unused functions, NC pins, unus| placement | `place/place.py`: 333/333 footprints (both variants' land) on 100 × 79, 6 layers, devkit frame (P3768: SO-DIMM J2 at devkit (44, 16.6), M2.5 at x{0,92} y{0,58} → board (4..96, 4..62), I/O edge y 79). Module shadow X 13–83.5, Y 3.5–50.5 takes ≤ 1.2 mm parts only. Fill (courtyard boxes) 86 % top / 83 % back |
| route | `place/route.sh` (vcad a5205cb, effort 1, 23 min): **92.3 % of connections, 45 nets unrouted** (`place/route_full.log`). Did **not** converge. Spacing 0.25 mm: 88.3 %; 0.5 mm: 92.3 %; 1.0 mm: no better (fast 90.5 %). A full +3V3 plane on In3 made it worse (fast 88.0 vs 91.4 %) |
| DRC | `place/drc_routed.rpt` (`kicad-cli pcb drc --schematic-parity`, no exclusions): 1056 violations, 389 unconnected pads, 234 parity. Not clean. DFM not run (pointless before routing completes) |
e target) |
| DRC | n/a |
| BOM | `bom.csv`: ≈ $71 q1 / ≈ $50 q100 (TI ICs page-priced 2026-12-16; rest est) |

Files: `nx_hat.loon` (source), `lib/` (symbols + SO-DIMM pin table), `build.sh`, `stuff.py`, `netcheck.py`,
`nx_hat.kicad_sch` / `.pdf` (generated), `DESIGN.md`, `OPEN.md`, `VARIANTS.md`, `variants.csv`, `bom.csv`.

## What blocks routing (2026-12-16)
1. **Density.** All parts of both stuffings get land: 333 footprints, ~85 % courtyard fill per side, with the module
   shadow (≈ 70 × 47 mm on top) open only to low parts. The router proves 29 connections infeasible as placed:
   pads walled in on all 6 layers (GND ×9, VSYS_OR, +3V3, HUB_RST/XO, DP1 lanes). Worst clusters: the BQ25713
   power stage (CHG_*, 6 FETs + 2 LM74700 OR), the USB2514B hub crystal, the HDMI corner (DP1/HD_TX into J34),
   the TPS25751 CC/PD_SCL and the 3V3_M2 buck (M2_*).
2. **Power distribution as traces.** vcad synthesized no pours from the `--current` list, so every rail
   (+5V_MOD 8 A, VSYS_OR, V12, VBUS) competes for trace room. Needs hand-drawn `EcadPourRect` regions per power
   island (In2/In3 split by area), not a whole-layer plane (tried, worse).
3. **Greedy placer.** `place.py` packs by courtyard and wirelength; it does not leave escape channels for the
   SO-DIMM's 0.5 mm field or keep each regulator's loop together. A hand floorplan of the power stage (bottom strip
   + back) and the HDMI/USB-C corner is the next step.
4. **Physical options if (1)–(3) are not enough:** drop the variant overlap (separate head / nerv boards, or move
   the nerv-only hat link to the back of the module shadow), or go 8 layers.

Other DRC classes to fix once routed: footprint thermal-via drills 0.2 mm vs board min hole 0.3 mm (set 0.2),
DNP-flag parity (stuff.py sets DNP on the schematic only), M.2 placeholder courtyard vs C37, J10 unused pins 7–8.

## Hand floorplan (2026-12-16, place/place.py anchors)
Cameras on the left edge beside the CSI pins (x 15-23), M.2 on the back under the PCIe pins (x 47-62), charger
stage on the back right column (clear of the CSI fan-out), bucks on the back left, 5 V module buck (U5 + L2)
together on the back under VDD_IN, HDMI / PD / XT30 / wide buck / dock along the I/O edge. The placer now packs
low parts under the module, blocks the far side only at drilled pads, and keeps passives on their IC's side.
Fast route: 90.4-90.7 % (greedy placement was 91.4 %). **Placement no longer moves the number:** every variant
lands at 90-92 %. Cause, per the nerv v0.3 router study (vcad-router-nerv.md, shared notes): the "window PROOF"
repair freezes every other net, so walled-in terminals are never freed by rip-up. That is a vcad router limit,
diagnosed, not fixed. Routing to 100 % needs a router change, another autorouter (Freerouting: needs a JDK and
the jar, not on this machine), or hand routing in KiCad.
