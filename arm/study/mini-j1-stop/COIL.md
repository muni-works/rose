# Mini J1 end stop: one coiled spring around the axis (2026-12-22)

**Not chosen: Cam doesn't want a visible round part on the shoulder (2026-12-22).** The next proposal is a smaller coil of the same kind, [HIDDEN.md](HIDDEN.md). This page stays for how the spring works, the inspection rules and the cable.

**Works on paper with margin, if J1's range moves:** soft ends at −80° and +145° instead of −65° and +175° (accepted by the coordinator and rose, 2026-12-22). It also needs flat wire and a guide sleeve set off centre. Nothing is drawn, made or measured. No drawing before Cam has chosen J1's motor and the chest.
It replaces the straight springs in [COMPARE.md](COMPARE.md), which don't fit in the chest. The arm still may feel 28 N·m at most and bends at 42.

## How it works
- The spring sits around J1's axis, between J1's face and the J2 motors. The shoulder gets no wider.
- J1 turns freely from −80° to +145°; the software stops it 5° earlier. Past either end, a lug on the arm pushes one leg of the spring while the other leg rests on a fixed post.
- **Both directions wind the coil tighter,** never looser. At 35° it is about 2.6 mm smaller in radius, so the sleeve inside must leave room or the coil locks onto it.
- **The side force always points the same way, whichever end is hit.** So the sleeve is set off centre until it almost touches the coil there. That takes out the slack without preload.

## Sizes
| | |
|---|---|
| Wire | flat, 5.5 mm (radial) × 7.5 mm (along the axis), chrome-silicon spring steel |
| Coil | 44 mm mean radius, 594° (about 1.65 turns), about 20 mm tall, about 0.16 kg |
| Sleeve | radius 4 mm smaller than the inside of the coil, 2.8 to 3.6 mm off centre, greased |
| Lug / posts | push at about 50 mm / 57 mm from the axis |
| Travel | 35°, so solid ends at −115° and +180° |
| Cover | about 61 mm radius |
| Added weight | about 0.3 kg per arm (estimate) |

## Results
Large-movement model of the coil with the sleeve as a contact. Covers ±10 % on stiffness, friction from 0 to 0.15, and the body upright, 30° forward or 10° back.

| case | travel, solid end at 35° | arm feels | stress in the wire |
|---|---:|---:|---:|
| Limp fall from +140° with 0.35 kg | up to 28.0° | **up to 23.8 N·m** (target 26) | up to 940 MPa |
| Driven by J1: 9.35 N·m, 2.75 rad/s | **up to 29.7°** (5.3° left) | | up to 900 MPa |
| At the solid end | 35° | | up to 1,310 MPa |

**The body leaning back is the bad direction.** At 20° back the limp fall gives 29 N·m and 31°, at 30° back 32 N·m and 34°, still under the 42 that bends the arm. At 30° back the driven arm just touches the solid end. A robot that is falling over isn't covered.

### Why the ends move
The first version kept −65° and +175°. It had only 0.5° left in the worst driven case, at ±7 %, and its limp fall was worked out for an upright body only.
- **Back end further out:** the falling arm climbs higher before it meets the spring, so it brings less energy. Upright 5.9 J instead of 8.9.
- **Top end lower:** past +180° gravity helps J1 push into the stop. Below that it mostly works against it.

| soft ends | J1 limits | what happens at ±10 % and 26 N·m |
|---|---|---|
| −65° / +175° | 2.5 rad/s, 8.5 N·m | needs a solid end at 52°. No room for that |
| −65° / +175° | 2.2 rad/s, 7 N·m | still needs 46°, with only 20° of the circle left for posts and lug |
| −65° / +150° | 2.5 rad/s, 8.5 N·m | needs 41° |
| −75° / +150° | 2.5 rad/s, 8.5 N·m | needs 38° |
| **−80° / +145°** | **2.5 rad/s, 8.5 N·m** | **needs 33°, 35° chosen** |

- **What it costs:** J1 stops at +140°. The hand then reaches 84 mm less high than with the arm straight up. Nothing rose plans needs more: sitting and getting up use hanging arms. If the robot is ever meant to push itself up from the floor, look at it again.
- **2.2 rad/s and 7 N·m isn't worth it.** Normal arm swing peaks at 2.2 rad/s, so nothing would be left, and a limit 10 % low would clip it. A quick 90° move takes 1.07 s instead of 0.94, so the 1 s sit no longer works. 7 N·m less 10 % is 6.3, exactly what 0.35 kg straight out needs, so J1 could hold it but not lift it.
- **A lower limit only near the ends** would have to be switched by software during a move, so the same fault can defeat it. Not counted.

### Notes
- **Round wire is out,** its stress is about a quarter higher.
- **±10 % has to be measured** on the arm's lever before a spring is fitted.
- **Strength of the wire isn't confirmed.** Assumed: 1,650 MPa tensile, from memory. One spring maker's sheet allows 80 % of that in bending for chrome-silicon, 1,320 MPa. The maker has to give the real figure.
- **Wear:** guessed at 100 falls with 10 swings each, about 1,000 hits at up to 57 % of the assumed strength. That should be fine; there's no fatigue data behind it yet. Replace the spring after any hit on the solid end.
- **Not in the model:** the tilt from the legs sitting at different heights, coils rubbing on each other, stress where the legs bend off, how fast the hit is.

## Heights
From J1's front face outward, with a 4 mm plate. Rough, nothing is drawn.

| | mm |
|---|---:|
| plate (rose, planning value) | 0 to 4 |
| coil | 4.5 to 24.9 |
| cover | to 26.9 |
| part 2's two floors, turning | 27.4 to 33.7 |
| J1 screw heads | to 37.7 |
| J2's shell starts | 45.5 |

