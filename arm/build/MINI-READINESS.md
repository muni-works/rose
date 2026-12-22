# Folded mini: readiness for fab files (2026-12-22)

**Verdict: not ready.** Parts 3, 4 and 5 now hold the motors the right way and pass the checks below. Parts 1 and 2 wait for the
J1 motor choice, no real motor has been measured, and vcad can't write cut files yet.

Source: `arm/lymb_mini_folded.loon`, with motor data from `shared/robstride.loon`. **C** calculated, **E** estimated.
"SCS" is SendCutSend's published limits for 5052-H32, read 2026-12-22 from their
[bending calculator](https://sendcutsend.com/bending-calculator/), [bending guidelines](https://sendcutsend.com/guidelines/bending/),
[min/max chart](https://sendcutsend.com/materials/processing-min-max/) and [bend deformation](https://sendcutsend.com/guidelines/bend-deformation/) pages.

## Before cut files
1. **Cam picks J1's motor**, RS02 or RS03. Parts 1 and 2 are drawn from it. We recommend the RS03 (payload table below).
2. **Measure one of each motor**: thread depths, RS02 ring and output heights, EL05 turning disc, and how far a plugged-in connector sticks out.
3. **Ask SCS about part 5's J7 end.** The bend is 18 mm wide with two screw holes beside it, 2.9 mm away. Those holes are outside the bend but inside the die's opening.
4. **vcad**: holes and shaped ends on bent flanges, and a way to write the DXF from the command line.

## What changed
| was | now |
|---|---|
| RS02s held by their back-cover screws | held by the front: M3 on 73 mm, centred on the fixed 43 mm ring |
| Part 3: one channel that couldn't be unfolded, with J2 screws inside a motor | two L-brackets from the same flat blank, bent opposite ways, one bend each |
| Parts 4 and 5: 3.175 mm with flanges, over yield at J3's peak | both are 6.35 mm (.250"), one bend each, no flanges |
| Part 5 through its shell at J7 | inside it. J4 sits 6.4 mm off centre to make room |
| Turret U-bracket that broke the 2:1 rule | sketch: two L-brackets, with holes for either J1 motor |
| No screw holes, reliefs or cable | drawn |

The frame past J2 is heavier: 430 g instead of 237 g (C). The arm's own moment is about the same, 2.7 N·m against 2.6, because the shells are now drawn at 2 mm instead of 3.

**Part 3: folded pair or separate bolted bulkhead?** The folded pair is lighter and stiffer in two of the three cases, so that's what is drawn.
Compared with a 36 mm tall strap (the drawn one is now 56, 159 g the pair with holes on the same mesh):

| | folded pair | flat sides + bolted bulkhead |
|---|---:|---:|
| mass, without screws | 133 g | 159 g |
| tilt at J3, 94 N down at the tool | 0.53° | 0.67° |
| turn at J3, 47 N sideways at the tool | 0.031° | 0.044° |
| twist at J3, 17 N·m | 0.042° | 0.038° |

## Strength at peak torque
Finite-element model of each part alone, by our own solver (within 5% of beam theory in bending, 25% too stiff in twist). Motors are taken as rigid.
5052-H32 yield is taken as 193 MPa (E, handbook). Margin is yield over stress.

| part | worst case | stress (C) | margin |
|---|---|---:|---:|
| **4** | **J1 at 20 N·m, arm straight** | 70 MPa, 92 at the screw holes | **2.7, or 2.1 at the holes** |
| 4 | J4 at 14 N·m | 70 MPa | 2.7 |
| 4 | J3 at 17 N·m, elbow bent | 58 MPa | 3.3 |
| 3 | J1 at 20 N·m | 29 MPa | 6 |
| 5 | J1 at 20 N·m | 63 MPa | 3.1 |
| 3 | both J2 motors at 17 N·m | 124 MPa (106 on the finest mesh) | **1.56** |
| 5 | J3 at 17 N·m, elbow bent | 105 MPa (92 on the finest mesh) | **1.8** |
| 5 | J7 at 6 N·m | 60 MPa | 3.2 |

- **Part 4 is now 6.35 mm** (.250"). At 4.75 mm it had 1.6 in the plate but only about 1.1 at the screw holes, at 20 N·m. It costs 28 g.
- **Every part now has at least 1.5 at its motors' own peak torques.** Parts 3 and 5 were at 1.27. Part 3's strap and bend went from 40 to 56 mm tall (+20 g for the pair). Part 5 went from 4.75 to 6.35 mm sheet with a slimmer strap (+23 g).
- **Cap J1 at 20 N·m in software** if it is an RS03. The arm needs about 6 at 1 kg.

**Are the high spots at the clamped edges real?** Mostly no. The model has a perfectly sharp edge where a part meets its spacer or a screw pad, and
there the number never settles: on part 4 it went 166, 181, 208 MPa as the mesh got finer, while the plate around it stayed at 123, 123, 122.
Real screws, washers and spacers have soft edges, so the table leaves out the worst 30 mm³. The stress at screw holes is real, and is given for part 4.

**Hard stops and falls.** These are rough numbers (E): no friction, the arm as one spring, nothing in the gripper.

| what happens | what part 4 sees |
|---|---|
| Slow push sideways, J1 powered | J1 gives way at its limit: 20 N·m, or about 55 N at the flange. Fine |
| Slow push sideways with J1 blocked (end stop, or the upper arm against something) | bends for good at about 150 N at the flange. A person can do that |
| J1 driven at the RS03's full 60 N·m | about at yield (55 N·m), so the software limit still matters |
| Limp fall on rose, the hand hits something first | 0.3 to 1.4 × yield, depending on J1's motor inertia, which RobStride doesn't publish |
| **Limp fall on rose into a rigid J1 end stop** | **bends.** The fall to hanging brings about 4.6 J from level and 9 J from nearly upright; the arm soaks up about 1 J before the plate yields |

- **Thicker parts can't fix the last one.** J1 needs a soft end stop that never pushes back with more than **28 N·m**: 1.5 under yield at part 4's screw holes, the weakest spot sideways. Friction alone doesn't work: it grabs, and the arm feels up to twice its setting. The choice is a soft steel spring on each side: 23 to 26 N·m and about 31° of travel (C, simulated), but the arm bounces. [Why this one](../study/mini-j1-stop/COMPARE.md). Not drawn yet; the [older sketch](../study/mini-j1-stop/README.md) has the lug for part 2 and the cable across J1.
- A fall onto the desk loads part 4 in its strong direction with J2 and J4 limp, so it is the milder case. Not calculated.

## Screws
Screw length into the motor against its thread depth. Friction is taken as 0.15, preload as 2.0 kN for M3 (E).

| joint | screw | in thread / depth | check at peak torque |
|---|---|---|---|
| J2 fronts to part 3 | 9 × M3×10 flat, each | 6.8 / 8 mm | friction holds 98 N·m against 17 |
| J3 front to part 3 | 6 × M3×10 flat | 6.8 / 8 mm | friction holds 65 N·m against 17. Bending adds about 0.2 to 0.4 kN per screw |
| J3 output to part 4 | 6 × M4×14 | 6.0 / 7 mm | through the 1.6 mm spacer |
| J2 outputs to turret | 6 × M4×10, each | 5.2 / 7 mm | through the 1.6 mm spacer |
| J4 back to part 4 | 4 × M3×10 flat | **3.6 / 4 mm, tight** | **the weak one.** Tighten to 0.6 N·m: friction then holds about 11 N·m against 14, and the screws carry the rest in shear (184 N each) |
| J4 output to part 5 | 6 × M3×12 | 4.0 / 5 mm | through a 1.6 mm spacer. 173 N each in shear |
| J7 back to part 5 | 4 × M3×12 | 5.6 / 8 mm | |
| J7 output to flange | 6 × M4×10 flat | 2.8 / 3 mm | J7's three raised pins take the torque |

- **J3 uses 6 of its 9 holes.** The other three fall on the seam or too close to a bend.
- **The 3 mm holes locate only.** Both J2 plates get all three; at J3 only the −y bracket's two line up.
- **Nothing rubs:** a 29 mm spacer sits on each RS02 output (30 mm disc), so the driven part clears the fixed ring by 2.1 mm and the plate by 2.4 mm. The EL05's turning disc size isn't known; the flange has a 29 mm raised boss as a guess.

## Bends against SCS
| check | design (C) | SCS | result |
|---|---|---|---|
| Inside radius, 3.175 / 6.35 mm | 3.175 / 6.35 mm | same | ok |
| Shortest formed flange, part 3 | 45 mm | 12.1 mm | ok |
| Shortest formed flange, parts 4 / 5 | 63 / 51 mm | 34.8 mm | ok |
| Cut feature to bend line, part 3 | 8.3 mm, a countersink edge | 8.0 mm | ok, tight |
| Cut feature to bend line, part 4 | 20.4 mm | 20.0 mm | ok, tight |
| Part 5's J7 holes, beside the bend | 6.7 mm from the bend line extended | 20.0 mm | **ask SCS** |
| Relief depth, parts 3 / 5 | 13.6 / 13.3 mm | 6.86 / 13.2 mm | ok, part 5 tight |
| Channel base ≥ 2 × flange | no channels left in parts 2 to 5 | 2 | ok |
| Position across a bend | ±0.38 mm, ±1° | | the two part 3 brackets could tilt J3 by about 0.25° |

## Clearance
Sampled on a 2.5 mm grid, one joint at a time from arm-straight, in 10 to 15° steps. Small contacts can be missed.

| joint | metal, motors, cable | with shells |
|---|---|---|
| J2 | −180° to +15°; the tool meets the desk by +30° | same |
| J3 | clear, −210° to +120° | same |
| J4, J3 at 0° | −130° to +120° (the tool meets the base by +130°) | ±90° |
| J4, J3 at 90° | ±130° | ±90° |

- **Tool access:** a straight driver reaches every screw in parts 2 to 6, in the order given in [MINI-BUILD.md](MINI-BUILD.md) (C).
- **Cable:** drawn as one trunk with a short branch to each motor. It crosses J3 at the outside, so stop J3 at about +90° and −190°. J2's motors use only their forward connector, because the rear one points into the shell. The plug size is a guess. The run from the turret into the shoulder and the slack loops at J2, J3 and J4 aren't drawn.
- **Shells** are drawn for clearance, not styled. The upper one is 100 mm wide, up from 86 to 104 along its length.
- **Not checked:** two joints moving together, rose's body.

## Payload
What each joint can hold with the arm straight out (C from E inputs). "Bare" is at the flange with nothing fitted. "After gripper" takes off
the gryp mini (438 g) and its arm half (82 g) and puts the object 100 to 115 mm past the flange.

| joint | torque used | bare | **after gripper** |
|---|---|---:|---:|
| J1 on rose, RS02 | 4.4 N·m, our estimate | 0.47 kg | **0** |
| J1 on rose, RS02 | 6.0 N·m, maker, on a 260 × 280 mm plate | 0.92 kg | **0.25 to 0.3 kg** |
| J1 on rose, RS03 | 13 N·m, maker, on a 215 × 220 mm plate | 2.9 kg | **1.8 kg** |
| J2, 2 × RS02 | 8.2 N·m, derated for heat | 1.54 kg | **0.75 kg** |
| J3, RS02 | 3.45 N·m, derated for heat | 1.55 kg | **0.55 to 0.6 kg** |
| **J4, RS00** | 2.8 N·m, derated for heat | **1.20 kg** | **0.35 to 0.4 kg** |

- **On rose:** about 0 after the gripper with an RS02 at J1, or 0.35 to 0.4 kg with an RS03, where J4 becomes the limit.
- **On a desk:** 1.20 kg bare, 0.35 to 0.4 kg after the gripper. J4 is the limit. J1 is yaw only there.

**A stronger J4** (not designed). Both options only mount by the front, so parts 4 and 5 would need redrawing.

| J4 motor | bare / after gripper at J4 | added at the elbow |
|---|---|---|
| RS02, derated for heat (4.7 N·m) | 2.2 / 1.0 kg | 70 g |
| RS02, maker's 6 N·m | 2.95 / 1.45 kg | 70 g |
| RS06, maker's 8 N·m | 4.0 / 2.1 kg | 311 g |

With an RS02 at J4, J3 becomes the next limit at about 0.6 kg after the gripper, then J2 at 0.75 kg.

**J1 as RS03:** 500 g more per arm on the torso side, and about $78 more per arm at Robotics Center's prices ($306 against $228, read 2026-12-22).
What changes in the shoulder, from `shared/robstride.loon`:
- **Size:** the body is 54.1 mm long instead of 41.5, and 107.2 mm across instead of 78.5. **The shoulders get about 25 mm wider in total,** 12.6 mm per side. The motor can't go deeper into the chest instead: it would hit the neck plate by 5 to 10 mm and the pack by about 4 mm (rose, by hand, 2026-12-22). Not final until the chest is drawn; plugs, the motor's bracket and the shell aren't checked.
- **Mount:** 8× M4 on 98 mm instead of 9× M3 on 73 mm, front only for both motors.
- **Output:** 6× M4 on 30.36 mm, flush with the fixed ring around it, so part 2 needs a thin spacer. Its sketch already has both hole patterns.
- **Cable:** XT30 for power and a separate GH1.25 plug for CAN, instead of one XT30(2+2).
- Parts 3 to 7 don't change. nerv's port and the 14 N·m limit still fit, calculated ([MINI-POWER.md](MINI-POWER.md)).

## Can vcad make the cut files?
Not yet. Tried with vcad 510680c3:
- **Shapes are right, checked by our own evaluator.** Flat faces of parts 3 to 8 are within 0.01 mm of the design in the STLs, curved ones within 0.04 mm. Corner points in the STEPs that export are within 0.01 mm.
- **Still do-not-make, every part, 3, 4 and 5 included:** vcad can move a face by about 0.23 mm or leave out a slot, and it doesn't always say so. No message doesn't mean a good part. After vcad's fix, export again and measure every hole and slot in the file. Part 6 also prints the suspected warning, "fell back to the mesh boolean".
- **Newer check, vcad main 96ad2432b (2026-12-22):** the STLs of parts 1 to 6 match the design on 0.29, 0.37 and 0.4 mm grids: no filled or missing hole, no extra or missing piece thicker than about 1 mm. vcad found no doubled flat faces and no open edges. **This doesn't clear them:** a face moved by 0.1 or 0.2 mm could still be missed, and vcad's fixes aren't in.
- **STEP:** both part 3 brackets, parts 4 and 5 and the spacers export. It refuses part 2 (not retried since) and part 6, with an error.
- **Flat patterns:** the command line can't write a DXF, and only a sheet-metal base panel can have holes. Don't use the solid-to-flat tool: it unfolded a plain bracket wrongly without an error.

Every export still gets a point-by-point check against the design.
