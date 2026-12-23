# Panel board: plan

**Changed 2026-12-23 (coordinator): panel and one blower on nerv's own 5 V, no separate supply.** Reasons and conditions: [`SIMPLER.md`](SIMPLER.md). **The schematic and the text below still show two blowers and the separate supply over `J1`.** They change once nerv and the brake board's future are settled.

**Before each session with a robot:** [`../SERVICE_CHECKS.md`](../SERVICE_CHECKS.md).

**The schematic is drawn (2026-12-22): [`panel.loon`](panel.loon), with the gas block. No layout, no outline, nothing bought or measured. Do not order.** audit has passed it on paper (`d5fd042a`, changes in `5ddea861`), not for layout or ordering, and without the lands, the open plugs, light, sounder and button. nerv has compared the cable's pins. A small board on the robot's upper back with the power button, light and sounder. It also runs the two chest blowers. The layout waits for the chest and for rose's places.

The stop button isn't on this board or its cable: see [`../stop-cable/PLAN.md`](../stop-cable/PLAN.md).

**For the mini** (coordinator, through nerv, 2026-12-22): klik comes off, so **this is the only place with a power button.** Without this board nobody can arm the robot. It's built as planned here, with light and sounder, not a smaller version. nerv's `J5` and its pins stay as they are.

**Which nerv: the next version, the one with this panel's own converter** (coordinator, 2026-12-22). No nerv board has ever been made, so the first runs use that one, and the panel needs no second supply. "Today's nerv" or "today's board" below means the version drawn so far; it won't be used with this panel.

**Decided for the first mini (coordinator): two quiet 5 V blowers, Same Sky CBM-5015BF-035-293-22,** driven by this board, each with its own limiter. Planned with the maker's 0.14 A each. **They don't run on today's nerv.** nerv first needs a converter only for this board, see below. "Fan" below means one of these blowers.

## Plug to nerv (J5, JST SM08B-GHS-TB, nerv's commit 99c75334)
| Pin | Signal | Used here |
|---|---|---|
| 1 | +5V, limited by nerv to about 0.4 A | **no, left open.** The 5 V come from the panel supply over `J1`; the two are never joined |
| 2, 5 | GND | yes |
| 3, 4 | SDA, SCL | yes. 10k each to the panel's 3.3 V (`R47`, `R48`), for nerv's next board, which has none on this side of its transistors |
| 6 | ARM_STAT on today's nerv; **gas on the next nerv board** (on paper) | **today no, leave it open:** it's low while stopped, and the gas latch would read every stop as gas. Later yes, see "Gas" |
| 7 | PANEL_INT | no. Next to the button wire, so its pulses could look like presses |
| 8 | BTN_PWR | yes |

## Parts, no firmware on the board
| Function | How | Part |
|---|---|---|
| Power button | pulls nerv's wire down through 1k and a diode | **C&K KSC2 with gold contacts (code LFG),** soldered to the board, see below |
| Button cross-check | the output chip senses the contact itself, so a shorted cable wire can't imitate a press. **220k in series ahead of the chip's input,** so a chip without supply can't pull the button's wire down | diode, 220k pull-up to the panel's 3.3 V, 220k in series, one input |
| Light, sounder | set by nerv through an output chip, address 0x20 | **TCA6416A,** 16 ports (was TCA6408A with 8), see "Output chip"; PUI SMI-1027 |
| No contact with nerv | a timer resets the output chip after about 1 s, and an oscillator flashes red | SN74LVC1G123, SN74LVC1G132 (planned) |
| Fan | fan chip, address 0x2F; full speed after 4 s without messages, once nerv has turned that on | EMC2302-2 |
| Fan supply | own current limit per blower, on by itself. nerv can switch each one off through a spare output and a small transistor. The second starts about 1 s after the first | 2 x TPS2553 with 154k: 150 to 204 mA |
| Fan control wires | a small transistor per wire, gate on 3.3 V, chip on its source. **It must not invert:** the fan chip's steady high after 4 s has to reach the blower as high, or it would stop. Without 3.3 V the wire is open, and a pull-up to 5 V keeps it high (the blower takes 2.7 to 5.5 V as high). 1k in series in control and speed wires | open |
| 3.3 V supply for the chips | a small regulator from the 5 V. nerv's bus runs at 3.3 V, and a chip on 5 V needs at least 3.5 V to read a high | **TPS70933** behind a 68 ohm resistor, see below |
| Two temperature sensors on 2-wire leads | measuring chip, address 0x49. A third input measures the sensors' supply, so its error cancels. The fourth reads the gas wire, with nerv's next board | TLA2024; **Vishay NTCLE413E2103F102L,** 10k, 1 % in resistance and curve, 1 m lead; 10k 0.1 % pull-ups |
| Second light at the front | plug | open |

**Changed 2026-12-22 (coordinator):** the 5 V no longer come from nerv but from a finished module in its own metal tray, over their own cable. Cut-off and limiter sit in that tray too, not on this board. See `../panel-power/PLAN.md`. Where the text below speaks of nerv's converter or its limit, that plan counts.

**Current from nerv's 5 V, calculated.**

| State | Current |
|---|---|
| Both blowers at full speed (0.14 A each at most), all lights, sounder, chips | about 0.35 A |
| One blower shorted, held by its limiter, the other running | up to 0.41 A |
| Both blowers starting or stuck, both at their limiters | up to 0.48 A |
| Capacitors charging when the 5 V arrives (99 uF, at most 109 uF; nerv allows 120 uF) | up to nerv's full limit |

- **nerv's limit has to go up.** Today (R263 66.5k) it limits from 0.35 A up, so one shorted blower could take this whole board down. **Proposed to nerv: 44.2k, 0.53 to 0.66 A,** about 10 % above the highest 0.48 A. Accepted by the coordinator on paper, audit checks it. nerv: right by calculation, but **not with today's converter,** so R263 stays 66.5k on today's board and the two blowers can't run on it.
  - **What the limits include:** TI's lowest and highest values over temperature and between chips, plus 1 % for the resistors.
  - **What they don't include:** the 0.07 A for lights, sounder and chips is an estimate without a tolerance. It may grow to about 0.12 A before the two limits meet. To be added up from the sheets once the lights are chosen, then measured.
- **A second small 5 V converter on nerv, only for this board and its blowers. Decided by the coordinator, not drawn, not signed.** A short here then can't pull down the processor's 5 V. nerv plans to start it after the main 5 V. The stop contacts and the power button must not depend on it. **LM5164, at least 1.04 A, with its own overvoltage cut-off: confirmed by the coordinator.** That is 117 % above need for the quiet pair, and 17 % for the stronger one instead of the 20 % asked for.
- **The limits follow the blowers fitted:**

| | Quiet pair (decided) | Stronger pair (0.30 A each) |
|---|---|---|
| Limiter per blower on this board | 154k, 0.150 to 0.204 A | 73.2k, 0.32 to 0.41 A |
| This board, running / both limiters at work | 0.35 / 0.48 A | 0.67 / 0.89 A |
| Converter, with 20 % reserve | at least 0.58 A | at least 1.07 A |
| nerv's limit for this board (R263) | 44.2k, 0.53 to 0.66 A | 24.3k, 0.98 to 1.16 A, calculated, new |
| Works on the planned 1.04 A | yes | only with 17 % reserve and a second 5 V pin on J5 |

  - Changing to the stronger pair means changing R263 and both limiters together.
  - **A dead short in the cable** draws up to R263's highest value: 0.66 A with the quiet pair, within the converter's 1.04 A, or 1.16 A with the stronger one, which may be over it. This board loses its 5 V, nothing else does. nerv tests on the bench that the converter survives that and comes back.
  - **J5's single 5 V pin is enough for the quiet pair, not for the stronger one.** JST rates GH for 1.0 A per pin with AWG 26 wire (from distributors' data and search extracts, JST's own sheet refused the download). R263 at 24.3k lets up to 1.16 A through. A lower limit doesn't solve it: 28.7k stays under 1.0 A but may cut in at 0.83 A, below the 0.89 A needed. So the stronger pair needs a second 5 V pin.
  - **The new converter needs its own overvoltage cut-off,** like U58 on nerv's main 5 V (audit's condition; nerv plans it). Without one, a converter shorted through puts up to 58 V on this board, and from here it could reach nerv's 3.3 V over the bus wires.
  - **Wire for +5V and GND: AWG 26.** Thinner wire fits the plug, but I have no rating for it.
  - **Cold:** a distributor lists this plug for -25 to 85 C. Planned for -10 C until Cam says otherwise, so it fits. If it ever gets colder than -25 C, J4 and J5 need another plug.
- **A second light at the front** isn't in these sums.
- **Still to be redone for the new converter:** highest voltage and start-up below. nerv sends its figures.

**Highest voltage on the 5 V.** Asked of the new converter: **4.5 to 5.5 V at the blowers in lasting use,** and under 6 V in a fault, only briefly. More than 5.5 V for long is outside the blower's range. nerv plans 4.9 to 5.1 V in use and a cut-off at 5.30 to 5.48 V, so that fits. Peak and duration in a fault still have to be calculated for the new converter. The figures below are for today's converter: if it shorts, up to 5.61 V can reach the panel for some microseconds.

