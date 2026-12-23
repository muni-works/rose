# chuk v3: in-house prototype (FDM + desktop CNC)

> **OUTDATED (2026-12-23): do not use the three tool plates (`chuk3_tool_plate_fdm*`) with the new arm half, or as a pattern.** They have the old Ø3 latch hole and three equal lugs, so they would go into the new arm half in three positions, two of them wrong. `chuk3_base` and `chuk3_claw_ring` are the old arm half, outdated too.
> `chuk3_base` and the tool plates are also drawn **mirrored**: `gen_chuk3.py` gives the angles with the arm half facing down and the tool facing up, these files use the same angles the other way up. The claw ring is the right way round, so its screw holes miss the base by 5°.

> **DO NOT MAKE `chuk3_base`: its exported files were wrong and have been removed (2026-12-22).** Removed: `stl/chuk3_base.stl`, `chuk3_base.gcode.3mf` and `chuk3_round1_kit.3mf` (the base was on that plate). Don't use older copies of them from git history or from another checkout.
> - **Why:** the exported shape is wrong: the outer wall beside the release-button slot is damaged. The design in `chuk3_base.loon` is unchanged. The export reports ok and `vcad check` passes, because that check covers printability, not whether the shape matches the design.
> - **STEP: on hold, do not make parts from it,** also for round 2.
> - **The other six STLs stay.** They match the design in a point-by-point comparison.
> - **Before the files come back:** the vcad fix for this part has landed, and the new export passes a point-by-point comparison with the exact shape of the design (volume, open edges and a section view aren't enough). Then re-slice the base and rebuild the kit from `chuk3_round1_kit.json`. The STEP needs its own comparison before anything is milled.

Goal: prove the lens-mount motion, clamp, contact order and wear before paying for turned parts. Nothing here is measured yet.

## Round 1: FDM (fit and motion), ~2 h of printing

Zero-undercut split in pure `.loon` (no Python, no supports). Every part sits in print-ready `+Z up` orientation on `z = 0`, exports directly via `vcad export <part>.loon stl/<part>.stl`, and passes `vcad check` (`manifold`, 0 cracks, 0 floating regions, 0 overhangs).

| file | print | qty |
|---|---|---|
| `chuk3_base` (**on hold**, STL removed) | PETG or PA-CF, 0.12 layers, 4 walls, 60 % infill, 0 supports. Open-pocket adapter base with 3 dead-zone bolt bosses (57.5/177.5/297.5°) and an open-top release-button slot. | 1 |
| `stl/chuk3_claw_ring.stl` | same, flat on bed, 0 supports. 1.4 mm claw ring with leaf-spring reliefs facing up; bolts to `chuk3_base` with 3× M2.5×6 screws and closes the top of the release-button slot. | 1 |
| `stl/chuk3_tool_plate_fdm{0.15,0.25,0.35}.stl` | same, face down on bed, 0 supports. Lugs print flush on the build plate; Ø15.7 through-bore takes the spigot plug. | 1 each |
| `stl/chuk3_spigot_plug.stl` | same, flange down, 0 supports. Press-fit Ø15.5 spigot insert (1 mm bottom flange + 5 mm shaft + 1.4 mm protruding spigot). | 1 |
| `stl/chuk3_release_button.stl` | same, upright on bed, 0 supports. Ø3.9 × 6.5 mm pin (0.05 mm radial clearance in the 4.0 mm slot). | 1 |

- The three tool plates take 0.15, 0.25 and 0.35 mm off the lug OD and lug height, and add it to the latch hole. Keep whichever turns cleanly with no wobble.
- **vcad fixes verified (`vcad#1315`, `990ec30`):** raw `chuk3_claw_ring.stl` (`9,512` tris) exports clean (`0` zero-area / sliver / inverted top caps), passes `vcad print --offline --profile petg` without any edge-weld workaround, and `vcad slice --support` emits `0` stray lines on both `chuk3_base.loon` and `chuk3_claw_ring.loon`.
- **Print plan (prepped 2026-12-22, not yet printed; ON HOLD, see the note at the top):** all 7 parts fit on one P1S plate via `chuk3_round1_kit.json` (the kit 3MF is removed, and the list needs a new, checked `stl/chuk3_base.stl` before it can be built again). Slice the plate in Bambu Studio with the settings above, PETG 255/70 °C. Estimates at spec settings (`vcad slice --layer-height 0.12 --wall-count 4 --infill 60`), per part: base 1 h 14 m / 18.0 g, claw ring 8 m / 2.0 g, each tool plate 32 m / 7.8 g, spigot plug 5 m / 1.4 g, release button <1 m / 0.1 g. In total that's **~3 h 3 m and ~45 g PETG** if printed one part at a time. A single plate should take less. The removed `chuk3_base.gcode.3mf` was the gated `vcad print --profile petg` output (0.2 mm, 2 walls, 15 %, 43 layers, lint + printcheck ok). It did **not** match the spec above either, because `vcad print` exposes no layer/wall/infill flags.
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
