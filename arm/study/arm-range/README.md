# Arm range like a Booster K1, and what happens when the power goes (2026-12-22)

**Cam: "arms need full range, like a booster k1", and the stronger arm now.** This compares ranges and proposes how to get there. **Nothing here is built, measured or released.** The [do-not-use list](../../build/MINI-BUILD.md) and the limits for first tests stay as they are.

- **The range is possible without a new shoulder.** The hidden stop turns 40° forward, so the arm reaches straight up. J2 needs a second stop at its far end. The elbow's shells need a wider opening.
- **The milled parts alone don't survive a fall from the highest poses.** They do if the motors brake the fall when the power is gone. On paper a quarter of the calculated braking is enough. **Nobody has measured any of it.**
- **Above the shoulder near people stays closed.** Even with braking the hand still comes down at about 2 to 3 m/s.

## Ranges
Degrees from the arm hanging straight down, elbow straight. Makers' zero poses differ, so their figures are converted; the raw values are below.

| joint | ours, planned for first tests | ours, with no stop | **Booster K1** | Booster T1 | Unitree G1 | Unitree R1 | Fourier N1 | **proposal** |
|---|---|---|---|---|---|---|---|---|
| J1, back / forward | 115 / 140 | no end | **69 / 168** | 69 / 188 | 153 / 177 | 120 / 180 | 170 / 170 | **75 / 180** |
| J2, inward / outward | 6 / 50 | 25 / 170 | **4 / 184** | 9 / 183 | 91 / 129 | 13 / 142 | 10 / 160 | **6 / 125**, 170 with J1 near 0 |
| J3, both ways | 190 / 90 | 210 / 120 | **109 / 109** | 128 / 128 | 150 / 150 | 110 / 110 | 105 / 105 | **190 / 90**, as now |
| J4, elbow, forward / back | 90 / 90 | 130 / 120 | **129 / 39** | 128 / 119 in the model, 120 / 2 in the manual | 120 / 60 | 125 / 56 | 95 / 20 | **125 / 115** |
| wrist roll | J7, not limited here | | none | none | 113 / 113 | 110 / 110 | 105 / 105 | as now |

- J1 "no end" is the bare motor. J2 to J4 "with no stop" is where our metal touches, without cables.
- **K1's upper-arm turn and elbow:** its model names them "elbow pitch" and "elbow yaw", its manual "shoulder yaw" and "elbow". I took the manual's names.
- **T1's elbow contradicts itself** between the maker's model and manual. The model's elbow range is −119 to +95, its upper-arm turn ±128.
- **Our elbow, forward / back:** with J3 at zero J4 bends outward and inward, not forward. A quarter turn of J3 makes it forward, and half a turn swaps the two sides. So either side can be the forward one: 125° on one arm, 115 on the other, unless J3 stands at its end. Signs from the drawing, check them on the first arm. The K1 bends 129° forward and 39 back.
- J2's 170 outward isn't the only way up: J1 at 180 also points the arm straight up.

| | ours | **K1** | T1 | G1 | R1 | N1 |
|---|---|---|---|---|---|---|
| shoulder to end | 361 mm to the tool face, about 470 to the middle of the grip | **about 395 mm to the ball hand** (model) | about 450 (maker) | about 410 to the palm (model) | 420, upper arm and forearm (maker) | not found |
| moving arm | 2.95 kg with gripper | **1.6 kg**, no gripper | 2.0 | 3.5 | 3.4 | not found |
| payload | 0.35 kg, elbow bent | **not stated** | not stated | 2 to 3 kg, pose not stated | 2 to 5 kg, sources disagree | not stated |
| shoulder torque | 17 N·m peak, 8.5 allowed at J1 | **14** (model) | 38 | 25 | 60 | 54 / 30 |
| shoulder speed | 43 rad/s unloaded, **2.5 allowed** | **33.5** (model) | 17.6 | 37 | 18.7 | 14.7 / 16.7 |

- Torque and speed come from the makers' model files, except ours and N1's. They look like motor limits, not what the arm does with a load.
- **None of the five sets of documents mentions a brake in the arm.** K1's manual says the robot goes limp when switched off, N1's says it goes limp at an e-stop. How fast an arm then falls isn't stated anywhere.
- Nothing here is read from a video.

<details><summary>Sources and raw values, all read 2026-12-22</summary>

