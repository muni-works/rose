# nogn status

> **DO NOT ORDER nogn, any variant (head, nerv or mini). On fab hold since 2026-12-22.**
> The power nets are joined almost entirely by 0.1 mm tracks, with no pours. The 48 V input (`J800` to `U800`) is a single chain of 0.1 mm tracks and 0.2 mm-drill vias; its inner sections suit about 0.17 A (IPC-2221, 20 °C rise, calculated) against a 1.5 A limit. `V12`, `VSYS_OR`, `+5V_MOD` (about 8 A, estimate), `+5V`, `+3V3_M2` and the charger path have the same fault.
> No DRC checks current capacity, so none of them flagged this. All three variants are stuffing options of the same board file. Mini leaves out the 48 V input parts (`J800`, `U800`), so that net is unused there, but its other power nets have the fault.
> The board also has 3 shorts, all from the through-hole conversion in #18: `GND` vias on `U1` pad 187 (module `I2C0_SDA`), `U851` pin 19 and `J31`'s mounting pad. There are clearance errors too: 57 (22 distinct pairs) in a run without the board's net classes, which doesn't count, and at least 499 with them (KiCad stops listing there), including `WB_COMP` 0.007 mm from `WB_CZ` (12 V buck compensation) and `VWIDE` (48 V) 0.032 mm from `PCIE_RX3_P` (module PCIe lane). Source: KiCad 10.0.9 DRC, zones refilled. `vcad` DRC and `fab-prep` miss them, so they are not evidence that this board is clean.
> **Three protection diodes are in backwards.** `D17` (SMBJ15A, pack input), `D808` (SMAJ51A, 48 V input) and `D12` (SMBJ24A, USB-C input) have pad 1, the cathode, on `GND`. Each conducts forward as soon as its supply is connected, so `D17` shorts the pack, `D808` shorts the 48 V input and `D12` shorts USB-C power. Fix: swap the two nets on each part. KiCad's checks can't see it, because `Device:D_TVS` is a two-way symbol.
> **`L5`, the coil of the `+3V3` supply (`U8`, TPS629210), has the wrong value: 0.47 µH.** TI designed the chip for 2.2 µH and lists nothing under 1 µH (SLVSGE0B, 9.2.2.3.2 and Table 9-3). `+3V3` may not regulate properly. Fix: a 2.2 µH coil, with a new footprint. KiCad's checks can't see it, because the value is only text.
> Also open: the 48 V input turns off at about 34 V (calculated), so a deep pack sag can reboot the head.
> Lift this only when the power-copper pass is verified and Cam approves the order.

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
  - Routed all 268/268 nets with 0 unstitched pads, 0 `SameNetBypass`, 0 hits in `J810`/`J811` keepouts, and 0 dangling trace endpoints.
  - Moved `C55` out of `J810` keepout (`(38.87, 2.70)` rot 270° / KiCad 90°), jogged `PCIE_RX0_P`, routed `+3V3_M2` around keepout, and stitched `C55.2` with a through-hole GND via.
  - Stripped stale pre-routing `In1.Cu`/`In4.Cu` `filled_polygon` caches so KiCad refills cleanly on `B` and `vcad fab-prep` pours fresh copper planes.
- **Verification**:
  - **Fails.** KiCad 10.0.9 DRC, zones refilled, scratch copy, 2026-12-22: 3 `shorting_items`, 57 `clearance`, 4 `hole_clearance`, 4 `solder_mask_bridge`, 2 `courtyards_overlap`, 0 `tracks_crossing`, 0 unconnected. **This run didn't have the board's net classes, so it doesn't count.** With them: at least 499 `clearance`. `lib_footprint_issues` is listed at 199, KiCad's reporting cap, so that count is a minimum.
  - The earlier `vcad fab-prep` result (0 route-attributable violations) is withdrawn as DRC evidence.

## Open calls before fab release

- Final KiCad visual inspection pass before committing generated fab outputs.
- Optional BOM consolidation: `Q30` and `Q790` (`BSS138` on 1.8 V gates) can take the same `NX3008NBK` drop-in swap.
