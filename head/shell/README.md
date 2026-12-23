# Head shell

**DO NOT PRINT, see `DO-NOT-PRINT.md`: not finished.**

**Cooling is not solved either, see below. Not for 25 W.**

**Drawing, do not make.** The outside, the wall and the joint between the two halves are done. All holders are drawn and both exports are closed. Still open: cooling, and nothing is printed or measured on a real part.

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

## Cooling is not solved

**Don't run the computer at 25 W for long in this shell.** By hand, room 25, nothing measured. The old 25 W rested on 1.2 l/s of air, a guess that was never held against the openings. Those are only the ears (2.9 cm2), the gap round the neck (4.6) and the eye holes (2.1 beside the lenses), and nothing leads the kit's own fan to any of them.

Eye holes closed, middle case (good to bad), in degrees:

| In the whole head | Air at the nod motor (rated to 50) | Chip (slows down at 99) |
|---|---|---|
| 15 W | 58 (52 to 67) | 73 (62 to 87) |
| 20 W | 68 (60 to 80) | 91 (75 to 110) |
| 30 W | 88 (76 to 104) | 126 (101 to 154), so it slows down before |

With 25 W on the chip (30 in the head) and a warm start it slows down after about 7 minutes (2 to 26). The computer's 15 W setting covers the module only, so about 20 W are in the head (5 beside the module, estimated).

## Two halves (`shell-front.loon`, `shell-rear.loon`)

Cut at the seam. Both slide on along x, the rear one first.

