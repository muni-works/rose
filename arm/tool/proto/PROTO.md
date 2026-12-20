# chuk v3: in-house prototype (FDM + desktop CNC)

Goal: prove the lens-mount motion, clamp, contact order and wear before paying for turned parts. Nothing here is measured yet.

## Round 1: FDM (fit and motion), ~2 h of printing

Zero-undercut split in pure `.loon` (no Python, no supports). Every part sits in print-ready `+Z up` orientation on `z = 0`, exports directly via `vcad export <part>.loon stl/<part>.stl`, and passes `vcad check` (`manifold`, 0 cracks, 0 floating regions, 0 overhangs).

| file | print | qty |
|---|---|---|
| `stl/chuk3_base.stl` | PETG or PA-CF, 0.12 layers, 4 walls, 60 % infill, 0 supports. Open-pocket adapter base with 3 dead-zone bolt bosses (57.5/177.5/297.5°) and an open-top release-button slot. | 1 |
| `stl/chuk3_claw_ring.stl` | same, flat on bed, 0 supports. 1.4 mm claw ring with leaf-spring reliefs facing up; bolts to `chuk3_base` with 3× M2.5×6 screws and closes the top of the release-button slot. Post-export 2 µm edge weld applied (9,512 → 9,494 tris) to pass `vcad print` (see known `vcad` issues below). | 1 |
| `stl/chuk3_tool_plate_fdm{0.15,0.25,0.35}.stl` | same, face down on bed, 0 supports. Lugs print flush on the build plate; Ø15.7 through-bore takes the spigot plug. | 1 each |
| `stl/chuk3_spigot_plug.stl` | same, flange down, 0 supports. Press-fit Ø15.5 spigot insert (1 mm bottom flange + 5 mm shaft + 1.4 mm protruding spigot). | 1 |
| `stl/chuk3_release_button.stl` | same, upright on bed, 0 supports. Ø4 × 6.5 mm pin. | 1 |

- The three tool plates take 0.15, 0.25 and 0.35 mm off the lug OD and lug height, and add it to the latch hole. Keep whichever turns cleanly with no wobble.
- **Known `vcad` issues flagged (2026-12-20, source-level fix needed in `vcad`):**
  - `chuk3_claw_ring.loon` exports 20 needle-thin collinear triangles (`area < 1e-6 mm²`, altitude 0.1–0.6 nm, edges 0.09–3.39 mm) on the flat `z = 0` (9) and `z = 1.4` (11, 6 with inverted `nz = -1`) caps; dropping them without retriangulation breaks manifoldness (48 bad edges). Needs cap-tessellation / sliver-removal fix in `vcad`.
  - `vcad-slicer` `detect_overhangs` (`crates/vcad-slicer/src/support.rs`) checks raw triangle normals without an area threshold, so `--support` emits tiny specks on flat top faces (`chuk3_base`: 1.25 mm filament from 4 tris, 0.005 mm²; `chuk3_claw_ring`: 2.42 mm from 9 tris, ~0.000 mm²). Keep supports off for Round 1.
  - `vcad-slicer-bambu` (`crates/vcad-slicer-bambu/src/job.rs`) centers vertices in `f32` onto the P1S plate before running `vcad_printcheck::check_mesh` at `1e-3 mm` quantization, turning 0.6 µm edges on the raw claw ring into `4 BAD EDGES` even though `vcad check` reports manifold (`0` bad). Workaround: 2 µm union-find edge weld on `stl/chuk3_claw_ring.stl` (18 collapsed tris removed, 0 bad edges after centering).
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
