# Panel board: plan

**Nothing is drawn, bought or measured.** A small board on the robot's upper back with the power button, light and sounder. It also runs the chest fan. Drawing starts when nerv has committed its side.

The stop button isn't on this board or its cable: see [`../stop-cable/PLAN.md`](../stop-cable/PLAN.md).

## Plug to nerv (J5, JST SM08B-GHS-TB, nerv's commit 99c75334)
| Pin | Signal | Used here |
|---|---|---|
| 1 | +5V, limited by nerv to about 0.4 A | yes |
| 2, 5 | GND | yes |
| 3, 4 | SDA, SCL, nerv's pull-ups | yes, no pull-ups here |
| 6 | ARM_STAT | no |
| 7 | PANEL_INT | no. Next to the button wire, so its pulses could look like presses |
| 8 | BTN_PWR | yes |

## Parts, no firmware on the board
| Function | How | Part |
|---|---|---|
| Power button | pulls nerv's wire down through 1k and a diode | **C&K KSC4 with gold contacts (code LFG),** soldered to the board, see below |
| Button cross-check | the output chip senses the contact itself, so a shorted cable wire can't imitate a press | diode, 100k, one input |
| Light, sounder | set by nerv through an output chip, address 0x20 | TCA6408A; PUI SMI-1027 |
| No contact with nerv | a timer resets the output chip after about 1 s, and an oscillator flashes red | SN74LVC1G123, SN74LVC1G132 (planned) |
| Fan | fan chip, address 0x2F; full speed after 4 s without messages, once nerv has turned that on | EMC2301 |
| Fan supply | own current limit, always on | TPS2553 |
| 3.3 V supply for the chips | a small regulator from the 5 V. nerv's bus runs at 3.3 V, and a chip on 5 V needs at least 3.5 V to read a high | **TPS70933** behind a 68 ohm resistor, see below |
| Fan chip for two fans, if there are two | in place of the EMC2301, same address 0x2F | EMC2302-2 |
| Two temperature sensors on 2-wire leads | measuring chip, address 0x48. A third input measures the sensors' supply, so its error cancels | TLA2024; **Vishay NTCLE413E2103F102L,** 10k, 1 % in resistance and curve, 1 m lead; 10k 0.1 % pull-ups |
| Second light at the front | plug | open |

**Current from nerv's 5 V, calculated.** nerv's switch limits it to 0.36 to 0.52 A.

| State | Current |
|---|---|
| Two fans at full speed (NF-A4x20 5V PWM, 0.1 A each at most), all lights, sounder, chips | about 0.27 A. nerv plans for 0.3 A |
| One fan shorted, held by its limiter | up to 0.32 A |
| Both fans starting or stuck, both at their limiters | up to 0.37 A. **Not measured** |
| Capacitors charging when the 5 V arrives (99 uF, at most 109 uF; nerv allows 120 uF) | up to nerv's full limit, 0.52 A, for about 1.2 ms. At 0.36 A about 1.7 ms |

A second light at the front has to fit in the remaining 0.03 A. Two fans need a two-fan chip and one limiter each.

**Highest voltage on the 5 V.** If nerv's converter shorts, up to 5.61 V can reach the panel for some microseconds. nerv asks that every part takes 6 V.

