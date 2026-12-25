# gryp look pass: direction D "wrist"

**Files named here under `arm/tool/` aren't in main any more.** They're under the tag [`mini-look-locked-2026-12-25`](https://github.com/muni-works/rose/tree/mini-look-locked-2026-12-25/arm/tool).

Status: design only. Nothing built, bought, quoted or cut. Every figure here is modelled or estimated.
Cam picked the direction on 2026-12-16 ("stop A, D is the play") and LOCKED the details on 2026-12-18 ("lock gryp D details"), on the chuk v3 tool plate. Figures stay est / geometry until a build is measured.
The v2 files (`../../full/hand/gen_gryp.py`, `../../full/hand/gryp.loon`, `numbers.txt`) are untouched.

Shop names are used here: gryp fits lymb pro and lymb max, gryp mini fits lymb mini.

## What was ugly (v2, `arm/tool/gryp_iso_open.png` and the shop's setup still)

- **It's a different product from the arm.** The arm is soft satin black; gryp is a bare silver box of plates bolted to its end.
- **The mechanism is the outside.** Windows show the racks, pinion and guide bars. A blue camera block hangs under the palm.
- **The racks stick out.** Closed, each rack's far end stands 28 mm past the opposite side of the 70 mm body.
- **The motor is a stray can.** The EduLite hangs 51 mm off one side with its connector block on top, unrelated to anything.
- **Part breaks and fasteners are wherever the plates meet.** Tab edges, screw heads, a split window.
- **The jaws are strips.** Flat 20 mm plates with serrated blocks, dowels and a magnet showing.
- **The chuk joint is a pile.** Black wrist, green inlay, silver ring, silver box: four finishes in 20 mm.
- **It doesn't fit, either.** The chuk ring's skirt hangs 1.5 mm below the tool plate (r 29.2 to 32) and
  `plate_top` is 70 x 56 right there: they overlap in v2 as drawn.

## Directions tried

| | idea | outcome |
|---|---|---|
| A last joint (`gryp3.py`) | soft black shell over the racks, the motor left out the side as a drum | drawn in full, then stopped by Cam |
| B pebble | one closed pebble with everything inside | sketch only; seals the motor in plastic |
| C instrument | no shell, black winged plates | sketch only; still a plate box |
| **D wrist (`gryp4.py`)** | **the motor stands inside the gripper's own wrist, on the tool axis** | **Cam's pick** |

A, B and C are in `arm/tool/render/gryp3-directions.jpg`. Cam on A to C: "i like A, with B's integration ... integrating the
actuator into the gripper's wrist ... elegant mechanisms with an eye toward manufacturability and aesthetic".

## D: the design (`gryp4.py`, both sizes from one generator)

**The EduLite stands on the tool axis, inside a round column that continues the arm's wrist.** The pinion sits on
that axis and the two racks lie flat either side of it. It's the same pinion, racks, hub, spacer and motor as v2,
turned 90 degrees, so force and stroke don't move.

- **Form:** a round Ø66 column (the chuk ring is Ø64) flowing into a low crossbar that hides the racks at every
  opening. Symmetric about the tool axis: no side drum, nothing to clock.
- **Spines:** two black anodized 6061 strips, 32 mm wide, flush in flats on the column. They are the frame. With gap
  pads to the EduLite's can they are also its heat path to open air. That path isn't modelled.
- **Plate stack:** bottom plate, rack layer between two POM backing bars, motor plate, top disc. All flat
  laser-cut parts, no bends, no turned parts beyond v2's hub and spacer.
- **Shell:** two PA12 (MJF, dyed black) halves, 1.6 mm wall (mini 1.3), split on the centre plane. The seam runs
  into the jaw slot and up the column's sides.
- **Carriers:** each rack ends in a 1/4" 6061 carrier, 10 mm long along the travel, that drops through a narrow
  notch in the bottom plate. It stays outside the pinion when the jaws are closed, and the grip moment goes through
  its deep section.
- **Blades and jaws:** a flat laser-cut blade hangs from each carrier under the bottom plate and jogs to the centre
  line. Printed PA12 jaws slip over them. The grip face is a warm TPU pad: the only colour on the tool.
- **Camera (gryp only):** inside the crossbar, lens through the bottom beside the slot.
- **Shim:** a laser-cut Ø52/Ø30 x 2 mm ring under the chuk tool plate clears the ring skirt.
- **Screws:** from below and under the deck lip. None on a visible face. Bosses aren't drawn.

Unchanged: chuk interface (datum pins, quarter-turn ring, contacts), EduLite 05, pinion radius, rack size,
stroke (50 / 30 mm per side), the grip force table in `numbers.txt`.

### Mechanisms looked at (motor on the tool axis)

| mechanism | how | for | against |
|---|---|---|---|
| **coaxial pinion, two flat racks (drawn)** | pinion on the axis, racks at y = +r and -r | v2's parts and numbers carry over; backdrivable, so force is sensed from current; flat laser parts | holds by stall current; jaws sit off the rack line, so guides see a twist |
| belt loop | one toothed pulley on the axis, a belt run along the bar, a jaw clamped to each run | quiet, no rack ends sweeping, cheap | belt rating: 6 N·m peak on a 20T GT2 pulley is about 940 N, over a 6 mm belt; needs rails |
| scroll plate (lathe chuck) | a spiral groove on a disc drives a pin on each jaw | holds with no current at a fine pitch; one part does it; fits the name "chuk" | 50 mm per side needs about a Ø130 disc; sliding pins wear; groove is milled, not laser-cut |
| left/right screw | one screw, two nuts | self-locking, strong | screw lies across the tool axis, so the motor can't be in the wrist without a bevel pair |
| parallelogram links (Robotiq 2F style) | motor pulls a crosshead, links swing the jaws | iconic look, wraps round objects | jaws move in an arc, more pivots, changes the locked stroke |

Pick: the coaxial pinion. It's the only one that keeps every locked number and uses only laser-cut and printed parts.
The scroll plate is the one worth a second look if holding without current matters more than width.

Pick: the coaxial pinion. It's the only one that keeps every locked number and uses only laser-cut and printed parts.
The scroll plate is the one worth a second look if holding without current matters more than width.

## Numbers (`numbers3.txt`, all modelled or estimated)

| | gryp v2 | gryp D | gryp mini v2 (sizing, not drawn) | gryp mini D |
|---|---:|---:|---:|---:|
| mass with tool half | 576 g | **608 g** (+32 g, +5.6%) | 402 g | **438 g** (+36 g, +8.9%) |
| cost q1 / q10 (est) | $203 / $138 | $269 / $167 | $166 / $116 | $222 / $141 |
| size | 70 x 56 x 90 box, racks out to 126, motor 51 off one side | Ø66 column, 145 x 60 crossbar | not drawn | Ø66 column, 102 x 57 crossbar, Ø57 deck step |
| chuk flange to jaw tip | 129 mm | 143 mm | not drawn | 123 mm |

Payload left at the chuk (published, continuous, straight out):

| arm | published | v2 | D |
|---|---:|---:|---:|
| lymb mini + gryp mini | 0.60 kg | 0.20 | **0.16** |
| lymb pro + gryp | 1.00 kg | 0.42 | **0.39** |
| lymb max + gryp | 3.00 kg | 2.42 | **2.39** |

**gryp mini slimmed (Cam, 2026-12-17: "slim the mini").** The first D cut was 466 g (+15.9%), over the 10% line.
Now 438 g (+8.9%), all modelled. Motor plus tool half is 276 g and fixed, so this is close to the floor without a
smaller motor. What changed, mini only:
- **No shim ring (-7.7 g, -2 mm).** The top disc is Ø57, 2 mm (the mini's plate gauge), and stands proud of the shell
  as a step under the chuk. It is the 2 mm that keeps the ring skirt (r 29.2 to 32) clear; the shell stops under it
  with a closed lid. Spines end under the lid and run a tab (inside r 29) up into a slot in the disc.
- **4 standoffs in place of the spacer ring (-10.7 g).** Ø7 x 7 on 4 of the EduLite's 8x M3 on Ø41.5.
- **Windowed plates (-4.6 g).** Outer corners past the bars and spines, and the centre past the pinion.
- **Top disc bore Ø30** (it was Ø12).
- Kept: spine width, shell wall, carriers, hub. The hub is the pinion drive; the spines are the motor's heat path.
The mini's v2 figure was a first sizing with estimated plates, so the comparison is rough. Payload left on a lymb
mini goes from 0.13 to 0.16 kg (0.20 with v2). gryp keeps the shim; the same deck step would save it about 10 g
but changes its look at the chuk, so it isn't done.

## Open, for Cam and for gryp engineering

- **Motor in a shell.** The EduLite is now enclosed. The spines and pads are the intended heat path; stall heating
  wasn't modelled. The arm's sealed joints derate 11 to 43% (V10.8), and grip force here is a stall figure.
- **Guide.** Each rack runs between the pinion, a POM bar and the two plates. The jaw's centre line is about
  14 mm off its rack's line, so grip force twists the rack in its channel. Not checked.
- **Rack ends.** Carrier + blade ear bolt axially into the 6061 rack ends (checked in `checks4.txt`).
- **v2 clashes when closed.** In `../../full/hand/gen_gryp.py` the rack carrier tab and the finger top sit inside the pinion's
  radius below about 16 mm of opening (tab x 3.2 to 9.2, pinion r 11, same z). The first cut of D had the same
  fault; the carriers are the fix here.
- **Camera.** Drawn as an 8 mm module so it clears the blades when closed. v2 costed a 12 x 12.
- **Accent colour.** The lymb skin's J7 inlay is Make green (`skin_v10.py`). These renders draw it warm amber to
  match the pads and the pilot-light brief. One of the two has to change.
- **Chuk finish.** The renders show the chuk ring and adapter black anodized. Engineering has them plain.
- **Ring skirt vs the top plate.** Real in v2 (the skirt hangs 1.5 mm below the tool plate). gryp-nub made it a rule for
  every chuk tool: keep clear inside r 29 for 2 mm under the plate. gryp uses a shim, gryp mini a proud Ø57 deck.
- **Grip face.** TPU pad replaces the serrated alu tip. The μ 0.5 in the hold table wasn't re-run.
- **Longer and wider.** 14 mm longer flange to tip than v2, and the crossbar is 145 mm wide against v2's 126 with
  racks out.
- **Not drawn:** motor lead path to the pad strip, bayonet ramps (as v2).

## Fab package (`fab4.py` -> `full/hand/` and `mini/hand/`)

Prototype set for one gripper per size. Nothing ordered or quoted.

- `laser/`: DXF R12 + SVG per SendCutSend part (plates, spines, top disc, deck ring on gryp, blades, carriers).
  `print/`: STL per MJF / TPU part. `ref/`: formed spine (mini).
- `BOM.md` (laser, printed, bought, fasteners, secondary ops), `ASSEMBLY.md`, `DFM.md`, `INTERFERENCE.txt`.
- DFM: 0 violations on both sizes against SendCutSend's 50% hole / bridge rule (sourced). Bend data, tap sizes
  and MJF wall rules are est / UNCONFIRMED and labelled so in `DFM.md`.
- Interference: 0 unintended overlaps closed and at full open, screw heads included (modelled).
- Joints: every screw lands in tapped aluminium except the 4 gryp spine ties (tapped POM, est, not checked). Only the 4 shell bolts from below are visible outside.
  gryp spines are flat 6061 tied to the POM bars; mini spines are bent 5052 with a bolted foot.
- Mass (modelled + est): gryp 598 g, gryp mini 441 g with the tool half (limit 442). With the 7 thick chuk plate: 601 and 444 g, 2 over the limit.
- Still open: the chuk tool plate needs the 4 M3 flat-head holes and cable notch in `gen_chuk` (listed, not edited);
  rack pitch height on the bought rack is TBC.

**The EduLite, from RobStride's own 3D file and sheet (2026-12-23).** Seen from its back, connector at 180°:
| what | where |
|---|---|
| back, 4× M3 on Ø38.5 | 53° + 90k. The thread starts 1.9 behind the face |
| front, 8× M3 on Ø41.5 | 22.5° + 45k, 5.0 deep in the 3D file, 6 on the sheet: we use 5.0 |
| output, 6× M4 on Ø24 | 3.0 deep |
| output pins, 3× Ø4 on Ø17.7 ±0.03 | between the M4s, 3.0 proud. The face is level: no spigot. It turns inside r 16, the front from r 18 out stands still |
| plug | XT30(2+2), its cups end at r 28.5 |

The motor is turned **+37°**: back holes at 0/90/180/270, front holes at 14.5° + 45k, connector at 217°. An earlier note said −37° and
194°. That was read without putting the file's parts in place, and the 37° holes are the housing's own screws. The motor plates were drawn
for front holes at 45° + 90k (gryp) and 11°/56° (mini). Neither would have gone together with the top disc.
What changed: front holes at 59.5° + 90k (gryp) and 14.5°/59.5°/194.5°/239.5° (mini, the first pair now countersunk), the hub's pins and flat top,
mini's motor plate bore Ø33 instead of Ø35. Nothing outside.
**What centres the hub:** only the three pins. Their holes are reamed Ø4 E8, so the hub sits at most about 0.02 off, plus the real pins'
own tolerance, which the sheet doesn't give. Measure them on the motor before the hub is made. The shaft's other end runs in the 688ZZ.

## Files

| file | what |
|---|---|
| `gryp4.py` | direction D: `--size gryp\|mini --open MM --out DIR [--flip] [--bare]`, writes loon + skin STLs |
| `gryp3.py` | direction A (stopped) and the shared helpers `gryp4.py` imports |
| `fab4.py`, `full/hand/`, `mini/hand/` | fab package: DXF/SVG, STL, BOM, assembly, DFM, interference |
| `numbers3.py`, `numbers3.txt` | mass, payload left, cost for A and D |
| `arm/tool/directions.py` | the A, B, C sketches |
| `arm/tool/render_gryp3.py` | hero renders (`GRYP_V=4` for D), 9-minute timeout each |
| `arm/tool/render/gryp4-*.jpg` | D: alone (open, closed, bare), on lymb pro (open, closed, wrist), gryp mini (alone, on lymb mini, wrist) |
| `arm/tool/render/gryp3-*.jpg` | A (three kept) and the A, B, C sheet; `gryp2-before-wrist.jpg` is v2 on the arm, from the shop stills |

Renderer: `vcad-render --photoreal` from vcad-fast @ 7b994687d, CPU. The lymb arm comes from the lymb-mini
worktree's `arm/` (v10.8 skin, kit frame), read only.

## Heat: which plate the EduLite stall rating assumes (2026-12-17)

The manual (260713) tests on a 70 x 70 Al plate; the EL spec sheet puts the stall rows on 150 x 150. checks4.py uses 70 x 70.
If the sheet is right, the motor was rated on a better sink and the enclosed derate is worse (modelled):

| plate behind the rating | gryp continuous at 40 C | gryp touch-safe hold | mini continuous at 40 C | mini touch-safe hold |
|---|---|---|---|---|
| 70 x 70 (manual) | 0.91 N.m | 1.27 kg | 0.67 N.m | 1.10 kg |
| 150 x 150 (sheet) | 0.64 N.m | 0.89 kg | 0.47 N.m | 0.77 kg |

Both still clear lymb pro (0.41 kg) and lymb mini (0.16 kg) payload left by 2x or more. Bench the EduLite to settle it.

## Decisions logged

- J7 accent ring: amber / muni orange (Cam via the shop session, 2026-12-17; he floated an RGB LED).
- Chuk ring + adapter: black anodized, matching the renders (Cam, 2026-12-17).
- Video: `arm/tool/render/gryp4-pick-place.mp4`, made by `arm/tool/anim_gryp4.py` (pose keyframes by IK, block follows the jaws; not a physics sim).

## 2026-12-18: on chuk v3 (lens mount, Cam picked v3)
- The chuk tool plate is now v3's Ø48 plate (`gen_chuk3.py --tool --gryp`, rose `claude/gryp-nub`). On v3 the pogo pins wipe
  r 17.6–22.4 over most of the circle as the tool turns, so no hole may open on that band. The pads move onto a 0.8 mm PCB ring
  in a pocket, and the ring covers the screw heads.
- Plate → top disc: 4× M3 flat heads at r 17.5, **40 / −30 / ±140°** (2026-12-23: +30 moved to +40, the latch hole at 20° grew to Ø5.1; 2.2 mm wall between them).
  The top disc's tapped holes moved with them (`gryp4.py` A_TP, fab4 DXFs regenerated).
- Button-head pockets r 19.25 at 0 / 90 / 270, 2.5 deep (was 3), leaving 1.7 mm under the ring.
- checks4 all pass: plate → disc screws SF 7.6. fab4 shows 0 DFM violations and 0 overlaps on both sizes.
- Masses not re-run: the v3 plate is ~7 g lighter than the v2 plate counted here.

## 2026-12-18: white colourway (to match lymb white)
- `GRYP_CW=white` (or `LYMB_CW=white`) in `gryp3.py` MATS. It follows lymb V10.8 §5: the shell and jaws go #ECECE9 like the
  links, and the plates, drum and chuk stay black like the joints. The pad accent is unchanged.
- Process: SLS PA12 natural white, or MJF PA12 dyed white (MJF natural is grey). Seal it: white PA12 marks.
- Renders: `arm/tool/render/gryp4_white.png`, `arm/tool/render/mini4_white.png`.
