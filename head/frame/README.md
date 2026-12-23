# Head frame

Holds the kit board on its four holes, down to the neck's two arms. Head frame of reference: x forward, y the robot's left, z up.

**Drawing, do not make.** Strength and the join to the neck's arms are not done.

- `head-frame-left.loon`, `head-frame-right.loon`: written by `frame.mjs` (`PADS=none OV=2.2 NS=16`). Both exported files are closed.
- **No landings.** Four pads were tried. One arm hit the board, and the pads gained only 0.1 to 0.15 mm. Left out.
- **The shell gets 2 mm wall instead of 2.5 at three spots**, 14 round, running out over 6: (-55,41,70), (-56,-39,57), (20,44,121). 1.25 free to the board there.
- **100 N on 10 mm, calculated (`push.rs`, 0.5 blocks, 1870 MPa):**

| Pushed at | Shell moves at the tightest spot | Left to the board |
|---|---:|---:|
| seam, upper left (17,47,112) | 0.94 | 0.41 |
| upper left front (22,46,122) | 0.90 | 0.45 |
| seam, higher (17,45,126) | 0.86 | 0.49 |
| lower left rear (-57,43,70) | 0.51 | 0.74 |
| lower right rear (-57,-40,56) | 0.44 | 0.81 |

  The seam counts only as a 0.5 thin web, so nearly a hinge. A good tongue should do better. With plastic a quarter softer (1400 MPa) 0.09 is left at the first spot. The upper right (-3,-46,126) was only run with 2.5 wall everywhere: 1.02 left.
- **Not covered:** print and mounting errors. Guessed at 0.5 and 0.3 mm, together they use up the 0.4. So measure the gap at the upper left on the first print, and push on it, before a computer goes in.
- **A fall is far beyond this.** rose's simulation gives 2,000 to 3,650 N on the floor. The shell is not made for that.
- **Fit with everything in (`fit.rs`, on the exported files):** frame to cameras 0.60, board and its plugs 1.53, neck 1.89, shell 1.01 while its halves slide on. Plug holder 15 away. CAN adapter, sound, speaker and both microphones have a place each, the tightest is the right microphone with 0.59. A 4 mm round cable passes from the plugs to the adapter and from the power plug to the neck's left arm. Sizes of adapter, sound, speaker and microphones are guesses until the parts are chosen.

`fit.rs` and `push.rs` need `field.bin` and the board's points, which are not in here (NVIDIA's model).
