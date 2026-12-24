# Test of the charge rule, on the bench supply

**Draft of 2026-12-24. Not released: it needs Cam's and the coordinator's yes before anything gets power.** There's no board yet, the program isn't written, and the resistors aren't bought. All expected values are simulated or calculated.

**Question:** does the program open the main breaker when a port draws too much after switching on? The rule: more than 0.15 C on a leg or 0.25 C on an arm, or still more than 0.5 A after 100 ms (leg) or 200 ms (arm). Until this has passed, no battery on the ports.

The short test with a real short at the plug isn't in here. Its steps are in [STATUS.md](STATUS.md), "Short test before the breaker closes", and come under the same yes.

## Setup

- **No battery, no motors, nothing else on any port.** Port off before.
- Bench supply: **50.4 V +-0.5, current limit 10 A.** Its output capacitor was 2200 uF in the simulation. Look it up or measure it and write it here: ____. Above 4700 uF: simulate again first.
- **Two people. One does nothing but keep a hand on the supply's output switch.**
- Resistors, each measured cold before use, within 5 %, at most 50 uH:

  | | Draws at 50.4 V | Has to take, by its own data sheet |
  |---|---|---|
  | 47 ohm | 1.07 A | 54 W for at least 5 s, 270 J |
  | 10 ohm | 5.0 A | **250 W for at least 5 s, 1,250 J.** At exactly 50.4 V it's 254 W and 1,270 J, so choose above that |

- The resistor sits on metal or ceramic, away from anything that burns. Nobody touches it afterwards until a thermometer shows less than 40 C.
- Scope: voltage across the resistor (current = voltage / measured ohms), `BUS_CUT`, `VBUS48`. The supply floats, the scope's ground is mains earth, no computer on USB.
- The program records for every run: charge, time since the first reading above 0.5 A, and **which of the two limits** opened the breaker.

## Steps

1. **Hand switch first, without the board.** 47 ohm directly on the supply. Second person switches off on a call. Record how long that takes and how fast the voltage falls; the supply's own capacitor keeps feeding for a moment (with 2200 uF and 47 ohm about 0.1 s to a third). **More than 1 s from the call to the switch: stop here.**
2. Board on the supply, resistor 47 ohm on the leg port. Switch the port on. Record.
3. The same on the arm port.
4. Compare with the table. **Only if both passed:** 10 ohm, leg port, then arm port.
5. Three runs per resistor and port, at least 2 minutes apart, resistor below 40 C each time.

**If the breaker hasn't opened, the second person switches off, 1 s after switch-on of the current at the latest.** Nothing in hardware stops 5 A. That's a failed test: no second try, the program gets looked at.

## Expected, and what counts as failed

Decided before the test. Charge is taken from the scope, not from the program.

| | Leg | Arm | Passed only within |
|---|---|---|---|
| **47 ohm: time limit opens** | 100 ms | 200 ms | +-10 %: 90 to 110 ms, 180 to 220 ms |
| Charge by then, calculated | 0.11 C | 0.21 C | for comparison |
| **10 ohm: charge limit opens** | 0.150 C | 0.250 C | +-10 %: 0.135 to 0.165 C, 0.225 to 0.275 C |
| Time since the first 0.5 A, simulated | 32 to 35 ms | 55 to 64 ms | 28 to 39 ms, 49 to 71 ms |

- **Why 10 %:** below it the rule gets close to normal charging (0.12 and 0.21 C at most). The board's current reading can be about 4 % off at 5 A after calibration, 12 % before.
- **Also failed:** the wrong limit opened, the port's own chip tripped, the breaker came back by itself, or one of the three runs is outside.
- **Known weak spot, 47 ohm on the arm:** at 1 A the reading can be about 0.2 A off. If it reads that much high, the charge limit comes just before 200 ms. Then the reading gets calibrated and the test repeated, it doesn't count as passed.
- **Anything not planned** (supply not limited, wrong port, a bang, a trip nobody expected) counts as a real dead short: the replacement rule in STATUS.md applies.

## Results

None yet.
