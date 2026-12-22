# Can the mini get down when its head computer dies?

> **All counts of "end sitting" on this page are withdrawn and being rerun.** The test stopped 1.6 s after the power went off, and the simulated joint friction crept, so robots that would have tipped later were counted as sitting. The rerun waits 10 s, removes the creep and uses nerv's real sensor timing.

**From standing: probably, with a squat that ends resting on the joints' end stops and then needs no power.** In simulation 232 of 232 runs end sitting. **That holds only if each unpowered joint has about 2 N.m of friction,** which nobody has measured, and with a foot and end stops that aren't drawn yet.

**In mid-step: no.** Both feet must be side by side.

So walking stays under an overhead support that can carry the whole robot, and nobody should count on this yet. Simulated only, in MuJoCo 4.2.0.

## The squat
| | |
|---|---|
| End stops | **ankle 45, knee 124, hip 99 degrees** (drawn now: 35, 128, 110) |
| Foot | **15 mm longer in front, 10 mm at the heel** (171 mm). Not drawn yet |
| Time | 2.8 s. Power must stay on for at least 3.5 s after the start |
| Impact | none planned: only the feet touch the floor |
| Peak torque per leg, hip / knee / ankle | 20 / 23 / 19.5 N.m. The ankle is capped there, 15 % under its 23 |
| Load on each end stop at rest, hip / knee / ankle | about 11 / 12 / 7 N.m, by hand calculation |
| Needs | **nerv's own tilt sensor,** for a small correction at the ankles |

### How often it works
Everything varied together: mass +-8 %, balance +-20 mm, floor friction 0.4 to 1, slope up to 3 degrees in any direction, each end stop +-2 degrees, stiffness +-15 %, tilt sensor +-1 degree, start off-centre (15 to 50 mm ahead of the ankle), drifting at up to 0.1 m/s and with twisted hips, arms from hanging to 60 degrees forward.

| Joint friction, foot, fault | End sitting | 95 % range |
|---|---:|---:|
| **2 N.m, longer foot** | **232 of 232** | 98 to 100 % |
| 1.5 N.m, longer foot | 153 of 155 | 95 to 100 % |
| 0.5 to 1 N.m, longer foot | 57 of 68 | 73 to 91 % |
| 1.5 N.m, longer foot, stops +-3 degrees, one arm limp | 43 of 47 | 80 to 97 % |
| 2 N.m only at hip roll and ankle roll, 0.3 elsewhere, longer foot | 198 of 210 | 90 to 97 % |
| 3 N.m only there, 0.3 elsewhere, longer foot | **208 of 210** | 97 to 100 % |
| 2 N.m, foot as drawn | 229 of 240 | 92 to 97 % |
| same, one arm limp | 225 of 239 | 90 to 96 % |
| same, left arm and waist limp | 222 of 235 | 91 to 97 % |
| same, no tilt sensor | 130 of 240 | 48 to 60 % |
| 0 to 1 N.m, foot as drawn | 191 of 240 | 74 to 84 % |

Uneven numbers of runs: some were stopped by a time limit.

- **With the longer foot, nearly all failures tip sideways after the power goes off,** mostly on a side slope. The bent legs can sway, because nothing stops the roll joints. If the motors turn out too easy to turn, **hip roll and ankle roll need a friction ring of about 3 N.m.** Keep space for it either way.
- **Such a ring costs heat in walking,** by rough estimate: while a joint moves against it, up to about 20 W more in each hip-roll motor and in each ankle motor. The ankle motors would then go past what they can hold for long. So only fit it if the bench says so.
- **With the foot as drawn,** most failures are forward or back, near the end of the movement.
- **An earlier version (stops at 45, 124 and 101, 1.8 s, no tilt sensor) looked perfect** when one thing varied at a time and passed 2 of 20 with everything varied. Don't trust single variations.

### Power cut on the way down
2 N.m of friction, longer foot, 24 runs at each moment:

| Cut at | Still end sitting |
|---|---:|
| 0 to 1.5 s | 7 of 144 |
| 1.8 s | 5 of 24 |
| 2.1 and 2.4 s | 18 of 48 |
| 2.7 s | 17 of 24 |
| 3.0 s | 23 of 24 |
| 3.3 s | 24 of 24 |

**So the battery and nerv must keep the motors powered to the end.** nerv holds power for 4 s. If power fails earlier, only the overhead support helps.

### The movement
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
- **Both arms:** J2 to -45 and J4 to 0 degrees in 0.6 s, J1 to 0 in 1 s, starting with the legs. The legs never wait. Arms held forward tip the robot. The model's arms are straight, so J4 isn't in it.
- **Stiffness** 300 N.m/rad and damping 5 at hips and knees; 90 and 5 at the waist; 268 and 6.7 for ankle pitch and roll, both motors together.

### Not checked yet
- somebody leaning on the sitting robot, a fall onto the stops, wear of the stops
- **pinch points:** hip and knee close to 99 and 124 degrees with up to 23 N.m. Hands stay away; guards come with the covers.
- tilt data at 100 to 200 Hz instead of every 2 ms
- first steps without arms and head, where the balance differs
- whether thigh, calf and foot clear each other at these angles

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
- 24.5 kg, with arms and head as fixed weights. Leg masses per link are estimates.
- Damping only and the powered crouch: joints without gear friction, which would help a little. The squat has the joint friction given in its tables, also while the motors are on. Real motors may respond later.
- Flat floor, friction 0.8. Halving or doubling the time step changed the two starts checked by less than 0.02 s.
- Winding heat per torque is from the makers' ratings (`../power/`), not measured.
- Each impact speed is one body's speed just before its first contact.

## Run it
`npm install`, then `node damping.ts 0` (0 to 4: nerv, knee 5, knee 12, left leg limp, waist limp) or `node stored.ts 2 '{"delay":0.3}'`. `node squat.ts 1 20 '{"fr":2}'` runs 20 varied squats with random seed 1 and 2 N.m of friction; add `'{"toe":0,"heel":0}'` for the foot as drawn. The searches aren't included.
