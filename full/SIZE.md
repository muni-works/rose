# rook full: size, motors, weight

**Layout. No part is drawn yet and nothing is measured.** The mini's joints enlarged 1.664 times, then legs 48 mm longer and shoulders 40 mm further in on each side. Sums: [`size.ts`](size.ts). Motor positions: [`size_motors.loon`](size_motors.loon).

| | |
|---|---|
| Height | 1.82 m |
| Weight with battery | goal 70 kg, the list adds up to 68, likely 63 to 74 |
| Joints | 31: 6 per leg, 7 per arm, 3 waist, 2 neck |
| Width | 53.5 cm at the shoulders, 61 with the arms hanging, 40 at the hips |

![Front, three-quarter and side](look/look.jpg)

The outer shape is in [`look/`](look/): shapes, the check that every motor fits, and the pictures. It's a look, not a part. The two widths once compared: [`size.jpg`](size.jpg).

## Lengths, mm
| Above the floor | | From joint to joint | |
|---|---:|---|---:|
| Top of the head | 1,820 | Upper arm | 291 |
| Chest's top edge | 1,565 | Forearm, elbow to the lock for the hand | 239 |
| Shoulder | 1,427 | Thigh, hip to knee | 482 |
| Hip, forward/back axis | 928 | Shin, knee to ankle | 387 |
| Hip, turn and sideways axes cross | 780 | Between the legs' middles | 260 |
| Knee | 447 | Hips, outside | 396 |
| Ankle | 60 | Arms hanging, outside | 608 |

## Hip: the turn motor sits above the sideways motor
Order from the pelvis down: forward/back, turn, sideways. The mini has forward/back, sideways, turn. That takes the turn motor out of the thigh, which gets 110 x 107 mm in the middle instead of 128 x 128.

**In the walking simulation it costs nothing.** Mini scaled to 70 kg, straight walk set to 0.8 m/s, which really made about 0.55, same 24 shoves for both ([`hip-order.ts`](../mini/walk/new-legs/hip-order.ts)). N.m, mini's order / this one, runs that stayed up:

| | Average (rms) | 99 % of the time under | Highest, motors held to 120 |
|---|---:|---:|---:|
| Forward/back | 41 / 40 | 101 / 99 | 120 / 120 |
| Sideways | 35 / 35 | 87 / 86 | 120 / 120 |
| Turn | 24 / 23 | 64 / 62 | 120 / 120 |
| Tipping on the forward/back motor | 35 / 29 | 89 / 75 | 126 / 146 |
| Still up | 16 of 24 / 16 of 24 | | |

With 24 other shoves 14 / 20 stayed up, and tipping reached 134 / 195 once. Not simulated: toes turned out. By hand that puts up to 55 on average on the sideways motor.

**Longer legs** add about 6 % to the knee and 1.5 N.m to the forward/back motor, on average. With the knee at its real limit of 240 it averages 60 N.m, 99 % of the time under 134, and 33 of 48 shoves stay up (35 with the shorter legs).

**The forward/back motor runs at its rating (35 to 40 with good cooling).** Its heat has to go into the frame.

**A bearing of our own carries the tipping,** because RobStride gives no limit. One at each of the three hip joints: an ordinary ball bearing, 61816-2RS, 80 x 100 x 10 mm, sealed. Force and tipping together, at the simulation's hardest moments:

| Joint | Tipping, N.m | Margin at 11.2 kN | at 13.3 kN | Tips by, degrees |
|---|---:|---:|---:|---:|
| Forward/back | 195 | 1.5 | **1.8** | 0.14 to 0.16 |
| Turn | 170 | 2.2 | **2.6** | 0.14 to 0.16 |
| Sideways | 203 | 1.8 | **2.1** | 0.15 to 0.16 |

Sellers state 11.2 to 15 kN static for the same size, so buy one that says 13.3 or more. By calculation, with stiff rings and an estimated ball size.

