# Head shell

**DO NOT PRINT, see `DO-NOT-PRINT.md`: not finished.**

**The way for the air is drawn, but the air is only calculated, see below. Not for 25 W.**

**Drawing, do not make.** The outside, the wall and the joint between the two halves are done. All holders are drawn and both exports are closed. The air is only calculated, and nothing is printed or measured on a real part.

`shell-outside.loon` is the agreed head: 2.5 mm wall, two lens dishes, oval mouth and ear holes, one seam at x 17 (1.0 wide, 0.9 deep), opening for the neck. Every number has a name in the file.

`skin.loon`, `cav.loon`, `groove.loon` are slices of the smooth shape, 0, 2.5 and 0.9 mm in, 160 points each. `rings.rs` writes them from the agreed shape in `../desk/cooling/headears.rs`:

    node build.mjs rings r.rs && rustc --edition 2021 -O r.rs && ./r 0 160 2.2 skin.loon SKIN      # 2.5 cav CAVITY, 0.9 groove GROOVE

**Exported file measured (`check.rs`, 6.4 million points against the agreed shape):** closed, 123 cm3, about 156 g in PETG. Missing: 0.08 mm at most. Too much: 0.19 at most, at the edge of the neck opening. The hole pattern in the check comes from the look study, not from this drawing.

**With the finished wall (`shell-wall.loon`, slices `inside.loon` from `inner.rs`):** same outside. Inside 1.85 instead of 2.5 at five spots, and an edge up to 6 thick along the upper left seam and at the two lower spots, only where board and frame leave room.

- Closed, 137.5 cm3, about 175 g in PETG.
- **Room (`gap.rs`, on the exported file):** board 1.22 at rest, frame 2.25 and 4.57.
- **Correction:** while the halves slide on, the plain 2.5 wall passed the board by only 0.2 to 0.3, at (17,48,88) beside the left plugs and (17,-44,125) beside the cooler. The search for the board's place had allowed that. A print would have scraped there. With the wall at 1.85 at both spots it is 0.83. The frame passes with 1.9.
- **A push from outside:** see "Push along the seam" below. The table in `../frame/README.md` is the shell as one piece.

The slices need the board's points, which are not in here (NVIDIA's model).

## Cooling air

In through 35 round holes, 2.4 cm2, in the flat underside behind the neck. They match mouth and ears: same grid, same biggest hole, smaller toward the edge (`../desk/cooling/airholes.mjs`). Four small ones at the front corners made way for the rear half's two screws: 3 % less opening, by hand under 1 degree warmer (`ductair.mjs`, up to 30 W). The table below is still with 39. Nothing in the back. Then through a duct behind the computer, over its rear edge, to a hood over the suction side of the kit's own fan. Out at the ears (2.9 cm2), the gap round the neck (4.6) and the eye holes (2.1 beside the lenses). The duct is part of the rear half, no extra part, no second fan. Narrowest place 3.6 cm2.

