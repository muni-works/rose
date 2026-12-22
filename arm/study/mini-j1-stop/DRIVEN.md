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

- **2.5 rad/s leaves room for about 20 % overspeed.** With the body leaning over as well (4 N·m from gravity) it's 34°, almost no margin.
- **Sudden sit: enough, just.** J1 from 90° to 0° in 1 s peaks at 2.4 rad/s.
- **Cost:** a quarter turn takes about 0.7 s. The "90° in 0.4 s" fast work is no longer possible at J1.
- It also covers a wrong zero point and a hung nerv, because the limit holds at every angle. **It doesn't cover a fall with the power off;** spring C is sized for that.

**Does the RS02 have its own speed limit? Yes, but not in the mode we use now.** From RobStride's manual 260713:
- p. 48: `0X7017 limit_spd`, "Location mode (CSP) speed limit", 0 to 33 rad/s.
- p. 54, operation control, our mode: "t_ref=Kd * (v_vset-v_actual)+Kp * (p_set-p_actual)+t_ff". No speed limit is mentioned there.
- p. 55, CSP: set run mode 5, enable, set `limit_spd`, then send `loc_ref` positions.

**What changes with CSP at J1:**
- The controller sends only a target angle. The motor makes the torque, up to `limit_torque` and `limit_cur`.
- J1 gets stiffer: no softness setting and no torque of our own to add. Rose has to say whether that's fine.
- `limit_spd` is lost at power-off, like the others (assumed; the manual says it for every type 18 write). Set it, read it back before every enable, and again every 0.1 s.
- **How independent is it?** The motor enforces it, not the program that moves the arm. That program could still overwrite the limit or change the mode. So only the start-up code may write those, and the read-back has to catch the rest.

**Bench test, before relying on it:** RS02 in CSP with 2.5 rad/s set.
1. Send a target far away, with and against a 6 N·m load. Does the speed ever pass 3 rad/s?
2. Does `0x700B` still limit the torque in this mode?
3. Does the CAN timeout still stop it? Do the replies still carry angle, speed and torque?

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
