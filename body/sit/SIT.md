# Can the mini get down when its head computer dies?

> **NOT VALID FOR THE NEW LEGS (24 December 2026). Don't program it.** Every path here ends with the knee at about 123 degrees, resting on a stop at 124. The new legs' knee stop starts at 110.5 and the program ends at 107. New end angles and new runs are needed before any session off the hoist.

> **State of 2026-12-23. Parts of this page are history:**
> - **hart, audit, the panel board, the chest blowers and the brake plugs no longer exist.** The battery is a bought pack, reviews are done by the coordinator. Gas openings, spacers and other wishes from hart below don't count any more.
> - **The neck is motors only, without a slipping clutch.** Every row here with a head that nods freely, and `NECK=0.4`, comes from the old neck. With power the new neck holds the head; without power only its motors' own drag does. Not simulated again.
> - **Bought motors get no bench tests (Cam), so joint friction stays an open risk.** Best value: about 0.6 N.m for an RS02 (a hint from its data sheet), against the 2 N.m most tables here assume. RS06 and RS00: no figure. **So don't count on the robot sitting by itself without power.** It stays in its support, sitting too. It can only be judged on the finished robot in the support.

**From standing: mostly, with a squat that ends resting on the joints' end stops and then needs no power.** In simulation 198 of 210 random runs end sitting (90 to 97 %). One of the 12 failures is a fall, the others have a tilted foot or don't quite come to rest. **That holds only if each unpowered joint has about 2 N.m of friction,** which nobody has measured, and with a foot and end stops that aren't drawn yet.

**In mid-step: no.** Both feet must be side by side.

So walking stays under an overhead support that can carry the whole robot, and nobody should count on this yet. Simulated only, in MuJoCo 4.2.0.

> **RULE (coordinator, 2026-12-22): until the neck's finger protection has passed its test, nobody within reach of the head, in any pose on the robot.** Standing, going down, sitting and getting up, motors on or off. Without power the head can fall to its stop and squeeze a finger, and the body leans while it sits down: up to 27 degrees forward, 20 back and 7 sideways in 105 simulated starts. Not an upper bound: joint friction is a guess. The test and the reasons: `battery/HEAD_LFP.md`, section 6b ([#221](https://github.com/muni-works/rose/pull/221), not on main yet).
>
> **The only exception will be taking the head off or pulling the battery** (audit, 2026-12-22). Motors off, battery switched off, and a block holds the head before anybody reaches near the neck or chest. The steps will be in [`PRE_SESSION.md`](../../PRE_SESSION.md). **The block doesn't exist yet. Until both do, nobody takes a head off a robot or pulls a battery with the head on.** **The robot sits for it, and a brace on the support holds its trunk** (audit). The brace doesn't exist yet either: [`../SUPPORT.md`](../SUPPORT.md).

**Parking: it sits, it doesn't lie down (Cam, 2026-12-22).** Lying down was only looked at on paper, nothing was simulated. What spoke against it:
- **On its back** the battery's hot gas would go into the floor, and the button, the light and the stop cable's exit are planned there.
- **On its side** the shoulder would carry about 12 kg for hours, which is not cleared.
- A sitting robot can still tip, so it is never left free: support or stand.

**No lying down under its own power. A person lays it down only with the motors off and the stop cable's tail out from under the back** (nerv). The plug opens at the support frame, so a piece of cable stays on the robot.

**A fall can still put it on its back.** hart asks for spacers there that keep 30 mm free behind both gas openings, with the robot's weight on them (estimate, see `HOT_GAS.md` in #36). Still to be checked whether they fit.


## The squat
| | |
|---|---|
| End stops | ankle 45, knee 124, hip 99 degrees in the tables of today's body. **Decided for the narrow body: hip 95** (drawn now: 35, 128, 110) |
| Foot | **15 mm longer in front, 10 mm at the heel** (171 mm). Not drawn yet |
| Time | 2.8 s in these tables. **Required now: about 8 s,** see below. Power must stay on until about 1 s after it |
| Impact | none planned: only the feet touch the floor. An arm can come to rest on a leg |
| Peak torque per leg, hip / knee / ankle | 18 / 26 / 19.5 N.m, in the runs without a fall. The ankle is capped there, 15 % under its 23 |
| Load on each end stop at rest, hip / knee / ankle | about 11 / 12 / 7 N.m, by hand calculation |
| Needs | **nerv's own tilt sensor,** for a small correction at the ankles |

### Required since 22 December (coordinator)
**No more simulations of the sit for now.** Joint friction isn't measured on the bench (Cam, 2026-12-23), so all friction values here stay guesses, see the note at the top. If the finished robot shows a figure, `slowrun.ts` and `norest.ts` run again.

- **Forward falls: 0 of 105, mark met.** Narrow body, hip stop 95 degrees, neck plate +110, heavy head, 2 N.m of friction. **Sitting: 102 of 105, the aim of 103 missed by one.** All three others stay upright. Script `slowrun.ts`:

  | Start | Misses the strict rule because | Floor |
  |---|---|---|
  | 911, no. 33 | still sliding slowly sideways, 7.7 mm in the last 5 s; left foot tipped 4.2 degrees, right ankle rolled 6.0 | 2.8 degrees |
  | 912, no. 18 | right hip roll creeps 0.25 degrees in 5 s, 0.2 are allowed | 2.9 |
  | 913, no. 25 | still, but the right ankle is rolled 5.7 degrees, 5 are allowed | 2.3 |
- **The slow sit, about 8 s on the way down.** Not 2.8 s: with little friction the robot arrives with too much speed and tips forward.
  - **Tried so far with 14 s and 2 N.m of friction: 0 of 105 fall, 99 sit by the strict rule.** The highest bus voltage is 50.45 V from 50.4, so practically nothing comes back. Worst motor: knee 12.3 N.m rms in 11 s, peak 15.9. That was with the old damping, 0.12 s.
  - **Final settings, 8.4 s and 0.05 s of damping, 2 N.m of friction, 105 random starts: 0 fall, 101 sit by the strict rule. The aim is 103, so it's missed by two.** All 105 hold (the looser rule below), and all 105 stood up again: at most 23 N.m at the knee, 20 A in all, feet slid 3 mm at most. Script `norest.ts` with `{"fr":2,"slower":3,"gain":{"rate":0.05}}`, 12 s without power. The four:

    | Start | Misses the strict rule because | Floor |
    |---|---|---|
    | 911, no. 11 | leans 12 degrees forward and 6 sideways, not the end pose | 2.2 degrees |
    | 912, no. 6 | still moving slowly, 0.37 degrees in the last 5 s | 2.7 |
    | 913, no. 25 | still, but the right ankle is rolled 5.1 degrees, 5 are allowed | 2.3 |
    | 913, no. 31 | still moving slowly, 0.25 degrees in the last 5 s | 1.6 |
  - **How far the trunk leans, same 105 starts:**

    | | Forward, most | Typical | Back, most | Sideways, most |
    |---|---:|---:|---:|---:|
    | On the way down and just after | **27** | 17 | **20** | 7 |
    | Sitting still | 20 | 15 | never back | 7 |
    | Getting up | 24 | 23 | never back | 7 |
- **End stops at hip, knee and ankle within +-1 degree of the drawn angle,** and left and right within 1 degree of each other (rose). With ankle stops 4 degrees apart a robot tipped over sideways without friction. By lymb: about 0.5 degrees is possible with milled stops directly between the leg parts, never through the motor's screws. Shims for setting, both legs measured against each other. No rubber.
- **Balance damping on the way down: 0.05 s, NOT 0.1 s. Don't put it back.**

  | Ankle correction per tilt rate | What it did, zero friction, seed 964, start 0 |
  |---:|---|
  | 0.1 s (old, still in the older tables here) | shook, the body tilted at up to 474 degrees/s, **fell back** |
  | **0.05 s (new)** | 68 degrees/s, no shaking, stays up |
  | 0.03 s | fell forward |

  **The 102 of 105 above and the 14 s runs still used 0.12 s,** with 2 N.m of friction, where it doesn't shake. The getting-up program shook at 3 Hz with 0.1 s as well, below 0.7 N.m of friction.

### Holding without power and without friction (first result, sketch)
> **It holds without power, but it is NOT safe to leave alone. A push of 20 N, a light push from a person, tips it forward or back on a 3 degree slope. A sitting robot is never left free.**

