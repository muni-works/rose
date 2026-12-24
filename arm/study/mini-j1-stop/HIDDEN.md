# Mini J1 end stop that can't be seen from outside (2026-12-22)

**Proposal: a smaller coiled spring inside the shoulder's present outline. It works if the arm may swing up behind the body.**
Cam doesn't want the 122 mm round part of [COIL.md](COIL.md), and J1 is an RS02. Everything here is calculated. Nothing is drawn, made or measured. Rose has checked the space on paper.

**Proposed since: turn this stop 40° forward, free −80 to +185°,** so the arm reaches straight up ([arm range](../arm-range/README.md)). Not decided. The figures below are for −120 to +145°.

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
- **Toward the arm:** nothing yet. Part 2's floor is too narrow. **It gets a round steel disc, about 96 mm across, that turns with the arm and carries the lug** (coordinator, 2026-12-22). It stays hidden inside the sleeve. Gap to the sleeve 1 mm all round, too small for the 6.5 × 8.7 mm wire. The six M4 output screws hold it.
  - **Its thickness has to come out of the hub under it, not go on top.** Then the clamped length stays about 34 mm (36 with the [5 mm plate](#roses-answers-on-paper-2026-12-22), which also needs longer screws). 2 mm on top would cost 2 mm of thread.
  - **Preload:** the long screws stretch about 76 µm at 4 kN, so one more joint that settles by 3 µm (guess) costs about 4 %. That's fine.
  - **Friction alone doesn't hold the lug's 40 N·m.** Six screws at 2.5 to 4 kN hold 27 to 43 N·m (friction 0.15, guess). So three 4 mm dowel pins go through part 2 and the disc, about 1.1 kN each. **The RS02's output already has the holes: three of 4.0 mm, 12 mm from the axis, 5.5 mm deep** (RobStride's drawing and STEP). Nothing in the motor gets drilled. About 4 × 40 mm. Measure the holes on the first motor. Accepted on paper (coordinator, 2026-12-22).
  - **Weight:** about 0.1 kg at 2 mm. That may not be in the 0.3 kg above.
- **Screw joint at the plate:** a step in the plate should take the sideways hit, so that the screws only hold the sleeve down. Screws alone aren't enough: if the sleeve gives by 2 mm, 12 J means about 12 kN at the peak. **Rose has to work out the wall, the step and the screws.**

## J2 against the sleeve
Calculated from the model on a 2 mm grid, shells included, one joint at a time:

| J2 | gap between upper arm and sleeve |
|---|---:|
| −180 to 0° | 10 mm or more |
| +5° (inward) | 5 mm |
| +7° | about 3 mm |
| +10° | touches, 0.5 mm |

- **J2's software limit inward: −4°** (coordinator, 2026-12-22; rose agrees). Rose's poses go no further in than about −10°. The walk doesn't exist yet and takes −4° as a fixed condition. **Until J2's stop is fitted, +5° is the absolute limit.**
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

- **Decided (coordinator, 2026-12-22): a soft stop from −3 to +7°,** reaching 38 to 46 N·m at its end, with a firm metal end at +7°.
- **J2's motors get a 2.5 rad/s limit,** like J1, written and read back at every start ([MINI-POWER.md](../../build/MINI-POWER.md)).
- **For the first tests, no arm more than 60° outward** (J2 below −60°), also not in the support: it can fall there too. What it would take to allow more: [below](#what-a-stronger-arm-would-cost).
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
- **Where:** a block on each of part 3's side plates that meets the edge of part 2's cheek, about 38 mm below J2's axis, inside the drum. That's about 550 N per side and 6.6 mm of travel. Comparison of spring and urethane below.
- **Set it with shims at assembly,** with a gauge or a measured angle ([MINI-BUILD.md](../../build/MINI-BUILD.md), step 6). Play is measured on the first motor before the stop is final.

#### Spring or urethane
Calculated with today's arm and 0.35 kg, worst of straight and loose elbow. **The urethane factors are assumptions, not data-sheet values.** The set follows from the 22 to 30 % that data sheets give for compression set.

| soft part | from −60° | from −90° |
|---|---:|---:|
| **steel spring, −10 to 60 °C, first or second hit** | **21 N·m** | **35** |
| urethane, 25 °C, new | 21 | 35 |
| urethane, −10 °C, 1.5 to 3 times as stiff | 25 to 32 | 39 to 49, bends |
| urethane, 60 °C, 0.7 times as stiff, 1.5° of set | 18 | 56, bends |
| urethane, 25 °C, second hit before it has recovered 2° | 21 | 51, bends |
| urethane, 60 °C, aged, second hit | 26 | 61, bends |
| **soft part missing, metal end only** | **44, bends** | **71, bends** |

- **Take the steel spring** (accepted on paper by the coordinator, 2026-12-22). Its stiffness changes by only a few percent with temperature, it doesn't take a set if it isn't overstressed, and a second hit finds it as it was.
- **It only just fits, on paper:** at 34 mm from J2's axis, one spring per side, 3.2 mm wire, 16 mm outside, 27 mm long, 620 N, about 850 MPa. It ends 1 mm inside the drum. Not checked against part 2's cheek or the cable.
- **Urethane is the fallback, and only up to 60° outward.**
- **The metal end keeps the arm off the cover even without the soft part, but it doesn't save the arm:** from about −45 to −55° on it bends. So the soft part is checked before each session. **Without it no arm goes more than 40° outward** (coordinator, 2026-12-22). The metal end has to take about 0.95 kN per side.

#### What a stronger arm would cost
For a limp fall with 0.35 kg, soft stop in place. **Block-model sums, about ±20 %; the numbers still fall a little with a finer mesh.**

**What bends first: part 4 at about 41 N·m (31 to 37 with more careful figures, see below),** at the screw holes on J3's output, when J3 is turned by 90°. With J3 straight it's 47. Part 5 follows at about 50 and part 3 at about 49.

| | today | **safe from straight out (−90°)** | safe from the highest pose |
|---|---:|---:|---:|
| arm feels | 21 N·m from −60° | 35 to 40 | 85 to 105 |
| has to hold, with 1.5 in hand | 32 | 60 | 130 to 160 |
| part 3, two pieces | 3.2 mm | 4.8 mm, +79 g | 9.5 mm, +347 g |
| part 4 | 6.35 mm | 9.5 mm, +48 g | 12.7 mm and 12 mm taller, +145 g |
| part 5 | 6.35 mm | 9.5 mm, +57 g | 12.7 mm and 12 mm taller, +158 g |
| **weight per arm** | | **+0.18 kg** | **+0.65 kg** |
| thicker by | | about 3 mm at each part | about 6 mm at each part |
| J1 holding 0.35 kg straight out | 6.3 N·m | 6.5 | 7.1, of 8.5 allowed |

- **Straight out looks possible.** Not with today's parts: the arm would feel 35 N·m, and with the more careful figures below it may bend from 31 on.
- **The highest pose doesn't look sensible.** The spring would have to end at 110 to 130 N·m, three times as strong. Part 2, J1's plate, the screws and the RS02 bearings would have to follow, and RobStride gives no tilting load for those.
- **9.5 mm sheet can't be bent at SendCutSend:** it stops at 6.35 mm ([bend table](https://sendcutsend.com/bending-calculator/), 2026-12-22). OSH Cut lists bending for it, but gives no radius or flange.
- **Better: the same shapes milled from 6061-T6.** Calculated with its guaranteed yield of about 240 MPa (35 ksi, from supplier listings), not the typical 276. A fall from straight out needs 60 N·m; the target is 75 (coordinator):

| milled 6061-T6 | thickness | grows | yields at | more weight |
|---|---|---|---:|---:|
| part 3, two pieces | 3.6 mm instead of 3.2 | 0.4 mm outward and toward the elbow | 84 N·m | 19 g |
| part 4, plate on J3 | 9.6 mm instead of 6.35 | 3.3 mm toward the elbow | **78** | 38 g, both plates |
| part 4, plate on J4 | 8 mm instead of 6.35 | 1.7 mm outward, away from J4 | | |
| part 5, plate on J4 | 7.2 mm instead of 6.35 | 0.9 mm outward, toward the forearm shell | 84 | 15 g |
| **per arm** | | | **78** | **about 70 g** |

  - **An earlier version said 15 g and 70 N·m. That was too good:** it used the typical strength and too coarse a mesh.
  - **Interchangeable with the bent parts:** same holes, and every face that touches a motor or spacer stays where it is. What changes: the cable at J3 moves about 2 mm toward the elbow, J3's output screws become M4×16 with 4.8 mm of thread, part 4's countersinks go 1.7 mm deeper so that M3×10 stay.
  - **Inner corners: 6 mm radius, 3 mm at least; part 3 keeps its 3.2 mm.** In part 4 the corner sees 40 to 49 MPa and in part 5 43, both less than the screw holes. In part 3 the corner is among the most loaded places, and the 84 N·m include it. **No sharp corners.**
  - **The screw holes decide, and that's where this method is weakest** (±20 %, so 78 could be 62). **Before an arm may go straight out sideways:** load one milled part 4 with 60 N·m sideways, turned by 90° at J3, three times. No lasting bend over 0.1 mm at the end.
- **The bent 5052 parts look weaker the same way.** The 41 N·m use a typical yield of 193 MPa. OSH Cut lists 179, and the guaranteed value is about 159 (from memory, check it). With a finer mesh part 4 then bends at **31 to 37 N·m**. A fall from −60° brings up to 23, so the 60° rule still holds, with 1.3 to 1.6 in hand instead of 1.8. **Without the soft part, the arm may bend from about −45° on, not −55°.** The same goes for J1's stop: 19 N·m in a limp fall, 25 leaning back 20 to 30°, against 31 to 37.
- **Corrected 2026-12-22: the room toward the shells was calculated too large.** Parts 3 and 5 run into the shells' walls already as drawn ([list](../../build/MINI-BUILD.md), "Shells"), so the shell figures here are too good.
- **Room if it's thicker sheet after all:** part 5 at 9.5 mm would stick into the forearm shell by up to about 2 mm, part 4 would come within about 1 mm of the cable, and part 3 at 4.8 mm within about 1 mm of the turret and into the upper shell. So the shoulder would get about 3 mm wider.
- **Not checked for either way:** bearings, screws and part 2.
- **An empty arm** feels up to 25 N·m from −80° and 28 from −90°, so it stays within the limit. From the highest pose it bends too (56 to 69).
- **The unpowered motor's own braking isn't counted.** RobStride mentions "a certain damping force" for the RS00 and a damping switch for the RS02, but gives no figure.

## Rose's answers (on paper, 2026-12-22)
- **The shoulders go 10 mm further out on each side** (Cam, 2026-12-22): J1's front face moves from y 99.5 to **y 109.5**, z 206 and the 10° tilt stay. Before, the motor's back cut into the chest rail and came within 1.0 mm of the pack. Now 1.2 to 1.7 mm are left to the closed rail after tolerances, on paper (rose). Range, loads and the stop don't change with it.
- **Don't finish the plate yet.** The chest is planned 24 mm deeper than E and about 5 mm wider. That's a direction, not a size: Cam wants to see the whole robot first. **The clearances below are for the old shoulder and at most 20 mm more depth,** so the swing, J2's inward limit and the sit have to be checked again with the final sizes.
- **Swing to −145°: clear of the robot itself,** elbow straight or bent 110° either way, with the chest Cam picked (E). Nearest: chest 34 mm, thighs and pelvis 86, head and neck 92. The shoulder joint keeps about 20 mm to the chest.
- **Not released for use in the support.** The arm may touch the straps, and the lifting eyes aren't placed yet. The frame needs 0.8 m free on each side.
- **Plate: 5 mm of 6061-T6 proposed.** It started as 4 mm. **The post needs a foot 30 mm long:** then the margin is 2.3 to 2.6, with slot and holes (rose, block model). With the bare 16 mm post it's only 1.3 to 1.4. **The foot fits only to one side** (by hand): 30 mm take 37° of the 45°, and on one side of the post the lower wire end swings by just above the plate. On the other side the wire end is higher, so the foot can go there if it stays under about 12 mm tall. It clears the lug, which turns further in. **So the plate becomes 5 mm** (rose, 2026-12-22): with the one-sided foot 2.9 at the post, 2.9 for the 12 kN hit, about 1.4 if both come at once. At 4 mm that would be about 1.0. Partly by hand, and the frame behind the plate isn't checked. It weighs about 25 g more per side (estimate). A 2 mm step takes the sideways hit, and the sleeve needs at least 6 screws, none across the slot. **5 mm agreed on paper, but the margin of 1.4 with both loads at once isn't accepted before rose's full calculation** (coordinator, 2026-12-22). Rose confirms that both can come together. Open with rose: the frame behind it with 12 kN, and that full calculation.
- **The shoulder gets 1 mm longer because of it.** The tolerance sum (single values are estimates):

| | free with 5 mm plate | all tolerances against us | left | with 1 mm more |
|---|---:|---:|---:|---:|
| J1's screw heads to J2's shell | 2.1 mm | 1.6 | 0.5 | 0.9 |
| coil between plate and disc | 1.0 mm | 0.6, **and the coil grows 0.6 when it's wound up** | **−0.2, it jams** | 0.4 |

  - Heads: hub 0.05, two floors 0.1 each, bend 0.38, holes 0.13, shell print 0.3, shell seat 0.3, bearing and sag 0.2.
  - Coil: its own height 0.3, plate, disc and motor face 0.1 each.
  - **So 0.6 mm go to the coil and 0.4 mm to the heads.** J2's axis moves out by 1 mm, the sleeve gets 1 mm longer.
  - **The output screws become M4×45, shortened to 42 mm:** 6.2 mm of thread out of at least 7. M4×40 would reach only 4.2.
- **Cable slot:** 12 mm wide, from 25 to 45 mm radius at +90°. The sleeve stands across it: no sleeve screw there, and the post at least 30° away. RobStride's STEP shows the motor's front face flat from 22.5 to 38.7 mm; check it on a real one.
- **Sleeve: 102 mm is fine, and it's also the spring's cover.** Its wall and material are still open; 2 mm is a placeholder. Rose now plans aluminium.
- **Chest up to 20 mm deeper** (10 front, 10 back): sleeve, J2 stop and cable slot don't change as long as J1's axis and plate stay where they are. They do, and the swing keeps its 34 mm to the chest, because the closest place is at its side (rose).
- **Not checked:** an arm folding sideways at J2 or J3.

**Where a hand can get caught when the limp arm swings back to −145°:** between the upper arm and the back of the chest, neck or head, between the arm and the support's frame or straps, and inside the folding elbow.

**Keep-clear stays at 1.5 m on rose and 1 m on the bench with an empty hand, and [2.5 m from the shoulder](../../build/MINI-POWER.md#something-in-the-hand-25-m) with anything in it.** The arm now also comes up behind the robot, so nobody stands there.

## Not covered
A robot that is falling over, the arm folding sideways at J2 and J3, a broken spring, and hits on something else during the swing. The elbow was simulated in one plane, with its own stop at 110°. The motor's rotor inertia is still a guess.
