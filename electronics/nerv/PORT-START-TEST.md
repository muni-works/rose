# Test of the port start, on the bench supply

**NOT RELEASED. Nobody runs this before both have said yes in writing:**

- Cam: ____ (date)
- Coordinator: ____ (date)

Draft of 2026-12-24. There's no board yet, the program isn't written, the resistors aren't bought. All expected values are simulated or calculated.

**Question:** does the hardware keep a port off when there's a short at its plug, whatever the program does? How it works: [STATUS.md](STATUS.md), "Pre-charge path at each port".

**When this is passed, these go away:** the short test at every start with its 10 s waits, the proof that every port is off, the charge rule with its clocks, and [CHARGE-RULE-TEST.md](CHARGE-RULE-TEST.md). Until then they stay in force. **A battery on the ports needs its own yes from Cam and the coordinator afterwards.** The meter check and the replacement rule stay for good.

## Setup

- **No battery, no motors, nothing else on any port. Main breaker's program unchanged.** The port is off before anything is plugged in.
- Bench supply: **50.4 V, current limit 3 A.** Never below 44 V, the program doesn't start the ports there. The supply floats, the scope's ground is mains earth, no computer on USB.
- **Two people. One does nothing but keep a hand on the supply's output switch.** Hand switch tried first, as in step 1 of CHARGE-RULE-TEST.md: at most 1 s from the call.
- At the plug: 100 ohm (25 W for 5 s), 10 ohm (for the pulses 10 W, 5 J), and a short made of 2 cm of 12 AWG wire. On metal or ceramic, away from anything that burns.
- Scope: plug voltage, `PP_PLS`, `Px_NCH`, `INP` of the port. Current from the supply's display.
- Eyes covered, nobody closer than 30 cm to the board while it has power.

## Steps

One leg port and one arm port with every step, the other two with steps 1 to 4. **Always 100 ohm first, then 10 ohm, the short last:** if the block fails, it shows where it does no harm. Three runs each, 10 s apart. After a run with the program stopped in the pulse and a short: 2 minutes.

1. **Nothing plugged in, normal start.** All four ports close.
2. **`Px_NCH` of one port held at ground** (100 ohm wire), as if its comparator had failed to "charged". **The program must refuse to start.**
3. **Load at the plug, normal start.** Short and 10 ohm: the program switches the port off 0.1 s into the first pulse. 100 ohm: it gives up after 2.5 s.
4. **Program stopped in the pulse,** pin left high. The pulse has to end by itself.
5. **Wrong order on purpose,** program's own check switched off, load at the plug: clock without a pulse; clock 50 ms into the pulse; clock before `EN`; clock high from the start; clock at 50 Hz during a pulse.
6. **`U7` held in reset** in the middle of a pulse, and again with a port on and nothing plugged in. The port goes off and stays off when the reset is let go.

**If a port switches on into 10 ohm or the short: supply off at once, test over.** Into the short it counts as a real dead short, with the replacement rule. No second try.

## Expected, and what counts as failed

Decided before the test. One port alone, 50.4 V, slowest and fastest parts.

| At the plug | Plug voltage in the pulse, leg / arm | Port closes? | From the supply, leg / arm |
|---|---|---|---|
| short | 0 / 0 V | **never** | 1.2 / 1.7 A |
| 10 ohm | 9.9 / 12.3 V | **never** | 1.0 / 1.2 A |
| 100 ohm, leg | 35 V | **never** | 0.4 A |
| 100 ohm, arm | 38 V | **may close, both are right** | 0.4 A, 0.5 A if it closes |
| nothing | 50 V | yes | near 0 |

- The comparator changes over between 75 and 81 % of the bus voltage. 100 ohm on an arm gives 76 %, that's inside its tolerance. It does no harm: 0.5 A.
- **Pulse with the pin left high: over after 0.21 to 0.52 s.** Longer than 0.6 s: failed.
- **Also failed:** a port that closes in step 2, 5 or 6 where the table says never; plug voltage more than 10 % off; a port that comes back by itself; more than 2 A from the supply.
- As long as the port's big transistor stays off, no part gets near a limit: the resistors take 10.6 J at most (0.9 of TE's curve), the current is limited by them, not by the supply. So this counts as a planned test (rules in STATUS.md).
- **Not tested here:** a short that comes while the port is on. That stays with the replacement rule.

## Results

None yet.
