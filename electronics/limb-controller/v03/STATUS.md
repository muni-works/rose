# nerv v0.3 status (design study)

**NOT READY for fab.** See the verdict at the end. Best board: 6 layers, through vias only, cluster placement, 86.2% routed by vcad, **75 unconnected after the finish pass**, 0 shorts, 0 clearance errors.

## Route pass 5 (2026-12-17, Cam: "hand route if we need to, get the board ready for fab")

Placement defects found before hand-routing, fixed in place.py (routing could not fix them):
- **Passives were stranded far from their ICs.** The greedy packer placed small parts last, so decoupling, boot caps and the buck inductor landed 25–45 mm away (L1 29 mm from U7, C10 boot cap 28 mm, PHY decoupling 30 mm). Now **cluster placement**: every passive has an owner IC (the most shared non-rail nets, else the IC above it in nerv.loon) and is placed right after it, by its pins. Worst owner distance is 9.5 mm.
- J20 had ended up under U22 on the other side. Now F keep-out over J20.
- PD block: U21/U22 were 30 mm apart. Anchored together by J18. U7 anchored in the logic-power corner.
- **Schematic bug: U18 MCP251863 exposed pad.** KiCad's stock symbol has pin 29 as NC, so the loon's EP→GND was dropped and the router shorted the pad to GND. Now a nerv symbol with EP = VSS (verify against DS20006624 p.? on paper).
- Parity: PWR_FLAGs set off board/BOM, mounting holes off BOM (lib/sch_attrs.py in build.sh), unconnected-pin net names applied to the board (place/fix_parity.py in finish.sh). Parity went from 69 items to 1.

| | pass 4 | cluster | cluster + PD/U7 anchors |
|---|---|---|---|
| router | 82.9% | 86.1% | **86.2%** |
| unconnected after finish | 113 | 78 | **75** |
| DRC violations | 86 | 109 (5 shorts, 5 clearance) | **82, 0 shorts, 0 clearance** |
| parity | 69 | 1 | 1 |

Pass-5 violations: 23 track_dangling, 4 via_dangling, 23 silk_overlap, 16 silk_over_copper, 1 silk_edge, 12 starved_thermal, 2 copper_sliver, 1 courtyards_overlap, 1 footprint_symbol_mismatch.

**Hand-routing status: not done.** The scripted rip-up loop (astar_fix with forced rip-up, each round kept only if opens fall) made things worse: 78 → 144–149 opens, so both rounds were rolled back. The 75 left are mostly long and congested: the PD block to U22/C69 (now placed together, not yet re-routed in the right order), Ethernet RMII U10↔U15, HAT SPI to J20, and +3V3/VBUS stitching. Closing them needs either a real rip-up-and-reroute router or interactive routing in KiCad. Options:
- **Freerouting** (open-source autorouter, KiCad DSN/SES round trip): needs a JDK and the Freerouting jar downloaded. Not installed; no download without Cam's OK.
- Cam or a person routes the 75 in KiCad's interactive router (a few hours by hand).
- The fine-pitch fanout planner the vcad router session is building.

## Fab rules blocker (needs Cam)
JLCPCB's copper-weight FAQ needs trace/space **above 8 mil (0.2 mm) on 2 oz boards** (https://jlcpcb.com/help/article/jlcpcb-copper-weight). nerv is drawn at 0.15/0.15 with 2 oz outer layers, and the 0.4 mm-pitch parts (U21, U22, J20) cannot escape at 0.2/0.2. **The board as drawn is not manufacturable at 2 oz outer.** Proposal: 1 oz outer (0.09 mm rule on 4–6 layer boards), 48 V current on stitched F + In4 + B pours, then re-run hc_strip. The other choice is to keep 2 oz, re-rule to 0.2/0.2 and swap the 0.4 mm-pitch parts. Asked the nerv session to ask Cam.


## Route pass 4 (2026-12-17, 6 layers, through-only, MCU area opened): 82.9%, 113 unconnected

Router diagnosis (vcad-router session): U10's surroundings box the pads in, not board area. Changes made:

- **SH1 shield frame removed** (24 × 20 GND strip on F.Cu). Shielding is the F/B GND pour + stitching. A clip-on can is a later option (PROPOSAL, pending Cam).
- **J20 (DF40 hat header) moved** from under U10 (78, 23 B) to (101, 21 B), rotation unchanged (90). Pin map unchanged. The nx-hat mating position moves with it.
- **U15 (Ethernet PHY) moved** from (77.99, 32.68 B) to (91.5, 37 B), clear of U10's bottom pin row.
- **U10 escape keep-out** in place.py: no parts (so no decoupling or stitch vias) in a ring outside the pads on F, and under the pad rows + exit ring on B.

Same stack as pass 3 (F sig / In1 GND / In2 sig / In3 sig / In4 48 V + GND / B sig, 110 × 46), vcad 283ea8c00 (through vias only), `--effort 2`, then `place/finish.sh`.

| | pass 3 (before) | pass 4 (opened) |
|---|---|---|
| router completion | 81.5% (router session baseline 81.1%) | **82.9%** |
| unconnected pads after finish | 120 | **113** |
| DRC violations (no exclusions) | 112 | **86** |
| parity (footprint errors) | 69 | 69 |
| vias | 967, all through | 1016, all through (950 × 0.45/0.25, 66 × 0.6/0.3) |

DRC violations, pass 4: 43 track_dangling, 2 via_dangling, 19 silk_overlap, 13 silk_over_copper, 1 silk_edge_clearance, 5 lib_footprint_issues, 1 starved_thermal, 1 courtyards_overlap, 1 copper_sliver. No shorts, no clearance errors. Parity 69 is the same artefact set as before: 45 net_conflict (unconnected-pin naming), 19 missing_footprint (PWR_FLAG), 5 BOM-exclude mismatch.

hc_strip (tracks < 0.70 mm removed on the 48 V nets + GND, 563 removed): opens VIN 29, VBUS 5, PC_S 3, VIN_IN 2, VIN_S 0, BRK_R 0. S3 stays open.

Verdict: opening the MCU area is worth +1.4 to +1.8 points and 7 fewer opens. It does not close the board. The remaining gap is the router's fine-pitch fanout (the planner the router session is building). Reports: `place/reports/*_6L_open.*`.

## Route pass 3 (2026-12-16, 6 layers, Cam: "Yes, 6 layers")

- Stack: F sig / In1 GND / In2 sig / In3 sig / In4 48 V + GND split / B sig. 2 oz outer, 1 oz inner. 110 × 46 kept.
- vcad a5205cb writes blind/micro vias for plane drops (259 on this board) even without `--blind-vias`. Forcing them through afterwards gave 783 violations (199 shorts). Fixed in vcad 283ea8c00 (branch `claude/router-through-only-default`, local, not pushed); all numbers below use that build.
- Result: 81.5% routed; after finish 120 unconnected, 112 violations (51 track_dangling, 42 silk, 10 starved_thermal, 6 lib_footprint_issues, 1 zones_intersect, 1 sliver), 69 parity.
- hc_strip: 388 removed; opens VIN 31, VBUS 10, PC_S 3, VIN_IN 1, VIN_S 0, BRK_R 0.
- DFM: 6 copper layers, 967 vias all through, min annular 0.1, 297 via-in-pad.
- Cost delta 6L vs 4L (estimates): see `PCB_COST.md`. Reports: `place/reports/*_6L_through.*`.


## Route pass 2 (2026-12-16, after pours, pin swaps, closers): does NOT close at 110 or 150
All four steps were done. Neither outline reaches DRC-clean. Reports are in `place/reports/`.

**Done**
1. **48 V region pours** (`place/place.py` POURS, `place/stitch.py`):
   - F.Cu: VIN_S, VBUS (FET sources), VIN, BRK_R. B.Cu: VIN_IN, VIN. In2.Cu: VBUS over the power zone x 13-52.
   - The power path parts are anchored so the pours fit them.
   - `stitch.py` adds a 0.6/0.3 via field wherever a net's pours overlap on two layers, plus vias in its large SMD pads that sit off its pour.
