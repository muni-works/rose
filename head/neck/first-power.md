# First powered test of the head: starting values

**Proposed, not tested. Nobody within reach of the powered head until the motor's own limits have been measured on a real motor.** The limits below are not protection: a faulty motor may ignore them.

| Nod motor | Value | Why |
|---|---|---|
| Torque limit | 0.5 Nm | Holds the head everywhere: at most 0.12 Nm at 0.69 kg, centre 40 above and 2 to 5 behind the axis, at 19 back. 0.08 at 20 down. 0.38 is left to move it, by far enough for slow motion. Friction in the motor and pull of the cables are not known. |
| Speed limit | 90 degrees/s | Reaching the stop at this speed and torque: about 235 N by hand (`runaway.mjs`). The printed stop finger breaks at about 1,700 N by hand, warm. |

At the full 5.5 Nm across all 39 degrees the hit is 2,000 to 5,000 N by the same hand calculation. That can break the finger.
