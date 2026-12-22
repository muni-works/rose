# Lymb mini: supply current and torque limits (2026-12-22)

**Nothing here is measured. Every current is calculated, at ±30%.** The limits are accepted in principle by the coordinator; the final values wait for nerv's exact port limits.
**The arm must not share a port with rose's waist motor** until the bench list below is done and the coordinator has agreed.

## Current, one arm at 44 V, gripper included
| | up to 0.3 s | 1 s | 10 s average |
|---|---:|---:|---:|
| Fast work with 0.35 kg: every big joint swinging 90° in 0.4 s, over and over | 6.2 A | 2.8 A | 2.2 A |
| Holding 0.35 kg still, worst pose | 1.8 A | 1.8 A | 1.8 A |
| No limits, every motor stalled at its peak torque | 35 A | 35 A | not worked out |
| No limits, every motor at peak torque and 7.6 rad/s | 53 A | up to 44 A | can't last |
| With the limits below, every motor stalled | 6.5 A | 6.5 A | 6.5 A |
| With the limits below, every joint at 7.6 rad/s | 14 A | 10.4 A | can't last |

- The last four rows are upper bounds, for a software fault or a jammed arm. The 1 s figures for moving joints assume 4 rad/s on average (guess).
- For an RS02 at J1. An RS03 comes out the same or slightly lower.
- Kt and peak torque are RobStride's. Winding resistance is from `../thermal_v10.py`, ×1.3 for hot windings. Gears and driver at 85% and 14 W for idle electronics are guesses. Same method as rose's `body/power/POWER.md`.

## Proposed torque limits
| joint | motor | peak | **limit, each** | needed to hold 0.35 kg level |
|---|---|---:|---:|---:|
| J1 | RS02 | 17 N·m | **10** | 6.3 |
| J1, if RS03 | RS03 | 20, our own cap | **14** | 6.3 |
| J2, two motors | RS02 | 17 | **6** | 3.2 |
| J3 | RS02 | 17 | **6** | 2.8 |
| J4 | RS00 | 14 | **6** | 2.8 |
| J7, gripper | EL05 | 6 | **2.5** | not worked out |

**Cost:** nothing at the 0.35 kg payload. The quickest lifts take about 1.4 to 2.2 times as long, and grip drops from 240 to about 100 N.

## The rule: set and read back before every enable
Same as the CAN timeout ([MOTOR-TIMEOUT.md](MOTOR-TIMEOUT.md)), and at the same moment, before anything is enabled:
1. Write `limit_torque`, index `0x700B`, a 4-byte float in N·m, with a type 18 frame. 10 N·m is `0B 70 00 00 00 00 20 41`.
2. Read it back with a type 17 frame. It must report success and exactly the value written.
3. **If any motor is silent or reads back anything else, enable none of them.**

Do this at every start, whatever the bench says about power-off.
- The manuals say a type 18 write is lost at power-off (RS02 p. 45, RS00 p. 42, EL05 p. 44).
- **Don't save it with type 22, and leave the host tool's own `limit_torque`, `0x2007`, alone.** RobStride asks users not to change the torque limit there (RS02 p. 21).
- The RS02 manual gives the range of `0x700B` as 0 to 14 N·m (p. 49), although the motor peaks at 17. Our limits are well inside it.

**The controller also watches the 10 s average current.** It lowers the torque limits before the port would open, because an arm jammed at these limits can still draw too much together with the waist. Reducing torque can let the arm sag, so it should first stop moving and go to a pose that needs little torque.

**Not written yet:** neither `measure/robstride.py` nor any controller sets these limits or watches the average.

## Bench list
Do all of these before the arm and the waist ever share a port:
1. **Limits after power-off:** write `0x700B`, cut the power, restore it, read it back. Each motor type.
2. **Do the limits hold** in every control mode we use? One motor against a load, commanded past its limit.
3. **Supply current of one motor** at a few known torques, holding and moving, cold and warm. This replaces the guesses above.
4. **Supply current of the whole arm** in fast work, in a stall, and jammed against something solid. Log peak, 1 s and 10 s.

## If the arm loses power while holding 0.35 kg
This applies on any port: how far, how fast and what it can hit is in [MOTOR-TIMEOUT.md](MOTOR-TIMEOUT.md#what-the-arm-does-when-it-fires).
