# Head shell

**DO NOT PRINT, see `DO-NOT-PRINT.md`: not finished.**

**The way for the air is drawn, but the air is only calculated, see below. Not for 25 W.**

**Drawing, do not make.** The outside, the wall and the joint between the two halves are done. All holders are drawn and both exports are closed. The air is only calculated, and nothing is printed or measured on a real part.

`shell-outside.loon` is the agreed head: 2.5 mm wall, two lens dishes, oval mouth and ear holes, one seam at x 17 (1.0 wide, 0.9 deep), opening for the neck. Every number has a name in the file.

`skin.loon`, `cav.loon`, `groove.loon` are slices of the smooth shape, 0, 2.5 and 0.9 mm in, 160 points each. `rings.rs` writes them from the agreed shape in `../desk/cooling/headears.rs`:

    node build.mjs rings r.rs && rustc --edition 2021 -O r.rs && ./r 0 160 2.2 skin.loon SKIN      # 2.5 cav CAVITY, 0.9 groove GROOVE

**Exported file measured (`check.rs`, 6.4 million points against the agreed shape):** closed, 123 cm3, about 125 g in PA12. Missing: 0.08 mm at most. Too much: 0.19 at most, at the edge of the neck opening. The hole pattern in the check comes from the look study, not from this drawing.

**With the finished wall (`shell-wall.loon`, slices `inside.loon` from `inner.rs`):** same outside. Inside 1.85 instead of 2.5 at five spots, and an edge up to 6 thick along the upper left seam and at the two lower spots, only where board and frame leave room.

- Closed, 137.5 cm3, about 140 g.
- **Room (`gap.rs`, on the exported file):** board 1.22 at rest, frame 2.25 and 4.57.
- **Correction:** while the halves slide on, the plain 2.5 wall passed the board by only 0.2 to 0.3, at (17,48,88) beside the left plugs and (17,-44,125) beside the cooler. The search for the board's place had allowed that. A print would have scraped there. With the wall at 1.85 at both spots it is 0.83. The frame passes with 1.9.
- **A push from outside:** see "Push along the seam" below. The table in `../frame/README.md` is the shell as one piece.

The slices need the board's points, which are not in here (NVIDIA's model).

## Cooling air

In through 39 round holes, 2.5 cm2, in the flat underside behind the neck. They match mouth and ears: same grid, same biggest hole, smaller toward the edge (`../desk/cooling/airholes.mjs`). Nothing in the back. Then through a duct behind the computer, over its rear edge, to a hood over the suction side of the kit's own fan. Out at the ears (2.9 cm2), the gap round the neck (4.6) and the eye holes (2.1 beside the lenses). The duct is part of the rear half, no extra part, no second fan. Narrowest place 3.6 cm2.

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

## Two halves (`shell-front.loon`, `shell-rear.loon`)

Cut at the seam. Both slide on along x, the rear one first.

