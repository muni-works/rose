# Panel board: plan

**Nothing is drawn, bought or measured.** A small board on the robot's upper back with the power button, light and sounder. It also runs the chest fan. Drawing starts when nerv has committed its side.

The stop button isn't on this board or its cable: see [`../stop-cable/PLAN.md`](../stop-cable/PLAN.md).

## Plug to nerv (J5, JST SM08B-GHS-TB, nerv's commit 51fb01c0)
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
| Power button | pulls nerv's wire down through 1k and a diode | sealed, gold contact, **type open** |
| Button cross-check | the output chip senses the contact itself, so a shorted cable wire can't imitate a press | diode, 100k, one input |
| Light, sounder | set by nerv through an output chip, address 0x20 | TCA6408A; PUI SMI-1027 |
| No contact with nerv | a timer resets the output chip after about 1 s, and an oscillator flashes red | SN74LVC1G123, SN74LVC1G132 (planned) |
| Fan | fan chip, address 0x2F; full speed after 4 s without messages, once nerv has turned that on | EMC2301 |
| Fan supply | own current limit, always on | TPS2553 |
| 3.3 V supply for the chips | a small regulator from the 5 V. nerv's bus runs at 3.3 V, and a chip on 5 V needs at least 3.5 V to read a high | **type open** |
| Two temperature sensors on 2-wire leads | measuring chip, address 0x48. A third input measures the sensors' supply, so its error cancels | TLA2024; 10k sensors, 1 % in resistance and curve, 10k 0.1 % pull-ups |
| Second light at the front | plug | open |

**Current:** nerv allows 250 mA running and 350 mA at start. Two Noctua NF-A4x20 5V PWM fans at 0.1 A each would need about 255 mA with light and sounder; nerv accepts 300 mA running for now, but its 5 V budget isn't proven. Two fans also need a two-fan chip and one limiter each.

## Light and sounder
| State | Light | Sound |
|---|---|---|
| Stopped | white, two short flashes every 2 s | none |
| Ready to arm | white, slow blink | none |
| Armed | green, steady | one beep |
| Press test due, from 3.5 hours | light unchanged | two beeps every 5 minutes |
| Sitting soon | yellow, blinking | slow beeps |
| Last 20 s before power is cut | red, fast blink | fast beeps |
| Fault | red, blink count gives the reason | three beeps |
| No contact with nerv | red, one short flash every 2 s | none |

Every state has its own pattern, so nobody has to tell colours apart. Brightness and look go to Cam as a picture.

**Next to the button:** "PRESSING THIS WHILE THE ROBOT RUNS CAN STOP IT AT ONCE. IT DROPS."

## Every single fault
| Fault | What happens |
|---|---|
| +5V open or shorted to ground | light, sounder and **fan off.** nerv treats it as "panel lost" |
| One GND open | not noticed, the other carries it |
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
- **The temperature sensors alone must be able to trigger the sit.** Provisional, from rose, until a real fan has been measured in the chest. **Keep them easy to change:** the plate's 65 and 70 C may still go down.

| Sensor | Arms down, warning | Controlled sit, 10 s later | Why |
|---|---|---|---|
| 1, air at the neck | 45 C | 48 C | gryp's tilt motor allows 50 C air. rose expects 38 to 40 C there in a 35 C room |
| 2, on the neck plate | 65 C | 70 C | the plate may reach 75 C |

- **A missing or shorted sensor counts as too hot.** The fan's speed signal stays the first warning, because the air sensor notices a dead fan late.
- **Why 10 s:** walking without a fan, the chest air takes roughly 2 to 7 minutes from 43 to 50 C. rose has checked the sum. With loaded RS02 arms held out it's about half a minute, and air near the hot rails could pass 50 C almost at once. So the 10 s must not be stretched.

## To be solved before walking without the support
- **No audible warning when head and panel are both gone.** Accepted for now, because the robot only walks with the overhead support and a person at the stop button.
- The head's speaker warning needs nogn, which isn't built yet.

## Needed before drawing
**From nerv**
- [x] Commit with J5: pins, plug part number, 5 V limiter (0.4 A), bus buffer
- [x] 300 mA running for two fans: accepted for now
- [ ] 0.53 V on BTN_PWR while pressed: checked against U50's sheet
- [ ] The firmware duties above in FIRMWARE.md. Still missing or different in 51fb01c0: panel lost must lower the arms after 2 s, not 5 s; fan lost means below half speed for 5 s; write all settings again after a gap and read them back; turn on the fan chip's watchdog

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
- [ ] Button type
- [ ] 3.3 V regulator. If it fails, panel and light go dark and nerv sees "panel lost"; the fan must still run at full speed
- [ ] Temperature sensor type, within 1 C with its lead and self-heating
- [ ] Plug heights with cables plugged in, against the 8 mm
- [ ] Limits of every chip against its sheet, and the two-fan chip's address if needed
