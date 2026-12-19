# chuk v3: in-house prototype (FDM + desktop CNC)

Goal: prove the lens-mount motion, clamp, contact order and wear before paying for turned parts. Nothing here is measured yet.

## Round 1: FDM (fit and motion), ~2 h of printing

The STLs aren't committed (they're too big to push right now). Regenerate them: `gen_chuk3.py --locked --only chuk_adapter,release_button`
and `gen_chuk3.py --tool --locked --fdm <C> --only chuk_tool_plate`, then `vcad-render <file>.vcad --export-web x.glb`, then GLB → STL with trimesh.

| file | print | qty |
|---|---|---|
| `stl/chuk3_adapter.stl` | PETG or PA-CF, face down on the bed, 0.12 layers, 4 walls, 60 % infill. The claws print as a 4 mm ledge at the top: no supports needed (est). | 1 |
| `stl/chuk3_tool_plate_fdm{0.15,0.25,0.35}.stl` | same, spigot up | 1 each |
| `stl/chuk3_release_button.stl` | same | 1 |

- The three tool plates take 0.15, 0.25 and 0.35 mm off the spigot radius, the lug OD and the lug top, and add it to the latch hole. Keep whichever turns cleanly with no wobble. Then regenerate with `gen_chuk3.py --tool --locked --fdm <C>`.
- `chuk3_adapter.stl` has 48 open edges out of 396k from the mesh export. PrusaSlicer, Orca and Bambu fix it on import.
- **Buy, don't print:**
  - **Leaf springs:** 3× 0.75 mm spring-steel shim (1095 blue-tempered is fine for a proto), 3.2 × 15 mm. Snip, then deburr.
  - **Pogo pins:** 10×, Mill-Max 0906 series or similar, Ø2 barrels pressed into the Ø2 holes.
  - **Latch:** a Ø3 × 6 dowel and a small spring.
  - **Pads:** copper tape on the tool plate for round 1.

## Round 2: desktop CNC, 6061 (real clamp, wear)

The arm half mills from stock on a 3-axis without splitting it. Plan the ops so that:
1. **Top (face):** face it, drill the mount holes and counterbores, the Ø2 pogo holes, the Ø3 latch bore and the spigot bore.
2. **Flip and locate on the spigot bore:** turn the OD with a circular-interpolation profile, then pocket the Ø49.2 centre (the claws' inner radius) through to the face plate.
3. **Lug groove (the undercut above the claws):** use a **keyseat / T-slot cutter**, Ø≤20, 2.5 thick. Plunge in the open centre, move out to r 28.4 at z −8.6..−6 and circle. A lathe would turn this groove. On the desktop it's the one special tool to buy (~$30).
4. **Claw gaps:** profile them from below, then relieve the claw tops 0.6 mm (4–36° of each claw) for the leaf springs.
5. **Release button bore:** radial Ø4.1 at 20°. Clamp the part on its side, or drill it by hand on a drill press with a V-block.

The tool plate is simple 2-op 3-axis work: face, profile, lugs, spigot, latch hole and pad pocket.

## Tests (log the results in this file)
1. **Turn torque:** a luggage scale on a 100 mm lever. Model: ~1.2 N·m (est).
2. **Pull-off and wobble:** hang weights from the tool; dial indicator on the tool rim.
3. **Contact order:** an LED and resistor on each pin, turned slowly by hand. GND must light first and EN last.
4. **Wear:** 500 lock cycles, then inspect the pads, leaf springs and lugs.
