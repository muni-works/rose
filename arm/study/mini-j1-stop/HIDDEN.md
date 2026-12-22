# Mini J1 end stop that can't be seen from outside (2026-12-22)

**Proposal: a smaller coiled spring inside the shoulder's present outline. It works if the arm may swing up behind the body.**
Cam doesn't want the 122 mm round part of [COIL.md](COIL.md), and J1 is an RS02. Everything here is calculated. Nothing is drawn, made or measured. Rose has checked the space on paper.

## The idea
In the old plan the falling arm was caught at 80° behind hanging, while it still had most of its speed. **If it may swing on to 120° behind, it climbs, slows down by itself and brings far less energy.** Then a small spring is enough.

Limp fall from +140° with 0.35 kg, arm straight. Same method as COIL.md:

| back end of the free range | body upright | leaning 10° back | leaning 20° back |
|---|---:|---:|---:|
| −80° (old plan) | 5.9 J | 7.6 J | 9.1 J |
| −110° | 2.7 J | 4.4 J | 5.9 J |
| **−120°** | **1.7 J** | **3.3 J** | **4.8 J** |

**New in these sums: a loose elbow.** The old ones kept the arm straight. With no power the elbow folds, and then more energy can reach the stop. The results below are the worst of both.

## Ideas compared
The arm may feel 28 N·m at most and bends at 42. J1 pushes with up to 9.35 N·m at 2.75 rad/s, its limits plus 10 %.

| | **A. Small coil** | B. Urethane blocks | C. Small coil, old range | D. Software only |
|---|---|---|---|---|
| Free range | −120 to +145° | −140 to +145° | −80 to +145° | any |
| Solid ends | −145 / +170° | about −152 / +157° | −105 / +170° | none |
| J1 software range | −115 to +140° | −135 to +140° | −75 to +140° | |
| Reach upward | 84 mm less than straight up, as in the old plan | same | same | full |
| Limp fall, arm feels, up to 10° back or 30° forward | **up to 19 N·m** | 18 to 33 N·m | up to 28 N·m | bends |
| Same, 20 to 30° back | up to 25 N·m | 31 to 40 N·m | **hits the solid end** at 30° | bends |
| Driven by J1 | up to 23° of 25° | bottoms out in the worst case | up to 22° of 25° | not stopped if the software is at fault |
| Size | about 102 mm across | about 95 mm across | as A | nothing |
| Verdict | **take this one** | too little margin | fallback if rose can't allow A's range | **no: nothing holds once the power is off** |

- **B** uses blocks about 19 mm long, squashed by 45 %, with ±25 % on stiffness (a guess).
- **C** was only run with a simple straight-line spring, so its figures are rougher, and without the ±10 %.
- **Springs beside the motor in the chest** don't fit (rose). **A slipping ring** has to be reset by hand after every fall.
- **Braking with the unpowered motor** may help, but nobody has measured it, so it isn't counted.

## A in numbers
| | |
|---|---|
| Wire | flat, 6.5 mm (radial) × 8.7 mm (along the axis), chrome-silicon |
| Coil | 36 mm mean radius, 634° (about 1¾ turns), about 25 mm tall |
| Sleeve inside | 29 mm radius, 0.8 to 1.5 mm off centre, greased |
| Lug / posts | push at about 42 / 46 mm from the axis |
| Travel | 25° at each end |
| Weight | about 0.18 kg of wire, about 0.3 kg per arm in all (estimate) |

At ±10 % stiffness, friction 0 to 0.15:

| case | travel of 25° | arm feels | wire stress |
|---|---:|---:|---:|
| limp fall, up to 10° back or 30° forward | up to 18° | up to 19 N·m | up to 850 MPa |
| limp fall, 20 to 30° back | up to 22.5° | up to 25 N·m | |
| driven by J1, gravity helping with 2.8 N·m | up to 23° | | |
| at the solid end | 25° | 30 to 40 N·m in the spring | **940 to 1,280 MPa** |

- **Wire stress is now 3 % under the 1,320 MPa we allow.** That limit rests on an assumed strength, so the spring's maker has to confirm it. With the sleeve 2.2 mm off centre it would be 1,324, so don't go past 1.5.
- **Load on J1's plate and bearing at the solid end:** about 960 N sideways at the lug, 870 N at the post, up to 0.9 kN on the sleeve and 40 N·m of turning. **The lug load is more than the 770 N of the old plan,** so the bearing test goes up with it.
- **Tight:** 2 × 25° of travel leaves 45° of the circle for lug, posts and wire ends. That is about 33 mm.