**Required (coordinator, hart): the sit holds by its shape alone.** Joint friction changes with wear and warmth, so nothing may depend on it. The squat below doesn't meet that: forward and back it rests on end stops, sideways and against twisting only friction holds it.

Script `shape.ts`, new narrow body, hip stop 95 degrees, **zero friction in every joint, motors off.** Placed in the pose and let go, watched for 8 to 12 s.

| | Holds? |
|---|---|
| Legs 5, 20 or 35 degrees apart, hips on their outer stops, legs free to twist | **no,** the legs twist inward and the robot sinks or falls |
| The same at 20 degrees, twist blocked inward as well | yes, but such a stop would be in the way when walking, and the feet are 407 mm across |
| **Legs 5 degrees apart, a folded leg held sideways and against twisting, 1 to 3 degrees of play** | **yes,** floor sloping 3 degrees in five directions, grip 0.4 to 0.8. Feet 273 mm across |
| The same, pushed with 10 N for 1 s on a 3 degree slope | yes, 3 of 3 directions |
| 20 N | yes on a flat floor. **On a 3 degree slope it falls forward and back** |
| 30 N on a flat floor | only sideways |

- **How: shaped rests that only touch when the leg is folded.** The thigh settles into a groove at the pelvis, the calf into a groove at the thigh. The weight presses them in. Standing and walking they touch nothing. **Nothing is drawn, and the simulation only limits the joints, it doesn't contain the grooves.**
- **They carry little at rest:** about 2 N.m sideways and 0.4 against twisting.
- **The waist needs a small catch as well,** about 3 degrees wide, that acts while the motors are off. Without it the trunk slowly turned, by up to 90 degrees, and 2 of the first 40 random starts fell.

**A real sit with zero friction, then up again, 105 random starts.** Script `norest.ts`, seeds 911 to 913: zero friction the whole time, 8 s on the way down, balance damping 0.05 s, the grooves close as the leg folds, 1 degree of play, waist catch 3 degrees, end stops off by up to 2 degrees.
- **101 hold, 4 fall:** three sideways (911 no. 14 and 33, 913 no. 34), one forward (913 no. 7). **So it isn't solved.** Those four weren't looked into. An earlier sideways fall came from uneven end stops and held with stops within 1 degree. Whether that covers these isn't known.
- "Hold" is a looser rule than "sits" further down: no fall, only the feet on the floor, and no joint moves more than 1 degree in the last 5 s. Without friction the joints keep settling slowly inside the grooves.
- **All 101 stood up again under their own power,** at most 20 N.m at the knee and 17 A in all.
- **It waits now** for the measured friction and for drawn grooves.

**A block under the feet, zero friction, placed in the pose:** flat floor and 3 degrees of slope in four directions, five cases each.

| | Stays up |
|---|---|
| 5 mm under the whole left foot or its toes | 5 of 5 each |
| **5 mm under the left heel** | **4 of 5** |
| 10 mm under the whole left foot or its toes | 3 of 5 each |
| 10 mm under the left heel | 2 of 5 |
| 10 mm under both feet's toes | 4 of 5 |

**So a doorway threshold or a thick rug's edge is no place to sit down.**

**Conditions for the drawing:**
- **Fingers (coordinator):** a groove that closes as the leg folds is a trap, with the robot's weight behind it. The smallest opening over the whole travel counts, or it's covered.
- **Worn or slightly bent parts, and a cable or cloth in the groove (hart):** it has to hold then too, or be noticed.
- **Not shown yet:** the grooves' shape and tolerances, wear, a push after a real sit.

### What counts as sitting
30 s after the power goes off (10 s in the power-cut table):
- hip pitch, knee and ankle pitch within 4 degrees of their end stops; hip roll, hip yaw, ankle roll and waist within 5 degrees of straight
- the pelvis where it is in an undisturbed run: 20 mm in height, 35 forward or back, 25 sideways
- both feet touch the floor and are tilted by 3 degrees at most; nothing else has touched the floor
- in the last 5 s no joint moves more than 0.2 degrees and the pelvis no more than 1 mm

**Anything else is a failure.** "Touches" means at least one contact point per foot. Before these tables the test wrongly asked for two.

The counts that stood here before (232 of 232 and others) were wrong: they also counted robots whose legs had slid apart sideways, and stopped watching too early.

### How often it works
**Every table assumes its joint friction. None of it is measured, and no bench test is planned.**

Everything varied together: mass 24.5 kg +-8 % (22.5 to 26.5 kg), balance +-20 mm, floor friction 0.4 to 1, slope up to 3 degrees in any direction, each end stop +-2 degrees, stiffness +-15 %, tilt sensor +-3 degrees and 2 degrees/s, one 20 ms gap in the sensor data, start off-centre (15 to 50 mm ahead of the ankle), drifting at up to 0.1 m/s and with twisted hips, arms from hanging to 60 degrees forward. All rows use the same random starts.

| Friction in every joint, longer foot | Sits | 95 % range | With an arm on a leg | Fell | Legs slid apart | Foot tilted | Other |
|---|---:|---:|---:|---:|---:|---:|---:|
| 3 N.m | 201 of 210 | 92 to 98 % | 0 | 1 | 0 | 5 | 3 |
| **2 N.m (chosen)** | **198 of 210** | 90 to 97 % | 2 | 1 | 0 | 9 | 2 |
| 1.5 N.m | 187 of 210 | 84 to 93 % | 108 | 1 | 8 | 8 | 6 |
| 1 N.m | 65 of 210 | 25 to 38 % | 34 | 1 | 130 | 2 | 12 |
| 0.5 N.m | 0 of 210 | 0 to 2 % | 0 | 1 | 209 | 0 | 0 |

"Other": still moving, or a joint more than its limit away from the end pose. **At 1.5 N.m the robot sits mostly with an arm on a leg.** That's help nobody should count on.

| More friction only in some joints, longer foot | Sits | 95 % range | With an arm on a leg | Main failures |
|---|---:|---:|---:|---|
| **hip roll and ankle roll 3, all others 1** | **101 of 105** | 91 to 99 % | 51 | foot tilted 3 |
| hip roll and ankle roll 2, all others 1 | 98 of 105 | 87 to 97 % | 48 | apart 2, foot tilted 2 |
| hip roll, ankle roll and hip yaw 2, all others 0.3 | 95 of 105 | 83 to 95 % | 89 | foot tilted 5, end pose 4 |
| hip roll and ankle roll 4, all others 0.3 | 190 of 210 | 86 to 94 % | 187 | foot tilted 16 |
| hip roll and ankle roll 3, all others 0.3 | 189 of 210 | 85 to 93 % | 188 | foot tilted 16 |
| hip roll and ankle roll 2, all others 0.3 | 134 of 210 | 57 to 70 % | 133 | apart 49 |
| hip roll and ankle roll 1.5, all others 0.3 | 13 of 210 | 4 to 10 % | 13 | apart 195 |
| pitch joints, knee and hip yaw 2, all others 0.3 | 40 of 105 | 29 to 48 % | 36 | apart 62 |
| only hip roll 3, all others 0.3 | 28 of 105 | 19 to 36 % | 28 | fell back 69 |
| only ankle roll 3, all others 0.3 | 0 of 105 | 0 to 4 % | 0 | apart 105 |

Two more cases, with other random starts than the rows above (seeds 921 to 926, and 921 to 923), so compare them only roughly:

| Friction, longer foot | Sits | 95 % range | With an arm on a leg | Main failures |
|---|---:|---:|---:|---|
| hip roll and ankle roll 3, all others 0.6 | 200 of 210 | 91 to 97 % | 66 | foot tilted 7, fell back 1 |
| hip yaw 0.6, all others 2 | 95 of 105 | 83 to 95 % | 1 | apart 5, end pose 5 |

**The four roll joints decide it.** A friction ring there works in the simulation if all other joints keep at least 0.6 N.m. But with 0.6 to 1 N.m in the others, a third to a half of the runs lean an arm on a leg, and that is help nobody should count on. The joints' real friction is still not measured.