- **Since the battery (2026-12-24)** the duct is in `duct.loon`: its low part is printed with the shell, the hood above z 91 with the battery's rear holder, 0.25 of air between them. The holder is the duct's lid. Behind the 40-pin plug the duct's wall sits 1.2 further back (5.5 from the pin tips). The narrowest place is therefore smaller than 3.6, by guess 3.3, not worked out again. The table below is from before that.
- **Hood's edge cut back by 0.3** (1.4 over the fan's face instead of 1.1), so it stays off the computer when the head is pushed forward. The ring of air that can slip past gets about 0.3 cm2 bigger. At 15 W, middle case: air at the nod motor +0.5 degrees, chip +0.8 (strong fan) to +1.1 (weak fan). The table below is from before that. The exported duct measured the same as before.
- **Room:** duct and hood to the computer 1.3, to the sound board 1.1, to the frame 2.3, to the neck 2.2, also while the half slides on.
- **Cables (sockets from NVIDIA's own 3D file, paths by hand with 10 mm bends, 5 for the ribbons):** all sockets we use are on the robot's left edge or the front edge, the duct is at the back and on the right. Nearest to the duct: power 24, USB to the sound board 33, USB to the CAN adapter 47, both camera ribbons 34. A straight plug in the left edge's sockets clears the duct, **but not the head's left wall.** Room out of the socket until 2.3 is left under the outside: power 7.2, front USB pair 11.6, rear USB pair 9.8. **So angled plugs only: power at most 7 out, USB at most 9, cable leaving along the board.** None is picked. The cable paths were drawn without this wall and have to be drawn again with the real plugs. **Not in NVIDIA's file: the fan's own lead.** Look at it on the real board, it must not stand up between hood and fan.
- **Water:** the holes face down. The duct's floor drains through them (a few mm may stay in the small ones), its wall, at least 8 high, keeps water off the rest.
- **The head is not rainproof at the eyes.** The eye holes are open round the lenses, with no disc and no seal. That is on purpose, keep it simple. Making the holes tighter would change the look.

**By hand, room 25, nothing measured** (`../desk/cooling/ductair.mjs`). Air at the nod motor, middle case (good to bad), in degrees. The kit fan's flow isn't published, so a low and a high guess:

| In the whole head | Before, no holes | Holes, weak fan | Holes, strong fan |
|---|---|---|---|
| 15 W | 57 (51 to 65) | 51 (45 to 63) | 43 (39 to 52) |
| 20 W, about the computer's 15 W setting | 66 (59 to 76) | **59 (51 to 75)** | **49 (43 to 61)** |
| 30 W, about its 25 W setting | 84 (74 to 98) | 77 (64 to 100) | 61 (53 to 78) |

- **The nod motor counts as NOT shown to be ok.** It may run in air up to 50 (RobStride's manual for the RS05, 13 July 2026, section 1.2). At the 15 W setting that isn't shown. Only the measurement on the first printed head decides, see below.
- **Chip at the 15 W setting:** 69 (53 to 93) with a weak fan, 62 (49 to 82) with a strong one. It slows down at 99. **Not for 25 W for long.**
- **Weakest guesses:** the fan, and how much warm air gets sucked in between hood and fan. The gap there is about 1.4 to 2.2, it can't touch.

### Computer's settings for the first robot

- **Start at the 15 W mode** (`nvpmodel -m 0`), the default is 25 W. NVIDIA lists these modes for the 8 GB module with the Super software: 15 W (0), 25 W (1), MAXN_SUPER (2). **There is no 7 or 10 W mode there.** 7 W exists only for the same module with the software that isn't Super, 10 W only for the 4 GB module. Own modes can be written in `/etc/nvpmodel.conf`; nothing is planned. Source: [Jetson Linux r36.5, power modes](https://docs.nvidia.com/jetson/archives/r36.5/DeveloperGuide/SD/PlatformPowerAndPerformance/JetsonOrinNanoSeriesJetsonOrinNxSeriesAndJetsonAgxOrinSeries.html). The budget is the module's, the rest of the kit comes on top.
- **Kit's fan on full, all the time.** The default profile is "quiet", and "cool" too only gives full speed when the chip is near its limit. So full speed has to be set separately (NVIDIA names `jetson_clocks --fan`; not tried).

### Requirement: temperature rule for the neck (software, not written yet)

1. The computer reads the temperature both neck motors send with every answer. **Missing or old counts as too hot.**
2. **From 45: only work that has nothing to do with walking is reduced** (cameras, speech, anything else). The walking loop runs on the same computer and must never get slower or stop because of this rule.
3. If that isn't enough while the robot walks: **first it stops walking in a controlled way, then the computer is slowed down.**
4. **At 50 the head goes slowly to its rest position, and only then the neck motors are switched off.** Never limp from an upright head.

**What the motor's number means:** the manual isn't clear. The normal answer only says "current temperature", the same field in the motor's MIT protocol says "winding temperature". Inside the motor there are separate values for motor, board, processor and driver. It is not the air. **How far it sits above the air in our head isn't in the manual.** An upper bound from its load table (1.2 Nm standing still or 1.6 turning for good, winding limit 145, room 25, on a 70 x 70 aluminium plate, heat rising with the square of the torque): 4 to 7 while holding the head (0.21 to 0.29 Nm), 12 while turning at the 0.5 Nm limit, 21 pushing at it without moving. In our neck it can be more. So 45 and 50 on the motor's number come early rather than late and may trip in normal movement. **They are cautious starting values** until the first head is measured.

## Battery (`battery-front.loon`, `battery-rear.loon`)

One pack of 4 flat lithium cells in a row, 16.8 V full, in two halves of two cells each, with one protection board. It feeds the computer and both neck motors. The contact at 270 charges it with 16.8 V, on the desk and on the robot.

| | Size kept | Where |
|---|---|---|
| Front half | 64 x 38 x 11, 12 with swelling | under the crown, across the seam, front end 8.8 degrees down |
| Rear half | the same | at the back of the roof, 45 degrees |
| Protection board | 46 x 20 x 8 | taped under the front holder's shelf, left of the fan |

- **Cell: open, the pack's maker proposes it.** It has to fit 5.3 x 37.5 x 60 and allow at least 1.5 A of charge (2.2 or more is better) and 2.5 A of discharge. Examples: [VARTA LPP 503759 8HH](https://www.elektronik.ropla.eu/pdf/stock/vmb/lpp503759.pdf), 1320 mAh, 1.98 A of charge, sold from 600 pieces only; [EEMB LP503759](https://www.eemb.com/product-198), 1250 mAh, 1.25 A of charge, 2.5 A of discharge. The pack: about 100 g, 17 to 19 Wh. **By hand 40 to 55 minutes** at 20 to 23 W. Tabs (3) and wrap (0.4) are guesses, no pack is made yet.
- **Charging at 1.5 A, the same on the desk and on the robot,** the pack carries a temperature sensor. With the computer off all of it goes into the cells. With the head running it gives 1.5 times the pack's voltage: 21 W from 14 V up, 23 W from 15.3 V up, by hand. Above that the head runs and charges at once, slowly. Below it a running head still empties the pack, so charge a nearly empty head with the computer off first.
- **Fallback: the EEMB cell with at most 1.2 A.** That is 20 W at a full pack and less below, so a head at 20 to 23 W doesn't charge while it runs, it only empties more slowly.
- **Not shown:** the neck motors are specified from 15 V. By guess the pack is below that in about the last half of its charge. The motors switch off at 12.
- **Front holder:** its pad is glued flat to the roof of the front half and stiffens it there. The half pack slides in from behind.
- **Rear holder:** pack and holder go into the open rear half together, straight back, last 1.5 degrees tipped. Two M3 x 8 from the front into posts of the shell. It closes the duct and keeps the head's warm air off the pack.
- **On and off:** as before, the rear half straight along x. Lifting it on the way doesn't work, its floor would meet the neck's arms.
- **Room, on the exported files, every 1 to 8 mm of the way (`clash`, points every 0.35 to 0.8):**

| Smallest room | Fitted | Sliding on |
|---|---:|---:|
| new front half to the shell | 1.5 | 0.57 |
| front half, 1 mm swollen, to the shell | 0.66 | touches the wall by up to 0.2 at one corner, then take the pack out with the front half |
| front half, swollen, to computer / camera | 0.83 / 1.3 | the same |
| new front half to the rear holder | 0.60 | 0.60 |
| the two holders to each other | 0.30 | 0.30 |
| holders to the computer | 1.37 | 1.37 |
| battery wires (3 x 3 strips) to computer / rear half | 0.28 / 0.43 | the same |

- **What changed in the shell for it, all inside:** the rib is shallower at the crown over 45, the upper left stretch of tongue and slot ends at 65 degrees instead of 88, the next one starts at 115 instead of 108, and the thick edge at the upper left is cut to 3.7 or more. The push figures below are from before that and were not worked out again. **The outside is the same:** 8,472 rays from the middle, compared with the version before, nothing different on the outer face.
- **Warm, by hand, room 25, 21 W in the head, middle case:** front half 45 with a weak fan and 39 with a strong one, rear half about 30. Worst case 54 at the front, then the sensor stops the charging.

**The wires between the two halves,** about 200 long so the rear half comes off. Their slack lies in 2.5 flat turns on top of the computer's USB block, left side: x -27 to 3, y 25 to 42, z 109 to 125 ([drawing](battery-wire.svg), `battery-wire.mjs`). 213 fit there as a 4.6 thick bundle with bends of 5. Room on the exported files: 0.9 to the protection board, 1.0 or more to the rear half all the way on, over 2.9 to everything else. It lies on the USB block itself and the turns lie against each other. USB cables have to stay below it. **Not tried with a real wire.** The last bit folds while the half closes, so tuck it in by hand before that.

## Camera cables

**Not drawn to the end: that needs the real cable's stiff ends.** Raspberry Pi sells this cable in [200, 300 and 500](https://www.raspberrypi.com/products/camera-cable/), so 200. Cameras as boxes of 25 x 25 x 10, plugs up.

| Place | Room | Fits if |
|---|---:|---|
| Computer's right socket, the right camera is straight in front of it | 4.1 along the cable | the stiff end stands out at most 2.0 and the cable bends up with 3 |
| Computer's left socket | open, it points between the two cameras | |
| Over the left camera, below the battery | 2.6 | stiff end and bend stay in it |
| Over the right camera, below the battery | 5.3 | the same |

- **Slack, right cable:** over the computer, below the battery: x 5 to 27, y -33 to -17, about 11 high.
- **Slack, left cable:** between the two cameras: x 31 to 47, y -9 to 9, z 92 to 114, then up in front of the battery and over to the left camera.
- Most of the 200 has to be folded there, with tight bends. Not tried.

## Material

**Ordinary printer, PETG or ASA, 0.4 nozzle,** shell and battery holders. From the drawings' volume, solid: shell 208 g in PETG, 175 in ASA, holders 5 and 18 g in PETG. **The strength figures in this file were worked out for PA12 and stay as they are.** Thin walls are two lines or more, the 0.9 tongue is the weakest spot. Judged, nothing printed.

- **Spring hooks: print the front half upright, as the head stands, with support under them,** so the lines run along their arms. Otherwise they are likely to break on opening.

## Two halves (`shell-front.loon`, `shell-rear.loon`)

Cut at the seam. **On: front half first,** its two screws from below. Then the rear half from behind until both hooks snap, then its two screws. **Off: the other way round,** pull the rear half straight back.

- **Four M3 screws from below, low head (2.0 high), none seen from front, side or back:**
  - Front half: two M3 x 16 at x 12.5, 36 to each side, through its lug into the neck's arm. The rear half's closed floor covers their heads.
  - Rear half: two M3 x 20 at x -43, 26.5 to each side, in the flat underside behind the neck. Heads 0.7 above the flat, so nothing stands out.
  - Each goes into a plain M3 nut in the arm, with a washer under it: 9 across in front, 7 behind.
- Two screws alone don't do it: the rear half would hang on pegs with play, and 0.03 there is 0.2 at the top of the seam.
- **The rear recesses open straight down,** so water runs out.
- **Two pegs on the arms** sit in sockets at the back of the rear half, 0.3 of air.
- **Tongue and slot** along six stretches of the seam (10–25, 42–65, 115–134, 155–169, 186–214 and 326–345 degrees, seen from the front about y 0, z 92, 0 is the robot's left). The front half's tongue reaches 4 into the rear half and is held from both sides, 0.15 of air in the drawing. Tongue 0.9 to 2.1 thick, as board and frame allow. Between the stretches the halves only butt.
- `joint.rs` measures the room at every 3 degrees and writes the outlines (`joint.loon`):

      node build.mjs joint j.rs && rustc --edition 2021 -O j.rs && ./j board.txt frame-left.stl frame-right.stl joint.loon
- **Stiff edges:** a rib inside along the seam on both halves, up to 9 deep, 12 at the top (`ribroom.rs` writes `rib.loon`). 1.8 are kept to board and frame. No room for it on the front half beside the board's upper left corner, 24 to 42 degrees. The rear rib is cut free where the two hooks pass.
- **Two spring hooks at the top, 58 degrees to each side** (`hooks.mjs`), instead of one round catch with 0.3 of play. An arm on the front half, 12 wide, 2.1 thick at the nose and 4 at its root, goes under the slot's wall and holds behind a block with a 40 degree face.
  - **No play:** drawn 0.4 into its block, so it always presses. That takes a print error of 0.15 in both directions, no shim needed.
  - **Closed, it stays bent by 0.4:** about 20 N per hook, 12 MPa and 0.6 % stretch at the root (one hook in 0.4 blocks, 50 N/mm).
  - **The tension fades.** For printed nylon 12 out of a laser machine, [a published creep test](https://utw10945.utweb.utexas.edu/Manuscripts/2004/2004-07-Moeskops.pdf) has 1.7 % stretch after 100 hours at 10 MPa and 23 °C, 2.5 % at 60 °C. By hand that leaves about a third of the tension at room temperature and a quarter at 60 °C, after months less. It isn't our print process, no figures found for that. **The play doesn't come back from that:** the nose stays on its sloped block, it only presses less. The table below has the seam for that case.
  - **Opening and closing bends it 1.0:** 29 MPa, 1.6 % stretch. PA12 breaks at about 45 MPa, so by estimate dozens of times, **not tried. Test: 30 times on the first print, then look at both roots for cracks.** If a hook breaks, the four screws still hold everything, only the seam opens further under a pull. Then the front half gets printed again.
  - **How to open it, no tool:** take the rear half's two screws out, put your fingers under its lower edge behind the neck and pull that edge back. It tips over the crown, by hand that takes about 20 to 30 N there, instead of 150 or more straight back. The tongues allow that tilt by drawing, about 6 at the bottom. **Not tried.** Computer and cameras are then open.
  - Room while bent and sliding: 1.9 to the sound board's own plate, its small parts not counted, 7.7 to the computer.
- **Lifting, by hand (`../frame/lift.mjs`, PA12 45 MPa):** a pull upward presses lug and frame together, the screws carry nothing. Head and neck: 6 N each side. The whole robot, 28 kg, all on one half: lug 23 MPa, reserve only 1.9, frame's strut 7.5 MPa. The neck is not in this. **So don't lift the robot by the head.** Pulled downward the four nuts and washers carry it.

- **Ways for the printed arms (2026-12-24):** checked with the arms that are really used, the rear half's floor ran 3 into the right arm's catch ring while sliding on, and the front half's seam edge 0.7 into the right front rest. Three cuts inside, `arm-ways` in the rear half and `rest-way` in the front half. Now 0.4 or more on the whole way of both halves, except at the rear screw seats, drawn 0.1 apart, and 0.2 at the front half's lugs. The floor over the right front screw is 2.0 or more thick there, still closed. Nothing changed outside. The push figures below are from before.

**Files with the battery's room, measured against their drawings:** all four closed. Front half 59.5 cm3, at most 0.14 off (3 of 4,768 lines over 0.1). Rear half with the duct's low part 103.9, 0.16 (51 of 4,680). Rear holder 13.8, 0.26 (224 of 4,254). Front holder 3.8, 0.27 on the glued face.

**Before the battery: exported files measured, front 58.3 cm3, rear with its duct 114.0 (their overlap counted once), together about 174 g. Both closed.** Against the drawing: front at most 0.1 off (46 of 580,243 points over 0.05). Rear shell at most 0.2 (18 of 925,917 over 0.1, the same places as before), duct at most 0.1, each body measured alone. Files start with eac9c5d000be1e4f (front) and 97eae1012b4b25b0 (rear), sha256:

| Smallest room | Fitted | Sliding on |
|---|---:|---:|
| tongue to its slot | 0.13 | 0.13 |
| hook's arm to the rear half | 0.16 | presses |
| front half to board / frame / neck | 1.29 / 0.20 (lug under its post) / 1.92 | the same |
| rear half to board / frame / neck | 1.21 / 0.25 (peg) / 1.92 | 0.73 / 0.25 / 1.92 |

**Against the drawing (`measure-loft.mjs`):** export the drawing once as a document (`.vcad`) and once as STL, then

    node measure-loft.mjs shell-front.vcad shell-front.stl 1

It works out the drawing itself, without the exporter's kernel, and checks edges, surface and volume. It uses 8 threads (`PARTS`), about a minute and a half for the rear half. Front half: closed, but the tool says WRONG: 41 of 554,990 points are 0.05 to 0.1 mm off, all on the left side wall, none more. Probably the faces between two slices, which are not flat and get split into triangles.
Rear half before the duct: closed, no edge shared by more than two triangles, 72,128 triangles. The tool says WRONG here too: at its default step 148 of 10.5 million points are 0.1 to 0.2 mm off, 3,621 are 0.05 to 0.1, none more. None over 0.05 at the screws or where a tongue runs, so it is accepted for this part. An older export was open; keep only one with 0 open edges. The biggest are inside, at the lower left near (-59, 35, 60) and (-44, 41, 61).

### Rear half: two bodies in one file, for the first print only

The drawing is one design with two named parts, `shell` and `duct`. The export doesn't join them, joining them bent some walls. So the file holds two closed bodies that overlap inside the shell's wall. As soon as they join cleanly, the file becomes one body again.

- **Both bodies:** closed, surfaces outwards, volume positive: shell 101.0 cm3, duct 14.1, overlap about 1.2.
- **Two crumbs of the duct,** 0.01 mm3 each, are left in the wall of the rear screws' posts at (-40.5, ±28, 35). Harmless in the print, but a service may ask about four bodies instead of two.
- **Overlap along the whole joint:** 0.89 mm at the least, near (-16.5, -44, 133). At least 0.85 is left to the outer skin, near (-57, ±27, 37), so the duct comes through nowhere. Checked on the two exported bodies, points every 0.25.
- **The overlap must come out solid.** Some slicers and print services count twice-covered areas as empty, then there is a gap exactly at the joint. **Before printing: slice it and look at the layers all along the joint.** A print service has to be told: two overlapping bodies, merge them into one solid part, don't remove one. No repair function on the file, a changed file has to be measured again.
- **Measured independently (steps of 0.25):** both closed, nothing doubled, nothing over 0.2 off. Shell 148 points between 0.1 and 0.2, duct 2,346, nearly all on its wall towards the neck. Nothing over 0.05 at the screws. sha256 of the file: 2b2a1fcaab8957d0.

`bowgap.rs` was the check against the support's bow and lugs, which are dropped.

## Pushes on the whole head, final halves (`../neck/whole_path.rs`)

The exported shell, arms, screws and hooks, down to the turn motor. 29 pushes, everything can give, nothing tested. PA12 1870 MPa in the shell, 800 in the warm arms. Motor on its stop or holding.

**Room between shell and computer, goal 0.5 at 100 N:**

| Push | 50 N | 100 N |
|---|---:|---:|
| Pull on the face | 0.87 | 0.78 |
| Push on the face | 1.12 | 1.21 |
| Crown forward / back | 0.77 / 1.25 | 0.60 / 0.98 |
| Crown from the left / right | 0.82 / 0.90 | 0.68 / 0.68 |
| Crown at a slant, forward / back | 0.74 / 1.02 | **0.52** / 0.72 |
| On the shell next to the four tightest places | 0.78 | 0.65 |

- **It never touches.** The board can also slide by 0.15 in its holes, that isn't in the table: then 0.37 is the least at 100 N and 0.59 at 50 N.
- The old design with two screws and one round catch touched the computer from the left (-0.18).

**How far the seam opens when the face is pulled (50.8, 0, 92):**

| | At the top (over z 125) | Widest place, left side (17, 49, 115) |
|---|---:|---:|
| **50 N, as drawn** | under 0.1 | **0.15** |
| 50 N, hooks have lost half their tension | 0.14 | 0.23 |
| 50 N, hooks print 0.2 too loose | 0.15 | 0.25 |
| 50 N, hooks nearly without tension **and** all four screws let go in warm plastic | 0.29 | 0.39 |
| 100 N, as drawn | 0.26 | 0.43 |

- **Play in these figures: none.** 100 N opens it a bit more than twice as far as 50, so all of it is bending. The old round catch had 2.0 at 50 N, about 1.4 of that was play.
- **Bottom ends of the seam, beside the neck:** a push on the crown opens them more, 0.48 at 50 N from the side, 0.90 at 100 N at a slant from behind. No tongue fits there, the neck and the screws need the room.
- **It closes again by itself,** both hooks stay in: highest stress 32 MPa in the front half beside its left screw, 17 in the rear half, 22 in the arms, 115 in a screw. PA12 breaks at about 45, warm at about 31 by estimate, so **100 N on a warm head has no reserve beside that screw.** At 50 N 16 MPa.
- **The two pegs at the back never touch** in any of these pushes; left out, two of the worst come out the same.
- Four screws also bend the computer's board less: its four posts move 0.18 to 0.30 against each other at 50 N, before 0.23 to 0.49.

## Older: push along the seam with the shell's points held still (`seam_push.rs`)

Calculated on the exported files, two separate bodies that touch only in the joint: tongues, ends of the tongues, and the cut faces where the halves butt. 42 spots, each push spread over 10 mm, PA12 with 1870 MPa. Screws and pegs held. All holders and the duct are in, all solves converged. Shell and duct count as one solid piece here, **so this only holds if the slicer fuses them.** Room is counted to the computer with its plugs, heat sink and NVIDIA's own 3D file, not to the frame and the small parts. Not measured on a print.

| Push | Smallest room to the computer | Goal |
|---|---:|---|
| 50 N | 0.86 **(too good, see below)** | nothing touches, 0.4 left |
| 100 N | 0.35 | may touch board edge, heat sink or frame |

- **Correction: these numbers were calculated with the shell's four points held still.** They only show what the shell itself gives. With the arms, screws and neck giving too, a rough model (coarse blocks, arms not final) leaves nothing: at 50 N on the seam near (24, 46, 121) the shell touches the computer (-0.2), at 50 N sideways on the crown too (-0.15). With arms as stiff as aluminium the sideways push still leaves only 0.1. **Replaced by the section above.** Every room below in this section is with the points held still as well.
- **With 0.6 of gap in the seam instead of 0.1:** 0.67 and 0.35. With 0.25 of air at the tongues instead of 0.15, and 0.2 in the seam: 0.76 and 0.23.
- **The shell doesn't need the duct.** The same pushes with the duct not connected at all: 0.83 and 0.24, with the wide seam 0.65 and 0.24, with the loose tongues 0.73 and 0.12.
- **It needs the cut faces.** Without them only 0.21 would be left at 50 N (0.18 without the duct), and at 100 N the wall would press on the computer.
- **Highest stress at 100 N:** 32 MPa in the front half, at its lug at (18, -41, 50), 30 in the rear half, at the seam at (17, 49, 91). Rear half with the duct not connected: 31, same place. All 42 pushes calculated, with the seam gap at 0.1. Blocks of 0.5 mm, so real peaks can be higher. PA12 breaks at about 45.
- **Where the duct joins the shell: 6 MPa at the most** at 100 N, near (-11, -47, 124). So the joint is loaded lightly, and if it came loose the shell would still hold. The 6 MPa are with the overlap solid. What a loose duct itself would touch, the fan for example, is not calculated.
- Before the ribs, 100 N pressed the wall on the computer at 12 of the 42 spots.

- **Two shallow hollows inside** (`hollows.mjs`), 0.45 at the front half's upper left and 0.3 at the rear half's right side near the top, so the shell stays off the computer in a hard push. Wall there at least 1.5 and 1.9.

## Check on the first print, before the computer goes in

- **Before printing:** look at the slicer's layers all along the joint between duct and shell. **If the overlap isn't solid, don't print it.** Don't rely on the 0.24 left without the duct.
- **Hooks:** both snap in, and the front half doesn't rattle with its screws loose. **Then open and close it 30 times and look at the roots of both hooks for cracks. The head doesn't go on the robot before that.**
- **Seam gap:** screw the shell together and go round the whole seam with a feeler gauge. **Largest gap allowed: 0.6 mm.** The two cut faces press on each other when the head is pushed; up to 0.6 that is calculated. Over 0.6 anywhere: the computer stays out.
  The groove outside is 1.0 wide and only 0.9 deep. The gauge has to go into the cut at its bottom.
- **Room at the upper left** beside the board, and the push test there.
- **The fan's own lead** lies flat, nothing between hood and fan.

## Measurement on the first printed head: air at the nod motor

Head clamped to a bench or on its desk base, **nobody within reach of the head**. Thermometer at the nod motor, computer in the 15 W mode with its normal load, kit's fan on full. Run until the temperature stops rising. **Stop at 50.** Write down the room, the air at the motor, the chip and what both motors report, holding and moving. The two thresholds above come from this.

## Holders in the front half

- **Cameras (Raspberry Pi Camera Module 2):** four posts each, for **2.0 x 6 plastic screws** in 1.7 holes. Not 2.2 as written before: the camera's own holes are 2.2, those screws would not pass. From the maker's drawing RPI-CAM-V2_1: 25 x 23.86, holes 21 x 12.5 apart, lens 9.46 from the plug's edge, so not in the middle of the board. The plug points up: 2 mm to the shell instead of 0.6. The picture is upside down and the software turns it. The drawing gives no height for the lens; x 40 for its tip is an assumption, measure it on the real camera.
- **Speaker:** a frame round it behind the mouth, 0.3 of air, a bead of silicone holds and seals it.
- **USB to CAN adapter, model still open:** a shelf over the speaker with two slots for a strap up to 10 wide. Takes up to 50 x 22 x 13, lying across, its middle 3 to the robot's right: the printed arms' front posts stand on both sides, 0.6 and 1.0 away.

## Sound

- **Amplifier:** [Adafruit 3006](https://www.adafruit.com/product/3006), MAX98357A, 19.4 x 17.8 x 3, taped to the flat pad on the front half's left wall, beside the speaker. Room 1.7 to the neck.
- **Two microphones:** [Adafruit 3421](https://www.adafruit.com/product/3421), SPH0645, 16.7 x 12.7, taped lying behind the ear holes, one each side, their opening over a hole. Room to the computer 0.68 left, 0.9 while sliding on.
- **Wires to the 40-pin header:** 12 clock, 35 frame, 38 in, 40 out, 3.3 V, 5 V, ground. The computer's own setup tool lists the microphone, the amplifier probably needs a small device file. Taking the head's own voice out of what it hears is a program on the computer. Nothing tried.

### Dropped: the sound board in the rear half

The battery sits there now.

- **Sound board (Seeed reSpeaker Lite v1.1)** hangs under the roof, microphones up, plugs to the front, tilted 14 degrees. Its rear end sits in a fork 2.3 deep, one 2.0 x 6 plastic screw (its hole is 2.2 too) holds the front, a second post supports it beside that. Sizes from Seeed's 3D file: 82.1 x 34 x 1.5, two holes of 2.2. Room 1.6 to everything, also while the half slides on. That counts a USB plug reaching 14 out of the socket, 13 wide and 10.5 high, **so buy an angled one and measure it.**
- Leave enough cable to open the halves: sound board to computer, speaker to sound board, cameras to computer.
