# kore v0: can D0 be untangled between the chips? (paper check, 2026-12-22)

> **Made with a wrong memory footprint (rows 0.65 mm apart, the chip has 0.7).** The D0 result has to be redone, see [FOOTPRINTS.md](FOOTPRINTS.md).

**Answer: not as kore is laid out now. No swaps are allowed, and I found no complete route.** The best result on kore's three signal layers was 64 of 74 nets, with the 2 mm gap between the ball fields. A wider gap or a fourth signal layer helps, but neither one alone gave a full route. This is a limited search, not proof that no route exists.

## What may be swapped: nothing
| signals | Rockchip, RK3588 | JEDEC (JESD209-5) |
|---|---|---|
| DQ within a byte | **not allowed** | not read: the standard is paywalled |
| CA | **not allowed** | not read |
| whole bytes, DMI, RDQS, WCK, CK, CS | not named one by one; pins must be "assigned as in the reference diagram" | not read |

- **Source:** RK3588 Hardware Design Guide V1.0 (2022-01-06), DDR section, printed page 17: for LPDDR4/4x/LPDDR5, "DQ，CA 顺序全部不支持对调，必须按参考图上分配" (no DQ or CA order may be swapped; assign them as in the reference diagram). I read a [mirror copy](https://dl.xkwy2018.com/downloads/RK3588/01_Official%20Release/01_Common%20Document/RK3588%20Hardware%20Design%20Guide-V1.0.pdf), not one from Rockchip.
- **Firmware:** Rockchip's [DDR tool guide](https://github.com/rockchip-linux/rkbin/blob/master/tools/ddrbin_tool_user_guide.txt) describes DQ, CA and byte swap settings, but its support table marks "template info", which holds them, as unsupported on RK3588.
- Other makers do allow swaps inside a byte. That doesn't help here. Only Rockchip's support engineers could change this answer.

## Routing results
Each net runs from its real SoC ball to its real DRAM ball, with staggered microvias to In2, through vias to In5 (and In8), and the power vias from `ESCAPE.md` held in place. Same tool version and 60 rounds each:

| case | D0 nets routed | copper needed to match lengths (routed nets only) |
|---|---|---|
| **kore now: 3 signal layers, no swaps** | **64 of 74** | 502 mm |
| 4 signal layers (adds In8) | 70 of 74 | 545 mm |
| gap 2 mm wider | 66 of 74 | 314 mm |
| gap 4 mm wider | stopped at 65 of 74 after 40 rounds | – |
| swaps inside each byte (not allowed) | 68 of 74 | 722 mm |

- **Order isn't the only limit.** Even free swaps inside each byte don't give a full route. Nets collide under the DRAM about as often as in the gap.
- **KiCad 10.0.9 check** of the first two rows: 0 faults on signal copper. The errors left are through vias hitting bottom capacitors, as in `ESCAPE.md`. The other rows were checked only by the tool.
- Tuning the search changes the count by a few nets, so don't read much into small differences.

## Length matching
Rockchip's LPDDR5 limits (same guide, table 3-7, printed page 228): DQ and DM within 25 mil (0.64 mm) of RDQS and WCK in the same byte; CA within 40 mil (1.02 mm) of CK; pairs within 5 mil; RDQS and WCK within 200 mil of CK; gaps between DQ tracks at least twice the track width.

| group | straight ball to ball | spread in the 64-net route |
|---|---|---|
| A byte 0 | 5.3–9.5 mm | 16.2 mm |
| A byte 1 | 9.4–14.7 mm | 10.3 mm |
| A CA, CS, CK | 9.1–13.9 mm | 4.7 mm |
| B byte 0 | 9.7–16.2 mm | 14.1 mm |
| B byte 1 | 5.0–8.0 mm | 13.2 mm |
| B CA, CS, CK | 4.9–15.5 mm | 11.8 mm |

- **The balls alone need about 220 mm of added track,** even with perfectly straight routes (a little less after the tolerances).
- **It doesn't fit in 2 mm.** At 0.27 mm pitch, the 502 mm above needs about 135 mm² of serpentine. Three layers of the gap have about 50 mm² left once the 74 nets cross it [E].
- **Rough gap needed for matching alone [E]:** about 6 mm with three signal layers, or 4 mm with four. That assumes serpentines fill the space completely, so treat it as a minimum for routes like these.
- Package lengths inside the SoC and DRAM aren't included. I don't have them.

## What to try next
1. **Start from Rockchip's own layout.** The guide says its LPDDR5 template is a 10-layer HDI board and strongly recommends using it. It also shows 10-layer stackups with one and with two laser steps; two steps is what `ESCAPE.md` needs. Copying the template's DRAM position and escape is likely a better bet than tuning ours. I haven't found the template files.
2. If that isn't available, move DRAM0 further out and add In8 for DDR, then rerun this check. That needs new placement: the plate holes fix where the DRAMs can go.
3. Don't rework the fanout or move capacitors before one of these gives a full route.

## Rerun
```bash
cargo build --release --manifest-path tools/order-check/Cargo.toml
GROW=1.08 tools/order-check/target/release/order-check <board>.kicad_pcb escape.loon none 0 3 60 out.csv out.loon
# arguments: swaps (none|byte), extra gap in mm, signal layers, rounds. escape.loon comes from tools/stagger-escape.
# then tools/stagger-escape/check.sh kore.loon out.loon <dir> for the KiCad check
```