| Faults | Sits | 95 % range | Main failures |
|---|---:|---:|---|
| 2 N.m, longer foot, arms start 0.5 s late and slower | 195 of 210 | 89 to 96 % | foot tilted 8, still moving 5 |
| 2 N.m, longer foot, left arm and waist limp | 192 of 210 | 87 to 95 % | foot tilted 10 |
| 1.5 N.m, longer foot, stops +-3 degrees, one arm limp | 115 of 210 | 48 to 61 % | apart 38, end pose 25, foot tilted 21 |
| 2 N.m, foot as drawn | 170 of 210 | 75 to 86 % | fell 15, foot tilted 15 |
| same, left arm and waist limp | 174 of 210 | 77 to 87 % | fell 18, foot tilted 15 |
| same, one arm limp | 163 of 210 | 72 to 83 % | fell 23, foot tilted 19 |
| same, no tilt sensor | 104 of 210 | 43 to 56 % | fell 98 |
| 0 to 1 N.m, foot as drawn | 6 of 210 | 1 to 6 % | apart 191 |

- **Looked at:** 113 passed runs, up to 5 random ones from every row with passes, each redrawn from start to end. All of them are really sitting.
- **More friction never gives fewer passes in total.** Single runs do change: comparing neighbouring rows, 5 runs passed with less friction and failed with more. Three still moved at the end, two had a foot tilted by 3.05 and 3.09 degrees, just over the limit.
- **A tilted foot means less room to the front.** In the chosen case 30 of the 198 sitting robots have a foot tilted by more than 1 degree. They would tip forward after 55 mm (middle value; least 30), the others after 72 (least 34). The 9 that fail for a tilted foot stand still too, with 24 to 48 mm left.
- **Changed starts:** in 47 of the 210 starts an arm began inside a leg, so it was moved outward first.
- **Half the time step** gives 199 of 210.
- **The backward fall:** in earlier runs the robot fell back when its weight sat 16 to 19 mm too far back, its tilt sensor read 2.4 to 2.7 degrees too far forward and its arms started 40 to 55 degrees forward, all at once. A longer heel or a stronger ankle correction helped there. **On 210 new random starts (seeds 921 to 926, 2 N.m friction) neither made a measurable difference, so nothing changes:**

  | setting | sits | fell | other failures |
  |---|---|---|---|
  | as planned: heel 10 mm longer, ankle correction 0.5 | 206 of 210 | 1 backward | 3 |
  | heel 15 mm longer | 206 | 1 forward | 3 |
  | heel 20 mm longer | 205 | 0 | 5 |
  | ankle correction 0.8 | 207 | 0 | 3 |

  The same starts were used for all four. Five random passed runs of each were looked at, all sitting.
- **A friction ring costs heat in walking,** by rough estimate: while a joint moves against it, up to about 20 W more in each hip-roll motor and in each ankle motor. The ankle motors would then go past what they can hold for long. So only fit it if the bench says so, but keep space for it.
- **An earlier version (stops at 45, 124 and 101, 1.8 s, no tilt sensor) looked perfect** when one thing varied at a time and passed 2 of 20 with everything varied. Don't trust single variations.

### Power cut on the way down
2 N.m of friction, longer foot, 24 runs at each moment:

| Cut at | Still ends sitting |
|---|---:|
| 0 to 2.4 s | 0 of 216 |
| 2.7 s | 1 of 24 |
| 3.0 s | 22 of 24 |
| 3.3 s | 23 of 24 |

**So the battery and nerv must keep the motors powered to the end.** nerv does: it has no time limit of its own, only the backup timer ends it, at the earliest 60 s after the head goes silent. If power fails earlier, only the overhead support helps.

### The movement, slow (8.4 s), for nerv
**This is the one to use.** Narrow body, hip stop 95 degrees. Hip negative = thigh forward, knee positive = bent, ankle negative = toes up, in degrees.

| s | Hip | Knee | Ankle | Expected lean forward |
|---:|---:|---:|---:|---:|
| 0 | -18.1 | 25.0 | -12.5 | 5.6 |
| 1.2 | -22.7 | 37.1 | -18.5 | 4.1 |
| 2.4 | -27.5 | 49.3 | -24.8 | 3.0 |
| 3.6 | -32.2 | 61.4 | -30.8 | 1.5 |
| 4.8 | -48.9 | 73.6 | -32.0 | 7.3 |
| 6.0 | -67.5 | 85.7 | -32.0 | 13.8 |
| 7.2 | -85.3 | 97.9 | -32.0 | 19.5 |
| 8.4 | -94.0 | 123.0 | -44.0 | 15.0 |

- **Between two rows a and b:** a + (b - a) x u x u x (3 - 2u), u from 0 to 1. So the speed is zero at every row. That's how it was simulated, at most 31 degrees/s.
- **Expected lean** = -(hip + knee + ankle), worked out from the blended angles.
- **Ankle correction:** 0.5 x (lean - expected lean) + **0.05 s** x lean rate, on both ankles.
- **Start from the robot's own pose:** the difference between its real angles and the first row is added to hip and ankle, and the lean difference to the expected lean. All three fade out from 7.2 to 8.4 s.
- **The knee at the start isn't tested.** In every run it stood at exactly 25 degrees, both legs alike. **Provisional rule, not simulated:** treat the knee like hip and ankle, each leg with its own difference, all fading out from 7.2 to 8.4 s, never past a stop. nerv only arms this path with both knees between 20 and 30 degrees.
- **Power off 0.4 s after the last row.** The last row is 1 degree before each stop.
- **Everything else as below:** roll, yaw, waist, arms and stiffness. Those times don't get three times longer.

### The movement, fast (2.8 s), old
**Replaced by the slow one.** Kept because the older tables here were made with it. Hip stop 99 degrees.

| Time s | Hip pitch | Knee | Ankle pitch |
|---:|---:|---:|---:|
| 0 | -19.1 | 25.0 | -12.5 |
| 0.4 | -23.4 | 37.1 | -18.5 |
| 0.8 | -27.9 | 49.3 | -24.8 |
| 1.2 | -32.4 | 61.4 | -30.8 |
| 1.6 | -50.0 | 73.6 | -32.0 |
| 2.0 | -69.9 | 85.7 | -32.0 |
| 2.4 | -88.8 | 97.9 | -32.0 |
| 2.8 | -98.0 | 123.0 | -44.0 |

Degrees, smoothly blended between rows. Hip negative brings the thigh forward, knee positive bends, ankle negative lifts the toes.

- **It starts from the robot's own pose.** The difference between the real start angles and the first row is added to hip and ankle until 2.4 s, then faded out by 2.8 s.
- **Ankle correction:** 0.5 x (lean - expected lean) + 0.1 s x lean rate.
- **Hip roll, hip yaw, ankle roll and waist** go to 0 in 0.5 s.
- **Both arms:** J2 to -45 and J4 to 0 degrees in 0.6 s, J1 to 0 in 1 s, starting with the legs. The legs don't wait here. Arms held forward tip the robot; what helps is under "Sitting down with the arms held out". The model's arms are straight, so J4 isn't in it.
- **Stiffness** 300 N.m/rad and damping 5 at hips and knees; 90 and 5 at the waist; 268 and 6.7 for ankle pitch and roll, both motors together.

### Not checked yet
- somebody leaning on the sitting robot for longer, a fall onto the stops, wear of the stops. A short push: next section
- **pinch points:** hip and knee close to 99 and 124 degrees with up to 23 N.m. Hands stay away; guards come with the covers.
- first steps without arms and head, where the balance differs
- whether thigh, calf and foot clear each other at these angles

## Sitting down with the arms held out
**With the arms held out in front, first straighten the body while the arms come down, then sit.** That way none of 200 simulated runs fell. If the legs start at once, about half fall with straight arms
and 0.35 kg in each hand. Lowering the arms first without straightening the body doesn't help at all.

**Rule for now** (coordinator): the robot sits down only with the upper arms hanging or up to 30 degrees forward, and nothing in the hands. Otherwise arms down first, if nobody is in the way.

Script `arms.ts`: 40 random starts per row, the same ones in every row, 2 N.m of friction, judged 30 s after the power goes off by the sitting rules above. Arm weights calculated by lymb. Arm torque at most
8.5 N.m in J1, 12 in J2 and 6 in J4.