**The motor drives through five spring steel sheets,** 0.2 mm each, held inside at radius 23 and outside at 31. They bend with the tipping, 120 to 135 MPa typical and 186 at most, and carry the full 120 N.m with 36 MPa. 3 N.m of tipping still reach the motor. **Sideways push isn't kept from it:** 1.1 to 4.7 kN, depending on how stiff the motor's own bearing is. Nobody has stated that.

![Hip metal](look/hip.jpg)
Left hip, drawn in [`frame/hip.loon`](frame/hip.loon). **Draft, not for making.**

| Part | Per robot | Made from | Weight each | Margin, goal 1.5 |
|---|---:|---|---:|---:|
| Pelvis tube, both forward/back motors inside | 1 | stock tube 5 x 1/8 inch, 6061 | 410 g | 2.9 with its rings |
| Bearing ring | 4 | 6061, turned and drilled | 100 g | see tube and bracket |
| Hip arm | 2 | 7075, milled | 390 g | 2.3 |
| Bracket: a piece of the same tube with a turned hub | 2 | 6061 | 280 g, 380 with its ring | 2.6 |
| Drive sheets, 5 per joint | 30 | spring steel 0.2, laser cut | 8 g | see above |

Margins are from the exported parts, at the simulation's hardest moments, calculated as if everything that touches were joined solidly.

**Open:** the screws between tube, rings and hub, the holder up to the waist motor, end stops, cables, and the tube's real inside (the motor has 0.3 mm of air).

**Checked again with the loads of both walks below, shoves included.** Thigh head 3.6, hip arm 2.9, bracket 3.3, pelvis tube 2.9, bearings about 2.1 forward/back, 1.8 turn, 2.2 sideways. The turn joint tips more than before, up to 225 N.m instead of 170. All stay over 1.5.

## Walk and heat
**Default walk: 0.4 m/s, with a straighter standing knee. 0.55 m/s for short stretches, with the old walk's settings.** Both in [`walk/walk.json`](walk/walk.json), printed by [`walk/table.ts`](walk/table.ts). At 0.4 the body is 2 cm higher than in the old walk, steps are 10 % longer and slower. After a shove both take quick short steps for 1.5 seconds.

| | 0.4, old walk | **0.4, default** | **0.55, old walk, used** | From |
|---|---:|---:|---:|---|
| Standing knee bent, degrees | 45 | 38 | 44 | simulation |
| Forward/back, average N.m | 34 | **28** | **42** | simulation |
| Sideways | 30 | **29** | **30** | simulation |
| Turn | 23 | **18** | **26** | simulation |
| Knee, both motors together | 71 | **53** | **73** | simulation |
| Falls without a shove, runs of 7 seconds | 0 of 32 | 1 of 56 | 0 of 32 | simulation |
| Still up after a shove | 78 of 96 | 68 of 96 | 79 of 96 | simulation |
| Heat, both forward/back motors together, W | 163 | **111** | **249** | torque x maker's figures |
| Minutes to 75 degrees, no heat lost | 11 | **14** | **8** | estimate |
| Minutes, metal behind and a plain cover | 14 | **28** | **10** | estimate |
| Minutes, with a small fan and vents | 19 to 26 | **60 or more** | **12 to 15** | estimate |

- Minutes count from 25 degrees to the first motor's housing at 75. With heat loss that's the knee at 0.4 before, the forward/back pair in the others.
- **The heat paths are estimates, nothing is measured:** 2,300 J per degree for two motors in their tube, 1,050 for the sideways motor, 700 to 1,300 for the metal behind at 1.2 to 3 W per degree, 0.5 W per degree through the cover, 1.2 to 2 W per degree with a fan.
- **The price of the straighter knee:** it catches fewer shoves. At 0.55 m/s that was 60 of 96 for only 2 minutes more, so the old walk stays there.
- Not drawn: fan and vents. No belt.

## Thigh and knee metal

![Thigh metal](look/thigh.jpg)
Left thigh, drawn in [`frame/thigh.loon`](frame/thigh.loon). **Draft, not for making.** **The knee is being changed:** its motors move into the shin, two side plates on the thigh hold them. Saddle, knee tube and knee plates below will be replaced.