| Part on the 5 V | Maker's limit |
|---|---|
| **Fan, NF-A4x20 5V PWM** | **5.5 V, highest operating voltage** ([Noctua](https://www.noctua.at/en/products/nf-a4x20-5v-pwm/specifications)). No absolute limit given. The lowest of all |
| Fan limiter TPS2553 | 7 V (TI) |
| Sounder SMI-1027-TW-5V-R | works from 4 to 7 V ([PUI](https://www.mouser.com/datasheet/2/334/SMI-1027-TW-5V-R-958809.pdf)) |
| 3.3 V regulator TPS70933 | 30 V, 32 V absolute ([TI](https://www.ti.com/lit/ds/symlink/tps709.pdf)) |

**55 uF at the panel's input (33 + 22) and 22 uF behind each fan limiter,** 99 uF in all, 109 uF at most; nerv allows 120 uF. The table was calculated for 56 + 22 + 22 uF, each 20 % low, which is less than these parts have when new. nerv confirms that its start-up copes with this and the 0.52 A: its converter delivers at least 1.04 A, 0.95 A is needed (calculated, nerv's bench test 21 measures it). The voltages below are calculated, not measured, with nerv's 5 V falling only 5 to 10 mV per us after the peak:

| | Fans on | Fans off |
|---|---|---|
| U56 at 85 mohm, reacting in 2 to 4 us | up to 5.37 V at the fan | up to 5.46 V |
| Worst assumed: 50 mohm, 4 us | up to 5.42 V | up to 5.49 V |

With all 100 uF at the input, the worst case would be 5.51 V for about 0.1 ms. Capacitors are counted 20 % low, so they must really keep 45 and 18 uF at 5 V. The other chips run on 3.3 V.

**The panel gets its 5 V later than nerv,** at least 18 ms and about 0.1 s. nerv doesn't count failed first readings as "panel lost".

## Part choices
From the makers' sheets, on paper. Nothing is bought or measured, and stock and prices aren't checked.

- **3.3 V: TPS70933 behind 68 ohm, 1 %, at least 0.75 W.** I found no small regulator that promises to stay under 150 mA when shorted (this one limits at 200 to 500 mA), so the resistor does it: 76 mA at 5.1 V, 0.39 W. At 5 mA the regulator still gets 4.16 V from a 4.5 V feed, at 10 mA 3.81 V. **So only the chips and sensors run on 3.3 V,** estimated under 5 mA. Lights and sounder run on 5 V. A regulator shorted through isn't stopped by the resistor.
- **Capacitors: KEMET T520, 10 V, 10 % types** ([sheet](https://content.kemet.com/datasheets/KEM_T2076_T52X-530.pdf)).
  - Input 33 + 22 uF, behind each fan limiter 22 uF: 99 uF in all, 109 uF at most. New, that keeps 49.5 and 19.8 uF, against 45 and 18 needed.
  - Height 1.2 mm for 33 uF (T520T336, 3528-12), about 1.8 mm for 22 uF (T520A226, 3216-18).
  - **Ageing:** the sheet allows 20 % less after 2000 h at full voltage and 85 or 105 C. That would leave 39.6 and 15.8 uF, too little. Here they see half the voltage and far less heat, but the loss there isn't stated.
- **Sensor: NTCLE413E2103F102L** ([sheet](https://www.vishay.com/docs/29078/ntcle413.pdf)): 0.51 C at 45 C, 0.58 C at 50 C, 0.85 C at 70 C, up to 105 C. Self-heating under 0.1 C with the sheet's 3 mW/K, which is only a guide value. With pull-ups and measuring chip about 0.8 C at 48 C, within the 1 C. At 70 C about 1.2 C.
- **Button: C&K KSC4, gold** ([sheet](https://www.tti.com/content/dam/ttiinc/manufacturers/c-k-components/products/pdfs/KSC_Series_Datasheet.pdf)): needs at least 0.1 mA and 20 mV, takes 10 mA. nerv's 10k pull-up gives about 0.28 mA. 5.2 mm high, IP67, -40 to 125 C. The silver version needs 1 mA and doesn't fit.
  - **The IP67 is only the switch.** rose seals the hole with a soft one-piece cap, its stem above the button, sunk slightly below the wall's outside. Air gap at rest, first guess 0.7 mm. A hard stop takes a strong push instead of the switch. No button screwed into the wall.
  - **Version: 4 N (3 to 5 N), KSC44x with 70SH actuator.** It clicks after 0.75 mm, 0.5 to 1.0 mm. Silver is KSC441; gold would be KSC443 with LFG. The maker says not every combination exists, so the exact number is open. The sheet gives neither the total travel nor the largest force it may take.
  - **Place:** at the end of the board, between the two M2.5 screws there, about 12 mm from each.
  - **Depth is tight.** If the 8 mm include the board, a 1.6 mm board leaves 1.2 mm for gap and stem, a 1.0 mm board 1.8 mm. The hard stop has to allow the gap plus at least 1.0 mm of travel.
  - **Flatter, if the depth isn't there: KSC2,** 3.5 mm high, same sheet and gold limits. The 3.5 N version (KSC241, 2.6 to 4.4 N) clicks after 0.3 to 0.7 mm. Even with a 1.6 mm board inside the 8 mm that leaves 2.9 mm. Decided by the coordinator: a flatter button before a thinner cap.
- **Fan chip EMC2301 or EMC2302-2** ([sheet](https://ww1.microchip.com/downloads/aemDocuments/documents/MSLD/ProductDocuments/DataSheets/EMC2301-2-3-5-Data-Sheet-DS20006532A.pdf)):
  - **4 V at most on its supply.** A regulator shorted through destroys it.
  - Without supply its bus pins draw at most 5 uA, so it doesn't pull nerv's bus down.
  - **The fan's speed signal must be pulled up to 3.3 V, never to 5 V:** without supply the chip only takes 3.6 V there.
  - The sheet doesn't say what its control output does without supply. To be measured with a real fan.

## Light and sounder
| State | Light | Sound |
|---|---|---|
| Stopped | white, two short flashes every 2 s | none |
| Ready to arm | white, slow blink | none |
| Armed | green, steady | one beep |
| Press test due, from 3.5 hours | light unchanged | two beeps every 5 minutes |
| Button held while running, under 3 s | yellow, steady | one beep per second |
| Held for 3 s: sitting down | yellow, blinking, as for "Sitting soon" | one longer beep, then slow beeps |
| Sitting soon | yellow, blinking | slow beeps |
| Last 20 s before power is cut | red, fast blink | fast beeps |
| Fault, or arming refused | red, **one long blink, then 1 to 6 short ones,** pause. The count gives the reason | three beeps |
| No contact with nerv | red, one short flash every 2 s | none |

**USB cable plugged into nerv:** no arming, and the reason must be clear (decided). The panel has no display, so every reason has a code. A printed label beside the light lists them in words. The head also gets the reason as a message and says it aloud, once its speaker works.

| Short blinks | On the label | What to do, also on the label | Reasons (nerv's list) |
|---|---|---|---|
| 1 | Stop button | Check the plug, release the button, do the press test. Still there: switch off, don't use the robot | press test missing or older than 4 hours, a contact open, plug loose (brief openings pile up), R188 shorted, foreign voltage, latch or backup timer test failed |
| 2 | USB cable plugged in | Unplug the USB cable | USB power seen |
| 3 | Battery | Switch off. Check the battery's charge and temperature before you charge it. Still there: don't use it | too high, too low, too cold, battery warning, breaker tripped, precharge failed |
| 4 | Brake | Switch off. Check the brake board's two plugs | board silent or unplugged, channel failed, limb diode shorted or open |
| 5 | Wiring or motor | Switch off. Don't use the robot until the fault is found | nerv's 5 V too low at the press test, frame reading, port tripped, neck, CAN timeout, motor or torc missing, current limits |
| 6 | Panel or cooling | Let it cool down. Check the fan | its 3.3 V, fan, too hot, temperature sensor |
| no light at all | Panel | Switch off. Check the panel's cable | no 5 V, or panel dead |
| one short flash every 2 s, no long blink | No contact with nerv | Switch off. Check the panel's cable | cable, or nerv not running |

**Switching off, accepted by the coordinator, not programmed:** hold the button for 3 s. The robot puts its feet side by side, sits down, switches the motors off, then the head shuts down. Letting go earlier cancels it. If it can't sit, it holds and calls for help. There's no hard cut after a longer hold; the stop button is there for that. nerv itself stays on until the pack is off. Printed next to the button, proposed: "HOLD 3 S TO SIT DOWN AND SWITCH OFF".

**A short press does nothing while running, with one exception in nerv's hardware:** if the pack side is above 51.8 V or the brake board reports a fault at that moment, any press stops the robot at once and it drops. **That doesn't meet the coordinator's rule** that a short press must never cut the power while motors are enabled. **The circuit change comes with the brake board, not now (coordinator).** Until then the exception is accepted only under the overhead support, and it must be closed before the robot walks without it. By nerv's calculation the voltage part hardly matters: at most 50.4 V where it's measured, against a limit of at least 51.18 V, also when the motors feed energy back. Only for 10 to 20 us after a sudden drop in current could it reach about 56 V (estimated). The brake board's fault is the only real case left.

Decided: these six codes and no display. The "what to do" texts are proposed. If a step doesn't help, the head's message names the exact reason.

**The long blink first** keeps the codes apart from "Stopped" (two short flashes) and "No contact" (one short flash) without having to see the colour. If several reasons apply, the panel shows the lowest number and the head gets all of them.

Every state has its own pattern, so nobody has to tell colours apart. Brightness and look go to Cam as a picture.

**Next to the button:** "PRESSING THIS WHILE THE ROBOT RUNS CAN STOP IT AT ONCE. IT DROPS." This text stays until the circuit change that comes with the brake board is drawn, signed by audit and tested.

## Every single fault
| Fault | What happens |
|---|---|
| +5V open or shorted to ground | light, sounder and **fan off.** nerv treats it as "panel lost" |
| One GND open | not noticed, the other carries it |
| 3.3 V regulator dead or its output shorted | light and sounder dark, no red flash. "Panel lost". The 68 ohm resistor ahead of it holds a shorted output to about 76 mA, so the fan keeps enough. Fan at full speed, if it does that with an open control wire |
| 3.3 V too low | nerv reads it on the measuring chip's third input: below 3.0 V counts as "panel lost". Too low for the bus: also "panel lost" |
| 3.3 V too high, at most the 5 V from nerv (regulator shorted through) | above 3.6 V counts as "panel lost", if nerv can still read it. On 5 V the chips may no longer understand nerv's bus: also "panel lost". The fan chip may be destroyed. **nerv's bus is safe:** the panel has no pull-ups, and nerv's buffer U57 works up to 5.5 V and survives 7 V, by TI's sheet |
| Regulator's input shorted to ground | behind the 68 ohm resistor: like a dead regulator, about 76 mA. Ahead of it: like +5V shorted |
| SDA or SCL open, or shorted to each other or to ground | nerv lets go of the panel. Red flash, fan at full speed |
| ARM_STAT or PANEL_INT open, or shorted to a neighbour | nothing |
| BTN_PWR open | can't arm |
| BTN_PWR shorted to ground, lasting or for 1 to 5 s | the latches may arm, but no port turns on: the panel doesn't report a pressed contact. While running it can stop the robot if arming is blocked at that moment |
| Button stuck | can't arm. The stop button is unaffected |
| Output chip dead | light wrong or dark. "Panel lost" |
| Fan chip dead, output open | fan at full speed, if the fan does that with an open control wire. "Panel lost" |
| Fan chip dead, output stuck low | fan slow or stopped. "Panel lost" |
| Fan shorted | its limiter holds it. Panel and button keep working |
| Fan blocked or unplugged | no speed signal. "Fan lost" |
| Temperature sensor open or shorted | impossible reading, treated as hot |
| Sounder or one colour dead | not noticed by nerv. All lights and a beep at every start, and the person checks |

**Sensor 1** hangs in the air stream just past the neck plate, close to the tilt motor. It touches no metal and stays at least 10 mm from the rails. It must be within 1 C. Calculated at 48 C: at most 0.84 C from the parts. Self-heating adds about 0.15 C at 3.3 V (assumed 1.5 mW/K), always toward too warm, the safe side. Sensor 2 at 70 C: at most 1.3 C.

## What nerv's firmware must do
Agreed with the coordinator. None of it is written yet.
- **Talk to the panel at least every 0.5 s.** After any gap, write all settings again and read them back. Turn on the fan chip's continuous watchdog.
- **Arming:** refused if the panel doesn't answer. Ports turn on only after a hold of 1 s and a release within 5 s, **and** fresh readings from the panel that show the contact pressed, then released. Never an old reading. If the panel can't be read, no port turns on.
- **Panel lost** (no answer for 2 s) **or fan lost** (below half its set speed for 5 s): arms down, no new movements, warning through the head. Controlled sit 10 s later.
- **Read the panel's 3.3 V** at every round: below 3.0 V or above 3.6 V counts as "panel lost" (proposed).
- **The temperature sensors alone must be able to trigger the sit.** Provisional, from rose, until a real fan has been measured in the chest. **Keep them easy to change:** the plate's 65 and 70 C may still go down.

| Sensor | Arms down, warning | Controlled sit, 10 s later | Why |
|---|---|---|---|
| 1, air at the neck | 45 C | 48 C | gryp's tilt motor allows 50 C air. rose expects 38 to 40 C there in a 35 C room |
| 2, on the neck plate, **counted 1.3 C too warm** | 65 C, a reading of 63.7 C | 70 C, a reading of 68.7 C | the plate may reach 75 C |

- **A missing or shorted sensor counts as too hot.** The fan's speed signal stays the first warning, because the air sensor notices a dead fan late.
- **Why 10 s:** walking without a fan, the chest air takes roughly 2 to 7 minutes from 43 to 50 C. rose has checked the sum. With loaded RS02 arms held out it's about half a minute, and air near the hot rails could pass 50 C almost at once. So the 10 s must not be stretched.

## To be solved before walking without the support
- **A short press stops the robot at once if the brake board reports a fault.** Circuit change together with the brake board, then audit's signature and a test.
- **No audible warning when head and panel are both gone.** Accepted for now, because the robot only walks with the overhead support and a person at the stop button.
- The head's speaker warning needs nogn, which isn't built yet.

## Needed before drawing
**From nerv**
- [x] Commit with J5: pins, plug part number, 5 V limiter (0.4 A), bus buffer
- [x] 0.3 A running and up to 0.37 A at start in nerv's 5 V budget. nerv measures it on the bench
- [ ] 0.53 V on BTN_PWR while pressed: checked against U50's sheet
- [x] The firmware duties above in FIRMWARE.md (99c75334)

**From rose**
- [ ] Outline, thickness and holes. Provisional: 60 x 30 mm, 8 mm in all, four M2.5 holes at 54 x 24. With the stop cable's board beside it, it moves 21 mm sideways, to y -53 to 7 and z 192 to 222. There it has 8 mm and 2 mm in reserve. Only 2 mm remain to the cable board's opening, so no plugs or wires on that side
- [ ] One fan or two, and which one
- [ ] From a real fan: current at start, and whether it runs at full speed with the control wire open
- [ ] Coordinates of both temperature sensors and their lead length
- [ ] Place and cable for the front light
- [x] Check of the 2 to 7 minutes and the half minute
- [x] Temperatures at which the sensors trigger, provisional

**From Cam**
- [ ] Which chest the mini gets
- [ ] Brightness and look of the light, from a picture

**Mine**
- [x] Button type: C&K KSC4 with gold contacts
- [ ] Exact button part number in gold, its total travel and largest force: not in the sheet
- [ ] Whether the 8 mm include the board, and the board's thickness (with rose)
- [x] Switching off: press and hold. A short press must never cut the power while motors are enabled (coordinator)
- [x] Hold time: 3 s, accepted. No forced-off after a longer hold
- [ ] Peak at J5 and at the fan with these capacitors, on the bench as the second step of nerv's test 15
- [x] Capacitor types and heights: KEMET T520, 33 + 22 uF and 2 x 22 uF, 10 %
- [ ] Their loss over the years at 5 V and chest temperature
- [x] nerv's yes to the long blink before each code: red, 1 s on, 1 to 6 short blinks, 2 s pause
- [x] 3.3 V regulator: TPS70933, held to 76 mA by 68 ohm
- [x] The fan chip's highest supply voltage, 4 V, and the bus when it has no supply: not pulled down
- [ ] Whether the fan chip pulls the fan's control wire down when it has no supply: the sheet doesn't say
- [x] Temperature sensor type: NTCLE413E2103F102L, about 0.8 C at 48 C
- [ ] Plug heights with cables plugged in, against the 8 mm
- [ ] Limits of every chip against its sheet, and the two-fan chip's address if needed
