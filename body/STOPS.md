# What makes the robot stop, and when the motors go off

The one table for all stops. The body's notes and nerv's `STATUS.md` link here and don't repeat it. **Nothing in it is programmed or tested.**

**First robot: only on the hoist, no free standing.** The hoist carries it in every row. **No valid hoist handle exists yet, so no sessions until one is calculated and tested with weights.** "Later, walking freely" says what would have to work first.

"Switch off" always means: normal stop, arms down in about 4 s, then motors off.

## Asked for by a person
| What triggers it | On the hoist | Motors go off | Later, walking freely |
|---|---|---|---|
| **Normal stop** | Finishes the step, feet side by side, stands straight, arms down | They don't. They hold | The same |
| **Switch off** | Normal stop, then switch off | After the arms are down | Sits on something first. Off only when it reports that it sits |
| **Red button** | Hangs in the hoist, arms drop | At once, in hardware | It falls. The button is for danger to people, not for ending a session |

## Taking a head or a hand off, or putting one on
- **Only with the battery (or the bench supply) unplugged.** The normal stop and the red button don't cut the 12 V at the neck: it is there as soon as the battery is plugged in, ahead of the main breaker.
- **Look at the part again before plugging the battery in:** is it the right one, and is it locked?
- **Never leave an empty neck connector with the battery in.** It has 12 V on open contacts. Cover it, or unplug the battery.

## Battery and current
| What triggers it | On the hoist | Motors go off | Later, walking freely |
|---|---|---|---|
| **Low battery** | Switch off | After the arms are down, at 42 V at the latest. So it has to start at a higher voltage, still open | Warns early enough to walk to a seat and sit. That voltage is open too |
| **Pack cuts off, or the main breaker trips** | Hangs in the hoist, arms drop | At once, all of them. Never on again by itself: a person presses and turns the button and gives the start command | It falls. Open |
| **All motors together above 15 A, average over 1 s** | nerv lowers all torque limits, then normal stop | They don't, by this rule | Sits down |
| **Leg cable too warm, warning** (12 A, RMS over 60 s, per leg port) | Warning to the computer | They don't | The same |
| **Leg cable too warm, stop** (15 A, RMS over 60 s, per leg port) | Normal stop. Without a computer: light and log only, a person presses the button | They don't, by this rule | The same with a computer. Without one: open |
| **Arm port above 14.3 A, average over 2 s** | That arm stops and holds. 1 s later its torque limits go down, then it comes down gently | That port, with the neck or waist on it, 20 s after the start at the latest. The legs hold | The arm the same. **With the waist limp it can't be trusted to stand.** Open |
| **A port trips** (short) | Hangs in the hoist, arms drop | At once, all of them. The port stays locked, also after a restart, until a person has measured it | It falls. Open |
| **Bus above 51.5 V** (times provisional) | After 0.1 s: motors may push less power back into the bus. A motor that pushes nothing back keeps its full torque, so standing legs stay stiff. After 1 s: normal stop, arms down slowly | After 20 s in total within 5 minutes nerv opens the main breaker: all of them, at once | The breaker makes it fall. Open |
| **Brake on for 1 s without a pause** (its transistor is stuck) | Hangs in the hoist, arms drop | At once, nerv opens the main breaker | It falls. Open |

**About the leg cable rule**
- Provisional until the strip has passed its bench step at 15 A in the closed cover. Bench steps: 10 A, 15 A, 19.2 A.
- The port's own hardware limit and the 15 A rule for all motors together stay as they are.
- A restart of the board must not wipe the history: it keeps the value, or starts as if the strip were at the warning level.
- **Strip temperature, calculated for a 40 C room:** 72 C after a long time at 12 A. 60 s more at 15 A bring it to about 79 C, or 87 with two wires of one pole broken. If 15 A lasts, it settles at 93, or 104. The wire is rated for 200.
- Stairs over 100 mm aren't a use for the first robot.

