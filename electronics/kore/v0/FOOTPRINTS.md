# kore's own footprints against the makers' drawings

Checked 2026-12-22, seen from the top, x to the right, y down, in mm. On paper only, nothing measured on a real part, nothing redrawn. **Three of five fail. Do not order.**

| Footprint | Result |
|---|---|
| U4, TPS25947 (RPW0010A) | **fails:** shorts IN to OUT, see [OPEN.md](OPEN.md) item 11 |
| **Memory, LPDDR5 315 balls** | **fails:** rows 0.65 apart, the chip has 0.7 |
| **Module edge, SO-DIMM 260** | **fails:** gap at the key 1 mm too small, every finger misses its contact |
| Processor, RK3588 | matches |
| Regulators, RK860 | matches |

Rerun: `node electronics/kore/v0/tools/footprint-drawings/check.ts` (exit code 1 as long as one of the last four fails). The other footprints come from KiCad's library.

**Second person:** audit compared the RK3588 and the RK860 with Rockchip's pages on 2026-12-22. Position, ball numbers and pin 1 mark fit. The records are the two `.land.json` files in `kore.pretty`. They say "not compared" for the pad size, so `lands.ts` reports both as **not checked** and blocks until the board house gives a pad size. The other three get a record after they are redrawn.

## Memory: fails
Source: Micron, package code DS, 12.4 x 15.0 mm. [Y52Q sheet, fig. 11](https://mm.digikey.com/Volume0/opasdata/d220001/medias/docus/8885/315b-441b-561b-y52q-sdp-ddp-lpddr5x.pdf), and the same numbers in the [sheet that lists MT62F2G32D4DS-020 A.T:D](https://www.farnell.com/datasheets/4796119.pdf). Ours is the WT:D version of that part, whose own sheet I haven't found.

| | Ours | Micron | |
|---|---|---|---|
| Between columns | 0.8 | 0.8 (11.2 over 14) | right |
| **Between rows** | **0.65** | **0.7 (14.0 over 20)** | **wrong** |
| A1 | -5.6, -6.5 | -5.6, -7.0 | 0.5 off |
| A15 | 5.6, -6.5 | 5.6, -7.0 | 0.5 off |
| L8, middle | 0, 0 | 0, 0 | right |
| AA1 | -5.6, 6.5 | -5.6, 7.0 | 0.5 off |
| AA15 | 5.6, 6.5 | 5.6, 7.0 | 0.5 off |
| Pad / ball | 0.30 | ball 0.475, on 0.48 pads in the chip | no board pad given |

- **What it would do:** only row L fits. 90 of 315 balls miss their own pad, 120 touch a wrong one, 60 touch two pads (calculated with the nominal ball).
- **Right:** A1 corner, row letters (no I, O, Q, S, X, Z), direction, and all 315 ball names against Micron's top view (fig. 7).
- **Source of the mistake:** `py` in `lib/lpddr5_geometry.json` was an estimate, marked [E].
- **What hangs on it:** both memories, their escape, vias and all DDR routing. **The routing results so far (completion rates, D0, D1) were made with the wrong ball grid.** They compare routers with each other, but don't say how well kore can be routed.

## Module edge: fails
NVIDIA's public drawings ([Orin Nano](https://connecttech.com/ftp/pdf/nvidia_jetson_orin_datasheet.pdf), [Xavier NX](https://www.farnell.com/datasheets/3963983.pdf)) give no finger positions. JEDEC MO-310 isn't public. **So against a module drawing: not checked.** Compared instead with the socket the fingers have to meet: KiCad 10.0.9's 260-pin DDR4 socket, made from TE 2309407. nogn's socket footprint has the same contact positions.

From the middle of the 69.6 mm edge:

| Finger | Ours | Socket contact | Off | Lands on |
|---|---|---|---|---|
| 1 | -32.880 | -33.375 | +0.495 | contact 3 |
| 2 | -32.630 | -33.125 | +0.495 | contact 4 |
| 143 | 2.620 | 2.125 | +0.495 | none |
| 144 | 2.870 | 2.375 | +0.495 | none |
| 145 | 4.120 | 4.625 | -0.505 | none |
| 146 | 4.370 | 4.875 | -0.505 | none |
| 259 | 32.620 | 33.125 | -0.505 | contact 257 |
| 260 | 32.870 | 33.375 | -0.505 | contact 258 |

- **Cause:** 143 to 145 is 1.5 apart, the socket has 2.5. Fingers 1 to 142 land one contact too far right, 147 to 260 one too far left.
- **Cross-check:** the middle of the gap in the socket is 3.5 right of centre. The key slot in NVIDIA's top view is about 3.5 right of centre too (measured from the picture, not dimensioned).
- **Right:** pin 1 on the left seen from the top with the edge down, odd pins on top, even pins below and 0.25 further right, 0.5 pitch.
- **Not checked, no public drawing:** finger length 2.5 and width 0.3, distance to the edge, key slot and latch notches. The last two aren't in our outline at all.

## Processor: matches
Source: Rockchip RK3588 datasheet rev 1.1, fig. 2-2 (top), 2-3 (bottom), 2-5 (sizes), and Rockchip's pin-out table V1.0.

| | Ours | Rockchip |
|---|---|---|
| Grid, pitch, span | 34 x 34, 0.65, 21.45 | the same |
| A1 / A34 | -10.725, -10.725 / 10.725, -10.725 | the same |
| AP1 / AP34 | -10.725, 10.725 / 10.725, 10.725 | the same |
| V17, near the middle | -0.325, 0.325 | the same |
| Balls | 1088 | 1088, 68 places empty |
| Pad / ball | 0.30 | ball 0.31 to 0.41, no board pad found |

- **Empty places:** all 68 match Rockchip's ball map. They also match the drawing's bottom view, checked by script on the picture. Two of them (D6, F29) carry a marker there, not a ball.
- **Ball names:** all 1088 are the same ball. 24 differ only in the list of functions or in spelling, because our table comes from the datasheet.

## Regulators RK860: matches
Source: Rockchip RK860 datasheet rev 1.6, fig. 1-3 (top view) and 6-1.

| | Ours | Rockchip |
|---|---|---|
| Grid, pitch | 4 x 5, 0.4 | the same |
| A1 / A4 / E1 / E4 | -0.6, -0.8 / 0.6, -0.8 / -0.6, 0.8 / 0.6, 0.8 | the same |
| Body in the fab layer | 1.65 x 2.05 | 1.61 x 2.01 ± 0.025, harmless |
| Pad / ball | 0.20 | ball 0.265, no board pad given |

All 20 ball names match the top view.

## When kore resumes
1. New footprints for U4, memory and module edge. Module edge only from a drawing with dimensions.
2. Pin 1 mark for U4. The two big chips and the RK860 have one.
3. Pads for all three ball grids: ask the board house, no maker's figure found.
4. Check that every footprint from KiCad's library is the right one for its part, against the part's datasheet: eMMC, RK806 and the network chip first. So far only their pads are compared with KiCad's library. The parts list may change by then.
5. Then placement, the escape study, one routing run on the real geometry, and at U4 the tracks, pours at IN and OUT and thermal vias.
