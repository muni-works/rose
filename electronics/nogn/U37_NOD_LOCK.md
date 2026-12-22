# `U37`: the part of its program that locks the nod

**Description for the audit, 2026-12-22. No code yet, nothing drawn, nothing tested.** nogn writes the program (coordinator), in Rust, like the heartbeat rules in `tools/heartbeat_rules.rs`: one file for the tests and the chip. nerv's message format: `electronics/nerv/FIRMWARE.md`, "Messages for the nod lock" (`68950c20` on #50). Both checksum examples there recalculated with the function in `tools/heartbeat_rules.rs`: right. The circuit around it: [NOD_SUPPLY.md](NOD_SUPPLY.md).

## What it can do

**It can only lock.** Two pins, one for each memory. No wire leads from `U37` to "set". Only the two buttons can do that.

**Each pin has to keep moving, or its memory is cleared.** The same circuit as for ESTOP (`HB_RUN`): a wave through a capacitor into a small pump, about 20 ms without a wave = locked.
- Pin stuck high, stuck low, blank chip, reset, no supply: locked.
- **The wave is made by the main loop itself, one half each time round.** Never by a timer, DMA or an interrupt, because those go on when the program hangs.
- The chip's watchdog resets it after 17 to 20 ms, as already planned. **A hung `U37` locks within about 40 ms, by either way.**

## When the wave may run

All of these at the same time. One missing: no wave from that same pass on.

| | On a robot | On the desk base |
|---|---|---|
| nerv's message `0x013` valid and fresh, sent every 50 ms | last one at most **0.3 s** old, checksum and version right, **sequence number changed** | there is none |
| nerv's "sit has begun" (byte 4 bit 3) | 0 | |
| nerv's start number | same as when the nod was enabled | |
| **the control loop's counter** (`HB_COUNT`, not over CAN) | moved within 0.3 s | **moved within 0.3 s** |
| `SEAT1` | robot's level, 0.95 to 1.35 V | base's level, 2.15 to 2.35 V |
| CAN controller | not in "bus off" | any valid nerv message = robot, at once |
| its own count of the time since enabling | under 30 min | under 30 min |
| both memories agree | yes | yes |

- **On the base it listens to the computer's counter and to `SEAT1`.** So a hung computer locks there too. STOP, a lifted head or a dead base switch the motor output off, and that clears both memories without `U37`.
- **The counter is only a "still alive".** It says nothing about robot or base, and it can't unlock.

## Robot or base

1. At every start: robot. No wave.
2. Base only if `SEAT1` stays at 2.15 to 2.35 V for 2 s **and** not one valid message from nerv came in that time.
3. Kept until the chip loses its supply. **Back to "robot" at once** with one valid nerv message or `SEAT1` outside the window for 20 ms. Never from robot to base without a new start.
4. In doubt: robot, and without nerv that means locked.

**On a robot by mistake "base"?** Then nerv's own window (0.95 to 1.35 V, in hardware) must be dead and its CAN silent, both at once. Without nerv's window ports 5 and 6 stay off anyway.

## After locking

- The wave stays off for at least 1 s **and until both memories read "locked".** If one doesn't: fault, no wave until the supply has been off, message "nod can't be locked", nerv takes port 6 away.
- Then the wave runs again, but **the nod stays locked until a person presses the buttons.**
- Reported to nerv in `0x016`, every 50 ms and at once on a change: locked or not, read from the memories and from the voltage behind both switches, not from what the program wanted. Plus the reason. *Two additions asked for:* byte 0 bit 5 "I hear nerv right now", and reason 12 "the two memories differ or don't lock".

## Times

| What happens | Locked after, at most **[C]** |
|---|---|
| "sit has begun" arrives | 21 ms: 1 ms pass, 20 ms pump |
| nerv's message stays away, CAN pair cut | 0.32 s |
| computer hangs | 0.32 s |
| `U37` hangs or restarts | about 40 ms, 20 without the watchdog's part |
| supply gone | at once, the memories need it too |

**If 21 ms are too long for the sit:** a second path from the same pin, straight to the gate of B. To decide with the audit.

## Tests on the bench

Nod enabled and moving, motor side watched on a scope. **Each 100 times. Locked every time, both switches, within the times above.** Afterwards the nod must not come back without the buttons.

1. "sit has begun" arrives, also in a single message only.
2. nerv's message stays away. Then the same one repeated for ever: same sequence number, so stale.
3. CAN pair cut, shorted, one wire open. Bus kept busy by another device.
4. Computer hangs: loop stopped, whole system stopped, module without supply.
5. `U37`: endless loop, **endless loop with interrupts still running, endless loop inside an interrupt,** pin stuck high and low, reset held, clock stopped, watchdog reset over and over, blank chip.
6. One memory held at "free" by a wire: the other one locks, fault reported.
7. nerv restarts: new start number.
8. Robot and base: robot without CAN, base with a nerv message, `SEAT1` at every level from 0 to 3.3 V, changing while it runs.
9. On a computer first: the same rules in a model, every message lost, late, doubled or damaged, at every millisecond.

## Open

- nerv's yes to the two additions in `0x016`.
- **`HB_COUNT` comes through the same chip `U38` for ESTOP and nod.** Stuck: no counting, so locked.
- The chip does ESTOP, heartbeat and this. The rule is that a pass takes under 1 ms with everything in it. To measure.
