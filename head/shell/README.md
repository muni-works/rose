# Head shell

**Drawing, do not make.** The outside and the wall are done. The bosses, camera seats and the tongue between the halves are missing. It is still one piece.

`shell-outside.loon` is the head Cam agreed on: 2.5 mm wall, two lens dishes, oval mouth and ear holes, one seam at x 17 (1.0 wide, 0.9 deep), opening for the neck. Every number has a name in the file.

`skin.loon`, `cav.loon`, `groove.loon` are slices of the smooth shape, 0, 2.5 and 0.9 mm in, 160 points each. `rings.rs` writes them from the agreed shape in `../desk/cooling/headears.rs`:

    node build.mjs rings r.rs && rustc --edition 2021 -O r.rs && ./r 0 160 2.2 skin.loon SKIN      # 2.5 cav CAVITY, 0.9 groove GROOVE

**Exported file measured (`check.rs`, 6.4 million points against the agreed shape):** closed, 123 cm3, about 125 g in PA12. Missing: 0.08 mm at most. Too much: 0.19 at most, at the edge of the neck opening. The hole pattern in the check comes from the look study, not from this drawing.

**With the finished wall (`shell-wall.loon`, slices `inside.loon` from `inner.rs`):** same outside. Inside 1.85 instead of 2.5 at five spots, and an edge up to 6 thick along the upper left seam and at the two lower spots, only where board and frame leave room.

- Closed, 137.5 cm3, about 140 g.
- **Room (`gap.rs`, on the exported file):** board 1.22 at rest, frame 2.25 and 4.57.
- **Correction:** while the halves slide on, the plain 2.5 wall passed the board by only 0.2 to 0.3, at (17,48,88) beside the left plugs and (17,-44,125) beside the cooler. The search for the board's place had allowed that. A print would have scraped there. With the wall at 1.85 at both spots it is 0.83. The frame passes with 1.9.
- The push test on this file is running, the figures in `../frame/README.md` are from before the two new thin spots.

The slices need the board's points, which are not in here (NVIDIA's model).
