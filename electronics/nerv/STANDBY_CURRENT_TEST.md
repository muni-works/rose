# Bench test: what a RobStride draws before it's enabled

**Draft by nerv, 2026-12-23. NOT RELEASED.** It powers a motor, so not before audit's and Cam's yes. The supply for it isn't here and isn't approved.

**Question:** how much current does a motor take that has power but isn't enabled, from 10 V up to full voltage, while the voltage rises slowly and when it comes suddenly?

**Why:** nerv wants to charge a leg or arm port gently before it switches on. If the waking motors take more than nerv gives, the port never comes up. The manuals only say "up to 18 mA at 48 V" (EL05, RS00, RS02). If a motor takes the same *power* at any voltage, that's 86 mA at 10 V.

**When:** one session with brake's test 1 (same supply, meter and motor), **before** it, while the motor is cold. No battery and no nerv board in this test.

## What has to be there

| | |
|---|---|
| **Motor** | one RS00, **motor B** (brake's label: the one we can risk). Motor A only after B's results have been looked at. Then the EL05. RS02, RS05 and RS06 once they exist |
| **Supply** | adjustable, 0 to at least 51 V, current limit adjustable down to 0.1 A |
| **In the lead** | 2 A fuse at the supply's plus, then a switch within reach that cuts the plus |
| **Meters** | one for voltage at the motor's plug, one for current with 1 mA steps or finer |
| **Resistors** | 47 ohm, 10 W or more (part 2). 1 kohm, 5 W (emptying) |
| **Scope** | two channels: voltage at the motor, current through a 1 ohm resistor in the MINUS lead (part 2) |
| **People** | two. One reads and writes, one keeps a hand at the switch |

## Before power

1. Motor clamped to the bench by its housing. **Nothing on the output,** no lever, no belt, no fingers, hair or cable near it. It isn't enabled, but nobody has shown that it can't move.
2. CAN not connected. The motor gets no command at all.
3. Without the motor: set 10.0 V. **Measure plus and minus at the plug with a meter.** Swapped wires can destroy it.
4. Set the current limit to **0.3 A** and check it with the output shorted at 10 V.
5. Supply off, switch open, plug the motor in.

**Never turn the motor by hand while it's connected.** It makes voltage.
**After every part:** switch open, 1 kohm across the motor's plug, wait until it reads below 5 V, then touch it.

## Stop at once (open the switch) if

- the motor moves, clicks more than once, smells, or gets warm to the hand
- the current stays above **0.2 A** for more than 1 s in part 1 (more than ten times the manual's figure at full voltage)
- the voltage at the motor goes over **51 V**. The motor's own limit is 60
- anything isn't as written here

After a stop: no second try. Write down what happened, results to nerv and audit.

## Part 1: slowly up, slowly down

Current limit 0.3 A. Close the switch at 10 V. Hold each step for 5 s, write down voltage and current, then on: **10, 12, 15, 18, 21, 24, 30, 36, 42, 48, 50.4 V.** Then the same steps down.

*Below 24 V the RS00 is outside its rated range (24 to 60 V, undervoltage fault at 12 V).* That's exactly the part nerv has to know, because every start passes through it. Don't stay there longer than the 5 s.

Write down too: at which voltage it wakes up (a jump in the current, a light), and at which it goes to sleep on the way down.

## Part 2: suddenly

47 ohm in the plus lead, so no more than about 1.1 A can flow. **Raise the supply's limit to 1.5 A for this part only.** Without the scope skip this part.

Motor empty (below 5 V) before each one. Set the voltage, then close the switch: **24, 36, 48 V,** three times each. Save the first 200 ms: voltage at the motor and current. Leave it on for 5 s at most.

## Part 3: does it come up at all?

47 ohm out. Supply at 48 V. The supply's own current limit now plays nerv's part. Motor empty before each one. Limit **1.0 A, then 0.5, 0.2, 0.1 A,** each once, on for 2 s at most.

Write down: does the voltage reach 48 V, or does it get stuck, and where? Stuck isn't a fault, it's the answer. Then open the switch and go no lower.

## What nerv does with it

- **Highest power on the way up, and highest current at the start,** per motor, times the motors on the port, times 1.5 for spread and cold.
- Up to 0.5 A in all: a source of 1 A for at most 50 ms is enough. More: nerv changes the plan before anything is drawn.
- From part 2 also the motor's input capacitance at real voltage, to compare with the measurement at 3 V.
- One motor of one type says nothing about the others. RS02, RS05 and RS06 stay open, and the RS06 has no published figure at all.

| Date | Motor, serial number | Result | Read by |
|---|---|---|---|
| | | | |
