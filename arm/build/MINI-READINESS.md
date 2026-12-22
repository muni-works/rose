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
| Parts 4 and 5: 3.175 mm with flanges, over yield at J3's peak | 4.75 mm (.187"), one bend each, no flanges |
| Part 5 through its shell at J7 | inside it. J4 sits 4.8 mm off centre to make room |
| Turret U-bracket that broke the 2:1 rule | sketch: two L-brackets, with holes for either J1 motor |
| No screw holes, reliefs or cable | drawn |

The frame past J2 is heavier: 354 g instead of 237 g (C). The arm's own moment is unchanged at 2.6 N·m, because the shells are now drawn at 2 mm instead of 3.

**Part 3: folded pair or separate bolted bulkhead?** The folded pair is lighter and stiffer in two of the three cases, so that's what is drawn.
Compared with a 36 mm tall strap (the drawn one is 40):

| | folded pair | flat sides + bolted bulkhead |
|---|---:|---:|
| mass, without screws | 133 g | 159 g |
| tilt at J3, 94 N down at the tool | 0.53° | 0.67° |
| turn at J3, 47 N sideways at the tool | 0.031° | 0.044° |
| twist at J3, 17 N·m | 0.042° | 0.038° |

## Strength at peak torque
Finite-element model of each part alone, by our own solver (within 5% of beam theory in bending, 25% too stiff in twist). Motors are taken as rigid.
5052-H32 yield is taken as 193 MPa (E, handbook). "Stress" leaves out the worst 30 mm³ of each part. Those spots, at the edges of the
clamped faces, reach 233 to 263 MPa in the model, so expect slight local yielding there in a crash.

| part | worst case | stress (C) | margin to yield |
|---|---|---:|---:|
| 3 | both J2 motors at 17 N·m | 154 MPa | 1.25 |
| 4 | J4 at 14 N·m | 171 MPa | 1.13 |
| 4 | J3 at 17 N·m, elbow bent | 135 to 165 MPa | 1.17 |
| 4 | J1 at 17 N·m, arm straight | 140 MPa | 1.38 |
| 5 | J3 at 17 N·m, elbow bent | 152 to 163 MPa | 1.18 |
| 5 | J7 at 6 N·m | 95 MPa | 2.0 |

- **An RS03 at J1 needs a torque limit.** It can make 60 N·m. Part 4 reaches yield at about 23 N·m with the arm straight (C), so cap J1 at 20 N·m in software. The arm needs about 6 at 1 kg.
- **Where a crash bends it first:** part 4, beside J3's output.

## Screws
Screw length into the motor against its thread depth. Friction is taken as 0.15, preload as 2.0 kN for M3 (E).

| joint | screw | in thread / depth | check at peak torque |
|---|---|---|---|
| J2 fronts to part 3 | 9 × M3×10 flat, each | 6.8 / 8 mm | friction holds 98 N·m against 17 |
| J3 front to part 3 | 6 × M3×10 flat | 6.8 / 8 mm | friction holds 65 N·m against 17. Bending adds about 0.2 to 0.4 kN per screw |
| J3 output to part 4 | 6 × M4×12 | 5.6 / 7 mm | through the 1.6 mm spacer |
| J2 outputs to turret | 6 × M4×10, each | 5.2 / 7 mm | through the 1.6 mm spacer |
| J4 back to part 4 | 4 × M3×8 flat | **3.2 / 4 mm** | **the weak one.** Tighten to 0.6 N·m: friction then holds about 11 N·m against 14, and the screws carry the rest in shear (184 N each) |
| J4 output to part 5 | 6 × M3×8 | 3.2 / 5 mm | 173 N each in shear |
| J7 back to part 5 | 4 × M3×10 | 5.2 / 8 mm | |
| J7 output to flange | 6 × M4×10 flat | 2.8 / 3 mm | J7's three raised pins take the torque |

- **J3 uses 6 of its 9 holes.** The other three fall on the seam or too close to a bend.
- **The 3 mm holes locate only.** Both J2 plates get all three; at J3 only the −y bracket's two line up.
- **Nothing rubs:** a 29 mm spacer sits on each RS02 output (30 mm disc), so the driven part clears the fixed ring by 2.1 mm and the plate by 2.4 mm. The EL05's turning disc size isn't known; the flange has a 29 mm raised boss as a guess.

## Bends against SCS
| check | design (C) | SCS | result |
|---|---|---|---|
| Inside radius, 3.175 / 4.75 mm | 3.175 / 6.35 mm | same | ok |
| Shortest formed flange, part 3 | 45 mm | 12.1 mm | ok |
| Shortest formed flange, parts 4 / 5 | 49 mm or more | 20.3 mm | ok |
| Cut feature to bend line, part 3 | 8.3 mm, a countersink edge | 8.0 mm | ok, tight |
| Cut feature to bend line, part 4 | 16.5 mm | 12.5 mm | ok |
| Part 5's J7 holes, beside the bend | 6 mm from the bend line extended | 12.5 mm | **ask SCS** |
| Relief depth, parts 3 / 5 | 6.9 / 11.7 mm | 6.86 / 11.6 mm | ok, tight |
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
| J1 on rose, RS02 | 4.4 N·m, our estimate | 0.50 kg | **0** |
| J1 on rose, RS02 | 6.0 N·m, maker, on a 260 × 280 mm plate | 0.95 kg | **0.3 kg** |
| J1 on rose, RS03 | 13 N·m, maker, on a 215 × 220 mm plate | 2.9 kg | **1.8 kg** |
| J2, 2 × RS02 | 8.2 N·m, derated for heat | 1.57 kg | **0.75 kg** |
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
It needs a different power connector and shoulder mount.

## Can vcad make the cut files?
Not yet. Tried with vcad 510680c3:
- **Shapes are right.** STL exports of parts 2 to 6 match the design at every point checked, on a 1.1 mm grid.
- **STEP:** part 3 (+y) and part 5 export. It refuses the other part 3, and parts 2, 4 and 6, with an error.
- **Flat patterns:** the command line can't write a DXF, and only a sheet-metal base panel can have holes. Don't use the solid-to-flat tool: it unfolded a plain bracket wrongly without an error.

Every export still gets a point-by-point check against the design.