- **Two M3 x 14 screws from below, 37 to each side, hold everything:** head in the rear half, through the front half's lug, thread in the frame. Brass insert M3 x 5.7 in the frame (4.0 hole), so the head can be opened often.
- **The recesses for the heads open straight down,** so water runs out.
- **Two pegs on the frame** sit in sockets at the back of the rear half, 0.3 of air. Without them the shell could only rock about the two screws.
- **Tongue and slot** along six stretches of the seam (10–25, 42–88, 108–134, 155–169, 186–214 and 326–345 degrees, seen from the front about y 0, z 92, 0 is the robot's left). The front half's tongue reaches 4 into the rear half and is held from both sides, 0.15 of air in the drawing. Tongue 0.9 to 2.1 thick, as board and frame allow. Between the stretches the halves only butt.
- `joint.rs` measures the room at every 3 degrees and writes the outlines (`joint.loon`):

      node build.mjs joint j.rs && rustc --edition 2021 -O j.rs && ./j board.txt frame-left.stl frame-right.stl joint.loon
- **Stiff edges:** a rib inside along the seam on both halves, up to 9 deep, 12 at the top under the catch (`ribroom.rs` writes `rib.loon`). 1.8 are kept to board and frame. No room for it on the front half beside the board's upper left corner, 24 to 42 degrees.
- **Catch** at the top
- **Lifting, by hand (`../frame/lift.mjs`, PA12 45 MPa):** a pull upward presses lug and frame together, the screws carry nothing. Head and neck: 6 N each side. The whole robot, 28 kg, all on one half: lug 23 MPa, reserve only 1.9, frame's strut 7.5 MPa. The neck is not in this. **So don't lift the robot by the head.** Pulled downward the inserts carry it, 137 N each; how much they hold in this print is not measured.

**Open: the eyes.** The agreed look has a dark disc in each lens dish. It is neither drawn nor in the parts list. As drawn there is an open hole of about 15 mm in front of each camera, so rain gets in.

**Exported files measured (`halves.rs`), 57.3 and 100.7 cm3, together about 160 g. Both closed. Front at most 0.1 off its drawing, rear at most 0.2:**

| Smallest room | Fitted | Sliding on |
|---|---:|---:|
| tongue to its slot | 0.13 | 0.13 |
| catch to its notch | 0.30 | snaps |
| front half to board / frame / neck | 1.29 / 0.20 (lug under its post) / 1.92 | the same |
| rear half to board / frame / neck | 1.21 / 0.25 (peg) / 1.92 | 0.73 / 0.25 / 1.92 |

**Against the drawing (`measure-loft.mjs`):** export the drawing once as a document (`.vcad`) and once as STL, then

    node measure-loft.mjs shell-front.vcad shell-front.stl 1

It works out the drawing itself, without the exporter's kernel, and checks edges, surface and volume. It uses 8 threads (`PARTS`), about a minute and a half for the rear half. Front half: closed, but the tool says WRONG: 41 of 554,990 points are 0.05 to 0.1 mm off, all on the left side wall, none more. Probably the faces between two slices, which are not flat and get split into triangles.
Rear half: closed, no edge shared by more than two triangles, 72,128 triangles. The tool says WRONG here too: at its default step 148 of 10.5 million points are 0.1 to 0.2 mm off, 3,621 are 0.05 to 0.1, none more. None over 0.05 at the screws or where a tongue runs, so it is accepted for this part. An older export was open; keep only one with 0 open edges. The biggest are inside, at the lower left near (-59, 35, 60) and (-44, 41, 61).

`bowgap.rs` is the check of the head against rose's bow and lugs.

## Push along the seam (`seam_push.rs`)

Calculated on the exported files, two separate bodies that touch only in the joint: tongues, ends of the tongues, and the cut faces where the halves butt. 42 spots, each push spread over 10 mm, PA12 with 1870 MPa. Screws and pegs held. All holders are in, 164 solves, all converged. Room is counted to the computer with its plugs and heat sink only, not to the frame and the small parts. Not measured on a print.

| Push | Smallest room to the computer | Goal |
|---|---:|---|
| 50 N | 0.83 | nothing touches, 0.4 left |
| 100 N | 0.25 | may touch board edge, heat sink or frame |

- **With 0.6 of gap in the seam instead of 0.1:** 0.65 and 0.25. With 0.25 of air at the tongues instead of 0.15, and 0.2 in the seam: 0.73 and 0.13.
- **It needs the cut faces.** Without them only 0.17 would be left at 50 N, and at 100 N the wall would press on the computer.
- **Highest stress at 100 N:** 32 MPa in the front half, at its lug at (18, -41, 50), 31 in the rear half, at the seam at (17, 49, 91). All 42 pushes calculated, with the seam gap at 0.1. Blocks of 0.5 mm, so real peaks can be higher. PA12 breaks at about 45.
- Before the ribs, 100 N pressed the wall on the computer at 12 of the 42 spots.

## Check on the first print, before the computer goes in

- **Seam gap:** screw the shell together and go round the whole seam with a feeler gauge. **Largest gap allowed: 0.6 mm.** The two cut faces press on each other when the head is pushed; up to 0.6 that is calculated. Over 0.6 anywhere: the computer stays out.
  The groove outside is 1.0 wide and only 0.9 deep. The gauge has to go into the cut at its bottom.
- **Room at the upper left** beside the board, and the push test there.

## Holders in the front half

- **Cameras (Raspberry Pi Camera Module 2):** four posts each, for 2.2 x 6 plastic screws in 1.7 holes. From the maker's drawing RPI-CAM-V2_1: 25 x 23.86, holes 21 x 12.5 apart, lens 9.46 from the plug's edge, so not in the middle of the board. The plug points up: 2 mm to the shell instead of 0.6. The picture is upside down and the software turns it. The drawing gives no height for the lens; x 40 for its tip is an assumption, measure it on the real camera.
- **Speaker:** a frame round it behind the mouth, 0.3 of air, a bead of silicone holds and seals it.
- **USB to CAN adapter, model still open:** a shelf over the speaker with two slots for a strap up to 10 wide. Takes up to 60 x 22 x 13, lying across.

## Holder in the rear half

- **Sound board (Seeed reSpeaker Lite v1.1)** hangs under the roof, microphones up, plugs to the front, tilted 14 degrees. Its rear end sits in a fork 2.3 deep, one 2.2 x 6 plastic screw holds the front, a second post supports it beside that. Sizes from Seeed's 3D file: 82.1 x 34 x 1.5, two holes of 2.2. Room 1.6 to everything, also while the half slides on. That counts a USB plug reaching 14 out of the socket, 13 wide and 10.5 high, **so buy an angled one and measure it.**
- Leave enough cable to open the halves: sound board to computer, speaker to sound board, cameras to computer.