| Arms at the start | In each hand | Ends sitting | Fell | Other |
|---|---:|---:|---:|---:|
| **Legs and arms start together, arms down in 1 s** | | | | |
| upper arm hanging, forearm level | 0.35 kg | 36 | 0 | 4 |
| same, weaker and slower arms | 0.35 kg | 36 | 0 | 4 |
| upper arm hanging, forearm 45 degrees up | 0.35 kg | 37 | 0 | 3 |
| upper arm hanging, forearm 45 degrees down | 0.35 kg | 38 | 0 | 2 |
| upper arm 20 degrees forward, elbow bent 90 | 0.35 kg | 35 | 0 | 5 |
| straight, 30 degrees forward | 0.35 kg | 36 | 0 | 4 |
| straight, 45 degrees | 0.35 kg | 27 | 9 | 4 |
| straight, 45 degrees | one hand only | 33 | 3 | 4 |
| straight, 60 degrees | 0.35 kg | 20 | 18 | 2 |
| straight out, 90 degrees | empty | 30 | 7 | 3 |
| straight out, 90 degrees | 0.35 kg | 17 | 20 | 3 |
| same, arms start 0.5 s late | 0.35 kg | 10 | 30 | 0 |
| same, arms down in 2.8 s | 0.35 kg | 29 | 3 | 8 |
| **Arms first in 2.8 s, legs start 3 s later, body stays as it was** | | | | |
| straight, 45 degrees | 0.35 kg | 27 | 9 | 4 |
| straight, 60 degrees | 0.35 kg | 20 | 18 | 2 |
| straight out, 90 degrees | empty | 30 | 8 | 2 |
| straight out, 90 degrees | 0.35 kg | 17 | 21 | 2 |
| **Arms first in 2.8 s, and the body straightens up in the same time** | | | | |
| straight, 45 degrees | 0.35 kg | 37 | **0** | 3 |
| straight, 60 degrees | 0.35 kg | 38 | **0** | 2 |
| straight out, 90 degrees | empty | 39 | **0** | 1 |
| straight out, 90 degrees | 0.35 kg | 38 | **0** | 2 |
| same, all in 5 s instead of 2.8 | 0.35 kg | 37 | **0** | 3 |

- **Why:** with the arms out, the robot leans back a little to keep its weight over the feet. When the arms come down, that lean is too much and it tips over backwards.
- "Other": a foot tilted by more than 3 degrees, a joint not quite at its end pose, or not at rest yet.
- 23 passed runs were redrawn; all of them really sit. Three of them are from the last block.
- **Not covered:** an object that is dropped or swings, a robot that isn't standing still at the start.

### An arm is blocked or held on the way down, or somebody pushes
**A blocked arm has to go limp. If it keeps pressing, or stops and holds, the robot mostly falls.** Same script and rules, 40 runs per case, arm torque at lymb's full limits. The hand is blocked at the start, after 30 % or after 60 %
of the arm's way, and freed 10 s after the power goes off.

| What happens | Sits, of 40: empty, 30 degrees forward | forearm level, empty | straight out, 0.35 kg, arms first |
|---|---:|---:|---:|
| **one arm blocked from below, goes limp at once** | **35** | **36** | **28** |
| one arm blocked, keeps pressing | 4 | 2 | 0 |
| both arms blocked, keep pressing | 22 | 18 | 8 |
| one arm blocked, stops after 0.2 s and holds | 2 | 3 | 4 |
| one hand held fast, arm keeps pulling | 0 | 0 | 0 |
| both hands held fast, arms keep pulling | 0 | 2 | 3 |
| **one hand held fast, arm goes limp at once** | **0** | 12 | 23 |
| pushed at the body with 10 N for 1 s | 33 | 33 | 37 |

**The arm needs a moment to notice.** It presses with lymb's full limits until then:

| One arm blocked from below | 30 degrees forward | forearm level | straight out, 0.35 kg |
|---|---:|---:|---:|
| limp after 0.1 s | 34 of 40 | 36 of 40 | 28 of 40 |
| limp after 0.2 s | 35 of 40 | 36 of 40 | 20 of 31 |
| keeps pressing with at most 2 N.m per joint | 32 of 40 | 31 of 40 | not run |

So 0.2 s is soon enough, and limp is better than pressing softly. The last 49 runs are missing: the series hit its time limit. It used 12 N.m at J2; with lymb's lower limits it has to be repeated.

- **"Doesn't sit" isn't always a fall:** with one arm pressing, the legs often slide apart. With a limp blocked arm it fell in 2 of 120 runs. The other failures there are mostly a tilted foot or a joint off its end pose.
- **Nobody may hold the robot's hand while it sits down.** Going limp doesn't solve that one: with the arms 30 degrees forward none of 40 sat, and 26 fell.
- **The push matters less, but isn't harmless:** 11 of 120 fell.
- The held hand doesn't give way at all (3,000 N/m), which is worse than a person. The table has no friction.
- 12 passed runs were redrawn; all of them really sit.
- **The sitting rule above stays:** upper arms hanging or up to 30 degrees forward, hands empty, and now also nobody holding on and nothing under the hands.


## Pushing the sitting robot
**A light touch is fine, a push of 2 kg is not always. Nobody should leave it sitting free.** Simulated with the motors off, script `push.ts`. Nothing is measured.

Each push is level, 0.53 m above the floor (shoulder height when it sits), in one of eight directions, 6 s after the power went off. 20 random starts, varied as in the squat, the same starts in every row. Only starts that sit properly without a push count. These rules were fixed before the count.

**Pushed for 1 s, judged 9 s later by the sitting rules above:**

| Force | Friction 2 N.m: still sits | Fell | Other | Friction 1.5 N.m: still sits | Fell | Other |
|---|---:|---:|---:|---:|---:|---:|
| **10 N** (about 1 kg) | **147 of 152** | **0** | 5 | 143 of 144 | 0 | 1 |
| **20 N** | **141 of 152** | **4** | 7 | 124 of 144 | 5 | 15 |
| 30 N | 84 of 152 | 38 | 30 | 49 of 144 | 35 | 60 |
| 40 N | 19 of 152 | 75 | 58 | 9 of 144 | 54 | 81 |

"Other": legs slid apart, a joint out of place, or still moving. At 10 N these are small changes, without a fall. Five random passed runs from each 10 and 20 N count were redrawn; all of them really sit.

**Pushed slowly, 5 N more every second:** the force at which it goes, 2 N.m of friction, 19 starts:

| Pushed | Lowest | Middle one | What happens |
|---|---:|---:|---|
| forward | **18 N** | 33 N | tips over the toes |
| back | 27 N | 34 N | the ankles open, the feet stay flat |
| to its left / right | 28 / **20 N** | 37 / 33 N | the hips twist and the legs roll over |
| at an angle | 22 to 37 N | 42 to 46 N | either |

- **Forward it's the length of the foot.** The weight sits 67 mm behind the toes in the undisturbed run. By hand that's 24.5 kg x 9.81 x 0.067 / 0.53, about 30 N; the simulation gives 35. 10 mm more toe would add about 4 to 5 N. Friction doesn't help there.
- **Back and to the side the joints give way,** because an end stop only holds in one direction. Going back, only the robot's own weight and the ankles' friction hold it. Tipping over the heels would take about 47 N by hand. Motors that stay on would help there, but not forward. Not simulated.
- **So a sitting robot needs something that holds it** before anybody walks away: the overhead support, or a stand it leans on. Somebody staying close by isn't enough: nobody may be within reach of the head (rule at the top).
- **Keep the head and arms still while it sits.** This model holds them still, and their movement pushes too.

### What it would take to stay put
For a finished product it has to stay put when a child leans on it. **On paper only a parking stand does that.** By hand, for 100 N level at 0.53 m. The 100 N are my assumption, no standard was looked up.

The robot weighs 24.5 kg, so its weight has to sit 220 mm inside the edge it would tip over. Today that's 67 mm in front, 104 behind and 113 to the side. A 3 degree slope and a weight 20 mm off the middle take away another 37.

| | Holds forward | Back / side | Cost |
|---|---:|---:|---|
| Today | about 30 N, weakest start 18 | 34 / 33 N, weakest 27 / 20 | |
| Hips and ankles that lock without power | no change | about 47 / 51 N | about eight brakes, my guess 1.5 to 2.5 kg. The weight budget has 0.5 kg left |
| Longer and wider foot, joints also locked | 100 N | 100 N | 154 mm more in front, 117 behind, 108 to each side: a foot 44 cm long. It couldn't walk |
| Foot 43 mm longer in front, joints also locked | 50 N | about 47 / 51 N | visible, so Cam's decision; more ankle torque; still not enough |
| **Stand with a 60 x 60 cm base, robot latched to it** | **about 120 to 135 N** | **the same** | nothing on the robot but a latch point; only helps where the stand is |