### Sizes tried
| mean radius, wire | across | stress at the solid end, worst | coil height | cable inside the sleeve |
|---|---:|---:|---:|---|
| 33 mm, 6.5 × 8 (first proposal) | 88 mm | 1,410 MPa, too high | 23 mm | doesn't fit |
| 33 mm, 6 × 10.2 | 88 mm | 1,295 MPa | 29 mm, too tall | doesn't fit |
| 35 mm, 6.5 × 8.4 | 92 mm | 1,320 MPa, no margin | 24 mm | 4 % spare |
| **36 mm, 6.5 × 8.7** | **94 mm, really 102** | **1,280 MPa** | **25 mm** | **8 % spare** |

## Does it stay hidden, and does the shoulder get longer?
- **Width: the shoulder's sleeve has to be about 102 mm outside,** from J1's face to about 34 mm out. Today it's drawn 93 to 98.
  - The widths of 88 to 94 mm above were too small: the lug has to pass the fixed posts, so the two can't share the same radius. The coil is 78.5 mm across, the lug reaches 87 and the posts 96. Then 1 mm of gap and a 2 mm wall on each side.
  - **This only works if the sleeve is also the spring's cover** and holds the pieces if it breaks. A separate cover inside would add about 4 mm.
  - It's round about J1's axis, so turning J1 uncovers nothing. The new chest collars are 85 to 97 mm at the seam and could grow to match (rose).
- **Length: no longer than now, on paper.** The cable goes back inside the coil's sleeve and needs no layer of its own. The coil is 4.5 mm taller than the old one, and that comes out of the 7.8 mm in reserve under J2's cover. About 3 mm stay free over J1's screw heads. Sheet, spring and shell tolerances could take about 2 of that (guess), so no wire may run there. The output screws become M4×40.
- **The price is a tight cable space:** 8 % spare length for a band 1.8 mm thick, 5 % at 2 mm. The old plan had 13 % at 2.5. So only the thin-walled wire works (M22759/32, 1.73 mm), wound to about 15 mm radius. **It has to pass a flex test over the full 315°.**
- **If the flex test fails:** a cable layer beside the coil, folded to half width. Then each shoulder gets about 2 mm longer, with 13 to 21 % spare length.

## What stays with the software
- Keep J1 within −115 and +140°, at 8.5 N·m and 2.5 rad/s in the motor itself.
- Lower the arm in time when J1 gets hot, before the motor cuts out.
- The start-up check of the spring moves to −123° and needs working out again. Bench or support only.
- J4's limit near the shoulder, as in COIL.md.
- **The spring alone covers the fall without power.** No software can.
- **Until it's fitted, the bench rule stays** ([MINI-BUILD.md](../../build/MINI-BUILD.md), step 0).

## Holding a broken spring
- **Energy: 8.4 J at 25°, and up to 9.7 J if the hard stop gives by 2°** (guess), at +10 % stiffness. **So size the sleeve for 12 J, not 10.** The wire weighs about 0.18 kg.
- If all of it went into half the wire, that piece would fly at about 16 m/s. How a real break goes isn't known, so it needs a test with a spring that is cut on purpose, behind a guard.
- **Outward:** the sleeve.
- **Inward:** the steel sleeve inside the coil. It also keeps pieces off the cable.
- **Toward the chest:** J1's plate. The cable slot passes under the coil, so it needs a cover a piece can't get through.
- **Toward the arm:** nothing yet. Part 2's floor is too narrow. **It needs a round steel disc, about 96 mm across, that turns with the arm and carries the lug.** Gap to the sleeve 1 mm all round, too small for the 6.5 × 8.7 mm wire. The six M4 output screws hold it. Its thickness has to come out of the 2 mm the cover has now.
- **Screw joint at the plate:** a step in the plate should take the sideways hit, so that the screws only hold the sleeve down. Screws alone aren't enough: if the sleeve gives by 2 mm, 12 J means about 12 kN at the peak. **Rose has to work out the wall, the step and the screws.**

## J2 against the sleeve
Calculated from the model on a 2 mm grid, shells included, one joint at a time:

| J2 | gap between upper arm and sleeve |
|---|---:|
| −180 to 0° | 10 mm or more |
| +5° (inward) | 5 mm |
| +7° | about 3 mm |
| +10° | touches, 0.5 mm |

- **J2's software limit inward: +5°** (coordinator, 2026-12-22), as long as rose's poses, the sit and the walk don't need more. Before, +10 to +15° was assumed. The poses planned so far use 0° or further out.
- **Without power, J2 has nothing that stops it there.** The arm must never lean on the spring's cover, so J2 gets its own stop at +7° (coordinator, 2026-12-22).
- The forearm without a gripper stays clear of the sleeve. With one it isn't checked, so J4's limit from COIL.md stays.