2. **Closers ported to F/In2/B**: `place/close_unconnected.py`, `astar_fix.py`, `drop_added.py`, `drop_dangling.py` and `fill_zones.py`, driven by `place/finish.sh`. finish.sh runs stackup, stitch, drop-dangling, the closers, then DRC with parity.
3. **GPIO swaps** (`place/gpio_swap.py`):
   - 24 plain-GPIO nets moved on U10, all onto pins the KiCad STM32H723VGTx symbol names as plain GPIOs. PC13-15 were vacated.
   - GPIO air-wire 385 -> 173 mm. Fast pass 71.9% -> 75.0%.
   - Firmware has to follow the new map (`reports/gpio_swap.txt`). EXTI pin-number clashes have not been checked.
4. **U21/U22/U29 lands**: regenerated from the TI drawings as nerv footprints (RUK0020B, RSM0032B, PWP0020 with a 2.96 mm mask opening and a 3x5 via grid). ERC is 0 errors.

**Results** (vcad a5205cb, then finish.sh)

| board | router | after closers | DRC (no exclusions, parity) |
|---|---|---|---|
| 110 x 46, effort 2 | 80.1% | **136 unconnected** | 114 violations, 69 parity |
| 150 x 46, 0.6 mm gap, effort 1 | 82.8% | **135 unconnected** | 148 violations, 69 parity |

- The closers don't converge. `close_unconnected` closes about 60 connections per pass, but the openings stay at ~135. Nearly every `astar_fix` path (300-600 per pass) breaks a rule and `drop_added` removes it. At 150 mm the board is no less blocked for these short-range closers.
- **What's left at 150 mm** (net: opens): I2C_SDA 4, PD_ADC2 3, then 2 each on VIN_ADC, VBUS, PD_ADC1, HAT_TX, HAT_SYNC, ETH_TXD0, ETH_RXN, ETH_RXD1, ETH_CRSDV, CANX_INT, BOOT0, then about 40 nets with 1 each (ETH/PHY, CAN, servo, HAT, IMU, PD config, +3V3, +5V).
  - These are MCU-fanout signals spread over the whole MCU, not one cluster.
  - The full list is in `reports/drc_150.rpt`; the 110 list is in `reports/drc_110.rpt`.
- **Parity** (69 entries): all are vcad export artefacts, not wiring errors.
  - 45 net_conflict: the schematic's `unconnected-(...)` names vs the board's no-net pads.
  - 19 missing_footprint: PWR_FLAG parts.
  - 5 footprint_symbol_mismatch: the BOM-exclude flag on DNP parts.
  - These need fixing in the export or a DNP attribute pass, not exclusions.
- **Other DRC**: 57-91 dangling tracks (closer leftovers), 37-40 silk, 7-8 starved thermals, and a few clearance/sliver errors.

**Strip test on the 110 board** (`reports/hc_110.rpt`, 249 thin tracks removed):
- The main 48 V path J1 -> FETs -> VBUS/J3/brake holds on pours: VIN_S 0 opens, BRK_R 0.
- Still open after the strip: VIN 27 (the U29 servo eFuse feed at about 5 A, U1/U20 sense pins, R20/R102/R104 dividers), VBUS 9 (U4/C4 sense), PC_S 3 (pre-charge Q4/R8), VIN_IN 1 (Q3, DNP).
- Fix: the U29 VIN feed needs a pour or a >=1.4 mm track on 2 oz, which is a placement choice. Sense taps would need hc_strip to exempt them by pad.

**DFM** (`reports/dfm_110.txt`):
- Rules 0.15/0.15, via 0.45/0.25, annular 0.1, 336 via-in-pad.
- **vcad wrote 259 non-through vias** (blind In1-B and F-In2, micro F-In1 and In2-B, used for plane drops) although `--blind-vias` was not given.
- Forcing them to through vias (`place/through_vias.py`, `THROUGH=1 place/finish.sh`) gives 178 shorts and 101 clearance errors. So the 80% figures assume an HDI-capable fab.
- Through-only routing at this density is further away than the percentages suggest.

