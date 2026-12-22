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
| J4, elbow, both ways | 90 / 90 | 130 / 120 | **129 / 39** | 128 / 119 in the model, 120 / 2 in the manual | 120 / 60 | 125 / 56 | 95 / 20 | **125 / 115** |
| wrist roll | J7, not limited here | | none | none | 113 / 113 | 110 / 110 | 105 / 105 | as now |

- J1 "no end" is the bare motor. J2 to J4 "with no stop" is where our metal touches, without cables.
- **K1's upper-arm turn and elbow:** its model names them "elbow pitch" and "elbow yaw", its manual "shoulder yaw" and "elbow". I took the manual's names.
- **T1's elbow contradicts itself** between the maker's model and manual. The model's elbow range is −119 to +95, its upper-arm turn ±128.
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
| **J2** | 125° outward anywhere, 170° with J1 near 0 | the −60° limit, because a fall bends the arm. There's no stop at the far end | braking when the power is gone, and **a second soft stop near −185°.** Inward stays −4°, about like the K1 |
| **J3** | nothing | cable limits the software to −190 to +90° | nothing |
| **J4** | 125 / 115° | the shells stop it at 90° | wider openings in the shells. The metal goes to 130 / 120° |
| **chest E** | | not J1: it turns freely all round, with J2 from hanging to 135° outward (rose, no tolerances, no cables). Beyond 135° the arm can hit the chest when J1 points backward or up | J2's limit depends on J1 in software |
| **head** | | rose left it out, because it's being redesigned | check again with the new one |
| **cable** | | J1's travel doesn't get longer, it only moves. J2 gets a much longer way | the slot in J1's plate and the post must be checked again after turning. **J2's cable isn't checked for 170°** |

**A stop that allows more than 360° isn't needed.** Straight up in front plus 75° back is 255°, and the present ring gives 265. It would need a loose ring between lug and post, and there's no room in the sleeve for a track.

**What turning the stop costs:** less range backward (75 instead of 115°, still more than the K1), and harder falls onto the back end. Limp arm with 0.35 kg, no braking, same spring:

| robot leans | stop as now, −120 / +145° | **turned, −80 / +185°** |
|---|---:|---:|
| upright | 13 N·m, 15° of 25° travel | 25 N·m, 25° |
| 10° back | 17 N·m, 17° | 27 N·m, 24° |
| 20° back | 20 N·m, 20° | 29 N·m, 26°, touches metal |
| 30° back | 23 N·m, 22° | **31 N·m, 27°, touches metal** |

Fine for the milled parts (about 78 N·m). **Not for the bent ones,** which start to bend at 31. The disc's own strength at the solid end has to be added to rose's plate calculation.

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
| **short the motor's input when the power is off** | about +50 g, in the chest (guess) | $10 to 30 | a small board or relay per arm | any pose with the milled parts, if it works | **whether current gets through the unpowered motor.** Doesn't work with reverse-polarity protection at its input |
| short the windings directly | about +50 g per motor (guess) | $10 to 30 per motor | inside or behind each motor | any pose | means opening every motor. Not recommended |
| buffer (supercaps) | 350 g for both, in the chest | $80 to 120 for both | about 300 cm³ | pack off, fuse or port open. **Not the e-stop,** nor a torn arm cable or a hung nerv | charger, isolation |
| brake at the output, one joint | **+700 to 950 g** | not found | 82 to 105 mm across, 22 to 42 mm thick | any pose, and it holds the arm up | needs a new shoulder |
| motor with a brake built in | +340 g per RS02 replaced | $580 to 760 (reseller) | 60 mm long | any pose, holds | the brake's place and stopping ability. A reseller of its sister model says not to use it as a safety stop |
| spring that carries part of the weight | +150 to 300 g | not estimated | [doesn't fit](../mini-j1-balance/README.md) | nothing by itself, the arm still falls | everything |

Brakes: [Kendrion Slim PM](https://www.kendrion.com/fileadmin/user_upload/Downloads/Brochures_and_Flyers/Industrial_Brakes/202511_kendrion_ib_broschuere_slim_pm_line_englisch_low.pdf), 8 N·m, 0.7 kg; [Mayr](https://www.mayr.com/produkte/dokumentationen/bremsen/roba-servostop/p_898000_v06_en_05_10_2023.pdf), 9 to 11.5 N·m, 0.81 to 0.94 kg. Motor with brake: [LKTech MG6012E-i8B](https://rcdrone.top/products/lkmtech-mg6012e-i8b-v3-motor), 6 / 16 N·m, 718 g against the RS02's 380. Electrical figures: nerv.

### Recommendation
1. **Milled parts, and shorting the motor inputs whenever the arm has no power.** It's the lightest way, covers the e-stop, and stays out of sight in the chest. It must never close onto a live port.
2. **Bench test first, before anything is designed around it.** It needs one RS02 and a weight.
3. **If the test fails:** the range stays limited until there's a motor with a brake or a heavier arm. The choice goes back to Cam.
4. **No buffer for now.** It doesn't help at an e-stop.

**The bench test** (nerv's list, with a pass mark): RS02, output shaft level, a lever with a weight that makes 4 N·m when level. Let it fall and log the speed.
- (a) no power, input open, `damper` 0 and 1
- (b) no power, input shorted
- (c) powered but not enabled, `damper` 0 and 1
- (d) after the CAN timeout, `damper` 0 and 1

| settled speed at 4 N·m | means |
|---|---|
| about 4.5 rad/s | works as calculated |
| up to 7 | half as good, still enough for the milled parts |
| **above 7** | **not accepted,** calculate again |

A lever slows down on its way, so 4 N·m only lasts near level. A drum with a cord and a hanging weight keeps the load constant and gives a clean figure. Same test for the RS00 with its own load. Keep hands and feet clear.

## Before the arm goes above the present limit
1. The bench test above, passed.
2. The milled part 4 has held 60 N·m three times.
3. Rose's calculation of plate and disc, with the turned stop.
4. J2's far stop designed, J2's cable checked for 170°.
5. **Near people above the shoulder: not before the coordinator and Cam have seen the falling speeds.** Braking brings the hand from about 4.4 to 2.7 m/s. Whether that's acceptable isn't shown. A brake that holds would solve it, braking alone doesn't.
