# First powered test of the head: starting values

**Proposed, not tested. Nobody within reach of the powered head until the motor's own limits have been measured on a real motor.** The limits below are not protection: a faulty motor may ignore them.

| Nod motor | Value | Why |
|---|---|---|
| Torque limit | 0.5 Nm | Holds the head everywhere: at most 0.12 Nm at 0.69 kg, centre 40 above and 2 to 5 behind the axis, at 19 back. 0.08 at 20 down. 0.38 is left to move it, by far enough for slow motion. Friction in the motor and pull of the cables are not known. |
| Speed limit | 90 degrees/s | Reaching the stop at this speed and torque: about 235 N by hand (`runaway.mjs`). The printed stop finger breaks at about 1,700 N by hand, warm. |

**No power for the neck from a robot port or the battery yet, only from a bench supply limited to 2 A and with a written procedure.** The motors' plus goes through a single contact in the chuk. The neck hangs on the right arm's port, and that trips only at about 12.5 A. That protects the arm's thick wire, not the neck's thin one. By hand, from 50 to the insulation's 150 degrees, cooling left out: 26 gauge takes 1.6 s at 12.5 A and 10 s at 5 A, 22 gauge 10 s and 65 s. A short that takes 10 A at 44 V makes up to 440 W in one spot.

**Once that is solved:** set the torque limit in both neck motors and read it back from both **before that port feeds anything else.** By hand, not measured: the two motors draw about 0.1 A at 44 V in normal movement and about 0.2 with both at their limits. One motor without its limit can take up to about 4.3 A at 36 V.

At the full 5.5 Nm across all 39 degrees the hit is 2,000 to 5,000 N by the same hand calculation. That can break the finger.

**A head or hand comes off or goes on only with the pack (or bench supply) unplugged. Stop and the emergency button don't cut the 12 V at the neck.** It has no switch and is live as soon as the pack is in. Look at the part again before plugging in. **An empty neck chuk with the pack in has 12 V on open contacts: never leave it like that, cover it or unplug.**
