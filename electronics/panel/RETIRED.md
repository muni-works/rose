# The back panel is retired

**Cam, 2026-12-23: "Delete the front board and back panel".** Nobody works on it any more. Files and history stay, nothing here gets built or ordered. The panel's own supply in [`../panel-power/`](../panel-power/PLAN.md) goes with it.

**What it did, and where that goes on the first robot.** *Proposed by kore, open until audit and nerv have answered. rose has taken panel, trays and cable out of the chest.* No new board.

| | Does the first robot need it? | Simplest home |
|---|---|---|
| **Button, prepares a start** | **audit decides.** It only made a person stand at the robot once and look before every start. It arms nothing, only the start button on the stop box does | none: the person looks, goes back, starts at the box |
| Button, switches the robot off | no. Was never programmed | as for the first runs anyway: lower it into the support, press stop, switch off the pack |
| Button, opens the service state | nerv decides | the start button on the stop box, held while switching on |
| **Light:** state, "you can press start now", fault codes | no, as a warning. **But the press test needs an answer:** the person holds stop until they're told that both contacts opened | the head's light and speaker. While the head is silent there's no start |
| **Sounder, tones for at least 5 s before the motors come on** | **audit decides,** it's the only warning for others in the room | the head's speaker. Or none: only the person at the box starts, and calls out first |
| Sounder, other beeps | no | the head's speaker |
| **Sensor 1, air at the neck** | **yes.** It notices a blower that turns but moves no air | two wires to nerv |
| **Sensor 2, neck plate** | **yes,** hart's limits hang on it | two wires to nerv |

**The first sessions have no head on the robot, so no speaker** (coordinator, 2026-12-23). *Proposed for those, audit decides:*
- **Warning before the motors come on:** the person at the stop box says it out loud and waits for an answer from everyone in the room, then starts. The tones stay needed: with a head they come from its speaker.
- **Press test:** an LED on nerv (*none found in its schematic so far, nerv is asked*) shows whether it saw both contacts open. A second person at the robot reads it out, motors off, stop pressed. A meter at the plug would only show that the contacts open, not that nerv notices.

- **Sensors:** Vishay NTCLE413E2103F102L, 10k, with 1 m of lead. 10k 0.1 % to the same voltage the measuring chip compares with, 100 nF at the input. Open or shorted counts as too hot. One JST GH plug with 4 pins would do for both. nerv recalculates the error, it was 0.9 and 1.3 °C here.
- **Falls away on nerv:** `J5`, `U56`, `U57`, the power button's circuit if nothing else uses it, "panel lost" and its limits.
- **The rule that replaces the warning** (nerv's words, with audit): if the robot sits down or goes quiet by itself, press stop and don't go near until the cause is found.
- **The blower stays,** straight on nerv's 5 V: [`../../body/power/BLOWER_TEST.md`](../../body/power/BLOWER_TEST.md).
