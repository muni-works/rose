# nerv v0.3 status (design study)

**NOT ready for fab.** Schematic is ERC-clean; the board is a placement study with no converged route.

## Done
- `nerv.loon`: full v0.3 circuit from review/decisions.md (TPS48111 breaker + pre-charge, two-channel e-stop AND with RC hold, TPS3430 watchdog, tracking + 60 V ceiling brake with BRK_FORCE, ISOUSB211 isolated USB, DNP TPS26750 PD sink, TPS16630 servo eFuse, DF40 hat header, LAN8742A to GH + hat). v0.2 files untouched.
- `lib/gen_lib.py`: new symbols/footprints (TPS48111, ISOUSB211, TPS26750, TPD4S480, TPS16630, DGX0019A, DP0028A). `build.sh` regenerates everything.
- netcheck: 1008 pins, 206 loon nets -> 252 KiCad nets, no merges, no single-pin named nets, 308 refs unique.
- **ERC (no exclusions): 0 errors, 8 warnings**: 6x TPS26750 config GPIOs tied to GND (datasheet strap), U16 SDx to GND, U18 pin 29 no_connect_connected (same as v0.2).
- Placement: `place/place.py` (greedy, both sides, THT/drilled parts block both). Written into nerv.loon at 110x46.
- Placed-board DRC (no exclusions, `place/drc_placed.rpt`): 0 copper/courtyard errors; 43 silk-only (22 silk_overlap, 20 silk_over_copper, 1 silk_edge), 499 unconnected (unrouted).
- Ratsnest: `place/ratsnest_110x46.png` (3753 mm air-wire, 203 nets).

## Fit answer (110 x 46, 4 layers)
- Courtyard census: 4847 mm² fitted + 643 DNP vs 5060 mm² per side. **Does not fit one side**; fits only with both sides populated (291/291 placed, 73% top / 63% back courtyard fill).
- Router (vcad a5205cb, greedy `--fast`): 110x46 2 planes 57%; 3 signal layers (In1 GND only) 73%; 120x46 74%; 130x46 73%; 150x46 76%. Router reports 8-9 provably infeasible connections at current rules near the MCU/USB/servo cluster. **No width up to 150 mm converges** with this auto-placement, so length isn't the binding constraint; the MCU-side density is. A hand placement is the next step, not a bigger board.
- Full-effort route at 110x46: see bottom of this file.
- If the board must stay 110x46 with one-sided assembly, move to the hat (largest first): PD block (U21/U22/U23/Q6/J18, ~640 mm²), Ethernet PHY + crystal (~180 mm²), servo eFuse + level shifter + J19 (~150 mm²), SN6505 bus-powered USB option. IMU can stay.
- **Hat standoffs**: the nx-hat {0,92}x{0,58} M2.5 pattern cannot sit on a 46 mm board. Needs an adapter or a different pattern.
- hc_strip: `place/hc_strip.py` adapted (VIN_IN/VIN/VIN_S/VBUS/BRK_R/PC_S + GND, <0.70 mm). Not run: no routed board.

## Dropped from v0.2 (proposal, see OPEN.md)
DRV8871, ADS1220 load cell, J11 aux 12 V and the 12 V rail, J17 VAUX48, J9 2+2 XT30 (CAN B now GH), RJ45 + magnetics, AP2112.

## Open items by review item
| Item | State in v0.3 |
|---|---|
| S1 regen/brake | Circuit in (tracking ~110% + 60.3 V ceiling + BRK_FORCE). Hold-cap droop/injection unproven (bench). D4/Q2/J3 lands unverified (OPEN.md). |
| S2/S4/S7 hot-swap | TPS48111 breaker with values computed (45 A warn, 80 A SCP, 1 ms). DGX land drawn from the datasheet, unverified. TVS clamp vs rating open. |
| S3 / DFM | Not routed. 2 oz outer copper is intended but not set in the stackup (vcad writes 1 oz). hc_strip ready, not run. |
| S5 e-stop | Two-channel AND in hardware. FET-short detection is firmware-only. |
| S6/S8 USB | ISOUSB211, V1OK as VBUS sense. SN6505 option has a >5.5 V risk on +5V (OPEN.md). |
| S9 power budget | AP2112 and 12 V rail gone; LM5164 -> TLV62569. No per-rail table yet. |
| S10 BOM/footprints | OPEN.md lists every unverified land/MPN (U1, U27, U22, U21, U29, Q4/Q6, U24, U8, T1, J18, J20, ESD/TVS, F1, C84, L1). |
| S11 reproducible build | build.sh + route.sh pinned to vcad a5205cb; router still non-deterministic run to run, no output hashes. |
| S12 servo/no HV | TPS16630 OVP ~12.8 V on the servo supply; hat VBAT is VIN pre-switch (by design). |

## Notes
- vcad tree untouched except `Cargo.lock` (2-line diff that was already present before my rebuild). torc examples were read, not modified.
- `place/nerv_{120,130,150}.loon` and `place/fast_*.kicad_pcb` are sweep artefacts.

## Full-effort route at 110x46
- vcad full effort, 3 signal layers: **80.7% routed** (481.8 s, 1792 traces, 761 vias), 95 nets unrouted. Does not converge, so per the task this stops at placement + ratsnest. No full DRC or hc_strip on a partial route. Output is not committed (gitignored, reproduce with place/route.sh).
