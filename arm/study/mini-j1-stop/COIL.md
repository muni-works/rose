# Mini J1 end stop: one coiled spring around the axis (2026-12-22)

**Works on paper, with thin margins.** It needs flat wire, 40° of travel instead of 35° and a guide sleeve set off centre. Nothing is drawn, made or measured. No drawing before Cam has chosen J1's motor and the chest.
It replaces the straight springs in [COMPARE.md](COMPARE.md), which don't fit in the chest. The arm still may feel 28 N·m at most and bends at 42.

## How it works
- The spring sits around J1's axis, between J1's face and the J2 motors. The shoulder gets no wider.
- J1 turns freely from −65° to +175°. Past either end, a lug on the arm pushes one leg of the spring while the other leg rests on a fixed post.
- **Both directions wind the coil tighter,** never looser. At 40° it is about 3 mm smaller in radius, so the sleeve inside must leave room or the coil locks onto it.
- **The side force always points the same way, whichever end is hit.** So the sleeve is set off centre until it almost touches the coil there. That takes out the slack without preload.

## Sizes
| | |
|---|---|
| Wire | flat, 5.5 mm (radial) × 7.7 mm (along the axis), chrome-silicon spring steel |
| Coil | 44 mm mean radius, 609° (about 1.7 turns), about 21 mm tall, about 0.16 kg |
| Sleeve | radius 3.4 mm smaller than the inside of the coil, 2.5 to 3.2 mm off centre, greased |
| Lug / posts | push at about 50 mm / 57 mm from the axis |
| Travel | 40°, so solid ends at −105° and +215° |
| Cover | about 61 mm radius |
| Added weight | about 0.3 kg per arm (estimate) |

## Results
Large-movement model of the coil with the sleeve as a contact. Covers ±7 % on stiffness and friction from 0 to 0.15.

| case | travel | arm feels | stress in the wire |
|---|---:|---:|---:|
| Limp fall from +170° with 0.35 kg | up to 30° | up to 26.8 N·m greased, **28.0 dry** | up to 950 MPa |
| Driven by J1: 9.35 N·m, 2.75 rad/s, body leaning | **up to 39.5°** | | up to 1,070 MPa |
| At the solid end, 40° | 40° | | 1,230 greased, 1,340 dry |

- **Round wire is out:** 6.8 mm wire reaches 1,560 to 1,820 MPa at 40°.
- **35° isn't enough:** in the worst driven case the arm reaches the solid end with every wire tried.
- **The sleeve's position matters.** Centred, with a spring 7 % soft, the driven arm hits the solid end. At 2.5 mm it only just does, at 3 mm it doesn't.
- **±7 % has to be measured.** Ordinary tolerances can be wider, so every spring is measured on the arm's lever before it's fitted.
- **Strength of the wire isn't confirmed.** Assumed: 1,650 MPa tensile, from memory. One spring maker's sheet allows 80 % of that in bending for chrome-silicon, 1,320 MPa. The dry case at 40° is just over it. The maker has to give the real figure.
- **Wear:** guessed at 100 falls with 10 swings each, about 1,000 hits at up to 58 % of the assumed strength. That should be fine; there's no fatigue data behind it yet. Replace the spring after any hit on the solid end.
- **Not in the model:** the tilt from the legs sitting at different heights, coils rubbing on each other, stress where the legs bend off, how fast the hit is.

## Forces for the fixed plate
| | limp fall | at 40° |
|---|---:|---:|
| lug on the leg, also the side load on J1's bearing | 560 N | 730 N |
| post | 490 N | 640 N |
| sleeve | 0.8 kN | 1.3 kN, pointing to −125° (backward and up) |
| turning the plate | 28 N·m | 37 N·m, 42 if the arm hits solid |

**RobStride gives no limit for that side load.** It goes on the bench list.

## If the spring breaks
**One break removes the stop at both ends.** A limp fall then bends the arm.
- **Energy in it:** none at rest, because there's no preload. About 6 J in a limp fall and up to 14 J at 40°. The sleeve holds the coil from inside, and a closed cover has to hold the pieces. Never push an arm into its stop by hand to look at it.
- **Start-up check (proposed):** with people clear, turn J1 slowly to −70°, torque limited to 8 N·m. A good spring pushes back with about 4 to 5 N·m there, on top of gravity. Much less means broken, loose or missing. One end is enough, because a break shows at both, so the arm never has to go up for this.
- **It doesn't find a small crack.** That needs a look at the spring and a replacement after a set number of hits. The arm also needs room to turn that far, so the check only works on the bench or hanging in the support.
- **If the check fails:** power off, arm hanging, a person inspects it, because a loose piece can jam J1. After that only the rule for work without springs applies ([MINI-BUILD.md](../../build/MINI-BUILD.md), step 0).

## Would a urethane block do?
**Not here.** Between lug and post there's room for a block about 44 mm long on each side. Squashed by 45 % it gives 23° of travel, and the stop needs about 30°.

| block | limp fall | driven |
|---|---|---|
| stiffness as wanted | bottoms out with 0.9 J left | bottoms out with 0.7 J left |
| 25 % softer (warm) | 2.3 J left | 2.1 J left |
| 25 % stiffer (cold) | arm feels 34 N·m | 32 N·m |

The arm can take about 1 J, so only the middle row survives, just. The ±25 % is a guess, and a straight-line force is kinder than real urethane. A slipping ring behind it would make it work, but that has to be reset by hand after every fall.

## Still open
- **The cable across J1.** The [first sketch](README.md#cable-across-j1) needs a coil of cable from 62 to 90 mm radius, just outside this cover, and it was drawn for a 5 mm cable. With 7.5 mm it gets bigger. Either the cover grows to about that size or the cable needs another path.
- **Room under J2's shell:** about 8 mm over the J1 screw heads and 12 mm beside them, for a 7.5 mm cable.
- **Elbow:** bent toward the shoulder it meets the cover at about 120°, or 110° with J2 10° inward (rose, simple shapes). J4 needs a software limit there.
- **The solid ends** at −105° and +215°: rose has to agree to the extra 5°.
- J1's plate, posts and side-load limit; who can make the spring, and its price.