## Something is broken or too hot
| What triggers it | On the hoist | Motors go off | Later, walking freely |
|---|---|---|---|
| **Computer or its messages gone** | nerv lowers the arms. The legs hold their last angles and don't balance. **Holds only once the bench test below has passed** | After the arms are down | **Nobody keeps it standing. It can fall.** See below |
| **nerv's own program hangs** | Hangs in the hoist, arms drop | At once, all of them, within 2.5 ms by the watchdog | It falls. Open |
| **One leg or waist motor reports a fault or stops answering** | No more steps. The others hold, arms down | After the arms are down | It can fall. Open |
| **A leg or waist motor moves without a command or doesn't follow** | Hangs in the hoist, arms drop | At once, all of them | It falls. Open |
| **One arm or neck motor reports a fault** | Normal stop. The other motors hold | That port, with the neck or waist on it, when the arm hangs or is supported. The legs hold | The arm the same. With the waist limp: open |
| **Upper arm sideways (J2) stuck at its lower end:** above 5 N.m for longer than 0.2 s between -12.5 and -15.5 | Only that motor's torque is cut, the hanging arm drops 3 degrees at most and rests on its tab. The robot stops normally | No port. That motor stays off until someone has looked at the tab | The same |
| **J2 stuck anywhere else:** in between it doesn't move towards its target, at the upper end above 5 N.m, each for longer than 0.2 s | **Never cut, a raised arm would fall.** J2 holds where the arm is (target = measured angle), so it neither falls nor pushes on. Then the arm comes down slowly, within its time limit. Rules: [`WALKING-SOFTWARE.md`](WALKING-SOFTWARE.md) | After the arm is down | The same |
| **A motor is too hot** | Leaves the bent pose while it still has the strength, and stands straight. If it keeps warming: switch off | Only with "switch off" | Stands straight or sits on something. Never waits in a squat |
| **Too hot in a squat and no strength left to stand up** | The hoist takes the weight, then switch off | After the arms are down | Goes down to the floor slowly while it still can. Open, see below |
| **Board at 50 C** | Switch off | After the arms are down | Walks to a seat and sits |
| **Board at 60 C for 5 s** | Switch off. Not armed again until the board has been taken out and checked | After the arms are down | It must be sitting before that |

## Computer gone while it stands freely
- **Mid-step nothing on the robot can save it.** Balancing needs the computer.
- Holding the last joint angles isn't balancing. It may stand for a while on a flat floor, and any push tips it.
- Sitting down by a stored path was only simulated for the old legs, never for these. It works only with both feet side by side, and it needs a seat behind the robot or a squat to the floor.
- **So this is a limit of the first robot: hoist only.** It has to be solved before it walks freely. No part or board is planned for it.

## A move that is missing: down to the floor, slowly
Needed before the robot ever stands without the hoist. It's the answer to "too hot", "battery low" and "computer unsure" when there's no seat. It doesn't exist yet, not even in simulation.

## Before the hoist sessions
- **No arm above 60 degrees, forward, back or outward, on any robot. Not powered, and not lifted by hand and let go** (coordinator, 2026-12-24). Parts 4 and 5 of the arm don't hold J1's full stop after a drop from overhead yet: part 4 would bend (calculated, [table](../arm/study/layout/SHEET.md#every-part-against-every-stop)). From 60 degrees a limp arm doesn't reach J1's stop upright. It lands on J2's bending tab, 75 to 91 N·m, and the arm's parts hold that. One arm at a time, hands empty, only after the coordinator's written yes.
- **60 degrees only counts while the robot hangs upright.** When it leans, the arm falls further. Calculated for a limp arm from 60 degrees on J1's stop: nothing at 0 degrees of lean, 60 to 98 N·m at 20, 145 to 231 at 45. Part 4 holds about 97. So in the first sessions:
  - the robot hangs upright on the hoist, **less than 10 degrees of lean before an arm goes up**
  - **if it leans more, the arm comes down first**, before anything else
- **J1's giving stop has to be in before the robot stands without the hoist.** It's only on paper so far. A fall adds more lean than an arm at 60 degrees allows.
- **Until it's in, every power loss with an arm above 60 degrees counts as a hit:** do the checks after a fall, no raised arm before that.
- **First sessions: elbow at most 8 degrees on both arms, and nothing in the hands.** The angle holds for the raised arm and the hanging one, the program enforces it. When the motors go off with a bent elbow, the forearm swings and turns hard into J3's stop (simulated). At 8 degrees with an empty hand every simulated hit stays below the 93 N.m where the stop's faces start to dent (at most 69). **With 0.35 kg in the hand one hit after a hard shove reached 96.** After a plain power loss nothing passes 60 N.m up to 30 degrees.
- **After every fall, and after every drop into the strap: look at J3's stop faces and blocks.** A dent means no raised arm until the coordinator has seen it.
- **Bench test for "computer gone":** nerv sends to all motors every 5 ms and keeps sending the last angles when the computer goes quiet. Pull the computer's cable while the motors run without load: no motor may go limp, 20 of 20. Every motor goes limp by itself 20 ms after the last command, so a gap would show.
- **Waist limp on the hoist:** the chest hangs from the hoist and the legs hang below the waist, so nothing should tip. To be checked together with the handle.
