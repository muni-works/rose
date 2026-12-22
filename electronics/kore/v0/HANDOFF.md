# kore v0 routing handoff (2026-12-18)

Branch `claude/kore-v0-8e0d1a` is merged to main (#25). Updated 2026-12-22 for the vcad-main reroute; see "DRC" below.

## Regenerate the board
```bash
cd electronics/kore/v0
./build.sh          # gen_kore.py -> kore.loon (OVERWRITES the whole loon)
python3 place.py    # placement block (decaps under BGAs: decap_plan)
python3 fanout.py   # ball vias, rail regions, web links, decap vias
```
Always run place.py then fanout.py after build.sh.

## Route DDR
Two binaries:
- **Old local one:** `~/Developer/vcad/.frog/worktrees/tang-expr-bump/target/release/vcad`. Its escape covers ALL signal nets, so non-DDR stubs block the DDR. Don't use it for DDR.
- **Current one, on mew:** `mew:~/fanout/target-main/release/vcad`, built from vcad main at 510680c3d (`~/fanout/vcad-main` worktree, `CARGO_TARGET_DIR=~/fanout/target-main cargo build --release --bin vcad`). Main has the BGA fanout (#1299) and the escape field-flow weighting (#1316, squash 800e9b0d1). The field-flow fix landed through #1316, not the `claude/router-regime-pr` branch (draft #1313, not needed). The older `~/fanout/target/release/vcad` (sweet-cannon 22c1d86b6) and `~/fanout/vcad-lg` (5f7ef373d) are pre-fix.
  - `--only` also limits `--escape` to those nets, and `--fanout fanout.json` lays the ball fanout from a spec.
  - Inputs and launch: `~/fanout/run_main_bench.sh` on mew. It routes `kore_lean.nofan.loon` (the committed kore.loon minus the 2918 fanout.py lines) with `fanout.json` in `~/fanout/boards/kore/electronics/kore/v0/`.

Flags:
```
VCAD_KICAD_SYMBOLS=$PWD/lib VCAD_KICAD_FOOTPRINTS=$PWD vcad route \
  --microvia 0.25,0.10 --escape "F.Cu,In2.Cu,In5.Cu,In8.Cu" \
  --only <every DRAM signal net> [--fast] [--fanout fanout.json] kore.loon out.kicad_pcb
```
- **Net list:** every non-power, non-GND net on U_DRAM0/1 (151 nets). In zsh, expand the `--only` list with `${=ONLY}`.
- **Rust-fanout runs:** strip the fanout.py ball-via block from the loon first, but keep the B.Cu decap vias and traces. vcad-fanout's copies are `kore_ae.nofan.loon` in its scratchpad.

Renders: `kicad-cli pcb export svg -l "F.Cu,In2.Cu,In5.Cu,Edge.Cuts" --mode-single --fit-page-to-board --exclude-drawing-sheet`, then the same for `In8.Cu,B.Cu`, then `rsvg-convert -w 1600 -b white` and `magick -append`. For 3D, clear `~/Library/Caches/kicad/9.0/3d` first.

## Results so far (footage/runs.csv)
| run | placement | binary | routed | SoC balls unescaped |
|---|---|---|---|---|
| ddr-full-2 | edge decaps | old | 10.8% | 121 |
| ddr-fast-3-decap | decaps under BGAs | old | 12.8% | 122 |
| ddr-full-4-rs | edge decaps | Rust, DDR-only escape | **16.2%** (fast 13.5%) | 0 |
| ddr-fast-5-rs-decap | ae3f5cb decaps | Rust | 10.8% | 25 (In8 took 5, was 27) |

## DRC (2026-12-22)
`drc.rpt` at a78d5ba says 2419 violations, against 233 in the report before it. The field-flow fix didn't cause that jump. The two reports checked different boards under different rules:
- **233** came from the committed `kore.kicad_pcb`, which is an export from before the fanout (2 vias, 3 zones), checked with kore.kicad_pro rules (edge 0.3).
- **2419** came from a routed vcad output. `fanout.json` adds 1330 vias at 0.25/0.10 and 1158 pour rects as zones. That run had no project file, so KiCad used its default rules: via 0.5, hole 0.3, edge 0.5.
- **Same inputs, same rules:** kicad-cli 9.0.3 (docker `kicad/kicad:9.0.3`, `--severity-all`) with each run's own kicad_pro. Inputs are the same lean loon, `fanout.json` and flags.

| board | DRC total | zones_intersect | clearance + shorting + crossing | routed |
|---|---|---|---|---|
| D0 pre-fix (5f7ef373d) | 2391 | 1062 | 28 | 37.8% |
| D0 main (510680c3d) | 2385 | 1062 | 32 | 28.4% |
| D1 pre-fix (5f7ef373d) | 2388 | 1062 | 34 | 21.6% |
| D1 main (510680c3d) | 2387 | 1062 | 33 | 23.0% |

- **The 199s are KiCad's per-type report cap, not counts.** `via_diameter`, `drill_out_of_range`, `annular_width` and `via_dangling` all stop at 199, but the board has 1330 vias at 0.25/0.10. KiCad treats these as blind (for example In7–B.Cu) and checks them against `min_via_diameter` 0.4 and `min_through_hole_diameter` 0.2. Fix: give kore.kicad_pro rules for these vias, or a netclass or custom rule. `copper_edge_clearance` and `lib_footprint_issues` hit the cap too. `unconnected_items` is 499 on every board, which also looks capped.
- **zones_intersect 1062:** the In3/In6 rail pour rects come out as separate zones with the same priority. They need merging or distinct priorities.
- **The committed `drc.rpt` (a78d5ba) is not comparable** with older reports. Rerun it with the kicad_pro next to the board.

The ~3290 "trimmed leaf copper" traces are escape stubs of nets that never routed, not lost routing.

## Via-move state (3a5ef3b)
- **Why:** every back-side decap via (B.Cu to In7 for GND, B.Cu to In3/In6 for power) crosses In8, an escape layer, which is what dropped ddr-fast-5.
- **What fanout.py does now:** under a BGA, each cap via moves to the nearest same-net ball position within 2.0 mm, with a 0.15 mm B.Cu stub from the pad. The stub must clear foreign back pads by 0.45 mm. Caps can share a ball via.
- **Result:** 201 caps use a ball position and 153 are still in the pad. Of 314 back vias, 253 are inside BGA outlines.
- **Not measured yet:** a rerun was requested from vcad-fanout (output `render/ddr_routed_decap2_rs.png`); its result hadn't arrived at handoff.
- **Not checked:** the stub clearance check is approximate, and DRC hasn't been run.

## Open ideas
- Lower the 0.45 mm stub clearance, or route stubs as L shapes, to move more of the 153 in-pad vias onto balls.
- Teach the Rust fanout spec to plan decap vias (it can't yet).
- Drop In8 from `--escape` under the SoC, or give the bottom caps through-in-pad only outside the field.
- **Placement:** the Jetson bracket keepout (6 mm bar under the SoC, arms under both DRAMs) limits under-field room. 0201 decaps are a median 2.75 mm from a same-rail ball, 0402s 7 mm, bulk 11 mm. Verify whether that keepout really applies to kore.
- **In3 power splits:** VDDQ is in 31 pieces and the CPU and GPU cores are split too.
- **Still to do:** DRC per pass, length/skew once DDR routes, a stackup render.

## Uncommitted / elsewhere
- **rose:** nothing is uncommitted.
- **mew only:** the Rust vcad builds and the route outputs `~/fanout/boards/kore/electronics/kore/v0/ddr_lean_d{0,1}{,_main}.{kicad_pcb,log}`. DRC reports are in `/tmp/kore-drc/` (temporary).
- **vcad-fanout's scratchpad:** ddr_rs / ddr_decap boards and logs.
- **My scratchpad** (`/private/tmp/claude-501/s/378573558582/scratchpad/`): ddr3.kicad_pcb and kore_decap.kicad_pcb, all reproducible.

## Finding (parent session, 2026-12-18): placement, not escape
Every run sticks at 16/148 regardless of escape/decap/In8. Failure log for ddr-fast-6: all of channel D1's SoC balls
(D1C_*, D1D_*) sit at x≈24–38, y≈9–14 (SoC top-left), but U_DRAM1 is at x≈47–58 (right of SoC). D0's SoC balls are at
x≈24–28 (SoC left edge) next to U_DRAM0 — those are also blocked, by D1 escapes crossing them and by power vias.
Fix is placement: rotate the SoC / move DRAM1 so each DRAM faces its own ball edge.
