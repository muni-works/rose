# Head shell

**DO NOT PRINT, see `DO-NOT-PRINT.md`: the joint of the two halves is too weak, 100 N press the wall on the computer at 12 of 42 spots.**

**Drawing, do not make.** The outside, the wall and the joint between the two halves are done. The camera seats and the holders for the small parts are missing.

`shell-outside.loon` is the head Cam agreed on: 2.5 mm wall, two lens dishes, oval mouth and ear holes, one seam at x 17 (1.0 wide, 0.9 deep), opening for the neck. Every number has a name in the file.

`skin.loon`, `cav.loon`, `groove.loon` are slices of the smooth shape, 0, 2.5 and 0.9 mm in, 160 points each. `rings.rs` writes them from the agreed shape in `../desk/cooling/headears.rs`:

    node build.mjs rings r.rs && rustc --edition 2021 -O r.rs && ./r 0 160 2.2 skin.loon SKIN      # 2.5 cav CAVITY, 0.9 groove GROOVE

**Exported file measured (`check.rs`, 6.4 million points against the agreed shape):** closed, 123 cm3, about 125 g in PA12. Missing: 0.08 mm at most. Too much: 0.19 at most, at the edge of the neck opening. The hole pattern in the check comes from the look study, not from this drawing.

**With the finished wall (`shell-wall.loon`, slices `inside.loon` from `inner.rs`):** same outside. Inside 1.85 instead of 2.5 at five spots, and an edge up to 6 thick along the upper left seam and at the two lower spots, only where board and frame leave room.

- Closed, 137.5 cm3, about 140 g.
- **Room (`gap.rs`, on the exported file):** board 1.22 at rest, frame 2.25 and 4.57.
- **Correction:** while the halves slide on, the plain 2.5 wall passed the board by only 0.2 to 0.3, at (17,48,88) beside the left plugs and (17,-44,125) beside the cooler. The search for the board's place had allowed that. A print would have scraped there. With the wall at 1.85 at both spots it is 0.83. The frame passes with 1.9.
- **100 N from outside:** at least 0.84 left to the board, calculated on this file **as one piece. With the two halves as first drawn it is not reached: the edge touches the board.** Table in `../frame/README.md`.

The slices need the board's points, which are not in here (NVIDIA's model).

## Two halves (`shell-front.loon`, `shell-rear.loon`)

Cut at the seam. Both slide on along x, the rear one first.

- **Two M3 x 14 screws from below, 37 to each side, hold everything:** head in the rear half, through the front half's lug, thread in the frame. Brass insert M3 x 5.7 in the frame (4.0 hole), so the head can be opened often. Accepted by the coordinator on 23 December, Cam can still object.
- **The recesses for the heads open straight down,** so water runs out.
- **Two pegs on the frame** sit in sockets at the back of the rear half, 0.3 of air. Without them the shell could only rock about the two screws.
- **Tongue and slot** along six stretches of the seam (10–25, 42–88, 108–134, 155–169, 186–214 and 326–345 degrees, seen from the front about y 0, z 92, 0 is the robot's left). The front half's tongue reaches 4 into the rear half and is held from both sides, 0.15 of air in the drawing. Tongue 0.9 to 2.1 thick, as board and frame allow. Between the stretches the halves only butt.
- `joint.rs` measures the room at every 3 degrees and writes the outlines (`joint.loon`):

      node build.mjs joint j.rs && rustc --edition 2021 -O j.rs && ./j board.txt frame-left.stl frame-right.stl joint.loon
- **Catch** at the top, right of the middle: gives 0.5, about 21 N, strain 1.7 %. It only keeps the top closed.
- **Lifting, by hand (`../frame/lift.mjs`, PA12 45 MPa):** a pull upward presses lug and frame together, the screws carry nothing. Head and neck: 6 N each side. The whole robot, 28 kg, all on one half: lug 23 MPa, reserve only 1.9, frame's strut 7.5 MPa. The neck is not in this. **So don't lift the robot by the head.** Pulled downward the inserts carry it, 137 N each; how much they hold in this print is not measured.

**Exported files measured (`halves.rs`), both closed, 46.9 and 95.3 cm3, together about 145 g:**

| Smallest room | Fitted | Sliding on |
|---|---:|---:|
| tongue to its slot | 0.13 | 0.13 |
| catch to its notch | 0.30 | snaps |
| front half to board / frame / neck | 1.29 / 0.20 (lug under its post) / 1.92 | the same |
| rear half to board / frame / neck | 1.21 / 0.25 (peg) / 1.92 | 0.73 / 0.25 / 1.92 |

`bowgap.rs` is the check of the head against rose's bow and lugs.
