# Motor CAN timeout: set it before every enable

**A RobStride motor ships with its CAN timeout off. If the controller dies or the cable comes out, the motor keeps its last command.**
Turn the timeout on, read it back, then enable. Do it for every motor at every start, because the setting is lost at power-off.

**With the timeout on, the arm falls when it fires.** The motor stops driving; it doesn't hold or lower the arm.

## The rule
For each motor, before anything is enabled:
1. Stop it (type 4).
2. Write `canTimeout`, index `0x7028`, with a type 18 frame. 20000 counts is 1 s, so **100 ms is 2000**. (100 ms is the robot side's proposal, not tested here.)
3. Read it back with a type 17 frame. Check the reply says success and the value is exactly 2000.
4. If any motor doesn't answer or reads back anything else, enable none of them.
   **On the mini, set and read back each motor's torque limit here too, by the same rule:** [MINI-POWER.md](MINI-POWER.md).
5. Read every joint's position, and make the first command hold that position. Then enable (type 3).

| frame, for motor `id`, host `0xFD` | 29-bit ID | data |
|---|---|---|
| write 2000 | `0x1200FD00` + id | `28 70 00 00 D0 07 00 00` |
| read | `0x1100FD00` + id | `28 70 00 00 00 00 00 00` |
| read reply | type `0x11`, bits 23–16 = `00` for success | `28 70 00 00 D0 07 00 00` |

After a timeout, don't just start sending again. Support the arm, find out why it stopped, and go through all five steps.

## Checked against the manuals
Read 2026-12-22 from RobStride's manuals (the revisions named in `shared/robstride.loon`; pages are PDF pages).
All six say the same: `0x7028`, uint32, default 0, 0 means off, 20000 is 1 s, and on timeout "the motor enters the reset mode".

| motor | behaviour | parameter |
|---|---:|---:|
| RS00 | p. 28 | p. 46 |
| RS02 | p. 31 | p. 50 |
| RS03 | p. 30 | p. 50 |
| RS04 | p. 32 | p. 52 |
| RS06 | p. 31 | p. 51 |
| EL05 | p. 31 | p. 49 |

- This is for RobStride's own protocol, which our scripts use. In CANopen mode the watchdog is object `0x6099`, index 1.
- Type 18 writes are lost at power-off. The manuals describe a way to save settings (type 22), but set and check it every time anyway.

**`damper` won't catch the arm.** The manuals describe damping when an unpowered motor is turned fast, to protect the electronics.
It is on by default, and **setting `damper` to 1 turns it off**. They don't say whether it works after a timeout, with power still on.

**Not in the manuals, so test it on a bench motor:**
- Which frames reset the timer: only commands to that motor, or any traffic?
- Does the damping act after a timeout?
- Does the motor stay stopped when commands come back?

## What the arm does when it fires
**The same happens when the arm loses power,** whether a port opens, the pack cuts off or someone presses the e-stop.

The lymb mini, worst case: every joint goes limp at once, no friction, the arm falling straight (C, from the model in `lymb_mini_folded.loon`).
Gearbox friction will slow it by an amount nobody has measured. With the gripper it reaches about 0.47 m from the shoulder, without it 0.36 m.

| start | ends | time | tip speed | energy |
|---|---|---:|---:|---:|
| Desk, straight out level, gripper | on the desk, about 150 mm down | 0.15 s | 2.2 m/s | 1.6 J |
| same, holding 0.35 kg | on the desk | 0.16 s | 2.1 m/s | 2.2 J |
| Desk, raised 80°, gripper | on the desk | 0.6 s | 4.3 m/s | 6 J |
| same, holding 0.35 kg | on the desk, about 620 mm down | 0.6 s | 4.1 m/s | 8.4 J |
| On rose, straight out level, gripper | hanging | 0.3 s | 3.7 m/s | 4.6 J |
| same, holding 0.35 kg | hanging, 470 mm down | 0.35 s | 3.5 m/s | 6.3 J |
| On rose, raised 80°, gripper | hanging | 0.7 s | 5.3 m/s | 9 J |
| same, holding 0.35 kg | hanging, about 930 mm down | 0.7 s | 5.0 m/s | 12.5 J |

- **It can hit** hands and anything else under it within reach, the desk, the gripper itself, and on rose its body, its legs or someone beside it. The elbow folds too, so fingers can be pinched there.
- **On rose it doesn't stop at hanging.** It swings on backwards to J1's end stop at −65°, then back and forth several times. From level it reaches that stop after about 0.5 s, still at 2.3 m/s.
- **The object probably drops too,** because the gripper goes limp (not tested). It can leave at any point of the swing, so it can be thrown. Straight down from rose's shoulder, about 0.78 m up (E), 0.35 kg lands after 0.4 s at 3.9 m/s with 2.7 J.
- **If the arm shares a port with the waist,** the waist goes limp at the same moment and rose may tip or fold onto whatever is in front of it. Not worked out.
- **Nobody can catch it.** From level it reaches the desk in about 0.15 s.
- If only one motor times out, that joint goes limp and the rest still push.
- The lymb and lymb max (parked) weigh more and reach further. Not worked out.

**So, during bring-up:** a rest or foam under the arm, nobody's hands or head below it, start in the lowest pose that works, e-stop in reach.
Cutting the power drops the arm as well.

## Our scripts
**Bench-test one unloaded motor first.** The scripts set the timeout to 100 ms and have been tested only against the simulator.
Start with `../../../arm/build/measure/bringup.py scan`, then `../../../arm/build/measure/bearing.py --moment 0` with nothing on the output. It is written for an RS04.

- **`../../../arm/build/measure/robstride.py`:** `enable_all()` stops every motor, sets and reads back every timeout, reads every position, and only then enables. If one motor is wrong or silent, none is enabled. `enable()` alone refuses unless that motor reads back exactly right.
- **`hold.py`, `teach.py`, `rig_test.py`** keep sending while they wait for Enter. At the end, on Ctrl-C and on an error they hold until someone presses Enter to say the load is supported.
- **They start from where the arm is** and walk to the test pose at 0.3 rad/s.
- **A motor that stops driving, faults or goes silent** stops the test with a loud message. At the release prompt the other joints are still held.
- **`bearing.py`** keeps sending until the output is back at 0, then stops the motor.

If the computer pauses for more than 100 ms, or the script is killed, the arm falls. Keep the rest under it.

Tests, no hardware needed: `cd arm/build/measure && LYMB_SIM=1 uv run --with python-can python sim_bus.py`.
The simulator assumes two things the manuals don't say: only frames to a motor reset its timer, and commands alone don't restart it.