| Part on the 5 V | Maker's limit |
|---|---|
| **Blower CBM-5015BF-035-293-22** | **4.5 to 5.5 V, operating range** ([Same Sky](https://www.sameskydevices.com/product/resource/cbm-50bf.pdf)). No absolute limit given. The lowest of all |
| Fan limiter TPS2553 | 7 V (TI) |
| Sounder SMI-1027-TW-5V-R | works from 4 to 7 V ([PUI](https://www.mouser.com/datasheet/2/334/SMI-1027-TW-5V-R-958809.pdf)) |
| 3.3 V regulator TPS70933 | 30 V, 32 V absolute ([TI](https://www.ti.com/lit/ds/symlink/tps709.pdf)) |

**55 uF at the panel's input (33 + 22) and 22 uF behind each fan limiter,** 99 uF in all, 109 uF at most; nerv allows 120 uF. The table was calculated for 56 + 22 + 22 uF, each 20 % low, which is less than these parts have when new. nerv confirms that its start-up copes with this and the 0.52 A: its converter delivers at least 1.04 A, 0.95 A is needed. **To be redone with the higher limit.** The voltages below are calculated, not measured, with nerv's 5 V falling only 5 to 10 mV per us after the peak:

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
- **Button: C&K KSC2, gold** ([sheet](https://www.tti.com/content/dam/ttiinc/manufacturers/c-k-components/products/pdfs/KSC_Series_Datasheet.pdf)): needs at least 0.1 mA and 20 mV, takes 10 mA. nerv's 10k pull-up gives about 0.28 mA. 3.5 mm high, IP67, -40 to 125 C. The silver version needs 1 mA and doesn't fit.
  - **Version: 3.5 N (2.6 to 4.4 N), like KSC241.** It clicks after 0.3 to 0.7 mm. The maker says not every combination exists, so the exact number in gold is open. The sheet gives neither the total travel nor the largest force it may take.
  - **Depth, settled with rose:** the 8 mm from the wall's inside include the board, its parts and plugs, with 2 mm spare behind. With a 1.6 mm board that leaves 2.9 mm for gap and stem. 0.7 mm gap and at most 0.7 mm to the click need 1.4 mm. The board stays 1.6 mm, a thinner one bends more. The taller KSC4 (5.2 mm) would leave only 1.2 mm.
  - **The IP67 is only the switch.** rose seals the hole with a soft one-piece cap, recessed in the wall so that a bump can't reach the button. A finger or a pen can. A hard stop takes a strong push instead of the switch; its height stays open until the maker gives travel and force.
  - **Place:** at the end of the board, between the two M2.5 screws there, about 12 mm from each.
- **Fan chip EMC2302-2,** 26 kHz, inside the blower's 5 to 50 kHz ([sheet](https://ww1.microchip.com/downloads/aemDocuments/documents/MSLD/ProductDocuments/DataSheets/EMC2301-2-3-5-Data-Sheet-DS20006532A.pdf)):
  - **4 V at most on its supply.** A regulator shorted through destroys it.
  - Without supply its bus pins draw at most 5 uA, so it doesn't pull nerv's bus down.
  - **The fan's speed signal must be pulled up to 3.3 V, never to 5 V:** without supply the chip only takes 3.6 V there.
  - The sheet doesn't say what its control output does without supply. To be measured with a real fan.
- **What the blower's sheet doesn't say,** to be measured on a real one: highest running, start and blocked current, what it does with the control wire open and shorted to ground, and whether it restarts after its supply was off and on. This version doesn't restart by itself after a block.

## Output chip: 16 ports instead of 8
**Changed 2026-12-22, while the board is still on paper: TI TCA6416A instead of TCA6408A** ([sheet SCPS194F](https://www.ti.com/lit/ds/symlink/tca6416a.pdf)). With the gas latch the small one is full.

- **What a full chip would have cost:** no way to read the gas latch back, no own signals for a second light at the front, no fault wires from the two fan limiters, and a new board for anything found later.
- **First use of a free port: read the gas latch back.** nerv then sees at once whether it was set, and at every start whether it's stuck. A dead latch still only shows in the service check. How the latch's 5 V reaches the 3.3 V chip is open; two resistors more at most.
- **The price:** 24 pins instead of 16, a body of 7.8 x 4.4 mm. No additional part. It has the same kind of reset input, address 0x20 and two supply pins. All ports start as inputs, so nothing switches on by itself.
- nerv's firmware has to write two bytes instead of one; none of it exists yet.

## Light and sounder
| State | Light | Sound |
|---|---|---|
| Stopped | white, two short flashes every 2 s | none |
| Ready to prepare: stop pressed, nothing blocks a start | white, slow blink | none |
| **Prepared, waiting for the start** | blue, two long blinks (1 s on, 0.5 s off, 1 s on), then 2 s dark | one short and one long beep when the button is let go, then silent |
| **You can press start now** | blue, 2 s on, 0.3 s off | two quick beeps every 2 s, in the light's gap, until start is pressed |
| **Motors about to come on,** at least 5 s, more like 15 | blue, 0.8 s on, 0.2 s off | long tones in step with the light, 0.8 s on, 0.2 s off |
| Armed | green, steady | one beep |
| Press test due, from 3.5 hours | light unchanged | two beeps every 5 minutes |
| Button held while running, under 3 s | yellow, steady | one beep per second |
| Held for 3 s: sitting down | yellow, blinking, as for "Sitting soon" | one longer beep, then slow beeps |
| Sitting soon | yellow, blinking | slow beeps |
| **Pack switches off within a minute** (the pack announces it), until the last 20 s | red, slow blink | four quick beeps every 3 s (agreed with nerv) |
| Last 20 s before power is cut | red, fast blink | fast beeps |
| Fault, or arming refused | red, **one long blink, then 1 to 7 short ones,** pause. The count gives the reason | three beeps |
| No contact with nerv | red, one short flash every 2 s | none |
| Button held since power-up, under 10 s | white, steady | none |
| **Service state,** see below | white, on for 3 s, then two short gaps | two beeps at the start ("you can let go"), then two short beeps every 30 s |

**Starting: the robot's button prepares, only the start button on the stop box arms** (decided by the coordinator, 2026-12-22; order agreed with nerv; nothing is drawn or programmed). **audit signed the stop cable plan on paper at `413ee014`:** start order, press test, voltage levels and order of the wires. **Not covered:** nerv's circuit, the firmware, box, buttons, cable, clamp and plug fit, 48 V on the start wire, static, every bench test, and this panel's signs and label. Stop stays pressed while anyone is at the robot. nerv owns the rule, see [`../stop-cable/PLAN.md`](../stop-cable/PLAN.md).
1. **At the stop box:** press stop. While it's pressed, press start once and let go: that's the press test. Before and after that press the start wire must read near 0 V, and at least 4.2 V while start is pressed, otherwise the test has failed, code 1 (audit). **Leave stop pressed, and don't touch the cable's plug any more.** If somebody does: back to step 1. "Ready to prepare" shows that nothing blocks a start.
2. **At the robot:** hold the power button for 1 s, let go. "Prepared" appears. Nothing is armed.
3. **Walk out.** Look that nobody is near the robot.
4. **Release stop.** Nothing starts. nerv checks everything, about 3 s, then "You can press start now" appears.
5. **Hold start for 1 s and let go,** at most 2 minutes after step 2. The tones begin at once and run until the motor ports come on: at least 5 s, more like 12 to 15 s (nerv, estimated), because nerv tests during that time.

- **The start ends** if stop is pressed again after step 4, if the 2 minutes run out, if the head is lost, or if a test fails. It then begins again at step 1. The light shows whatever state nerv is in, with no extra sound unless it's a fault.
- **The light may face away from the person.** So "You can press start now" also has a sound, and the computer beside the stop box shows every step.
- **Pressing the robot's button without stop pressed** prepares nothing and shows code 1.
- **After "Prepared", pressing start while stop is still pressed** does nothing. If start still reads as pressed when stop is released, the start is blocked, code 1.
- **During the 30 s block after a stop** the panel shows "Stopped". The computer shows the seconds.
- **The tones are almost continuous,** so they can't be taken for the short beeps of "Sitting soon" or "Last 20 s". They end with the single beep of "Armed".
- **No tones heard: press stop.** nerv can't notice a dead sounder. So the tones must be clearly audible at the stop button, with the chest closed and the blowers at full speed. To be measured.
- **If the panel stops answering during the tones,** nerv ends the start and no port turns on. During the tones and when the ports turn on, the last good answer may be at most 0.5 s old (accepted by nerv), the same limit nerv now proposes for "panel lost".
- **A press of the power button while prepared or during the tones** ends the start, because somebody is then at the robot. nerv's firmware does it from the contact reading and stops both latches (accepted by nerv).
- **On the label here:** "TO START: 1. AT THE STOP BOX: PRESS STOP, THEN START ONCE. LEAVE STOP PRESSED. DON'T TOUCH THE CABLE'S PLUG. 2. HOLD THIS BUTTON 1 S, LET GO. 3. GO BACK TO THE STOP BOX, FOLLOW ITS LABEL." The stop box's own label is in the stop cable plan.

**USB cable plugged into nerv:** no arming, and the reason must be clear (decided). The panel has no display, so every reason has a code. A printed label beside the light lists them in words. The head also gets the reason as a message and says it aloud, once its speaker works.

| Short blinks | On the label | What to do, also on the label | Reasons (nerv's list) |
|---|---|---|---|
| 1 | Stop button | Press stop. Check the stop cable's plug at the support frame, then do the press test. Still there: switch off, don't use the robot | press test missing or older than 4 hours, a contact open, plug loose (brief openings pile up), R188 shorted, foreign voltage, latch or backup timer test failed |
| 2 | USB cable plugged in | Unplug the USB cable | USB power seen |
| 3 | Battery | Switch off. Check the battery's charge and temperature before you charge it. Still there: don't use it | too high, too low, too cold, battery warning, breaker tripped, precharge failed |
| 4 | Brake | **Robot cold? Leave it in a warm room for 3 hours, then start again.** Not cold, or same code when warm: don't use the robot. Switch off, unplug the battery, wait 10 minutes, have the brake board and its two plugs checked | capacitors too cold or worn (58 % on `BRK_STAT`, only before a start), board silent or unplugged, channel failed, limb diode shorted or open |
| 5 | Wiring or motor | Switch off. Don't use the robot. Have it checked, battery unplugged first | nerv's 5 V too low at the press test, frame reading, port tripped, neck, CAN timeout, motor or torc missing, current limits |
| 6 | Panel or cooling | Switch off, let it cool down. Nothing may cover the air openings. Still there: have the fan checked, battery unplugged first | its 3.3 V, fan, too hot, temperature sensor |
| 7 | Head | Writing a new system? Let it finish first. Otherwise look at the yellow light at the back of the head. **1 flash:** check the robot's battery. Robot in its support, press stop, switch off, unplug the battery, wait 10 minutes. Push the neck plug in firmly, plug the battery in, switch on, wait 1 minute. **Still 1 flash:** service. **2 or more:** service. **No light:** switch off and on once. Still there: service | head doesn't start; module has no power (wrong module or fault) |
| no light at all | Panel | Is the battery on? Then switch off, don't use the robot. Have the panel's cable checked, battery unplugged first | no 5 V, or panel dead |
| one short flash every 2 s, no long blink | No contact with nerv | Switch off, don't use the robot. Have the panel's cable checked, battery unplugged first | cable, or nerv not running |

**Switching off, accepted by the coordinator, not programmed:** hold the button for 3 s. The robot puts its feet side by side, sits down, switches the motors off, then the head shuts down. Letting go earlier cancels it. If it can't sit, it holds and calls for help. There's no hard cut after a longer hold; the stop button is there for that. nerv itself stays on until the pack is off. Text next to the button, proposed: "HOLD 3 S TO SIT DOWN AND SWITCH OFF". **Not on the panel before nerv's firmware can do it, or covered until then** (nerv, 2026-12-22).

**Until then, "switch off" means, everywhere on this panel and its label:** lower the robot into its support, press stop, then switch off the pack. In that order, because the stop button drops the robot. The label needs this text for the first runs.

**A short press while the motors are enabled must do nothing** (coordinator). nerv has drawn the circuit for it: then a press does nothing, even with a brake board fault or the pack above 51.8 V. **Drawn in nerv `6d532348`, signed by audit on paper (`11e4c4d8`), not tested.** It ignores a press only while both stop latches are armed. On the board as it was before, a press with a brake board fault stops the robot at once and it drops. So until the bench has shown it (nerv's test 30), the robot runs only under the overhead support and the warning stays on the panel.

**Rule for every text: nobody is sent to a plug or board inside the robot** (coordinator, 2026-12-22). "Switch off" alone doesn't make them safe. The person who checks them unplugs the battery, waits 10 minutes and measures first. The 10 minutes are brake's figure for the brake board. For nerv they're enough by nerv's sum (`VALUES.md`, `99fcb679`), as long as the motors of one limb hold at most about 6.5 mF, or 1.2 mF if that port's bleed resistor is open. The motors aren't measured yet. **Nobody relies on this label before both are measured on the bench: the 10 minutes on the finished robot, and the capacitance of each limb's motors** (coordinator). **The second board, with this panel's converter, needs its own bleed resistor** before the 10 minutes hold there. The user only touches the stop cable's plug at the frame (5 V, with stop pressed) and the USB cable (5 V). rose's condition for the rear hatch: the USB socket sits in its outer face or has a closed wall behind it, so nobody reaches inside. The neck plug in code 7 only after the battery is unplugged and 10 minutes have passed.

**Code 4 shares two things** (brake, nerv): cold or worn capacitors, which aren't a defect at first, and real faults. The computer and the head say "Brake cold or worn: no start". The 3 hours are provisional, for -10 C in a 20 C room (brake, rough guess, to be measured with the finished chest). Trying sooner does no harm, the board just refuses again.

**Code 4 never tells the user to touch the brake board's plugs** (brake, 2026-12-22). Switching off isn't enough: they stay live as long as the battery is plugged in. After that the capacitors hold dangerous voltage for about 4 minutes, and it takes over 5 minutes until they're below 5 V (calculated, not measured). Whoever checks the plugs first measures the brake bus: below 5 V.

Decided: these seven codes and no display (code 7: coordinator and nerv, 2026-12-22). **Seven is the limit:** nobody counts further, so anything new shares one of them. Code 7 covers two of nerv's messages, "Head doesn't start" and "Module has no power". **Code 7 sends the user to the head's own yellow light** (`D70`; nogn agreed to the text 2026-12-22, from circuit and models, not measured), because a head without a pack can't speak. By nogn's plan it flashes once while the head waits, for a loose plug, a pause or a low robot battery, and 2 to 5 times for faults that only service clears. **The neck plug is never pushed in with 48 V on it, and a user never opens the service cover** (coordinator, 2026-12-22). So the light has to be visible from outside: nogn plans a light guide, its place is open. **"Switch off" isn't enough here** (nerv, from the circuit, `99fcb679`): the neck plug stays live with stop pressed, after the 3 s hold, and with the pack switched off if the pack's own switch has failed. One stuck control line on nerv, `P5_EN`, also keeps it live. **1 minute is enough** (nogn): with a real fault all three starts are over after about half a minute. Only an unsteady 48 V keeps it at 1 flash for longer, and that's service too. Following the text doesn't use up a healthy head's three starts. The head's side of the plug is under 5 V within 3 s. **With one part failed (`Q3`), the head's own pack puts 7 to 11 V on the plug** while that pack is on: no metal across its pins. nogn proposes a second switch against it. The "what to do" texts are proposed. If a step doesn't help, the head's message names the exact reason.

**Service state, for writing a new system into the head** (nogn, nerv; coordinator agreed 2026-12-22; not programmed, not tested). A head that's being written sends no heartbeat, so nerv would restart it. Here nerv leaves it on. nerv owns the rule, see its `FIRMWARE.md` ("Service state").
- **Start:** motors off, robot on its support. Hold the power button while switching the pack on, until the two beeps. nerv reads the contact through this board: pressed in every fresh reading, from the first valid one until 10 s after power-up. **No panel, no service state.**
- **Letting go before 10 s:** a normal start. That press counts for nothing.
- **Any other hold** (switching off, arming) counts only after the button has been seen released once since power-up.
- **In it:** no arming, a 3 s hold does nothing, no silent-head warnings, blowers at full speed. Battery and heat faults still show their red code instead of the service light.
- **A stuck button** also starts it. The robot then doesn't move, which is the safe side.
- **End:** only by switching the pack off. It's never stored.
- **If nerv restarts during a write,** the service light doesn't come back. The panel shows code 7, although the write may still be running. So code 7 says to let a write finish first. nerv's next version keeps the head on for about 200 ms (nerv, on paper). If its restart takes longer, the head loses power, and somebody has to start again with the recovery button.
- **On the label, proposed:** "HOLD WHILE SWITCHING ON, 10 S: SERVICE, ROBOT CAN'T MOVE. TO END: SWITCH THE PACK OFF."

**The long blink first** keeps the codes apart from "Stopped" (two short flashes) and "No contact" (one short flash) without having to see the colour. If several reasons apply, the panel shows the lowest number and the head gets all of them.

Every state has its own pattern, so nobody has to tell colours apart. Brightness and look go to Cam as a picture.

**On the label too, for the first robot:** "ROOM UP TO 30 °C. IN A WARM ROOM IT MAY SIT DOWN FOR NOTHING."

**Next to the button:** "PRESSING THIS WHILE THE ROBOT RUNS CAN STOP IT AT ONCE. IT DROPS." This text stays until nerv's bench test 30 has passed. audit has signed the circuit on paper.

## When this board's 5 V is missing
| What | Without 5 V |
|---|---|
| Light | **dark.** The red "no contact" flash is dark too, it needs the 5 V |
| Sounder | **silent.** No "Sitting soon" beeps and no beeps in the last 20 s |
| Blowers | stop |
| Temperature sensors | no readings |
| Stop button | **works as before.** Its contacts have their own plug J4 and run on nerv's main 5 V |
| Power button | its wire hangs on nerv's 3.3 V, so holding it for 3 s still sits down and switches off. **Arming is refused,** because nerv can't check the contact |

- **While running:** nerv counts it as "panel lost" after 0.5 s (*proposed,* 2 s at most). Arms down, no new movements, and **the controlled sit starts right then, not 10 s later,** because the blowers are gone too (coordinator, 2026-12-22). Bench condition: cut the 5 V while walking under the support. This board can't warn, so **the warning has to come from the head.** Its speaker isn't built yet: until then the only sign is the dark light and the robot sitting down. So a person watches it, under the overhead support.
- **If the 5 V comes back:** the board starts with lights and sounder off, and the red flash runs until nerv has written all settings again. A sit that has started is finished anyway (nerv takes that into its firmware notes).
- **At start:** no light at all means "Is the battery on? Then switch off, don't use the robot", printed on the label.
- **Too low, not gone:** the 3.3 V reading below 3.0 V or a slow blower reports it.

**Can this board disturb the power button's wire?** Calculated, not measured:
- **Without 5 V, yes, as planned until now.** The output chip's inputs conduct into its own dead supply (TI's sheet allows a clamp current above VCCP). That could pull the wire to about 0.7 to 1.4 V. U50 may count anything from 0.84 to 1.16 V down as pressed. **220k in series fixes it:** the wire stays at about 2.7 V, even with the diode shorted, and U50 needs at most 1.87 V (TI, both at 3.0 V). audit accepted the resistor on paper, and suggested 220k instead of 100k for more room.
- **5 V too high or on the 3.3 V: no.** The diode blocks. If the diode is shorted as well, the wire rises by about 0.2 V.
- **What's left:** U50 and U55 leak through nerv's two 100k filter resistors. TI only promises 5 uA each, and by audit's sum about 4 uA would already be too much with a healthy panel. Real parts normally leak far less. If it happens, the button looks pressed and arming may fail. audit found no way for it to stop a running robot with both latches armed.
- **Bench:** measure at BTN_F and BTN_F2 on nerv too, not only on the wire. Panel plugged in without 5 V, hot and cold, button released and pressed: the wire must read released, then pressed (nerv's test 31).

## Every single fault
| Fault | What happens |
|---|---|
| +5V open or shorted to ground | light, sounder and **fan off.** nerv treats it as "panel lost". See above |
| One GND open | not noticed, the other carries it |
| 3.3 V regulator dead or its output shorted | light and sounder dark, no red flash. "Panel lost". The 68 ohm resistor ahead of it holds a shorted output to about 76 mA, so the fan keeps enough. Fan at full speed, if it does that with an open control wire |
| 3.3 V too low | nerv reads it on the measuring chip's third input: below 3.0 V counts as "panel lost". Too low for the bus: also "panel lost" |
| 3.3 V too high, at most the 5 V from nerv (regulator shorted through) | above 3.6 V counts as "panel lost", if nerv can still read it. On 5 V the chips may no longer understand nerv's bus: also "panel lost". The fan chip may be destroyed. **nerv's bus is safe:** the panel has no pull-ups, and nerv's buffer U57 works up to 5.5 V and survives 7 V, by TI's sheet |
| Regulator's input shorted to ground | behind the 68 ohm resistor: like a dead regulator, about 76 mA. Ahead of it: like +5V shorted |
| SDA or SCL open, or shorted to each other or to ground | nerv lets go of the panel. Red flash, fan at full speed |
| ARM_STAT or PANEL_INT open, or shorted to a neighbour | nothing |
| BTN_PWR open | can't arm |
| BTN_PWR shorted to ground, lasting or for 1 to 5 s | on nerv's circuit as drawn so far, the latches may arm, but no port turns on: the panel doesn't report a pressed contact. While running it can stop the robot if arming is blocked at that moment |
| Button stuck | can't arm. The stop button is unaffected |
| Output chip dead | light wrong or dark. "Panel lost" |
| Fan chip dead, output open | fan at full speed, if the fan does that with an open control wire. "Panel lost" |
| Fan chip dead, output stuck low | fan slow or stopped. "Panel lost" |
| Blower or its plug shorted | its limiter holds it at 0.15 to 0.20 A. The other blower, light, sounder and button keep working, **once the panel has its own converter and nerv's limit is raised** (audit agrees, on paper). About 1 W in the limiter: it switches itself off and on from heat. nerv switches this blower off for good after its three tries. The limiter stays away from the measuring chip |
| Blower's return wire broken | it stops: "fan lost". 1k in its control and speed wires keeps the current through them at 5 mA or less (audit agrees, on paper) |
| Blower's control wire open | full speed, **if the blower does that. To be measured** |
| Blower's control wire shorted to ground | assume it stops: "fan lost". The coordinator's "no signal means full speed" isn't met for this short |
| Blower blocked or unplugged | no speed signal. "Fan lost", nerv tries to restart it |
| Temperature sensor open or shorted | impossible reading, treated as hot |
| Sounder or one colour dead | not noticed by nerv. All lights and a beep at every start, and the person checks |

**Sensor 1** hangs in the air stream just past the neck plate, close to the tilt motor. It touches no metal and stays at least 10 mm from the rails. It must be within 1 C. Calculated at 48 C: at most 0.84 C from the parts. Self-heating adds about 0.15 C at 3.3 V (assumed 1.5 mW/K), always toward too warm, the safe side. Sensor 2 at 70 C: at most 1.3 C, less at its 60 C.

## What nerv reads and writes
**From `panel.loon`, for nerv's firmware.** Bus addresses: output chip 0x20, fan chip 0x2F, measuring chip **0x49** (0x48 is nerv's own `U42` on the same bus). nerv has compared all eight pins of the cable (`68950c20`): they match.

| Port | Meaning | Port | Meaning |
|---|---|---|---|
| P00 | button contact, low = pressed | P10 | gas latch, high = set |
| P01, P02, P03 | red, green, blue, high = on | P11 | blower A's limiter, low = fault |
| P04 | sounder, high = on | P12 | blower B's limiter, low = fault |
| P05 | blower A, high = **off** | P13, P14 | which board, see below |
| P06 | blower B, high = **off** | P15 | gas, second half: **low** = gas, otherwise always high |
| P07 | gas, first half: **high** = gas | P16, P17 | free, make them outputs at low |

**Gas needs both: P07 high and P15 low.** The output chip's registers start as 1, so a program that sets directions before values, or one wrong write, would have locked the blowers off until the pack is unplugged (found by nerv). No extra part.
- **Set:** P07 high, wait 5 ms, P15 low, read P10. **Afterwards and always otherwise:** P15 high, P07 low.
- **At every start and after every reset: P07 low first, then all other values,** read them back, then the directions (audit). Otherwise P15 low could meet a P07 that is still high from the start.
- **P15 is never a "free port" again.** P05 and P06 also start as 1, that's "blower off".

**Which board** (nerv asked that a missing strap reads as neither):

| P13 | P14 | |
|---|---|---|
| low | high | gas block fitted |
| high | low | no gas block |
| high | high | **neither: no arming** (resistor missing or broken) |
| low | low | **neither: no arming** |

**Measuring chip:** input 0 sensor 1, input 1 sensor 2, input 2 the 3.3 V, input 3 depends on the board:

| Input 3 | With gas block (half the gas wire) | Without (half the 5 V) |
|---|---|---|
| healthy | 0.7 to 0.9 V | 2.3 to 2.7 V |
| **5 V too high,** for 1 s | above 0.92 and below 2.0 V | above 2.78 V |
| gas | 0 to 0.1 V | never |
| broken | 2.0 V and more: wire open, no arming | below 2.25 V: 5 V too low |

Without the gas block one resistor (`R42`) does that. It lets nerv see the first robot's 5 V drift before the supply cuts off.

**After "no contact" the output chip is reset:** all ports are inputs again, light and sounder off, blowers on. nerv has to write everything anew. **The first message after such a pause only wakes the output chip and gets no answer** (audit). nerv repeats it once; that alone isn't "panel lost". **The timer runs on every falling edge of the clock wire, and nerv's own chips sit on the same bus.** So it notices a dead nerv or a dead bus, **not a nerv whose panel program is stuck.** **nerv covers that** (its rule, 2026-12-22, on paper): its control loop watches the age of the last complete panel round. Older than 0.5 s is "panel lost", and the robot sits. No restart, because that would take the power from the legs. During that sit:
- light, sounder and blower switches stay as last written;
- **the blowers keep their last speed at worst.** The fan chip's own watchdog should bring them to full speed after about 4 s: in continuous mode, access to its own registers resets it (DS20006532A, 4.11.2). The same section also says it restarts "upon completion of SMBus activity", which could mean any chip's traffic, and that goes on here. **Bench: stop writing to the fan chip, keep the bus busy, both blowers have to reach full speed;**
- gas still stops the blowers, over wire 6.

**Enough for audit, on paper** (`2a726160`). If the bench shows that the blowers don't reach full speed, it gets written down here and blocks nothing.

## Where the grounds meet
**This is the only place for it.** The panel's supply is isolated: battery ground `GND48` on one side, the panel's ground `GND5` on the other.

- **In the robot they're joined once: on nerv, through pins 2 and 5 of the panel cable `J5`.** The signals between nerv and the panel need that.
- **On the supply board they aren't joined,** only by `R14` (1 Mohm) and `C10` (1 nF). The rule there means that board and both trays, not the whole robot.
- **Why no second joint:** the panel's current then has only one way back, to its own supply. With a second one, part of it would flow through nerv and the signal wires' ground.
- **So the 5 V side isn't separated from the battery for anyone who touches it.** Don't count on the module's isolation for that.
- Both ground pins of `J5` open: nerv can't read the panel, "panel lost", the robot sits.

## Gas: the blowers stop and stay off
**Decided by the coordinator, 2026-12-22. Drawn, never built.**

**Gas goes before "no contact means full speed".** Blowing during a cell event drives hot gas through the chest and out at a person's height, which is what the whole gas design is there to prevent. Overheating from stopped blowers is slow and the thermal cuts catch it. Gas is fast and nothing else catches it.

- **It latches.** The blowers don't come back because nerv went quiet or the signal cleared. Only a person switching the pack off and on restarts them.
- **The session is over:** the robot sits and powers down. It doesn't carry on with the blowers off.
- **Only for a robot with a cell in the head.** Without one these parts stay off the board and the blowers work as before. **This is no reason to fit a cell.**
- **Price of a false signal: a stopped robot and a service call.** A seat wire chafed to ground is enough for that. Accepted.

**Why the existing switch-off isn't enough:** if nerv falls silent for about 1 s, the output chip resets and both blowers get their supply back. The latch doesn't hang on that chip or its reset.

**Two ways set it:** nerv's program through the output chip, and **nerv's own gas latch directly over wire 6 of the cable, without any program.** The second works with nerv hung or silent. The coordinator calls it the right fix.

**It needs nerv's next board.** On today's nerv wire 6 carries something else and stays unconnected here. **So: no cell in a head on a robot with today's nerv** (decided by the coordinator, 2026-12-22).

**Circuit, 20 small parts. Audit has passed it on paper (`f5b9a7c1`). Drawn in `panel.loon`; the pins still have to be checked.** All of it runs on the panel's 5 V, so it works with the 3.3 V gone:

| Part | Count |
|---|---:|
| Flip-flop SN74LVC1G74 and its capacitor. `D` to 5 V, `CLK` to ground: they may not float, and a stray clock edge then sets "gas" | 2 |
| Reset chip TLV809K33 and its capacitor: "no gas" at power-up | 2 |
| Double transistor at the set input: one half for nerv's program, one for the wire | 1 |
| Gate of the program's half: series resistor, capacitor against short pulses, the resistor to ground (chip reset or dead = not set) is always fitted | 2 |
| Pull-up at the set input, 4.7k at most | 1 |
| Double transistor: pulls the enable of both fan limiters down, beside nerv's own two | 1 |
| Wire 6: 20k pull-up to 5 V, filter 120k and 0.47 uF, comparator TLV1701 with its capacitor, two resistors for its limit, pull-up at its output | 8 |
| To the measuring chip, to the output chip and the strap: one resistor each | 3 |

### Why the gas block has 20 parts
**None of them is a spare. All or nothing: never leave one out.** It grew from 14 to 20 because of these findings:

| Part in `panel.loon` | What it's for | Whose finding |
|---|---|---|
| `U301`, `C301` | the latch: blowers stay off when nerv falls silent or the signal goes away | coordinator: "no contact" would have switched them back on |
| `U301` pins 1 and 2 to ground and 5 V | no floating inputs; a stray edge sets "gas", never clears it | audit |
| `U302`, `C302` | clears the latch at power-up, hard edge, longer than the filter | audit: a resistor and capacitor were too slow for the flip-flop and could end before the filter |
| `R301` | latch input high, at most 4.7k | audit: edge |
| `Q301` first half, `R302`, `C303` (and `R5`, always fitted) | nerv's program sets it; short pulses and a dead chip don't. Source on P15, so it takes two ports | first design; two ports: nerv |
| `Q301` second half, `R307` | makes the comparator's slow edge fast | TI's limit of 5 ns per volt, found while checking audit's points |
| `Q302` | pulls both blowers' enable pins down, beside nerv's own transistor | first design: must work without the output chip |
| `R303` | wire 6 to 5 V, not 3.3 V | audit: a dead 3.3 V looked like gas |
| `R304`, `C304` | gas counts after 27 to 67 ms | nerv and audit: short pulses, plugging in |
| `U303`, `C305`, `R305`, `R306` | reads the wire's 1.6 V level safely | nerv and audit: healthy is only about 1.6 V, a transistor alone would depend on temperature |
| `R310` (and `R41`, always fitted) | nerv sees a broken wire and doesn't arm | audit |
| `R308` (and `R6`, always fitted) | nerv sees whether the latch is set or stuck | coordinator, with the bigger output chip |
| `R309` | tells nerv that the block is fitted | drawing: the same input means something different without the block |

**It takes one output, and that would have been the last one.** Counted from this plan, the TCA6408A then has all 8 in use: three colours, sounder, contact, two blowers, gas. So the board gets the next size up, see "Output chip" below.

**What it doesn't close:**

| Case | |
|---|---|
| **HIDDEN: latch dead or never set** | nerv's own switch-off still stops the blowers as long as nerv talks. Both have to fail. **Service check "gas latch"** in [`../SERVICE_CHECKS.md`](../SERVICE_CHECKS.md), step by step |
| **nerv falls silent before its program has passed the gas on** | wire 6 sets the latch, on nerv's next board. **Open on today's** |
| Wire 6 broken | **now visible:** nerv sees it and doesn't arm. The blowers keep running. The latch's own parts still need the service check |
| Wire 6 touching ground | looks like gas: blowers off for good, the robot stops. Shows itself |
| nerv without its 3.3 V, and gas at the same time | no signal. **Stays a gap,** two faults |
| The panel without its 3.3 V, and gas | the wire still sets the latch |
| 5 V gone and back with the pack still on | the latch starts at "no gas". nerv sets it again in its next round, at most 0.5 s |
| Latch stuck at "gas" | blowers off. nerv sees both speeds at 0, the robot sits |

**Wire 6** (nerv `3a56d8b3` and `5d59b774`, audit's proposal for the pull-up): 20k to 5 V here, 10k to ground on nerv. nerv has agreed (`070e4b47`): its end is a 30 V transistor of its own, with nothing else on the pin, so up to 6.2 V in a fault is fine there. **This is the only version;** the one with a pull-up to 3.3 V is dropped. By hand, with 4.5 to 5.5 V and 1 % resistors:

| On the wire | The measuring chip sees half | Meaning |
|---|---|---|
| 1.4 to 1.8 V | 0.7 to 0.9 V | healthy, no gas. Also when nerv has no supply |
| 0 to 0.2 V | 0 to 0.1 V | **gas,** straight from nerv's circuit. nerv keeps no memory for it, this latch does |
| 4.1 to 5 V | 2.0 to 2.5 V | **wire broken:** no arming, blowers keep running |

- **Why 5 V and not 3.3 V:** with the pull-up on 3.3 V a dead 3.3 V regulator would have looked like gas and locked the blowers off (found by audit). Now it doesn't, and the wire still works then.
- **The comparator's limit is 16 % of the same 5 V, about 0.8 V.** At least 0.7 V stay free up to healthy.
- **Filter: gas counts after 27 to 67 ms,** wanted are 20 to 80. By hand with the capacitor 10 % off, another 15 % over temperature and 5 % for bias and age.
- **The panel's own start:** the wire looks like gas for at most 55 ms. The reset chip holds "no gas" for at least 120 ms (its sheet gives that at 25 °C only).
- **A dip in the 5 V doesn't clear the latch** as long as they stay above 3 V: the reset chip's limit is 2.87 to 2.99 V. Deeper: see the table above.
- **A dip doesn't look like gas either.** The filter's capacitor goes to ground, and the limit moves with the 5 V. Calculated for dips of 1 ms to 1 s and worst parts, the input stays above the limit by at least 0.39 V at 4 V, 0.07 V at 3 V and 0.03 V at 2.87 V. That's thin at the bottom; multisim or the bench has to confirm it.
- **Gas still there when the reset ends sets the latch.** A short pulse during the reset is lost; nerv repeats after 0.5 s.
- **No extra hysteresis:** the latch remembers the first low, so chatter can only set it, never clear it. Audit agrees.
- **A dead comparator that lets go of its output looks like gas:** blowers off, visible.
- **With today's nerv** the wire's eight parts stay off, pin 6 stays unconnected and the comparator's transistor is held off. The next nerv has two pins with fixed levels that tell the program which board it is: today's board, no check of the wire; unknown board, no arming.

**Edges at the flip-flop:** TI allows 5 ns per volt at 5 V.
- Clear: the reset chip drives it hard both ways. That's why it isn't an open-drain type.
- Set by the program, falling: fast if P07 goes high 5 ms before P15 goes low. The other way round its 10k and 100 nF make the edge slow; it still only sets, never clears.
- Set by the wire, falling: through the transistor, fast. The comparator alone would be too slow, about 50 ns per volt.
- **Set, rising again, is slower than allowed,** through the pull-up. At that moment the latch is set already, so a slip could only set it again. Audit agrees, with a pull-up of 4.7k or less and a short trace.

**Voltage:** the supply gives at most 5.15 V in lasting use and cuts off by itself at 5.29 to 5.49 V, see "5 V too high" in [`../panel-power/PLAN.md`](../panel-power/PLAN.md). So flip-flop and blowers, both specified to 5.5 V, stay within their range in lasting use. For under 0.2 ms a fault may bring up to 6.2 V; the flip-flop and the reset chip take 6.5 V. The comparator takes 36 V.
- **The old gap between 5.5 and 5.8 V is closed** as long as one of the supply's two cut-offs works.
- **nerv's reading is the second pair of eyes,** after 1 s: "5 V too high", sit, no new start. A badly corroded plug (1.6 kohm or more) reads the same on boards with the gas block, so its message names both causes.
- **The end doesn't hang on nerv:** it can't switch this supply off, the supply does it itself.

**Reading the latch back doesn't show a dead double transistor at the two enables.** Only the service check does, because a person looks at the blowers there.

**Light and sound, proposed:** red and blue in turn, 0.25 s each. Three tones of 0.5 s, 1.5 s pause, repeated until the power is gone. No other state alternates two colours. hart agrees.

**Label and manual: hart's draft, NOT APPROVED, NOT TO BE PRINTED ON ANYTHING.** A trained person would have to confirm it, and only Cam decides whether anyone is asked. Only for a robot with a cell in the head.

> GAS: don't touch the robot. Everybody out. Call the fire service.

The longer text for the manual is in hart's `battery/HEAD_LFP.md` (rose#221). **It says not to touch the pack switch either.** The latch is cleared later by the service, not by the person who was there. The same goes for a false signal, because nobody can tell.

**With the blowers off the chest warms up.** The pack then switches itself off as with dead blowers (hart).

## What nerv's firmware must do
Agreed with the coordinator. None of it is written yet.
- **Talk to the panel at least every 0.5 s.** After any gap, write all settings again and read them back. Turn on the fan chip's continuous watchdog.
- **Arming:** the press must last at least 0.4 s with nerv's new circuit. A shorter one may arm only one latch, and then nothing moves. The 1 s below covers that. For the manual: "hold for 1 s, then let go". Refused if the panel doesn't answer. **This only prepares the start.** Only the start button on the stop box arms, see "Starting" above. The 0.4 s and the latches are nerv's circuit as drawn before that decision. In nerv's next version this button has no connection to the latches any more (on paper, not covered by audit's signature). It takes a hold of 1 s and a release within 5 s, **and** fresh readings from the panel that show the contact pressed, then released. Never an old reading. If the panel can't be read, no port turns on.
- **No power to the legs until both blowers report speed** (asked for by rose, confirmed by nerv, not programmed). Both run at half their set speed or more for 5 s, then nerv changes the speed once and both readings have to follow. One missing: no arming, and the blower is named. With nerv dead from the start the legs get no power anyway (nerv, read from the circuit; doesn't cover a shorted port transistor).
- **A blower that turns but moves no air isn't noticed by its speed.** A blocked one turns about as fast as a healthy one, maybe a little faster; not measured. **Only heat shows it:** sensor 1 in the air stream (45 C arms down, 48 C sit), sensor 2 on the neck plate (55 and 60 C), and last the pack's own cut-off. If only one of the two is blocked, that may take long or never happen, and then the chest is still cool enough by these limits. Before each session a person feels for air at the outlet (`PRE_SESSION.md`). **Bench, one of the first tests once there are blowers** (coordinator): block one inlet, then both, and note speed, current and how long the sensors take. It shows whether the sensors are any use for this. The blowers aren't bought, that's Cam's decision
- **Panel lost** (no answer for 2 s): arms down, no new movements, warning through the head, **controlled sit right away** (coordinator, 2026-12-22).
- **Fan lost** (below half its set speed for 5 s): arms down, no new movements, warning through the head. Controlled sit 10 s later.
- **A blower without a speed signal:** the other one goes to full speed at once. After the 5 s, during the 10 s before the sit, nerv switches the lost one off for 1 s and on for 2 s, three times at most (accepted). If it runs again, the sit is cancelled. If not, that blower stays off until the next start, sit and report it.
- **Gas reported by the head: both blowers off, and they stay off** (decided by the coordinator, 2026-12-22). See "Gas" below. nerv sets the gas latch **and** switches both supplies off, and repeats that in every round. Two rules above don't apply then: no full speed when the head is silent, and no attempts to restart a lost blower.
- **Full speed when the head is silent:** this board can't notice that, nerv has to command it.
- **Read the panel's 3.3 V** at every round: below 3.0 V or above 3.6 V counts as "panel lost" (proposed).
- **The temperature sensors alone must be able to trigger the sit.** Sensor 1 is provisional, from rose, until a real fan has been measured in the chest. **Sensor 2 is hart's** (2026-12-22, `battery/HEAD_LFP.md`; it was 65 and 70 C) and stays with the plate, even if hart's module moves away. rose expects 45 to 55 C there while walking, so the warning can come on a hot day. Keep all of them easy to change.

| Sensor | Arms down, warning | Controlled sit, 10 s later | Why |
|---|---|---|---|
| 1, air at the neck | 45 C | 48 C | gryp's tilt motor allows 50 C air. rose expects 38 to 40 C there in a 35 C room |
| 2, on the neck plate, **counted 1.3 C too warm** | 55 C for 1 minute, a reading of 53.7 C | 60 C, a reading of 58.7 C | **hart's limits,** measured at the plate; the robot has to be down before 65 C. **First robot: only in rooms up to 30 C** (rose, hart). rose guesses 45 to 55 C at the plate in a normal room and 50 to 60 at 35 C, so **there's no margin yet and false warnings are possible.** The heated-box test decides. The sensor stays on the plate even if the supply's module moves away: this board measures and nerv reads it. That works with the head silent too, so it stays here (nerv) |

- **A missing or shorted sensor counts as too hot.** The fan's speed signal stays the first warning, because the air sensor notices a dead fan late.
- **Why 10 s:** walking without a fan, the chest air takes roughly 2 to 7 minutes from 43 to 50 C. rose has checked the sum. With loaded RS02 arms held out it's about half a minute, and air near the hot rails could pass 50 C almost at once. So the 10 s must not be stretched.

## To be solved before walking without the support
- **The new power button circuit on nerv,** so that a press can't stop the robot while the motors are enabled (signed on paper, `11e4c4d8`): shown on the bench, test 30.
- **No audible warning when head and panel are both gone.** Accepted for now, because the robot only walks with the overhead support and a person at the stop button.
- The head's speaker warning needs nogn, which isn't built yet.

## Needed before drawing, now before layout
**From nerv**
- [x] Commit with J5: pins, plug part number, 5 V limiter (0.4 A), bus buffer
- [x] 0.3 A running and up to 0.37 A at start in nerv's 5 V budget. nerv measures it on the bench
- [ ] 0.53 V on BTN_PWR while pressed: checked against U50's sheet
- [x] The firmware duties above in FIRMWARE.md (99c75334)

- [ ] R263 for this board's limit: 44.2k with the quiet pair, 24.3k only with the stronger one. Start-up checked again
- [x] Second converter only for this board (coordinator)
- [x] Its size: LM5164, at least 1.04 A, own cut-off (coordinator)
- [ ] Converter drawn, with highest voltage in use and in a fault, current limit and start-up order

**The second board, with this panel's 5 V converter** (moved off nerv, not drawn)
- [ ] Bleed resistor on its 48 V side, proposed: two of 220k side by side, so one open one doesn't matter. Then the 10 minutes on the label hold there too
- [ ] `U56`, the limit for this panel: the TPS2553**-1**, proposed. A shorted panel cable then switches it off after about 7.5 ms, until the pack is off and on again. The plain type gets hot, up to about 3.3 W beside nerv, and tries again and again. nerv can't switch it off there. Charging this board's capacitors takes about 1 ms, so a normal start shouldn't trip it: to be tested, cold too

**From the fan chip's sheet**
- [x] What the EMC2302 does if nerv never talks to it: a 4 s watchdog runs by itself after power-up, then full speed (DS20006532A, 4.11.1, read by nerv). Writing a speed ends that one for good, so nerv turns on the continuous watchdog first and sets the speed after that
- [ ] Bench: what the blowers do in those first 4 s, with their control wire as this board leaves it

**From audit**
- [x] A shorted blower, a shorted plug or a broken return wire doesn't disturb the power button, the stop contacts or the lights: true on paper **with the panel's own converter, not with today's**
- [ ] The new converter once nerv has drawn it: highest voltage in a fault, start-up, short in this board's cable
- [x] The resistor ahead of the button sense input, on paper
- [ ] Lights: the colour choice has to include blue, for the three start signs
- [ ] Bench: are the start tones and the "press start now" beeps clearly audible at the stop box, chest closed, blowers at full speed? Can nobody mistake the two quick beeps for the long tones? Is the light readable there, from behind and from the side?
- [ ] Bench, before anyone relies on the label: battery unplugged from a running and from a switched-off robot, then the time until every plug and board is below 5 V, with one bleed resistor open too. And the capacitance of each limb's motors, against the 6.5 mF
- [ ] Bench: short a blower's plug while it runs. Watch this board's 5 V and 3.3 V, BTN_PWR and the lights. The limiter needs about 2 us, the current is higher until then

**Before an order review**
- [ ] `shared/pad-check/pads.ts` with `--loon` on the current board, against KiCad 10.0.9's footprints

**From rose**
- [ ] **New place (2026-12-22): back wall, upper left, standing upright,** y 30 to 60, z 234 to 294. **The parts fit by area** (trial with KiCad's courtyards, no wiring, no board file; rose agrees to the holes). Measured from the top edge:
  - **Wall side:** J2 (nerv) on the top edge, 8 to 22 mm from the outer edge. J1 (5 V) on the bottom edge, the whole plug at least 9 mm from the outer edge. Window, sounder and button in one column 11.5 mm from the long outer edge, at 14.5, 28.5 and 41 mm.
  - **Back:** J3 to J6 (blowers, sensors) in one row, 0.5 to 7 mm from the edge toward the middle, at 7 to 43 mm. They point into the chest, **latch toward the outer edge**. Tray 1 is 2.5 mm beside them, so nothing may stick out that way. Order of work: these plugs go in before tray 1. Cables bend outward, stay at least 8 mm from the outer edge, then go up or down.
  - The remaining flat parts, about 530 mm², go on both sides, where about 2,370 mm² are free.
  - **rose's limits:** small parts on the back up to 1.5 mm high. Plugs there with their cable bend up to 15 mm from the board's back, J1's pins up to 5 mm behind the box and at least 9 mm from the outer edge. Along the outer edge, 8 mm wide: no pins, insulating sheet over the parts, a steel post runs behind it. In front of the board 4.4 mm belong to the box. J1 may be up to 6.4 mm high. J2 only if it sat 20 mm from the outer edge, which its 14.5 mm width doesn't allow. It doesn't need it, see below.
  - **To plan in the layout:** a tie point for the four small cables, so that none can reach the shoulder motor or the post's edge.
  - **Cables:** nerv's goes about 12 mm straight up, then inward. Nothing may hang into the battery's opening.
  - **5 V and both blower cables run beside the capacitors** (agreed with rose and brake, 2026-12-23; box check against rose's places at `180998bc`, nominal sizes, 4 mm bundles, bends not included). brake's condition: tied down, and no plug or joint beside the capacitors. The old way, 5 V outward under the panel, is dead: 1.3 mm to the skin. Forward x, left y, up z:

    | Part | x | y | z | Closest, mm |
    |---|---|---|---|---|
    | Blowers, down behind the panel | -57.5 to -53.5 | 48 to 52 | 226 to 251 | back left post 2.0 |
    | 5 V, inward under the panel, glass fibre sleeve | -64 to -56 | 48 to 52 | 224 to 228 | back left post 2.2, pack's upper gas opening about 13 (rose) |
    | All three, swinging 2.5 mm inward, glass fibre sleeve | -56 to -42 | from 48 to 52, to 45.5 to 49.5 | 224 to 228 | back left post 2.0, bend radius about 20 |
    | All three, beside the capacitors | -42 to 49 | 45.5 to 49.5 | 224 to 228 | capacitors 2.2, brake's resistor wires 3.1, shield 4.0, capacitor wires above 4.5 |
    | Blowers, down **on** the front left post's inside, in a sleeve | 46 to 50 | 50 to 54 | 204 to 228 | post 0, nerv's left plugs 3.6, capacitors 5.0, pack 12.4 |
    | 5 V, up to tray 2 | 44 to 48 | 44 to 48 | 224 to 262 | left front capacitor's wires 3.0, capacitors 4.7, nerv's left plugs 5.6 |

    Limits: 10 mm to the pack's case (hart), 3 mm to its shield, never tied to a capacitor. **Tied** to the capacitors' metal clamp (not drawn yet, two points, a little inside its ends), to the front left post at about z 210 and 226, and for the 5 V once more above z 232. The 10 mm to the pack are a guess until hart's gas test, but nothing goes below them. **brake's wires cross above this line,** undersides at z 232.5, 4.5 mm of air: the capacitors' at x -42 to -36 and 36 to 41, the resistors' at x 16 to 32. At least 3 mm to all of them. **The capacitors' vents are at about x 0, 2 mm beside the line.** Rubycon wants no wiring around a vent: the gas is over 100 °C and what comes out conducts (brake). So from x -20 to 20: glass fibre sleeve on all three, no plug or joint, y 44.5 to 48.5, which leaves 3 mm to the shield. rose has proposed a small mineral sheet on the clamp; hart decides whether that's enough. **Beside the pack's upper gas opening** (hart, 2026-12-23): at least 10 mm to its side, a glass fibre sleeve on that part, and tied so that nothing can move in front of the opening, also if one tie breaks. Used for the blower cables there as well, not only for the 5 V. Two ties there: a small clip on the back left post's rear edge at about x -57, z 226, and the back end of the capacitors' clamp (rose, neither is drawn). **Open:** whether the opening reaches further forward than x -60 (hart).
  - **brake said yes on conditions (`e445dfe8`, 2026-12-23). audit said yes to sheet and sleeve on conditions, for the first robot in its support. rose has room for the sheet and four places to hold it (`fc2ebe4e`). **Only with nerv's next board,** see the stop table below. audit: yes as a plan, on that condition. Then this replaces the way beside the capacitors: over the brake board** (rose agreed to the way 2026-12-23 and moved it a little). About 30 mm from the capacitors' vents and 31 mm from the pack, so it avoids both gas ways. Nominal, all three cables as one 4 mm bundle, z 244 to 248. **4 mm was too small (kore's mistake, 2026-12-23):** that's the bare wires. With 0.5 mm of sleeve it's 5 mm with the thinnest wire that fits (AWG 22 for 5 V, AWG 28 for signals) and 6 with usual insulation. **So thin wire, 5 mm, z 244 to 249** (rose): 1 mm to the sheet, 3 to both trays. The rest of the table was checked for 4 mm:

    | Part | x | y | Closest, mm |
    |---|---|---|---|
    | Down behind the panel to z 246, then inward | -58 to -46 | 44 to 50 | back left post 4.0 |
    | Across, then past tray 1 | -50 to -27 | 31 to 35 | tray 1 3.0, brake board 3.5, shoulder motor 5 |
    | Swing over to the board's middle, bend radius 14.5 | -27 to -7 | 31 to 35, to 23 to 27 | tray 1 2.8, brake board 3.5, shoulder motor 4.2 |
    | Over the brake board | -7 to 44 | 23 to 27 | brake board 3.5, tray 2 4, shoulder motor 6.5 |
    | Out to the front left post, 5 V on to tray 2 | 44 to 48 | 23 to 50 | post 4, tray 2 4 |
    | Blowers, down on the post, z 204 to 248 | 46 to 50 | 50 to 54 | post 0, nerv's left plugs 3.6, pack 12.4 |

    - **Sleeve all the way:** also has to take tray 1's 98 °C in a fault. audit's conditions below. Type open.
    - **Ties:** a clip on the front left post at z 246 (rose), and **a small aluminium arm on tray 1's front left corner** that holds the bundle in the swing, near x -20 (kore, part of the tray). Nothing gets tied to the brake board.
    - Tray 1 can't move to the right: only 2.5 mm to the right shoulder motor there.
    - **brake's conditions:**
      - What lies under the strip isn't fixed: assume 94 V everywhere, and that isn't a guaranteed ceiling. brake keeps parts under y 22 to 36 at 5 mm or lower (tops at z 239.1).
      - A fixed insulating sheet between board and cables, resting on something solid, not on brake's parts. What holds it is open (rose). The bundle is tied so that it can't sag onto it.
      - Each signal wire twisted with a ground wire. No distance needed to brake's current sensing.
      - Speed inputs ignore pulses under 1 us: `C21`, `C22` 10 nF behind `R37`, `R38` (10 us). Calculated: a pulse of 1.8 V for 1.3 us, three times brake's worst case, leaves 0.22 V at the chip, a low ends at 0.8 V. The speed signal's rise takes 0.22 ms of about 2 ms. The control wires have no filter, a pulse of 1 us does nothing to a blower's speed (my judgement, bench)
      - Wire rated 105 °C over the board, its heat isn't calculated. The blowers' own leads are UL 1061, normally 80 °C, so **both blowers get a 105 °C cable, joined to their leads near the front left post,** tied on both sides of the joint. This replaces "the upper one reaches" below.
    - **audit's conditions (2026-12-23): sheet and sleeve are the two barriers, each good enough alone.** The wires' own insulation doesn't count.
      - Each rated for at least 600 V by its maker's sheet, good for at least 130 °C, flame-rated. Tested once as built, 500 V DC for a minute, before anything else is connected.
      - Sleeve: closed, with a stated voltage. Braided, expandable sleeve doesn't count.
      - Sheet: solid, at least 0.5 mm, no holes under the bundle, at least 10 mm wider than the bundle on both sides (nominal y 13 to 37). Stays in place with one fixing broken, and keeps its 1.4 mm to the parts when someone pushes on the bundle.
      - **Sheet, rose's box check:** z 242.5 to 243, y 13 to 37 fits. In the swing only out to y 41, so 6 mm past the bundle instead of 10; the board itself ends at y 40. Held in four places: two screws under tray 1's front edge, where it's also tray 1's own sheet, and two tabs on nerv's front plate (y 14 to 22 and 28 to 36). Thicker than 0.5 mm or with a folded edge on the y 13 side, its stiffness isn't calculated. **audit: 6 mm is enough if** the bundle is held on both sides of the narrow spot and moves at most 3 mm sideways with 20 N on it, checked by hand on the real parts
      - No sharp edge at the arm or the front left post: rounded or with a grommet. Rubbing starts at the ties.
      - The blowers' joints aren't over the brake board. Room for them: on the front left post below the clip, z 206 to 246, 6 x 6 x 20 mm each (rose).
      - Service check: look at both, and measure the sleeve again whenever the cables were taken out. *Goes into `../SERVICE_CHECKS.md` once the parts are chosen.*
    - **If the brake bus reaches the panel anyway, can nerv still stop the motors?** (audit's question.) **On today's nerv: not shown. On its next board: planned.** Checked by nerv by hand (`c10420a1`, `VALUES.md`), nothing simulated. Bus up to 94 V, no guaranteed ceiling:

      | Wire that gets the bus | Today's nerv | nerv's next board, *proposed by nerv, not drawn* |
      |---|---|---|
      | 1, nerv's 5 V | `U56` dies, its 5 V follows | the panel doesn't use this pin: no wire in the cable. nerv drops the pin's supply altogether (`U56`, `U63`, `U64`) |
      | 2, 5, ground, good contact | **doesn't trip the ports for certain:** all four feed the bus, up to 4 x 61 A without an instant trip. The thin wires burn, then as below | the same, but the signals stay out |
      | 2, 5, poor contact, a few ampere | no trip. Once they've burned open the panel sits at bus voltage and 3, 4, 6 and 8 get it all at once | the four transistors below take it |
      | 3, 4, SDA, SCL | `U57` dies, `+3V3` rises to the bus | a 200 V transistor in each |
      | 8, BTN_PWR | processor dies; `R65` alone already passes 9 mA into `+3V3` | 47k and a clamp, `R65` behind a diode. Needs the start button's own wire `START` first |
      | 6 | not connected in the panel | 200 V transistor, 47k at its gate |
      | 7 | no wire | no wire |

      - **With `+3V3` at bus voltage latch 1 is lost. Latch 2 stops within about 0.1 ms, but nobody has shown that it stays stopped:** `U60` may die after about 1 ms, and an arc on the button wire then looks like a press.
      - **So this way is only for nerv's next board with these parts.** No cables over the brake board with power on before that plug protection, sleeve and sheet are all in place (audit, 2026-12-23). That costs nothing extra: the panel's supply needs that board anyway, its 48 V tap and fuse `F4` sit there.
      - **Pull-ups for SDA and SCL:** nerv's pass through a diode would leave about 2.7 V, the panel's chips need 0.7 x their supply, 2.36 V at most. **So the panel pulls them up itself, `R47` and `R48`, 10k to its own 3.3 V** (nerv and audit agree, 2026-12-23). **nerv, by reading (2026-12-23):** nothing flows into its `+3V3`. With nerv on and the panel off, up to 0.7 mA per wire flows into the dead panel. **The chips here take that, by their sheets:** SDA and SCL may see 3.6 V without supply at the fan chip (nerv's 3.3 V is 3.43 at most), 6.5 V at the output chip and the timer, 7 V at the measuring chip; the regulator blocks towards the 5 V. **"Panel lost" can't rest on a missing answer,** because a wire held low looks like one: a round only counts if the contents are right, directions as written, P13 and P14 as agreed, 3.3 V reading between 3.0 and 3.6 V (nerv).
    - **A silent panel** (audit's conditions for the first robot): nerv notices within about a second and the robot sits; the warning also shows on the computer at the stop box. **nerv: 0.5 s, and the sit starts at once** (*proposed*; audit: if no false alarms come from it, 2 s is the upper limit). **The stop box's computer: not planned until now.** nerv would send "panel lost" through the head and by radio, but those wires pass the opening in the brake board, so the same fire can cut them. So the computer also has to warn by itself after 1 s without any message (nerv, *proposed*). Who writes its program is open, nerv asks the coordinator. Before people get near without a support, the panel needs a warning that doesn't hang on this cable, or another way for its supply
  - **Room for the blowers, from the maker's drawing** (same sheet as below, page 5; read 2026-12-23, asked by rose). Clips and inlet are scaled from the drawing, it gives no figures for them:
    - **Air goes in through one large face,** the one opposite the label, through a ring of about 33 mm. It comes out at one narrow edge, 16.8 x 12.8 mm, beside a corner. Nothing in or out at the upper and lower edge, as long as the outlet points forward or back.
    - **THE INLET IS BLOCKED IN TODAY'S PLACE.** 0.7 mm to the left rail on one side, 0.5 mm to the sheets beside the pack on the other. At 0.7 mm the way in has a third of the outlet's area. At 2.1 mm it's just equal. *kore's judgement: at least 5 mm of free space in front of the inlet, or an opening in the rail of at least 33 mm. The bench measures it: speed and air with a plate 2, 3, 5 and 10 mm in front.*
    - **Height for two, one above the other: about 110 mm.** Bodies 2 x 51.6 ± 0.5, a clip of about 1.2 mm on each, about 2 mm under each for the wires, which leave at the lower or upper edge. Without soft mounts. 104 (z 96 to 200) is too little.
    - **Length: 51.2 ± 0.5 plus a clip of about 0.8,** so 52.5 mm. rose's box has 51.
    - Outlet forward and inlet away from the pack: wires leave at the bottom, and the lower back corner is round, about 10 mm of it free
  - **Blower wires** ([sheet](https://www.sameskydevices.com/product/resource/cbm-50bf.pdf), page 5): they leave the edge farthest from the air outlet, about in its middle, and are loose, 285 to 315 mm. The way to the panel, by hand along the boxes: upper blower 210 to 275 mm, lower blower 275 to 335, depending on which edge the wires leave. **So the upper one reaches, the lower one needs a longer cable** (one joint, tied down on both sides, not beside the capacitors). Which way the blowers face is open until the chest's air outlet is drawn. Wish noted by rose: wires up or to the front, never toward the pack
  - **Wall:** about 4 mm from the box to the wall's inside, wall 3 mm (assumed). Button and window have to bridge that.
  - Sounder, button and light are assumed sizes until the types are chosen
- [ ] Outline, thickness and holes. Provisional: 60 x 30 mm, 8 mm in all, four M2.5 holes at 54 x 24. If Cam picks chest A, rose plans it 33 mm deeper, which leaves about 4.4 mm spare behind the board (box sums, ±2 mm). The 8 mm stay. With the stop cable's board beside it, it moves 21 mm sideways, to y -53 to 7 and z 192 to 222. There it has 8 mm and 2 mm in reserve. Only 2 mm remain to the cable board's opening, so no plugs or wires on that side
- [x] Two blowers, CBM-5015BF-035-293-22
- [ ] On the bench, "panel lost" by contents (audit): once with the panel's plug pulled, once with the panel plugged in but off. nerv has to report it both times
- [ ] On the bench, with the blower running at full and at low speed: cut the control wire, it must go to full speed. Then short it to ground and note what it does; a stop is accepted, nerv must notice it and the robot sit
- [ ] From a real blower, the rest of the list under "Part choices". Buying two for the bench is Cam's decision
- [ ] Coordinates of both temperature sensors and their lead length
- [ ] Place and cable for the front light
- [x] Check of the 2 to 7 minutes and the half minute
- [x] Temperatures at which the sensors trigger, provisional

**From Cam**
- [ ] Which chest the mini gets
- [ ] Brightness and look of the light: Cam chooses from a picture. **Assumed until then:** one RGB LED as drawn (`D3`) behind a round, slightly domed 12 mm window above the button, about 10 mA per colour, fixed brightness. The window must be clearly visible in a lit room and not dazzle in a dark one. The resistors get their final values from a test with the real LED and window

**Mine**
- [x] Button type: C&K KSC2 with gold contacts, 3.5 N
- [ ] Exact button part number in gold, its total travel and largest force: not in the sheet
- [x] The 8 mm include the board, 1.6 mm thick (rose)
- [x] Switching off: press and hold. A short press must never cut the power while motors are enabled (coordinator)
- [ ] "HOLD 3 S" text: only once nerv's firmware can do it. Until then a label with the three steps for switching off
- [x] Hold time: 3 s, accepted. No forced-off after a longer hold
- [ ] Peak at J5 and at the fan with these capacitors, on the bench as the second step of nerv's test 15
- [x] Capacitor types and heights: KEMET T520, 33 + 22 uF and 2 x 22 uF, 10 %
- [ ] Their loss over the years at 5 V and chest temperature
- [x] nerv's yes to the long blink before each code: red, 1 s on, 1 to 6 short blinks, 2 s pause
- [x] Service state: rule, light and sounds agreed with nerv (`02eed668`), coordinator fine with light and sounds
- [x] Code 7 for the head and its text: nerv and coordinator
- [x] 3.3 V regulator: TPS70933, held to 76 mA by 68 ohm
- [x] The fan chip's highest supply voltage, 4 V, and the bus when it has no supply: not pulled down
- [ ] Whether the fan chip pulls the fan's control wire down when it has no supply: the sheet doesn't say
- [x] Temperature sensor type: NTCLE413E2103F102L, about 0.8 C at 48 C
- [ ] **Plug heights with cables plugged in,** from [JST's GH sheet](https://www.farnell.com/datasheets/5438.pdf) ("guideline"): **J2 lying flat 4.35 mm,** so it stays inside the box. **J3 to J6 upright 7.3 mm,** which leaves 7.7 mm for the cable bend. GH carries 1.0 A per contact with AWG 26 wire and goes up to 85 °C including its own heat. **Open: J1** (Molex Nano-Fit 105313, limit 6.4 mm), its drawing is missing. Its pins are 3.2 mm long, about 1.6 mm behind the board
- [ ] Limits of every chip against its sheet, and the two-fan chip's address if needed
