# Neck: measure first, then test

Nothing here has been done. Nothing is ordered.

## Measure before drawing real parts
| | why | how |
|---|---|---|
| **EL05's plug:** Amass XT30(2+2)-F.G.B (LCSC C19268028) pushed into the motor's XT30PB(2+2)-M.G.B, wires bent 90° | only 10 mm is free between motor and collar | from the motor's side to the outside of the bent wires. **33 mm from the motor's centre at most** |
| Same plug in the RS00 | must stay within 40 mm of its centre, pointing 45° up | same |
| nogn's 12-way Micro-Fit pair, Molex 43020-1201 (no panel ears) and 43025-1200 | mated length not found; at most 35 mm for the mini, wire bend included | mated length with the wire bend, all three directions |
| Weight and centre of mass of the finished head | sets the springs | scales, then balance it on the tilt axis |
| RS00 front screw holes | depth isn't on the drawing (about 5.5 mm) | depth gauge |

## Test
| | how | pass |
|---|---|---|
| **Ten real shear pins** | break them in a real cone cup with a sideways pull, in several directions | all between 8 and 13 N·m, **and the cone comes out freely every time. One jam means a new design, no averaging** |
| Pins under shaking | 2 g sideways with a 2.6 kg dummy | no pin cracks. Cycle count to be set |
| Strap | tear five on a scale | 350 to 450 N over the first 20 mm, 800 to 1,000 N over the next 20, then holds 5 kN |
| Lifting by the head | 60 kg dummy hung from the head, then jerked until the pins break | the dummy is let down slowly and held, never dropped |
| **Steady pull, one claw** | same pull on at least one chuk with one claw shimmed, so it takes most of the load | no crack, no lasting bend. Calculated: about 480 of 500 MPa if it takes all of it |
| Steady pull | 1.2 kN from shell to flange, one minute, pins already out | nothing comes apart |
| **New head plate in an old neck chuk** | push and turn it every way that goes, scope on both SEAT lines | never reads "seated", at any angle or push. So far only shown by geometry |
| 48 V break contact | tip the head off the cone in several directions, scope on both SEAT lines and the 48 V | both lines open by 2° of tip, 48 V off before the wires go tight |
| **Contact shaking, 5 g** | use a **light dummy head**: the real one breaks the pins at about 3 g | see CONTACT-TEST.md |
| **Does the unpowered RS00 brake by itself?** | 1.1 N·m on the output, power off, `damper` (0x702A) at 0; time the fall from 20° up to 45° down, warm and cold | **20° a second or slower** down to 16°, then the catch spring slows it |
| Peak force on a finger | limp head, body leaning 45° forward, let go onto a force gauge with a 150 N/mm spring at 25, 14 and 6 mm gap; then again arriving at the speed measured above | 39 N or less |
| **Catch spring** | limp head on an upright body, pushed to 45° down and let go, warm and cold | rises to about 16° down by itself, and doesn't close the back gap hard |
| Catch spring life | 16 to 45° down and back, 100,000 times (a guess: 50 deep nods a day for 5 years) on three springs | none breaks, push at 45° still within 10 % |
| **Catch spring, regular check** | every 3 months and after any knock, power off, body upright: push the head down and let go | it rises to about 16° by itself. If not, replace the spring |
| Tilt motor heat | hold 1.5 N·m for an hour in the real bracket, warm room | stays below its limits, head doesn't sag |
| **Mini: EL05 cutting out** | let it trip or cut its power while it holds 0.5 N·m, time the fall | shows whether the driver brakes or lets go |
| **Mini: friction ring, 0.9 N·m** | torque new and after 2 million nods of 30°, warm and cold | 0.77 to 1.03 N·m the whole time |
| **Mini: how smooth is it?** | rings of 0.6, 0.9 and 1.4 N·m, slow glances of 1 to 3° on video | choose the strongest one that looks natural |
| **Mini: how hard is a knock?** | log nerv's motion sensor unfiltered while walking in the support, squatting, getting up and on a gentle push (rose has it on the list too) | sets the knock limit, 2 g until then |
| **Mini: flexible strips** | three strips folded to r 3.8 mm, rolled through 58° of tilt 4 million times at 85 °C with 3 A on power | none opens, resistance within 10 % |
| **Mini: turning coil** | the real strips on edge, turned 57° each way 8 million times at 75 °C with 3 A on power | none opens, resistance within 10 % |
| **Mini: heat in the power strip** | 3 A for the head through one 48 V conductor alone, plus 3 A for the turn motor, strip in place, 75 °C around it | under 120 °C (proposal) |
| **Mini: joining the base halves** | printed ball, base halves and posts: join them round the neck, ten times | works without force in the 12 to 13.6 mm window |
| **Mini: break bolt** | ten from one batch, foot tipped to four sides, **with the real chest edge in place;** then five more shaken 10,000 times at 5.1 N·m | all break between 5.0 and 7.6 N·m and before the ball touches the edge; none of the five breaks or comes loose |
| **Mini: EL05's top speed** | no load, full voltage, output speed | shows what the hard stop would see if every limit failed |
| **Mini: turn motor's limits** | `run_mode` 5, `limit_spd` 3, `limit_torque` 1.0: push it with a scale, command a jump; write them before and after the enable; stop nerv's control loop on purpose with `0x7028` = 600 and time it until the motor lets go (40 ms at most); then cut the power, restore it and read all back | never above 3 rad/s or 1.0 N·m; shows which order works, what the head does after the timeout, what is lost at power-off |
| **Mini: turn motor stepping down when hot** | in the cage, 35 °C room: 0.4 and 1.0 N·m against a scale, `limit_torque` lowered from 1.0 to 0.4 while enabled in CSP; a thermocouple on winding and case beside the motor's own reading | force drops with the new limit; shows how far the reading lags and the time constant for nerv's estimate; winding under 100 °C, case under 90 |
| **Mini: how fast the turn motor's reading follows** | hold the output; 1.0 N·m for 10 s from room temperature, then 5 min at zero; once more with 0.4 N·m for 10 min. Log the reading, with a thermocouple on the case | how far and how fast the reading rises; replaces the guessed thresholds for a stuck sensor and the time constants (24 s up, 90 s down, about an hour for the case) |
| **Mini: turn motor after a short power loss** | cut its supply for 1 ms to 1 s while enabled, then read state and limits | nerv sees every restart within about 15 ms and doesn't enable before the limits are written again |
| **Mini: steel strips beside the turn motor** | skul puts two strips of hard 1.4310 about 4 mm from its case. Read the angle against a protractor or a second encoder with and without them: turn motor over its range, tilt motor with the head turned from side to side | no difference beyond the reading noise; otherwise calibrate the motor with the strips fitted |
| **Mini: finger force at the neck's edge** | gauge between head and edge, 5, 8 and 12 mm thick, in front and behind, head turned 0 and 57°, robot upright and leaning 25 and 45°, new ring and a worn one, at nerv's limits, first touch and held; then with the tilt sensor unplugged | under 50 N at first touch; no closing torque without the sensor |
| **Mini: freeing a trapped finger** | power off, lift at the mark on the head, new ring, cold | about 9 N, one hand |
| **Mini: nod stop** | motor at 6 N·m against the pin, 100 times each way | pin and slot don't bend, stop stays within 1° |
| **Mini: motor's torque reading** | known weight on a lever, 0.3 to 3 N·m, both ways, still and at 10° a second, cold and hot | within 10 %; if it reads 15 % high, nerv's 2.8 trip fires at the 2.4 clamp |
| **Mini: EL05's own draw** | port on, motor not enabled, then enabled and standing still, 37 to 50 V | manual: 18 mA at most, 0.86 W at 48 V; decides the heat in neck and head |
| **Mini: turn motor's start-up time** | port 6 on, ask for the motor's ID every 1 ms, time the first answer and record the current: 20 starts each cold and warm, at 37 and 50 V, limiter working and its transistor bridged; also how long port 6 has to be off first (nerv) | slowest bridged start and fastest normal one at least 30 ms apart, or a clearly higher current; then nerv can warn, never block on one odd reading. Else only the service check |
| **Mini: turn stop, normal use** | head dummy with the real inertia against the stop at 3 rad/s, 1,000 times | ring's mark hasn't moved, wire whole |
| **Mini: turn stop, ring** | torque at breakaway and while slipping: new, -20 and 60 °C, greased, dusty, after 4 weeks at rest, after 50 slips; **the lowest value cold and worn together** (-20 °C, after 50 slips), on 5 rings | 3 to 5 N·m in every state; the stop's 0.67 J counts on 3 |
| **Mini: turn stop, pad and ring together** | whole neck with 0.28, 0.35, 0.42 and 0.67 J, head level and 38° down, at -10 and 20 °C | wire whole at 0.28 J, solid end not reached up to 0.42 J, break bolt whole every time |
| **Mini: hard fall** | dummy with head dropped onto its chest at 2.7 m/s, neck limp | known limit: ring and bolt may go, bands hold the head |
| **Mini: EL05 output bearing** | pull, push and tilt until it gives, on a motor to be scrapped | more than the break bolt lets through, 6.7 N·m |
| **Mini: turn motor's case** | normal use and fan stopped, 35 °C room, cage on | case under 90 °C, air at the motor under 50 °C in normal use |
| **Mini: turn motor's torque** | turn the head at -10 °C, body leaning 45° sideways, limit at 1.0 N·m | needs 0.7 N·m at most |
| **Mini: coil past its limit** | 70° each way, 10,000 times | no wire broken, strips don't jam |
| **Mini: turning with the power off** | port 6 off, body leaning 10, 20, 35 and 45° sideways, warm and at -10 °C | shows from which lean the head turns by itself; the stop's wire stays whole |
| **Mini: guards in the strips** | every guard measured for continuity before the strip goes in | none broken |
| **Mini: latch and lever** | printed dummy, then metal: 1,000 presses, head on and off 100 times, knock on the chest from every side with the head on | tooth always falls in, SEAT opens before the tooth lets go, never opens in a knock |
| **Mini: catch bands** | once with the chest edge, once without: break the bolt with a swung 1.65 kg dummy at 2 m/s from four sides, then 360 N straight pull for a minute, with the real motor | head stays on, both supplies off before the wires pull tight |
| **Mini: Ethernet through the strip** | link up, neck rolling through its whole range, error counter on nogn's chip (nogn has it too) | no errors in an hour (proposal) |
| **Mini: ball temperature** | motor case at 55 and 75 °C, insulated output, shiny inside, one hour, thermocouple on the ball | 48 °C or less at 55 in a 25 °C room, 54 at 75 in a 35 °C room; **needed before the design is final** |
| **Mini: broken spring** | take the spring out, nod from 10 to 38° down at 30° a second | noticed before 25° down |
| **Mini: motor reading against winding** | hold 0.9 N·m from cold, winding temperature from its resistance | shows how far the reading lags, sets the 100 °C limit |
| **Chuk leaf springs** | press the lugs down on a scale to a 0.65, 0.75 and 0.85 mm gap, 1,000 locks | 283, 163, 124 N, within 20 %; no lasting bend |
| **Chuk seat heat** | 5 W through a locked chuk, temperature on both sides | 2 K/W or less |
| Tear wire | break the pins with the power off, stand the head back up and wiggle it, power on, ten times | SEAT stays open every time, robot won't enable |
| Tear wire, false alarms | 2 g of shaking for an hour and a week of normal nodding | it doesn't tear |
| Tear wire, first slip | at least five samples, pins out, slide the joint slowly on a gauge, in three directions | open after 0.5 mm at most |
| Broken neck | break the pins, then try to enable | robot reports it and refuses until the pins are replaced |
| Damping before the power cut | same load, Kp 0, speed 0, Kd 5 for 1.0 s, then cut | expected about 0.2 rad/s while powered |
| `limit_torque` (0x700B) = 1.5 | in operation-control mode, push the output on a scale | never above 1.5 N·m |
| `damper` (0x702A) | read it over CAN | reads back 0 |
| Stops | motor at full torque into each stop | no damage, wires still slack |