- **The robot has to be latched to the stand.** One that only stands behind it doesn't stop it tipping forward, which is its weakest direction. The lifting point on the torso frame could be the latch point too.
- The stand's own weight is left out, so it helps on top.
- A child that hangs on the robot or climbs it pulls downward as well. That isn't covered.
- **In the middle of a room nothing here is enough.** There it needs a lower way to rest.
- Locking joints would help with a power failure, whatever is decided about this.

## Getting up again
**In the model the mini gets up from the squat in 3 s and stays well inside nerv's limits,** also with its weight shifted 5 cm to one side. Script: `getup.ts`. Nothing is measured.

Each run sits down first (2 N.m of joint friction), stays 3 s without power, then the motors come on in the pose it really ended in, and it rises. Everything varies as in the squat: mass 24.5 kg +-8 %, weight position, slope up to 3 degrees, start pose, tilt sensor off by up to 3 degrees. Friction while rising is anywhere from 0.3 to 2 N.m. The limits scale down a leg's torques so that its calculated power stays under 14 A x 36 V, and all together under 28 A x 36 V, with 54 W for the electronics.

**What counts as standing,** set before the count: within 15 mm of full height, no contact, feet flat within 3 degrees and slid 20 mm at most, at least 20 mm of margin to tipping on every side, leaning at most 15 degrees forward or back and 5 to the side, and still, 4 s after the rise.

80 starts per row, seeds 951 to 958, the same starts in every row. In 3 of them the robot fell while still sitting down. They aren't counted as rises. For each of the first three rows and the 5 cm row I looked at five random runs that passed; all of them really stood.

| | Stands | Falls | Highest current, one leg / all | Best 1 s, highest | Knee, highest |
|---|---:|---:|---:|---:|---:|
| **3 s** | **77 of 77** | 0 | 10.6 / 18.3 A | 522 W | 20 N.m |
| 2 s | 76 of 77 | 1 forward | 13.2 / 27.3 A | 768 W | 23 N.m |
| 5 s | 77 of 77 | 0 | 10.0 / 16.5 A | 464 W | 20 N.m |
| 3 s, weight 3 cm to one side | 77 of 77 | 0 | 10.3 / 18.5 A | 515 W | 21 N.m |
| 3 s, weight 5 cm to one side | 77 of 77 | 0 | 10.8 / 18.9 A | 524 W | 21 N.m |
| 3 s, limits 7 / 14 A | 76 of 77 | 1 forward | at the limit | 504 W | 20 N.m |
| 3 s, limits 5 / 10 A | 60 of 77 | 17 forward | at the limit | 360 W | 20 N.m |
| 2 s, limits 7 / 14 A, weight 5 cm to one side | 46 of 77 | 31 forward | at the limit | 504 W | 23 N.m |

- **Without any limit the 3 s row comes out the same:** the limits of 14 and 28 A never act there.
- **Add about 0.15 A per leg and 0.75 A in all** for the motors' own electronics (0.86 W each, about 32 motors). The model doesn't have them.
- **Load:** the weight feels at most 1.10 times as heavy in 3 s and 1.13 in 2 s. The older sum assumed 1.2.
- **One leg carries up to 77 % of the weight for a moment,** and up to 85 % with the weight 5 cm to one side. The older sum assumed 55 %. The leg's current still stays under 11 A.
- **Smallest margin to tipping:** 30 mm at the front.

**Two things the controller must do right.** Both went wrong in the first version of this program:
- **Never push a joint against its end stop.** The hip was asked to fold further than it can. It pressed with about 31 N.m without moving, and that alone took the power to about twice what the rise needs.
- **Not too much damping in the balance.** Ankle correction 0.5 times the lean error with 0.1 s times the lean rate shook at 3 Hz when the joints had less than 0.7 N.m of friction. 0.05 s doesn't, down to 0.3 N.m.

### The head computer stops while the robot gets up
**It can sit down again from any height on the way up: 176 of 180 runs end sitting, none falls.** Script `headstop.ts`, 20 random starts, the head stopping after 10, 20 ... 90 % of the 3 s rise, 2 N.m of friction, limits 14 and 28 A. Judged 16 s after the power goes off by the sitting rules above.

**What nerv does, without the head:**
1. Before every rise it notes the joint angles the robot sits at. The path up has to be stored in nerv as well.
2. When the head stops, it brakes over 0.3 s.
3. It goes back down the same path to those angles: 2.8 s from the top, less from lower down, never under 1.2 s. The ankles are corrected with nerv's own tilt sensor, as in the rise.
4. It holds for 0.4 s and switches the power off.

| Stopped at | Knee there | Ends sitting |
|---:|---:|---:|
| 10 % | 116 degrees | 19 of 20 |
| 20 % | 109 | 19 of 20 |
| 30 % | 97 | 20 of 20 |
| 40 % | 80 | 19 of 20 |
| 50, 60 % | 63, 46 | 20 of 20 each |
| 70 % | 34 | 19 of 20 |
| 80, 90 % | 27, 25 | 20 of 20 each |

- **The four others didn't fall:** three times a foot tilted by more than 3 degrees, all with the same start, and once not quite at rest.
- **From the head's last message to motors off it takes up to about 3.6 s.** nerv notices within 50 ms and gives the first commands about 58 ms after the last message (nerv, calculated). It keeps the motors powered until the sit is finished, at the earliest 60 s if its backup timer has to end it.
- **Current:** at most 9.5 A in one leg and 19 A in all, no more than in a normal rise.
- Five random passed runs were redrawn; all of them really sit.
- **Not tried:** a rise in 2 or 5 s, less friction, feet not side by side.

#### The head sends wrong angles first, and somebody pushes
**Wrong angles from the head can tip the robot over within 50 ms.** So nerv shouldn't pass them on unchecked while it gets up. Agreed: nerv runs the stored rise and sit itself, and the head
only says "get up" and "go on". For walking that doesn't help, because there the angles have to come from the head.

Same script with `'{"wrong":"random","s":0.05,"size":30,"push":10}'`: 20 random starts, stopped after 10, 30, 50, 70 and 90 % of the rise, so 100 runs per row. A push of 10 N for 1 s from a random
direction starts within a second after the head goes silent. "Random" means every joint is off by its own error.

| Before it goes silent the head sends | Ends sitting | Fell | Other |
|---|---:|---:|---:|
| nothing wrong, only the push | 86 | **0** | 14 |
| every joint off by up to 30 degrees, 50 ms | 88 | 6 | 6 |
| all joints to 0, 50 ms | 83 | 4 | 13 |
| every joint off by up to 30 degrees, 200 ms | 38 | 60 | 2 |
| all joints to 0, 200 ms | 50 | 42 | 8 |
| every joint off by up to 5 degrees, 200 ms | 82 | 9 | 9 |
| every joint off by up to 10 degrees, 200 ms | 63 | 30 | 7 |
| every joint off by up to 20 degrees, 200 ms | 47 | 48 | 5 |
| every joint off by up to 5 degrees, 1 s | 56 | 36 | 8 |

- **A limit on the size of the error isn't enough:** even 5 degrees tip it over sometimes.
- "Other": mostly a foot tilted by more than 3 degrees, or not quite at rest yet.
- Six passed runs were redrawn around the moment the head stops, ten more at the end; all of them really sit.

#### The tilt sensor freezes or lies
**nerv has to notice a bad tilt sensor within about 50 ms and then stop correcting the ankles.** The path alone is mostly good enough to sit down again. A limit on the correction doesn't help.

Same 100 runs per row, with the 10 N push. The sensor goes wrong at the moment the head stops. The ankle correction is limited to 10 degrees unless noted. "Other" as above.

| Tilt sensor | Ends sitting | Fell | Other |
|---|---:|---:|---:|
| works | 86 | **0** | 14 |
| frozen | 32 | 62 | 6 |
| off by 20 degrees | 16 | 77 | 7 |
| off by 20 degrees, correction limited to 5 degrees | 32 | 65 | 3 |
| off by 20 degrees, no limit | 16 | 77 | 7 |
| **not used from that moment on** | 79 | **9** | 12 |
| frozen, not used after 50 ms | 78 | 11 | 11 |
| off by 20 degrees, not used after 200 ms: too late | 18 | 79 | 3 |
| off by 20 degrees, noticed by the leg check below | 78 | 10 | 12 |
| frozen, only the leg check | 72 | 18 | 10 |
| off by 4 degrees, which the leg check often misses | 88 | 3 | 9 |