| Part | Per robot | Made from | Weight each | Margin, goal 1.5 |
|---|---:|---|---:|---:|
| Head, in front of the sideways motor | 2 | 7075, milled | 660 g | 2.3 |
| Thigh tube | 2 | stock tube 3.5 x 1/8 inch, 6061, sawn straight, 172 long | 400 g | over 1.9 |
| Saddle, thigh tube to knee tube | 2 | 6061, turned, one curved cut | 280 g | over 1.9 |
| Knee tube, both knee motors inside | 2 | the pelvis's tube, 112 long | 360 g | over 1.9 |
| Knee plate | 4 | 6061 sheet, 4 mm, laser cut | 50 g | over 1.9 |

Both thighs: 3.6 kg. Margins as at the hip: exported parts, hardest moments, joined solidly.

**The head has to be milled.** Between the sideways motor and the thigh's cover are only 28 mm. The thigh tube itself, cut open there, had a margin of 0.3.

**Open:** the screws, the shin's side plates on the knee motors, end stops, cables. The knee's cover has to get up to 2 mm fuller low at the back, left and right, or the knee tube's ends come too close to it.

## Knee: two RS04 on one axis
**Decided: (b).** 
Standing on one leg with the knee at 90 degrees needs **193 N.m** (182 before the legs got longer; the table and figures below still have 182), hip straight over the ankle. It's more than the 167 scaled from older legs, because the mini's thigh is longer than its shin.

| | Peak at 90 degrees | All the time, walking | Fastest, no load | Weight | Width | Moving parts besides motors |
|---|---:|---:|---:|---:|---:|---|
| One RS04, direct | 120, **too weak** | 29 to 40 | 20.9 rad/s | 1.4 kg | 52 mm | none |
| (a) RS04 with rods | 240 | **29 to 40** | 19.8 | 2.2 kg | about 85 | crank, rod, 2 rod ends, knee bearings |
| **(b) two RS04** | **240** | **57 to 80** | **20.9** | **3.0 kg** | 104 | **none** |
| (c) RS04 with 2:1 belt | 228 | 54 to 76 | 10.5 | 2.7 kg | about 100 | 2 pulleys, belt, tensioner, bearings |

- **Rods can't hold 2:1 over a knee.** For 108 degrees of knee the motor would have to turn 216, and a rod locks up before 180. The best rods found give 2.1:1 in a deep squat but only about 1:1 between 20 and 40 degrees, where the robot walks. Kept over the whole range, 1.27:1 is the most.
- **Walking needs 38 N.m on average at the knee, 53 at a quicker pace.** With one RS04 or with rods that's at or over its limit. With two it isn't.
- (b) costs 0.8 kg more per knee than (a), 1.6 kg in all, and one more motor per leg. It fits the enlarged cover: 151 mm outside, about 133 needed.
- Weight and width of (a) and (c) beyond the motor are guesses.

**Hip forward/back: one RS04, direct.** It needs about 109 N.m in the same squat and up to its full 120 when shoved. That's tight. Two motors per side don't fit into the pelvis: 111 mm each side, 100 there. Rods can't: the hip swings 145 degrees. A 2:1 belt would do, for about 1.3 kg more per side. First step if the hip turns out too weak.

**Speed is enough.** In the mini's walking simulation, shoved, the knee reaches what would be 7.8 rad/s here. An RS04 still gives about 95 N.m at 13.6 rad/s. Holding every joint to about 6 rad/s didn't make it fall more often: 16 of 24 shoves ended upright, against 15 without the limit.

