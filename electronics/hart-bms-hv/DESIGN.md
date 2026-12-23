# hart-bms-hv — Unified 12S Smart BMS (`pro` 12S1P & `max` 12S2P)

> **Do not build.** The protection circuit was wrong in several places and has only been corrected in the loon and schematic, not on the board. See [`PROTECTION_REVIEW.md`](PROTECTION_REVIEW.md). `hart_bms_hv.kicad_pcb` still has the old wiring: `U2` (backup overvoltage) with supply, ground, cells and output on the wrong pins, and `U5` with `CAN_TX`/`CAN_RX` swapped.

Status: **draft layout, not fab-ready.** `hart_bms_hv.loon` holds schematic + placement (125 footprints on 110 × 66 mm). `hart_bms_hv.kicad_pcb` is a vcad `route` plus a checked end-snap pass; it still has 7 hole-spacing violations. See [Layout status](#layout-status-draft) for what still blocks fab. No fab package and no firmware variant yet.

Target: one `110 x 66 mm` 4-layer PCB with soldered busbars serving both high-voltage Muni pack tiers, sized as a drop-in replacement for the placeholder Daly K-series pocket in `battery/cad/pack-pro-open.loon` and `battery/cad/pack-max-open.loon`.

## Variant split (`pro` vs `max`)

| Parameter | `pro` (12S1P P50B) | `max` (12S2P P50B) |
|---|---|---|
| Target robots | `frog mini`, `frog pro` | `frog max`, `rose mini`, 2x in `rose full` (ideal-diode ORing) |
| Energy & voltage | 216 Wh, 43.2 V nom / 49.8 V robot-full / 50.4 V max / 36.0 V cutoff | 432 Wh, same 12S voltage stack |
| Why 12S (not 13S) | 50.4 V at most, below torc's 56 V fault; 13S would reach 54.6 V. nerv has no brake today | Same |
| Pack thermal limit, continuous (est) | 7.3 A | 12.2 A |
| BMS trip (`battery/BMS.md` §4) | 28 A for 5 s, 68 A for 0.4 s, 80 A for 0.1 s | 28 A for 5 s, 104 A for 0.4 s, 120 A for 0.1 s |
| Connector (AS150U-F, pack side, Amass sheet) | 70 A; 140 A for 1 min | same |
| Board copper, design target (not built or tested) | 60 A steady, 150 A peak | 100 A steady, 250 A peak |
| Primary fuse (external bolt-down) | Littelfuse BF1 58 V `142.5631.6102` (100 A, M5, 1 kA @ 58 VDC) | Littelfuse BF1 58 V `142.5631.6122` (125 A, M5, 1 kA @ 58 VDC) |
| High-side 100 V FET bank (`IPT015N10N5`, 1.5 mOhm TOLL; `Q5`, `Q6` IAUTN10S7N009, 0.9 mOhm) | **2+2 FIT** (`Q1,Q2` CHG + `Q5,Q6` DSG; `Q3,Q4,Q7,Q8` DNP) | **4+4 FIT** (`Q1..Q4` CHG + `Q5..Q8` DSG) |
| Current shunt (Vishay WSLF2512, 6 W each at 70 °C) | **2x 1.0 mOhm parallel = 0.5 mOhm** (`R2,R3`): 0.9 W each at 60 A, 15 % of rating | Same parts: 2.5 W each at 100 A, 42 % of rating, for up to 1 s |
| External connector | Amass `AS150U` (2+4): `P+`, `P-`, `CAN_H`, `CAN_L`, `S3` First-Break Sense, `S4` CAN GND | Same `AS150U` (2+4) |

## Architecture (zero-compromise safety & robotics integration)
- **Level-1 AFE (`U1`, `BQ7695202PFBR`):** Same silicon & CRC-8 I2C driver (`hart-bms-fw`) as `hart-bms-lv`. Native 12S monitoring (`VC0..VC11` + `VC16` top cell; `VC12..VC15` strapped to `VC11` per TI SLUSE13B Table 16-3 -> `VCell Mode = 0x87FF`), integrated high-side charge pump driving back-to-back 100 V TOLL MOSFETs + dedicated `PDSG` soft-precharge FET (P-channel `Q9` + `R40` 1.5 kOhm 3 W). See `PROTECTION_REVIEW.md`.
- **Level-2 Hardware OVP (`U2`, `BQ7721603PWR`):** Single-IC 3–16S secondary voltage protector (TSSOP-24, 4.30 V OVP / 2 s delay, zero daisy-chaining). Sets a hardware latch that opens both FET banks without the AFE or MCU: the robot loses power and may fall. Also drives the AFE's `CFETOFF`. Not simulated yet. A charge FET that fails short is still not covered (see `PROTECTION_REVIEW.md`).
- **MCU & Flight Recorder (`U3` `RP2350A` + `U4` `W25Q32JVSSIQ`):** Shared Rust `#![no_std]` codebase with `hart-bms-lv` (1 kHz pre/post-trigger fault ring buffer to QSPI NOR flash, online per-cell DC \(R_{\text{int}}\), 1-button `SW1` + 4-LED SoC bar).
- **Isolated CAN (`U5` `ISO1042DWVR`, its isolated 5 V from `U6` `UCC12050DVER`, powered through `Q17`):** Classic CAN 2.0B at 250 kbit/s on hart's own bus to nerv. The RP2350 has no CAN controller, so CAN runs on PIO (classic only). The ISO1042 can do FD, so moving to FD later needs only a CAN-FD controller here. Its bus pins stand ±70 V, because pack plus sits beside them in the plug (`PACK_PLUG_CAN.md`). See `battery/BMS.md` §6. 5 kVrms isolation between pack negative (`B_NEG`) and the CAN ground (`CAN_GND`), which returns to pack negative only through 30 kΩ and the robot side of the plug.
- **First-Break Hot-Plug Interlock (`AS150U` `S3`):** Short-pin `S3` breaks before main power blades separate on unplug, asserting `RP2350A` GPIO + `BQ76952` `DFETOFF` so MOSFETs open before the power contacts part. TI gives no time for that pin, so a second contact (`S3B`) and a switch in the latch open them in hardware, in about 0.5 ms by hand (`PROTECTION_REVIEW.md`, "Pack pulled under load"; drawn, not simulated).
- **Muni §5 Dynamic Regen / Charge-Limit Contract:** `hart-bms-hv` broadcasts `max_charge_current_a` and `max_discharge_current_a` over isolated CAN at 20 Hz, every 50 ms (`0 A` regen when max cell >= 4.18 V or pack temp outside `-10..45 C`). Today no regen reaches the pack: nerv has no brake and its input diode blocks reverse current, so the limits are a requirement for a later two-way input. `nerv` would then enforce the motor torque/regen limit on `torc` and enables its active brake-chopper resistor when regen exceeds the advertised charge limit. 20 Hz is locked (Cam, 2026-12-22): torc treats the relayed limit as stale after 100 ms, so one lost frame is tolerated. `battery/BMS.md` §5–6 now match.

## Stackup & thermal target (`110 x 66 mm`)
- **4-layer FR-4 (1.6 mm), 1 oz outer (`F.Cu` / `B.Cu`), 2 oz inner (`In1.Cu` / `In2.Cu`), plus four 2 mm tinned C110 busbars** (`BB1` B+, `BB2` P+, `BB3` B−, `BB4` P−). The copper weights are in the loon (`FAB1` note), because KiCad export carries no stackup. **`F.Cu` to `In1.Cu` is 0.30 mm, 0.20 to 0.40 allowed (audit, 2026-12-22):** the short-circuit loop through `D25` relies on it. Before an order the fab's own figure for 1 oz outside and 2 oz inside goes into the order notes. `In1.Cu` is the solid `B_NEG` plane; `In2.Cu` is signal.
- Bottom-side thermal pad window under `Q1..Q8` (`IPT015N10N5` TOLL) coupling via `1.0 mm` `6 W/mK` gap pad to the aluminum baseplate / heat spreader in `pack-pro` / `pack-max`. The window is a solid `FET_MID` `B.Cu` pour tied to the `F.Cu` drain pour by 112 through vias in the gaps between FET columns.

## High-current copper: soldered busbars (decided 2026-12-22)

Picked soldered busbars over thick-copper pours.

**Why not thick copper.** The 0.4 mm-pitch AFE (`U1`) and the RP2350 QFN need the 0.09 mm track / space rules. Fabs only hold 0.09 mm on 1 oz outer copper (2 oz outer needs about 0.15 mm, 3 oz about 0.2 mm), so 3 oz outer and the fine-pitch parts can't share a board. The other route, splitting power and logic onto two boards, costs a connector and a harness in the 100 A path.

**Loss numbers** (100 A `max` continuous, current from the lug to the middle of the FET bank, about 40 mm along a 4.8 mm-wide spine):

| copper | sheet / section | R (40 mm) | loss at 100 A | at 60 A |
|---|---|---|---|---|
| 1 oz pour, one layer | 0.49 mΩ/sq | 4.1 mΩ | ~41 W | ~15 W |
| 3 oz pour, both outer layers (not buildable with 0.09 mm rules) | 0.082 mΩ/sq | 0.68 mΩ | ~7 W | ~2.5 W |
| **2 × 4 mm C110 bar (8 mm²)** | 2.15 mΩ/m | 0.086 mΩ | **~0.9 W** | ~0.3 W |

Per rail (`B_FUSED` and `PACK_POS` each). A bar carries 48× the section of a 1 oz spine, costs about $1 a pair cut and tinned, and reflows on an open-mask land (or is hand-soldered after reflow).

**These figures hold for the loon, not for the committed board.** They come from the unrouted board, which has all 112 `FET_MID` vias, and came out the same when solved again on 2026-12-22. `vcad route` deletes most of those vias (see "Layout status"). In this calculation that hardly matters (`FET_MID` 0.0111 → 0.0115 mΩ with none), because the FETs sit on the top copper. What the vias carry is the FETs' heat to the spreader, and this doesn't calculate that.

**Solved lug to lug (2026-12-22, `./build.sh power`).** The table above is per 40 mm of spine. These are the whole paths, copper at 80 °C, solder joints half voided, no solder under the lug eyes, 0.2 mm mesh. "Before" is the first version, with two bars that stopped short of the lugs and no return bars.

| path | R before → after | loss after, cont / peak | rise bound before → after, cont (peak) | worst neck after (1 oz F.Cu) |
|---|---|---|---|---|
| **`max`, 100 / 250 A** | | | | |
| `B_FUSED` | 0.263 → 0.079 mΩ | 0.79 / 4.9 W | 12.2 (76) → 1.5 (9.1) K | 32 mm |
| `FET_MID` | 0.012 → 0.011 mΩ | 0.11 / 0.7 W | 0.1 (0.5) → 0.1 (0.4) K | 64 mm |
| `PACK_POS` | 0.189 → 0.105 mΩ | 1.05 / 6.6 W | 6.6 (41) → 2.4 (14.8) K | 32 mm |
| `B_NEG` | 0.277 → 0.072 mΩ | 0.72 / 4.5 W | 15 (94) → 0.9 (5.4) K | 7.2 mm at the shunts |
| `PACK_NEG` | 0.271 → 0.073 mΩ | 0.73 / 4.5 W | 14.4 (90) → 0.9 (5.5) K | 7.6 mm at the shunts |
| **`pro`, 60 / 150 A** | | | | |
| `B_FUSED` | 0.258 → 0.074 mΩ | 0.27 / 1.7 W | 3.9 (24) → 0.4 (2.3) K | 16 mm |
| `FET_MID` | 0.022 → 0.022 mΩ | 0.08 / 0.5 W | under 1 K | 36 mm |
| `PACK_POS` | 0.248 → 0.165 mΩ | 0.59 / 3.7 W | 3.6 (22) → 1.6 (10.2) K | 16 mm |
| `B_NEG` | 0.586 → 0.072 mΩ | 0.26 / 1.6 W | 19 (118) → 0.3 (1.9) K | 7.2 mm at the shunts |
| `PACK_NEG` | 0.570 → 0.073 mΩ | 0.26 / 1.6 W | 18 (111) → 0.3 (2.0) K | 7.6 mm at the shunts |

- **Pass limit:** the hottest copper on a net at most 10 K (continuous) or 20 K (peak, as if it lasted for ever) above its terminals. The rise is Kohlrausch's bound, ΔT = V² / (8ρκ). The 10 and 20 K figures are our choice, not from a standard. Before the change every net but `FET_MID` failed; now all pass, also with 10 % solder.
- **The limit is only for copper between terminals.** It says nothing about how hot the lugs, FETs and shunts get, and leaves out ring-terminal contact resistance. Not thermally tested.
- **The shunt necks are still 1 oz.** The ~0.5 mm between bar edge and shunt pad runs at 380-430 A/mm² continuous and 920-1070 peak. A long trace like that would fail IPC-2221 (about 113 mm of 1 oz at 100 A for 20 K); this one passes only because it is so short that its heat goes into the bar and the shunt terminal.
- **Shunt sharing on `max`:** `R2` / `R3` carry 49 / 51 % (was 44 / 56 %). All pack current goes through them: `B_NEG` and `PACK_NEG` meet nowhere else.
- **Spacing, bare metal at 50.4 V:** smallest is 0.73 mm (`BB2` to `R40`), against 0.6 mm in IPC-2221 table 6-1 (51-100 V, external, uncoated). B− to P− lug rings are 2.0 mm apart with 10 mm rings.

**Bars** (sizes, material and plating are in the loon part values; cut profiles are the footprints' F.Fab):

| bar | net | overall length | profile |
|---|---|---|---|
| `BB1` / `BB2` | B+ / P+ | 70 / 80.5 mm | 2 × 4 mm strip, one M5 eye (OD 10, ID 5.3) |
| `BB3` / `BB4` | B− / P− | 18.1 mm each | 2 × 5 mm / 2 × 4 mm strip, one M5 eye |

The eye sits on the lug pad and is clamped by the ring terminal. Nothing is soldered under it, because solder creeps under a clamped joint. The strips sit on open-mask lands with paste, so they can be reflowed or hand-soldered. Moving the lugs changes the bar lengths and footprints.

**Lug stack:** about 9 mm above the board (bar 2, ring about 1.2, washers, screw head). With the 1.6 mm board and 1 mm gap pad that is about 11.6 mm, more than the 11 mm BMS pocket in `pack-pro`. A nut (2.7-4 mm) does not fit in the 1 mm under the board. Suggested torque is 3 ± 0.5 Nm with a spring washer (calculated, untested). The case is PC/ABS, so bars and lugs can't short to it; the aluminium spreader could, so keep it under `Q1..Q8` only (`FAB2` note).

**Ring terminals must be 10 mm OD or smaller.** Common 10-16 mm² M5 rings are 12 mm, the same as the B− / P− lug pitch. Two of those would touch and **bypass the shunts**, so the BMS would read no current.

**Precharge path** (`Q9` → `R40`): 34 mA at most through 1.5 kΩ. `R40` survives a permanent output short at 1.7 W with nothing switching it off. On timeout the AFE turns the main FETs **on**, so the timeout protects nothing. Timing, surge and reverse-current checks are in `PROTECTION_REVIEW.md`.

**60 mΩ rule, read before changing any pack copper: the whole short-circuit loop, cells included, must be 60 mΩ or more.** At 50 mΩ and 0.2 µH `Q5` is at 0.69 of 0.70 (multisim, rose#95 `f35ba09`), so there's no room. *That figure and the pass at 60 mΩ are open again (audit): the model lacked most of the loop.* **It's meant to carry the voltage limit too, provisional (audit, 2026-12-22): at least 60 mΩ warm, and at least 70 mΩ at the coldest temperature the pack may be used at.** **Neither is proven for 90 V: every voltage pass so far is withdrawn,** because most of the loop through `D25` was missing in the model (multisim, 2026-12-22). New runs are coming. The 90 V limit isn't proven any more: 60 mΩ holds it in the cold only with about 5 nH in `D25`'s path, and with 10 or 20 nH `Q5`/`Q6` reach 90.1 to 92.4 V (multisim, predicted, rose#95 `ab1a61e8`). **Until the cold value is measured and multisim's runs pass: no powered test on nerv with cells below 20 °C.** Shorter or wider copper, thicker leads or better cells lower it. That's no reason to make copper thin, which only heats it: the cells give nearly all of it. After such a change the loop is worked out again, and every finished pack is measured (`PROTECTION_REVIEW.md`, "a pack under 60 mΩ").

**How it is laid out** (a ladder):
- `BB1` runs along the top of the FET bank. `Q1..Q4` (CHG) sit under it, sources up, each on a `B_FUSED` finger pour that overlaps the bar land.
- `BB2` runs along the bottom. `Q5..Q8` (DSG) sit over it, sources down, on `PACK_POS` fingers.
- The drains meet in the middle on one `FET_MID` pour (`F.Cu`) plus the `B.Cu` heat spreader, so the common-drain node is short and wide. No bar is needed there.
- Lugs: `J1` B+ on the left end of `BB1`. `J5` (B− / P−) and `J3` (P+) on the right edge, with the shunts `R2`/`R3` between the `B_NEG` and `PACK_NEG` pours, and `BB3` / `BB4` from the shunts to the lugs.
- `R2`/`R3` sit on four-pad Kelvin lands. The sense pads touch only the shunt terminals, leave between fingers of the pour, and each shunt has its own pair of 100 Ω filter resistors (`R4`/`R5`, `R57`/`R58`).
- Pour priorities are set in the loon, all different, from 100 up. The router numbers its own pours from 1, so pack pours always fill first.
- Rule areas (`HV_Power_Keepouts`, placed as `KO1`) cover every power pour on its layer, so no signal track or via can cut a pour. Small exit tabs with test points `TP1` (B+), `TP2` (P+) and `TP3` (P−) give the sense and bias pads of those nets (`R23`, `R26`, `R38`, `R39`, `R24`/`R25`) a legal attach point. The `R24`/`R25` → P+ link is hand-laid on `In2.Cu` because the router aims at the nearest P+ pad, which sits inside a rule area.
- Mechanical and harness impact: the lugs moved to the board edges (B+ left, B−/P−/P+ right). The pack harness and the AS150U lead lengths need re-checking against `pack-pro` / `pack-max`.

## Room in front of the plugs, and in the housing

For rose to check against the body. **Estimates:** JST's GH sheet couldn't be opened, so the plug's length has to be read from it.

| plug | faces | free in front, closed (plug and cable bend) | free in front, to pull it by hand |
|---|---|---|---|
| `J2`, cell taps, 15-way | board edge at y = 0 | 10 mm | 25 mm |
| `J7`, cell sensors, 4-way | board edge at y = 66 | 10 mm | 25 mm |
| `J6`, CAN, sense and latch switch, 8-way (4-way on the routed board) | board edge at x = 110 | 10 mm | 25 mm |

Counted from the board's edge: about 4 mm of plug, the wires bent with a 5 mm radius, 1 mm spare. To pull it: 4 mm of travel, 20 mm for a finger and thumb. `J2` and `J7` are only opened with the pack open; so the 25 mm may be outside the housing. The wires never carry the pull: tie them down within 30 mm.

**It doesn't fit the body yet** (rose, 2026-12-22). The whole pack may take 118 × 86 × 80 mm, so 114 × 82 mm inside a 2 mm housing. With closed plugs the board needs 120 × 86 mm: **6 mm too long, 4 mm too wide.** The space can't grow. To solve at the re-route:
- `J6` goes to a long edge or back from the short one.
- `J2` or `J7` moves 4 mm inward. Or upright plugs, if the height allows.
- Pulling a plug by hand only works with the pack out of the robot. That's enough: none of the three has to come off inside it.

**No condensation in the housing.** The spacing around the pack plug's pads on nerv (`J1`, 2 mm) is signed by the audit only on that condition, and it applies here too: no open slot that breathes warm wet air, and a cold pack warms up dry and closed before it's plugged in.

## Layout status (draft)

**Do not order: see `DO_NOT_ORDER.txt`.** The committed board has **10 of its 112 `FET_MID` heat vias**. `vcad route` takes the outer pours off before its clean-up, so vias that only join two pours look unused and are deleted. The end of the `PACK_POS` sense line is gone too, but its via sits in the P+ pour, so it still connects. **KiCad's DRC doesn't show any of this.** `./build.sh fill` now compares every hand-laid via and trace in the loon with the board (`tools/hand_copper.rs`). No re-route until vcad's fix is merged.

**`hart_bms_hv.kicad_pcb` predates the four-bar layout and the protection fixes, and needs a re-route.** It still has the wrong `Q9`, `U2` and `U5` wiring: don't build it. The loon and the schematic are current. Checks below are on that old board, 2026-12-22:
- **KiCad 10.0.9, zones refilled:** 0 `shorting_items`, 0 `tracks_crossing`, 0 `clearance` (without the board's net classes, doesn't count), 3 unconnected (`U6`), 15 `zones_intersect` (pours of one net at equal priority; fixed in the loon). 25 `items_not_allowed`: each is a pack net's own track (15) or stitching via (10, `FET_MID`) inside its own pour. KiCad keepouts can't exempt the net that owns the pour, so `./build.sh fill` now checks each one by position.
- **Distances for the re-route (Coordinator, 2026-12-22, from IPC-2221C table 6-1, 51 to 100 V):** 0.3 mm on outer layers under solder mask, 0.5 mm between bare pads and leads, 0.64 mm for bare outer copper, at least 0.1 mm on inner layers, 0.2 where there's room. In the Loon since 2026-12-22: 0.3 mm for the classes `PACK` and `HV` (every net that can stand 31 V or more above B−), and 0.5 mm from pad to pad as a KiCad rule.
  - **The rules work, tried in KiCad 10.0.9** on a copy of the old board: 46 pad-to-pad findings (66 before the signed exceptions) and 274 from the two classes. With `HV` set to 5 mm for the test, 480, where KiCad stops counting. The old board breaks them everywhere, as expected; it gets re-routed.
  - **What counts between two pads is the largest difference one fault can cause between them,** not the voltage to B− (audit and Coordinator, 2026-12-22): 0.25 mm for 16 to 30 V, 0.4 for 31 to 50, 0.5 above. One signed rule per group, naming its parts. A KiCad 0402 has 0.48 mm between its pads, so it fits up to 50 V; a 0603 has 0.85.
  - **Signed by audit (2026-12-22), up to 50 V, 0.4 mm:** the 0402 parts and FETs named in the Loon under `close-pads-parts`, and the tap resistors `R16` to `R21` side by side. It rests on both shunts always being fitted, and the table has to be compared with the standard before the first order.
  - **Bigger parts instead:** 27 resistors and five capacitors are 0603 now, because one fault can put more than 50 V across them. The placement in the Loon is still for the old 0402 sizes.
  - **For the re-route:** `BB1` and `BB2` at least 0.5 mm from the gate pads, `R22` at least 0.5 mm from its neighbour.
  - **Coated instead of further apart (audit and Coordinator, 2026-12-22):** `U1` (0.20 mm), `U2` (0.25) and `Q5` to `Q8` (0.40), up to 63 V, only between the part's own pads. In the Loon under `coated-pads`. Signed by loon-sot: "coated, IPC-2221C table 6-1, 0.13 mm up to 100 V, second-hand, not yet compared with the standard, provisional". **Void if one condition under "Coating" isn't met.** Inner layers keep their own distances.
- **Coating (needed before this board may be ordered or powered; conditions in `LOON.md`, rose#213):**
  - **Where:** the pins of `U1` and `U2`, and the pins of `Q5` to `Q8` on top. Nowhere else as a replacement for distance.
  - **Masked:** all bars, plugs and test points, the window underneath for the gap pad below `Q1` to `Q8`. No coating through the 112 heat vias.
  - **Order notes:** no fab package exists, so this goes in when one is made: `R2`/`R3` only as Vishay WSLF25121L000FEA, **WSK2512 is not a substitute** (it may age by 0.5 mΩ on top of 1 %), and the trip's exact value is calibrated on the board; name and sheet of the coating (glows under UV, suits 100 V and the heat at the FETs, at least 100 MΩ after the damp test); clean, dry, coat, cure, look at every named pad under UV. **The coating isn't chosen yet.**
  - **Before coating:** everything that's measured or tested by hand on these pads. Afterwards compare voltages, currents and temperatures with the values from before.
  - **Gate point of its own:** a named person records it done. Without that no pack goes on.
  - **Leakage at 100 MΩ, checked by hand:** harmless on the nets that end at coated pads. The weakest are the charge gates' 10 MΩ (`R38`), which end at `Q1` to `Q4`, not coated, and the discharge gates' 470 kΩ (`R39`) at `Q5` to `Q8`: up to 0.6 µA there. `TS2` of `U1` has about 5 MΩ inside while asleep; its neighbours stand at 1.8 V or less.
  - **`OVL_IN` (300 kΩ, 0.4 V) belongs to this list too (audit, 2026-12-22).**
  - **`GSN_D`, `GSN_L` (4.7 MΩ and 820 kΩ), `SUP_G`, `TRIP_PB` and `TRIP_H` have no pad on a coated part.** They may not get under the coating either: 100 MΩ from the pack to `GSN_L` alone would put 0.5 V on `Q35`'s gate, half of what switches it. So keep `R128` to `R130`, `Q34` and `Q35` away from the coated places in the re-route.
- **Placement:** 125 footprints, 0 pad-bbox overlaps, all inside the 110 × 66 mm outline.
- **DRC** (`tools/drc_check.rs`: exact pad shapes, via-span aware, zone-aware connectivity, KiCad anchor rules, 0.09 mm rule):
  - **Clearance: run without the board's net classes, doesn't count.** It said 0 shorts, 0 clearance violations, 0 pad-pad violations. With the net classes there are 22 more clearance errors on the pack nets of this old board (audit).
  - **Connectivity: 3 open links, all at `U6` (`B0505S`).** `+5V_AFE` misses pin 2, and two `CAN_GND` tracks miss pin 3, by 0.04-0.12 mm of bare board, so the isolated CAN supply is dead as routed. This list said 0 until KiCad 10.0.9 caught it: the checker treated the round pads as squares. Fixed, and its open nets now match 10.0.9 on this board and two later routes. `B_NEG` is checked as the `In1.Cu` plane net.
  - **Dangling track ends: 9.** Three are the `U6` opens. The other six end just off a rounded pad corner with the copper still overlapping; the thinnest is `SEC_CD` at (81.28, 8.70), about 3 µm, so treat it as open.
  - **Zone cuts:** 0. No foreign track or via inside a power pour.
  - **Vias:** 354 through vias, 0 microvias or blind vias.
  - **Hole to hole: 7 violations.** Seven router-placed via pairs sit 0.15-0.18 mm apart, hole edge to hole edge. JLCPCB needs 0.20 mm. The `EcadRules` value was 0.15 mm by mistake; it is now 0.25 mm, and the board has not been re-routed to it yet.
- **vcad `drc_json` cross-check** (not DRC evidence, it misses real faults): 0 short / clearance. It also reports the items below. Only `HoleToHole` is a real fault:
  - 2 `UnconnectedNet` (`B_FUSED`, `PACK_POS`). This is a vcad import artifact: `kicad2json` drops the zones' solid `connect_pads`, so its fill puts thermal-relief voids around the busbar land pads and shaves the finger pours off the bars. KiCad fills them solid, and the file carries no fills.
  - 8 `HoleToHole` under 0.25 mm. Seven are the real violations above; the eighth is at 0.200 mm.
  - 13 `CourtyardOverlap`, all pre-existing: the `R10..R22` cell-filter column at 1.8 mm pitch (0.1 mm) and `C45`/`C46` against `Y1` (0.01 mm).

How the board is built:
1. `vcad route hart_bms_hv.loon out.kicad_pcb` with a pinned vcad main build (`~/fanout/main-builds/vcad-510680c3`, ≥ vcad #1301; the Dec-18 `~/fanout/target` build emits microvias without `--blind-vias`, see `repro/microvia_through_only.loon`). vcad #1320 (track-end landing) takes the raw route from 8 dangling ends to 2.
2. `DRC_SNAP=hart_bms_hv.kicad_pcb drc_check out.kicad_pcb B_NEG`. This is a workaround for the writer's track-end offsets (`repro/track_end_off_pad.loon`). It moves only track ends whose round cap already overlaps same-net copper (by at most half a track width), or trims an end that overshoots a same-net via or crossing back to it. It never adds copper. Re-run the checker on the output to confirm clearance.

Every route has to pass three gates before `./build.sh route` installs it: `check` (our checker), `fill` (KiCad 10.0.9 on a scratch copy; every finding by type, plus broken or tied pours) and `power`.

Run the checker with `./build.sh check [board.kicad_pcb] [PLANE_NET]` (defaults: this board, `B_NEG`). It compiles `tools/drc_check.rs` from source into a hash-named binary, so it can't be stale. It exits 1 on any finding. Don't copy or reuse `/tmp/drc_check*`. A pour that other nets' copper cuts into does not count as a connection, because the tool doesn't compute fills.
Set `DRC_VERBOSE=1` to list islands and dangling ends (with how far each end misses).

Still open before fab:
1. **Re-route** the current loon through the three gates.
2. **Lugs (Cam's call).** Ring size against the 12 mm B− / P− pitch, the stack height in `pack-pro`, and where the nut goes. The bars also need a drawing.
3. **Placement** of the gate stage, latch, clamps, buck and CAN part is provisional.
4. **Second charge switch:** designed, not in the loon (`PROTECTION_REVIEW.md`).
5. **Isolation.** The `In1.Cu` `B_NEG` plane runs under the isolated CAN side, which gives functional isolation only. If the 5 kVrms rating matters, cut the plane back under `U5`.
6. **CAN termination.** With two packs on a robot, the bus gets three 120 Ω terminations (two packs plus nerv). Make pack termination switchable or leave it off.
7. **Harness.** The lugs moved (see above). `S3` and `S4` end in the robot-side AS150U plug, joined to P−; nerv gets only `CAN_H` and `CAN_L`. Which physical signal pin is which isn't known yet.
8. **Simulation** of the short circuit, latch, buck input and second charge switch.
9. **nerv's XT90(2+2)** is rated 30 A, 60 A for 1 min: below this pack's trips. `PROTECTION_REVIEW.md` has the approved lower setting for that lead. Every pack is fixed at it. Still open: nerv's firmware limits, and a bigger connector for the full robot, which is a later design.
10. **Protection settings** are proposed in `PROTECTION_REVIEW.md`, not yet agreed with nerv.
