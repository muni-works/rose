# kore v0 routing handoff (2026-12-18)

> **Made with a wrong memory footprint (rows 0.65 mm apart, the chip has 0.7).** The routed percentages compare routers with each other, they aren't kore's result, see [FOOTPRINTS.md](FOOTPRINTS.md).

Branch `claude/kore-v0-8e0d1a` is merged to main (#25). Updated 2026-12-22 for the vcad-main reroute; see "DRC" below.

## Regenerate the board
```bash
cd electronics/kore/v0
./build.sh          # gen_kore.py -> kore.loon (OVERWRITES the whole loon)
python3 place.py    # placement block (decaps under BGAs: decap_plan)
python3 fanout.py   # ball vias, rail regions, web links, decap vias
cargo run --release --manifest-path tools/decap-vias/Cargo.toml -- kore.loon <board>.kicad_pcb --write   # fix decap vias; board = any vcad export of this placement
```
Always run place.py, fanout.py and then decap-vias after build.sh. fanout.py on its own puts power shorts back into the Loon.

## Route DDR
Two binaries:
- **Old local one:** `~/Developer/vcad/.frog/worktrees/tang-expr-bump/target/release/vcad`. Its escape covers ALL signal nets, so non-DDR stubs block the DDR. Don't use it for DDR.
- **Current one, on mew:** `mew:~/fanout/main-builds/vcad-510680c3`, a read-only build of vcad main at 510680c3d. Don't use `~/fanout/target-main`: other builds have overwritten it. Main has the BGA fanout (#1299) and the escape field-flow weighting (#1316, squash 800e9b0d1). Main does **not** have paired escape (a net leaves the SoC and the DRAM on the same layer). That is in vcad#1313 (`claude/router-regime-pr`), and kore needs it: see "D0 drop" below. An earlier version of this file wrongly said #1313 was not needed. The older `~/fanout/target/release/vcad` (sweet-cannon 22c1d86b6) and `~/fanout/vcad-lg` (5f7ef373d) are pre-fix.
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

## D0 drop on vcad main (2026-12-22)
Full lean D0 route, same inputs and flags:

| build | routed | unrouted nets |
|---|---|---|
| Dec 18 binary, probably 5f7ef373d, Dec 18 | 37.8% | 56 |
| same binary, Dec 22 on a loaded machine | 31.1% | 60 |
| main 510680c3d (two runs, same result) | 28.4% | 60 |
| main 510680c3d + paired escape (2226c96e) only | 35.1% | 57 |

**These numbers depend on machine load.** By default the router stops rip-up passes on a wall clock, and every run above was cut short by it. So 37.8 to 28.4 is not a safe before/after, and the 2.7 points between 35.1 and 37.8 may be nothing.

`VCAD_ROUTE_NO_DEADLINES=1` doesn't fully fix that yet. Later rounds still get 25% of round 0's time as a search budget, and a later round won both runs below. They had different budgets, so **don't compare them with each other either**. Same old input Loon (before the decap fix), 24 threads, busy machine:

| build, NO_DEADLINES | routed | unrouted nets | winning round | later-round budget | faults between DDR signal nets (KiCad 10.0.9) |
|---|---|---|---|---|---|
| main 510680c3d | 28.4% | 62 | 4 | 68 s | 0 |
| main 510680c3d + paired escape | 36.5% | 57 | 3 | 144 s | 6: 2 shorts, 2 crossings, 2 clearance, all on In2 |

The 36.5% includes those six faults, so not all of it is legal routing. The Dec 18 binary was not rerun. The vcad manager will say when the load fix is on vcad main; repeat the comparison then, with `mew:~/fanout/kore-d0-repro/repro-det.sh`, one run at a time. Check shorts and crossings in KiCad as well as the routed %.

What is certain: vcad main never got the paired-escape commit, so the SoC and DRAM fields pick layers separately (the first second of the log shows it). It probably explains a real part of the drop. Don't judge builds on `--fast`; it ranks them the other way round.

## DRC (2026-12-22)
Always run DRC with `kore.kicad_pro` and `kore.kicad_dru` beside the board, under the same base name. The old 2419 report was run without them, so KiCad used its defaults.

| report | board | violations |
|---|---|---|
| `drc.rpt` | committed `kore.kicad_pcb` (before the fanout) | 430 (199 are missing footprint libraries in the docker image) |
| `drc_routed_d0.rpt` | lean D0 `--fast` route, main 510680c3d + vcad#1330, before the decap fix | 1308 (2370 without #1330) |

Both use kicad-cli 9.0.3 with `--severity-all`. Any 199, and the 499 unconnected, is KiCad's report cap and not a count.

- **Zone overlaps, 1062 to 0:** needs vcad#1330 (open), which merges the pour rects when it writes the KiCad file. The Loon rects don't change.
- **Microvias, fixed:** 627 single-layer microvias (0.25/0.10) failed the 0.40/0.20 through-via rule. `kore.kicad_dru` gives them their own limits.
- **Deep blind vias, fanout to be reworked:** 670 vias at 0.25/0.10 cross 2, 3, 5 or 6 dielectrics (242 / 191 / 8 / 229). A single 0.10 hole that deep is not a normal laser via, and STACKUP.md assumes through-vias plus at most one laser layer. They stay as errors until the fanout is reworked: staggered single-layer microvias plus through vias (coordinator, 2026-12-22). On paper all 74 D0 signals escape that way; see `ESCAPE.md`. But no full route between the chips has been found yet (64 of 74 nets), so don't start the rework; see `ORDER.md`.
- **Power shorts, fixed in `kore.loon`:** fanout.py's decap copper had six power shorts or crossings (GND to VDDQ_DDR_S0, VDD_CPU_BIG1_S0 and VDD_CPU_LIT_S0; VDD_NPU_S0 to VDDQ_DDR_S0) plus tight clearances. It measured to pad centres only and never compared stubs or vias with each other. `tools/decap-vias` moved 16 of the 354 decap pins. KiCad 10.0.9, zones refilled: 0 `shorting_items` and 0 `tracks_crossing`, on the full Loon and on a D0 `--fast` route.
- **Clearance errors, 14, from vcad:** the router adds 0.09 mm B.Cu stubs from ball vias that never reach B.Cu, too close to a cap's other pad. None of them is in the Loon. Reported to vcad.
- **D0 signal faults on In2, from vcad:** which ones appear depends on the route. The paired-escape run above has D0B_DQ14 shorted to D0B_DQ12 and D0B_WCK1_c, plus D0A_DQ15 x D0A_DQ10 and D0B_CK_t x D0B_CS1 crossings. The main run has none, but that doesn't clear the bug. vcad#1341 is the DQ14 fix; whether it covers the crossings is not confirmed.

### KiCad 10.0.9 baseline (zones filled)
These counts are from before the decap fix.
Fleet decision: check with kicad-cli 10.0.9 and `--refill-zones`, on copies only. Don't commit a board saved by 10; 9.0.3 can't open it.

| board | violations | isolated_copper | via_dangling |
|---|---|---|---|
| committed `kore.kicad_pcb` | 449 | 0 | 0 |
| lean D0 full route, main 510680c3d | 1596 | 199 (cap) | 49 |
| lean D0 `--fast` route with vcad#1330 | 1228 | 34 | 63 |

The 34 isolated islands (1385 mm²):
- **18 islands, 1341 mm², unfinished routing.** Parts on the same rail sit over them (regulators, inductors, bulk caps), but no via reaches them: these runs route only D0 signals, and the fanout drops power vias only at the SoC and DRAMs. Both VCC_SYSIN pieces on In6 are in this group.
- **16 islands, 44 mm², vcad's pours.** No pad of their net is over them, so nothing will ever connect them. vcad's rail generator emits leftover patches without checking for a pad. Reported to vcad.
- **A real board problem underneath:** nine rails share In3 and don't fit as whole planes. After filling, VDDQ is in 18 pieces, VDD_CPU_BIG0 in 16 and VDD_LOGIC in 14. For VDD_CPU_BIG0, the 77 mm² piece under its bulk caps (C86-C89) is separate from the copper at the SoC. Power vias alone won't join them; it needs a different layer split or placement.

**Facts that live only downstream, not in Loon:** the microvia limits (`kore.kicad_dru`; Loon's `EcadRules` has no microvia rule), the fanout spec (`fanout.json` on mew), and the routed DDR copper (board files on mew). `kore.loon` itself is generated by gen_kore.py, place.py and fanout.py.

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
- **mew only:** the Rust vcad builds and the route outputs `~/fanout/boards/kore/electronics/kore/v0/ddr_lean_d{0,1}{,_main}.{kicad_pcb,log}`.
- **vcad-fanout's scratchpad:** ddr_rs / ddr_decap boards and logs.
- **My scratchpad** (`/private/tmp/claude-501/s/378573558582/scratchpad/`): ddr3.kicad_pcb and kore_decap.kicad_pcb, all reproducible.

## Finding (parent session, 2026-12-18): placement, not escape
Every run sticks at 16/148 regardless of escape/decap/In8. Failure log for ddr-fast-6: all of channel D1's SoC balls
(D1C_*, D1D_*) sit at x≈24–38, y≈9–14 (SoC top-left), but U_DRAM1 is at x≈47–58 (right of SoC). D0's SoC balls are at
x≈24–28 (SoC left edge) next to U_DRAM0 — those are also blocked, by D1 escapes crossing them and by power vias.
Fix is placement: rotate the SoC / move DRAM1 so each DRAM faces its own ball edge.
