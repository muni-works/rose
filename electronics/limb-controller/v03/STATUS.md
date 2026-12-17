# nerv v0.3 status (design study)

**NOT ready for fab.** Stop gates S1–S12 are not all closed. The schematic is ERC-clean. The board is **not routed**: no route converged at 110 × 46 on 4 layers, so it is not DRC-clean. The strip test and DFM screen were not run on a final board.

## Route attempt, 2026-12-16 (this pass)
Goal: route and pass DRC at 110 × 46, 4 layers. **Not reached.** Numbers are from vcad a5205cb, run on 3 signal layers (F / In2 / B) with In1 as the GND plane:

| run | result |
|---|---|
| greedy placement, `--fast` (baseline) | 73.2% |
| J20 moved off the MCU's back | 73.0% |
| J20 moved + shield frame SH1 removed | 72.6% |
| PD block (25 DNP parts) deleted | 72.9% |
| **150 × 46, 0.9 mm part gap (upper bound)** | **83.1%** |
| 110 × 46 full effort, previous pass | 80.7%, 95 nets open |
| 110 × 46 full effort, this pass (new parts placed) | 78.1%, 101 nets open (557 s) |

What this shows:
- Moving one anchor or deleting the PD block changes nothing; every result is within ±0.5 point of 73%.
- Even on a 150 mm board with spacing between parts, a greedy pass stops at 83%.
- So the limit is the router's completion rate on this netlist, not this placement. v0.2 needed `close_unconnected.py` and `astar_fix.py` to close its last nets at 150 mm on 6 layers.
- A full hand placement of the MCU, USB and servo cluster was not done. The single-anchor runs showed no gain from local moves, so I stopped there instead of grinding.

**Pours (S3):** `--explain-pours` gives outlines to only 2 of 7 high-current nets (VIN_S, BRK_R). VIN, VIN_IN, VBUS, PD_VBUS and +5V get no pour, so `hc_strip` would fail on any route from this flow. The 48 V copper has to be drawn as explicit region pours on the left half (the torc pour pattern) before signals route.

**Next steps, in order:**
1. Draw the 48 V region pours explicitly.
2. Adapt the v0.2 closers (`close_unconnected.py`, `astar_fix.py`) from 6 layers (F/In2/In4/B) to F/In2/B.
3. Pin-swap plain GPIOs with v0.2's `pin_swap.py`. The ratsnest crosses U10 diagonally.
4. Route at full effort, then run the closers, DRC, `hc_strip` and DFM.
5. If 110 still won't close, it is Cam's call (decisions.md "Size target"): 6 layers at 110, or two outlines (110 LV/kywy, 150 HV).

**2 oz outer copper:** `place/stackup_2oz.py` writes a 4L 1.6 mm stackup block (F/B 0.070, In1/In2 0.035, ENIG). vcad writes none. The block survives a KiCad load and save. Run it on any routed board before DRC, DFM and `hc_strip`. The dielectrics are nominal, not a fab quote.

**DRC on a fast board** (no exclusions, with parity), for scale:
- 392 unconnected and 199 dangling vias, both routing.
- 43 silk violations (22 overlap, 20 over copper, 1 edge), the same as the placed board. These need a silk pass whatever the route.
- 1 clearance, 1 sliver and 3 lib_footprint_issues.

## Closed this pass (schematic; build.sh: ERC 0 errors / 8 warnings, netcheck clean, 313 parts)
- **SN6505 bus-powered +5V > 5.5 V:** U31 ADP7142AUJZ-5.0 LDO (DNP) plus C93 now sit between ISO5V_RAW and D18. The path can put at most 5.0 V − Vf on +5V. The ADP7142 pin map is taken from the KiCad symbol and still needs checking against ADI's datasheet.
- **Second PD blocking element:** Q8 (DNP, LFPAK56 100 V) is the EPR blocking NFET on TPD4S480 EPR_BLK_G (pin 17), on a new receptacle-side net PD_VBUS_C. The path is now Q8 → LM74700/Q6 → VIN. Q8's orientation and gate reference against the SLVSH00 application figure are open.
- **Ethernet:** decided and documented in OPEN.md. The J13 pigtail has magnetics at its far end. The hat link is capacitor-coupled, with the series caps on the hat side, so nerv doesn't change. Bench-verify.
- **Footprints vs datasheets** (full report: `place/landcheck.md`):
  - U1 TPS48111 DGX: **matches** SLUSEE5E p.48.
  - U27 ISOUSB211 DP0028A: row pitch was 9.4 mm; **fixed to 9.3 mm** in gen_lib.py (SLLSFC5D p.40).
  - U22 TPS26750, U21 TPD4S480, U29 TPS16630: the stock KiCad lands **mismatch** the TI drawings by 0.05–0.18 mm. The corrected pad tables are in landcheck.md; the footprints are not regenerated yet (U21 and U22 are DNP).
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
