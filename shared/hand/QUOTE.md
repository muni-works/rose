# gryp D prototype: what to quote (2026-12-17)

Status: **no real quotes yet.** Cost figures below are estimates from numbers3.txt, not vendor prices. Nothing uploaded, ordered or paid.
- SendCutSend has no API. Its page takes files only by drag-drop or a file picker, and the browser pane here can't set a file input, so Cam has to drop the files himself (the repo note in lymb-mini V10.9.md already says "SCS has no API (Cam uploads)").
- The rmfg quoting MCP is not connected in this session. Connect it and I can quote the printed parts and the tube at q1 / q10.

## 1. SendCutSend: laser parts (two drops, both under the 10-file limit)

Drop the whole folder; set material, thickness and finish per file name. Qty = 1 set (prototype); price q10 too.

| file | material, thickness | finish | qty / gripper | services |
|---|---|---|---|---|
| `../../full/hand/laser/plate_bottom_3.175mm_6061.dxf` | 6061-T6, .125" | black anodize | 1 | tap per BOM |
| `../../full/hand/laser/plate_motor_3.175mm_6061.dxf` | 6061-T6, .125" | black anodize | 1 | tap per BOM |
| `../../full/hand/laser/plate_top_3.175mm_6061.dxf` | 6061-T6, .125" | black anodize | 1 | tap, countersink per BOM |
| `../../full/hand/laser/spine_3.175mm_6061.dxf` | 6061-T6, .125" | black anodize | 2 | countersink per BOM |
| `../../full/hand/laser/blade_3.175mm_6061.dxf` | 6061-T6, .125" | black anodize | 2 | tap per BOM |
| `../../full/hand/laser/carrier_6.350mm_6061.dxf` | 6061-T6, .250" | black anodize | 2 | countersink, tap per BOM |
| `../../full/hand/laser/deck_ring_1.600mm_6061.dxf` | 6061-T6, .063" | black anodize | 1 | |
| `../../mini/hand/laser/plate_bottom_2.032mm_6061.dxf` | 6061-T6, .080" | black anodize | 1 | tap per BOM |
| `../../mini/hand/laser/plate_motor_2.032mm_6061.dxf` | 6061-T6, .080" | black anodize | 1 | tap per BOM |
| `../../mini/hand/laser/plate_top_2.032mm_6061.dxf` | 6061-T6, .080" | black anodize | 1 | tap, countersink per BOM |
| `../../mini/hand/laser/spine_2.032mm_5052.dxf` | 5052-H32, .080" | black anodize | 2 | 1 bend (90°, see DFM.md); foot hole drilled after bending |
| `../../mini/hand/laser/blade_3.175mm_6061.dxf` | 6061-T6, .125" | black anodize | 2 | tap per BOM |
| `../../mini/hand/laser/carrier_4.750mm_6061.dxf` | 6061-T6, .190" | black anodize | 2 | countersink, tap per BOM |

Estimate (numbers3, est): laser + anodize about $55–75 per gryp, $45–60 per gryp mini at q1.

## 2. Printed parts (rmfg or any MJF shop)

`../../full/hand/print/*.stl` and `../../mini/hand/print/*.stl`: shell halves and jaws in PA12 MJF, dyed black; pads in TPU 95A (MJF or FDM). Est: gryp $44 (shell 30 + jaws/pads 14), mini $36 at q1.

## 3. Bought parts and secondary ops

Per `<size>/BOM.md`: EduLite 05 ($82, reseller page Oct 20; sheet ¥299), m1 6061 racks (cut, end-tap, hard anodize), m1 steel pinion 20T / 16T, Ø8 shaft, 688ZZ, POM-C bars (machined), turned hub, 4 standoffs, 2.5" x 0.049" 6061 tube cut to 27 mm (gryp; SCS won't finish tube: rmfg can cut and anodize/powder coat), gap pads, fasteners, Loctite. Est: EduLite 82 + drive train ~35 + hardware ~10.

## Totals (est, numbers3.txt, incl. the chuk tool half)

| | q1 | q10 |
|---|---|---|
| gryp | $275 | $170 |
| gryp mini | $224 | $142 |

## Open before ordering

- chuk tool plate holes for gryp D: asked the gryp-nub session to add them in gen_chuk.py (pattern in BOM.md "chuk tool plate").
- chuk ring + adapter finish: black anodized (Cam, 2026-12-17). Add it to the chuk parts order.
- unconfirmed shop data in DFM.md: SCS bend data for 5052, tap-drill sizes, MJF wall rules.
