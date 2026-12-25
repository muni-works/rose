# nogn status

**Do not build:** everything in `board/` is out of date and has a serious layout fault. See [board/DO_NOT_BUILD.md](board/DO_NOT_BUILD.md).

8-layer Jetson Orin NX head carrier board (`85 x 56 mm`, `electronics/nogn/`). Forked from `nx-hat` on 2026-12-17 (`nogn.loon`); legacy Python scripts and intermediate routing snapshots have been removed in favor of the pure `vcad` / Loon / Rust stack (`PORT_PLAN.md`).

## Current state

- **Schematic & libraries (`nogn.loon`, `nogn.kicad_sch`, `lib/nxhat.pretty/`)**:
  - Added datasheet-verified `LAN7801` exposed-pad footprint (`Microchip_QFN-64-1EP_9x9mm_P0.5mm_EP6.1x6.1mm`) and updated `TPS26631` eFuse divider/limit values (`R807`, `R808`).
  - Split `M2_M_Key_2230` and `M2_E_Key_2230` courtyards around the connectors (`COURTYARD_CLEANUP.md`).
  - Swapped `Q800` (`BSS138` -> Nexperia `NX3008NBK`, 1.8 V gate margin) and `D808` (`SMAJ58A` -> `SMAJ51A`, clamps below `TPS26631` 75 V 10 ms abs max while clearing 55 V `torc` regen).
- **Layout (`board/nogn_routed.kicad_pcb`)**:
  - Standard 8-layer `JLC08161H-3313` stackup matching `nerv` (`F.Cu`, `In1.Cu` GND, `In2.Cu`, `In3.Cu`, `In4.Cu` GND, `In5.Cu`, `In6.Cu`, `B.Cu`; 1.6 mm FR-4, 0.035 mm outer / 0.0152 mm inner copper, Black soldermask, White silkscreen, ENIG), 339 footprints, 1,805 pads, 4,868 trace segments, 996 vias.
  - Refreshed `J31`, `J701`, and `U850` footprints on board and resolved 6 `U850` copper hits.
  - Converted 100% of vias to standard through-hole (`F.Cu–B.Cu`, `0.45/0.20 mm` min; 399 blind vias -> 0, total vias 1,116 -> 996, 258 via-in-pad eligible for JLCPCB free POFV on standard 6–20L FR-4).
  - All 268 nets of that time are routed. The earlier "0 hard DRC errors" came from `vcad` and is withdrawn, see Verification.
  - Moved `C55` out of `J810` keepout (`(38.87, 2.70)` rot 270° / KiCad 90°), jogged `PCIE_RX0_P`, routed `+3V3_M2` around keepout, and stitched `C55.2` with a through-hole GND via.
  - Stripped stale pre-routing `In1.Cu`/`In4.Cu` `filled_polygon` caches so KiCad refills cleanly on `B` and `vcad fab-prep` pours fresh copper planes.
- **Verification**:
  - **Fails.** KiCad 10.0.9 DRC, zones refilled, scratch copy, 2026-12-22: 3 `shorting_items` (`GND` vias on `U1` pad 187, `U851` pin 19 and `J31`'s mounting pad), 57 `clearance`, 4 `hole_clearance`, 4 `solder_mask_bridge`, 2 `courtyards_overlap`, 0 `tracks_crossing`, 0 unconnected. **This run didn't have the board's net classes, so it doesn't count.** With them: at least 499 `clearance`, KiCad stops listing there.
  - The earlier `vcad fab-prep` result (0 route-attributable violations) is withdrawn as DRC evidence. Its package is do-not-order.

## Open calls before fab release

- Final KiCad visual inspection pass before committing generated fab outputs.
- 2026-12-22: all `NX3008NBK` are now `FDV301N`. Before that: `Q30` and `Q790` were `NX3008NBK` too (same footprint). `BSS138` is not specified at a 1.8 V gate, so the fan could ignore speed control and pack data could drop out. Nexperia's own sheet (5 November 2022) confirms the 1.8 V gate rating: 2.0 Ω typical, 2.8 Ω maximum at 10 mA, 25 °C.