**Stackup**: `stackup_2oz.py` is applied in finish.sh (F/B 0.070 mm).

**Verdict and Cam's options**: not routable to DRC-clean with vcad at a5205cb plus the v0.2 closers, at 110 or at 150 mm, on 4 layers with through vias. Options:
- (a) accept HDI (blind/micro) and finish the last ~135 by hand in KiCad, a few hours at 150, more at 110;
- (b) 6 layers (v0.2 needed 6 at 150 mm);
- (c) move the ETH PHY and the PD block onto the hats to thin the MCU fanout;
- (d) wait for a router change in vcad. Reporting the blind-via behaviour upstream is a follow-up.

## Closed this pass (schematic; build.sh: ERC 0 errors / 8 warnings, netcheck clean, 313 parts)
- **SN6505 bus-powered +5V > 5.5 V:** U31 ADP7142AUJZ-5.0 LDO (DNP) plus C93 now sit between ISO5V_RAW and D18. The path can put at most 5.0 V − Vf on +5V. The ADP7142 pin map is taken from the KiCad symbol and still needs checking against ADI's datasheet.
- **Second PD blocking element:** Q8 (DNP, LFPAK56 100 V) is the EPR blocking NFET on TPD4S480 EPR_BLK_G (pin 17), on a new receptacle-side net PD_VBUS_C. The path is now Q8 → LM74700/Q6 → VIN. Q8's orientation and gate reference against the SLVSH00 application figure are open.
- **Ethernet:** decided and documented in OPEN.md. The J13 pigtail has magnetics at its far end. The hat link is capacitor-coupled, with the series caps on the hat side, so nerv doesn't change. Bench-verify.
- **Footprints vs datasheets** (full report: `place/landcheck.md`):
  - U1 TPS48111 DGX: **matches** SLUSEE5E p.48.
  - U27 ISOUSB211 DP0028A: row pitch was 9.4 mm; **fixed to 9.3 mm** in gen_lib.py (SLLSFC5D p.40).
  - U22 TPS26750, U21 TPD4S480, U29 TPS16630: the stock KiCad lands mismatched the TI drawings by 0.05–0.18 mm. **Now regenerated as nerv footprints from the TI tables** (pass 2).
  - J20 DF40: **unverified**. Hirose's PDF returned 403.

## Hat stacking (nx-hat), what won't fit, and a proposal
- The NX hat is ≤100 × 79 mm and mounts to the shell on M2.5 {0,92} × {0,58}. nerv is 110 × 46, so it can't carry a 58 mm hole spacing, and at 110 mm it overhangs a 100 mm hat by at least 10 mm.
- **Proposal: the hat carries nerv, not the other way round.**
  - The hat keeps the {0,92} × {0,58} devkit pattern to the shell.
  - It adds three standoffs at nerv's H2 (105.8, 4.2), H3 (105.8, 41.8) and H4 (58, 23), shifted into hat coordinates so J20 lands on the hat's mating DF40.
  - H1 (4.2, 23), on the XT60 end, overhangs the hat edge. It either takes a shell boss or stays free; the XT60 end carries the cable load, so a shell boss is better.
  - Fallback: a 2 mm aluminium adapter plate carrying both patterns.
- **Stack height conflict:**
  - J20 is on nerv's back, which carries about 160 parts, including SMC TVS (D1, D12, ~2.4 mm), T1 PA2005NL (DNP, tall), the U27 SSOP-28, F1 2920 and the SOIC-8 transceivers.
  - The footprint's 1.5 mm DF40 stacking height will not clear those (the heights are typical values, not read from datasheets).
  - Needs either the tallest DF40 stack (not verified, catalog not read) plus a back-side height keepout over the hat's component zone, or J20 moved to the top so the hat stacks above.
  - **Cam's call; nx-hat is told via the notes folder.**

