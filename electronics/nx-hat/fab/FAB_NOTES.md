# NX hat: CircuitHub fab notes (DRAFT, board not finished)

No upload, quote or order without Cam's explicit go.

## Stackup: 8 layers, 1.6 mm, 1 oz all layers, ENIG (Cam's pick, 2026-12-17)

| # | layer | use |
|---|---|---|
| 1 | F.Cu | parts, signals, outer pours (switch nodes, CHG_IN/CHG_BAT) |
| 2 | In1.Cu | GND plane (reference for F and In2) |
| 3 | In2.Cu | signals (HS pairs reference In1) |
| 4 | In3.Cu | split power plane A (input side): VSYS_OR, VWIDE, HAT_VBAT, V12, VBUS_PD, CHG_VIN, +3V3_M2 |
| 5 | In4.Cu | split power plane B (rails): +5V_MOD, BAT_P, +5V, DOCK_VBUS |
| 6 | In5.Cu | signals (was In3 on the 6-layer board; references In6) |
| 7 | In6.Cu | GND plane (reference for In5 and B) |
| 8 | B.Cu | parts, signals, outer pours |

Per-net currents and why each net is on a plane: `../CURRENT.md`.

**What CircuitHub publishes (read 2026-12-17, docs.circuithub.com/board/stackups, /board,
/board/via-in-pad, /getting-started/designing-for-circuithub, circuithub.com/capabilities/pcb-stackups):**
- Automatic quoting covers 1–10 layers with standard stackups (USA-only build); 8 layers is inside that.
- The 6- and 8-layer standard builds are **not** spelled out on the public pages (only the 1/2/4-layer Grid
  Proto builds are). Their dielectric table: core Dk 4.2; prepreg 7628 4.4, 3313 4.1, 1080 3.9, 2116 4.2;
  FR-4 TG130–135 by default. Choose their standard 8-layer 1.6 mm 1 oz stackup in the board tab
  (Quilter lists it as `CircuitHub_8-Layer_1.6mm`). Picking a custom stackup sends it to manual quote,
  so don't unless impedance demands it.
- Trace/space ≥ 0.10 mm at 1 oz (USA). This board uses 0.10 mm clearance and 0.10 mm signal tracks, which is
  at the limit. Finished drill ≥ 0.15 mm; the board's vias are 0.45 / 0.2 mm.
- Via-in-pad: standard option, resin-filled and plated flat (VIPPO). Cam approved via-in-pad for this board.
  Tick it on the board view. Power pads use it to reach In3/In4.
- No blind or buried vias.
- Impedance: USB 90 Ω differential, HDMI/DP 100 Ω differential. Ask for impedance control on In2/In5/outer pairs
  once the stackup's dielectric numbers are known (manual review).

## Cost delta, 6 → 8 layers: UNKNOWN until Cam runs the auto-quote

CircuitHub publishes no per-layer price or lead time ("depends on layer count, stackup, materials").
The Grid Proto 75 % discount stops at 4 layers, so the 6-layer board never had it and neither does the 8-layer one.
To get the real figure, Cam uploads the same board twice in the auto-quoter, as 6- and 8-layer
standard builds, and compares bare-board prices at the order quantity. Industry rule of thumb, **not**
a CircuitHub figure: going 6 → 8 layers costs about 20–40 % more on the bare board, plus about a day of lead time.
Assembly cost doesn't change. The decision is already made (Cam); this is for budgeting only.