**How nerv can notice it:**
1. **The same reading for 50 ms:** frozen (nerv's own idea). A real sensor always has a little noise.
2. **A jump faster than the body can turn.** In 20 rises it turned at up to 48 degrees/s, 54 with a 10 N push, and up to 77 while sitting down. 150 would leave room.
3. **The leg check:** with both feet flat, minus (hip + knee + ankle) is the forward lean. Compare it with the sensor, for the leg that agrees better. More than 5 degrees off for 50 ms = fault. A working sensor
   was never more than 2.9 off for that long, so there was no false alarm in 100 runs. It only sees forward and back, and not with a foot in the air. So it doesn't help while walking.

Ten passed runs were redrawn, five without the sensor and five with the leg check; all go down normally. The model has no sensor noise and no joint measuring errors beyond the sensor's fixed offset, so nerv has to set the limits again on the real robot.

#### A leg joint jams on the way up
**There is no way down then.** Left hip, knee or ankle jammed at 20, 40 and 60 % of the rise, 12 starts each, no push, `stuck.ts`:

| nerv | Fell, of 108 |
|---|---:|
| does nothing | 96 |
| notices it (10 degrees behind the path for 50 ms), brakes and goes back down | 102 |

- Noticing it took 0.1 to 0.8 s. The jammed joint can't go back, so going back down pulls the robot over as well.
- **A joint that brakes instead of jamming** because its drive has a short isn't simulated: [`../MINI-TO-WALKING.md`](../MINI-TO-WALKING.md), jammed leg joint.
- **That's a case for the support** (agreed with the coordinator). Checking the joints before each rise lowers the odds, but doesn't solve it.

#### The path up, narrow body, for nerv
Rise in 3 s, same signs as below. This is what the 105 rises with the final settings used: all stood.

| s | Hip | Knee | Ankle |
|---:|---:|---:|---:|
| 0 | -111.5 | 118 | -32 |
| 0.25 | -111 | 117.5 | -32 |
| 0.5 | -107.9 | 114.7 | -32 |
| 0.75 | -100.5 | 108.4 | -32 |
| 1 | -87.9 | 98.5 | -32 |
| 1.25 | -69.8 | 85.8 | -32 |
| 1.5 | -47.4 | 71.5 | -32 |
| 1.75 | -32.3 | 57.2 | -28.6 |
| 2 | -27.4 | 44.5 | -22.3 |
| 2.25 | -23.6 | 34.6 | -17.3 |
| 2.5 | -21.2 | 28.3 | -14.2 |
| 2.75 | -20.1 | 25.5 | -12.7 |
| 3 | -19.9 | 25 | -12.5 |

- **The first rows lie beyond the hip stop at 95 degrees on purpose, but they're never sent.** Per joint: target = row + (angle it sat at - first row) x fade, the fade going from 1 to 0 in the first second. Then the hip is never sent further forward than it sat, and the knee never further bent.
- **Going back down after a stop halfway isn't simulated with this body.** The old way takes 2.8 s for the whole stroke. It should get slower too, 8.4 s for the whole stroke, and end at the angles the robot sat at. **Until that has run, no rise is armed on a robot.**
- **A sit becomes necessary while a knee is outside 20 to 30 degrees (nerv's question), proposal, not simulated:** feet side by side and knees less bent than 20: first to the first row over 2.8 s, then sit. More bent than 30: join the path at the row with that knee angle instead of standing up first. In the middle of a step nothing here works, only the overhead support helps.
- **To run together with the measured friction:** these two starts, that way back down, knees that don't start at 25 degrees, and the arms coming down first with this body.

#### The path up, for nerv, old body
Rise in 3 s. Hip negative = thigh forward, knee positive = bent, ankle negative = toes up, in degrees. Between the rows it runs smoothly.

| s | Hip | Knee | Ankle |
|---:|---:|---:|---:|
| 0 | -116.3 | 118 | -32 |
| 0.25 | -115.8 | 117.5 | -32 |
| 0.5 | -112.6 | 114.7 | -32 |
| 0.75 | -105.1 | 108.4 | -32 |
| 1 | -91.8 | 98.5 | -32 |
| 1.25 | -72.6 | 85.8 | -32 |
| 1.5 | -48.7 | 71.5 | -32 |
| 1.75 | -32.9 | 57.2 | -28.6 |
| 2 | -28.2 | 44.5 | -22.3 |
| 2.25 | -24.7 | 34.6 | -17.3 |
| 2.5 | -22.4 | 28.3 | -14.2 |
| 2.75 | -21.4 | 25.5 | -12.7 |
| 3 | -21.3 | 25 | -12.5 |

The robot never sits exactly at the first row. The difference to the angles it really sits at fades out over the first second, and hip and knee are never sent further than those angles.

**Not covered in either:** stronger pushes while it gets up, anything in the hands, soft or uneven floor, a late or missing sensor reading, a limp motor, feet not side by side, walking off afterwards. The robot ends leaning about 10 degrees forward, because nothing in this model brings it upright.

## Sitting on the floor instead: not chosen
Sitting down with the legs out also ends at rest without power, with the joints as drawn. But the seat hits the floor at 1.5 to 1.9 m/s, and a power cut almost anywhere on the way drops the head at 3 to 4 m/s.

## Damping only
nerv's values: hip roll 12, hip pitch 8, hip yaw 5, knee 8, each ankle motor 5, waist 5 N.m per rad/s.

| Start | Leans past 45 degrees | Falls | Head hits at |
|---|---:|---|---:|
| Standing, weight 10 mm ahead of the ankle | 0.98 s | back | 3.6 m/s |
| Standing, 30 mm | 1.43 s | back | 3.1 m/s |
| Standing, 50 mm | 1.16 s | forward | 5.3 m/s |
| Half step, both feet down | 0.96 s | forward | chest first, 2.7 m/s |
| Half step, other foot 40 mm up | 0.60 s | right, towards the lifted leg | chest, 1.9 m/s |
| Balanced on one leg | 0.58 s | right, towards the lifted leg | chest, 2.0 m/s |
| Turning | 1.55 s | back | chest, 1.9 m/s |

- **Knees at 5 or 12:** also topples every time.
- **One leg limp:** topples in about 0.6 s, mostly towards that leg.
- **Waist limp:** no real change.
- **78 other damping settings:** the best still hits its head at 3.9 m/s from one start.
- **Returned power is almost nothing,** 20 W at most. At these speeds the motors burn more in their windings than the fall gives them. **They draw up to about 1,300 W from the pack instead.** So this damping needs a connected pack.

## A leg motor that answers but is limp or jammed: how nerv can see it
Asked by nerv and audit, 22 December. Simulated with the narrow body and the final settings, joint friction 0.3 and 2 N.m, all joints controlled, 3 s watched after the fault. The head is fixed in these runs. **Walking isn't simulated, so there are no limits for walking.** "Step" means standing still with one foot in front. Small numbers of runs, no sensor noise: starting values, not final ones.

**Good runs, and how much they show.** Pushed at 0 to 0.5 m/s from any side, only runs that stayed up count:

| | Standing | Held step | Sitting down, 8.4 s |
|---|---:|---:|---:|
| Good runs, of them pushed | 76, 46 | 64, 36 | 42, 24 |
| Trunk leans forward / back / sideways | 16 / 12 / 3 degrees | 16 / 9 / 6 | 28 / 17 / 5 |
| **Off the planned lean, forward / back** | 6.1 / 3.8 | 7.4 / 2.7 | 4.5 / 6.1 |
| Tilt rate forward / back / sideways | 53 / 42 / 24 degrees/s | 44 / 34 / 25 | 62 / 40 / 32 |
| **Largest error of a leg joint, held for 50 ms** | 4.8 | 5.2 | 4.7 |

Pushes above about 0.4 m/s mostly topple it, in a held step some from 0.16.

**Starting limits, just outside that. Audit accepted them on 23 December, provisionally and only in the support;** they are set again once joint friction and sensor noise are measured. Any one of them switches all motors off: a leg joint 6 degrees off its target for 50 ms, OR the trunk 8.5 degrees off its planned lean or 7 sideways, OR a tilt rate over 70 forward, 47 back, 36 sideways.

**Correction, 23 December: healthy runs can go past these limits, but only when pushed hard while sitting down.** Two more sets of random starts: 6 of 60 healthy slow sits went past one of them, all pushed at 0.4 m/s or more (sideways lean up to 8.7 degrees, tilt rate up to 79 forward, 56 back and 37 sideways, one joint at 6.0). None of 24 sits without a push did, nor any of 109 runs standing or in a held step. In the support the motors then go off for nothing, which does no harm.

**The twist joints:** in healthy runs they were at most 1.7 degrees off, held for 50 ms. A jammed or limp twist joint reached 0.1 to 3.4 in 46 runs, so the two overlap and **no limit finds it while the robot moves.** With 6 degrees none was noticed. None of those 46 runs toppled in the 3 s watched. Only the check before moving finds a jammed one. **Audit accepts that in the support only: a limp twist joint has to be noticed before free walking.**

**One leg joint fails** (counted with nearly the same limits, set separately for each of the three cases; held steps that fell by themselves left out):

| | Fell within 3 s | Joint error shows it after at most | Tilt after at most | Then lowest knee / head |
|---|---:|---:|---:|---:|
| Standing, knee limp | 1 of 17 | 0.3 s | 0.6 s | 204 / 884 mm |
| Standing, ankle limp | 4 of 17 | 0.6 | 1.2 | 190 / 866 |
| Standing, anything jammed | 0 of 80 | not seen | not seen | |
| Held step, knee limp | 5 of 12 | 1.6 | 1.9 | 177 / 857 |
| Held step, ankle limp | 4 of 14 | 1.4 | 1.4 | 179 / 853 |
| Sitting down, knee limp | 6 of 8 | 0.3 | 1.0 | 168 / 703 |
| Sitting down, hip jammed | 4 of 8 | 0.3 | 1.6 | 171 / 728 |
| Sitting down, **knee jammed** | **8 of 8** | 0.7 | 0.9 | 172 / 691 |
| Sitting down, ankle jammed | 3 of 8 | 1.0 | **2.5** | 187 / 788 |

- **Good runs and falls don't overlap:** every fall after a fault went past both, and the lowest knee was still 168 mm up. Whether the support still catches it then: next table.
- **The joint error is earlier than the tilt in most cases.** Use both, either one switches off.
- **What neither sees: a limp or jammed joint that doesn't topple the robot within 3 s,** most of them while it stands still.
- A limp knee grows by 5 to 6 degrees in 0.2 to 0.3 s, a jammed one while sitting down by 7 to 11 in 0.8 s.

**Check before every squat, sit or first step (audit's idea).** One joint alone can't do it: with both feet on the floor a hip or ankle moves sideways by only 0.1 of 2 degrees. **So both legs move together, three movements of 1.3 s:**
1. knees bend by 4 degrees and come back, hips and ankles 2 each,
2. hips shift sideways by 2, ankles against it,
3. both hips twist by 2.

| Healthy joint moves at least | Knee | Hip | Ankle | Hip sideways | Ankle sideways | Twist |
|---|---:|---:|---:|---:|---:|---:|
| 2 degrees asked (knee 4) | 3.7 | 1.5 | 1.7 | 1.9 | 1.3 | 1.0 |
| 1 degree asked (knee 2), 2 N.m of friction | 1.6 | 0.5 | 0.7 | 0.7 | 0.4 | **0.1** |

- **A jammed joint moves at most 0.06 degrees. Rule: under 0.5 degrees means no start.** With one jammed joint its neighbours move less too, down to 0.3, so it doesn't say which joint it is.
- **2 degrees is the smallest useful size** (4 at the knee). At 1 the twist drowns in friction.
- **The robot stayed up in all 12 healthy runs and all 24 with a jammed joint** at 2 degrees, at most 5 degrees off its planned lean. These runs had no strap.
- **It doesn't find a limp joint:** the other leg moves it along, by 0.1 to 6.6 degrees where the robot stayed up. In 3 of 24 runs with a limp joint the robot toppled. **So the strap is tight during the check,** and a limp joint has to be found by the motor's own torque (nerv), see below.

**With the strap tight** (23 December, asked by audit). Pull set to 50, 100 or 150 N before the check; it then changes between about 10 and 210 N as the robot moves. Least movement over friction 0.3 and 2 N.m, 24 healthy runs per row (the 100 N rows use other random starts):

| Asked | Strap | Knee | Hip | Ankle | Hip sideways | Ankle sideways | Twist | Jammed joint at most |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 2 degrees (knee 4) | 50 N | 3.0 | 0.9 | 1.3 | 1.8 | 1.2 | 1.0 | 0.04 |
| 2 degrees (knee 4) | 100 N | 2.9 | 0.9 | 0.8 | 1.8 | 1.1 | 0.9 | 0.02 |
| 2 degrees (knee 4) | 150 N | 3.0 | 0.9 | 0.7 | 1.7 | 1.1 | 1.0 | 0.02 |
| 3 degrees (knee 6) | 100 N | 4.8 | 1.5 | 1.5 | 2.8 | 1.9 | 1.9 | 0.03 |

- **A tight strap doesn't make a jammed joint look healthy.** Nothing fell in any of these healthy or jammed runs.
- **So it's 3 degrees (6 at the knee), and under 0.5 means no start (audit, 23 December).** Tested at 50, 100 and 150 N, 24 healthy and 24 jammed runs each: healthy joints move at least 1.3, the twist 1.8, a jammed one at most 0.04. Nothing fell. **The strap may be set anywhere from 50 to 150 N, aim for 100 (audit). Only for this check.**

**A limp joint, by torque** (asked by nerv). Two kinds: (1) the motor doesn't push, (2) something is broken between motor and leg, so the motor follows its target and feels only its own friction.
- **Kind 1: compare the torque the motor reports with the torque it should make,** stiffness times error. While both legs move together a limp joint was 0.4 to 7.7 degrees off its target, so 2 N.m or more should be there and nothing is. **Judge a joint only where at least 5 N.m should be there,** about 1 degree of error at hips and knees and 1.1 at the ankles (rose, 23 December). In the check with 3 degrees every limp knee, hip and ankle got that far, but only about half of the sideways and twist joints. The rest is "not checked".
- **Kind 2 can't be told in that check.** Standing upright, the healthy torques are small and change sign: the largest of the three readings was as low as 0.2 to 1.9 N.m at 0.3 of friction, and 1.0 to 3.4 at 2. A loose motor shows up to its own friction.
- **A second movement helps at the hips: the legs push against each other,** left 3 degrees forward, right 3 back. The floor holds the feet, so the torque rises and the joint hardly moves. A loose motor can change by twice its friction at most:

| Torque added at 3 degrees, 24 runs each | Knee | **Hip** | Ankle | Hip sideways | Ankle sideways | Twist |
|---|---:|---:|---:|---:|---:|---:|
| friction 2, a loose motor up to 4 | 2.5 to 8.5 | **7.9 to 14.9** | 4.6 to 13.3 | 0.6 to 4.0 | -0.1 to 11.2 | 1.4 to 8.0 |
| friction 0.3, a loose motor up to 0.6 | -0.4 to 7.2 | **6.7 to 14.5** | 1.6 to 11.0 | 0.0 to 1.8 | -1.7 to 9.9 | -0.3 to 5.2 |

- **So for kind 2 only the hip (forward and back) is clear. The ankle is close, everything else stays "not checked".** Nothing here counts until reported torque has been checked on one real motor.

**With 30 ms instead of 20 from the limit to motors off (audit, 23 December):**

| | Drops | Lowest knee | Under 60 mm | Highest pull |
|---|---:|---:|---:|---:|
| Standing, 50 mm of slack | 35 | 137 mm | 0 | 965 N |
| Held step, 50 mm | 26 | 128 mm | 0 | 768 N |
| Slow sit, 10 mm | 155 | 62 mm | 0 | 471 N |

It makes no difference that matters. **30 ms is the figure nerv may use (audit agreed).**

**A knee that is loose from its motor, seen by the trunk alone** (joint error not used): standing, in a held step and sitting down the trunk was 8.5 to 8.7 degrees off its plan at the limit, mostly backward, or 7 sideways, 0.5 to 3.6 s after the fault. In 15 of 24 sits no limit was passed at all.

**Does the support still catch it when it's already falling as the motors go off?** Same faults, the starting limits above, motors off 20 ms later, joint friction 0.3 N.m before and none after. Hinged bow, slack measured in the pose at the moment of the fault, 50 mm in this table. Half the runs switch off by tilt only. Only runs where a limit was passed:

| | Drops | Latest switch-off | Lowest knee | Under 60 mm | Highest pull | Head at least |
|---|---:|---:|---:|---:|---:|---:|
| Standing, knee or ankle limp | 26 | 3.2 s | 137 mm | 0 | 967 N | 797 mm up |
| Held step, knee or ankle limp | 14 | 3.3 s | 131 mm | 0 | 742 N | 788 |
| **Sitting down, knee limp or hip, knee or ankle jammed** | 62 | 3.3 s | **28 mm** | **11** | 933 N | 717 |

- **Standing and in a held step: still caught, with room.** Nothing touched the floor.
- **Sitting down: nothing touched either, but the 60 mm aren't kept at 50 mm of slack.** Less slack helps:

| Sitting down, same faults | Drops | Lowest knee | Under 60 mm | Highest pull |
|---|---:|---:|---:|---:|
| 50 mm | 62 | 28 mm | 11 | 933 N |
| 20 mm | 154 | 47 mm | 4 | 634 N |
| **10 mm** | 155 | **62 mm** | **0** | 477 N |
| **tight** | 159 | **75 mm** | **0** | 447 N |

  With only the first 62 cases 20 mm looked good enough (56 of them passed a limit, lowest 66 mm). Two more sets of random starts showed that it isn't. The 10 mm keep only 2 mm of room.
- A stop by the button out of a healthy, moving squat, no joint friction: at 0 and 10 mm the lowest knee was 150 mm in 144 falls.
- **A slow sit still stays a squat test** with its own written procedure and a dummy head, as in [`../SUPPORT.md`](../SUPPORT.md).

**A strap that stays tight all the way down (audit's idea): it doesn't solve the part past 80 degrees.** Motors off after a leg fault, by how far the knee was bent when they went off. The winch stops 0.1 s later:

| Knee when the motors go off | Winch as fast as the robot sinks | Winch that keeps 100 N by itself |
|---|---|---|
| up to 80 degrees | 45 drops, lowest knee 126 mm | 45, 130 mm |
| 80 to 90 | 12, 80 mm | 9, 90 mm |
| **past 90** | 28, **0 mm, 17 under 60** | 20, **14 mm, 7 under 60** |

- **It isn't the slack.** Past 90 degrees the knees come down although the strap holds the trunk.
- **A steady winch doesn't fit:** the lifting points sink slowly at first and up to four times faster at the end. At the right total time the strap was still up to 50 mm loose.
- **Too fast by 10 %:** up to 70 mm loose. **Too slow by 10 %:** the strap takes the robot's weight, and in all 8 healthy runs a limit was passed.
- **Winch stops halfway, motors off 2 s later:** at 30 % of the way lowest knee 133 mm, at 50 % 86, at 70 % 44, at 85 % 10. Pulled back up with the motors off it ends hanging, with the knees 190 mm up.
- The earlier tight runs (75 mm) had a strap that stopped paying out at the moment of the fault, so the robot never got deep.

- Three of the twelve held steps had fallen by themselves before the fault and are left out: standing still with one foot in front isn't stable for long without steps.

Scripts: `fault.ts` for this section, `strapfall.ts` for the falls in `../SUPPORT.md`. How to run them is at the top of each.

## Stopping halfway, at a powered crouch
This was tried first. Every joint follows a stored table to a crouch over 2 s, knees at 110 degrees, using joint angles only. Stiffness 300 N.m/rad at hips and knees and 200 at each ankle motor; damping 5.

| Start | Starts after 0.1 s | after 0.3 s | after 0.5 s |
|---|---|---|---|
| Standing, 10 mm | **crouches** | **crouches** | topples |
| Standing, 30 mm | **crouches** | **crouches** | **crouches** |
| Standing, 50 mm | **crouches** | topples | topples |
| Turning | **crouches** | **crouches** | topples |
| Half step, or on one leg (3 starts) | topples | topples | topples |

- **A limp waist makes no difference.** A limp leg topples it every time.
- **Softer ankles (100) fail** in one of the standing starts. 1 s and 4 s sits work as well as 2 s.
- **The crouch must stay powered,** at about 150 to 220 W of motor heat. The pelvis is still 0.3 m up. When the motors go soft it rolls back and the head hits at 4.2 m/s. Somebody has to hold the robot first.
- **Returned power:** under 50 W while sitting down, not counting falls.
- **A half step needs a tilt sensor and real balancing,** or a gait that never leaves the robot where it can't stop.

## What the model assumes
- 24.5 kg, with arms and head as fixed weights. A loose neck was tried only in `NECK=0.4`, for the old neck with its clutch. Leg masses per link are estimates.
- Damping only and the powered crouch: joints without gear friction, which would help a little. The squat has the joint friction given in its tables, also while the motors are on. Real motors may respond later.
- Flat floor, friction 0.8. Halving or doubling the time step changed the two starts checked by less than 0.02 s.
- Winding heat per torque is from the makers' ratings (`../power/`), not measured.
- Each impact speed is one body's speed just before its first contact.

## Run it
`node getup.ts 951 10` runs ten times sitting down and getting up; the options are at the top of the file.

`npm install`, then `node damping.ts 0` (0 to 4: nerv, knee 5, knee 12, left leg limp, waist limp) or `node stored.ts 2 '{"delay":0.3}'`. `node squat.ts 911 35 '{"fr":2}'` runs 35 varied squats with random seed 911 and 2 N.m of friction. The tables use seeds 911 to 916 (rows of 105: 911 to 913), 35 runs each; the power cuts use 48 each with `'{"fr":2,"rest":10}' '{"cuts":1}'`. Other options: `'{"fr":1,"frr":3,"frj":["roll","aroll"]}'` for more friction in some joints, `"limp":"R"` or `"LW"` for faults, and `'{"toe":0,"heel":0}'` as the last one for the foot as drawn. `LIST=1` in front prints every run. The searches aren't included.

## What flows back into the 48 V bus in the support (23 December)
For brake's question whether the first robot needs a brake at all. `BODY=narrow HIP=95 node regen.ts CASE SEED RUNS FRICTION`, narrow body, 16 runs per case and more, joint friction 0 to 1 N.m. Simulated, no motor measured.

| Case | After winding and gear losses | Half the winding loss, no gear loss | No losses at all |
|---|---:|---:|---:|
| Slow sit, the planned one | 0 J | 0 J | 46 J, 23 W, 7 s |
| Sit at normal speed (not allowed now) | 0 | 0 | 50 J, 113 W, 2.4 s |
| Push while standing, up to 0.5 m/s | 0 | 0 | 3 J, 93 W |
| Push in mid-step | 0 | 0.02 J, 1 W | 13 J, 92 W |
| A leg motor goes limp, all motors off 30 ms after it's seen, strap catches | 0 | 0 | 0.5 J standing, 22 J in the slow sit, almost all of it from the sit before |
| Every motor suddenly holds still, in the middle of a sit at normal speed | 0 | 0 | 23 J, 60 W |
| Every motor to damping only, standing, 50 mm of slack | 0 | 0.03 J, 1 W | 15 J, 84 W |
| The same in the slow sit, 10 mm | 0 | 0.01 J, 1 W | 26 J, 46 W |

- **Why nothing comes back:** the joints turn slowly. A motor only returns power while its braking torque in N.m is below about 2.3 times the joint's speed in rad/s (hips and knees; ankles 0.9, arms 1.2). Above that its own winding eats everything.
- **Upper limit, whatever the motors are told:** from the joint speeds in all these runs at most 59 J and 141 W, and that's in the fall after a fault, when the motors are off. In the cases where they stay on (pushes, damping): at most 1.7 J and 26 W. Fastest joint 11 rad/s in a fall, 12 at an ankle in a pushed step.
- **All of it rests on the winding loss from the makers' data,** 0.377 W per (N.m)2 at the leg joints and 0.721 at arms and waist. No bench test is planned.
- **Not simulated:** a fall without the strap, walking, somebody moving a limb by hand, fast arm movements, the energy in the windings at the moment of switching off (very small), a motor with a broken drive.
