# Head frame (replaced, don't make it)

**The neck's two printed arms took its place on 2026-12-24.** They carry the computer's four posts themselves (`../neck/print-arm-left.loon`, `print-arm-right.loon`), and frame and arms would sit in the same space. Kept for its figures and for the table of places below.

Holds the kit board on its four holes, down to the neck's two arms. Head frame of reference: x forward, y the robot's left, z up.

**Drawing, do not make.** The join to the neck's arms is not done.

- `head-frame-left.loon`, `head-frame-right.loon`: written by `frame.mjs` (`PADS=none OV=2.2 NS=16`). Both exported files are closed.
- **Holds the shell:** one thread post on each side for the screw from below, with a strut, and a peg to the rear. See `../shell/README.md`.
- **No landings.** Four pads were tried. One arm hit the board, and the pads gained only 0.1 to 0.15 mm. Left out.
- **The shell gets 1.85 mm wall instead of 2.5 at three spots**, 14 round, running out over 6: (-55,41,70), (-56,-39,57), (20,44,121).
- **Stiffer seam, all on the inside:** within 26 of the seam the inner edge gets thicker, up to 6 mm, wherever board and frame leave at least 1.4 while the halves slide on. Within 24 of the two lower spots too. Nothing changes outside.
- **100 N on 10 mm, calculated on the exported shell** (`push.rs` with STL=, 0.5 blocks, 1870 MPa, room to the board measured in the same file):

| Pushed at | Free at rest | Moves | Left |
|---|---:|---:|---:|
| seam, upper left (17,47,112) | 1.28 | 0.44 | **0.84** |
| upper left (22,46,122) | 1.28 | 0.40 | 0.88 |
| seam, higher (17,45,126) | 1.28 | 0.34 | 0.94 |
| lower right rear (-57,-40,56) | 1.21 | 0.28 | 0.93 |
| lower left rear (-57,43,70) | 1.34 | 0.33 | 1.01 |
| new thin spot, left (17,49,88) | 1.28 | 0.23 | 1.05 |
| upper right (-3,-46,126) | 1.81 | 0.67 | 1.14 |
| new thin spot, right (17,-45,124) | 1.81 | 0.43 | 1.38 |

  The goal was about 1 mm, so four spots are a little under. **Replaces the 1.07 to 1.17 given here before:** the shell gives about as much as calculated then, but the room was read from a coarse grid and came out up to 0.2 too big. With plastic a quarter softer (1400 MPa) about 0.7 is left at the first spot, by proportion.

- **Not covered:** print and mounting errors. Guessed at 0.5 and 0.3 mm, together 0.8, so they use up nearly all of it. So measure the gap at the upper left on the first print, and push on it, before a computer goes in.
- **A fall is far beyond this.** rose's simulation gives 2,000 to 3,650 N on the floor. The shell is not made for that.
- **Fit with everything in (`fit.rs`, on the exported files):** frame to cameras 0.60, board and its plugs 1.53, neck 1.89, shell 1.01 while its halves slide on (frame to shell; the board itself passes the shell with 0.83, see `../shell/README.md`). Plug holder 15 away. A 4 mm round cable passes from the plugs to the adapter and from the power plug to the neck's left arm.
- **Frame strength, by hand as bars (`frame_load.mjs`):** 30 N on one corner of the board gives up to 17 to 20 MPa and up to 2.4 to 3.3 mm, worst at the front left. On all four corners 7 MPa and 0.9 mm. Reserve about 2.3 to 2.6 in PA12. Not a fall.
- **Places for the small parts, all in at once** (box, middle, room left all round):

| Part | Box counted | Middle | Room left |
|---|---|---|---:|
| Speaker, Same Sky CES-36269-24-L200, upright behind the mouth | 9 x 36 x 26 | (41.5, 0, 63) | 1 |
| Amplifier, on the front half's left wall | 20 x 4 x 18 | (30, 32, 69) | 1.7 |
| Two microphones, behind the ear holes | 17 x 3 x 13 | (-20, 46, 108) and (-14, -46, 108) | 0.7 |
| Battery, two halves and protection board | see `../shell/README.md` | | |
| USB to CAN adapter, model still open, on a shelf over the speaker | up to 50 x 22 x 13 | (33, -3, 84.5), 3 to the right | 0.6, to the printed arms |

  **To try on the bench:** how well it hears from the top back with the fan running, whether it removes the echo over USB, and that it drives a 4 ohm speaker. Seeed's pages don't say.

`fit.rs`, `push.rs` need `field.bin` and the board's points, which are not in here (NVIDIA's model).