- **Plate screws: 9 × M3×10, countersunk.** They reach 6 mm into threads that are 8 mm deep. Raised heads would sit under the sleeve's foot. M3×12 would touch the bottom.
- **Output screws: M4×35** through the hub reach 5.3 mm into threads at least 7 mm deep.
- **4 mm isn't final:** rose's sum covers the post only, about 96 MPa against 193. The sleeve, the arm's weight, the slot and the way to the side rails are still missing.

## Forces for the fixed plate
Highest values, at ±10 % and dry.

| | limp fall | at the solid end |
|---|---:|---:|
| lug on the leg, also the side load on J1's bearing | 470 N | 770 N |
| post | 420 N | 680 N |
| sleeve | about 0.8 kN | 1.1 kN, pointing to about −150° (backward and up) |
| turning the plate | 24 N·m | 39 N·m, 42 if the arm hits solid |

**RobStride gives no limit for that side load.** It goes on the bench list.

## If the spring breaks
**One break removes the stop at both ends.** A limp fall then bends the arm.
- **Energy in it:** none at rest, because there's no preload. About 5 J in a limp fall and up to 12 J at the solid end. The sleeve holds the coil from inside, and a closed cover has to hold the pieces. Never push an arm into its stop by hand to look at it.
- **Start-up check (proposed):** with people clear, turn J1 slowly to −83° with an empty gripper and the elbow bent 90°, torque limited to 8 N·m. A good spring pushes back with about 4 N·m there, on top of about 3 from gravity. (With the arm straight, 8 N·m could be too little to get there.) Much less means broken, loose or missing. One end is enough, because a break shows at both, so the arm never has to go up for this.
- **It doesn't find a small crack.** That needs a look at the spring and a replacement after a set number of hits. The arm also needs room to turn that far, so the check only works on the bench or hanging in the support.
- **If the check fails:** power off, arm hanging, a person inspects it, because a loose piece can jam J1. After that only the rule for work without springs applies ([MINI-BUILD.md](../../build/MINI-BUILD.md), step 0).

## Inspect before the arm moves again
Power off, arm hanging, a person looks at the spring, its legs, the posts, the lug and the cable band, and turns J1 by hand to feel for play:
- after any limp fall or hard hit into the stop. **After a hit on the solid end, replace the spring.**
- **after the robot fell over, or lost power while leaning back more than 10°.** The arm may then have felt up to 32 N·m instead of 26 (calculated to 30° back), or more in a real fall. Check the arm itself for bends too, first at part 4's screw holes.
- after a failed start-up check.

## The cable across J1
J1 turns 295° between its solid ends and has no bore, so the wires need a coil. **Best place, on paper: inside the spring's sleeve.** The round part then stays at 122 mm.
- **How:** the wires lie side by side in a flat band, wound around the 29 mm hub like a clock spring, about 2¼ turns. There is room from 14.5 to 31 mm radius and about 20 mm of height.
- **It fits up to a band 2.5 mm thick,** with 13 % spare length and about 0.35 m of cable. At 3 mm only 6 % is left.
- **So it needs thin-walled wire.** 16 AWG with ETFE insulation, M22759/32, is 1.73 mm thick ([NASA parts list](https://nepp.nasa.gov/npsl/Wire/22759/22759_32.htm)). Ordinary silicone wire of that size is about 3 mm. The band is then about 9 mm wide: two 48 V wires, two CAN wires, one bonding wire.
- **Tightest bend: about 16 mm radius,** 9 times that wire's diameter. Nothing I found says this wire is made for constant bending. **It needs a flex test over the full 295° before anyone relies on it.**
- **Way in:** a slot in J1's plate, 12 mm wide, from 31 to 45 mm radius at +90° (forward). The wires lie flush in it and go back beside the motor into the chest. **Way out:** through part 2's floor, beside the hub.
- **Connector in use: at +30°,** front and low, the same on both arms. The RS02's second one ends up at −150° and stays empty. Rose checked the space with a guessed plug size.
- **Not every gap between the nine screws is free.** Seen from the output side, counterclockwise from a connector, those at 40, 160 and 280° have a pin hole in the middle. The slot uses 240° on one arm and 120° on the other.
- The sleeve and hub get a smooth plastic lining. No 48 V wire touches metal. The sleeve also keeps a broken spring away from the wires.

**Outside the cover the same band is bigger than first thought:** about 176 mm across at 2 mm thickness and 187 at 3 mm. An earlier estimate of 170 left out the thickness of the wound layers.

## Would a urethane block do?
**Not here.** Between lug and post there's room for a block about 44 mm long on each side. Squashed by 45 % it gives 23° of travel, and the stop needs about 30°. The table is for the first ends, −65° and +175°.

| block | limp fall | driven |
|---|---|---|
| stiffness as wanted | bottoms out with 0.9 J left | bottoms out with 0.7 J left |
| 25 % softer (warm) | 2.3 J left | 2.1 J left |
| 25 % stiffer (cold) | arm feels 34 N·m | 32 N·m |

The arm can take about 1 J, so only the middle row survives, just. The ±25 % is a guess, and a straight-line force is kinder than real urethane. A slipping ring behind it would make it work, but that has to be reset by hand after every fall.

## Still open
- **The cable band inside the sleeve:** flex test and wire choice.
- **Room under J2's shell:** 7.8 mm over the J1 screw heads and 11.8 mm beside them. The flat band fits; a round 7.5 mm bundle would only fit beside the heads.
- **Elbow:** bent toward the shoulder it meets the cover at about 120°, or 110° with J2 10° inward (rose, simple shapes). J4 needs a software limit there.
- J1's plate, posts and side-load limit; who can make the spring, and its price.
