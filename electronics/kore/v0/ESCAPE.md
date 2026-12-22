# kore v0: DDR escape without deep blind vias (paper check, 2026-12-22)

> **Made with a wrong memory footprint (rows 0.65 mm apart, the chip has 0.7).** The result at DRAM0 has to be redone, see [FOOTPRINTS.md](FOOTPRINTS.md). The processor's footprint is right.

**Result: all 74 D0 signals can leave both the SoC and DRAM0 using only staggered single-layer microvias and normal through vias.** No stacked microvias are needed to escape. This doesn't show that the channel can be routed: see "Not checked".

**Rule** (coordinator, 2026-12-22, for now): every blind via crosses one dielectric. Use staggered microvias plus through vias. Consider stacked microvias only if a routing run proves this can't work, and then with a fab price.

## How each ball gets out
| ball | path | D0 signals |
|---|---|---|
| outer signals | F.Cu track straight out | 19 |
| most signals | microvia F–In1 in the pad, 0.09 mm In1 dog-bone, microvia In1–In2 between four balls, In2 track | 46 |
| the rest | F.Cu dog-bone, 0.40/0.20 through via, In5 track | 9 |
| power | F.Cu dog-bone to a shared 0.40/0.20 through via | – |
| GND | microvia F–In1 in the pad | – |

- **Microvias:** 0.25 pad, 0.10 hole. The two holes of a staggered pair are 0.46 mm apart at the SoC and 0.52 mm at the DRAM, centre to centre.
- **Tracks and gaps:** 0.09 mm.
- **Through vias:** 88 for power (58 at DRAM0, 30 in the SoC window) and 18 for signals (9 at each chip).

## What makes it work
1. **The DRAM is the tight end.** The SoC side alone gets all 74 out on F.Cu and In2.
2. **Put the DRAM's vias in every other gap between ball rows.** That leaves 1.3 mm lanes, each wide enough for four In2 tracks. With vias in every row, only 43 of 74 nets got out.
3. **Give signals their via spots before power.** Power balls can share a via or join a same-net neighbour on F.Cu; signals can't.
4. **Use In5 as the third signal layer.** With F.Cu and In2 only, this tool gets 70 of 74 (an earlier version got 72, but left 11 power balls without a via). That is a search result, not proof that two layers can't do it.

## KiCad check
KiCad 10.0.9, zones refilled, project rules, on a copy with only this escape copper:
- **Signals:** 0 faults. All 148 track ends (74 nets × 2 chips) reach the exit side.
- **Ground:** every GND microvia in the window reaches the In1 plane, and the plane stays in one piece.
- **Bottom capacitors:** 43 errors (17 shorts, 8 clearance, 18 hole clearance), all of them a new through via against a bottom capacitor pad. 23 capacitors have to move: C130 C132 C164 C166 C182 C189 C194 C195 C196 C197 C208 C212 C213 C215 C275 C302 C303 C306 C310 C314 C317 C319 C320.
- **One power ball has no via:** VCC_1V8_S3 at DRAM0 (22.00, 25.39). It is on the outer column, so its via can sit just outside the ball field.
- vcad's export labels the In1–In2 microvias "blind", so KiCad gives them the through-via limits. `check.sh` relabels them in the copy.

## Cost of the change
- **Two laser layers on top** (F–In1, In1–In2). `STACKUP.md` assumed one at most. Fabs usually want the bottom to match. No fab has confirmed the stackup or the stagger distance, and there is no price yet.
- **All 670 deep blind vias go:** 357 from the top (ball fanout and routing) and 313 from the bottom (capacitors). On the bottom, GND pads can use a staggered B–In8–In7 pair; power pads have to share the through vias.

## Not checked
- **Byte order between the chips.** The escape puts each net on the same layer at both ends, but not in the same order. Checked since: no full route found with the present 2 mm gap (64 of 74 nets). See `ORDER.md`.
- Length match, impedance, and the return path under the In1 dog-bones.
- Current per power via, and the voltage drop.
- D1, whose SoC balls share the top-left corner with D0, and the rest of the SoC's power balls.

## Rerun
```bash
cargo build --release --manifest-path tools/stagger-escape/Cargo.toml
tools/stagger-escape/target/release/stagger-escape <board>.kicad_pcb 200 both escape.loon   # a vcad export of the current kore.loon
tools/stagger-escape/check.sh kore.loon escape.loon /tmp/escape-check                      # needs VCAD, docker, jq
```
The search uses fixed seeds and a fixed number of tries, so machine load doesn't change the result. The committed `kore.kicad_pcb` has an older capacitor placement; on it the split is 19 / 47 / 8, also 74 of 74. For `check.sh`, give a `kore.loon` whose fanout block is the only DDR copper.
