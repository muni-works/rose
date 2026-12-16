# nerv decisions for v0.3 (Cam, 2026-12-16)

| gate | decision |
|---|---|
| S1 regen | **both**: firmware regen-power cap (per-joint τ·ω, with a hardware backstop) **and** a bigger brake (~2.2 Ω). Re-rate Q2, D4 and the J3 connector (≈26 A at 57 V) |
| S4/S2/S7 hot-swap | **LM5069-class** real current/power limit, gate dV/dt capacitor, and a TVS whose clamp stays inside the controller's rating |
| S6/S8 USB | **isolated USB** (ISOUSB211-class plus an isolated 5 V supply); VBUS sensed on the isolated side |
| S3 / DFM | **4-layer re-route**. The 48 V path goes on continuous pours. Plan for 2 oz outer copper and ≥0.6 mm 48 V spacing, and reroute the In2/In4 signals off the planes |
| pro bus A | **CAN-FD data rate** for 4× RS04 at 1 kHz. Open: RobStride firmware must actually run FD on RS04. DESIGN.md says "most RS models list CAN-FD", and the motors default to CAN 2.0 at 1 Mbit/s. Verify on the bench before relying on it, and keep the bus X (MCP251863) fallback routed |
| S5 e-stop | not answered. Default: **two-channel in hardware** (ESTOP2 into the cut path) when a button is fitted. The shorting-plug software mode stays as locked |

## mini / pro / max: one PCB, three populations

This follows the line pattern and the locked rule "one nerv for every arm size". Size the copper,
the hot-swap and the brake footprint for **max**. Lower tiers are DNP and value options on the same
board.

| | nerv mini | nerv pro | nerv max |
|---|---|---|---|
| serves | lymb mini / small RS02-RS00 arms | lymb, lymb pro (twin RS04 J2) | rose limbs, duets/cells, max envelope |
| brake resistor (off-board) | 4.7 Ω / 100 W | 2.2 Ω / 200 W | 2.2 Ω / 500 W, or 2 in parallel |
| hot-swap limit (R_sense value) | ~20 A | ~45 A | ~45 A + higher power-limit |
| firmware regen cap | low | per pro envelope | per max envelope |
| CAN | A + B | A (FD) + B + uplink | + bus X (MCP251863) |
| Ethernet (LAN8742 + RJ45) | DNP | fit | fit |
| isolated USB | fit (all tiers: it is the safety fix) | fit | fit |
| IMU / load cell / brushed driver | DNP | IMU | all |
| e-stop | button or shorting plug | button | button (2-ch hardware) |

Cost follows: mini drops Ethernet, IMU, ADC, MCP251863 and the DRV8871, worth ≈$20+ of the
≈$55–68 priced BOM. Re-price per tier once v0.3 has an MPN on every line.

Not started: the v0.3 schematic and route. This file records intent only.
