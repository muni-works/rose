# Head shell

**Drawing, do not make.** The outside is done. Inside, the bosses, camera seats, thinner spots, thicker seam edge and the tongue between the halves are missing. It is still one piece.

`shell-outside.loon` is the head Cam agreed on: 2.5 mm wall, two lens dishes, oval mouth and ear holes, one seam at x 17 (1.0 wide, 0.9 deep), opening for the neck. Every number has a name in the file.

`skin.loon`, `cav.loon`, `groove.loon` are slices of the smooth shape, 0, 2.5 and 0.9 mm in, 160 points each. `rings.rs` writes them from the agreed shape in `../desk/cooling/headears.rs`:

    node build.mjs rings r.rs && rustc --edition 2021 -O r.rs && ./r 0 160 2.2 skin.loon SKIN      # 2.5 cav CAVITY, 0.9 groove GROOVE

**Exported file measured (`check.rs`, 6.4 million points against the agreed shape):** closed, 123 cm3, about 125 g in PA12. Missing: 0.08 mm at most. Too much: 0.19 at most, at the edge of the neck opening. The hole pattern in the check comes from the look study, not from this drawing.