## Dropped from v0.2: PROPOSAL, pending Cam (not decided)
These are dropped in the v0.3 schematic to make room. Each one is a loon block that can be restored:

| block | why dropped | if restored |
|---|---|---|
| DRV8871 brushed driver | no 12 V rail; DNP above 10S anyway | needs a regulated feed or LV-only stuffing |
| ADS1220 load-cell ADC | area | ~40 mm² + bridge connector |
| 12 V aux rail (J11) | LM5164 now goes straight to 5 V | the brake driver's 12 V exists only in HV |
| VAUX48 output (J17) | F1 now feeds the hat | a second PTC and connector |
| wrist XT30 2+2 (J9) | bus B is a GH; wrist power comes off the bus-A harness | ~2 XT30 footprints on the edge |
| RJ45 + magnetics | MDI goes to a GH-4 and the hat | ~20 × 16 mm + magnetics |
| AP2112 LDO | replaced by the TLV62569 buck | — |

## Earlier state (kept)
- `nerv.loon`: the full v0.3 circuit from review/decisions.md. `lib/gen_lib.py` generates the symbols and footprints; `build.sh` regenerates everything.
- Fit census: 4847 mm² + 643 DNP of courtyard vs 5060 mm² per side. It fits only with both sides populated (73% top / 64% back).
- `place/place.py` (greedy, both sides) writes the placement into nerv.loon. `place/route.sh` is pinned to vcad a5205cb and is non-deterministic from run to run.

## Open items by review item
| Item | State in v0.3 |
|---|---|
| S1 regen/brake | Circuit is in. Hold-cap droop and injection are unproven (bench). D4/Q2/J3 lands are unverified. |
| S2/S4/S7 hot-swap | TPS48111 values computed; the DGX land now matches the datasheet. TVS clamp vs rating is open. |
| S3 / DFM | **Not routed.** 2 oz stackup script ready. 48 V pours need explicit regions. hc_strip and DFM not run on a final board. |
| S5 e-stop | Two-channel AND in hardware; FET-short detection is firmware-only. |
| S6/S8 USB | ISOUSB211 land fixed. SN6505 option is now regulated (U31). |
| S9 power budget | No per-rail table yet. |
| S10 BOM/footprints | U1 and U27 closed. U21, U22 and U29 mismatch (tables ready). J20, Q4/Q6/Q8, U24, U8, U31, T1, J18, ESD/TVS, F1, C84 and L1 are open (OPEN.md). |
| S11 reproducible build | Router is non-deterministic; no output hashes. |
| S12 servo/no HV | TPS16630 OVP ~12.8 V. |

## Stop gates (2026-12-17)

| gate | state | closed on paper? |
|---|---|---|
| S1 regen/brake | circuit in; hold-cap droop/injection | bench-verify |
| S2/S4/S7 hot-swap | values computed. D1 SMDJ58A clamp is 93.6 V at 32 A (second-source datasheet), against TPS48111 100 V abs max: thin margin. D13 clamp above LM74700 75 V | open (Littelfuse sheet 403) |
| S3 copper / DFM | **open**: board not routed (75 opens). 2 oz vs fine-pitch rule conflict (above). hc_strip on pass 4: VIN 29 / VBUS 5 / PC_S 3 / VIN_IN 2 opens | open |
| S5 e-stop | hardware AND; FET-short detection is firmware | bench-verify |
| S6/S8 USB | lands fixed, SN6505 option regulated | bench-verify |
| S9 power budget | **POWER_BUDGET.md** (paper). Findings: hat +5V must be capped at ≤0.4 A (LM5164 1 A). VHAT 50 W exceeds 4 DF40 contacts | closed on paper, 2 findings need Cam |
| S10 BOM/footprints | place/landcheck_2.md: J20 DF40 MATCH (Hirose p.4), U24 pins MATCH, U8 pins/FB MATCH, U31 pins MATCH, L1 MATCH (Irms 1.6 A). U8/U24 SOT-23 land differs from TI's example (0.225 mm longer pads; will solder). Unverified (403 / no MPN): Q4/Q6/Q8, F1, D7–D9/D11, D12, D13. **bom_priced.csv: ≈ $139/board q1, ≈ $81 q100, fitted parts, estimates (1 price checked live).** PCB 6L vs 4L delta: PCB_COST.md (+$7–12 q1, +$2–4 q100, estimates) | partly |
| S11 reproducible build | output hashes only once the board is final; no final board | open |
| S12 servo/no HV | TPS16630 OVP ~12.8 V | bench-verify |