## Motors and torque, N.m
| Joint | Motor | Needed on average, 0.4 / 0.55 m/s | It gives all the time | Needed at most | Peak |
|---|---|---:|---:|---:|---:|
| Hip forward/back | RS04 | 28 / **42** | 29 to 40 | **120** | 120 |
| Hip sideways | RS04 | 29 / 30 | 29 to 40 | 105 | 120 |
| Hip turn | RS04 | 18 / 26 | 29 to 40 | 73 | 120 |
| Knee | 2 x RS04 | 53 / 73 | 57 to 80 | 182 | 240 |
| Ankle, both motors, rods about 1.8:1 | 2 x RS06 | 25 / 16 | 29 to 40 | 128 | 130 |
| Waist lean, both motors through rods | 2 x RS04 | 56 at 30 degrees | 57 to 80 | 79 at 45 degrees | 240 |
| Waist turn | RS03 | small | 13 to 20 | 37 | 60 |
| Shoulder, 2 per arm | RS03 | 18, arm level | 13 to 20 | 36 with 3 kg | 60 |
| Upper arm turn, elbow | RS06 | 5 | 8 to 11 | 15 with 3 kg | 36 |
| Forearm turn, 2 wrist joints | RS00 | 1 | 3.6 to 5 | 3.6 with 3 kg | 14 |

- "All the time" is the maker's figure, standing still to turning, on a large metal plate. A real mount gives less. **An RS04 holds its full 120 only for 1 to 3 seconds.**
- Leg figures are the mini's simulation, scaled by weight and height, +-30 %. The rest is by hand. The simulated knee and hip were cut off at 120.
- **Hip sideways is the one to watch.** Recordings of another small robot, scaled the same way, gave up to 60 there on average instead of 30. Standing on one leg takes 77.

## Do the motors fit?
![Motors inside the outer shape](look/look-motors.jpg)

Every motor and the battery keep at least 5 mm to the outside, 3 in the arms, room for a 2.5 mm cover included. Not checked: brackets, cables, the computer, raised arms.

- **Moved from the enlarged positions, no joint moved except the hip turn:** waist lean motors 17 mm forward, ankle motors 10 and 23 mm back, upper arm motor 85 instead of 132 mm from the shoulder. The first shoulder motor stays where it was, its face is now 77.3 mm from the shoulder's middle.
- **The battery is a new block,** 140 x 124 x 227 mm, 3 layers of 32 cells, between the shoulder motors. The old block ran into them, that was a mistake in the first layout.
- One ankle rod passes the lower ankle motor with 0.8 mm. To be solved with the metal.
- Hand and forearm clear the hips by 26 mm when the arm swings.
- **Waist lean** works like the mini's ankle: a cross joint in the waist, two RS04 low in the chest, two rods. It should need no extra height, but takes the lowest 12 cm of the chest. It weighs about 3.7 kg, the two motors included (metal guessed).
- The waist cover has to give way when the chest leans. Not drawn.

## Weight, kg
| | | Range | From |
|---|---:|---:|---|
| 12 RS04: hips 6, knees 4, waist 2 | 17.0 | | maker |
| 5 RS03, 8 RS06, 6 RS00 | 11.2 | | maker |
| Metal frame, legs and body | 12.0 | 7.5 to 17 | estimate |
| Metal frame, both arms | 3.6 | 2 to 5.5 | estimate |
| Screws, rod ends, bearings | 1.5 | 1 to 2.2 | guess |
| Battery with case | 7.8 | 7.3 to 8.6 | estimate |
| Head with 2 neck motors, neck | 2.6 | 1.9 to 3.4 | estimate |
| 2 hands at 0.7, with their locks | 1.7 | 1.2 to 2.5 | given, guess |
| Covers and soles | 7.6 | 5.6 to 9.3 | scaled from the mini, 2.5 mm walls |
| Power board, converters, sensors | 1.5 | 0.9 to 2.2 | guess |
| Wiring | 1.6 | 1 to 2.5 | guess |
| **Total** | **68.1** | **63 to 74 likely** | |

**The frame decides.** For 70 kg it may weigh 17.5 kg, arms included. The mini's frame enlarged with metal of the same thickness would be about 22.6, and the robot about 75.

## Battery
Slow walking takes about **690 W**: 410 heat in the leg motors, 80 motion, 100 computer and idle motors, 100 arms and waist. The last two are guesses.

**96 cells of 21 x 70 mm, 5 Ah, 12 in series: 1.73 kWh, about 2 hours.** 1.6 hours if it draws 30 % more. Only about 1 hour if the legs need as much torque as in those recordings.
