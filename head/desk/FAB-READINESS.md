# skul: is it ready for fab? (2026-12-16)

**No, not as a shipping product.** The **devkit prototype** can be printed and built now from
off-the-shelf parts. The **shipping unit** waits on the NX hat, which is a spec, not a board yet.

## Prototype (Orin Nano Super devkit inside the v1.21 shell)

| part | state | file / source |
|---|---|---|
| face module (screen pocket, chin grille, stereo windows, **shutter tracks**) | print-ready, watertight | `fab/node/node-face.stl`, plates `node-mvp*.3mf` |
| rear shell (devkit posts, pack strap, USB-C, XVF3800 crown bosses, neck dock + desk feet, **mute slot**) | print-ready, watertight | `fab/node/node-rear.stl` |
| shutter sliders ×2 (dovetail, friction-held) | print-ready, 0.08–0.12 layers | `fab/node/node-shutter.stl`, `node-shutter.3mf` |
| compute | buy: Orin Nano Super devkit | $399 (SparkFun, page, 2026-12-16) |
| power | buy: USB-C PD trigger set to **15 V** → devkit DC jack | the devkit's 9–20 V range is unverified |
| battery | **not in the prototype**: it runs from USB-C. The pack (3S1P P50B) comes with the hat | DESK.md § Battery |
| screen, stereo camera, mic array, speakers, amps | buy: Waveshare 4" HDMI (C), IMX219-83, ReSpeaker XVF3800, 2 × Visaton K 28, 2 × MAX98357A | DESK.md § BOM |
| mute | buy: a slide switch (body ≤ 12 × 6 × 6, ASSUMED) inline in the XVF3800's USB VBUS | `node_print.py` `MUTE_Z` |
| heat-set inserts, M2/M2.5/M3 screws, foam rings, bumpons | buy | `node_print.py` comments |

Changes in this pass (`node_print.py`, `node_3mf.py`):
- The chin's flat is only ±40.7 mm at the lenses (y ±30), so one slider can't cover both lenses
  and still park clear of them. There are **two sliders**, one per lens, in dovetail tracks: closed
  = centred on the lens, open = slid inward (y 9–23), clear of the Ø11 windows. Each slides in from
  the side round. Checked: zero overlap with the face in all four positions.
- **Mute**: a 7 × 2.6 slot through the back at z 50, with a pocket for the switch body in the old
  power-board pad. The custom power board is cancelled (Cam); a PD trigger sits at the USB-C.

Open on the prototype (fix after the first print):
- no detents on the sliders yet; friction only. The 1.2 mm track leaves 0.8 mm of wall: check it isn't fragile.
- the switch part isn't chosen: confirm the body fits the pocket.
- the renders still stand the head on the old 12° puck. The current shell has its own lean flat
  and bumpons, so on a real desk there's no puck.
- thermal on the desk (MEASURE #1–2) is still untested; it's what the prototype is for.

## Shipping unit

| item | state | owner |
|---|---|---|
| NX hat (head carrier, one PCB / two stuffings) | **schematic ERC clean** (rose `claude/nerv-review` @ 9c683de, `electronics/nx-hat/`), ~$71 q1 / $50 q100. No layout or DRC yet. VDD_IN 5 V through a TPS56C215; LM5145 wide buck; HDMI out (it suits the Waveshare 4" HDMI panel); pack protection and mute are on the board. Open: check the SO-DIMM pinout against NVIDIA's pinmux, loop compensation, the TPS25751 config, the hat header and its 54 V creepage, the M.2 footprint and fit, and the NTCs | nerv session |
| dock power charging the pack | yes (Cam, 2026-12-16): requested on the hat | nerv session |
| dock pads in the rear shell | not designed (the shell has an M3 neck dock + cable port, no pads) | open |
| pack (3S1P P50B) | designed: rose `claude/battery-line` @ 39e88ff `battery/SKUL-PACK.md` (strips.dxf, jig.stl). 72 × 66 × 22 envelope, ~$29, hand-built in 30–40 min. **Needs a spot welder (Cam's go).** BQ77915 + FETs + shunt move to the hat. The shell has no bay walls, only strap slots at x ±10, y ±35.3, so 72 mm fits the floor without a shell change. Check that the bay is clear of the dock bosses on the first print | battery line |
| beta shipping | no UN38.3: hand-deliver where possible (49 CFR 173.185(e) unverified) | Cam |
| tang on Jetson | builds for aarch64 CUDA (tang `claude/jetson-linux-release` @ e1a1300b); not run on an Orin | tang-jetson |
| software: ipse (broca + node-face) | runs on a dev Orin head; gaps in `SOFTWARE-IPSE.md` | open |
| certification | skipped for the small beta (Cam, 2026-12-16) | — |

Nothing ordered, quoted or sent to fab.
