# The back panel is retired

**Cam, 2026-12-23: "Delete the front board and back panel".** Nobody works on it any more. Files and history stay, nothing here gets built or ordered. The panel's own supply in [`../panel-power/`](../panel-power/PLAN.md) goes with it.

**What it did, and where that goes on the first robot.** **Decided by audit on paper, 2026-12-23 (#277).** *nerv still has to say what fits.* rose has taken panel, trays and cable out of the chest.* No new board.

| | Does the first robot need it? | Simplest home |
|---|---|---|
| **Button, prepares a start** | **no** (audit) | none: the person looks, goes back, starts at the stop box |
| Button, switches the robot off | no. Was never programmed | as for the first runs anyway: lower it into the support, press stop, switch off the pack |
| Button, opens the service state | nerv decides | the start button on the stop box, held while switching on |
| **Light:** state, "you can press start now", fault codes | no, as a warning. **But the press test needs an answer:** the person holds stop until they're told that both contacts opened | the head's light and speaker. While the head is silent there's no start |
| **Sounder, tones for at least 5 s before the motors come on** | the warning yes, the tones no (audit) | the person at the box says it out loud and waits for an answer from everyone, with or without a head. The head's speaker is welcome on top |
| Sounder, other beeps | no | the head's speaker |
| **Sensor 1, air at the neck** | **yes.** It notices a blower that turns but moves no air | two wires to nerv |
| **Sensor 2, neck plate** | **yes,** hart's limits hang on it | two wires to nerv |

**Press test** (audit): nerv shows that it saw both contacts open, on a computer connected by cable or by an LED on nerv (none in its schematic so far). **The LED blinks in a set pattern,** a steady light could just be stuck. Read at the robot only with stop pressed and motors off. With a head, the head may say it; silence means no start.

**Sessions without a head** (audit): a "no head" plug with a mark on the head's port, no switch in the program. The port stays off, the plug counts for one start, and mark plus a head's signal is a fault. If commands come over a cable, its silence counts like a silent head. A weight stands in for the head.

- **Sensors:** Vishay NTCLE413E2103F102L, 10k, with 1 m of lead. 10k 0.1 % to the same voltage the measuring chip compares with, 100 nF at the input. Open or shorted counts as too hot. One JST GH plug with 4 pins would do for both. nerv recalculates the error, it was 0.9 and 1.3 °C here.
- **Falls away on nerv:** `J5`, `U56`, `U57`, the power button's circuit if nothing else uses it, "panel lost" and its limits.
- **The rule that replaces the warning** (nerv's words, with audit): if the robot sits down or goes quiet by itself, press stop and don't go near until the cause is found.
- **The blower stays,** straight on nerv's 5 V: [`../../body/power/BLOWER_TEST.md`](../../body/power/BLOWER_TEST.md).