### J2's own stop
Calculated, not drawn. The arm may feel 28 N·m and bends at 42. With 0.35 kg, elbow straight or loose, body upright. The shoulder is tilted by 10°, so the arm hangs straight down at J2 −10°.

**A plain hard stop at +7° isn't enough.** The arm can only take about 1 J before it bends.

| J2 when the power goes | energy at +7° | hard stop, arm feels | **soft from −3°, solid at +7°** |
|---|---:|---:|---:|
| −40° | 0.6 J | 29 N·m | **15** |
| −50° | 1.2 J | 37 N·m | **20** |
| −60° | 2.0 J | 44 N·m, bends | **23** |
| −70° | 2.9 J | 54 N·m, bends | **28** |
| −90°, arm straight out sideways | 4.9 J | 71 N·m, bends | 35 to 40, over the limit |
| −130° and higher | 9 J and more | bends | **bends** |

| J2 driven inward at 13.2 N·m (limit + 10 %) | hard stop, arm feels | soft from −3° |
|---|---:|---:|
| 2.75 rad/s | 43 N·m, bends | **22** |
| 4 rad/s | bends | 31 to 42 |
| 7.6 rad/s, no speed limit | bends | **bends** |

- **Proposed: a soft stop from −3 to +7°,** reaching 38 to 46 N·m at its solid end.
- **It costs range:** J2's software limit then is −4° instead of +5°. The carry, low-torque and sit poses are all further out (−10 to −45°). Rose has to say whether the walk or anything else needs more.
- **J2 needs a speed limit in the motor too:** 2.5 rad/s, like J1.
- **Even then, no arm raised more than 60° outward** (J2 below −60°) unless it can't fall. Losing power from straight out sideways brings more than the limit, and from above that the arm bends.
- **Not counted:** near the body the hand may hit the hip before J2 reaches its stop.

**Do the 3° to the sleeve hold?** The solid end is at +7°, contact at +10°.

| | degrees |
|---|---:|
| setting the stop with shims at assembly | 0.3 |
| sleeve off centre or out of round, 0.5 mm | 0.5 |
| arm's shell, 0.5 mm | 0.5 |
| play and tilt in J1's and J2's bearings (guess) | 0.3 |
| parts bending at 42 N·m (rough) | 0.3 |
| **all at once** | **1.9** |

- **Yes, with about 1° to spare, but only if the stop is set with shims.** Bolt holes and bends alone could be off by about 1.4° instead of 0.3, which uses up all 3°.
- Bearing play has to be measured on a real RS02.
- **Where:** a block on each of part 3's side plates that meets the edge of part 2's cheek, about 38 mm below J2's axis, inside the drum. That's about 550 N per side and 6.6 mm of travel. Whether a spring or urethane fits there isn't worked out.

## Rose's answers (on paper, 2026-12-22)
- **Swing to −145°: clear of the robot itself,** elbow straight or bent 110° either way, for two of the three new chest shapes. Nearest: chest 34 mm, thighs and pelvis 86, head and neck 92. The shoulder joint keeps about 20 mm to the chest.
- **Not released for use in the support.** The arm may touch the straps, and the lifting eyes aren't placed yet. The frame needs 0.8 m free on each side.
- **Plate: 4 mm of 6061-T6 proposed** instead of 5052-H32. **The margin is open.** Rose's first sum gave 2.0, but it spread the load over 48 mm, and the post is only about 16 mm wide and pushes about 21 mm above the plate. Rose is calculating it properly, with slot and holes. **Not accepted until then** (coordinator).
- **Cable slot:** 12 mm wide, from 25 to 45 mm radius at +90°. The sleeve stands across it: no sleeve screw there, and the post at least 30° away. RobStride's STEP shows the motor's front face flat from 22.5 to 38.7 mm; check it on a real one.
- **Sleeve: 102 mm is fine, and it's also the spring's cover.** Its wall and material are still open; 2 mm is a placeholder.
- **Not checked:** an arm folding sideways at J2 or J3, and the third chest shape.

**Where a hand can get caught when the limp arm swings back to −145°:** between the upper arm and the back of the chest, neck or head, between the arm and the support's frame or straps, and inside the folding elbow.

**Keep-clear stays at 1.5 m on rose and 1 m on the bench.** The arm now also comes up behind the robot, so nobody stands there.

## Not covered
A robot that is falling over, the arm folding sideways at J2 and J3, a broken spring, and hits on something else during the swing. The elbow was simulated in one plane, with its own stop at 110°. The motor's rotor inertia is still a guess.