## Verdict: **NOT READY**

What remains, in order:
1. **Cam: copper weight vs fine pitch** (1 oz outer + stitched pours, or 2 oz + 0.2/0.2 + part swaps).
2. **Cam: how to close the last 75 connections**: Freerouting (OK to download a JDK + jar?), interactive routing in KiCad, or wait for the vcad fanout planner.
3. Then: 0 unconnected / 0 violations / parity 0, hc_strip at 0 opens on the final copper weight, DFM, stackup, checksums (S11), fab package in v03/fab/.
4. Paper checks still open: Q4/Q6/Q8 MPN + land, F1, TVS clamps (D1, D12, D13, D7–D9/D11), U18 EP = VSS.
5. Cam decisions: hat +5V cap and VHAT contact count (POWER_BUDGET.md); v0.2 drops (proposal above).


## CircuitHub stackup (2026-12-17)

Chosen: **6 layers, 1.6 mm, 1 oz (35 um) copper on every layer, ENIG**, CircuitHub's standard stackup. `place/stackup_2oz.py` now writes it by default (OZ=2 still gives 2 oz outer).
- CircuitHub's minimum trace/space is 3 mil at 1 oz and 6 mil (0.1524 mm) at 2 oz. This board routes 0.15 mm traces, so 2 oz on any signal layer (stackups a and b) fails the 2 oz rule. 1 oz all (c) fits.
- The 48 V current is carried by wide pours on F/In4/B, stitched together. hc_strip must be re-run on the final copper.
- Impedance targets to set on CircuitHub: USB 90 ohm differential, Ethernet 100 ohm differential (set_board_impedances at import).

## Verdict: NOT READY (2026-12-17)

Board `place/nerv_hand.kicad_pcb` at 3e17f51: **76 unrouted connections, 60 DRC violations (0 shorts/clearance), parity 1.**
Placement is legal (293/293, anchors overlap-checked). The remaining opens have no legal through-via site within 2 mm: the 110x46 board is too dense to finish by hand.

Remaining:
1. **Cam: how to close the density problem**: (a) bigger board + re-place + 1 vcad run, (b) blind/buried vias (custom stackup), (c) rip-up hand grind.
2. 0 unconnected / 0 violations / parity 0, then hc_strip on 1 oz, DFM, checksums (S11).
3. Fab package in v03/fab/: KiCad pro/sch/pcb (zones refilled), BOM with MPNs, fab notes (stackup above).
4. Paper checks still open: Q4/Q6/Q8 MPN + land, F1, TVS clamps, U18 EP = VSS.
5. Upload/quote on CircuitHub: needs the export classification from the user and Cam's explicit go.

## Update (later 2026-12-17): 115x46, still NOT READY

- Board grew to 115x46 (user OK) so U15 (PHY, B) no longer sits under U27 (isolator, F). place.py: no fine-pitch IC stacked across sides, fanout rings U22/U15, In4 +3V3 plane, power net classes (HV 0.8/0.2, P5A 1.0, P1A 0.4).
- One vcad pass (84.7%) + hand finish: **90 open, 49 violations (0 shorts/clearance)**, ce03ea6. Via-in-pad 0.4/0.2 filled+capped allowed (FAB_NOTES).
- Remaining opens are walled in by passives (power corner x<40, U22 PD block, J20/U29). Not closable by routing alone.
- Options awaiting a decision (user/Cam): 8 layers; bigger board; split the 48 V power stage onto its own board; drop the DNP USB-PD block (J18/U21/U22); hand-route interactively in KiCad (1-3 days).
