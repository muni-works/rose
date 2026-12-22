# Mini J1 end stop that can't be seen from outside (2026-12-22)

**Proposal: a smaller coiled spring inside the shoulder's present outline. It works if the arm may swing up behind the body.**
Cam doesn't want the 122 mm round part of [COIL.md](COIL.md), and J1 is an RS02. Everything here is calculated. Nothing is drawn, made or measured, and rose hasn't checked the space yet.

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
| Driven by J1 | up to 22° of 25° | bottoms out in the worst case | up to 22° of 25° | not stopped if the software is at fault |
| Size | about 88 mm across | about 95 mm across | as A | nothing |
| Verdict | **take this one** | too little margin | fallback if rose can't allow A's range | **no: nothing holds once the power is off** |

- **B** uses blocks about 19 mm long, squashed by 45 %, with ±25 % on stiffness (a guess).
- **C** was only run with a simple straight-line spring, so its figures are rougher, and without the ±10 %.
- **Springs beside the motor in the chest** don't fit (rose). **A slipping ring** has to be reset by hand after every fall.
- **Braking with the unpowered motor** may help, but nobody has measured it, so it isn't counted.

## A in numbers
| | |
|---|---|
| Wire | flat, 6.5 mm (radial) × 8 mm (along the axis), chrome-silicon |
| Coil | 33 mm mean radius, 634° (about 1¾ turns), about 23 mm tall |
| Sleeve inside | 26 mm radius, about 1.5 mm off centre, greased |
| Lug / posts | push at about 39 / 42 mm from the axis |
| Travel | 25° at each end |
| Weight | about 0.15 kg of wire, about 0.3 kg per arm in all (estimate) |

At ±10 % stiffness, friction 0 to 0.15:

| case | travel of 25° | arm feels | wire stress |
|---|---:|---:|---:|
| limp fall, up to 10° back or 30° forward | up to 18° | up to 19 N·m | up to 950 MPa |
| limp fall, 20 to 30° back | up to 22° | up to 25 N·m | |
| driven by J1, gravity helping with 2.8 N·m | up to 22° | | |
| at the solid end | 25° | 30 to 40 N·m in the spring | **1,040 to 1,410 MPa** |

- **Load on J1's plate and bearing at the solid end:** about 1,040 N sideways at the lug, 1.0 kN on the sleeve and 40 N·m of turning. **The lug load is more than the 770 N of the old plan,** so the bearing test goes up with it.
- **Not good enough yet:** at the solid end the stiffest spring is about 7 % over the 1,320 MPa we allow, which itself rests on an assumed strength. A thinner, taller wire or a little less travel should fix it.
- **Tight:** 2 × 25° of travel leaves 45° of the circle for lug, posts and wire ends. That is about 30 mm.

## Does it stay hidden?
- **Width, on paper:** the coil is 73 mm across and its lug and posts bring it to about 88. The chest's collar is about 83 mm across, J2's cover 86 to 100. So it would sit under the sleeve that already covers this gap in rose's picture.
- **Depth is the problem.** The cable no longer fits inside the coil's sleeve. It needs its own layer beside the coil, about 9 mm tall. There it has room to spare: 28 % spare length even with ordinary 3 mm silicone wire.
- **Each shoulder may get about 5 mm longer.** Coil and cable need about 33 mm. There are 20 now, plus 7.8 in reserve under J2's cover. A band folded to half its width could save about 4 mm.
- **Fallback:** a 5 mm longer shoulder is a change to the outline, but not a disc.

## What stays with the software
- Keep J1 within −115 and +140°, at 8.5 N·m and 2.5 rad/s in the motor itself.
- Lower the arm in time when J1 gets hot, before the motor cuts out.
- The start-up check of the spring moves to −123° and needs working out again. Bench or support only.
- J4's limit near the shoulder, as in COIL.md.
- **The spring alone covers the fall without power.** No software can.
- **Until it's fitted, the bench rule stays** ([MINI-BUILD.md](../../build/MINI-BUILD.md), step 0).

## Questions for rose
1. **May the limp arm swing back and up to −145°?** Straight and with a bent elbow: chest, head, back, neck, and the support's straps and frame. −115° was checked for the old plan.
2. Is 88 mm hidden under the sleeve all the way round, also when J1 turns?
3. Can each shoulder be 5 mm longer? If not, can the motor sit deeper in the chest?
4. Can J1's plate take 1,040 N and 40 N·m?

**Keep-clear stays at 1.5 m on rose and 1 m on the bench.** The arm now also comes up behind the robot, so nobody stands there.

## Not covered
A robot that is falling over, the arm folding sideways at J2 and J3, a broken spring, and hits on something else during the swing. The elbow was simulated in one plane, with its own stop at 110°. The motor's rotor inertia is still a guess.
