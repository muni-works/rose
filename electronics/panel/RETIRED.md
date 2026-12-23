# The back panel is retired

**Cam, 2026-12-23: "Delete the front board and back panel".** Nobody works on it any more. Files and history stay, nothing here gets built or ordered. The panel's own supply in [`../panel-power/`](../panel-power/PLAN.md) goes with it.

**What it did, and where that goes on the first robot.** **Decided by audit on paper, 2026-12-23 (#277).** nerv can do all of it, on paper, nothing drawn yet. rose has taken panel, trays and cable out of the chest. No new board.

| | Does the first robot need it? | Simplest home |
|---|---|---|
| **Button, prepares a start** | **no** (audit) | none: the person looks, goes back, starts at the stop box |
| Button, switches the robot off | no. Was never programmed | as for the first runs anyway: lower it into the support, press stop, switch off the pack |
| Button, opens the service state | yes (nerv) | the start button on the stop box, held while switching on, with stop pressed. Can't arm anything |
| **Light:** state, "you can press start now", fault codes | no, as a warning. **But the press test needs an answer:** the person holds stop until they're told that both contacts opened | the head's light and speaker. While the head is silent there's no start |
| **Sounder, tones for at least 5 s before the motors come on** | the warning yes, the tones no (audit) | the person at the box says it out loud and waits for an answer from everyone, with or without a head. The head's speaker is welcome on top |
| Sounder, other beeps | no | the head's speaker |
| **Sensor 1, air at the neck** | **yes.** It notices a blower that turns but moves no air | two wires to nerv |
| **Sensor 2, neck plate** | **yes,** hart's limits hang on it | two wires to nerv |

**Press test** (audit): nerv shows that it saw both contacts open, by an LED on nerv. A computer on a cable doesn't work, nerv refuses to arm with USB plugged in. **The LED blinks in a set pattern,** a steady light could just be stuck. *Proposed by nerv, audit is asked:* slow = both contacts seen open and the program is alive, quick = only one or a fault, dark or steady = never good. Read at the robot only with stop pressed and motors off. With a head, the head may say it; silence means no start.

**Sessions without a head** (audit): a "no head" plug with a mark on the head's port, no switch in the program. The port stays off, the plug counts for one start, and mark plus a head's signal is a fault. If commands come over a cable, its silence counts like a silent head. A weight stands in for the head.
- **The plug works in nerv's head port without a new part** (nerv): other resistor values on the two seat contacts keep the port off in hardware. It also has to hold the head's stop wire at ground through 2.2k, or nerv's backup timer switches the limbs off after about 60 s. Exact values come with nerv's drawing.
- nerv has no such setting yet, and something has to send the joint targets instead of the head.

**Time limit** (nerv): counted while running, then sit. After any restart nerv takes the time as used up, so the next start depends on the two temperatures alone. No clock needed.

- **Sensors:** Vishay NTCLE413E2103F102L, 10k, with 1 m of lead. 10k 0.1 % to the same voltage the measuring chip compares with, 100 nF at the input. Open or shorted counts as too hot. One JST GH plug with 4 pins for both, on one more ADS7128 (nerv). nerv's error by hand: at most about 0.8 °C too low at 48 °C, 1.0 at 60, the chip's part assumed. Mounting comes on top, so the plate keeps 1.3. Whether they get fitted is decided after the heated box (audit), plug and inputs are there either way.
- **Falls away on nerv:** `J5`, `U56`, `U57`, the power button's circuit if nothing else uses it, "panel lost" and its limits.
- **The rule that replaces the warning** (nerv's words, with audit): if the robot sits down or goes quiet by itself, press stop and don't go near until the cause is found.
- **The blower stays,** straight on nerv's 5 V: [`../../body/power/BLOWER_TEST.md`](../../body/power/BLOWER_TEST.md).
