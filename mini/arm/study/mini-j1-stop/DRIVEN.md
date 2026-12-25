# Mini J1 driven into its end stop: what's the simplest fix? (2026-12-22)

**Recommendation: limit J1's speed to 2.5 rad/s inside the motor itself,** by running J1 in RobStride's CSP position mode. No new parts and no nerv firmware. The planned spring C stays as it is.
**It depends on one bench test,** because the manual doesn't say how firmly the motor holds that limit. RS02 at J1, on paper only, nothing measured.

**The problem:** a controller fault can push J1 at its full 10 N·m from +170° to −65°. The arm then brings about 50 J to a stop that takes about 9 J, and it bends.

## 1. Speed limit: works, and is fast enough
How far spring C gives when the arm arrives and J1 keeps pushing with 10 N·m. The hard end is at 35°. 0.35 kg, rotor inertia 0.03 kg·m² (guess).

| J1 speed | gravity doesn't help | gravity pushes too, 2.8 N·m (worst with a bent elbow) |
|---|---:|---:|
| **2.5 rad/s** | 26° | **32°** |
| 3 rad/s | 28° | 33° |
| 3.5 rad/s | 29° | 34°, almost no margin |
| 4 rad/s | 31° | hits the hard end |

- **2.5 rad/s leaves room for about 20 % overspeed.** With the body leaning over as well (4 N·m from gravity) it's 34° of 35°. **That's too close to call safe** (coordinator, 2026-12-22); see the next table.
- **Sudden sit: enough, just.** J1 from 90° to 0° in 1 s peaks at 2.4 rad/s.
- **Cost:** a quarter turn takes about 0.7 s. The "90° in 0.4 s" fast work is no longer possible at J1.
- It also covers a wrong zero point and a hung nerv, because the limit holds at every angle. **It doesn't cover a fall with the power off;** spring C is sized for that.

**More margin with the body leaning, 4 N·m from gravity:**

| J1 speed | J1 torque limit | spring gives | spring 10 % softer | sudden sit, J1 from 90° |
|---|---:|---:|---:|---:|
| 2.5 rad/s | 10 N·m | 34.1° | hits the hard end | 1 s |
| 2.2 rad/s | 10 N·m | 33.5° | hits the hard end | 1.1 s |
| **2.5 rad/s** | **8.5 N·m** | **31.0°** | 34.2° | **1 s** |
| 2.2 rad/s | 8.5 N·m | 30.4° | 33.5° | 1.1 s |

- **Going slower hardly helps.** Most of the travel comes from J1 and gravity pushing, not from the speed.
- **Agreed (coordinator, 2026-12-22): keep 2.5 rad/s and lower J1's normal torque limit from 10 to 8.5 N·m,** the holding limit we already have. To be confirmed on the bench. J1 needs 6.3 to hold 0.35 kg straight out, so 2.2 is left to speed up. The sit stays at 1 s.

### All tolerances together
Body leaning, torque 10 % above its setting (9.35 N·m), speed 10 % high (2.75 rad/s):

| spring rate, N·m per degree | driven into the stop | limp fall, arm feels |
|---|---|---:|
| 0.81 (0.9 less 10 %) | **hits the hard end with about 0.5 J left,** half of the 1 J the arm can take | under 24.8 N·m |
| 0.85 | just reaches 35° | under 24.8 |
| 0.90 | 33.3° | 24.8 |
| 1.00 | 30.3° | 26.4 |
| 1.10 | under 30° | 27.9, limit 28 |

