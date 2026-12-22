# chuk v3: in-house prototype (FDM + desktop CNC)

> **DO NOT PRINT `chuk3_base`: wrong geometry in export (2026-12-22, vcad `990ec30`).** This covers `stl/chuk3_base.stl`, `chuk3_base.gcode.3mf` and `chuk3_round1_kit.3mf` (the base is on that plate).
> - **What's wrong:** beside the release-button slot, from about 5° to 42°, the outer wall slopes away instead of standing straight. At 30°, r 29.2 the STL is solid to z 7.49; the design is 8.60. The last cut (`btn_bore`) causes it: without that cut the wall is right.
> - **A second fault in the same wall** (found by the vcad cut-check session; vcad main at `d709e28fc` plus the unpublished cut check, 2026-12-22; the stored STL is the same, triangle for triangle): the mesh is already open after the cut (21 open edges), and vcad's repair before writing the STL then moves the surface by up to 0.8 mm, at x 21 to 30, y 5 to 19, z 2.2 to 8.6.
> - **Don't use a STEP of this part either,** also not for round 2. The shape is damaged before any file is written.
> - **vcad says nothing:** the export reports ok, and `vcad check` still says PRINTABILITY PASS. That check covers printability, not whether the shape matches the design.
> - **The other six STLs match the design** in a point-by-point comparison (0.2 mm XY grid, 0.05 mm for the button; differences under 0.06 mm ignored). The repair moves none of them by more than 0.005 mm (cut-check session).
> - **To clear this:** two fixes are needed, the repair and the cut. The repair comes first and doesn't make the base right. Wait until the cut (`btn_bore`) is fixed too, re-export, and pass a point-by-point check against the design (volume, open edges and a section aren't enough). Then re-slice the base and rebuild the kit. The STEP needs the same check before anything is milled.

Goal: prove the lens-mount motion, clamp, contact order and wear before paying for turned parts. Nothing here is measured yet.

## Round 1: FDM (fit and motion), ~2 h of printing

Zero-undercut split in pure `.loon` (no Python, no supports). Every part sits in print-ready `+Z up` orientation on `z = 0`, exports directly via `vcad export <part>.loon stl/<part>.stl`, and passes `vcad check` (`manifold`, 0 cracks, 0 floating regions, 0 overhangs).

| file | print | qty |
|---|---|---|
| `stl/chuk3_base.stl` | PETG or PA-CF, 0.12 layers, 4 walls, 60 % infill, 0 supports. Open-pocket adapter base with 3 dead-zone bolt bosses (57.5/177.5/297.5°) and an open-top release-button slot. | 1 |
| `stl/chuk3_claw_ring.stl` | same, flat on bed, 0 supports. 1.4 mm claw ring with leaf-spring reliefs facing up; bolts to `chuk3_base` with 3× M2.5×6 screws and closes the top of the release-button slot. | 1 |
| `stl/chuk3_tool_plate_fdm{0.15,0.25,0.35}.stl` | same, face down on bed, 0 supports. Lugs print flush on the build plate; Ø15.7 through-bore takes the spigot plug. | 1 each |
| `stl/chuk3_spigot_plug.stl` | same, flange down, 0 supports. Press-fit Ø15.5 spigot insert (1 mm bottom flange + 5 mm shaft + 1.4 mm protruding spigot). | 1 |
| `stl/chuk3_release_button.stl` | same, upright on bed, 0 supports. Ø3.9 × 6.5 mm pin (0.05 mm radial clearance in the 4.0 mm slot). | 1 |

- The three tool plates take 0.15, 0.25 and 0.35 mm off the lug OD and lug height, and add it to the latch hole. Keep whichever turns cleanly with no wobble.
- **vcad fixes verified (`vcad#1315`, `990ec30`):** raw `chuk3_claw_ring.stl` (`9,512` tris) exports clean (`0` zero-area / sliver / inverted top caps), passes `vcad print --offline --profile petg` without any edge-weld workaround, and `vcad slice --support` emits `0` stray lines on both `chuk3_base.loon` and `chuk3_claw_ring.loon`.
- **Print plan (prepped 2026-12-22, not yet printed; ON HOLD, see the note at the top):** all 7 parts fit on one P1S plate via `chuk3_round1_kit.json` → `chuk3_round1_kit.3mf` (unsliced; slice in Bambu Studio with the settings above, PETG 255/70 °C). Estimates at spec settings (`vcad slice --layer-height 0.12 --wall-count 4 --infill 60`), per part: base 1 h 14 m / 18.0 g, claw ring 8 m / 2.0 g, each tool plate 32 m / 7.8 g, spigot plug 5 m / 1.4 g, release button <1 m / 0.1 g. In total that's **~3 h 3 m and ~45 g PETG** if printed one part at a time. A single plate should take less. `chuk3_base.gcode.3mf` is the gated `vcad print --profile petg` output (0.2 mm, 2 walls, 15 %, 43 layers, lint + printcheck ok), which is fine for a quick fit check but does **not** match the spec above, because `vcad print` exposes no layer/wall/infill flags.
- **Buy, don't print:**
  - **Claw-ring screws:** 3× M2.5×6 socket/button head (thread into Ø2.1 pilot holes in the base bosses).
  - **Leaf springs:** 3× 0.75 mm spring-steel shim (1095 blue-tempered is fine for a proto), 3.2 × 15 mm. Snip, then deburr.
  - **Pogo pins:** 10×, Mill-Max 0906 series or similar, Ø2 barrels pressed into the Ø2 holes.
  - **Latch:** a Ø3 × 6 dowel and a small spring.
  - **Pads:** copper tape on the tool plate for round 1.

## Round 2: desktop CNC, 6061 (real clamp, wear)

Splitting the claw ring removes the undercut and the side-drilling op:
1. **Adapter base (2-op 3-axis, no T-slot cutter, no V-block):**
   - Op 1 (cavity side up): face, profile OD, pocket the open lug cavity leaving the 3 bolt bosses, mill the open-top release-button slot, drill/tap 3× M2.5, drill spigot bore, mount counterbores, Ø2 pogo bores and Ø3 latch bore.
   - Op 2 (back face): face to 8.6 mm thickness and finish the mount through-holes.
2. **Claw ring:** 1.5 mm 6061 or stainless sheet — laser-cut, waterjet, or 1-op 2.5D mill on a fixture plate, with 0.6 mm leaf-spring relief milled on the top face.
3. **Tool plate + spigot:** simple 2-op 3-axis work (monolithic spigot on CNC, or press-fit dowel/plug).

## Tests (log the results in this file)
1. **Turn torque:** a luggage scale on a 100 mm lever. Model: ~1.2 N·m (est).
2. **Pull-off and wobble:** hang weights from the tool; dial indicator on the tool rim.
3. **Contact order:** an LED and resistor on each pin, turned slowly by hand. GND must light first and EN last.
4. **Wear:** 500 lock cycles, then inspect the pads, leaf springs and lugs.