| robot | model file (date of its last change) | manual or spec page |
|---|---|---|
| K1 | [K1_22dof.urdf](https://github.com/BoosterRobotics/booster_assets/blob/main/robots/K1/K1_22dof.urdf), 38a0ae84, 2026-08-28: shoulder pitch −168/69, roll −94/93, turn ±108, elbow −128/47 | [Booster](https://docs.booster.tech/docs/product-manual/k1/getting-started/specifications/): −169/69, ±94, ±109, −129/39 |
| T1 | [T1_23dof.urdf](https://github.com/BoosterRobotics/booster_assets/blob/main/robots/T1/T1_23dof.urdf), 45588c71, 2026-09-14: −188/69, −93/99, ±128, −119/95 | [Booster](https://docs.booster.tech/docs/product-manual/t1/getting-started/specifications/): −188/68, −94/88, ±128, −120/2 |
| G1 | [g1_29dof_rev_1_0.urdf](https://github.com/unitreerobotics/unitree_ros/blob/master/robots/g1_description/g1_29dof_rev_1_0.urdf), 7c40519e, 2026-06-16: −177/153, −91/129, ±150, −60/120 | [Unitree](https://www.unitree.com/g1) |
| R1 | [R1.urdf](https://github.com/unitreerobotics/unitree_ros/blob/master/robots/r1_description/R1.urdf): −180/120, −13/142, ±110, −56/125. [MuJoCo file](https://github.com/unitreerobotics/unitree_mujoco/tree/main/unitree_robots/r1), c598f103, 2026-05-18, has the same ranges | [Unitree](https://www.unitree.com/R1) |
| N1 | none read | [Fourier](https://support-old.fftai.com/en/docs/GR-X-Humanoid-Robot/Fouriern1/N1_Introduction/): ±170, −10/160, ±105, −20/95 |

Booster's zero pose is arms straight out sideways, so 90° is taken off or added at the shoulder roll. K1's length: 166 mm from the shoulder to the last joint, then 228 mm of forearm mesh.
</details>

## What full range means for each joint, and what's in the way
| joint | goal | in the way today | what changes |
|---|---|---|---|
| **J1** | 180° forward (straight up), 75° back | the hidden stop ends at +145° free, 84 mm below straight up | **turn stop and post 40° forward.** Free −80 to +185°, solid −105 to +210°, software −75 to +180°. Same parts, same travel, still hidden |
| **J2** | 125° outward anywhere, 170° with J1 near 0 | the −60° limit, because a fall bends the arm. There's no stop at the far end | braking when the power is gone, and **a second soft stop that ends at −135°, so it starts at −125° and leaves about 115° outward.** Farther only where the chest isn't in the way (the option with J1 near 0). Inward stays −4°, about like the K1 |
| **J3** | nothing | cable limits the software to −190 to +90° | nothing |
| **J4** | 125 / 115° | the shells stop it at 90° | wider openings in the shells. The metal goes to 130 / 120° |
| **chest E** | | not J1: it turns freely all round, with J2 from hanging to 135° outward (rose, no tolerances, no cables). Beyond 135° the arm can hit the chest when J1 points backward or up | J2's limit depends on J1 in software |
| **head** | | rose left it out, because it's being redesigned | check again with the new one |
| **cable** | | J1's travel doesn't get longer, it only moves. J2 gets a much longer way | the slot in J1's plate and the post must be checked again after turning. **J2's cable isn't checked past 60°** |

**Decided (2026-12-22):** J1's stop turns 40° forward, on paper (coordinator). J2 goes to 125° outward for now, 170 near J1 = 0 stays an option without more work (Cam).

**Why J2 doesn't get 170° everywhere:** with J1 at 0 it could, because then 170° points almost straight up. But J2 turns together with J1. With J1 pointing up, the same 170° points the arm down along the body, and with J1 back it points it forward across the chest. It hits the chest there (rose). It's the body, not the motor or a stop. **Little is lost:** straight up, and everything on that side of the body in front and beside it, is reached with J1 instead. What's missing is the zone up and behind the body near its middle.

**A stop that allows more than 360° isn't needed.** Straight up in front plus 75° back is 255°, and the present ring gives 265. It would need a loose ring between lug and post, and there's no room in the sleeve for a track.

**What turning the stop costs:** less range backward (75 instead of 115°, still more than the K1), and harder falls onto the back end. Limp arm with 0.35 kg, no braking, same spring:

| robot leans | stop as now, −120 / +145° | **turned, −80 / +185°** |
|---|---:|---:|
| upright | 13 N·m, 15° of 25° travel | 25 N·m, 25° |
| 10° back | 17 N·m, 17° | 27 N·m, 24° |
| 20° back | 20 N·m, 20° | 29 N·m, 26°, touches metal |
| 30° back | 23 N·m, 22° | **31 N·m, 27°, touches metal** |

Fine for the milled parts (about 78 N·m). **Not for the bent ones,** which start to bend at 31. The spring itself then carries up to 36 N·m, because it also stops the motor's rotor. Rose: the post stands the same way to the plate's screws as before, and about 140° from the cable slot.

**Also open: the RS02's own bearing at J1.** Whatever J2's stop takes also tilts J1's output. RobStride gives no limit for that. It's about 25 N·m today, 10 with braking, and 69 to 105 from the highest pose without. One more reason for braking. It's on the [test list](../../build/MINI-BUILD.md) now.

## When the power goes
**The e-stop counts too:** it cuts the arms, and there is no powered lowering afterwards (coordinator, 2026-12-22). So the arm has to be caught without power.

Limp fall of the whole arm in 3D, J1, J2 and J4 loose and J3 held, from 60 to 90 poses across the full range. Load at J2's stop, milled parts hold about 78 N·m:

| 0.35 kg in the hand | J2's stop | J1's stop | fastest hand | energy |
|---|---:|---:|---:|---:|
| **no braking** | **69 N·m here, up to 105 in the earlier, stricter sums** | 24 | 4.4 m/s | 8.8 J |
| a tenth of the calculated braking | 48 | 23 | 4.0 | 6.5 |
| a quarter | 34 | 21 | 3.6 | 5.4 |
| half | 19 | 19 | 3.2 | 4.4 |
| **motor input shorted, as calculated** | **10** | 15 | **2.7** | 3.1 |
| windings shorted directly | 4 | 12 | 2.1 | 1.9 |
| *for comparison: today's 60° limit, no braking* | *25* | *0* | *3.4* | *4.7* |

- The empty hand is no slower without braking: 4.9 m/s and 5.7 J. With the input shorted 2.4 m/s and 1.5 J.
- **Which braking:** nerv's lower values, 1.4 N·m per rad/s for an RS02 and 0.75 for the RS00, starting above about 1.5 rad/s when it goes through the motor's input.
- The earlier sums give about 1.5 times as much at J2's stop. With that, a quarter of the braking still leaves about 50 N·m, inside the milled parts. A tenth gives about 72, too close.
- Friction, stop stiffness and the arm's masses are assumed. The poses are random samples, so the real worst case can be somewhat higher.

### The options
Weight and cost per arm. Costs are rough guesses unless a source is given.

| option | weight | cost | size | survives | what's unproven |
|---|---|---|---|---|---|
| **milled parts, as planned** | +70 g | no quote yet | cable at J3 moves 2 mm | straight out. **Not the highest poses** | strength, load test |
| more metal | about +650 g | no quote yet | parts 3 to 5 up to 12.7 mm, and part 2, J1's plate, screws and bearings too | any pose | everything. The heavier arm also takes payload from J1 |
| **short the motor's input when the power is off** | about +30 g, in the shoulder (nerv) | $5 to 10 | one relay with a small board, 40 × 25 × 20 mm | any pose with the milled parts, if it works | **whether current gets through the unpowered motor.** Doesn't work with reverse-polarity protection at its input |
| short the windings directly | about +50 g per motor (guess) | $10 to 30 per motor | inside or behind each motor | any pose | means opening every motor. Not recommended |
| buffer (supercaps) | 350 g for both, in the chest | $80 to 120 for both | about 300 cm³ | pack off, fuse or port open. **Not the e-stop,** nor a torn arm cable or a hung nerv | charger, isolation |
| brake at the output, one joint | **+700 to 950 g** | not found | 82 to 105 mm across, 22 to 42 mm thick | any pose, and it holds the arm up | needs a new shoulder |
| motor with a brake built in | +340 g per RS02 replaced | $580 to 760 (reseller) | 60 mm long | any pose, holds | the brake's place and stopping ability. A reseller of its sister model says not to use it as a safety stop |
| spring that carries part of the weight | +150 to 300 g | not estimated | [doesn't fit](../mini-j1-balance/README.md) | nothing by itself, the arm still falls | everything |

Brakes: [Kendrion Slim PM](https://www.kendrion.com/fileadmin/user_upload/Downloads/Brochures_and_Flyers/Industrial_Brakes/202511_kendrion_ib_broschuere_slim_pm_line_englisch_low.pdf), 8 N·m, 0.7 kg; [Mayr](https://www.mayr.com/produkte/dokumentationen/bremsen/roba-servostop/p_898000_v06_en_05_10_2023.pdf), 9 to 11.5 N·m, 0.81 to 0.94 kg. Motor with brake: [LKTech MG6012E-i8B](https://rcdrone.top/products/lkmtech-mg6012e-i8b-v3-motor), 6 / 16 N·m, 718 g against the RS02's 380. Electrical figures: nerv.

### Recommendation
1. **Milled parts, and shorting the motor inputs whenever the arm has no power.** It's the lightest way, covers the e-stop, and stays out of sight in the shoulder. It must never close onto a live port.
2. **Bench test first, before anything is designed around it.** It needs one RS02 and a weight.
3. **If the test fails:** the range stays limited until there's a motor with a brake or a heavier arm. The choice goes back to Cam.
4. **No buffer for now.** It doesn't help at an e-stop.

**The bench test** with set-up, guard and pass marks: [BRAKE-TEST.md](../../build/BRAKE-TEST.md). One RS02, a drum and a weight. At 4 N·m it has to settle at about 4.4 rad/s, up to 7 is still enough.

**Everything rests on one assumption:** that the motor's input lets current through backwards when it has no power. Nobody has shown that.

**The shorting part** (nerv, estimate): one relay per arm, closed when it has no power, across the arm's 48 V lead ahead of the first motor. 25 to 30 g, about 40 × 25 × 20 mm, $5 to 10, 0.4 W.
- The port's own voltage holds it open, so no program decides. At start nerv opens it, checks that the voltage rises, and only then switches the port on. A welded or dead contact shows up there and blocks arming.
- **Weak points:** a hard jolt can close it for an instant, then the port trips and the arm sinks. It needs one more wire into each arm. It has to let go even while the falling motor makes a few volts itself.

## A falling hand near people
**Not acceptable yet** (coordinator, 2026-12-22): nobody near a raised arm, and 60° stays for the first tests. What each measure brings, braked fall from the worst pose, calculated:

| | hand speed | energy | foam to bring that down to 130 N |
|---|---:|---:|---:|
| 0.35 kg in the hand | 2.7 m/s | 3.1 J | squeezed 48 mm |
| 0.2 kg | 2.6 | 2.4 | 37 mm |
| 0.1 kg | 2.5 | 1.9 | 29 mm |
| **empty** | 2.4 | 1.5 | **23 mm** |
| no braking, 0.35 kg | 4.4 | 8.8 | 135 mm |

- **A lighter load helps a little:** the hand is hardly slower, but the energy halves from 0.35 kg to empty.
- **Moving slowly above the shoulder doesn't help in a fall.** Starting at 0.5 or 2.5 rad/s gives 2.6 and 2.7 m/s. **It helps a lot while the motors have power:** at 0.5 rad/s the hand moves at about 0.24 m/s with about 0.03 J, at 2.5 rad/s at 1.2 m/s with about 0.7 J.
- **A soft hand and forearm help most, but it takes a lot.** Foam has to be about 1.5 times as thick as it's squeezed, so 35 mm for the empty hand. 130 N is the limit for forehead and skull in ISO/TS 15066, for steady pressing, as quoted in [a paper](https://arxiv.org/pdf/2311.13814); the face gets 65 N, so twice the foam. I haven't read the standard itself. The sum assumes that all the energy goes into the foam and that it pushes back evenly harder.
- **While the motors have power, speed is what protects:** [at most 0.1 m/s near a head](../../build/MINI-POWER.md#near-a-head-at-most-01-ms). The soft layer comes second.
- **In a fall, all three together still aren't enough next to a head.** What would be: a brake that holds, or never raising a hand above a person's reach zone.
- **So:** a raised arm only with nobody within 1.5 m, or [2.5 m with something in the hand](../../build/MINI-POWER.md#something-in-the-hand-25-m). Near people the hand stays below shoulder height, even once the test has passed. How low is safe isn't calculated.

## Slim arm with both J2 motors: the better mix
**Suggested by the coordinator (2026-12-22), rough check, nothing drawn or measured.** Both RS02 stay at J2 under tight covers, only J3 becomes an RS00. The slim upper arm comes from J3 alone.

| | today | **mix** | one RS06 (below) |
|---|---:|---:|---:|
| shoulder, across × deep | 104 × 104 mm | **86 × 100** | 95 × 98 |
| upper arm from the front | 88 | **64** (78 deep at the plug) | 64 |
| J1's front face to the shoulder's centre | 91.5 | **about 89** | 94 |
| same, with J1's stop elsewhere (no design) | | about 70 | about 75 |
| weight per arm | | **about 0.1 kg less** | about 0.15 more |
| 0.35 kg straight out sideways | for long | **for long** | 1 minute |
| second motor at J2 | yes | **yes** | no |

- **J3's small bearing is still the weakest point, but gets far less.** It sees about 0.7 of the load at J2's stop:

| fall with 0.35 kg | J2's stop | tilting load on J3's RS00 |
|---|---:|---:|
| braking as calculated, any pose | 10 to 14 N·m | **about 10, up to 15 in the stricter sum** |
| a quarter of it, any pose | 34 | about 24, up to 35 |
| no braking, from at most 60° outward | 25 | about 17 |
| no braking, from overhead | 69 to 105 | 48 to 74 |

  RobStride gives no limit. **Test one RS00 with 25 N·m before the first build and 45 before going above 60°,** 20 times each. That's 1.25 times the 60° fall and the stricter sum with a quarter of the braking.
- **Above 60° it depends on the RS02's brake test,** the same as today's arm.
- **J3 holds 0.35 kg with the forearm level and turned sideways only just** (2.8 N·m, about what an RS00 holds for long). J4 has that limit already.
- **J2's stop is now a [ring around the cable](#narrow-shoulder-where-the-end-stops-go),** not springs below the motors. The RS00 is 6.5 mm longer than the RS02, which leaves about 16 mm between J2's motors and J3's. Not laid out.
- **Outward about 115°, not 125.** This goes for today's arm too: a 10° soft stop has to end at −135°, because beyond that the arm can hit the chest.
- Parts 3 and 4 have to be redrawn for the RS00's screw circles, and their strength calculated again.

## Narrow shoulder: where the end stops go
**Cam likes this direction (2026-12-22). A check with simple sums: nothing drawn, no tolerances.** Mini with the mix above, J1's face 78.5 mm from the middle, J1's face to J2's axis 63 to 71 mm instead of 89.

**J1's stop: two C-shaped rings in front of the chest's plate, around the cable.** The coordinator has agreed to plate rings (2026-12-22). **Rose agrees to 107 mm and the loads** (2026-12-22), on one condition: all four posts in tempered steel of about 900 MPa. The joint to the side rails, the rails and the 4 mm plate aren't calculated yet. **[First drawing](j1-stop/j1_stop107.loon), do not make.** Earlier versions, wound or beside the motor, were 126 to 130 mm across. Rose allows up to 5 mm more in front of the face, and that makes this one possible.

| | proposal | same rings beside the motor |
|---|---:|---:|
| **across, with a 1 mm lip outside** | **107 mm** | 117 |
| behind J1's face | **nothing** | 7 mm |
| in front, to the outside of the disc | 22 | 16.5 |
| chest's plate | flat | with a step |
| stress in the rings, worst fall | up to 970 MPa | 860 |

About 102 mm might work with lugs only half as tall. The rings' ends would then have to be pinned together. Not calculated. Smaller than that the cable is in the way: it needs 36 mm of radius.

- **Two identical rings side by side, each 6.35 mm (1/4 inch) thick,** 315° long, 5.5 mm wide all round, 43.75 mm mean radius, a tab outward at each end. About 0.13 kg for both.
- **A steel hub inside, 38.3 mm radius, limits the bending.** The ring has 2.7 mm of air to it, **±0.1 and no more,** and wraps around it as it closes. After that the load rises steeply, but the stress hardly does.
- **Worst fall, 0.35 kg, no braking, robot leaning 20°:** 58 to 64 N·m at 19 to 20°, 880 to 970 MPa, the arm feels up to 46, about 54 in the stricter sum. With 3.0 mm of air it would be over the 1,010 MPa allowed, so the air is held tighter than I had it first.
- **One ring broken:** the other one still catches the worst fall, up to 78 N·m at 21 to 22°, the arm feels up to 58. **The arm still doesn't move again until it's repaired** (coordinator, 2026-12-22). [How a broken ring gets noticed](#how-a-broken-ring-gets-noticed).
- **Broken pieces cannot stack under the cage's rim,** worst tolerances included. **The rim now runs all the way round, so the ring ends are covered too.** Exceptions: a break slanted by about 45°, and small splinters. The block's thin guide ring is a cage that turns with the rings: a 1 mm plate between the two rings and a 0.8 mm rim that stands 3 mm to each side of it, one piece of hardened steel.
  - **How the ends got covered:** each ring's tabs are only 3.15 mm tall, half the ring, on the side away from the cage's plate. So they pass over the rim, and the rim needs no opening. The tabs have to be milled to half height before hardening. A plain cut from plate isn't enough any more.
  - **A tab that breaks off stays with its neighbour:** a tie piece with two 2 mm pins joins the two rings' tabs at each end, outside the rim.

  | radial, mm | nominal | worst case |
  |---|---:|---:|
  | hub 38.3 ±0.05 to rim 47.1 ±0.1, cage off centre by up to 0.15 | 8.8 | 9.1 |
  | two pieces on top of each other, ring 5.5 ±0.1 | 11.0 | 10.8 |
  | **missing for stacking** | **2.2** | **1.7** |
  | left when a break slanted by 30° pushes the cage outward, by hand | | **0.9** |

  - At 30° the cage gets up to about 790 MPa, at 45° about 1,500, and then it bends for good.
  - The rings practically don't touch the rim: they reach 46.8 at rest and less under load, the rim is at 46.85 or more.
  - Until the bench has shown it, the risk of a jam counts as open.
- **Two lugs on the chest and two on the bracket's disc.** The chest's are at 50 and 241° (0 = down, + = forward). The upper one moved down by 11°, so the plate's corner stays under the skin, and one of the disc's lugs moved with it. The disc's are 215.8° apart and further in, so they pass each other. Up to about 1,300 N at one of them at a time, 1,600 with one ring broken.
- **Metal stop, also with both rings gone:** the cage's steel block sits in the rings' gap, and the lugs press it between them. With rings the metal meets at 26°, without them at about 35°.

![The stop, cut open](j1-stop/j1_stop107.png)

*Top: seen from the arm, cut 6 and 9 mm in front of the motor's face. Below: cut lengthwise through the chest's lugs, then through a tab. Blue: rings. Red: cage with block. Yellow: tie pieces. Green: the arm's disc with hub, lip and two lugs. Orange: the chest's lugs. Grey: chest plate.*

**Checked from the drawing, without exporting anything:** free from −79.9 to +184.9°, no overlap at −79.8, 0, 90 and +184.8° (0.4 mm grid in every layer), lugs touch the tabs just beyond. 107 mm across, 21.9 mm deep.

| part | material | weight |
|---|---|---:|
| two rings | 51CrV4, 6.35 mm plate | 2 × 70 g |
| cage with block | hardened steel, 1,200 MPa yield or more | 41 g |
| tie pieces and pins | same | 5 g |
| disc with hub, lip and lugs, one piece | 7075-T6, hard-anodised | 130 g |
| chest's two lugs | tempered steel, about 900 MPa | 21 g |
| chest plate | 6061-T6, 4 mm, rose calculates it | 94 g |

| by hand, at the root, no peaks | worst fall | one ring broken | bare metal |
|---|---:|---:|---:|
| the disc's lugs, 7075 yields at about 500 MPa | 149 MPa | 261 | 253 |
| a ring's tab | 115 | 283, about 510 at the corner | – |
| chest's lower lug, the more loaded of its two M4, shear | 1.8 kN | 2.2 | 3.0 |
| chest's upper lug, M4 and 4 mm pin, the more loaded one | 1.1 | 1.3 | 1.8 |

- **The 3.0 kN are at the lower lug's upper screw** (34.5 below the axis, z 239). The lug pushes beside its two screws, not between them, so it twists. In the plate's plane, forward/up: 2.76 and 0.63 kN there, −1.34 and 1.06 kN at the other one (bare metal, screws where they are now). That counts the lug as held by its two screws alone.
- **Short 4 mm pins from each lug's foot into the plate** (drawn, rose agrees 2026-12-23, checked by calculation only). Then the lug hands its load to the plate, and the plate to all four posts. With every screw equally stiff (a guess) the most loaded one gets 0.7 kN. **Count on 1.5** until the posts' stiffness is in the sum.
  - Lower lug: two, at x 40.5 / 48 below and x 42 / 35.5 below. By hand they carry at most 1.2 kN in the worst fall and 2.0 on bare metal: 160 MPa in the pin, 130 on the plate's hole.
  - Upper lug: only one more fits, x −46 / 28.5 above. The long pin is the second. At most 0.8 and 1.4 kN. **Only about 1.5 mm of metal stay between its hole and the ones next to it.**
  - Ream lug and plate together. The pins may stick out neither at the front (the disc's lip turns 0.6 mm above) nor at the back (the wedge lies there).
- **M4 in 12.9** at the chest's lugs. The lug's foot lies under the same screws, so the load goes straight into rose's post, 12 × 6 mm. **At 3.0 kN one takes about half of what shears it, in 8.8 about 70 %.** I had added up the two parts of the load wrongly before (2.2 kN).
- **At the upper lug there's one M4 and below it a 4 mm pin without a head.** A screw head there would sit under the disc's turning lip. Seen from J1's axis: front screws x +49, 34.5 below, and x +47.7, 47 below (rose's front left post is narrow there) and 32 above. Back x −49, screw 33.5 and pin 22.5 above, screw 36.5 below (4.5 higher than before: rose's back right post is only 3.5 mm thick below z 232.5). The plate's upper corners are cut round, rose checks them against the skin.
- **J1's bearing carries the lug's load sideways:** 1,300 N in the worst fall, 1,600 with one ring broken, 2,200 on bare metal, about 11 mm in front of the face. RobStride gives no limit. **It has to be tested before a robot gets this stop** ([list](../../build/MINI-BUILD.md)).
- **Not settled:** where the cable leaves through the disc, its slot in the plate against the motor's screws, the disc's 3 mm under the lugs' bending, rose's real plate outline, a soft edge at the arm's knob where the gap is now 14 mm and a finger fits in (rose).

**With both rings gone the stop saves the joint and the robot, and the arm is scrap.** That's the last resort, not a state anyone may walk up to (coordinator, 2026-12-22).

| both rings gone, metal on metal | stop has to hold | arm feels |
|---|---:|---:|
| worst fall, from nearly straight up, robot leaning 20° | **109 N·m**, 2.2 kN at the lug | 82, **more than the milled arm holds (73)** |
| from at most +90°, as in the first tests | 80 | 49, more than the bent arm holds (31) |

  The lug then gets about 180 MPa, so a hardened steel one holds it several times over. **The stop holds, the arm bends.** At 35° J1's cable has no length to spare, so check it afterwards.
- **First tests: J1 no higher than +90°, robot leaning at most 20°, 0.35 kg** (coordinator, 2026-12-22), once the spring is fitted. Until then the [bench rule](../../build/MINI-BUILD.md) goes: ±60°, 1.5 rad/s, elbow strapped straight, softly padded block. A limp arm can swing back onto the stop even from +45°, so no limit keeps it off completely. J2's 60° limit doesn't help here at all. From +90° the rings get at most about 36 N·m and the arm 22, with one ring broken 39 and 23. So even the bent arm (31) holds, **as long as one ring is whole.** The rings' stress is about 850 to 970 MPa there too, because they already wrap around the hub. **So hits in the first tests count toward the rings' life like all others** (coordinator), and the first set goes into the real tests with its count, not as new. **Nothing above +90° until the bench has a fatigue number** (coordinator).
- **The chest's plate stays flat,** 4 mm, level with the output, and nothing of it reaches behind the face. Its strength on four posts is rose's to calculate, with 50 and 105 N·m of tilting and 1,300 N at each lug (1,600 with one ring broken), one after the other, and 2.2 kN once for the bare metal stop.
- **On rose's four posts** (boxes, no tolerances): a flat plate leaves about 11 mm to the left and back posts and 8 to the right front one, so no corner has to go. The wedges get thicker for it: about 26 and 13 mm at screws 40 mm above and below the axis, 23 and 10 at the right front post. The screws lie outside the ring, so their heads needn't be flush.
- **The motor goes in and out sideways with its plate, but only unplugged** (boxes, nominal, rose's posts with feet at `a723f150`): body to posts 4.3 mm, to the feet 13.5, plate to the right front post 4.5. **With the plug in, it hits the back post after about 8 mm.** So the plug has to be reachable from inside, or the wire long enough to plug in from outside past the post. Neither is drawn.
- **The screws run along the motor's axis, so they rise on the way to the post:** the upper back M4 is at z 304.0 at the plate, 308.3 to 309.3 in the post. The upper front ones 302.5, then 306 to 308. **Rose makes the posts 10 mm thick there** (on paper, 2026-12-22), and the two upper M4 end blind, 7 mm deep from the outside, with about 5 mm of full thread. So choose their length by measuring, they must not touch the bottom. The 4 mm pin sits 9 mm below the foot's inside radius, so its hole can go through.
- **Lower ends of rose's posts** (`66dce906`, checked against the drawing, nominal): 5.4 mm aluminium tabs from the rails lie outside the posts. At the lower screws 7.2 and 5.0 mm of wedge stay over the tab in front, 6.9 at the back. The right front has no tab there, so 7.6 and 5.4 to the post. The right front tab has to end at z 216, at 222 it runs into the plate. Rose's M5 at z 251 sit behind the plate with 4 mm of air over a 5 mm head: tighten them before the plate goes on. Those at z 212 stay reachable.
- **Rose's stronger side frame** (proposal, `90462bb6`, box check against the drawing, nominal): steel straps instead of those tabs. 8 mm thick, y 60 to 68, fits up to z 257: 1.4 mm to the plate's back front left, 2.3 at the back. The wedges shrink to 2.4 and about 4.5 mm in front, about 4.3 at the back. The strap needs a solid step at z 206 to 216, 3.3 mm from the plate. The crossbars at z 232.5 to 240.5 clear everything here, but **the lugs' M4 can't carry the bars' ends** and their tips run into them, so the bars get flanges and screws of their own.
- **Plug, two ways until a printed model has been tried** (rose): motor in first and plug from above, with the skin's top, neck plate and trays off. Or a wire long enough to plug in outside.
- **J1's motor uses only one of its two plugs, pointing back and about 20° down** (proposal). Straight up it hits the neck plate, straight down the brake board. The cable to the arm then branches off before the motor. **nerv agrees** (2026-12-22, by hand): branch under 100 mm, CAN wires twisted up to the split, same wire size in the branch, crimped and not soldered, held on both sides where nothing moves. The end resistor stays at the last motor.
- **One of the ring's two lugs on the chest goes to the upper back,** 45°, about 10 mm from a post's screw. The other one goes low in front, exactly opposite (rose). The cable's split sits behind the back post, fixed to it.
- The bracket's disc has to vanish under the chest's skin (Cam: no disc at the shoulder). Rose has room for it: the chest is about 150 mm deep at the shoulders, which leaves about 8 mm in front and behind for rounding. The look isn't decided. Range as planned, −75 to +180°.
- **Straight springs only in front of and behind the motor don't work for full range.** They take up so much of the circle that about 30° or more are lost.

#### How a broken ring gets noticed

**Agreed with nerv (2026-12-22, `FIRMWARE.md`, 420afb4a), nothing programmed or tried.** With "rings fitted" the hit limit N counts and 0 keeps J1 off. "No rings" is for the bench only, with its own limits. If neither is set, or the count is new or lost, J1 stays off. **None of it protects before `zero_sta` has been tested on J1:** switch off, turn by hand, switch on, compare. **A ring only breaks when the stop is hit, so the hit is what counts:**
1. **nerv sees J1 more than 3° inside the stop** (below −83 or above +188°): it stores that, with the furthest angle, and doesn't enable the arm again until a person has checked the rings. Up to 3° the stress is only about 150 MPa.
2. **J1 loses power while the arm isn't hanging** (stop button, port off, battery gone): nobody sees the fall then, so it counts as a hit. The same after a start without a clean shutdown before it. Hanging means within 10° of 0.
3. **The check, by hand, all motors without power. Only a stopgap** (coordinator): it depends on a person, and the real figures may lie closer together than calculated. The drive should do it itself later, see below. Also before each test day. Elbow strapped straight. Pull the arm back with a luggage scale 0.5 m from J1's axis, square to the arm. Read it at −79°, just before the rings, and at −85°. The difference counts, so the arm's weight drops out:

| rings whole | difference, calculated |
|---|---:|
| both | about 16 N |
| one | about 8 |
| none | about 0 |

Under 12 N: locked until repaired. The bench test with a sawn ring gives the real figures. **It doesn't find a crack that hasn't gone through yet.** For that the rings get replaced in time.

**What the drive can do** (nerv, not tried). Recording and counting yes, from the start. A missing ring from the hit only as a note. Pressing on the stop later, turning round at −82.5°:
- **Record every hit by itself:** speed on entering the stop, furthest angle, time until it turns back. That keeps the count.
- **Tell from the hit whether a ring is missing:** for the same speed on entering, one ring gives about 1.4 times as far as two, as long as the hit is light. In a hard one it's only about 2° more, because the ring wraps around the hub. The arm's pose and load change it too, so it's a hint and no proof.
- **Press on the stop slowly and measure,** at every start: from −79 to −83°, the difference in torque is about 5 N·m with two rings and 2.4 with one. Clearer than a hit, because it's always the same pose. **Whether the motor's torque reading can tell the two apart isn't known** (nerv): compare it with the luggage scale on the bench. And with the arm's weight it may need more than the 8.5 N·m allowed in the first tests.
- **None of this sees a fall without power.** That stays a hit nobody saw.

#### When the rings get replaced

**What counts as a hit,** per set of rings, from the day it's fitted, first tests included:

| J1 beyond the start of the stop (−80 / +185°) | counts |
|---|---|
| up to 3° | no, stress about 150 MPa |
| 3 to 10° | recorded and checked, doesn't use up life (up to about 500 MPa) |
| more than 10° | **one hit** |
| lost power with the arm not hanging | **one hit,** as if it had been the worst |

**N, the number of hits allowed: a quarter of what the worst bench set survives without a crack.** With the 20 drops planned that's **N = 5.** **The factor 4 is a guess,** because there are so few samples. If a crack shows before 20, N gets smaller by the same rule.
- **A bigger factor, so a smaller N,** if the sets differ a lot, or if a ring breaks suddenly with no crack seen before. One set alone says nothing about how much they differ.
- **A smaller factor** only if several sets last about equally long, and cracks grow slowly enough to be found between drops.

So write down for each set when the first crack showed and how it went on from there.

**N = 0 until the bench has run, so no rings on a robot.**

**Unknown history means replace.** If nobody can say how many hits a used pair has, because the count is lost or the pair comes from another robot or a drawer, both rings get replaced. No guessing.

The result goes into this table the same day:

| date | set | drops without a crack | first crack, how it grew | N |
|---|---|---:|---|---:|
| | *not run yet* | | | **0** |

**Against a published spring guide** ([Handbook chapter at Victory Spring](https://victoryspring.ca/wp-content/uploads/2021/01/comprehensive-spring-design.pdf)), no maker asked:

| | limit | J1's rings | J2's ring |
|---|---|---|---|
| bending stress | 75 % of the tensile strength, so about 1,010 MPa | up to 970, tolerances included | 965 |
| direction | a wound spring has to close under load | closes, and isn't wound | opens, **so don't wind it** |

**Steel for both: 51CrV4 (about the same as 6150), 850 °C in oil, tempered at 450 °C.** [ArcelorMittal's sheet](https://barsandrods.arcelormittal.com/repository2/Barsandrods/2016_51CrV4_Leaf_Spring_Ostrava.pdf), read on 2026-12-22, gives for that:
- tensile strength 1,350 to 1,650 MPa, yield at least 1,200. **So J1's rings have a factor of at least 1.23 against bending for good and 1.39 against breaking in the worst fall,** with ±0.1 mm in the air gap.
- Impact energy only 8 J at least. It's a brittle state, so round every edge, and no harder than needed. **47 to 49 HRC, as I wrote first, isn't necessary any more.**
- It can lose about 0.15 mm of hard surface when hardened, so cut slightly oversize and grind, or harden under protective gas.
- **At the tabs' corners** the ring gets about 160 MPa, roughly 300 with a 2 mm radius, and about 640 when the bare metal stop is hit. By hand.
- **Fatigue: no figure found for this state.** The stop is rarely hit, so the bench test has to show it. [When the rings get replaced](#when-the-rings-get-replaced).

**J2's stop: a C-shaped ring around the cable, on one side of the shoulder.** Laid out in sums, not drawn. It replaces the springs below the motors, which were never shown to fit.
- **It lies between part 2's cheek and part 3's side plate,** 30.7 to 39.3 mm from J2's axis, opening to about 41. The cable's spiral sits inside it. Each of the two parts has one lug, half as tall as the ring, so the lugs pass each other inside the ring's gap.
- **One ring serves both ends.** At each end of the travel the two lugs push it open.
- **The ring's length sets the range.** A shorter ring gives more travel, with the same lugs, cheek and housing:

| | first build | later |
|---|---:|---:|
| outward from hanging, before the spring | 115° | **184°** |
| spring from / metal at, outward end | −125 / −135° | −194 / −204° |
| inner end | −12.5 / −2.5° | same |
| ring | 290° long, 8.5 radial × 9 mm | **255° long, 9.4 × 9 mm** |
| torque after 10° | 43 N·m | 45 |
| stress there | 965 MPa | 975 |
| weight | about 0.11 kg | 0.10 |

- **Each end of the ring needs a groove, and each lug a round nose.** With flat ends the ring slides sideways first and does nothing for 4 to 6°.
- **Cut it from spring steel plate and harden it.** Wound, it would be loaded the wrong way.
- **It takes what the springs were meant to take:** the 60° fall, and a quarter of the braking from anywhere (34 N·m). In the stricter sum that last case reaches 50, so metal touches. It doesn't take an unbraked fall from overhead, as before.
- All of it goes through one cheek and one side plate, about 40 MPa in the cheek. How much the arm twists isn't calculated.

| limp arm, no braking, worst pose | J1's stop | J2's stop |
|---|---:|---:|
| empty | 13 N·m | 41 N·m, about 5 J |
| **0.35 kg** | **up to 46, about 54 in the stricter sum (64 in the spring), about 8 J** | **58 to 69, up to 105 in the stricter sum, about 9 J** |
| 0.35 kg, from at most 60° outward | | 25, about 2.5 J |
| 0.35 kg, a quarter of the calculated braking | | 34, up to 50 |

- **J1's ring takes all of it,** also without braking.
- **J2's stop doesn't take an unbraked fall from overhead.** That was so before, and there's no room for a larger one. So above 60° outward it still depends on the RS02's brake test.

**The hand hits the thigh before J2's stop has done its work.** The arm rests at −12.5°, but the spring gives by up to 10°, and one degree is about 7.5 mm at the hand. Simulated where the arm would touch the thigh, J1 within 8° of hanging, 18 falls per case:

| fall | | speed of the hand toward the thigh | energy of the arm | with the motors' own rotation, roughly |
|---|---|---:|---:|---:|
| from at most 60° outward, no braking | 0.35 kg | 2.0 m/s | 3.1 J | **4 J** |
| | empty | 2.2 | 2.5 | 3.5 |
| from overhead, no braking | 0.35 kg | 3.6 | 7.8 | **10** |
| | empty | 4.5 | 5.4 | 7.5 |
| from overhead, a quarter of the braking | 0.35 kg | 2.6 | 3.6 | 4.5 |
| from anywhere, braking as calculated | 0.35 kg | 1.9 | 1.8 | **2** |

What padding has to be squeezed to bring that down to a given force, if it pushes back evenly harder (foam about 1.5 times as thick):

| energy | 300 N | 500 N | 1,000 N |
|---|---:|---:|---:|
| 2 J | 13 mm | 8 | 4 |
| 4 J | 27 | 16 | 8 |
| 10 J | 67 | 40 | 20 |

- **Take 4 J for the first tests,** as long as the 60° limit holds.
- **There's hardly any gap for it:** at 71 mm a hanging arm just touches the thigh. So the padding has to sit inside the thigh's cover or the hand's.
- What force the thigh cover, the hand and the gripper take isn't known.

**J1's cable:** a flat spiral of four wires side by side between chest and bracket, 9 mm high, 16 to 36 mm from J1's axis, about two turns. By its length it covers the whole 315° between J1's hard ends, with about 10 % to spare. Bending life not tested.

**J2's cable allows the full 184°.** A flat spiral around the motor's output, inside the stop's ring:

| | |
|---|---|
| space | 15.5 to 28 mm radius, about 7 mm wide |
| wires | four side by side, 2.3 turns for 115°, 2.9 for 184°, bent to 15.5 mm at the tightest |
| spare length | about 26 % for 115° with both stops, **about 15 % for 184°** |

- **Lay the long cable in from the start,** then nothing has to be redone later.
- **Depth:** the ring needs about 10.5 mm between plate and cheek, there are 2.4 today. So the shoulder becomes about **86 × 108**, one more than planned. It doesn't get wider.
- **Corrected:** I'd written that J2's stop has to sit on the other side and that the plugs only fit toward the chest. Both were wrong. The motors turn with the arm, so the plugs can point along the upper arm.
- A loose loop below the motors was tried first: too tight, no shape found that bends gently enough.
- Bending life at 15.5 mm isn't tested.

| J1's face to J2's axis | mm |
|---|---:|
| motor's front plate, level with the output | 4 |
| cable | 9 |
| air | 0.5 |
| bracket | 6 |
| cover and air | 4.5 |
| J2's motor, radius | 39.3 |
| **sum, no tolerance at all** | **63.3** |

**So 71 is the better figure.** The 8 mm go into tolerances, a stiffer bracket and the cable. **With J1's rings in front of the plate about 5.5 mm of them are used up,** so only 2 are left. The gap between the arm's knob and the chest's skin shrinks by the same 5.5, from about 19.5 to 14 with the arm parallel to the chest.

### J1's spring, bought or made
**My pick: the two plate rings.** Cam (2026-12-22): "we can buy or make them ourselves." So wound flat wire is out. What any solution has to do: about 8.5 J in the worst fall, 10 with the reserve, within 25° of travel, about 830 N at 53 mm radius. The other solutions are sized for the earlier, larger channel, 42.5 to 65 mm radius and 16 mm high. In the smaller one now proposed they'd fit worse.

| | energy, 20 % to spare | travel | fits 130 mm | when it breaks | temperature | life | price per shoulder, guessed |
|---|---|---|---|---|---|---|---|
| **two rings from plate, hardened** | **yes,** 8.5 J at 21°, over 20 J at the end | 21° of 26 | **yes, even 107** | the other one still catches it, metal stop besides | no effect that matters here | stress in range for a stop that is rarely hit, to be tested | **outdated:** $100 to 250 was for plain rings, the real one is clearly more |
| disc springs from stock, 90 pieces 14 × 7.2 × 0.8 in a row | only pressed almost flat: 8 J at 22°, more after that | 22 to 29° | yes, as 5 packs with guide pins and wedge pieces | one disc cracks, the rest carry on | no effect | good, but the packs sit slightly crooked in the bend | $50 to 100 |
| urethane blocks from sheet, 90 A, 16.5 × 12.7, 60 mm in all | yes at room temperature, just when warm | 13 to 23° | yes | the piece stays in the channel, metal stop needed | **the weak point:** softer when warm, stiffer in the cold | unknown, ages with heat and damp | $20 to 50 |
| die springs from stock, 12.5 mm | no: 300 N each, 830 needed | | one row only | | | | |
| rubber buffers from stock, 15 mm | no: 130 to 240 N each | | | | | | |
| wire-rope buffers from stock | no: the smallest I found takes 110 N | | | | | | |
| torsion springs from stock | none found in 100 mm with 8 to 9 mm wire, not every catalogue searched | | | | | | |

- **Why the rings:** two parts instead of about 100, the same process as J2's ring, no trouble with heat, and one can break without losing the stop.
- **Urethane would be the quickest to make.** But it gets 1.25 to 2.5 times stiffer in a fast hit, and at 93 °C it has only about half its strength. Beside the motors the chest can get warm. The arm would feel up to about 64 N·m instead of 46, and the bent arm yields at 31, the milled one at 73.
- **Second choice: the disc springs,** if the rings can't be hardened flat.
- Sources: [disc springs](https://www.spirol.com/assets/files/SPIROL-Disc-Springs-us.pdf), [die springs](https://shop.hpceurope.com/pdf/gb/R205.pdf), [urethane](https://gallaghercorp.com/wp-content/uploads/2017/06/Gallagher-knowledge-center-6-6-17.pdf), rubber: [Halder](https://halder.com/PM/Standard-Parts/Machine-Elements/Damping-Elements/Rubber-Metal-Buffers-cylindrical) and [Emile Maurin](https://www.directindustry.com/prod/emile-maurin-elements-standard-mecaniques/product-39388-2859290.html), wire rope: [RS](https://docs.rs-online.com/1c7f/A700000014727688.pdf).

**How to make a ring:** cut the soft plate by waterjet or laser with a little extra on the edges, remove the laser's hard edge, round all edges, harden and temper clamped flat, then check hardness and flatness. No plating.

**Bench test before it goes on a robot,** arm and motor not needed. Hub, rings, lugs, block and disc on a plate in a vice, a 0.5 m lever on the disc.

**Safety (coordinator, 2026-12-22): a hardened ring can shatter.** Eye protection for everyone in the room. The stop sits in a closed box. Nobody stands in the plane the lever swings in, and nobody within 2.5 m. Weights are let go with a string from there. Look for cracks after every series.
1. **Slowly:** hang on weights in steps up to 11 kg at 0.5 m (about 55 N·m). Compare the angle with the calculated one, about 21°. After 20 times it has to come back to within 0.5°.
2. **Drop:** 2 kg at the lever's end, falling about 0.4 m until it stops, about 8.5 J with the lever counted in. 20 times. Write the number without a crack and N into [the table](#when-the-rings-get-replaced) the same day. This set is used up afterwards.
3. **With reserve:** about 10 J, 3 times.
4. **One ring broken:** take the ring out, saw it through unloaded, put it back. Pull with the luggage scale as described below and note the figure. Turn the disc by hand through the whole range, both ways: **the pieces must stay in the channel and must not jam it.** Then one drop with 8.5 J, and turn it through again.
5. **Both rings out:** first slowly to 110 N·m at the block, then one drop with 8.5 J. The block and the lugs have to hold.

**On paper pieces cannot stack under the cage's rim, with the exceptions named above.** So this test also needs a cut slanted by 45°, one within 32° of a ring's end, and a tab sawn off at the tie piece. If anything jams, the shape changes again.

**Test pieces: three pairs of rings, plus two single ones for the sawing tests** (coordinator agrees, 2026-12-22). One pair can't show how much they differ. **No real price yet, and it will be clearly more than the $100 to 250 I guessed first.** That was one pair of plain rings, only cut and hardened. Now the tabs get milled, and cage and disc are turned and milled parts. Nothing gets ordered before Cam has seen one, and no file goes to a shop before that exact file was measured.

Not calculated: the lugs' fixing, rubbing on the hub (it makes the stop stiffer), how far the rings warp when hardened.

### J2 to 184°: two ways
**Decided (coordinator, 2026-12-22): B, for later. The long cable goes in from the start.** A plain far stop, a software limit that knows both joints, and padding on the chest.** Beyond −135° the arm can hit the chest when J1 points up or back. Something has to prevent that, or make it harmless.

| | A. stop that depends on J1 | **B. plain stop at 184°, software, padding** |
|---|---|---|
| how | a cam track on the chest moves J2's far lug while J1 turns | the shorter ring; software allows more than 115° only with J1 near 0 |
| motors on | the chest is safe even with a software fault | safe as long as software and both angles are right |
| power gone | the arm stops before the chest | **a limp arm can hit the chest** |
| room | track and follower between chest and bracket, where ring and cable already fill everything. At least 5 to 8 mm more per shoulder, guessed | none at the shoulder, padding on the chest |
| load | about 1.3 kN on a follower and a sliding lug | only on the ring |
| new parts | track, follower, slide, guide. If it jams, the stop is in the wrong place | one ring |
| later change | new shoulder | swap the ring |

**What hits the chest in B.** Limp falls through −135° with J1 more than 30° from hanging, 11 to 16 hits per case. The chest isn't modelled as a shape, only that angle. Energy with the motors' own rotation, roughly:

| | hand | energy | padding squeezed at 500 N |
|---|---:|---:|---:|
| no braking, 0.35 kg | 3.3 m/s | 7 J | 14 mm, so about 21 thick |
| no braking, empty | 3.4 | 5 | 10, about 15 thick |
| a quarter of the braking, 0.35 kg | 2.9 | 5 | 10, about 15 thick |
| **braking as calculated, 0.35 kg** | **1.9** | **2** | **4, about 6 thick** |

**Why B:** A protects against a case that B can pad, and it costs the width Cam wants gone. **The price of B:** the chest gets hit now and then, and padding protects the robot, not a finger in between.

**The head isn't protected by the stop** (rose, by hand): at −204° about 14 mm stay beside a head that looks straight ahead. A turned head would be hit, its corners reach about 88 mm from the middle and the arm is at about 75.

**Before J2 goes beyond 115°:**
1. The RS02's brake test, passed. J2's stop needs it anyway above 60°.
2. The two-joint limit, tested on nerv, and it refuses to enable when an angle is missing.
3. Rose checks chest and new head with J2 at −204°, and says where the arm hits. By my sum about 5 mm stay between the upper arm and the shoulder's skin.
4. Padding there, and what force the chest's cover takes.
5. A software rule with the head's angle for poses above roughly vertical.

Nobody within 1.5 m stays the rule, because the padding doesn't protect a finger.

**Missing for the last 14°, from 170 to 184:** nothing in the cable any more. Only the shorter ring and the five points above.

## If the slim arm is picked: one motor at J2
**Cam likes it best, if the shoulders can move closer to the body (2026-12-22). Nothing drawn.** One RS06 at J2 instead of two RS02, and an RS00 at J3. With no second motor as a backup, J2's stop has to catch an unbraked fall from overhead with 0.35 kg by itself. Calculated, 36 falls per set and design, upright body:

| J2's stop, each end | arm feels, 3D | arm feels, stricter sum |
|---|---:|---:|
| 10° soft, no preload, 140 N·m at its end | 75 N·m | 86 to 93 |
| 10°, half preloaded, 100 at its end | 65 | 72 |
| 15°, preloaded to 34, 85 at its end | 54 | 53 to 64 |
| **15°, no preload, 90 at its end** | **62** | **59 to 71** |
| 20°, preloaded to 24, 60 at its end | 43 | 45 to 48 |

- **The springs don't fit into the planned 95 × 71 mm shoulder.** The RS06 fills it: 88 mm across its lugs, and behind them its plugs are in the way. Rough layout, nothing drawn.
- **The smallest that works is about 95 mm across and 98 deep.** One flat coil behind the motor serves both ends: 5.5 mm radial × 22 mm high, ¾ of a turn, about 0.16 kg, 1,330 MPa at its end. Our limit is 1,320, so there's no margin. On top come a millimetre of air and a 4.5 mm plate that carries the lug. From the front nothing changes, only from the side.
- **This coil has no preload:** 15° soft, 90 N·m at its end. The arm then feels up to 62 N·m in 3D and up to 71 in the stricter sum. A preloaded one stores about half as much again, so it gets still taller.
- **Only for falls from 60° outward, about 84 deep would do** (scaled, not laid out). Straight compression springs come out deeper. In the upper arm there are about 35 mm free along the arm, and springs there need 45 or more.
- **Weight:** spring, plate and thicker parts add roughly 0.35 kg, so this arm would be about 0.15 kg heavier than today's, not 0.2 lighter.
- **Inward** it's soft from −8 to +7°, so J2's software limit goes from −4 to −9°. The arm still hangs straight down (−10°).
- **Outward, the 15° don't fit behind the 125°.** Beyond −135° the arm can hit the chest when J1 points up or back. So the soft part has to start at about −120°, and **J2 reaches about 110° outward instead of 125.** With J1 near 0 there would be room for more, but the stop can't tell.
- **The planned milled parts are too thin for comfort:** part 4 yields at 73 to 78 N·m, against up to 71. With 1.5 in hand it takes 106:

| milled 6061-T6 | planned | for the unbraked fall | yields at | more weight than planned |
|---|---|---|---:|---:|
| part 3 | 3.6 mm | 4.1 mm | about 107, scaled | about 25 g, scaled |
| part 4, J3 / J4 | 9.6 / 8 mm | 12.7 / 11 mm | 106 | 50 g |
| part 5, J4 / J7 | 7.2 / 6.35 mm | 8.5 / 8 mm | 119 | 23 g |

  Still today's shapes and today's screw circles, ±20 %. The slim arm gets new ones, so this has to be done again.
- **The weakest point is probably the RS00 at J3, not the aluminium.** Its bearing gets roughly 50 N·m of tilting load in that fall, estimated, and RobStride gives no limit. The same goes for J1's RS02 with up to 71. **Test both before the arm goes above 60° outward: 65 and 90 N·m (1.25 times), 20 times each.**
- **J3's output screws, 6 × M3 on 27 mm,** get about 1.2 kN each, about 40 % of what a class 8.8 screw takes. The motor's 5 mm of thread isn't checked. J1's 6 × M4 get 2 kN, about 40 %.
- **Not calculated:** part 2 and J1's plate. Both would be new parts anyway.
- **With braking as calculated all of this shrinks to about 10 N·m at the stop.** But it only counts once the [RS06's own brake test](../../build/BRAKE-TEST.md#if-j2-gets-one-rs06-instead-of-two-rs02) has passed, and the stop has to hold without it.

## Bare metal stops, without anything soft (2026-12-23)
**Cam wants no rubber and no coil. By metal alone nothing found so far holds a limp fall from the full height.** Calculated only: arm as an elastic spring of 2,000 to 2,800 N·m/rad (part of that is a guess), motor friction low, about 40 random poses per run. The stops sit where they did, −80 / +185° at J1.

| arm raised, bare metal, thicker milled parts | 0.35 kg in the hand | empty |
|---|---:|---:|
| sideways, arm feels at most 80 N·m (1.5 in hand) | about 40° | about 50° |
| sideways, just before it bends (120) | about 60° | about 75° |
| only to the front, 1.5 in hand | about 75° | about 80° |


**Again with parts 2 to 5 in 7075 (2026-12-23), sideways falls only, motors off.** Calculated, nothing measured. Range from arm stiffness 2,000 to 2,800 N·m/rad and motor inertia 0.03 to 0.06 kg·m² (guesses), low friction. The gripper is always on.

| limp fall sideways from | empty hand, at J2's stop | 0.35 kg |
|---|---:|---:|
| 40° | 41 to 58 N·m | 55 to 73 |
| 60° | 63 to 88 | 83 to 110 |
| **90°, level** | **92 to 128** | 120 to 159 |
| 110° | 107 to 149 | 139 to 185 |

| empty hand, from level, worst case 128 N·m | gets | bends at | margin |
|---|---:|---:|---:|
| part 2, where the stop is | 128 | about 250 | 1.9 |
| part 3 | 128 | about 245 | 1.9 |
| part 4, 9 mm | about 83 (65 %) | about 160 | 1.9 |
| part 5 | about 59 (46 %) | about 208 | 3.5 |
| J1's six M4 | about 2.0 kN each | | tightened harder than that |
| **J1's bearing (RS02), tilting** | **128** | **no figure from RobStride** | **unknown** |
| **J3's bearing (RS02), tilting** | **about 83** | **no figure** | **unknown** |
| **J4's bearing (RS00), tilting, only with J3 turned 90°** | **about 59** | **no figure** | **unknown** |

- **With 0.35 kg from level the metal still has about 1.5.** The stop's local dent isn't calculated.
- **This isn't permission to raise the arm.** The bearings are untested, the new shapes of parts 2 to 5 aren't drawn, and the falling hand is still fast (about 4.5 m/s).
- J1's block and pins aren't touched in this fall.

- **J2 sets the limit.** Straight out sideways it was 140 to 165 N·m with the load, over all poses of J1.
- **Letting J1 swing past** (stops at −170 / +190°) works only for an arm that swings straight front to back. Out sideways it spins round J1's axis and hits with up to 176. With no stop at all it turns up to 610°.
- **A thicker arm doesn't help much:** it's also stiffer, so the hit gets harder.
- **What would hold from any height: the motors brake the fall with their input shorted.** With 0.1 ohm or less between plus and minus, wires included, J1 gets up to 72 N·m and J2 43 with 0.35 kg. With 1 ohm it's 115 and 93, with nerv's 6.8 ohm resistor 161 each. All motors of an arm share that resistance. With half the calculated braking J1 gets up to 125. **Not measured,** and it needs a switch on nerv's arm ports, unless the motor brakes by itself without power, as its manual hints. [Hand test](../../build/BRAKE-TEST.md#can-it-be-decided-without-a-motor). Not decided.
- **The motors' bearings have no published limit** for any of these loads.
- **The motor's own braking without power** ([RS02](https://files.seeedstudio.com/products/RobStride/Product%20Literature/RS02/RS02User%20Manual251112.pdf) and RS00 manual, 4.2.5): on from the factory, felt "if the motor is rotated rapidly while unpowered". **RobStride gives neither the speed where it starts nor how strong it is.** Published: 1.22 N·m/A and 9.6 V/krpm for the RS02, 1.48 and 9.5 for the RS00. Winding about 0.55 and 1.5 ohm, from a vendor page. If it shorts the windings fully (assumed), about 1.55 N·m per rad/s for an RS02 and 0.84 for the RS00:

  | starts at, at the output | J1 / J2, 0.35 kg | 1.5 in hand (80)? |
  |---|---:|---|
  | 2 rad/s | 44 / 41 | yes |
  | 3 | 68 / 64 | yes |
  | 4 | 91 / 85 | no, 1.3 |
  | 6 | 135 / 126 | no, bends |

  So it would have to start below about 3.5 rad/s, half a turn per second. Cam doesn't want bench tests for this (2026-12-23).

### J2's stop under the front cap
**For 411 mm wide shoulders, not used for now (2026-12-23).** The shoulders get narrower again; the idea stays, the numbers will change.

2026-12-23, coordinator's yes. **Why:** the old stop, two shoulders on part 2, stood where the new arm skin swings past. The seam would have become a 6 mm groove.
A pad milled on the front part 3 (23 to 33 mm from J2's axis, 7 and 5.6 mm high) lands on the edges of part 2's front cheek. One side only: J2's cable loop lies in the back cap.

**Calculated, nothing measured.** Force where it lands, screws with preload, contact that can open, push of the falling arm at both ends. 2 mm blocks, part 3 1.5 mm.

| | 128 N·m | 192 N·m (1.5 times) | limit |
|---|---:|---:|---|
| force on the pad | 6.4 kN | 9.6 kN | |
| part 2, inner corner at the hub, 1.6 mm blocks | 291 MPa | 431 MPa | yields at 400, breaks at 490 (plate minimum, certificate) |
| part 2, hub's rim, where it presses on the motor | 397 | 562 | pressure at a contact line |
| part 3, beside the contact | 324 | 486 | yields at 435, only next to the contact |
| pad, even contact / only 2 mm of the width carries | 84 / 222 | 127 / 333 | |
| J1's screws, highest | 4.2 kN | 5.1 kN | 8.5 (12.9) |
| J3's M3, highest | 2.3 kN | 2.9 kN | 4.2 (10.9) |
| J2's front M4, preload and side load, if friction doesn't hold | 508 MPa | 619 | 970 (12.9). **8.8 is too weak** |
| end angle gives way, at most | 1.9° | 2.6° | shells: 5.5° free inward. **Outward 0° so far, the sleeve needs 3.5°** |

- **With the floor at its old 6.5 mm part 2 didn't make it:** about 500 at 192. Now it's 8.1 mm inside r 37.
- **J2's front output tilts with about 40 N·m at 192** and opens at about 75, so it stays closed. **The motor's own bearing gets up to about 190 N·m of tilt at 192 (130 at 128)** if the back motor doesn't help. RobStride gives no limit, same as for J1.
- **The inner corner at the hub needs a radius,** 1.5 mm or more, for the shop.
- **To check on the first RS02:** preload of 3.5 kN per M4, threads as strong as 6061-T6, 6 mm deep, output disc as good as rigid.
- **Crooked contact, part 3 redrawn for the smooth shell:** the pad's pointed outer corner yielded (about 45 mm³ over 435 MPa at 128 N·m). Set back 0.5 mm past r 30.6, nothing goes over 435 at 128 in the calculation, with the force of the old, longer contact. **Not finished:** the shorter contact raises the force by about 12 %, to 7.2 and 10.8 kN, and that wasn't calculated, neither for part 3 nor for part 2.
- J1's cable cuts aren't in part 2 yet and weren't calculated in this shape.

### Plain stop and part 2, drawn
[`lymb_mini_shoulder.loon`](../../lymb_mini_shoulder.loon), **do not make**. Files and what was checked: [MINI-PARTS.md](../../build/MINI-PARTS.md).
- **J1:** one lug under part 2's floor, one curved steel block (65 g) on the chest in front, held by the front post's three screws and two pins, one by each end. At 4.3 kN sideways a pin gets 2.8 kN at most if the pins carry it alone, and the block about 450 MPa apart from the sharpest corners. So it has to be 42CrMo4, hardened and tempered to at least 700 MPa yield. Metal meets at −80 and +185°. No rings, no cage.
- **J2: no extra part.** Metal meets at 2.5 and 189° outward, counted from J1's own plane. [New place for the stop](#j2s-stop-under-the-front-cap): under the front cap.
- **Part 2 is one milled piece of 7075-T651,** 344 g, and replaces the two bent brackets. J2's axis lies 76 mm in front of J1's face (62 before Cam chose the covered look).
- **Part 1, the chest plate,** 4 mm 6061-T6, about 90 g, in the same file. Nine countersunk M3 into the RS02. The outline follows rose's posts and isn't final.
- **J1's and J2's cable:** [below](#cables-through-the-shoulder).
- **Part 2 stays within 53.5 mm of J1's axis from 13.5 to 22 mm in front of its face,** for the chest's skin (rose), and within 60 mm further out. J2's screw heads reach about 62. Its shoulders have feet on the inside to make up for that. J1's plug points 30° off straight down, to the front.
- **The smooth shoulder cap stays within 74.5 mm of J1's axis, all the way round** (agreed with rose, 2026-12-23), and no bigger than in `arm/study/look/mini_look.loon` closer to the chest. Rose's lugs for the support bow are drawn 5.7 mm away from it. **While those lugs are fitted the arm can't go straight up:** it touches them from about 145° sideways and 125° forward (C). They come off with four M5 screws each once the robot no longer needs the support.
- **The arm's shells, not the chosen look any more (2026-12-23, the smooth closed ones in `arm/lymb_mini.loon` are the target):** four prints: two closed sleeves and two halves for the forearm. The motors at J2 and J4 stay bare, because part 2 passes 42 mm from J2's axis. The elbow bends 125° to one side (checked in the drawing, metal and shells) and at least 90° to the other. The K1 has 129 and 39.
- **Not checked:** the plate on rose's new posts, the chest's skin, the bearing, the cable's bending life.

### Cables through the shoulder
[`lymb_mini_cables.loon`](../../lymb_mini_cables.loon), 2026-12-23, **do not make**. Drawn and calculated, never tried with real wire. Right arm, the left one is its mirror image. The same for A and B, only the straight piece up to J2 is 12 mm longer for B.

**The hole in part 2's floor was in the wrong place.** It came out under the arm's round end with 0.5 mm of room. The new way needs changed cuts in parts 1 and 2. **They aren't in the part files yet,** they go in when part 2 is redrawn after Cam's choice.

- **Wires:** plus and minus in thin-walled 16 AWG silicone wire (Cooner AS999-16, 2.18 mm, 150 °C), the bonding wire in AS999-18 (1.83 mm), a CAN pair of 1.0 mm wires side by side. Stacked: 7.2 mm. **The usual 16 AWG silicone wire (3 mm) doesn't fit.** Bundled in 60 °C air, calculated: 87 to 102 °C at a lasting 15 A, 138 to 195 °C at a lasting 24 A, over the wire's limit. 3 m there and back loses 0.8 V at 15 A.
- **J1:** flat spiral between chest plate and part 2, about 2.9 to 3.7 turns, about 0.55 m. By its length 12 to 14 % to spare over the 265°.
  - **Chest's end, outside:** down through a slot in part 1, over the motor's face, then between the motor and rose's front upright, in a sleeve, at most 41 mm forward of J1's axis. Rose has confirmed the room and rounds the edge of the window there. Smallest bend about 6.5 mm at the wire's middle. That bend doesn't move.
  - **Arm's end, inside:** climbs along the hub through a slot in part 2's floor, passes below the arm's round end with no air to spare at one spot (it just touches in the drawing, so the shell has to give way there by about 0.5 mm), and comes up beside the rear cheek.
- **J2:** one loop in the back cap, 7.2 mm wide in 8.2 mm of room. Inner run on the cheek's rim, one bend of about 10.8 mm radius, outer run at 47 mm back to a clamp on the arm. About 130 mm from the straight piece to the clamp, without spare. The bend travels, nothing twists.
- **Part 2 gets about 2 % weaker** (block model, 1.5 mm, slot on the other side of the hub; 2 mm for this one: 143 to 158 N·m in 6061 against 151 to 165 without). In 7075 that's still about 240.
- **Checked in the drawing:** 28 positions, J1 −80 to 185°, J2 2.5 to 189°. The cables miss parts 1 and 2, the stop block, J1's motor and each other.
- **Sticks out:** at the arm's end the bottom wire reaches 55 mm from J1's axis, 21 to 22 mm in front of its face. The hole in rose's cover is 56 mm in radius there, so that passes with 1 mm (rose, from the drawing). No further out than this.
- **Replacing J2's loop** without taking the motors apart: back cap off, loop out. **No plug fits there,** the XT30 (2+2) is 12.3 mm wide. So one crimp per wire at each end, one set beside the cheek, one inside the upper arm. **The crimps sit outside the moving part of the loop, each one insulated and fixed in place** (coordinator, 2026-12-23), because wires break first right beside a crimp. So the loop is also clamped between each crimp and the part that moves. Not drawn. J1's spiral only comes out with part 2 off.
- **Not known:** how long the wires last, how the stack behaves when it moves (it may need a thin tape around it), and whether the layers climb over each other.

## Before the arm goes above the present limit
1. The bench test above, passed.
2. The milled part 4 has held 60 N·m three times.
3. Rose's calculation of plate and disc, with the turned stop.
4. J2's far stop drawn and tested, J2's cable tested for its range.
5. **Near people above the shoulder: not before the coordinator and Cam have seen the falling speeds.** Braking brings the hand from about 4.4 to 2.7 m/s. Whether that's acceptable isn't shown. A brake that holds would solve it, braking alone doesn't.
