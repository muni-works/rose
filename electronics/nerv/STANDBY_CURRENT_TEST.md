# Bench test: what a RobStride draws before it's enabled

**Draft by nerv, 2026-12-23. NOT RELEASED.** It powers a motor, so not before audit's and Cam's yes. The supply for it isn't here and isn't approved.

**Question:** how much current does a motor take that has power but isn't enabled, from 10 V up to full voltage, while the voltage rises slowly and when it comes suddenly?

**Why:** nerv wants to charge a leg or arm port gently before it switches on. If the waking motors take more than nerv gives, the port never comes up. The manuals only say "up to 18 mA at 48 V" (EL05, RS00, RS02). If a motor takes the same *power* at any voltage, that's 86 mA at 10 V.

**When:** one session with brake's test 1 (same supply, meters and motor), **before** it. Afterwards the motor stays **2 hours without power,** then test 1 starts. So the session takes at least two days with brake's part. No battery and no nerv board in this test.

## What has to be there

| | |
|---|---|
| **Motor** | one RS00, **motor B** (brake's label: the one we can risk), on brake's large plate from the start. **Motor A only after B has also passed brake's test 1** and audit has seen both results. Then the EL05. RS02, RS05 and RS06 once they exist |
| **Supply** | adjustable, 0 to at least 51 V, current limit adjustable down to 0.1 A, its own on/off button for the output. **Output not connected to earth** |
| **CAN adapter** | only for reading before and after, unplugged during the test |
| **In the lead** | 2 A fuse at the supply's plus, then a switch within reach that cuts the plus. **Both rated for at least 60 V DC,** an AC rating doesn't count |
| **Meters** | one for voltage at the motor's plug, one for current with 1 mA steps or finer |
| **Resistors** | 47 ohm, 10 W or more (part 2). 1 kohm, 5 W (emptying) |
| **Scope** | two channels: voltage at the motor, current through a 1 ohm resistor in the MINUS lead (parts 2 and 3). **Both ground clips at the same point,** the supply's side of the 1 ohm, otherwise the scope shorts it |
| **People** | two. One reads and writes, one keeps a hand at the switch. **Both with safety glasses** |

## Before power

1. Motor clamped to the bench by its housing. **Nothing on the output,** no lever, no belt, no fingers, hair or cable near it. It isn't enabled, but nobody has shown that it can't move.
2. **Read and save all of the motor's settings over CAN** (brake's step). Then switch off, empty the motor, unplug CAN. During the test it gets no command at all.
3. Without the motor: set 10.0 V. **Measure plus and minus at the plug with a meter.** Swapped wires can destroy it.
4. Set the current limit to **0.3 A** and check it with the output shorted at 10 V.
5. Supply's output off, switch open, plug the motor in.

**Always in this order: switch closed first, motor empty, voltage and limit set, then turn on the supply's OUTPUT.** The other way round the capacitor inside the supply empties into the motor, far above the limit that's set. (Only part 2 uses the switch, there the 47 ohm limit it.)

**Never turn the motor by hand while it's connected.** It makes voltage.
**After every part:** switch open, 1 kohm across the motor's plug, wait until it reads below 5 V, then touch it.

## Stop at once (open the switch) if

- the motor moves, clicks more than once, smells, or gets warm to the hand
- the current stays above **0.2 A** for more than 1 s once the voltage is up, **in every part** (more than ten times the manual's figure at full voltage)
- the voltage at the motor goes over **51 V**. The motor's own limit is 60
- anything isn't as written here

After a stop: no second try. Write down what happened, results to nerv and audit.

## Part 1: slowly up, slowly down

Current limit 0.3 A, 10 V set, switch closed, then output on. Hold each step for 5 s, write down voltage and current, then on: **10, 12, 15, 18, 21, 24, 30, 36, 42, 48, 50.4 V.** Then the same steps down.

*Below 24 V the RS00 is outside its rated range (24 to 60 V, undervoltage fault at 12 V).* That's exactly the part nerv has to know, because every start passes through it. Don't stay there longer than the 5 s.

Write down too: at which voltage it wakes up (a jump in the current, a light), and at which it goes to sleep on the way down.

## Part 2: suddenly

47 ohm in the plus lead, so no more than about 1.1 A can flow. **Raise the supply's limit to 1.5 A for this part only.** Without the scope skip this part.

Motor empty (below 5 V) before each one. Set the voltage, then close the switch: **24, 36, 48 V,** three times each. Save the first 200 ms: voltage at the motor and current. **If the voltage at the motor isn't up after 1 s, open the switch:** with a fault the 47 ohm take 49 W and are made for 10. Otherwise 5 s at most.

## Part 3: does it come up at all?

47 ohm out. The supply's own current limit now plays nerv's part. For each one: output off, motor empty, switch closed, 48 V and the limit set, scope ready, **then output on.** The scope shows whether the current really stays at the limit; a higher spike at the start is written down with the result. Limit **1.0 A, then 0.5, 0.2, 0.1 A,** each once, on for 2 s at most.

Write down: does the voltage reach 48 V, or does it get stuck, and where? Stuck isn't a fault, it's the answer. Then output off and go no lower. **While it's stuck the current may be over 0.2 A, for those 2 s only.**

## Afterwards, before motor B is used for anything else

Its own small step: connect CAN, 48 V with a 0.3 A limit, not enabled. **Does it answer normally, no fault, and are all settings the same as before?** If not: no test 1, and motor A doesn't step in. Results to nerv, brake and audit.

## What nerv does with it

- **Highest power on the way up, and highest current at the start,** per motor, times the motors on the port, times 1.5 for spread and cold.
- Up to 0.5 A in all: a source of 1 A for at most 50 ms is enough. More: nerv changes the plan before anything is drawn.
- From part 2 also the motor's input capacitance at real voltage, to compare with the measurement at 3 V.
- One motor of one type says nothing about the others. RS02, RS05 and RS06 stay open, and the RS06 has no published figure at all.

| Date | Motor, serial number | Result | Read by |
|---|---|---|---|
| | | | |
