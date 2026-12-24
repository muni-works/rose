# First powered test of the head: starting values

**Proposed, not tested. Nobody within reach of the powered head until the motor's own limits have been measured on a real motor.** The limits below are not protection: a faulty motor may ignore them.

| Nod motor | Value | Why |
|---|---|---|
| Torque limit | 0.5 Nm | Holds the head everywhere: at most 0.12 Nm on an upright robot at 0.69 kg, 0.27 in the worst position a leaning robot can bring it to, 0.04 more to get it moving. Friction in the motor and pull of the cables are not known. Settings and modes: [PLUS-WIRE.md](PLUS-WIRE.md). |
| Speed limit | 90 degrees/s | Reaching the stop at this speed and torque: about 235 N by hand (`runaway.mjs`). The printed stop finger breaks at about 1,700 N by hand, warm. |

**No power for the neck from a robot port or the battery, only from a bench supply limited to 2 A and with a written procedure, until something else is decided in writing.** The motors' plus goes through a single contact in the chuk, and no fuse protects it. The neck would hang on the right arm's port, which can't trip below 11.4 A. That protects the arm's thick wire, not the neck's thin one. What can go wrong there, and what to check first: [PLUS-WIRE.md](PLUS-WIRE.md).

**Once that is solved:** write the limits into both neck motors and read them back from both **before that port feeds anything else,** after every power-on. By hand, not measured: at 0.5 Nm both motors together draw about 0.12 A at 36 V in normal movement. Both without their limits can take about 15 A at 36 V.

At the full 5.5 Nm across all 39 degrees the hit is 2,000 to 5,000 N by the same hand calculation. That can break the finger.

**A head or hand comes off or goes on only with the pack (or bench supply) unplugged. Stop and the emergency button don't cut the 16.8 V at the neck.** It has no switch and is live as soon as the pack is in. Look at the part again before plugging in. **An empty neck chuk with the pack in has 16.8 V on open contacts: never leave it like that, cover it or unplug.**