- **Two M3 x 20 screws with a low head (2.0 high) from below, 37 to each side, hold everything:** they must end flush or below the shell. A normal head, 3 high, stands 0.3 out of the rounded underside at one edge, a low one ends 0.2 inside. Head in the rear half, through the front half's lug, into a plain M3 nut in the neck's printed arm, with a washer 9 across under the nut. (Before the neck's arms were drawn: M3 x 14 into a brass insert in the head frame.)
- **The recesses for the heads open straight down,** so water runs out.
- **Two pegs on the frame** sit in sockets at the back of the rear half, 0.3 of air. Without them the shell could only rock about the two screws.
- **Tongue and slot** along six stretches of the seam (10–25, 42–88, 108–134, 155–169, 186–214 and 326–345 degrees, seen from the front about y 0, z 92, 0 is the robot's left). The front half's tongue reaches 4 into the rear half and is held from both sides, 0.15 of air in the drawing. Tongue 0.9 to 2.1 thick, as board and frame allow. Between the stretches the halves only butt.
- `joint.rs` measures the room at every 3 degrees and writes the outlines (`joint.loon`):

      node build.mjs joint j.rs && rustc --edition 2021 -O j.rs && ./j board.txt frame-left.stl frame-right.stl joint.loon
- **Stiff edges:** a rib inside along the seam on both halves, up to 9 deep, 12 at the top under the catch (`ribroom.rs` writes `rib.loon`). 1.8 are kept to board and frame. No room for it on the front half beside the board's upper left corner, 24 to 42 degrees.
- **Catch** at the top
- **Lifting, by hand (`../frame/lift.mjs`, PA12 45 MPa):** a pull upward presses lug and frame together, the screws carry nothing. Head and neck: 6 N each side. The whole robot, 28 kg, all on one half: lug 23 MPa, reserve only 1.9, frame's strut 7.5 MPa. The neck is not in this. **So don't lift the robot by the head.** Pulled downward the inserts carry it, 137 N each; how much they hold in this print is not measured.

**Exported files measured, front 57.3 cm3, rear with its duct 114.8, together about 174 g. Both closed. Front at most 0.1 off its drawing, rear at most 0.2 (the duct has its own room, see "Cooling air"):**

| Smallest room | Fitted | Sliding on |
|---|---:|---:|
| tongue to its slot | 0.13 | 0.13 |
| catch to its notch | 0.30 | snaps |
| front half to board / frame / neck | 1.29 / 0.20 (lug under its post) / 1.92 | the same |
| rear half to board / frame / neck | 1.21 / 0.25 (peg) / 1.92 | 0.73 / 0.25 / 1.92 |

**Against the drawing (`measure-loft.mjs`):** export the drawing once as a document (`.vcad`) and once as STL, then

    node measure-loft.mjs shell-front.vcad shell-front.stl 1

It works out the drawing itself, without the exporter's kernel, and checks edges, surface and volume. It uses 8 threads (`PARTS`), about a minute and a half for the rear half. Front half: closed, but the tool says WRONG: 41 of 554,990 points are 0.05 to 0.1 mm off, all on the left side wall, none more. Probably the faces between two slices, which are not flat and get split into triangles.
Rear half before the duct: closed, no edge shared by more than two triangles, 72,128 triangles. The tool says WRONG here too: at its default step 148 of 10.5 million points are 0.1 to 0.2 mm off, 3,621 are 0.05 to 0.1, none more. None over 0.05 at the screws or where a tongue runs, so it is accepted for this part. An older export was open; keep only one with 0 open edges. The biggest are inside, at the lower left near (-59, 35, 60) and (-44, 41, 61).

### Rear half: two bodies in one file, for the first print only

The drawing is one design with two named parts, `shell` and `duct`. The export doesn't join them, joining them bent some walls. So the file holds two closed bodies that overlap inside the shell's wall. As soon as they join cleanly, the file becomes one body again.

- **Both bodies:** closed, surfaces outwards, volume positive: shell 100.1 cm3, duct 15.7. Overlap counted once: 1.3, so **114.8 cm3 together, about 116 g** in PA12 (1.01 g/cm3, by hand).
- **Overlap along the whole joint:** 0.89 mm at the least, near (-16.5, -44, 133). At least 0.85 is left to the outer skin, near (-57, ±27, 37), so the duct comes through nowhere. Checked on the two exported bodies, points every 0.25.
- **The overlap must come out solid.** Some slicers and print services count twice-covered areas as empty, then there is a gap exactly at the joint. **Before printing: slice it and look at the layers all along the joint.** A print service has to be told: two overlapping bodies, merge them into one solid part, don't remove one. No repair function on the file, a changed file has to be measured again.
- **Measured independently (steps of 0.25):** both closed, nothing doubled, nothing over 0.2 off. Shell 148 points between 0.1 and 0.2, duct 2,346, nearly all on its wall towards the neck. Nothing over 0.05 at the screws. sha256 of the file: 2b2a1fcaab8957d0.

`bowgap.rs` was the check against the support's bow and lugs, which are dropped.

## Push along the seam (`seam_push.rs`)

Calculated on the exported files, two separate bodies that touch only in the joint: tongues, ends of the tongues, and the cut faces where the halves butt. 42 spots, each push spread over 10 mm, PA12 with 1870 MPa. Screws and pegs held. All holders and the duct are in, all solves converged. Shell and duct count as one solid piece here, **so this only holds if the slicer fuses them.** Room is counted to the computer with its plugs, heat sink and NVIDIA's own 3D file, not to the frame and the small parts. Not measured on a print.

| Push | Smallest room to the computer | Goal |
|---|---:|---|
| 50 N | 0.86 **(too good, see below)** | nothing touches, 0.4 left |
| 100 N | 0.35 | may touch board edge, heat sink or frame |

- **Correction: these numbers were calculated with the shell's four points held still.** They only show what the shell itself gives. With the arms, screws and neck giving too, a rough model (coarse blocks, arms not final) leaves nothing: at 50 N on the seam near (24, 46, 121) the shell touches the computer (-0.2), at 50 N sideways on the crown too (-0.15). With arms as stiff as aluminium the sideways push still leaves only 0.1. **So the goal of 0.4 at 50 N is not met yet.** Every room below in this section is with the points held still as well.
- **With 0.6 of gap in the seam instead of 0.1:** 0.67 and 0.35. With 0.25 of air at the tongues instead of 0.15, and 0.2 in the seam: 0.76 and 0.23.
- **The shell doesn't need the duct.** The same pushes with the duct not connected at all: 0.83 and 0.24, with the wide seam 0.65 and 0.24, with the loose tongues 0.73 and 0.12.
- **It needs the cut faces.** Without them only 0.21 would be left at 50 N (0.18 without the duct), and at 100 N the wall would press on the computer.
- **Highest stress at 100 N:** 32 MPa in the front half, at its lug at (18, -41, 50), 30 in the rear half, at the seam at (17, 49, 91). Rear half with the duct not connected: 31, same place. All 42 pushes calculated, with the seam gap at 0.1. Blocks of 0.5 mm, so real peaks can be higher. PA12 breaks at about 45.
- **Where the duct joins the shell: 6 MPa at the most** at 100 N, near (-11, -47, 124). So the joint is loaded lightly, and if it came loose the shell would still hold. The 6 MPa are with the overlap solid. What a loose duct itself would touch, the fan for example, is not calculated.
- Before the ribs, 100 N pressed the wall on the computer at 12 of the 42 spots.

## Check on the first print, before the computer goes in

- **Before printing:** look at the slicer's layers all along the joint between duct and shell. **If the overlap isn't solid, don't print it.** Don't rely on the 0.24 left without the duct.
- **Seam gap:** screw the shell together and go round the whole seam with a feeler gauge. **Largest gap allowed: 0.6 mm.** The two cut faces press on each other when the head is pushed; up to 0.6 that is calculated. Over 0.6 anywhere: the computer stays out.
  The groove outside is 1.0 wide and only 0.9 deep. The gauge has to go into the cut at its bottom.
- **Room at the upper left** beside the board, and the push test there.
- **The fan's own lead** lies flat, nothing between hood and fan.

## Measurement on the first printed head: air at the nod motor

Head clamped to a bench or on its desk base, **nobody within reach of the head**. Thermometer at the nod motor, computer in the 15 W mode with its normal load, kit's fan on full. Run until the temperature stops rising. **Stop at 50.** Write down the room, the air at the motor, the chip and what both motors report, holding and moving. The two thresholds above come from this.

## Holders in the front half

- **Cameras (Raspberry Pi Camera Module 2):** four posts each, for **2.0 x 6 plastic screws** in 1.7 holes. Not 2.2 as written before: the camera's own holes are 2.2, those screws would not pass. From the maker's drawing RPI-CAM-V2_1: 25 x 23.86, holes 21 x 12.5 apart, lens 9.46 from the plug's edge, so not in the middle of the board. The plug points up: 2 mm to the shell instead of 0.6. The picture is upside down and the software turns it. The drawing gives no height for the lens; x 40 for its tip is an assumption, measure it on the real camera.
- **Speaker:** a frame round it behind the mouth, 0.3 of air, a bead of silicone holds and seals it.
- **USB to CAN adapter, model still open:** a shelf over the speaker with two slots for a strap up to 10 wide. Takes up to 60 x 22 x 13, lying across.

## Holder in the rear half

- **Sound board (Seeed reSpeaker Lite v1.1)** hangs under the roof, microphones up, plugs to the front, tilted 14 degrees. Its rear end sits in a fork 2.3 deep, one 2.0 x 6 plastic screw (its hole is 2.2 too) holds the front, a second post supports it beside that. Sizes from Seeed's 3D file: 82.1 x 34 x 1.5, two holes of 2.2. Room 1.6 to everything, also while the half slides on. That counts a USB plug reaching 14 out of the socket, 13 wide and 10.5 high, **so buy an angled one and measure it.**
- Leave enough cable to open the halves: sound board to computer, speaker to sound board, cameras to computer.
