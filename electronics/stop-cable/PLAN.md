# Stop button on a cable: plan

**No longer valid (coordinator, 2026-12-24):** the panel was dropped, and there is no sit-down for the new legs. How a session ends now: [`../nerv/STATUS.md`](../nerv/STATUS.md), "Ending a session".

**Nothing is drawn, bought or measured.** Voltages are calculated. Drawing starts when nerv has committed its side.

**Where the person stands** (coordinator, through rose, 2026-12-22), measured along the floor:
- **Robot's hands empty:** at least 1.5 m from its feet.
- **Anything in a hand:** at least 2.5 m from that hand's shoulder, at any arm height.

This holds for everyone nearby, also for whoever holds the button. Only with the robot attached to the overhead support. Pressing it turns the motors off at once and **the robot drops into the support.**

**This is the stop for all first runs of the mini** (coordinator, through nerv, 2026-12-22). klik comes off, and with it nerv's plug `J7` and its extra stop input. `J4` gets a fifth pin for the start button (coordinator).
- **As long as this is the only stop, the robot stays in its support.** Before it walks without the support it needs a stop on its back, a wireless one, or both. Cam chooses then; nothing is planned yet.
- **The press test is part of every start:** both contacts, checked one by one. nerv reads each contact itself and refuses to arm if one is missing.

## Starting: stop stays pressed while anyone is near the robot
Decided by the coordinator, 2026-12-22, for the first runs. The power button is on the robot, so whoever presses it stands too close. The stop box gets a **start button,** and only that one can switch on nerv's stop latches. **Nothing is drawn and no firmware is written.** audit signed this plan on paper at `413ee014`: start order, press test, voltage levels and order of the wires. **Not covered:** nerv's circuit, the firmware, box, buttons, cable, clamp and plug fit, 48 V on START, static, and every bench test.

1. **At the stop box:** press stop. While it's pressed, press start once and let go. This is the press test. **Leave stop pressed.** From here on, don't touch the cable's plug. **Plug touched after the press test: start again at step 1.**
2. **At the robot:** support attached, arms hanging down. Hold the power button for 1 s and let go. This only sets a mark. If stop isn't pressed, nerv refuses.
3. **Walk out,** look that nobody is inside the distances above, then release stop. Nothing starts.
4. **Wait for two quick beeps and the blue light, about 3 s. Then hold start for 1 s and let go.** Both repeat until start is pressed (panel, `../panel/PLAN.md`). Only one of them: don't start, press stop.
5. **The robot beeps, at least 5 s,** while it tests itself. Then the motor ports come on, still without torque, and the last checks run. No beep heard: press stop.
6. **The first movement is slow.**

- **Until start is pressed, both latches hold the motors off in hardware.** After that only firmware does, until the beeps end. By then everyone is outside.
- **Pressing stop at any moment ends the start,** in hardware, also with start held down. So does losing the head, or a press on the robot. Then again from step 1.
- **No start within 2 minutes of letting go of the power button:** the mark expires.
- **Releasing stop never starts anything. Plugging the cable in doesn't either.** After every plugging in: press test, motors off. For the test press stop, never pull the plug instead: to nerv both look alike, and a short in the cable would stay hidden.
- **A robot that walks without the cable needs another way to start.** Not in this version.

nerv's exact rules are in its `FIRMWARE.md`.