- **Pass limit for the real spring: 0.86 to 1.10 N·m per degree, measured on the arm's lever.** Outside that, don't fit it.
- **Agreed (coordinator, 2026-12-22): aim for 0.97 instead of 0.9.** Then ±10 % stays inside those limits. Which springs fit: [COMPARE.md](COMPARE.md#rules-for-drawing-c).

### Stopping on the way down
J1 has little torque left to brake a loaded arm near level. How far it runs on from 2.5 rad/s, arm straight, including 15 ms of delay:

| J1 when braking starts | empty, 8.5 N·m | 0.35 kg, 8.5 N·m | 0.35 kg, torque 10 % low |
|---|---:|---:|---:|
| 110° or 90° | 10° | 22° | **34°** |
| 70° | 10° | 17° | 22° |
| 45° | 8° | 12° | 14° |
| 0° | 6° | 7° | 8° |

- **Rule for the controller:** on the way down with a load, start braking 40° before the stopping point when J1 is above 70°, 25° before it from 45 to 70°, and 15° below that. CSP has no ramp of its own, so the controller has to ramp the target.
- **The sudden sit is fine:** 90° to 0° in 1 s needs at most 5 N·m, or 6.1 with the body leaning 30° forward.
- **Body and thighs:** once J2 is out at −45° with the elbow straight, the arm stays at least 50 mm clear of body, thighs and floor at every J1 angle from −20 to 110°, through the whole sit. So running on can't hit anything there. With J2 at −20° in a deep squat the hand would reach the floor, so J2 goes out first.
- In the carry pose, bring J1 down to 0° slowly. At −10° with the forearm down and 15° inward only 7 mm is left.

### When 8.5 N·m isn't enough
8.5 is now both the holding limit and the maximum, so an overloaded arm sags. Held straight out that starts at about 0.8 kg in the gripper, or 0.6 kg if the torque is 10 % low.
1. **Notice it:** J1 has been within 0.5 N·m of its limit for 0.3 s, or it's more than 5° behind its target (both guesses).
2. **Don't push on, and don't raise the limit.** Stop the other joints and move J1's target to where the arm is now, so it can't jump back later.
3. **Report it, then lower the arm** slowly to hanging, about 0.5 rad/s. Keep the gripper closed.
4. **If the arm doesn't go down either,** it's jammed: hold the target where the arm is and call a person.
5. If the load is far too heavy, the arm comes down faster than asked, because J1 can't brake it. Keep-clear distances still apply.

**Does the RS02 have its own speed limit? Yes, but not in the mode we use now.** From RobStride's manual 260713:
- p. 48: `0X7017 limit_spd`, "Location mode (CSP) speed limit", 0 to 33 rad/s.
- p. 54, operation control, our mode: "t_ref=Kd * (v_vset-v_actual)+Kp * (p_set-p_actual)+t_ff". No speed limit is mentioned there.
- p. 55, CSP: set run mode 5, enable, set `limit_spd`, then send `loc_ref` positions.

**What changes with CSP at J1:**
- The controller sends only a target angle. The motor makes the torque, up to `limit_torque` and `limit_cur`.
- J1 gets stiffer: no softness setting and no torque of our own to add. **Rose accepts that, and the 2.5 rad/s** (2026-12-22): normal arm swing peaks at 2.2 rad/s, and the robot sat in rose's earlier runs with a stiff J1. Those used an older, less strict test and have to be redone. The speed limit itself wasn't simulated.
- `limit_spd` is lost at power-off, like the others (assumed; the manual says it for every type 18 write). Set it, read it back before every enable, and again every 0.1 s.
- **How independent is it?** The motor enforces it, not the program that moves the arm. That program could still overwrite the limit or change the mode. So only the start-up code may write those, and the read-back has to catch the rest.

**Bench test, before relying on it:** RS02 in CSP with 2.5 rad/s set.
1. Send a target far away, with and against a 6 N·m load. Does the speed ever pass 3 rad/s?
2. Does `0x700B` still limit the torque in this mode?
3. Does the CAN timeout still stop it when the bus goes silent, and does J1 then turn freely? Does it turn freely after power-off? What happens when the torque limit is lowered in the middle of a move? Do the replies still carry angle, speed and torque?
4. **Does an operation-control frame (type 1) do anything while the motor is in CSP mode?** If it does, a faulty controller gets past the speed limit without changing the mode. Also change the mode and `limit_spd` while enabled, and write down what the motor does.
5. **Already too fast:** push the arm past 2.5 rad/s by hand or with a weight. Does the motor brake, and with how much torque?
6. **Dummy arm on a real spring C, before a real arm goes on:** same inertia (0.15 kg·m² empty, 0.22 with 0.35 kg). Measure the coasting and the stop. **Measure the rotor inertia too;** 0.03 kg·m² here is a guess.

**Request to nerv, for when its firmware is written (not a job now):** every motor command goes through nerv, so after start-up let only a fixed list of writes through. Then nothing can overwrite the mode, `limit_spd` or `limit_torque` later. If test 4 shows that type 1 frames work in CSP mode, block those for J1 as well.

## 2. Bigger stop: no
The arm may feel 28 N·m at most. Even a perfect brake that holds exactly 28 all the way needs about **100° of travel** for 50 J. A plain spring needs about 320°.
There are only about 60° on each side, since J1 already uses 235° of the circle. No size or weight fixes that.

## 3. Separate check in nerv: possible, as a second step
- **Signal:** J1's own reply frames on the CAN bus, with angle and speed. It's the same sensor the controller uses, so a wrong zero point fools both.
- **Braking:** nerv sends every motor command itself. It would throw away the controller's J1 command and send its own: zero speed, full damping, hold the present angle. nerv says this is possible; its firmware isn't written.
- **Cutting the arm's power doesn't work.** The arm keeps its speed and falls to hanging:
  - Cut at level, after being driven down from +170°: about 23 J reach the back stop with 0.35 kg in the hand.
  - Cut at hanging: J1 has already put in about 42 J.
- **Not covered:** a hung nerv, or a wrong zero point.

**Use this one** if the bench test fails, or if rose can't accept a stiffer J1.
