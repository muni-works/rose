# Head and egg: two options (Cam's call, nothing chosen)

**What was intended:** the overlap was deliberate, the opening was never designed. The README says "no neck" and "a smaller paper egg pressed into the front"; the old `model.py` says "a short neck pitch joint buried at the front of the egg". No file, render or commit shows an opening.

**Also wrong today:** in the probe pose (neck 50°, head 30°) the bill goes about 30 mm into the egg.

| | A: socket | B: neck |
|---|---|---|
| render | ![A](renders/head-a-socket.png) | ![B](renders/head-b-neck.png) |
| change | closed cup in the shells, head stays put | head 50 mm forward and 18 mm up on a black neck, slot with a gaiter |
| look | nearly the same, thin gap around the head | visible neck, so "no neck" goes |
| joints | **neck pitch dropped**, 12 servos | all three kept |
| motion | head pitch -20 to 20°, yaw ±25°. At 25° the bill touches the belly | neck -10 to 50°, head -20 to 30°, yaw ±25°, bill clear |
| space used inside the egg | 137 cm³ | 26 cm³, plus the neck servo |
| cost | no desk probing; the head must come off before the cap | longer; small balance shift, not calculated |

If probing the desk matters, B is the better one, and it frees the most room. A is the one to pick for the look.

Not checked: servo mounts, wiring, cap removal, whether B's bill reaches the desk, and the packing search with either option. A's cup comes within 0.1 mm of the head at the ends of its travel, so it needs to grow about 1–2 mm.

Models: `loon/head-options.loon`, `loon/head-a-socket.loon`, `loon/head-b-neck.loon`. The approved look (`loon/kywy.loon`) and the printable parts are unchanged.