## The start button
- **Normally open, between the 5 V wire `STOP2_RET` and a new wire `START`.** nerv pulls `START` down with 10k (two of 20k, so one open joint can't let it float). So a wire that touches ground or the shield, a broken wire or an unplugged cable can't start anything.
- **Different colour, recessed or with a guard ring, clearly apart from stop.** Label: see "On the box" below.
- **Plug, contacts 1 to 6 in one ring** (kore, ODU sheet page 33): STOP2_NC, STOP_NC, STOP2_RET, GND, START, shield. No harmful pair is adjacent there.
- **Protection board:** the same fuse, 43 ohm and clamp in the new wire. **nerv's stop plug:** a fifth pin, `START`, beside GND.
- **Order of the five wires around the cable:** STOP2_NC, STOP_NC, STOP2_RET, GND, START. The two wires of one contact are never neighbours, and START lies between GND, which can't start anything, and STOP2_NC, the milder of the two that can look like a press. Whether all five wires lie in one ring has to be seen on a cut piece of cable (kore).

Calculated with [`tools/levels.ts`](tools/levels.ts), worst case:

| State | STOP_NC | STOP2_NC | START | What happens |
|---|---|---|---|---|
| Nothing pressed | 0.24 to 0.34 V | 2.96 to 3.34 V | 0 V | |
| Start pressed | same | 2.81 to 3.20 V | 3.21 to 3.61 V | |
| Both pressed | at least 4.51 V | 0 V | 4.38 to 4.80 V | stops, both latches |
| START to ground or shield | as normal | as normal | 0 V | can't start. Pressing start stops latch 2 |
| START to `STOP_NC` | as normal, 3.61 to 4.12 V with stop pressed | as normal | follows `STOP_NC` | stop works on both latches. The press test finds it with stop pressed and start let go: START reads 3.57 to 4.08 V instead of 0 V. With both pressed it looks normal (4.40 V or more) |
| START to `STOP2_NC` | as normal | as normal | 2.87 to 3.27 V without a press | stop works. With start held down only latch 1 stops, so the press test finds it: contact 2 reads 3.0 V or more instead of 0. When stop is released latch 2 switches on by itself, latch 1 still holds the motors off. nerv stops latch 2 again, checks it and ends the start |
| START to `STOP2_RET` | as normal | as normal | 3.21 V or more without a press | stop works. nerv sees the voltage and refuses |
| 48 V on START | as normal | as normal | held by the clamp | stop works, no start. **Not proven** |

- **Two shorts can look like a press: START to `STOP2_RET` and START to `STOP2_NC`** (the second found by kore; those two wires are neighbours in the cable). Until the light comes, `ARM_HOLD` keeps latch 1 off. If one appears after the light, it switches the latches on but doesn't let go after 1 s, so nerv stops them again. **That part is only firmware.** A short that comes and goes in just the right rhythm would pass.
- **What the press test checks, with stop held the whole time:** both stop contacts open. START near 0 V, then **4.2 V or more** while start is pressed, then near 0 V again. A good cable reads at least 4.38 V, the highest wrong value with start let go is 4.08 V. So the reading may be off by at most 0.12 V (audit).
- **Until stop is released both contacts must stay open without a break, then close together.** One closing alone is a fault. How far apart they may close is measured on the real button.
- **Not found:** plug pulled after the press test, stop released, plug put back. To nerv that looks like a release, and a clamp shorted by static stays hidden until the next press test. That's why the plug mustn't be touched.
- **START's clamp shorted, or its fuse open:** no start, the stop isn't affected.

## How it works
One latching stop button with two separate normally-closed contacts on four wires, 5 V, about 2 mA. The start button adds a fifth wire, see above. No chip or firmware anywhere in the button, box, cable or protection board.

- **Contact 1** joins `STOP_NC` to ground. When it opens, latch 1 on nerv stops the robot at once. **A filter against brief breaks is drawn in nerv `6d532348` and signed by audit on paper (`11e4c4d8`, circuit and parts, not the layout),** see "Filter on contact 1" below. With it, about 1.1 ms, at most 2.5 ms at 4.75 V and -10 C (calculated by audit, with 50 uA of clamp leakage). Contact 2 stays the slower one, so the worst case of the whole stop doesn't change.
- **Contact 2** joins `STOP2_NC` to the 5 V wire `STOP2_RET`. When it opens, latch 2 stops the robot about 5 to 8 ms later (nerv; 7 to 8 ms by audit's calculation).
- **Releasing the button never arms anything.** That takes a new press of the start button.

From the person to nerv: button box, 10 m cable, breakaway plug at the frame, slack, hole in the back wall, protection board, short lead, nerv's 5-pin stop plug `J4`.

| Part | Choice | State |
|---|---|---|
| Box | IDEC FB2W-211Z | [Sheet](https://www.farnell.com/datasheets/3430230.pdf): two 22 mm holes 50 mm apart, 140 x 76 x 59.5 mm, IP65, -25 to +60 C, comes empty |
| Stop button | IDEC XW1E-BV402M-R, two contacts that open | Fits the box by IDEC's note 4 (kore). Only one wire terminal per pole, so the box resistors need their own joints. From [the ready-made box's sheet](https://www.farnell.com/datasheets/2621840.pdf): contacts open if the block comes loose; minimum load 5 V, 1 mA (reference value) |
| Start button | IDEC HW1B-M1F10-G, flush, momentary, **with gold contacts (suffix MAU)** | START carries only 0.3 to 0.5 mA, too little to trust silver. Wants AWG 22 or thicker, so ferrules or short thicker leads. **Open:** whether its block fits behind the 3 mm cover, no depth found (kore) |
| Cable | Helukabel SUPERTRONIC-C-PURO 49656, 5 x 0.14 mm2, shield, **5.3 mm** | [Sheet](https://docs.rs-online.com/071a/A700000013423631.pdf), read by kore: may be bent at -30 C, made for constant movement, bend radius 40 mm moving and 21 mm fixed; plan 60 and 40 mm. No resistance given: about 14 ohm per 100 m from the copper, 1.7 ohm for 12 m. **"Without tensile stress",** so measure all five wires again after the pull tests |
| Plug | ODU AMC NP, break-away, 5 of 6 contacts, one for the shield | [Sheet](https://www.farnell.com/datasheets/3928297.pdf): opens at 58 N +-13. **Cable fit open** |
| Box resistors | 60 ohm at contact 1, 150 ohm at contact 2 | so a shorted cable reads differently from a closed button |
| Protection board | in each stop wire a 62 mA fuse (Littelfuse 0451.062, [sheet](https://www.farnell.com/datasheets/1788341.pdf)) and 43 ohm, in the ground wire the same fuse and 16 ohm, one 1SMB5921B clamp per stop wire. Both cables soldered on, plug only at nerv's end. Board and cable are replaced as one part | clamp leakage: at most 50 uA at 5.25 V over temperature. The sheet gives 5 uA at 5.2 V, 25 C |

**The shield** joins the GND wire only on the protection board, on the cable's side of the fuse. It's not connected in the button box. In the plug it has its own contact and never touches the plug's metal shell, the cover plate or the support frame. So the ground fuse also covers 48 V on the shield, and a broken GND wire still stops the robot.

**In the cable, the two wires of one contact lie diagonally opposite.** A crush is then more likely to join the two loops, which stops the robot.

**On the box:** "STOP. MOTORS OFF AT ONCE. THE ROBOT DROPS INTO THE OVERHEAD SUPPORT. Use only with the support attached. Releasing this does not restart the robot. BUTTON STUCK? PULL THE PLUG."

**Beside the start button:** "NOBODY NEAR THE ROBOT? RELEASE STOP. WAIT FOR TWO QUICK BEEPS AND THE BLUE LIGHT. HOLD START 1 SECOND. NO TONES: PRESS STOP."

## Voltages at nerv, worst case
From [`tools/levels.ts`](tools/levels.ts): `node --experimental-strip-types levels.ts 5v`. nerv's parts: R90 2.2k, R188 560, R174 1.5k.

| State | STOP_NC | STOP2_NC | Stops? |
|---|---|---|---|
| Closed | 0.24 to 0.34 V | 2.96 to 3.34 V | no |
| Pressed | at least 4.51 V | 0 V | yes, both latches |
| The two loops shorted together | up to 0.94 V | up to 0.76 V | yes, latch 2 |
| Contact 1 shorted | 0.13 to 0.20 V | as closed | **no** |
| Contact 2 shorted | as closed | 3.18 to 3.57 V | **no** |

Latch 1 needs 1.4 V at most (NTR4003N, 25 C). Latch 2 trips below 0.89 V (SN74LVC1G17 at 3 V). Assumed: 4.75 to 5.1 V, 1.5 % resistors, 10 % on each fuse with its resistor, nerv's dividers (47k / 33k), 0 to 3 ohm per wire, 0 to 10 ohm per contact, 0 to 5 ohm in a short, 50 uA per clamp.

## Every single fault
| Fault | What happens |
|---|---|
| Any stop wire or the ground wire open, any connector unplugged | stops |
| Short between the two loops, any combination | stops, latch 2 |
| `STOP2_NC` or `STOP2_RET` to the shield | stops, latch 2 |
| **Contact 1 shorted, or `STOP_NC` to the shield** | **no stop.** Contact 2 still works. nerv may warn while running, but only if it can read this reliably; otherwise it's not noticed until the next press test |
| **Contact 2 shorted** | **not noticed until the next press test.** Contact 1 still works |
| Ground wire to the shield, or shield broken | not noticed, harmless |
| 48 V on `STOP_NC` | the clamp holds it, the fuse should open in under 1 ms, then it stops. **Not proven** |
| 48 V on `STOP2_NC`, through a solid or a weak contact | **can hold contact 2 closed, even after the fuse has opened:** the sheet promises only 10k for an open fuse. That leaves about 6.5 V on `STOP2_NC`, and latch 2 needs less than 0.89 V. Contact 1 still works. **Above a limit on STOP2_NC, nerv lowers the arms and starts a controlled sit** (decided; from 4.45 V at the earliest, for certain from 4.76 V, see "Foreign voltage" below). Weaker leaks only give a warning and block arming. Above 16k with the pack at 36 V, or 26k at 54.8 V, there isn't even a warning. Such leaks can hold contact 2 closed up to 59k and 90k, until the press test finds them (audit, calculated) |
| 48 V on `STOP2_RET` | the clamp holds it, the fuse should open. Pressing then still opens contact 2. **Not proven** |
| 48 V on the ground wire or the shield | the fuse should open, then it stops. **Not proven** |
| One stop wire, the GND wire or the shield chafed through to the cover plate | harmless alone: the metal frame's tie on nerv is about 0.56 Mohm, so STOP_NC moves by less than 10 mV and latch 1 still trips. nerv notices STOP_NC on the plate, calculated |
| 48 V on the cover plate | nerv notices it by the frame's voltage, calculated. Standing: no arming. Running: warning, controlled sit. Firmware only, no latch trips |
| 48 V on the lead between protection board and nerv | **not covered.** Short lead, own sleeve, away from 48 V |
| Clamp of contact 1 shorted | like contact 1 shorted |
| Clamp of contact 2 shorted, either wire | stops |
| Clamp open | not noticed, protection for that wire is lost |
| Fuse or any resistor open | stops |
| Box resistor shorted | contact 1: may read as a shorted cable. Contact 2: not noticed. The button still works |
| One contact welded | the other stops. Found by the press test |
| Contact block loose | stops (IDEC) |
| Contact 1 opens briefly (with the filter, signed on paper) | under 0.37 ms no stop, 0.37 to 2.5 ms depends on part and temperature, longer stops |
| One of the two filter capacitors on nerv shorted (signed on paper) | filter about twice as slow, 2.2 ms, at most 5.0 ms at 4.75 V and -10 C. The stop works. May stay unnoticed; the self-test may warn. Accepted by the coordinator. Only both shorted would blind contact 1 |
| A filter capacitor not connected (signed on paper) | contact 1 acts at once, the stop works |
| **Button jammed** | **no stop.** Pull the plug. Found by the press test |

**Contact 1 and contact 2 both shorted make the button useless.** That's why the press test is required.

**nerv's 5 V faults** (nerv's commit 9673b8b6, calculated, not measured). **audit has signed both sides for that commit,** the high side at 5.61 V at worst, so the 5 V no longer blocks drawing. The low side was signed for the board without a filter on contact 1; **contact 1 with the filter is signed on paper in `11e4c4d8`** (circuit and parts, not the layout). It's void if R90, Q7, U52, R17, R186, anything else on `STOP_NC` or `STOP_G`, or the clamps here change. The cold bench test must pass before any order. The full table is in nerv's FIRMWARE.md. **A lost 5 V stops the robot through latch 2 even with a USB cable plugged into nerv,** because contact 2 is fed ahead of the USB changeover. **Decided:** nerv refuses to arm while USB power is present. Plugged in while running: warning and controlled sit. nerv detects it with `USB_SEEN`.

The voltages above hold as long as both 5 V feeds stay between 4.75 and 5.1 V. With copper, contact 1's feed can be 0.01 V lower, which changes them by about 0.01 V. With contact 1's feed on USB at up to 5.5 V, shorted loops still give at most 0.82 V on STOP2_NC, below latch 2's 0.89 V.

| 5 V supply | Without pressing | Button pressed |
|---|---|---|
| lost or shorted to ground | latch 2 stops within about 8 ms | already stopped |
| about 3.3 to 4.75 V | runs on | stops |
| 2.87 to about 3.3 V | nerv's 3.3 V monitor may already stop both latches, or the robot runs on | stops |
| below 2.87 V | both stopped, by the same monitor (2.87 to 2.99 V) | already stopped |
| below about 3.5 V, after a stop | contact 2 may not read as closed, so the robot can't be armed again | stays stopped |
| too high, U5 shorted or its feedback lost | a switch, U58, cuts the 5 V off at 5.30 to 5.48 V, so the robot stops. Peak behind it for some microseconds: 5.61 V at worst, calculated and signed by audit for 9673b8b6. nerv's bench test 15 decides. The chips there survive 6 V | already stopped |
| U58 shorted | runs on, nothing notices that the cut-off is gone. A person checks it at first power-up and every 3 months (nerv, proposed) | both stop |
| U6 shorted, 5 V on the 3.3 V supply | runs on, processor and latch 1 may be destroyed | latch 2 stops, or the watchdog before that |
| R90 shorted | STOP_NC sits at +5 V and latch 1 reads "pressed": the robot stops and can't be armed (audit) | already stopped |
| R90 open | runs on, contact 1 blind. **Found by the press test:** STOP_NC stays near 0 V instead of at least 4.51 V | latch 2 stops |
| R188 shorted | runs on, and a short between the loops may no longer stop it. **Detectable, calculated:** nerv blocks arming and warns while running. STOP2_NC reads 3.98 to 4.41 V, otherwise never above 3.57 V. The press test alone doesn't find it | both stop |

Two faults, U5 shorted and D86 open, could put pack voltage on the 5 V. nerv expects latch 2 to still work.

## How low the 5 V may go
**Pressing the button stops the robot at any 5 V level** (audit, from the sheets). 4.75 V is only the lowest value the voltage table was calculated for. It has no reserve in it as a number, but the stop doesn't depend on it.

| Loop | Takes its 5 V from | Lowest there, worst case | Needed for the stop |
|---|---|---|---|
| Contact 1, R90 | `+5V`, behind the converter, the new resistor, U58 and U28 | 4.74 V | 2.68 V (audit) |
| Contact 2, R188 | `+5V_BK`, behind the converter, the new resistor and U58, ahead of U28 | 4.80 V | none, it stops at any level |

nerv's calculation at 1 A, hot, with 10 mV taken off for copper (estimated, not routed). No plug lies between the converter and either resistor. The loop's own wires are in the voltage table. The new resistor is 50 mohm (R316).

- **What fails first as the 5 V drops:** noticing a shorted R188. That's only reliable above 4.72 V on contact 2's feed, 0.08 V below its lowest value. The stop itself isn't affected.
- **False stops from brief breaks in the plug, crimps or button:** under 0.4 ms filtered, longer ones still stop the robot. **This only holds once nerv has committed the filter and audit has read it.** Until then a break of some microseconds on contact 1 is enough. To be tested by shaking the cable.
- **Filter on contact 1: two 680 nF in series from `STOP_G` to ground. Decided by the coordinator, drawn in nerv `6d532348` (C219, C220, placed apart and turned 90 degrees), signed by audit on paper in `11e4c4d8`, circuit and parts, not the layout.** R321 (1k) is new in the self-test path, so the test pin charges the filter with less than 5 mA. All calculated, nothing measured.
  - **Ruled out: 330 nF from `STOP_G` to `+5V`.** It passes a fast rise of the 5 V on to Q7's gate, and a big enough one stops the robot by itself. That's a false stop, never a missed one. Room for a fast step: 0.46 V at 25 C, 0.34 V at 60 C, 0.26 V at 85 C.
    audit would sign only for a rise of at most 0.13 V within 10 ms. nerv calculates about 0.13 to 0.16 V for a full load release alone and has no proven number for the recovery after a dip.
  - **Without a filter,** as nerv is drawn today, a break of some microseconds on contact 1 stops the robot.
  - **With the two capacitors** a rise of the 5 V hardly reaches the gate. One shorted: the filter is about twice as slow, 2.2 ms, at most 5.0 ms at 4.75 V and -10 C, or 6.3 ms at -40 C with twice the usual drift, and the stop works. The whole stop still takes 8 ms at worst, contact 2 alone. But it doesn't read as "pressed", and the self-test may not notice it: by audit's calculation it takes 0.60 to 1.21 times the board's first value when good and 1.21 to 2.41 times with one shorted. **From 1.3 times it warns, without blocking** (decided). That finds many cases, not all. Only both shorted would blind contact 1.
- **Foreign voltage on STOP2_NC: controlled sit above 1.90 V at the pin for 0.2 s** (proposed by audit, in nerv's commit 6510d1a9 and accepted there by audit). Calculated, not measured:
  - On the wire it trips from 4.45 V at the earliest and for certain from 4.76 V.
  - A 10k leak onto the wire puts it at 4.53 V with the pack at 36 V and 5.09 V at 48 V. The sit is certain with the pack above 41.0 V, or above 38.2 V if the fuse is open but still conducts 10k. Below that, down to 36 V, nerv warns and refuses to arm.
  - A healthy loop has at most 3.34 V on the wire. A shorted R188 has at most 4.41 V and only gives the warning. That's the real voltage with part tolerances and at most 5.1 V of supply, without reading error. The 4.45 V is the limit, 4.61 V on the wire, minus 0.16 V of reading error, so the error counts once. At the pin that's 81 mV of room before 65 mV of error, about 16 mV left.
  - **nerv's bench test 17 measures both. If the room is smaller there, 1.90 V becomes a warning only.**
  - R188 shorted and the 5 V too high as well (U58 only cuts off at 5.30 to 5.48 V): the wire can reach about 4.7 V and nerv may start the sit. That takes two faults and is the safe side.
  - R188 and contact 2 shorted together, up to 4.82 V, can cause a sit, which is the safe side. Contact 1 isn't affected.
  - If the clamps, fuses or resistors in the stop cable change, nerv and audit have to recalculate this.
- **nerv counts brief openings** and reports "stop button plug loose" if they pile up. It can't see any under about 0.25 ms. The panel shows code 1.
- **False stops from a low 5 V: ruled out by calculation.** The latches leave over 1.4 V of room: latch 2 only trips below 1.2 V on STOP2_NC. nerv's firmware calls contact 1 open above 2.0 V and contact 2 open below 1.2 V, each for 5 ms. At the lowest healthy 5 V that's 1.66 and 1.76 V away, against 0.16 V of reading error.
- **Check at every press test:** while the button is held, nerv also reads STOP_NC, which shows the 5 V, and refuses to arm if it's too low. Normal is at least 4.51 V. At 4.5 V supply it reads 4.27 to 4.38 V, at 4.0 V 3.78 to 3.90 V. **Limit 4.3 V on the wire, 1.77 V at the pin, accepted by audit.** With 65 mV of error at the pin it always refuses below about 4.25 V and never at the lowest healthy value. It only checks that the 5 V is healthy, and the panel shows code 5. A shorted R188 is found by the ratio below.
- **Shorted R188 by ratio, from audit:** STOP2_NC closed divided by STOP_NC pressed, limit 0.77. Works above 4.25 V. In nerv's FIRMWARE.md. Accepted by audit with nerv's reading errors: 26 mV can differ between the two readings, 33 mV if the comparator's whole offset differed, 40 mV allowed. Void if the two readings ever use different comparators or DACs.

| | Before reading errors | With the most error audit allows |
|---|---|---|
| Healthy | up to 0.71 | up to 0.757 |
| Contact 2 shorted | up to 0.76 | up to 0.81 |
| R188 shorted | at least 0.845 | at least 0.80 |

- **The order matters,** because the last two overlap. First the press test: if STOP2_NC doesn't open when pressed, it's contact 2. Only if both contacts open properly does a ratio above 0.77 mean R188. Neither fault may arm, and both show code 1.

## Why a fuse
A fusible resistor was the first choice. At 1 to 2 W, a weak contact to 48 V, the NFR25 would run 240 to 480 C above its surroundings by its sheet (240 K/W) and might never open. The 62 mA fuse opens within 5 s at 124 mA. At about 1 A its melting value (0.00019 A2s) gives well under 1 ms. The resistor then sees at most about 0.7 W and the clamp about 0.9 W.

**Between 62 and 124 mA the sheet gives no longest opening time.** So every part must take 124 mA without end:

| Part | At 62 mA | At 124 mA | Requirement |
|---|---|---|---|
| 43 ohm | 0.17 W | 0.69 W | 1 W part, size 2512, derating checked against its sheet |
| 16 ohm | 0.06 W | 0.26 W | the same part type |
| Clamp | 0.44 W | 0.91 W | **enough copper for at most 80 K/W.** On the sheet's smallest pads (226 K/W) it would get 205 C hotter than the air |

A solid contact at 50 to 60 V gives about 1 to 3 A before the fuse opens. The sheet allows 50 A at 125 V DC (confirmed by audit). Its melting value and 5.5 ohm have no stated tolerance, and it gives no time for the arc to go out, so the opening time stays a bench item. The 43 and 16 ohm resistors must be 1 % parts, to leave room for the fuse in the 10 % assumed above.

**An opened fuse that still leaks is accepted as a single fault,** because contact 1 works. No cheap fix found:
- **Lower pull-down on STOP2_NC:** it would have to be about 150 ohm. The closed loop then gives under 2 V at over 12 mA, too little for the levels above.
- **A clamp that fails short:** about 5 mA of leakage doesn't destroy it, so it wouldn't fail.
- **A fuse whose sheet promises at least 100k after opening: none confirmed.** 100k would be just enough, since leaks of up to 90k can hold contact 2 closed.
  - Schurter OMF 125, 63 mA, 125 V DC ([sheet](https://us.schurter.com/pdf/english/typ_OMF_125.pdf)): only promises 100 Mohm between leads and body, nothing after opening.
  - Bourns SF-2410FP0062T-2, 62 mA, 125 V DC ([sheet](https://www.bourns.com/docs/product-datasheets/sf-2410fp-t.pdf)): I found no value after opening.
  - IEC 60127-1 asks for at least 0.1 Mohm after the breaking test, but I found no 62 or 63 mA surface-mount fuse with 125 V DC that promises it. Not every maker's sheet could be opened.
  - So 0451.062 stays, and bench test 2 measures the opened fuse. Asking the makers needs Cam's approval.

**Pin order, five wires:**
- **nerv's plug `J4` and the protection board, in a row:** 1 STOP2_RET, 2 STOP_NC, 3 STOP2_NC, 4 GND, 5 START.
- **Break-away plug, in a ring:** 1 STOP2_NC, 2 STOP_NC, 3 STOP2_RET, 4 GND, 5 START, 6 shield. **Not the same order as `J4`.**
- In both, the two shorts that hide a stop contact are never between neighbours.

**Press test, motors off: before every start, after every plugging in and after 4 hours switched on.** nerv enforces it and it can't be skipped. It's the only thing that finds a shorted contact.

- **The 4 hours are decided, but they're a judgement, not a calculation.** There's no failure rate for this button and cable.
- **When time runs out it never cuts the motors.** Warning from 3.5 hours, clear enough that the person can stop in good time: two beeps every 5 minutes, and for the last 5 minutes the panel's "Sitting soon" light and sound (pattern proposed). Controlled sit at 4 hours, then no arming until the test has passed. If the feet aren't side by side at that moment, rose's rule applies: hold and call for help.

Pressed must read both contacts open, released both closed. nerv checks latch 1 only 10 ms after the press, because of the filter. If only one changes, nerv names it and refuses to arm.

## Cable and support, from rose
- **Length from button box to plug: 10 m** (was 5 m). Estimated, because the anchor's height and the frame's size are open: about 1.8 m down from the plug, 1.2 m up to the hand, the rest along the floor.
  - Straight behind the robot, 2.5 m from the shoulder: about 5 m, so the old cable had no slack.
  - In front of it, with the cable led around the robot at 1.5 m: about 9 to 9.5 m.
  - A wire then has 1.4 ohm, about 1.7 with the part behind the plug. The voltage table allows 3 ohm, so its values stay. kore ran `levels.ts` with 6 ohm: no level moves by more than 0.04 V.
  - **No frame is chosen yet** (rose). With the plug near the top at about 2.1 m the front needs up to 9.8 m, so 10 m only just holds. With the plug low on the leg it needs about 8 m.
  - Lay the cable around the robot, never through the space where it can step or drop. If it doesn't reach, the person stands at the back or side. They don't step closer.
- **Anchor on the support's frame,** never on the strap or the robot, made for 350 N. The plug itself sits low on the leg, see below.
- **Slack from wall to anchor:** 0.5 m longer than the strap, hung above the head. More if the support follows the robot less closely than 0.2 m.
- **A trip has to open the plug, not pull on the frame** (kore). So no clip between plug and floor. **The plug sits 10 to 20 cm above the floor on the frame's leg, on the person's side** (rose; exact height and leg once a frame is picked). The cable above it is fixed to the frame, and the robot's side stays anchored at the top. rose's conditions:
  - It points away from the frame, along the cable, with no clip, hook or crossbar between plug and floor.
  - It's outside what the robot can reach when it falls or kicks, and not where a wheel or foot of the frame can pinch the cable.
  - The frame holds the fixed half, not the wires.
- **Don't tape the cable down.** Pulling the plug has to work from where the person stands. A floor cover is fine if the cable slides freely in it.
- **Spare cable** lies in a loose coil beside the person, not on the route. People and the winch crank stay off the route.
- **Plug the cable in before power-up.** A long cable dragged while unplugged can carry a static charge. It can open or weaken a 62 mA fuse, which stops the robot (audit, kore: rough sums). **Worse: it can short contact 1's clamp. Contact 1 is then blind without any sign,** and only contact 2 stops. So a press test after every plugging in, and plug in only with the motors off.
- **Strain relief at the button box: 142 N too,** so the plug opens before the wires tear. The M20 gland in the box only seals: kore found none that promises 142 N on 5.3 mm. **A separate jacket clamp inside the box holds the cable,** like at the robot.
- **At most 3 N sideways on the robot,** cable weight and swing included. On one foot it tips at about 10 N.
- **The frame must not tip at 71 N:** 23 to 43 kg of its own weight, depending on height and foot spread.

- **Strain relief at the robot: 142 N,** twice the plug's highest opening force. The solder joints take none of it.
- **The cable's jacket ends at the wall.** It's 5.3 mm thick, so it can't lie on a 1 mm board within 5 mm, and it can't make a 40 mm bend in an 8 mm gap. The jacket is clamped at the wall, and only the five thin wires and the shield's lead go on to the board.
- **Metal cover plate, idea from rose, not drawn:** jacket clamp outside, protection board on two posts inside, screwed over an opening in the wall. Plate, clamp, cable and board come out as one part.
- **The jacket clamp lies flat on the plate** (agreed with rose 2026-12-22, not drawn): the cable runs along the wall from the start and only the thin wires turn through the plate. Then plate, pad, cable and clamp stick out about 15 mm instead of about 60 (both estimates), which also helps if the robot falls on its back. The exit stays on the back; which way the cable runs is settled in rose's next chest layout.
- **Opening 44 x 24 mm, plate 46 wide x 44 mm high** (rose, on paper in today's mini chest, strength not calculated). The board comes straight out with the plate.
- **Screws:** four M3, 36 mm apart sideways, 34 mm in height, into two metal strips inside, above and below the opening.
- **Place** (y sideways from the robot's middle, z height): opening y 9 to 53, z 195 to 219. The panel ends 2 mm beside it. The plate ends 0.8 mm before the rail.
- **The printed wall is 3 mm thick and curved** there, so it needs a flat pad.
- **Board:** 40 x 20 mm, two 2.7 mm holes in the middle of the short sides, 33 mm apart (provisional). Parts face the plate. Board top 5.7 mm from the plate, which leaves 3 mm of air above the tallest part and 6.1 mm between board and battery. If the bench shows too much heat, the posts can be 2 mm longer.
- **Hot parts** at least 3 mm in from the board's edge and from the posts.
- **Plate joined only to the robot's metal frame,** by a short wire to the rail beside it: ring lugs, each on its own screw with a toothed washer, on bare metal. The plate's own screws don't count as contact. The wire is long enough to take the plate off, or has a plug. No connection to ground here, not even through a resistor: the whole robot has one tie between metal and battery minus, on nerv, where the frame's voltage is measured. A chafed STOP_NC wire then still meets only a high resistance. The board's ground must not touch the posts.
- **Insulating sheet on the back of the plate,** polyimide for example, overlapping the board on all sides. 3 mm of air alone isn't shown to stop a static spark, and the 6 mm audit wants without a sheet don't fit.
- **Sleeving over the shield's lead** where it passes the plate. **The board's ground copper** stays at least 3 mm from posts and screw heads.
- **The wire from plate to rail is short and wide.**
- **The plug's shell is aluminium,** and its halves connect when mated (ODU). The fixed half sits on the support frame, so the shell belongs to that frame, never to the shield or the robot.
- **Wires behind the clamp:** 10 mm of slack, rubber or plastic bush, at least 5 mm bend radius (assumed). Their thickness has to be measured on the new cable.

## Static, from audit
Calculated by hand, only the bench test settles it. **On paper, one discharge can't disable both latches as long as nerv keeps R175 and R176 at 10k (0603 or larger) and C185 at 470 nF.** Both wires share one cable, so damage to both inputs can't be ruled out completely.

- **On nerv, 10 nF from the metal frame to ground next to the tie:** two 22 nF in series, 1 kV each, so one shorted capacitor doesn't join frame and ground. By audit's sum, 15 kV then lifts the frame by about 220 V, instead of 6.4 kV at 200 pF.
- **Can go unnoticed until the press test:** clamp of contact 1 or Q7's gate shorted. Contact 2 still stops.
- **For the manual:** after a noticeable spark, repeat the press test.

## Bench tests before first use on a robot
**Cold:** tests 1, 2, 7 and 8 also at -10 C or colder, measured at nerv's Q7 or on the protection board. That's the coordinator's working number until Cam says where the robots will be used. A freezer at about -18 C is enough, with the board sealed in a bag with a drying agent. Also bend the cold cable: it must not crack or stiffen so much that it pulls on the robot.

1. **Plug:** 10 pulls each from straight on, 30 degrees left and right, and with the cable on the floor. All must open at 45 to 71 N and the frame may not move. Repeat after many unpluggings. **Also pulled from the button's end, with all 10 m laid around the robot and the floor cover on:** friction in the bends may keep the plug shut. **And at floor level, straight and from both sides at about 45 degrees** (rose): the plug opens each time, the motors go off, the frame doesn't move.
2. **48 V:** 50.4 and 60 V on each wire. Press the button with the voltage still connected, and measure the opened fuse's resistance at 60 V. Afterwards check the clamp and nerv's supplies.
3. **48 V through a weak contact:** just below and just above what opens the fuse. Measure how hot the resistor and the clamp get, and what distance to the printed wall that needs.
4. **Strain relief,** at the robot and at the button box: 142 N for 1 minute, straight out, up and sideways. **At the robot also along the wall in the direction of the cable, and away from the wall** (kore): the flat clamp holds differently there. The jacket moves less than 1 mm and the wires stay slack.
5. **Plate contact:** under 0.1 ohm from plate to rail and from plate to nerv's tie point, before and after the pull test.
6. **Static:** 8 kV contact and 15 kV air, both polarities, 10 each on the plate, the plug's shell and every open contact. Then test each contact alone and measure the clamps' leakage. **Also charge the 10 m cable to +8 and -8 kV and plug it in ten times each,** then press test, fuse resistance and clamp leakage (audit).
7. **Stop time** for each contact alone.
8. **Contact resistance** of the real stop button at 5 V, 2 mA, and of the start button at 0.3 mA.
9. **Sideways pull on the robot** from the hanging cable, at rest and swinging.
10. **Brief breaks:** with the robot hanging on its support, shake the cable and press on the plug, the button box and nerv's stop plug from all sides. Record both contacts with a scope: any break counts, even if the robot doesn't stop. **Also with a handheld radio and a phone along the cable, and with the motors switching.**
11. **Start button, no motors connected:** start before stop is released, held too long, too short, twice, held while the cable is plugged in, held while stop is pressed. Hang and restart nerv at every step, unplug the panel during the beeps. No motor port may come on in any of them.

## Needed before drawing
**From nerv**
- [x] No single fault of the 5 V supply can hold both latches armed: signed by audit for commit 9673b8b6, calculated, with the conditions above the 5 V table
- [x] Dividers 47k / 33k, 0.1 %: 7.2 V on a stop wire gives 2.97 V at PE9 and PE11, which survive 4.0 V
- [x] 22 nF at PE9 and PE11 (C209, C210): keeps the short peak near 2.3 V if the fuse opens in 0.16 ms, 3.2 V at 0.5 ms
- [x] Decision by the coordinator: filter on contact 1 as two 680 nF in series to ground
- [x] Filter in nerv's commit, and audit's signature on contact 1 with it, on paper (`11e4c4d8`)
- [ ] Layout of the filter: checked by audit before nerv is ordered
- [ ] Coldest use: planned for -10 C until Cam says otherwise. A distributor lists the GH plug (J4) down to -25 C
- [x] Count of brief openings in FIRMWARE.md (9673b8b6): from three in a minute no new arming until a person confirms, *proposed by nerv*
- [x] Commit 99c75334: contact 2 fed from `+5V_BK`, R316 50 mohm, USB detection
- [x] Limit for the 5 V check in the press test: 4.3 V, accepted by audit
- [x] Ratio for a shorted R188, limit 0.77, press test first. nerv's reading errors, 26 mV that can differ against 40 mV allowed: accepted by audit
- [x] Firmware's limits for "contact open" and "contact closed", as numbers in FIRMWARE.md
- [x] Commit 51fb01c0: stop plug J4 with pin order STOP2_RET, STOP_NC, STOP2_NC, GND; R90 2.2k, R174 1.5k, R188 560, all 1 %; no clamp of its own on the three lines
- [x] Can it tell STOP2_NC above 3.98 V from below 3.57 V (R188 shorted): yes, calculated, on PE9
- [x] Press test after power-up and after 4 hours in FIRMWARE.md
- [x] Foreign voltage on STOP2_NC: limit 1.90 V at the pin instead of 2.12 V, nerv's commit 6510d1a9, accepted by audit
- [x] That reading is corrected with the processor's own calibrated reference. If audit finds too little room: only a warning, no sit (decided)
- [x] Two 22 nF, 1 kV, in series from frame to ground, and the tie: 1.41 Mohm to minus, 0.94 Mohm to 3.3 V. R175 and R176 10k 0603, C185 470 nF
- [x] How long a reading must last before nerv acts, for foreign voltage and for R188 shorted: 0.2 s, confirmed by nerv and audit
- [x] Plug J4: JST SM04B-GHS-TB, wire AWG 26 to 30

**From rose**
- [ ] Place for the protection board, 40 x 20 mm and at most 5 mm high, directly behind the cable's hole. The area fits in today's chest
- [x] An opening of 44 x 24 mm: fits on paper in today's chest
- [ ] Strength of plate, strips and wall at 142 N in all three directions
- [x] Connection from the cover plate to the metal frame: wire to the rail
- [ ] Contact from the rail to nerv's one tie, planned with nerv in the chest drawing
- [x] Wall thickness: 3 mm
- [ ] How a hand reaches the plug at nerv with the chest closed
- [ ] Route and length of the lead to nerv
- [x] rose: plug low on the frame's leg
- [x] Coordinator: start button on the box instead of a typed code
- [x] Box, buttons and five-wire cable chosen from sheets (kore), nothing bought
- [ ] Depth of the start button's contact block in the box
- [ ] Order and colours of the wires, on a cut piece of cable
- [x] audit: start button, levels and order of the wires, on paper at `413ee014`
- [ ] Cable entry of the button box: does it hold 142 N?
- [x] audit: static on a dragged cable, see below
- [ ] Strap length, anchor height and frame size, for the slack and to confirm the 10 m
- [ ] Before the first run: walk the cable to 2.5 m from each shoulder, in front too, with slack left on the floor

**From Cam**
- [ ] Which chest the mini gets
- [ ] Approval to buy, once the plug's cable fit and the prices are known

**Mine**
- [ ] Measure the cable's single wires: thickness, and bend at 5 mm radius
- [x] audit's check of static on the plate, joined only to the metal frame: with the additions above
- [ ] ODU: does the plug take a 5.3 mm cable, at what pulling angle does it open, price and minimum order
- [ ] Pulse rating of the 43 and 16 ohm resistors, and the fuse against static
- [ ] Clamp leakage over temperature
- [ ] Copper for the clamp: at most 80 K/W on a 40 x 20 mm board. If it doesn't fit, a bigger clamp package before a bigger board
- [ ] A 62 mA fuse that promises at least 100k after opening: searched, none confirmed. 0451.062 stays, measured in bench test 2
- [x] audit's check of the fuse sheet: 60 V case, 125 V DC rating
- [x] audit: low side of the 5 V in the cold, and the high side with nerv's capacitors, 5.61 V against 5.7 V. Calculated, for commit 9673b8b6
- [ ] audit's check of the small voltage margins and of static on the clamps
