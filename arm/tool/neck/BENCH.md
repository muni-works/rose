# Neck: measure first, then test

Nothing here has been done. Nothing is ordered.

## Measure before drawing real parts
| | why | how |
|---|---|---|
| **EL05's plug:** Amass XT30(2+2)-F.G.B (LCSC C19268028) pushed into the motor's XT30PB(2+2)-M.G.B, wires bent 90° | only 10 mm is free between motor and collar | from the motor's side to the outside of the bent wires. **33 mm from the motor's centre at most** |
| Same plug in the RS00 | must stay within 40 mm of its centre, pointing 45° up | same |
| nogn's 12-way Micro-Fit pair, Molex 43020-1200 and 43025-1200 | mated length not found | mated length with the wire bend, all three directions |
| Weight and centre of mass of the finished head | sets the springs | scales, then balance it on the tilt axis |
| RS00 front screw holes | depth isn't on the drawing (about 5.5 mm) | depth gauge |

## Test
| | how | pass |
|---|---|---|
| **Ten real shear pins** | break them in a real cone cup with a sideways pull, in several directions | all between 8 and 13 N·m, **and the cone comes out freely every time** |
| Pins under shaking | 2 g sideways with a 2.6 kg dummy | no pin cracks. Cycle count to be set |
| Strap | tear five on a scale | steady 600 to 700 N over 30 mm, then holds 5 kN |
| Lifting by the head | 57 kg dummy hung from the head, then jerked until the pins break | the dummy is held, never dropped |
| **Contact shaking, 5 g** | use a **light dummy head**: the real one breaks the pins at about 3 g | see CONTACT-TEST.md |
| **Does the unpowered RS00 brake by itself?** | 1.1 N·m on the output, power off, `damper` (0x702A) at 0; time the fall from 20° up to 45° down, warm and cold | decides whether a brake is needed |
| Damping before the power cut | same load, Kp 0, speed 0, Kd 5 for 1.0 s, then cut | expected about 0.2 rad/s while powered |
| `limit_torque` (0x700B) = 2 | in operation-control mode, push the output on a scale | never above 2 N·m |
| `damper` (0x702A) | read it over CAN | reads back 0 |
| Stops | motor at full torque into each stop | no damage, wires still slack |
