# Handle for the hoist

**DO NOT MAKE.** Calculated, nothing built or tested. Drawing: [`handle.loon`](handle.loon). **Nothing hangs from the robot until this is made and tested with weights.** For the hoist only, nobody carries the robot by it.

- **Shape:** one piece, milled from 7075-T6, 100 mm wide, **75 g.** A low arched bar behind the neck, 12 x 12 mm with rounded edges, in the shell's colour. Its outermost point is 3 mm further back than the back of the chest. Milled because base, posts and bar are one part without a weld.
- **Openings:** 36 mm in the middle for the hoist's strap, 16 mm on each side for the second strap, one leg each. Each side has its own two posts and two screws, so the second strap doesn't depend on the middle of the bar.
- **Screws:** the four rear M5 of the neck bracket, now M5x30 class 8.8 with low round heads, through handle, upright and bracket, nuts inside. No new holes. They go in before the cover.
- **Margin to yielding** at 2.4 kN, 1 mm blocks, average of the worst 20 mm3, screw spots left out. Goal 1.5:

| Pull | Handle | Rear upright | Neck bracket |
|---|---:|---:|---:|
| Middle, straight up | 3.3 | 5.3 | 3.4 |
| Middle, 20 degrees forward | 2.6 | 4.4 | 2.1 |
| All of it on one outer opening, 20 degrees forward | 2.2 | 3.3 | **1.56** |

  45 degrees back and 30 degrees sideways are gentler (2 mm blocks). Worst screw: 1.6 kN sideways, and about 3 kN more pull from the tilting, by hand; an M5 8.8 yields at about 9 kN.
- **Strap:** at most 30 mm wide and 2.5 thick, in the outer openings 15 wide and 1.5 thick, 24 kN breaking load, not ordered. **Strap and hoist together 30 to 100 N/mm:** softer stretches more than 10 mm under the robot, stiffer wasn't simulated and may pull more than 2.4 kN.
- **The 2.4 kN comes from falls with the strap at the middle of the neck,** not at this bar 71 mm behind it. Not simulated again yet.
- **Head:** the robot hangs about 12 degrees forward. The strap then passes the head with 16 mm of air, 4 mm with the head nodded all the way back, at any turn. **While standing the hoist has to be at least 25 cm behind the handle per metre of height above it,** otherwise the strap touches the head.
- **Cover:** the hollow round the bar is in [`chest_cover.loon`](chest_cover.loon). Narrowest spot for the strap, between the bar's lower edge and the cover over the screw heads: 3.2 mm in the middle, 1.8 in the outer openings.
