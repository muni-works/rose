# What is the simplest brake that's enough for the first robot?

**Draft, brake, 2026-12-23. Not read by audit yet, rose's figures still missing.** Asked by the coordinator for Cam. The first robot only ever runs in its overhead support. Everything here is calculated or read from makers' pages, nothing is measured, nothing ordered, nobody contacted.

## What changes in the support
- When a motor brakes, it sends energy back. The battery can't take it, so the 48 V rise. At 60 V the motors report a fault.
- **Outside the support a dead brake can mean a fall onto the floor or a person.** That's why today's board has everything twice.
- **In the support a dead brake means the motors let go and the strap catches the robot,** as long as the motors really switch off at 60 V. **That isn't known yet and has to be tested first,** see `BENCH.md`, test 2.

## How much energy is left
| Case | Energy | Highest power | From |
|---|---:|---:|---|
| Calm sit | 0.4 J, 44 J without any losses | 4 W | rose, simulated |
| Every joint braking at once, 1 rad/s | 0.8 J | 11 W | brake, by hand |
| the same at 2 rad/s | 3 J | 45 W | brake, by hand |
| the same at 4 rad/s | 13 J | 180 W | brake, by hand |
| the same at 7.6 rad/s, today's speed limit | 46 J | 650 W | brake, by hand |
| Push while standing, leg fault caught with 10 mm of slack | **open** | **open** | rose is asked |
| Real fall, what today's board is built for | 170 J | 780 W, built for 1,000 | rose |

By hand means: winding loss only, cold windings, all 19 leg, arm and waist motors at the worst torque in the same moment. The energy is that of the arms and legs in motion, with nothing taken off.

## The three ways
| | Today's board | One small channel | Bought |
|---|---|---|---|
| Parts | 327 plus four capacitors, eight wires, two plugs | about 40 (guess), one resistor, one or two capacitors, one plug | one module, one resistor |
| Takes | 1,000 W with one half dead | about 290 W with 10 ohm: every joint at once at 4 rad/s, with room | ODrive about 1,400 W with 2 ohm. maxon 475 W for a short time |
| Room in the chest | 68 x 80 x 8 mm, plates on the rail, four capacitors: tight | about 50 x 40 mm (guess), resistor about 50 x 30 x 16 | ODrive 66 x 50 x 15 mm, too high for today's place. maxon 180 x 103 x 26 mm, 500 g: doesn't fit |
| Brake dead | the other half goes on | motors have to switch off at 60 V, strap catches | the same |
| Switch stuck on | 1.1 kW, cut after 0.9 s | 290 W through a fuse and a thermal cut-off, both of its own | not stated. ODrive has a temperature input that also stops the braking |

**One small channel** means: one voltage watcher, one switch, one resistor. No program, no processor. Simple test at every start: nerv switches it on for a moment and sees whether current flows.

**Bought, sheets and shop pages read 2026-12-23:**
- **ODrive Regen Clamp** (89 dollars, shown as sold out): the only one that fits by voltage. It switches on 2.35 to 2.5 V above its input, so at up to 52.9 V with a full pack. **But:** it stands 58 V at most, and nerv's bus can reach 94 V if braking fails. It's specified for 0 to 40 C around it, the chest gets 55. It has to sit between pack and motors, so nerv would have to change, and its 800 uF make a big switch-on current.
- **maxon DSR 70/30** (about 397 euros): set in steps of 1 V, 53 or 54 V would fit. No tolerance stated. Too big for the chest. When it gets too hot it stops protecting, maxon says so itself.
- Pololu's go up to 35 V, AMC's SRST50 clamps at 50 V, below our full pack. Both out.

## Would less do?
- **Capacitors alone: only for calm sits.** The four of today's board take about 0.5 J up to 57 V when old. 3 J would need about 9,000 uF, 46 J about 130,000. No room.
- **Slower motors alone: no, but it helps most.** Half the speed is a quarter of the power. It has to be set in the drives themselves, a command from a program isn't enough. A push or a failed leg can still turn a joint faster.

## What falls away with one small channel
- double plug and its test, four of the six measuring resistors, the watch on each half
- hard-short trip, its 3 nH and 0.6 us, the air coils, four copper layers for them
- capacitor pairs facing each other, splash sheets, probably two of the four capacitors
- the 1.1 kW fault behind the pack's wires: 290 W, a fuse, and a resistor that can sit somewhere else

**What stays:** a look at the voltage at 57 V, insulation of the resistor and its wires, the skin's distance, no start when it's too cold for the capacitors, measuring before use.

**What has to come back before free walking:** all of today's board. Its drawing, sums and audit's signatures stay as they are, nothing is thrown away.

## Recommendation
**One small channel, plus a lower speed limit in the drives, only for the support. Today's board waits on paper until walking.** Conditions:
1. rose's figures for a push, a caught leg fault and a stop stay under about 200 W, or the resistor gets sized for them.
2. On the bench: the motors really switch off at 60 V, or nerv's parts survive what still comes.
3. A clear rule: this board never leaves the support.
