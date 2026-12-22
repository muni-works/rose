# Neck: two contacts per pole and a shake test

Plan for skul, rose, gryp and nerv (coordinator, 2026-12-22). **On paper. Limits marked "proposed" are mine. Nothing is ordered or built.**

**Why:** without cells in the head, a break in the neck restarts the computer, also in the middle of a step. The test decides whether a buffer is needed for 1 s or 5 s (`HEAD_WITHOUT_PACK.md`).

## How long a break may last

Our 16 µF at the input carry 50 W only this long, until `U32` may switch off at 32.7 V **[C]**:

| Voltage at the neck | Time |
|---|---|
| 48 V | 0.20 ms |
| 40 V | 0.09 ms |
| 36 V | 0.04 ms |

So count every break from **0.01 ms** up. An ordinary data logger misses them.

## Two contacts per pole

- **Two for +48 V and two for ground,** all four with their own wire up to `J800`. The plug has two contacts for each already (1 and 7, 2 and 8).
- **One alone has to carry the full 2.1 A,** at the end of its life, without getting too hot. gryp's figure for the 0853 pin is 4.8 A, worn and enclosed, an estimate.
- **The two pins of a pole shouldn't bounce together:** different places on the plate, or different spring lengths. For gryp and skul.
- **One dead contact must not stay hidden.** Otherwise it's a single contact again and nobody knows. *Proposed:* at each service, measure every contact on its own with a four-wire meter. Whether the robot has to do that itself at every start is open.

## Shake test

1. **Set-up:** real chuk plates, springs, cable and head weight. 36 V and 48 V, load 2.1 A constant and with steps from 0.6 to 2.1 A.
2. **Measure** each of the four contacts by its own voltage drop, plus the voltage at `J800`. A comparator with a counter for each, set to 0.01 ms, and a scope that keeps the worst break.
3. **Pins:** new, after the full number of head changes, dusty, and once with one contact of each pole taken out.
4. **Movement:** rose gives the accelerations at the neck for walking, a hard step, a stumble and a fall onto the support. **Not known yet.** Test at 1.5 times those *(proposed)*, in all three directions, head turned to its end stops too.
5. **How long:** one hour for each direction and state of the pins *(proposed)*. rose works out how many steps that is.
6. **Temperature** of every contact at 2.1 A through one pin, at 40 °C around it.

## Result

| What was seen | What follows |
|---|---|
| Single contacts break, both of a pole never together, `J800` stays over 34 V | passed: 1 s of buffer is enough to save |
| Both together, 10 ms at most | change the springs first and repeat |
| Breaks that stay after that | 5 s of buffer, or cells in the head |

**Passing once doesn't prove "never".** No break in N hours only says that breaks are rarer than about once in N/3 hours (95 %). rose and the coordinator set how rare it has to be.

## Who gives what

| From | What |
|---|---|
| rose | accelerations at the neck, steps per hour, time to finish a step |
| skul | head weight and centre of mass, how the plates are held, end stops |
| gryp | pin type, places, springs, number of head changes |
| nerv | port 5's reaction to a short break |
| nogn | load, counter, limits at `J800` |
