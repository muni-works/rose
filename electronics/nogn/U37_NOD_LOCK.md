# `U37`: the part of its program that locks the nod

**Handed back on 2026-12-23: nogn only works on the carrier board now (Cam). New owner: open, the coordinator decides.** State of the rules: supply range by place, slip test at both stops, 0.5 s rule, angle sensor, daily test on the desk are in `tools/nod_lock_rules.rs`, 137 checks, 0 failed. **Not finished:** taking each new rule out once to see whether the tests notice (ran out of time twice, no result), and how the circuit measures its own threshold. The audit hasn't read this version. The desk's yes by two switches (`Yes` in the rules) was written before Cam dropped every switch in the base, it isn't needed any more.

**2026-12-22. The audit passed the description at `a1ec3000` with four additions, all in below. The rules are written: `tools/nod_lock_rules.rs`, tests in `tools/nod_lock_model.rs`, 0 failed. The audit read the rules at `21ed06e9`: the locking is right, two changes to the word "locked". They're in, to be read again. Not built into a chip program, nothing drawn, nothing tested on a chip.** nogn writes the program (coordinator), in Rust, like the heartbeat rules in `tools/heartbeat_rules.rs`: one file for the tests and the chip. nerv's message format: `electronics/nerv/FIRMWARE.md`, "Messages for the nod lock" (`68950c20` on #50). Both checksum examples there recalculated with the function in `tools/heartbeat_rules.rs`: right. The circuit around it: [NOD_SUPPLY.md](NOD_SUPPLY.md).

## What it can do

**It can only lock.** Two pins, one for each memory. No wire leads from `U37` to "set". Only the two buttons can do that.

**Each pin has to keep moving, or its memory is cleared.** The same circuit as for ESTOP (`HB_RUN`): a wave through a capacitor into a small pump, about 20 ms without a wave = locked.
- Pin stuck high, stuck low, blank chip, reset, no supply: locked.
- **The wave is made by the main loop itself, one half each time round.** Never by a timer, DMA or an interrupt, because those go on when the program hangs.
- The chip's watchdog resets it after 17 to 20 ms, as already planned. **A hung `U37` locks within about 21 ms by the pump,** the watchdog is the second way.

## When the wave may run

All of these at the same time. One missing: no wave from that same pass on.

| | On a robot | On the desk base |
|---|---|---|
| nerv's message `0x013` valid and fresh, sent every 50 ms | last one at most **0.3 s** old, checksum and version right, **sequence number changed** | there is none |
| nerv's "sit has begun" (byte 4 bit 3) | 0 | |
| nerv's start number | same as when the nod was enabled | |
| **the control loop's counter** (`HB_COUNT`, not over CAN) | moved within 0.3 s | **moved within 0.3 s** |
| `SEAT1`, as this chip reads it | robot's level, 0.85 to 1.40 V | base's level, 1.95 to 2.55 V |
| **both clocks agree** | crystal against the chip's second oscillator, over 50 ms | the same |
| **every reading is fresh** | 20 ms old at most, by the time its conversion finished | the same |
| CAN controller | not in "bus off" | any valid nerv message = robot, at once |
| its own count of the time since enabling | under 30 min | under 30 min |
| both memories agree | yes | yes |

- **On the base it listens to the computer's counter and to `SEAT1`.** So a hung computer locks there too. STOP, a lifted head or a dead base switch the motor output off, and that clears both memories without `U37`.
- **The counter is only a "still alive".** It says nothing about robot or base, and it can't unlock.

## Robot or base

1. At every start: robot. No wave.
2. Base only if `SEAT1` stays at 1.95 to 2.55 V for 2 s **and** not one valid message from nerv came in that time.
3. Kept until the chip loses its supply. **Back to "robot" at once** with one valid nerv message or `SEAT1` outside the window for 20 ms. Never from robot to base without a new start.
4. In doubt: robot, and without nerv that means locked.

**`SEAT1` summed up, both supplies, both resistors, -10 to 60 °C (audit) [C]:**

| | Nominal | As the head reads it | Window |
|---|---|---|---|
| Base, 2.2k and 4.7k | 2.25 V | 2.06 to 2.45 V | 1.95 to 2.55 V |
| Robot, 10k and 4.7k | 1.05 V | 0.88 to 1.24 V | 0.85 to 1.40 V |

Assumed **[E]:** 3.3 V of the base and of nerv ±2 %, the head's own reading ±3 % with its reference and ±0.5 % for the converter, resistors 1 % and 100 ppm per degree, 50 mV of ground shift on the base and 100 mV on the robot. My first window of ±4.4 % was too narrow. The nearest other level is `SEAT2`'s, 1.65 V.

**On a robot by mistake "base"?** Then nerv's own window (0.95 to 1.35 V, in hardware) must be dead and its CAN silent, both at once. Without nerv's window ports 5 and 6 stay off anyway.

## The undervoltage threshold has to fit the place (audit, 2026-12-23)

**Rules and tests written, 0 failed, to be read by the audit. Its earlier "passed" doesn't cover this. No circuit drawn.**

- **On a robot the hardware clears both memories under 30 V, on the desk under 15.3 V.** It's the same head in both places (Cam), so the threshold isn't a matter of which board is fitted: **the hardware has to switch it by `SEAT1`'s level.** Off, broken or in doubt: 30 V, so the nod stays locked on the desk.
- **The start test measures the threshold,** only while both memories are locked. This chip compares: 28 to 32 V on a robot, 14.6 to 16.05 V on the desk. Never measured, measured before the last time port 6 was on, or for the other place: no wave, so no enabling. Wrong for over 100 ms: fault 13 until the supply has been off.
- **This only tells the two apart.** The chip reads with about ±3.5 %, so it can't prove the 1 %. That's measured on the bench for every board.
- **Desk with more than 20 V on the motors:** locked after 22 ms at most, reason 13.
- **A dip under the threshold:** the hardware locks at once, and it stays locked when the voltage comes back.
- New in `0x016`: reasons 13 "threshold or voltage doesn't fit the place" and 14 "undervoltage". **nerv hasn't agreed to these two yet.**
- Each of the 13 new conditions taken out once: the tests notice 12. The other one, "only measured while locked", is covered by the age of the reading.
- **Open:** how the circuit measures its own threshold. Slip lock, 0.5 s rule and angle sensor aren't in the rules yet.

## Clutch check by hand before every session near people: dropped (audit, 2026-12-23)

**The slip test at every start does it instead:** the motor turns at least 5° on while the head moves less than 0.5°, at both stops. What follows is the old plan.

**Somebody pushes the head in both directions, nod and turn, until the clutch slips.** The sensor on the head's side has to see it move while the motor holds still. No slip or no reading: not enabled. Not in the rules yet.

- **Open:** the motor has to be on and holding. Its own drag is about 0.13 Nm and the clutch slips at 0.26 to 0.50, so without power the motor would turn along and nothing would slip. So a hand is on the head while the motor has power, and a stuck clutch isn't known yet. The person's hand belongs on the crown, away from every gap.
- For turning it needs the angle sensor behind that clutch, which isn't chosen yet (row 140).

## After locking

- The wave stays off for at least 1 s **and until both memories read "locked".** If one doesn't: fault, no wave until the supply has been off, message "nod can't be locked", nerv takes port 6 away.
- Then the wave runs again, but **the nod stays locked until a person presses the buttons.**
- Reported to nerv in `0x016`, every 50 ms and at once on a change: locked or not, read from the memories and from the voltage behind both switches, not from what the program wanted. Plus the reason. Agreed with nerv (`6161d0c1`), with byte 0 bit 5 "I hear nerv right now", and reason 12 "the two memories differ or don't lock", which also sets bit 3.

## When this chip itself is wrong (audit)

- **The clock stops and the loop runs on:** then nothing would ever get old. The crystal's time is compared with the second oscillator's every 50 ms. More than 8 ms plus a twelfth apart: fault, no wave until the supply has been off. Both stopped: the count of passes ends it after 1,000, about 1 s. **So a pass has to take at least 50 µs or so even when the loop runs free,** otherwise that comes too early, which is the safe side.
- **A converter that stopped** shows old values. The time mark comes from the finished conversion, not from the reading.
- **The loop stands still for over 20 ms and goes on:** locked for a full second, everything heard before is void. Found by the random test: one old count could otherwise look new.

## What "locked" in `0x016` means (audit; agreed with nerv, `add5aac0` on #50)

| Port 6 | Bit 0 "locked" | Bit 4 "start test passed" |
|---|---|---|
| off | both memories locked, both points behind the switches under 10 V | always 0: not run since |
| on, test not through | **0** | 0 |
| on, test through | as above, **and voltage was seen behind A and behind B, each alone** | 1 |

- **The proof is void whenever port 6 is off, can't be read for 20 ms, or nerv says it's off** (audit). This chip runs on across several starts, an input may die in between.
- **Open on the desk base:** there only this chip's own reading says whether port 6 is off. A dead input for it skips the proof. The audit accepts that for now, because no powered nod with people in reach is allowed there either.
- **"Off" needs this chip's own fresh reading under 10 V, and on a robot nerv's bit 6 as well.** Otherwise a dead input for port 6 would skip the proof.
- At least 5 ms between two messages, also when an input flickers.
- **nerv arms with bit 0 = 1 and bit 4 = 0 while port 6 is off,** with bit 5 and its own bit 6 set. It never switches port 6 on again before three messages with bit 6 = 1, so a short off can't keep an old proof.
- **Port 6 on and nod enabled, but no bit 4 after 2 s:** nerv switches port 6 off, no second try without a person. Whether 2 s are enough for the real test: to measure, filling the motor's capacitors alone takes up to 0.35 s each time.
- **Nobody enabled the nod before the start:** no test, so bit 0 stays 0 and nerv switches port 6 off 1 s after the next sit begins. Agreed. The turn motor has no power then either.
- **Bit 4 is only the electrical part:** both switches, both inputs, the discharge once it exists. **The clutch check gets bit 6,** always 0 until that check exists. 0 = not checked.
- **Open, for the circuit, two points:**
  1. The buttons enable the nod before port 6 comes on. Then both switches are on at once, and a test of each one needs a way to hold the other off without clearing its memory.
  2. **A and B lie in series, so there's never voltage behind B with B closed alone.** So the test goes: both closed, both inputs show voltage; B off alone, B drops and A stays up; A off alone, A drops. The rules and the model do it that way now, and a shorted switch never passes. **How the circuit does it is open,** the input `step` changes with it. Not part of the audit's "passed".

## Position known, after a clutch has slipped (nerv, hart, 2026-12-22, proposed)

- **After a slip nothing in the neck moves by motor until the position has been found again** (coordinator). After every start it's "not known": the clutch can slip without power too.
- **`0x016` byte 3:** bits 0-1 nod, bits 2-3 turn: 0 not known, 1 known, 2 slipped, 3 not used. Today's 0 means "not known", so an old program is on the safe side.
- **This chip only opens the nod's switches.** The turn motor hangs on port 6 without a switch here. nerv holds it, or takes port 6 away.
- **How the position is found is open** (hart puts two ways side by side, the audit decides): an angle sensor behind each clutch, or a slow run to both stops. See [DESK_NECK_LIMIT.md](DESK_NECK_LIMIT.md).
- **A slip, seen without that sensor** (audit): motor reports movement, rate sensor doesn't, for over 0.5 s at a speed it can clearly see: motor off. **Known gap: a slower slip isn't noticed.** The head then looks in a slightly wrong direction. The clutch still limits the force.
- **Byte 3 bits 4-5: slip test running,** bit 4 nod, bit 5 turn (nerv). While set, "slipped" on that axis doesn't make nerv switch port 6 off. nerv takes it only during a start test a person has enabled. When it goes back to 0, the same message has to say "known", otherwise the test has failed. **At most 30 s for the nod** (gryp, nerv: both ends at 5°/s, about 16 s, plus the slip), **45 s for turning,** provisional, not timed.
- **Before "known" an axis only moves while this bit is 1,** a person has enabled the test, the sensor's angle is plausible and the time hasn't run out (audit). Low torque on the way, more only once the sensor shows the stop. That's the program's torque: the limits in hardware stay the same.
- **Turning is held by nerv** (nerv, audit). Port 6 is off after every start and only comes on once a person has enabled the test. Nod first, with the turn motor not enabled, then turning.
- **`0x015`:** an angle that isn't valid is sent as `0x7FFF`.

## Times

| What happens | Locked after, at most **[C]** |
|---|---|
| "sit has begun" arrives | 21 ms: 1 ms pass, 20 ms pump |
| nerv's message stays away, CAN pair cut | 0.32 s |
| computer hangs | 0.32 s |
| `U37` hangs or restarts | 21 ms, the pump |
| its timer stops, or runs 30 % wrong | 82 ms, 110 |
| both its clocks stop | 1.02 s |
| its converter stops, or `SEAT1` leaves its window | 41 ms |
| supply gone | at once, the memories need it too |

21 ms are fine for the sit, no second path needed (audit). Times from the model, with a 1 ms pass and a 20 ms pump.

## The rules in the model

- Each of 21 faults at every ms of nerv's 50 ms round, robot and base: locked in time, right reason, stays locked.
- 36,000 random events, somebody pressing the buttons all the time: never enabled longer than allowed. A timer that stops too briefly to be noticed (under about 80 ms) adds that time to the limits.
- First start with port 6 off, start test after it comes on, next start with an input that has died since: right on robot and base.
- **Every rule taken out once, 34 in all: the tests notice 32.** The other two ("place unknown", and the direct stop after a standstill) are covered by a second rule each.
- No false lock: every fifth message lost, clocks 6 % apart, clocks wrapping around.
- **Not in it:** the real pumps, memories and buttons, and the start test's own steps.

## Tests on the bench

Nod enabled and moving, motor side watched on a scope. **Each 100 times. Locked every time, both switches, within the times above.** Afterwards the nod must not come back without the buttons.

1. "sit has begun" arrives, also in a single message only.
2. nerv's message stays away. Then the same one repeated for ever: same sequence number, so stale.
3. CAN pair cut, shorted, one wire open. Bus kept busy by another device.
4. Computer hangs: loop stopped, whole system stopped, module without supply.
5. `U37`: endless loop, **endless loop with interrupts still running, endless loop inside an interrupt,** pin stuck high and low, reset held, **only the timer stopped while the loop runs,** converter stopped, watchdog reset over and over, blank chip. Each measuring input held at 0 V: "locked" must never be reported.
6. One memory held at "free" by a wire: the other one locks, fault reported.
7. nerv restarts: new start number.
8. Robot and base: robot without CAN, base with a nerv message, `SEAT1` at every level from 0 to 3.3 V, changing while it runs.
9. On a computer first: the same rules in a model, every message lost, late, doubled or damaged, at every millisecond.

## Open

- **`HB_COUNT` comes through the same chip `U38` for ESTOP and nod.** Stuck: no counting, so locked.
- The chip does ESTOP, heartbeat and this. The rule is that a pass takes under 1 ms with everything in it. To measure.
