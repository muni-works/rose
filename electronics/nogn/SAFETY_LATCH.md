# nogn: shutdown latch, fan detector and ESTOP toggle

2026-12-22. Behaviour first, so it can be checked before parts are drawn. The ESTOP detector is in the netlist. The latch supply, the temperature cut, the fan timer and the latch chip are too. Nothing has been built or measured. Times and levels are starting points, set by resistors and capacitors.

## What the latch switches

When set, it turns off the module's switch, `U6`, `U7`, the charge switch and the 48 V to 12 V converter. ESTOP then goes to stop, because the module has no power.

**Supply:** two sources, joined with diodes, so either one keeps the latch's memory:

- a small linear regulator straight from 48 V, under 1 mA and about 50 mW at most. The port gives 51.6 V steady, and 60 V is the design value. Its short peak isn't calculated yet: assume 100 V for a few µs. Candidate: TPS7A4001, 7 to 100 V, 105 V absolute maximum, 25 µA typical and 65 µA maximum (TI). It gets a series resistor and a capacitor in front.
- a small regulator from the pack side (TPS709 family, 30 V, about 1 µA)

A capacitor holds the latch for more than 1 s without power, so a bouncing contact can't clear it. 100 µF ceramic, about 70 µF at 3 V, holds it for about 13 s at 85 °C **[C]**, longer when cooler.

**Drawn:** `U26` TPS7A4001 from the 48 V input, in front of the switch, and `U27` TPS70933 from the pack, joined by `D22` into `LATCH_3V`, 2.8 to 3.1 V. The audit checked the pins and found one fault: `U26`'s output could end up over its input when 48 V goes, and TI allows 0.3 V. Now `D24` keeps 48 V from pulling the input down, and `D25` lets the output empty into the input. To be measured.

If the regulator doesn't fit, the fallback is to leave the converter running. That needs its unloaded heat, and what happens if its FET shorts while the head is latched off.

## What sets it

| Cause | Condition | Restart allowed when |
|---|---|---|
| Shutdown request | `SHUTDOWN_REQ*` low while the module's supply is good | the 48 V or pack rule is met |
| Too hot, level 2 | sensor above 60 °C | the same, and the sensor is below the restart level |
| Fan | no speed signal for 45 s while the module is on | the same |
| Over-voltage | `VSYS_OR` over 14.0 V in three readings within 0.4 s | **never by itself.** Everything unplugged for two minutes, and the board checked |
| Empty pack | `VSYS_OR` below 7.15 V (`U23`) with no 48 V | the same, and `VSYS_OR` is above 10.3 V. The software then applies its own, higher limit |

**Neck contact broken for an instant, without a pack** (coordinator and audit, 2026-12-22): `U32` latches off while 48 V is still there. The chip drops RUN for 1 s, which resets `U32`, and starts again with all tests. Rules in `tools/latch_rules.rs`, tested in `tools/latch_model.rs`, not on hardware:

- **A retry only if the 48 V reading itself dropped just before,** by 3 V or more, and `VSYS_OR` was under 9.0 V when the module's supply went, or 50 ms later. Any later and it could be an ordinary cut: `U32` opens by itself 29 ms after one at the earliest (audit). Without that it's a `Cut`: off, no retry. `C917` hides breaks shorter than about 0.25 ms at 41 W, so those end in "off" too (bench row 66).
- **Three retries in all.** Running for a long time doesn't give them back.
- **48 V back after 1 to 10 s may be a loose contact.** It starts the head, but uses up a retry. **Away for 10 s or more, or the pack's button (see "The pack's button" below), counts as a person** and gives them back. For the instructions: "Take the head off for 15 seconds, then put it back."
- **The rail vanishes while 48 V stays:** the budget is used up at once. A broken converter, a short, or an over-voltage nobody read then stays off, also after 1.2 s without the contact.
- **48 V there for 4 s and nothing behind the switch:** "48 V is there, but no 12 V", a reason of its own. Off until the memory is gone, like an over-voltage. An open `CHUK_EN` ends here too. A real short gets two tries at most, one if it was there from the start.
- **A flickering contact onto a fault** (audit): three returns of 48 V while the module's supply is still missing end the same way. Before this rule it could switch onto the fault 1,090 times in an hour, now 5 at most in the audit's cases.
- **The same with a pack in** (audit, `cases3.rs`): the pack keeps the module alive, so the rule above never saw it, 1,088 closings of `Q44` an hour. Now `U36` also measures `V12`. Three returns of 48 V without `V12`, or 4 s of 48 V without it: **only the 48 V switch is held open, the head runs on from its pack** and says "48 V is there, but no 12 V. Running on the battery". At most 3 closings in the model over 42 patterns, 4 in the audit's cases, which also count the first one. **A converter that starts and fails again** (audit, `cases4.rs`) counts too: three losses of `V12` with 48 V there, cleared after 60 s of good `V12`. Restarts shorter than 0.3 s with 48 V steady add up to the same 4 s without `V12`. **If 12 V had been up before, only the pack's button ends it** (2026-12-22, it may be a shorted `Q1`), otherwise also 10 s without 48 V. It survives a reset of the chip. **48 V away for more than 10 s is a person, but ten times an hour at most** (coordinator): after the tenth, the next gap holds the 48 V switch open, the head runs on its pack and says "48 V came and went ten times in an hour". Every such return counts, with a good converter too. **A converter that runs for over a minute and then fails while the plug stays in** counts in the same ten (coordinator, 2026-12-22): 9 new starts in an hour at most in the model, then 48 V is held open. Without a pack its first failure already ends in off, until the plug was out for 10 s, and counts as a failed start, next point. Only the pack's button ends it, not time and not a longer gap. The count is in the memory that survives a reset, and then all ten count as just now. It's gone once both supplies are gone long enough, but then the pack was off as well. The head has to show **"press the button on the pack"** (nerv: otherwise nobody knows why the robot won't walk). Without a pack: next point.
- **Without a pack: three failed starts, then off** (coordinator, audit, 2026-12-22). A converter that works for 2 s and fails can put up to 150 W into one damaged spot. Without this rule that came back up to 298 times an hour, because the memory is lost after 13 s. So the count is in the chip's flash (`Starts`, `Log` in `tools/latch_rules.rs`). In the model such a head stops for good after three.
  - **Counted:** the rail went after `V12` had come up, or `V12` never came for 4 s. The second case matters because a damaged converter can draw 105 to 150 W for those 4 s without delivering anything (audit). 48 V has to stay over 29.8 V without a gap from 0.5 s before the stop to 0.5 s after it: `U32` never switches off above 28.9 V, so `Q44` was on for sure. Heat, fan and shutdown requests don't count.
  - **A healthy head isn't counted:** pulling the plug takes 48 V away first or within 0.5 s. The model pulls it at every 50 ms of a start, with the enable contact opening up to 0.4 s earlier, put back or not. And 4,787 starts in a day, none counted. **Two exceptions:** a contact break too short for the 48 V reading (0.25 ms), and `U36` losing its supply in the middle of a start. Each counts once. It takes three without six good minutes in between to stop a head.
  - **This relies on nerv** (agreed 2026-12-22): `HEAD_EN` goes high before or together with port 5, and port 5 goes off if it has to stay low for more than 3 s. No restart pulse under 41 V at port 5. Each pulse onto a broken head counts too, at most one per event.
  - **Almost empty robot:** without a pack the head starts only from 40 V up, 3.33 V per cell. Below that it waits and nothing is counted, so a healthy head isn't locked out. It says "robot battery too low to start the head without its own pack". Once running it may go lower. After a dip under 29.8 V nothing counts until 48 V was over 32 V again, because `U32` may not switch on in between. If the rail is missing for 4 s there, the head switches off uncounted.
  - **Cleared by a person: the pack's button, or service without a pack** (below). After the tenth nothing else helps, not time, not unplugging. Under ten, six minutes of running on 48 V clear it too. Failures further apart than that are fewer than ten an hour anyway (audit). It is the converter's proof that it works, and it takes the two exceptions back.
  - **Shown:** "12 V failed ten times. To try again, press the pack's button".
  - **Flash wear:** ten failures cost no erase, each writes a new word. 10,000 rounds of nine failures and a clear cost 2,000 erases over two sectors, each good for 100,000 **[D]**.
  - **Power cut while writing:** 48 V is there at that moment, and `C890` carries the chip on. If it still happens, the old or the new count holds: a half-written word is worth nothing, and a sector is only valid once its number is written, after the erase. 300,000 events in the model, a third of them cut in the middle: never too high, never lost.
- **48 V swinging between 26.5 and 32 V onto a dead converter** (29.5 and 37 V with the old resistors) (audit, `cases7.rs`): the reading never said "there", so up to 7,200 closings an hour went uncounted. Now, with a pack in, once `V12` is gone and 48 V isn't surely there, `SW_HOLD` stays on until the reading is over 32 V. Then every closing counts: 2 an hour at most in audit's cases and mine. So a neck that stays between 28 and 32 V after such a dip isn't used again until the reading is over 32 V, at worst 33.0 V at the plug. `hold48()` drives the pin, `held()` is only the lasting state and goes into the message.
- **A dip to about 31 V without a pack** (audit, `dip.rs`): counts as a lost contact, the head is back 2.7 s later, three tries in all.
- **The over-voltage trip is tested** (audit: `U42`'s open output or a shorted `R1004` would go unnoticed). `TripTest` in `tools/latch_rules.rs`, once after every start and after every return of 48 V that follows 10 s without it. `U36` pushes `U42`'s input up a little (`OV_TEST`, `R1039`, `D51`), the latch `Q60`/`Q61` has to hold, `Q44` has to open and `V12` has to fall under 6 V. Then a pulse of about 1 ms releases the latch (`OV_CLEAR`, `Q67`). Takes about 0.3 s after 0.2 s of steady `V12` **[C]**. **It checks `Q44` at the same time.**
  - Only before the module gets its supply (`U23` waits 1.7 s or more), or with a pack that can carry the head. **The module gives the go-ahead** on pin 97 (`TRIP_OK_1V8`) as a 10 Hz square wave, six changes in a row; **the program has to hold 50 ms per half period, no edge more than 15 ms early or late** (audit: from 25 ms on, tests break off and start again, and each time the 48 V switch may open and close once more); a steady level is a no, because this pin may idle high while the module boots (audit). It does so, because the latch chip doesn't see the pack's data. Conditions (hart): bit 3 "can take over the head now", coldest cell 10 °C or more, lowest cell over "no new step"; without a measured resistance the table is good enough here. No go-ahead: no test, and **no walking until it has passed since the last return of 48 V.**
  - Failed: 48 V is held off, the head runs from the pack and says why. A latch that doesn't let go reads as over-voltage, head off.
  - A steady level on either pin can't disable the trip, and a toggling `OV_CLEAR` releases the latch once in about 0.7 s at most, in 0.2 to 0.3 s when hot **[C]**. Not seen: a trip point that has drifted up by as much as 30 % at worst, because the push itself varies from 46 to 162 mV **[C]**.
- **Known limit, accepted by the coordinator:** without any power the memory lasts 13 s at worst. After that every count is gone, and a broken converter is switched on once more. The hardware latch `Q60`/`Q61` then has to stop it. Condition: multisim shows that repeated starts don't damage the clamps, the latch or `Q44`.
- **A detected over-voltage is stored in the chip's flash,** no extra part. The next start then refuses, however long the power was gone. Only the pack's button gets past it. It's erased after 60 s of normal running from the neck. TI: 1.62 V, 2.5 mA and 0.3 ms are enough to write it **[D]**, and 48 V is still there at that moment.

### Is `Q1` shorted? Asked before every closing

**The board can tell a shorted `Q1` from a loose contact** (coordinator's order, 2026-12-22). `Q1Probe` in `tools/latch_rules.rs`, in the model, **not measured, not read by the audit.** The same for `U3` shorted from its supply to the coil.

- **How:** `U36` closes `Q44` for 8 ms at most and opens it again. `C905` makes its gate rise slowly, so `VWIDE` gets to 20 V at most and `U32` still blocks the converter: 12.5 V are left across `Q44`, under 2.5 V would be needed **[C]**. With a good `Q1` `V12` stays down. If it rises by 0.3 V, that came through `Q1`. A loose contact can't do that.
- **Three closings with a rise, all in the first start: blocked and stored,** with a pack or without. That takes 1.5 s at most. After one with a rise it takes three clean ones in a row to pass.
- **Harmless:** `Q44` opens as soon as `V12` moves, so `V12` reaches 5.4 V at most, where the latch trips at 13.27. `Q44` takes 45 mJ at most per closing, a whole start onto the short took 49 to 97 **[C]**. The converter never runs onto the short.
- **Every tolerance corner in `tools/q1_probe_model.rs`,** 576 of them, TI's limits for gate current and threshold: found in all of them up to 1 kΩ, with three to five closings. A good `Q1` always passes at the first closing. The whole question costs a good start about 1.2 s.
- **When:** at every start once `RUN_OK` is full, and with a pack after each `Q15` test. `SW_HOLD` stays high until the answer is there.
- **A clean answer needs proof that `Q44` really closed** (audit's hole, closed 2026-12-22): `U36` now reads `VWIDE` too (`R1143` to `R1145`, `C999`). 40 ms after the closing it still has to be at 1.5 V, a good board has 3.0 V or more **[C]**. If not, the closing doesn't count: again after 1 s, four in all, then a failed start. In the model `CHUK_EN` came at any millisecond of the question with `Q1` shorted, 2,972 cases: three short closings at most, never fully on.
- **`VWIDE` reading over 5 V above the 48 V counts as broken** (`R1145` open, audit): no proof, own text, a failed start.
- **After "good" the converter has 12 ms to lift `V12` to 3 V,** counted from when `Q44` is surely on, known from the last step. Before, it was up to 4 s.
- **`Q1` and `Q2` both shorted** look the same as a `Q44` that didn't close: `VWIDE` is empty. See below.
- **Not seen:** a `Q1` that breaks between "good" and the full closing, and one that only conducts within the last half volt under the neck voltage. Then the limits below and the over-voltage trip act.
- **`C905` open looks like a shorted `Q1`:** `Q44` closes too fast. So the service text says "`Q1`, `U3`, `C905` or `Q76`".

**One failed start with `Q1` and `Q2` both shorted, 58 V (coordinator's question):** all tolerance corners in `tools/q1_probe_model.rs`, four closings, 1 s apart. **[C], nothing measured, `Q44`'s safe area read by the audit, see below, not run by multisim yet.**

| Short to ground | Heat in the short, whole start | `Q44`, one closing |
|---|---|---|
| 5 mΩ | 0.7 mJ | 34.5 mJ |
| 5 Ω | 45 mJ | 88 mJ |
| 15 Ω, the worst | 244 mJ, 24 W at the peak | 126 mJ |
| 60 Ω | 77 mJ | 71 mJ |

- **Hottest part:** `Q44` takes 28 W for 8 ms at most, 0.8 °C/W to its case (TI): up to 22 °C over the board. A shorted `Q1` or `Q2` 24 W and 1.5 °C/W: up to 36 °C. With the board at 85 °C that's 107 and 121 °C. If only a small spot of a broken chip conducts, that spot gets hotter. It's broken already.
- **Cold again before the next one:** a start puts 0.75 J at most into both together. Over the shortest pause, 5 s, that's 0.15 W on average, a few degrees. Three starts: under 2.5 J.
- **Refused up to 5 kΩ in every corner tried,** since the question goes up in steps.
- **Before this change it was not harmless:** a short of some 21 to 26 Ω drew up to 160 W for 4 s without reaching `U32`'s limit.
- **Still open:** a double short that only conducts within the last half volt under the neck voltage: 2 J. **Not shown to be harmless.** See "The open case" below.

### The open case: a double short that only conducts above some 20 V

**Three failed starts, not ten, since 2026-12-22.** The coordinator allowed ten as provisional: "until audit and multisim have checked the short that only conducts above about 20 V and `Q44`'s safe area. If either isn't shown harmless, it goes back to 3." audit has checked the first and doesn't accept it as harmless. The number is one named value, `STARTS` in `tools/latch_rules.rs`. **The price:** a neck contact that is loose for half a minute can lock a healthy head until service has looked at it.

**Now the question goes in steps up to the full voltage of the neck** (audit's idea, coordinator's yes to one more FET, 2026-12-22). After the clean 8 ms pulse `Q44` closes until `VWIDE` is at 20 V, then 25, 30 and so on up to the neck voltage, at the top three times more, 4, 8 and 12 ms longer. Each time it opens, and `VWIDE` has to hold: 0.5 V lost at most after 3 ms, 7 % after 40 ms. A fall ends it at once: a failed start. Only "held, but never got there" is repeated once.

- **`Q76` holds the converter off meanwhile** (`WB_HOLD`, PA7). `U32`'s own block ends at 2.5 V across `Q44`.
- **It never waits for a voltage longer than the gate needs.** Without that a short that holds `VWIDE` just under the target drew up to 35 J in the model.
- **The dividers for 48 V and `VWIDE` are both 0.1 %,** so the two readings are about 0.5 % apart **[C]**.
- **12 V gone while 48 V is there:** after 10 ms `Q44` opens and the question starts again, with a pack too. Before, a 26 Ω short that came up while running drew 130 W for up to 4 s, about 520 J.
- **A neck voltage that moves says nothing** (audit, 2026-12-22). Moved by more than 0.3 V during a step: open, same step again. After 8 of them or 5 s: "supply not steady", open for 20 s, then 40, 80 and so on up to 10 minutes. **Not counted,** but the tenth round in a row is: a short could move the neck itself. In the model good parts never failed with the neck sagging by up to 6 V. **At 5 sags a second or more they don't get through,** the head then waits. How steady the neck really is has to be measured (bench row 124).
- **Cut off in the middle by a bad contact:** not counted. From the third time on growing pauses, 40 s first, then doubling: **ten in the first hour in the model,** the coordinator's limit. The number is reported.
- Costs a good start about 1.5 s, 1.8 s with a sagging neck. If `VWIDE` is still charged, up to 3.5 s more.

Whole start, neck at 48 and **61 V** (`U32` switches off at 61.4 to 68 V), 12 V never comes, a thinned set of corners **[C]**:

| The short conducts above | Found before the full closing | Heat in the short, worst | Highest power |
|---|---|---|---|
| 10 to 26 V | always | 0.16 J | 42 W |
| 30 to 45 V | always | 0.5 J | 109 W |
| 48 to 59.5 V | always | 0.8 J | 128 W |
| 60.5 V, half a volt under the neck's | 83 of 104 | **2.0 J** | 37 W |

**What's left:** a short that starts to conduct within the last half volt under the neck voltage of that moment: 2 J, acceptable to the audit on paper. **If the neck sags during the question and rises later, that half volt becomes the size of the sag:** in the model 12 of 1,440 such cases got to the full closing, 2.1 J at most in 20 s.

**`Q76` itself broken:**

- **Shorted,** or no signal: the converter never starts. Noticed at the next start, "doesn't start".
- **Open:** the converter starts during a step, `V12` moves, `Q44` opens at once, `V12` 6.2 V at most in the model. Three times, then blocked like a shorted `Q1`. The service text names it too.
- `WB_HOLD` stuck low is the same as open. Stuck high is the same as shorted.

**`Q44`'s safe area, read by the audit:** 28 W at 58 V is 0.48 A. TI's typical curve gives about 0.57 A for 10 ms at a case of 85 °C, so **about 1.2 times.** Condition: no closing with the board over 85 °C at `Q44`. For the steps up to 61 V the audit counts 1.1 to 1.2 times. multisim runs the 15 Ω case and the worst step hot, several in a row.

**What's near these parts if one burns through:**

- **`Q1` and `Q2`** sit on the back of the board (x 23.5, y 30 and 34.6), 14.6 mm in front of the neck motor's metal case (skul, layout being redone). `Q44` goes on the back too, on the same level or lower, away from the cells, not opposite a cell's end (skul, hart), 12 mm or more from `Q1`. The SSD lies on the same side near `Q1` and `Q2`. **That has to be solved in the new placement.**
- **Plan with 130 J:** 130 W until nerv cuts, 1 s at most. hart needs that: after 10 s the heat could warm a cell by up to 33 °C.
- **With nothing in between:** no plastic, cable or cell within 20 mm if the heat goes evenly to all sides, **27 mm straight in front of the parts.** 20 mm doesn't fit (skul).
- **So a wall:** 9 mm of space from the parts, 2 mm mineral board towards them, 0.5 mm stainless steel, then 3 mm of air to the cells (hart, `battery/HEAD_LFP.md`, section 4). No seam or hole in front of the three parts.
- **How hot the steel gets [C]:** without the mineral board 135 °C more at 9 mm if the heat goes evenly, about 270 °C straight in front. At 5 mm 430 °C or more. My first figures, 70 and 215 °C, were averages over a large patch and too low (found by hart).
- **Not in these figures:** a jet of sparks or molten metal onto one spot, and burning board material. **Only a test can show that.**

**If `Q44` itself is shorted, only nerv can cut the 48 V.**

- nerv's port 5 is planned to trip at 3.45 to 3.9 A after 0.14 s or more, faster at about 8 A (proposed by nerv, not tested).
- **A short that draws less isn't cut by anything:** 26 Ω draw 2.2 A at 58 V, about 130 W, for as long as the neck is live. **That is a real gap** until nerv's rules are written and tested. It takes three broken parts, but a burning `Q1` could take `Q44` with it.
- `Q44` stuck on is found at every start (trip test) and stops the start. Nothing on this board can then take the voltage away.
- **First line, no part here (nerv, on paper, two rules in its program):** over 90 W for 50 ms, or more than 0.3 A while the head reports "48 V held off" or says nothing at all: port 5 off, and it stays off. nerv measures both itself, so it doesn't matter whether our 3.3 V is there.
- **Not enough alone:** both are one program in one processor. A lower fixed limit in hardware can't tell the fault from a healthy head: 2.2 A is what a head draws at 33 V.
- **Second line, in hardware: ordered by the coordinator for the first version of both boards** (2026-12-22, hart wants it before any cells). **Proposed below, not drawn:** nerv has to agree, multisim checks the 1 s, audit reads it, then it's drawn.
- **Test at every start** (nerv agrees): nerv switches port 5 off, sees it fall under 10 V, the head confirms. It has to come before the computer starts, because a head without a pack loses its supply.

#### Proposal: the head asks nerv to cut its port, in hardware

**Signal: `SEAT2` to ground, `SEAT1` stays good** (nerv's proposal, `99fcb679` on #50, better than my first one with `SEAT1`). nerv's hardware switches port 5 off after 3.3 ms at most and locks it after 20 ms. Its program can't clear the lock. **The neck motors stay on,** if the audit agrees. `SEAT1` to ground stays "gas". A broken wire reads 3.3 V there: port off, but no lock.

**Third version, 2026-12-22.** The audit has read the second and agrees on paper, not signed, once the two changes marked below are in. It needs `Q78`, the second FET behind `Q44` ([PEDESTAL.md](PEDESTAL.md)), and measures at `SW_MID`, the point between the two. **Fourth version, same day:** the audit's four changes from reading `Q78` (`eda72549`) are in, see "Changed in the fourth version". Not signed.

**When:** `Q44` is told to be open, the neck has more than about 28 V, and `SW_MID` still has more than **20 %** of it. All that for **0.25 to 0.41 s** without a gap.

**Why 20 % and not 85 % any more:** `SW_MID` has almost no capacitance and its own 22k to ground, so with a good `Q44` it's empty after about 20 ms. `VWIDE` took up to 0.36 s to fall under 85 %. **The low limit also catches a `Q44` that is only half shorted,** the larger gap the audit found (5 Ω in it, 26 Ω behind: 84 %, never cut). And the timer can be shorter than the 787k the audit asked for.

| Part | Job |
|---|---|
| `U57`, LM2901B, four comparators | 1: `SW_MID` against 48 V. 2: 48 V over 28 V. 3: the timer. 4: `SW_ASK_N` low holds the timer empty |
| two dividers, 2 × 475k with 130k and 23.7k | they meet at `SW_MID` = 0.20 × 48 V |
| **22k** from `SW_MID` to ground, split in two | empties it, also with 100 µA each leaking through a hot `Q44` and `Q78`. 0.15 W. With 47k that tripped falsely (audit) |
| 10 V zener behind **2 × 4.7k** from `V48F` | its own supply, in front of `Q44`. No 12 V, no 3.3 V, no `U36` |
| 365k and 1 µF | the time. Comparators 1, 2 and 4 hold it empty |
| two small FETs in series, gates at `SW_UV` and `RUN_OK`, 1M in front of the second. They pull `SW_ASK_N` down, **100k to 10 V and 220k to ground** lift it | low **only while both say "closed".** One of them gone is enough to count as "told to open" (audit) |
| **`SW_ASK_N` also goes to `Q78`** | **opens `Q78` together with `Q44`** (audit), through a small FET of its own, see [PEDESTAL.md](PEDESTAL.md). 6.0 to 7.3 V when high **[C]** |
| `Q77`, Infineon BSS123N, 100 V, 10k at its gate, 1k at its drain | pulls `SEAT2` down, to 0.3 V |
| **2.2 µF and 100k** at the gate, behind a diode (were 220 nF and 1M) | keeps pulling for 78 ms or more after the 48 V has gone, half the capacitance left (multisim). nerv needs 50. **At most about 0.6 s [C]** |
| 3.3 V zener in the gate's path | `Q77` stays off while the supply comes up |

- **`Q46` open or `Q53` shorted:** `RUN_OK` goes, `Q44` stays on by one fault, `SW_UV` stays high. The first version took that for "wanted". Now it's cut, about 0.1 s later because `RUN_OK` falls slowly.
- **Why `Q78` has to be told:** with full capacitors behind it only 2 mA flow back, far too little for a driver chip to notice. Those capacitors are dropped now, but `VWIDE`'s own 14 to 20 µF would do the same for about 0.5 s. `Q78` would stay closed, hold `SW_MID` up, and **a good head would cut and lock itself at a normal switch-off** (audit). The model shows it now.
- **`SW_ASK_N` broken:** stuck high: `Q78` runs on its body diode and the timer runs while `SW_MID` is up, so the port is cut. Stuck low: no cut any more, the start test finds that. Open only at `Q78`: the false cut above.
- **One of the two small FETs shorted:** nobody notices, then only the other signal counts. Tested at service.
- **The 1M is needed:** without it a shorted FET could feed `RUN_OK` from the timer and keep the head on.
- **With `Q1` burning and 3.3 V gone** it still works: `RUN_OK` goes.
- **In the model** (`tools/stuck_model.rs`, 2,592 corners, with 10 MΩ of dirt across the timer): trips after 251 to 413 ms, 30 to 61 V, with 0 to 20,000 Ω left in `Q44`, as long as that's less than about four times everything behind it, also with the neck sagging by 4 V. nerv's cut comes on top: 3.3 ms.
- **No trip in the model:** normal opening from any voltage, neck sagging or falling 10 %, plug pulled, port 5 off, 48 V back after 0.1 to 2 s, bouncing contact, `Q1Probe`'s steps, normal running.
- **False trip only through a broken part:** `U57` itself, its timer, or **`Q78` shorted while the head runs:** then `VWIDE` holds `SW_MID` up after opening, and the first normal switch-off cuts and locks. Safe, and the head needs service anyway, but the message has to name `Q78`.
- **How much heat until the cut:** nerv's fixed limit lets 3.45 to 3.9 A through, so up to 226 W at 58 V, not only the 130 W of the 26 Ω case. At 0.41 s that's about **95 J. With the first version's 0.93 s it would have been 210 J, more than the 130 J hart plans with.**
- **Level:** 0.3 V, and 0.25 V of ground lift on top is 0.55. nerv's lock now takes anything under 0.8 V (`30621fa7` on #50, audit); the next real level is 1.29.
- **Heat:** 0.03 to 0.28 W in the two 4.7k, always.
- **`Q77` stuck on:** the head never gets 48 V. **Leaking:** `SEAT2` moves by 5 mV per µA, its window is 1.50 to 1.90 V; onsemi's 60 µA is for 125 °C and 100 V.
- **Covered by the heat line, if bench row 134 shows it** (audit, 2026-12-22; one condition missed and it's open again), **not by this cut:** `Q44` half shorted with much less behind it, under about a quarter of its own ohms. 20 Ω and 1 Ω draw 2.8 A, 153 W in `Q44` itself. Only nerv's program sees that (90 W for 50 ms, or 0.3 A while the head says "off"). **`U36` can't help there** (audit): `VWIDE` is only about 3 V then. Two faults, accepted by the audit as a named gap.
- **Neck motors with a head without a store:** the port goes, the head is dark, `ESTOP` lets go and nerv stops port 6 as well. **So on the first heads the neck goes limp,** because port 6 is off (audit). The coordinator has accepted a limp neck.
- **With 48 V gone it has no supply, and needs none:** then the neck feeds nothing. **A part burning from the pack is not its job,** only hart's switches can end that.

**`C905` becomes 4.7 nF with `Q78`** (`tools/q1_probe_model.rs q78`, 0 failed), see [PEDESTAL.md](PEDESTAL.md).

**The heat line shares `Q77`,** see [HEAD_POWER.md](HEAD_POWER.md), "First version".

**multisim's runs (2026-12-22, rose `e93babae`, from the table above, not from a netlist, predicted):**
- **Stuck `Q44`: cut in 108 of 108,** after 259 to 413 ms, 93 J at most. The 95 were my own figure, hart plans with 130. The named gap (20 Ω with 4 Ω behind) is there.
- **No false trip in 328 runs. One left: 48 V that rises over 1 s or more.** The 3.3 V zener leaks 5 µA, that's enough for `Q77` with 1M at its gate: `SEAT2` low in 48 of 48. Up to 0.1 s of rise: none.
- **Changed, and run again (multisim, rose `ab1a61e8`): 100k instead of 1M at `Q77`'s gate, 2.2 µF instead of 220 nF.** 5 µA then make 0.5 V, `Q77` needs 0.8. **No false trip in 360 runs, 0.1 to 10 s of rise. Stuck `Q44` cut in 1,296 of 1,296 after 260 to 444 ms, 100 J at most,** hart plans with 130. In a 10 s rise `SEAT2` dips to 1.63 V, 1.29 with half the capacitance: over nerv's lock (0.8 V), but under its window (1.50 V), so port 5 would go off once. nerv's port rises in ms, so only a slow bench supply does that. It keeps pulling for 0.15 to 0.24 s with a fresh capacitor and 0.08 to 0.12 with half of it left **[C]**, nerv needs 50 ms. **Not run again with the new values:** opening, sagging, bouncing, steps, running. That comes from the netlist.
- `Q78` opens within 0.15 ms, also with `SW_G` stuck high.
- **Part of the table from now on, as multisim assumed:** the timer is emptied through 1k, 22k pull-up at its output, 100 nF at the 10 V rail, comparator 4 at 2 V, comparator 2 at 27.8 V.
- **Not simulated:** `U32`'s power limit with `VWIDE` already full.

**Drawn, 2026-12-22, in `nogn.loon`:** `U57`, `Q77` to `Q81`, `D71` to `D75`, `R1151` to `R1179`, `C1000` to `C1002`. Not placed, not routed. **Nothing counts before multisim has run it from the netlist and the audit has signed.** Found while drawing, new against the table above:
- **`Q79`, the small FET at `SW_UV`, is a DMN62D0U, not an FDV301N:** `SW_UV` can reach 8.9 V when one resistor there is shorted, and an FDV301N takes 8 V, and only 0.3 V the other way round.
- **`D74` at `Q78`'s gate is 15 V, not 12:** `U32` drives up to 12.6 V, a 12 V zener would conduct all the time. The gate takes 20 V.
- **`D30` moved to `SW_MID`,** because it protects `U32`'s OUT pin.
- **`D71` open:** the rail goes up to about 46 V, `U57` takes 38 and `Q81`'s gate 20. The cut is lost, the start test finds it. **Accepted by the audit only if that test's program exists and a failed test means no start.**
- **`Q77` and `Q81` are Infineon's BSS123N,** not onsemi's: 5 µA at most at 100 V and 150 °C, onsemi allows 60 at 125 °C. With that `U32` couldn't hold `Q78`'s gate up (audit, [PEDESTAL.md](PEDESTAL.md)).
- **`R1151` and `R1152` take 1 W each:** one shorted, the other carries 0.41 W at 54 V and 0.49 W at 58 V for good (audit). **For the layout:** `D71` stays away from both and on a board of at most 105 °C there, also with one of them shorted. To be measured on the first board (audit).
- **The 27.8 V are really about 26.2 to 29.5 V,** because `D71` is 9.4 to 10.6 V. **Those are for 25 °C:** it moves by up to 8 mV per K (Diodes), so from -10 °C to a hot board it's more like 25 to 31 V **[C]**. The robot's battery ends well above that. With `U57` at 1.6 mA the rail sags under about 28 V and the limit sags with it, so **the cut may stay active down to about 23 V** (audit, on paper). No harm seen in that. multisim runs 20 to 30 V with `U57` at 0.8 and 1.6 mA.
- **`Q79`'s gate may leak 10 µA at 20 V** (Diodes), its sheet says nothing at 2.5 V. 1 µA at `SW_UV` moves the switch-off by 0.07 V of neck, 10 µA by 0.7 V (audit). [BENCH.md](BENCH.md) row 135.
- **Static at the neck's bare contacts (audit, 2026-12-22).** The BSS123N is class 0, under 250 V (Infineon, page 1), and hangs on `SEAT2` through only 1k.
  - **`SEAT2`: `D76`, SMBJ58CA, both ways.** Lets 58 V through for good, conducts from 64.4 V, 93.6 V at 6.4 A (Vishay 88392) **[D]**. In front of the 1k, so `Q77` then sees tens of mA for some 100 ns **[C]**.
  - **Not one-way:** with the neck's ground open and 48 V there it would push the head's supply into the seat wire.
  - **nerv's window:** 1 µA moves `SEAT2` by 5 mV. nerv allows 10 µA at the hottest board temperature. The sheet gives 1 µA at 58 V and 25 °C, the wire has 1.65 V. **Its filter:** about 250 pF, read from a curve, adds about 1 µs to 220 **[C]**. **nerv agrees to both** (`203cafb7` on #50).
  - **`ESTOP`: no clamp, on purpose.** `Q800` is protected to 1 kV (Diodes) behind 2.2k, so static can break it, and `Q59` in series with it. **But a clamp to ground that shorts would read as "run" at nerv,** a single fault that takes the head's stop away. Two in series only postpone that, nobody would notice the first one. **Agreed by the audit (2026-12-22), on three conditions:**
    1. **The start test runs after every seating and every power-up,** not once a day. `Q800` and `Q59` each alone, nerv sees "stop" each time. No arming before. A missing answer counts as failed.
    2. **The test's program exists before anybody relies on the head's stop.** Until then the stop is a second switch outside the head.
    3. [BENCH.md](BENCH.md) row 136.
  - **`SEAT1`: nothing needed today,** only a resistor hangs on it. Once `U37` reads it: **two resistors in series, 240k or more each** (nerv, 2026-12-22), and a clamp at the pin. One shorted could otherwise let a pin stuck low pull it to 0 V, which nerv reads as gas. The pin is never driven, and the level moves by 1 % at most, also with `U37` without supply: 0.7 % with 480k into 0 V **[C]**.
  - **`CHUK_EN`: nothing needed.** 10k, then 22 nF and `D62`. Even if static jumps over the 10k, 8 kV from 150 pF only charge the 22 nF to about 55 V, and `D62` holds that down **[C]**.
  - **CAN:** the TCAN1042HGV takes 15 kV unpowered at its bus pins (TI). **Ethernet:** 100 nF and `D52`.
  - **`D76` shorted:** `SEAT2` at 0 V, port 5 off and locked. **Open:** nobody notices. Accepted by the audit, because the start test finds a broken `Q77`.
- **Pins checked by the audit (`bbeed9b8`), circuit not signed.** Placement waits for multisim's run from the netlist.
- **Start test:** `U36` pin 17 over `D75` and 1k. Program not written.
- `U57`'s open outputs leak 0.1 µA each at most (TI), too little to move the timer.

**Changed in the fourth version (audit):**
- **`SW_ASK_N` was too low for a BSS123.** onsemi only gives its resistance from 4.5 V, and its threshold goes up to 2.0 V at 25 °C, more in the cold. The old values came down to about 1 V at 28 V of neck, because the 10 V rail sags there with up to 1.6 mA for `U57`. Now 6.0 V or more from 26 V on, with 5 µA leaking out of the two small FETs. So the 6.2k had to become 4.7k too.
- **1M in front of the BSS123's gate** (my addition): shorted from gate to drain it lifts `SW_ASK_N` to about 10 V, not to 48. The two small FETs take 25 V.
- **`U32`'s OUT pin goes to `SW_MID`,** not to `VWIDE`. Its power limit measures `Q44` there. While it's off it adds up to 60 µA through 1 MΩ inside the chip, that's in the model.
- **The path through 10k and the zener** hangs on `SW_MID` beside the 22k while "told to open". Together about 6.9k, and they count as "behind `Q44`" too. 5,000 Ω in `Q44` show 58 %, 20,000 Ω 26 to 27 %, still over the 20. With the BSS123 open it trips just as well.

**Test at every start.** nerv would like a pull of under 10 ms while port 5 is off. **That doesn't work:** this circuit has no supply then, and once it pulls it goes on for 128 ms or more. My counter-proposal: nerv switches port 5 on with `EN` low. `U36` sees 48 V without `EN` for 0.3 s, after at least 1 s without 48 V, and lifts comparator 1's input from its spare pin 17 through a diode and 1k. The real timer, output and `Q77` then run, and nerv has to see port 5 fall within 0.9 s by itself. After that nerv switches it on again with `EN` high. Didn't fall: no start, message. Only the upper divider on `SW_MID` isn't in that test. **nerv and the audit agree** (`30621fa7` on #50). No answer from the test: no walking. **Doesn't work without nerv's program.** The conditions:
- only the lock ignores `EN` low, port 5 goes off all the same
- after a fault nerv never takes `EN` away before the lock has had its second
- `SEAT2` low with `EN` low outside the test: nerv writes its flash lock
- `EN` broken in the cable: the head starts the test while nerv has `EN` high, nerv locks. The message names the cable
- nerv tests the lock itself separately
- **After the test nerv waits until `SEAT2` has been back in its window for 100 ms** before port 5 goes on again, because the head can hold it low for up to 0.6 s. Not back after 1.5 s: failed, no walking. Until then the low `SEAT2` belongs to the test and isn't written to the flash lock, and `HEAD_EN` stays low (nerv, 2026-12-22)

**Port 5 off because nerv cut it** looks like a pulled plug here, so it isn't counted as a failed start. That's only fine because the port stays off until a person has looked (audit).

**Blocked means:** `Q44` stays open. With a pack the head runs on from it, says "`Q1`, `U3`, `C905` or `Q76`, service needed" and can't charge. Without one it's off. **Nothing a user can do ends it:** not the button, not the plug, not time, not a power cut (300,000 events in the model, a third cut in the middle).

**A locked head refuses by itself on any neck** (coordinator's condition for leaving out "ok" first on the robot, read from the circuit 2026-12-22):

| Locked because of | Where it's stored | Refuses by itself |
|---|---|---|
| `Q1` shorted, three failed starts | `U36`'s flash | **yes.** Two ways at once: no wave, so `Q46` holds `Q44` open, and `SW_HOLD` does the same through `Q66`. A blank or hung chip makes no wave either |
| flash blank or damaged | | **yes, since today.** Before, that read as a new chip and freed a locked head. Now only service ends it, and the programmer has to set up a new chip |
| `Q44` stuck | nerv's flash, and found again by the start test on any other neck | not by itself: 48 V goes through for up to 0.41 s, then nerv cuts |
| gas | hart's pack, over `SEAT1` | only while the pack still has the energy to hold the line. **Not drawn yet** |
| hard knock | nowhere yet | **no.** The sensor only reports to the computer. Comes with the battery. **Until then gryp's mechanical mark counts, and a person looks at it before every start** (coordinator) |

**Service clears it without a pack,** in this order: head off its neck and pack, `Q1`, `U3` and `C905` checked, ohms measured from `VWIDE` to `WB_SW`. 10 kΩ or more: write that figure with a programmer on `TP1` to `TP3` (`Log::service`). Less isn't accepted, and nothing is written if nothing is blocked. The next start asks again by itself, so a wrong figure only leads to the next block. The same step ends the three failed starts. **With only one or two on the count it does nothing:** those go away after six minutes of good running. The programmer's tool isn't written.

**A head that's off says why: `D70`,** yellow, blinks while 48 V is there: 1 waiting (pause, or robot battery too low), 2 three failed starts, 3 over-voltage, 4 `Q1` shorted, 5 another reason. It hangs on `L48_OUT`, so it can't empty `C890`. **It has to be visible from outside without opening anything** (coordinator, 2026-12-22): a clear light guide, about 3 mm, sealed, flush with the shell (skul). So `D70` goes to the back edge of the board, low, in the new placement. While it flashes and shortly after, the program ignores "hot": it shares `TEST_HOT1`, which pulls the comparator's input (audit). Without 48 V it's dark. nerv only sees that the head doesn't answer.

**Failed starts that could be a loose contact: three (above), with a pause of 5 and 10 s between them.** With a higher limit the pause goes on doubling, up to 10 minutes. Only without a pack. After a power cut the same pause runs again from its beginning.

- **A reset or power cut gives no new tries** (coordinator, 2026-12-22). `U36` writes "try" to its flash before `Q44` closes, then "failed" or "worked". A try left open by a reset counts as failed. If the entry can't be read back, `Q44` stays open. In the model: chip reset at any moment of every start, memory lost, pause skipped, three starts at most. With the rule taken out the same test fails.
- **After the last one only service unlocks it,** with a pack too: the head then runs on its pack and can't charge. The pack's button clears nothing here any more.
- **Before the last one,** six minutes of good running on 48 V clear the count.
- **A loose contact doesn't use them up** (coordinator, 2026-12-22):
  - `U36` reads the plug's enable contact on a pin of its own (PA8, `R1150`). Open, or 48 V under 29.8 V, within half a second of the failure: the contact, not counted.
  - After any drop, any jump of over 3 V or an open enable contact, a head without a pack waits until the supply has been steady for **3 s.** That goes for every plugging in as well.
  - Supply steady and nothing holds behind the switch: counted. Unclear, such as a break too short to read: counted.
- **What the user has to know after the lock:** with a pack the head says it. Without one it can't speak, and nerv has only a printed label with seven codes. kore's label has the text for it (rose#229). **The neck plug is never pushed in or pulled with 48 V on it.**
- **A pulled plug isn't counted,** except when `U36` itself loses its supply or resets in the middle of a start.

### The pack's button

**Not on the first board (2026-12-23), see `BATTERY_BLOCK.md`.** Only service clears what the button would.

**Only the pack's message counts as "a person pressed it"** (hart and audit, 2026-12-22, on paper; `Button` in `tools/latch_rules.rs`, in the model, not read by the audit yet). Before, any return of the pack's voltage after 1 s counted. But the pack also comes back after a watchdog restart or when voltage wakes it, and a very low pack has no output to come back with: it could have stayed locked out for good.

- **In the message:** a number that goes up with every real press, "this start came from the button" (for 60 s), "too low for output". Two equal frames in a row, and the number has to differ from the stored one.
- **Pack with output:** its voltage must also have been gone for 1 s and come back within the last 10 s. **Too low:** the message is enough, but only while the contact has no voltage.
- **A hold stores the number as it is then,** so an old press never clears it. `U36` itself without supply counts as "gone", so the first press on a cold head counts if a number is stored. If none is, the first number is only the starting point: one more press.
- **It applies to everything that waits for a person, but not to a `Q1` found shorted or three failed starts (above):** 12 V that came and stayed away, over-voltage, ten gaps in an hour, the count of cuts, charging.
- **With only 48 V there** the pack drives the data line high (hart). `D69` keeps that out of our dead 3.3 V. `U36` gets about 3.1 V **[C]**.
- **`Q15` shorted:** the contact takes up to 1.35 s to fall under 6.0 V **[C]**. hart keeps the output off for at least 4 s.
- **Texts:** "Switch the pack off and on with its button". No frame for 3 s: "No message from the pack". Too low: "Put the head on the robot first, then press".
- **Data line broken: nothing can be cleared,** and nothing charges. Service clears it over the programming pads. The computer can't.

**Does the rail fall fast enough? Yes [C].** From 12.3 V to 9.0 V, with 70 to 227 µF (after voltage loss, or nominal plus 20 %): 0.06 to 0.19 ms at 41 W, 0.5 to 1.6 ms at 5 W, 40 ms at 0.2 W. The reading's own filter adds 8 ms. The limit is the next step, 50 ms. At 0.2 W it just misses that and the head stays off. The module only loses its supply at 7.15 V (`U23`), so by then the rail already reads as gone.

**No supply at all, for longer than the memory lasts:** with both 48 V and the pack gone, the latch forgets, after about 13 s at 85 °C and up to a minute or so when cool (calculated, not measured), and the head starts fresh when a supply returns. **This is also how a person clears it: unplug everything, wait two minutes, plug in again.** It clears the count of hardware cuts and report mode too. It can't start a hot head, because the temperature sensor is checked at every start. A gap of over 1 s that is too short for that counts as a normal return of the supply and clears nothing else.

**After a heat stop** the pack stays off until its button is pressed (hart, rose#98). A charger never restarts it.

**Second heat stop in a row:** the module boots only to report, then waits for a person.

**48 V rule:** 48 V arrives after at least 1 s without it. **Pack rule:** the pack's voltage arrives after at least 1 s without it.

## Power-up

1. The latch supply rises first. The latch starts in "run".
2. The converters still wait for `U23`'s delay, 1.7 s at least. It starts when the latch says run, because `U23` is supplied from `SYS_PU`.
3. **They also wait until the sensor reads below the restart level.** This doesn't depend on the latch's memory, so a hot board never starts, even after a total power loss.
4. The module's supply comes up. From then on `SHUTDOWN_REQ*` counts.
5. `SYS_RESET*` goes high, and `U6` and `U7` start.

**A broken sensor must read as hot,** both open and shorted.

**Restart level:** below 57 °C. skul has to say how far.

## ESTOP

**What it does on the robot (coordinator):** asserted, broken or silent all mean stop. nerv cuts the neck motors in hardware. On the limb ports nerv first lowers the robot with damping, and a separate timer on nerv then cuts them even if its firmware hangs. The physical E-stop button is separate.

ESTOP is at "run" only while edges keep arriving from the module, and the board's own supply is good. It goes to stop 100 ms at most after the last edge, at every tolerance. So the typical time has to be about 70 ms, and the software has to toggle at least every 20 ms.

The software toggles it only when the motion control loop completes a cycle.

**Drawn:** `U25`, a SN74LVC1G123. Each rising edge from the module (pin 87) restarts a 61 ms pulse, 37 to 90 ms at the extremes **[C]**. No edges means stop, whether the line is stuck high, stuck low or the 1.8 V is gone. The software needs one rising edge at least every 20 ms. The audit's pin check passed. TI gives no minimum pulse, so the 37 ms is only my estimate: measure a few boards.

**One edge is enough for up to 90 ms of "run".** Pin 87 is GPIO00, which NVIDIA's dev kit uses for USB power, so boot software may drive it once. A dip on the 1.8 V while the line is high does the same. So nerv must see "run" for clearly longer than one pulse before motors may enable: 150 ms proposed. Still to check: the pin's state at reset, whether its own pull-up beats `R873`, and `U25`'s output on a scope at power-up.

## Heartbeat microcontroller

Coordinator's rules, 2026-12-22. **Drawn, pin check still to come.** nerv and rose may still object with numbers.

1. If the module is quiet, the robot sits, even when the microcontroller is fine. It must never hide a hang.
2. Limit: nerv knows within 50 ms while the motors are enabled, message included, as for a silent head. So this chip stops at 40 ms (coordinator). rose plans a 5 ms loop with a longest pause of 20 ms. If the full-load test shows longer pauses, the measured spread goes to the coordinator; the limit isn't simply raised.
3. "Alive" is a counter from the control loop itself. It advances only when the loop has read fresh sensor data and sent its commands. A separate timer or thread doesn't count.
4. The microcontroller drives ESTOP too, at "run" only while that counter is fresh. Blank, missing, resetting or hung means stop, by the hardware's resting state and its own watchdog.
5. nerv decides the action: the stored sit first, with its backup timer behind it. No instant power cut from this signal.
6. No restart by itself. A person has to enable again, even if the module comes back.
7. Each message carries the counter, how long the module has been quiet, and a checksum.

### As drawn

`U37`, ST STM32G0B1KBU6, 5 × 5 mm, 32 pins, 15 of them spare. Rules in `tools/heartbeat_rules.rs`, the same file for the tests and the chip. Tests: `tools/heartbeat_model.rs`, all pass.

| Pin | Net | Use | Without a program |
|---|---|---|---|
| 18 PA8 | `HB_RUN` | second ESTOP switch, `Q59`, through a pump: 20 kHz = run | any steady level: stop |
| 1 PB9, 32 PB8, 29 PB5 | `HB_CTX`, `HB_CRX`, `HB_STBY` | own CAN transceiver `U40` | `R972` high: bus quiet |
| 26 PA15 | `HB_COUNT` | the control loop's counter, serial from module pin 203 through `U38` | input |
| 7 PA0 | `HB_ESTOP` | reads the ESTOP line itself through 470 kΩ (nerv pulls up with 33 kΩ) | input |
| 8 PA1, 16 PB1, 17 PB2 | module's ESTOP toggle, 48 V good, module supply | measured | input |
| 15 PB0 | `HB_LATCH` | the latch chip's report, through `U39` | input |
| 2 PC14 | `HB_CLK` | 24 MHz, ±50 ppm, from `Y37` | input |
| 28 PB4 | `HB_LED` | LED | off |
| 24, 25, 6 | `TP6`, `TP7`, `TP8` | programming | chip's own pulls |

- **3.3 V, not 1.8 V.** From ST's sheet: guaranteed from 1.7 V, but the power-down reset sits anywhere from 1.60 to 1.69 V, and +1V8 can fall to about 1.77 V. The brown-out levels start at 1.95 V, so none would work on 1.8 V. On 3.3 V the reset is set to 2.7 to 2.9 V. The cost: level shifters for two serial lines. The slow lines are measured instead.
- **A blank chip** starts its bootloader. Its pins (AN2606) don't include PA8, PB8 or PB9, so ESTOP stays at stop and the bus quiet. Programming only through the debug pads. Option bytes: watchdog started by hardware, boot pin ignored, brown-out level 4.
- **Watchdog:** 17.3 to 19.9 ms over its clock's tolerance (prescaler 4, 147 counts). Fed only after a complete pass of the main loop.

**ESTOP: two switches in series, both have to say "run".** `Q800` from the module's own toggle, `Q59` from this chip. Tested one at a time after every reset of this chip, reading the line:

1. The module's toggle has been still for 150 ms, both off: the line must be high. Without a torso it waits here.
2. `Q59` alone on for 2 ms: the line must stay high, or `Q800` or `U25` is stuck.
3. The module toggles, `Q59` off, for 150 ms: the line must stay high, or `Q59` is stuck.

A stuck switch is never cleared by itself. It gives at most 2 ms (step 2) or about 60 to 90 ms (step 3) of "run".

**Fixed minimum, not to be shortened: nerv enables motors only after 150 ms of unbroken "run", at every tolerance of its timer.** Without that, a stuck switch on this board could enable them during the test. nerv confirmed 150 ms as a fixed minimum (2026-12-22). Its port 6 could have enabled after 97 ms and is being changed to at least 210 ms; not committed there yet. For the limb ports it's a firmware rule.

**Requirement for rose's software:** the module starts its ESTOP toggle only when this chip's CAN message says it waits for it (state bit 7) or that the test has passed (bit 1), and stops it when neither is set. **Toggling too early only refuses the start:** the chip keeps waiting, or reports a fault. The model starts the toggling at every millisecond from 0 to 400, with three rates and four lengths: never "run" before the test has passed, line low for 1 ms at most.

**Times**

| What | Time |
|---|---|
| Control loop's counter doesn't change | stop at 40 ms, and a message at once, so nerv has it at about 41 ms. The heartbeat goes on and shows the quiet time |
| This chip hangs | stop within 20 ms, by its watchdog |
| "Run" again | after a full second of fresh counters. A person still has to enable again at nerv |
| Heartbeat | every 10 ms |
| Longest wait behind another frame **[C]** | 0.16 ms (extended identifier, 8 bytes, worst stuffing, 1 Mbit/s). With its own 0.14 ms it arrives within 0.3 ms, or 0.6 ms after one bus error |
| A transmitter that holds the bus | let go after 1.2 to 3.8 ms, by the transceiver (TI) |

**Bus off:** nothing is sent, ESTOP goes to stop, nerv sees silence. After one second, one try to come back. Each one is counted, and the count stays in every message.

**Message, 8 bytes:** counter (2), quiet time in ms (2, stops at 65535), state (1), bus-off count (1), own sequence (1), checksum (1).

**Identifier: standard 11-bit `0x000`,** for this message alone (nerv). RobStride's 29-bit frames of type 0 start with zeros too and would win against `0x001`. **For the module's software:** no identifier below it, and at most 50 % bus load. Proposed, nerv agrees, rose to confirm. **Nothing in hardware enforces the 50 %,** only the module's software. The real protection is the lowest identifier: the heartbeat then waits for one frame at most, even on a full bus. If the module sends with the same or a lower identifier by mistake, that protection is gone, and nerv sees missing or wrong messages, which mean stop.

## Temperature cut

**Drawn, pin check still to come.** `TH1` (100 kΩ thermistor) sits by the fan, `U28` (TLV7042) compares.

- **Cuts between 58.7 and 61.5 °C, lets go between 48 and 50.5 °C [C]**, worst case over 1 % thermistor, 0.1 % resistors, TI's ±8 mV offset and 3 to 25 mV hysteresis.
- **`U33` holds the signal at "hot" until the supply has been over 2.25 V for 0.2 s.** Below 1.6 V `U28` lets go of its output, which would read "cool" (audit).
- After every supply dropout the head therefore starts only below about 50 °C, not 60 °C.
- "Cool" is a high level. No supply, or the sensor open or shorted: low, so off. Below about −24 °C it also reads as open.
- **It cuts by itself:** `Q40` and `Q54` in series feed the module switch and the 5 V and 3.3 V converters' enable only while the signal says cool. The latch chip is not needed for that. It hears about it and turns off the rest.
- **It has its own supply diode, not the latch's.** It draws 40 to 75 µA, which would empty the latch's memory in a few seconds instead.
- So with both supplies gone it reads "hot". **The latch must ignore "hot" and "fan stopped" until a supply has been back for 0.3 s.** The model caught this: otherwise 50 short dropouts counted as heat stops.
- **One part failing in the cut [C]:**

| Fault | Reads | Why |
|---|---|---|
| `TH1` open or shorted, `R887` open | hot | outside or under the limits |
| `TEMP_3V` gone | hot | "cool" needs that supply for its high level |
| `R888`, `R890`, `R893` or `U33`'s supply open; `C894` or `C895` shorted | hot or no change | |
| `R889` or its twin `R960` open | **not hot:** cuts at about 82 °C | was "cool" for good with one resistor, so it's now two |
| `R891` or its twin `R961` open | **not hot:** cuts at about 65 °C | the same |
| `U28` output stuck high, or its supply pin's solder joint open | **cool for good** | the output only pulls down |
| `R892` open | hot | cuts and lets go at about 54 °C, may switch on and off; the latch chip stops that |
| `R890` shorted, or `R892` shorted while cool | **cool for good** | rare for a resistor |
| `TH1` drifted or badly placed | **wrong by the drift** | nothing here to compare with |

- **The six bold rows are caught by the latch chip with its own second sensor, next section.** After that come the module's own overheating request and the software.

## One dead chip that beats several protections

The audit's hint, 2026-12-22: a chip on 48 V or the pack that shorts inside can pass that voltage out of a logic pin. Found here, changed in the netlist, the audit still has to go through it:

| Dead part | Before | Now |
|---|---|---|
| `U26` or `U27`, supplies of the latch chip and the comparator | 48 V or 12.6 V on both at once. Both protections gone, state unknown | `R882` 6.8 kΩ, 0.5 W, and `R975` 470 Ω in front, `D37` and `D38` clamp at about 5 V **[C]**. The comparator takes 7 V. The latch chip is allowed 4.1 V and may die, but the comparator still cuts |
| `U23`, low-voltage hold | holds `SYS_EN` high from `VSYS_OR`, past `Q40` and `Q54` | its supply comes from `SYS_PU`, behind both switches, through `R974` 47 kΩ. With them open it has no voltage to pass on |
| `U5` (since 2026-12-23), `U6` or `U7`, supply to EN | held `SYS_EN` high past both cuts | `SYS_EN` is ten times stiffer (`R20` + `R983`, `R21`), each EN pin has its own 47 kΩ: the line reaches 0.57 V, so the other converters still switch off (audit) |
| `U18` or `Q19`, dock charging | USB-C's 20 V on `V12`, up to 100 W into `D39` | `D44` in series still blocks. **Hidden fault:** a shorted `D44` isn't noticed. Its leakage, about 0.3 mA at 60 °C at most **[C]**, is under what the rail draws even when off, about 0.5 mA **[C]** |
| `Q1` or `U3`, 48 V on `V12` | no answer in the netlist. It also reached the pack through `Q15`, a 30 V part (audit) | clamp `D39`; a small hardware latch opens `U32` and keeps it open, or `U32`'s own timer opens it after 4.4 to 4.9 ms if the latch doesn't set (multisim), see "48 V on the 12 V rail" below; the latch chip then keeps the head off for good. `Q15` is now a 40 V part. **Several parts on the rail don't take 26 V yet,** see `board/DO_NOT_BUILD.md` |
| `U3`, 12 V converter | 48 V on `DOCK_PGOOD`, through `Q801`'s gate to the module and the heartbeat chip | `R976`, 100 kΩ, and the gate's own clamp |

**Known, not changed:**

- `U24` shorted through: the module keeps its supply past both cuts. The latch chip sees and reports it, but can't stop it. The pack and nerv's 48 V are the next level.
- `U24`'s "good" pin goes straight to the module's `POWER_EN`, `U19`'s to a module input: a dead chip there can kill the module, not the protections.
- **`U24` shorted through (2026-12-22):** `Q64` now holds `POWER_EN` low whenever `SYS_PU` is missing, so heat or the latch still stops the module. It only pulls to 0 V, so it suits any input voltage. Low means off, at least 10 µs, and the pin is a 5 V type (NVIDIA DS-10712-001 v0.4, preliminary) **[D]**. A shorted `Q65` or a dead `Q64` isn't noticed in operation.
- `U12` shorted with a USB-C supply plugged in: `D54` keeps the 20 V off +3V3, but **`PD_SCL`, `PD_SDA` and `PD_IRQ` go straight to the module's pins** (audit). Has to be closed: a transistor in each line, as nerv does, and a fuse behind the connector. Waits for Cam's answer on USB-C charging.
- `U6` shorted: `U45` cuts +5V off (next section). +3V3 goes with it. Silence, ESTOP to stop.
- **In both cases the ESTOP wire goes to "stop" too,** since 2026-12-22: `Q59` only stays on while the heartbeat chip sends 20 kHz (`C935`, `D43`). A dead chip or a steady voltage on its pin can't hold it. What's left is a `Q59` that is itself shorted; the start test finds that. So nerv's stop no longer rests on its program alone.
- **48 V on the ESTOP wire (2026-12-22):** `Q800` and `Q59` take 60 V now. nerv sees "stop" at once, because the wire is high. If both switches are at "run", `R837` gets 1.3 W, 1.5 W at 58 V. `U37` reads the wire: high for 5 ms while both should hold it low means it opens `Q59` for good and reports a fault, about 7 ms in all **[C]**, 5 ms of it in the model. `R837` is a 1206 with 0.5 W for that; its short overload has to be checked in the sheet of the part that's bought. **Two faults, a shorted `Q59` or a hung `U37` as well:** the module has to stop its toggle on the fault message, or `U37`'s watchdog resets it within 20 ms. If neither works, `R837` burns open, and the wire stays at "stop".

## 12 V on the 5 V or 3.3 V rail

**Drawn 2026-12-22, not measured.** The audit has accepted the wiring, trip points and limits of `U45` and `U46`. `U47` and the new values of `U46` too. If `U6` or `U7` shorts from input to output, or its coil shorts, up to 13.6 V would reach +5V or the SSD's 3.3 V. Now a TPS259474L sits behind each converter: `U45` and `U46`. `U47` does the same for +3V3, where a shorted `U8` would leave 5 V for good (audit).

| | `U45`, +5V | `U46`, +3V3_M2 | `U47`, +3V3 |
|---|---|---|---|
| opens at **[C]** | 5.50 to 5.69 V | 3.66 to 3.80 V | 3.66 to 3.80 V |
| current limit | 2.7 to 3.35 A **[C]**, load 2.2 A at most | 3.96 to 4.84 A **[D]**, load about 3 A | 2.7 to 3.35 A **[C]**, more than `U8` gives |
| rail's peak, worst corner, switch needs 1.2 µs (TI, typical) **[C]** | 6.0 V | 4.1 V | 4.0 V |
| the same with 3 µs | 6.8 V | 5.2 V | 4.6 V |
| the same with 5 µs | 7.6 V | 6.1 V | 5.3 V |

**`U46` and `U47` with room to normal voltage:** the SSD's 3.3 V reaches 3.53 V after a full load drop (audit), the first values opened from 3.55 V. Now 21 kΩ instead of 20, and 0.1 % for the converters' own dividers.

**`U20`, the microphones' switch, is a TPS22810 now:** 20 V **[D]**, same pins. The TPS22918 took 6 V. It's always on with +3V3: Cam wants no microphone switch (2026-12-22), so **nothing mutes the microphones in hardware.** **Stock unknown:** none at TI, distributors not readable. Second choice with the same pins: TPS22810-Q1 (TPS22810TDBVRQ1), the car version (TI: same pins; ratings to be read before use). No other maker found with these pins.

**The SSD can't be saved in this fault.** M.2 allows 3.3 V ± 5 %, so 3.465 V at most, and any switch that doesn't open in normal use lets more through. No sheet read so far states an absolute limit. The SSD counts as a part that may die. It holds no safety function.

- **Nothing keeps burning:** the switch opens, stays open while the fault is there, and limits the current before that. TI gives no maximum for its time. Bench row 86 measures it. The fan timer takes 7 V, so 3 µs is the limit on +5V. On +3V3:

| Part on the main board's +3V3 | Takes at most | at 4.0 V | at 4.6 V (switch needs 3 µs) |
|---|---|---|---|
| `U12`, behind `D54` | 4.0 V, sees about 0.2 V less | ok | **over** |
| `U704`, `U705`, `U812`, `U813`, `U815`, SN74AUP1T34 | 4.0 V **[D]** | at the limit | **over** |
| `U30`, USB2514B | 4.6 V **[D]** | ok | at the limit |
| `U701`, ISM330DHCX | 4.8 V **[D]** | ok | ok |
| `U50` TPS7A91 7.0 V, `U703` 24AA02 6.5 V | **[D]** | ok | ok |
| `U20`'s ON pin, `U41`, `U44` | 20 V and more **[D]** | ok | ok |
| `U702` LTR-303 | **not checked.** 3.8 V according to a search result quoting Lite-On's own sheet, which I couldn't open | open | open |
| `U55` TCA9546A | 7 V **[D]** (TI SCPS148) | ok | ok |

**None of them has a safety job.** They serve sensors, the cameras, the hub and USB-C. The latch chip and the comparator run from `LATCH_3V` and `TEMP_3V`. The heartbeat chip and both CAN chips sit behind `U44`, which opens at 3.50 to 3.72 V, before `U47`; multisim had 3.73 V there at worst, they take 4.0 V. `U50` and `U9` survive, so +1V8 stays right until +3V3 is gone. Then ESTOP goes to stop and nerv hears silence. The loudspeaker chips' limit is about 6 V [E, sheet not readable here]; they may die first. If the light sensor dies, it could block the I²C line it shares.
- **multisim's own runs** (`9359c4f0`, rose `8d05258`): with `U8` shorted `+3V3` reaches 3.88 V when `U47` opens after 1.2 µs, 4.01 V after 3 µs and 4.14 V after 5 µs, up to 4.29 V with weak capacitors. With `U6` shorted `+5V` reaches 5.90, 6.53 and 7.49 V at worst with 12.6 V in, so 7 V holds up to 3 µs. In front of `U46` 23.6 V at 12.6 V in. The 26.0 V it found need 13.6 V on `V12`, a second fault; the capacitors there are 25 V. **1.2 µs is TI's typical value, so all of it depends on bench row 86.**
- **Why behind the converter:** in front of it, the input capacitors alone could lift +5V to about 7 V **[C]**.
- **The output capacitors are 25 V parts now,** three of 22 µF each, because this side rings up to about 22 V in the fault **[C]**.
- **Heat and latch cuts reach the rails directly:** `SYS_EN` also switches `U45` and `U46`.
- **After a single false trip** they may stay off until `SYS_EN` was low once.
- **Cost at 3 A:** up to 0.14 V on the SSD's 3.3 V. In the worst case 3.12 V are left, M.2 asks for 3.135 V. The 3 A are an estimate.
- **USB-C chip `U12`:** its 3.3 V supply comes through `D54`. If USB-C's 20 V gets onto that pin, it stops there. `U12` dies. If it then shorts 20 V to ground, only the charger limits the current.

The table above comes from my own short calculation, multisim's runs came later.

## Every net's voltage against its parts

`nogn.volts.json` now has the highest voltage of every net, in normal use and in any single fault, and the audit's voltage check compares them with the makers' sheets. From the circuit, nothing measured. The 21.5 V on the 12 V side now come from multisim's runs, predicted.

**Wrong and changed, 2026-12-22, drawn, not placed, not read by the audit:**

| Found | Now |
|---|---|
| `C15`, 50 V part on the converter's switch node, 54 V in normal use | 100 V |
| 48 V on `CHUK_EN` (loose strand in the neck plug): 44 V at `Q45`'s gate, it takes 8 V | `D62` holds 5.4 V, `R805` is a 0.5 W part |
| 48 V on `ESTOP`: `Q800` and `Q59` take 25 V. **Both dead could have left ESTOP at "run"** | both DMN62D0U-7, 60 V. Specified at a 1.8 V gate, 3 Ω at most **[D]** (DS38023 Rev. 3) |
| `R885` shorted: pack voltage on `U27`'s enable, 12.6 V, it takes 7 V. A dead `U27` then takes `U36` with it | pair `R885`/`R1086`, 5.5 V with one shorted. `U27` starts from about 3.3 V instead of 2.2 V **[C]** |
| `U7` shorted: 7.6 V for an instant on `U46`'s trip pin, it takes 6.5 V. **The part that has to save the SSD's supply could have died first** | `D63` holds about 5.5 V, divider ten times stiffer. Costs about 0.14 µs of delay **[E]** |
| `C890` 6.3 V part at 5.9 V if `U27` shorts | 10 V, same size. Stock not checked |
| `U3` shorted inside: 54 V at `Q801`'s gate, it takes 8 V (audit) | `D65` holds 5.4 V behind `R976`, 0.5 mA |
| `U3` or `U32` shorted inside: `C10`, `C904` too low, `R12` and `R870` too small | `C10`, `C904` 100 V, `R12`, `R870` in 0603 |
| `U24` shorted from IN to EN: 12.6 V on `MODULE_ID` through `D60`, 9 V at `Q70`'s gate, it takes 8 V (audit) | `Q70` is a BSS84, 20 V. `R1087`, 10 kΩ, in front of `D60`. The module's pin 217 still sees about 12.3 V. On an NX it's open by the sheet |
| 48 V on `ESTOP` at "run": 1.3 W in `R837`, a 0402 (audit) | 1206, 0.5 W, and `U37` opens `Q59` |

| `C11`, `C12`, `C28`, 50 V parts, 54 V if `U3` shorts inside (audit) | 100 V, 0603 |
| 48 V on a seat wire: 0.62 W in `R838`, 0.29 W in `R839`, both 0402 | 2512, 2 W and 1 W (coordinator), see below |
| `Q800` and `Q59` both off with 48 V on the ESTOP wire: nothing held the net between them, leakage could lift it past the 20 V of `Q800`'s gate | `R1088`, 470 kΩ to ground |

**48 V on a seat wire, for good** (54 V, at 58 V in brackets): `R838` 0.62 W (0.72), `R839` 0.29 W (0.34), both under 40 % of their rating. With 60 °C at the board, all **[E]**:

| | Pads | Neighbours, 3 mm away |
|---|---|---|
| `R838`, second board. The whole small board gets about 30 K warmer | about 120 °C | about 100 °C |
| `R839`, main board | about 80 °C | about 70 °C |

**`U37` is rated for 85 °C around it,** so on the second board this fault may not last. **nerv switches the 48 V off, in hardware** (nerv, 2026-12-22, on paper):

- **Trigger:** window comparator `U33` on nerv watches both wires. Good is 0.95 to 1.35 V on `SEAT1` and 1.50 to 1.90 V on `SEAT2`; 48 V leaves the window within a few µs.
- **Time:** **new (nerv, coordinator agrees, audit is reading it, not drawn): 48 V on a seat wire is seen after at most 0.13 ms, an open contact after 1.1 to 3.0 ms, then both ports go off,** without a program. Before: about 1 ms for port 5, 5 ms for port 6. Neither comes back by itself. nerv stores the fault and blocks arming until a person confirms, also after a power cycle.
- **nerv's cut also acts on a break:** a seat wire open for over 3.0 ms switches both ports off until a person comes. **Our side doesn't depend on nerv's 0.13 ms:** only `R838` and `R839` hang on the two wires, no chip, and both take 54 V for good. Today it's about 45 µs, which a bouncing contact could reach.
- **`R838` gets 2 mJ at most in 3 ms,** no heat to speak of **[C]**.
- **48 V stays only with a second fault:** a port transistor on nerv failed short, or 48 V from somewhere other than ports 5 and 6. Then the table applies and `U37` runs over its rating.
- **Accepted without another part** (coordinator, 2026-12-22), **if nerv finds a shorted port transistor at every start, before the head gets power.** nerv's answer, on paper:
  - **Port 5, today: no.** One of its two transistors shorted: the other still cuts, but nobody notices. **nerv's next version** measures the point between them before the head gets power. Not drawn yet.
  - **Port 6:** it only has voltage once the robot is armed, so the check comes at every arming, on the next version. If its transistor fails while running, a seat fault makes nerv open the main breaker (new rule, not programmed). **That's enough (coordinator, 2026-12-22), if a failed check refuses the arming and says why.** `SEAT2`'s resistor `R839` is on the main board and only gets about 80 °C hot, accepted with nothing sensitive beside it.
- **If nerv can't:** a 100 V depletion FET in front of `R838`, gate to ground. It limits the current to about 0.6 mA by itself, 0.04 W **[E]**. No type chosen, no sheet read. Moving `U37` away doesn't help on a board that warms up as a whole.

No connector, electrolytic capacitor or sensor within 5 mm of either one. The figures assume about 40 K/W from pad to board and 42 K/W for the second board. Bench row 109.

**`U851` dying from 48 V on the Ethernet pair, what `U37` sees** (audit). `U851`'s line pins take 4 V and may see more, it's on the same +3V3_S2:
- **It ends as a short:** `U44` limits at 0.425 to 0.575 A, +3V3_S2 falls. `U37` and both CAN chips lose their supply. The 20 kHz stop, `Q59` opens, ESTOP goes to "stop" and nerv hears nothing. In between `U37` either still works properly or its own brown-out reset holds it.
- **It ends as a partial short under the limit:** +3V3_S2 stays, `U37` works on. `U851` got up to 1.9 W hot for as long as the head was on, too much for `U37`. **Now `U52` cuts it off,** see below.
- **The jolt lifts the supply:** 100 nF charged to 54 V is 5.4 µC for each wire. Into 59 µF that's 0.09 V, 0.18 V for both. So 3.6 V at most, and 3.8 V if voltage has halved the capacitors **[C]**. `U37` takes 4.0 V. More can't come: the pair only reaches `U851` through these two capacitors. `U44` doesn't help here, the current comes in behind it.
- **The lost link is accepted** (coordinator, 2026-12-22) on two conditions:
  1. **The body takes it as "head gone" and sits down by itself.** The head itself still runs then, and CAN and ESTOP still say so. **Proposed by nerv, not programmed:** while the motors are on it needs a good heartbeat and fresh motion targets. 50 ms without a valid new target count as "head gone", also with a head alive on CAN. It sits only with both feet side by side; in the middle of a step it can only damp, and the robot falls.
  2. **Nothing heats up for long. Met on paper with `U52`,** a TPS2553-1 just for `U851` (coordinator, 2026-12-22; drawn, not placed, signed on paper by the audit):
     - **Limit 110 to 150 mA** with `R1096`, 210 kΩ. Over it for 3 to 11 ms: off, until the head restarts **[D]** (TI SLVS841G, page 7).
     - **Start-up doesn't trip it [C]:** `U851` needs 84 mA at most in RGMII, less in reset and standby **[D]** (SNLS654D). Even if it takes all of that from the first moment, 26 mA are left for its 5.8 µF: full after 0.9 ms, 3 ms are allowed. The sheet gives no figure for the peak at start. Bench row 110.
     - **Worst that can stay on:** 150 mA, 0.52 W, about 22 K on the whole small board **[C]**.
     - **When it's off,** its fault pin holds `U850` in reset. So `U850` doesn't feed the dead chip through its data pins, and the program sees the adapter disappear. **The head reports it** (coordinator): "Ethernet to the body is gone until the head is restarted", see `HEAD_SUPERVISOR.md`.
     - **Not confirmed:** that `U850` stops driving its data pins while in reset. Its sheet (Microchip DS00002123H) says what resets it, not what the pins do meanwhile. Until bench row 110 shows it, count `U850` as still feeding the dead `U851` a little.
     - **It doesn't stop the jolt:** it conducts both ways for the first 2 to 7 ms. The 3.8 V on +3V3_S2 stay as calculated. Its own output reaches about 5.3 V and takes 7 V **[C]**.
     - 4 parts, about 15 mm² **[E]**.
- A lost link is on no stop path. Not covered: `C881` or `C882` already shorted, then 48 V stays.

**ESTOP's level with `R965` and `R1088` on it** (audit). nerv pulls up to 3.3 V with `R82`, **33 kΩ, confirmed by nerv on 2026-12-22** (PR #50); the 10 kΩ were from an older version. "Stop" needs 70 % of nerv's supply, 2.31 V.

| Load on the wire | `R82` 10 kΩ | `R82` 33 kΩ |
|---|---|---|
| `R965` alone, normal at "stop" | 98 % | 93 % |
| both, 235 kΩ: only with `Q800` on or shorted and `Q59` open | 96 % | 88 % |
| both, and 5 µA of leakage **[E]** | 95 %, 3.1 V | 83 %, 2.7 V |

"Stop" reads clearly as high in every case **[C]**.

**Still over: 21 parts of 786.** New because honest figures are written now: `U6`, `U7`, `U8`, `U51` and `Q45`, see [OPEN_SIGNATURES.md](OPEN_SIGNATURES.md). `C11`, `C12`, `C28` and the feedback pins of `U9` and `U50` are gone from the list.
- **"Damage after a dead chip", signed by the audit on 2026-12-22,** all rows count: `U3` on `DOCK_PGOOD`, `WB_RT`, `WB_SS` and `WB_COMP`; `U24`, `U8`, `U706`. `U3` only with the software rule for "48 V good" and bench row 108.
- **`U3` on `WB_VCC` with `C14`, and on `WB_FB`: no draft.** Nothing limits the current well: a short inside `U3` can draw up to 150 W without `U32` opening, until `U36` opens the 48 V switch after 4 s at most.
- **`U3` and `Q2` both shorted:** 48 V flows from `U3`'s gate pin through `Q2`'s broken gate to ground. `U32` opens `Q44` for good within about 5 ms if that draws more than its limit, else `U36` after 4 s. `V12` falls to 0 through `L1` and `Q2`, `Q3` blocks, and the head runs on from its pack, or goes off without one. No high voltage gets onto `V12`: `Q1` would have to short as well.
- **"48 V good" with a dead `U3`:** the signal hangs on `U3`'s own supply, so it normally falls to "missing". **A short from `U3`'s input to that pin can hold it at "good" without a 12 V rail, for up to 4 s.** Then `U36` holds the 48 V switch open and the signal falls. **For the software: "48 V good" counts for walking only while the pack also reports no current out of it** (`HEAD_SUPERVISOR.md`).
- **`U12` with `U11`, `C72`, `C74`, `C78`, `C941`, `U13`: no draft, not safe.** With 20 V on the USB-C plug a short inside `U12` can put up to 22 V, 28 V for an instant, on `PD_3V3`. That kills `U11`, and a dead `U11` may pass it to the module's USB pins. `PDC_SCL` and `PDC_SDA` only go to `U13`. `U12`'s own lines `PD_SCL`, `PD_SDA` and `PD_IRQ` reach the module and the sensors directly. Only the charger limits the current. Needs the fuse behind the plug and a barrier in each line. **Waits for the USB-C answer: without charging only 5 V ever get in.**
- **Known and open:** `U36` is lost if `U26` or `U27` shorts. `U704`, `U705`, `U812`, `U813`, `U815` see 4.6 V instead of 4.0 V if `U47` takes 3 µs.
- **`Q51`'s gate takes 20 V and gets 21 V if `R923` is open** (audit). Changes with the charger side, after the USB-C answer: `R923` becomes two of 200 kΩ side by side, `R924` two of 49.9 kΩ in a row. Then 14.2 V at most with any one of them open or shorted **[C]**.
- **52 parts are not checked** (new: `D70`, no type chosen), 104 before the audit's new limits. The makers' limits I could read are in [MAKERS_LIMITS.md](MAKERS_LIMITS.md), for the audit to enter.
- **`CUSB_DP` and `CUSB_DN` without 20 V** covers a worn or wet plug. Metal dirt or a bent contact isn't covered.

## Small regulators shorted from input to output

For the audit's table `electronics/CONVERTER_FAULTS.md` (rose#195). From the circuit and the makers' sheets, nothing measured. The large converters `U3`, `U6`, `U7` and `U8` have their own sections.

| Part | What reaches the low side | What takes it | Result | State |
|---|---|---|---|---|
| `U706`, clock supply, from `VSYS_OR` | was up to 13.6 V on the module's `PMIC_BBAT`, for good. Now `R1076`, 10 kΩ, lets at most 1.9 mA through at 21.5 V, and `D56`, 4.7 V type, holds 5.2 V or less, cold included **[C]** | the pin 5.5 V (NVIDIA DS-10712-001 v0.4, preliminary) **[D]**, `U706` 30 V, `C795` 50 V now | clock supply too high, the head runs on | **read by the audit at `736796be`, right on paper.** Fits the sheet we have, with 0.3 V to spare. 5.0 V is the clamp's highest value at 5 mA and 25 °C, and it rises by 3.5 mV for each degree colder **[D]** (Diodes DS18004). Only 1.9 mA flow, which lowers it further. **The clock keeps running:** the clamp leaks 3 µA at most at 2 V and 25 °C **[D]**. With 50 µA for the clock the pin still has 2.0 V if heat makes that 44 µA; it needs 1.75 V. The maker gives no leakage for hot, and none for 3 V. Counts once the current sheet confirms the 5.5 V |
| `U9`, 3.3 to 1.8 V | was 3.3 to 3.8 V, for good. Now `U50` in front makes 2.12 to 2.19 V **[C]** | the module's 1.8 V pins 2.3 V (NVIDIA DS-10712-001 v0.4, preliminary) **[D]**. | +1V8 up to 2.19 V, the head runs on | **two other chips since 2026-12-22, to be read again by the audit.** See below |
| `U26`, 48 V to the latch chip | `D37`: 5.4 V at 5 mA, 5.6 V at most at 8 mA. Behind `D22`/`D23` about 5.3 V **[C]** | latch chip `U36` **4.1 V**, comparator `U28` 7 V, `U33` 6.5 V **[D]** | see below | covered on paper for the temperature cut, **`U36` is lost** |
| `U27`, pack to the latch chip | `D38`: 6.3 V at most at 18 mA, with its highest resistance of 60 Ω. Behind the diodes about 5.9 V **[C]** | the same. Only 0.6 V left at `U33` | see below | the same |

- **`U9` and `U50`, two TPS7A91 in series** (1 A each, since 2026-12-22; before that TLV75801, 0.5 A). A cut like `U47` doesn't suit this place: +1V8 falls after the cut, so it would switch on and off for ever.
  - `U9` shorted: `U50` holds 2.19 V or less against 2.3 V. In that figure: TI's 1.0 % from −40 to 125 °C, both 0.1 % resistors against us with 0.25 % for heat, 100 nA into the feedback pin **[C]**. The 2.3 V is the preliminary sheet's. `U50` shorted: `U9` regulates from 3.3 to 3.8 V, it takes 6.5 V **[D]**. **Both shorted: 3.3 V, not covered.**
  - Normal: +1V8 is 1.789 to 1.843 V **[C]**, so the sums for `DOCK_OFF` and ESTOP that use 1.77 V stay valid. `U9` needs at most 0.20 V of headroom at 1 A **[D]** and has at least 0.27 V **[C]**.
  - **Why no chip with a bias pin:** they need less headroom, but shorted inside such a chip could pass 3.3 or 5 V to +1V8, around `U50`.
  - **Two pins bridged:** feedback to ground on `U9` gives at most `U50`'s 2.19 V, on `U50` 3.3 V in front of `U9`. The soft-start pin beside the input takes 3.6 V **[D]** and gets 3.4 V at most.
  - **The first fault isn't noticed in operation.** Measure `PRE_1V8` and +1V8 at every service, at `TP9` and `TP10` against `TP11`. **They have to be reachable without taking the board out of the frame,** see `PLACEMENT_CHECK.md`. Good: 2.12 to 2.19 V and 1.79 to 1.84 V. **Part of the battery swap steps** (coordinator), because the head is open then.
  - **Current: the chips take 1 A, but `U8` can't feed that.** `U8` gives 1 A for all of +3V3 **[D]** (TI SLVSGE0B). The coordinator wants at most 80 % of that in use, 0.8 A. Makers' maximum figures:

    | On +3V3 | mA | From |
    |---|---|---|
    | `U30`, USB hub, two devices at high speed | 110 | 85 + 25 **[D]** Microchip DS00001692C, table 6-4 |
    | `U12`, USB-C controller, with `U11` and `U13` behind it | 16 | 6 **[D]** TI SLVSH93A; the rest **[E]** |
    | `U701` motion sensor | 1.5 | **[D]** ST |
    | `U703` board ID, writing | 3 | **[D]** Microchip |
    | `U702` light sensor | 1 | **[E]**, no sheet |
    | pull-ups, `U41`, `U49`, level shifters | 10 | **[E]** |
    | +1V8 without the cameras | 4 | table below |
    | second board: `U851` | 84 | 63 + 21 **[D]** TI SNLS654D |
    | second board: `U850` | 129 | 425 mW at 3.3 V, its highest, USB 3 included **[D]** Microchip DS00002123H, page 226, table 15-3 (copy at RS). At USB 2 and 100 Mbit typically 33 |
    | second board: `U37` at 64 MHz with its peripherals, `Y37` | 25 | 9.9 **[D]** ST for the core; the rest **[E]** |
    | second board: two CAN chips, logic side | 0.6 | **[D]** TI |
    | `R1128` on +1V8 | 6 | **[C]** |
    | **Sum without the cameras** | **about 390** | of that about 40 estimated. `U12` is gone since, 6 less |
    | **Left for the two cameras, up to 80 %** | **about 410** | no maker's figure found. `U814` opens at 425 to 575, so **a short takes `U8` to its 1 A at most,** until it opens after 0.13 ms at most |

    **So a bigger `U8` isn't needed,** if both cameras stay under that (bench rows 106 and 122). **What a hard short does to +3V3 before `U814` opens isn't simulated.**

    | On +1V8 | mA | |
    |---|---|---|
    | `R1128`, so TI's 1 % holds: that needs 5 mA | 5.5 | **[C]** |
    | second board behind `R1017` | 2 | level shifters, `U25` **[C]** |
    | pull-ups `R871`, `R942`, `R121`, `R62`, `R797` and the feedback of `U9` | under 1 | **[C]** |
    | `U704`, `U705`, `U812`, `U813`, `U815`, module side | under 1 | **[E]** |

    **+1V8 feeds about 10 mA since the camera receiver is gone** (2026-12-22), so `U9` and `U50` are far bigger than needed. They stay, because they are checked. The order was blocked for the receiver's current. The coordinator has lifted that (2026-12-22), the general order stop stays. `U811`, `U51` and their check program are gone.
  - **Heat, with 60 °C at the board and TI's 62.5 K/W:** `U50` stays under 125 °C up to 0.83 A, `U9` alone with `U50` shorted up to 0.66 A **[C]**. Above that they switch themselves off at some point: no +1V8, so ESTOP goes to stop.
  - **10 µF at each input and output, TI's minimum.** With `C63` 41 µF sit on +3V3 without extra resistance, TI allows 47 for `U8` with this coil. The other 59 µF are on the second board behind `R1052`, 0.22 Ω. **For the audit:** its last sum counted some of those in, 51 µF.
- **`U36` over 4.1 V may die.** Then its square wave stops and the head goes off (`RUN_OK`, two switches). A dead chip could only keep the head on by still making 0.3 to 1 kHz. The temperature cut works without it.
- **A tighter clamp isn't simple:** `U26` and `U27` make 3.3 to 3.6 V, and a clamp under 4.1 V already draws current there. That would drain the pack.

## 48 V on the 12 V rail

**`Q1` shorted, `Q15` good, coil down to 0.05 µH (multisim, netlist `9359c4f0`, rose `d14b59e`, 1536 runs, hot, predicted). It replaces the 18.2 V below:**

| | Rail, limit 21.5 V | Pack's contact | hart's output, limit 21 V |
|---|---|---|---|
| two clamps, 54 V in | 20.57 V | 20.94 V | 20.49 V |
| **two clamps, 58 V in** | **21.06 V** | **21.40 V** | **20.67 V** |
| one clamp, 54 V in | 22.33 V | 22.08 V | 21.35 V |
| one clamp, 58 V in | 23.02 V | 22.73 V | 21.68 V |

- **Now three clamps are drawn, `D39`, `D47` and `D64`** (coordinator, 2026-12-22). An open one shows nowhere, so the rows with two count: rail and hart's output hold at every inductance, with 0.4 and 0.3 V to spare. No figure from the coil is needed. **multisim has to run it once more as drawn, and the audit hasn't read it.** The three have to share the same copper.
- **The contact goes over 19 V, for 2.2 µs at most.** No clamp of this kind avoids that. The parts there take it, see the table. **So the limit for `Q1` alone is 21.5 V at the contact. The coordinator says yes on two conditions (2026-12-22):**
  - hart confirms it in writing for this case. **Done, 2026-12-22:** 20.67 V and 3.7 µs over 19 V at hart's output are fine, the lowest rating there is 25 V. 24 A into the cells for microseconds too. No objection to 21.5 V at the contact.
  - multisim's run as drawn stays under 21.5 V, for about 3 µs at most. **Open.**
- **`Q1` alone, hart's FETs off, three clamps (multisim, netlist `8b380a47`, 384 runs, predicted):** rail 20.0 V, contact 20.6 V, hart's output 20.5 V. With one clamp open 21.1, **21.4** and 20.7 V. Contact over 19 V for 2.2 µs at most. Under 15 V again within 34 µs at 47 W and 283 µs at 5 W. **With the board nearly off (0.3 W) it stays at 15.5 to 17.4 V past 1.5 ms.**
- **To the end (multisim, by hand from the parts at `1b655c37`, no circuit run, 2026-12-22): it only falls, but takes up to 0.40 s from 17.4 V to 15 V without a load,** 11 ms at 0.3 W. Only the dividers empty it, about 29 kΩ in all; `R994` doesn't help, it sits behind `Q3`. **Nothing feeds it:** not USB, not `V12`, not the charger with `U48` off. One path to count in `U48`'s run: `CHG_IN` through `D32` and `R914`.
- **Energy at the contact: 2.0 mJ.** `C17` in hart's drawing is 10 µF (hart, 2026-12-22), plus my 1.1 µF, all +20 %. The 3.8 mJ from multisim counted 20 µF, which was only a figure in hart's text. The coordinator allows up to 4 mJ on the same conditions. hart keeps the sum under 15 µF, which is 3 mJ. `VSYS_OR` holds another 10 mJ, which only gets there with `Q15` shorted too.
- **Allowed by the coordinator (2026-12-22): up to 17.4 V and 3 mJ of leftover charge at the contact for longer than 5 ms, only with the 48 V off.** Conditions, all open:
  1. multisim runs it to the end, without load and with the largest capacitor tolerance. Nothing may feed it, from USB, neck or pack. If something does, the yes is void.
  2. **hart: done for every part but the clamp `D1`,** 15 V for good, conducting from 16.7 V, fine for leftover charge only. Asked was: every part on the pack's side takes 17.4 V for good, also when a pack is plugged in or charging is switched on. Audit reads both.
  3. **A shorted `Q1` is noticed and blocks charging and the next start. Written, in the model, read by the audit once, two faults fixed since, not signed** (`store48` in `tools/latch_rules.rs`). Two ways it shows:
     - **The latch sets, or `VSYS_OR` goes over 14 V:** the head goes off and it's stored, as before.
     - **`U32`'s timer is quicker and the latch never sets:** 12 V had come up and is then missing for 4 s in all, or three times, with 48 V there. **It goes into flash and only the pack's button clears it,** for one closing. That covers what `Q1Probe` can't be sure of. The next closing asks it first. The head runs on from its pack and says so. Charging needs `V12`, so it stops too. In the model `Q44` closes onto the short twice more at most, also if the short takes 48 V away with it for 10 s each time (audit). A short in the last step of the over-voltage trip test is stored too.
     - **A broken converter, or a contact break under 0.25 ms, looks the same** and needs the button too. 12 V that never came since the chip got its supply, for example an open `CHUK_EN`, still clears after 10 s. If 12 V had been up before, that needs the button too.
     - **After the button `Q44` closes once,** also if 12 V is shorted outright and never comes up. That was a hole: up to ten closings an hour (audit, fixed). An open `CHUK_EN` needs another press then as well. The first failure, or a second return of 48 V before 60 s of good 12 V have passed, holds it again. So a loose neck contact in that minute needs another press. Erased from flash after those 60 s.
     - **Without a pack too, since 2026-12-22:** `Q1Probe` blocks at the first start, see "Is `Q1` shorted?".
- The 19 V stay for `Q1` and `Q15` together, which isn't solved: three clamps don't hold hart's output there.
- **Up to 61 A flow back through `Q15` before it opens, and at most 24 A into the cells.**
- **multisim's capacitors lose capacitance with voltage,** mine in `tools/v12_fault_model.rs` and `tools/second_switch_model.rs` don't. That explains most of the difference: 1.0 to 1.2 V less at the rail. Both tools now only serve for comparison. multisim's curve: C(v) = C_end + (C_0 − C_end) / (1 + (v / v_half)²), with C_end 0.12 and v_half 35 V for the 100 V parts, 0.15 and 9 V on the 12 V side. **An estimate, no maker's curve behind it.** `C16` to `C19` at 50 to 58 V matter most.

| On the pack's contact | Takes |
|---|---|
| `D17`, SMBJ15A | it's a clamp. Starts at 16.7 V or higher and helps |
| `U15` LM74700 anode / `Q15` CSD18510Q5B | 65 V / 40 V **[D]** |
| `C790`, 25 V, between the contact and `U15`'s own supply | sees 15 V at most |
| `R975` with `U27` behind it | `U27` 32 V **[D]** |
| `R885`/`R1086`/`R886` to `U27`'s enable | 5.95 V at 21.5 V, takes 7 V |
| `R945` to `U36` | 3.6 V at 21.5 V behind 1 MΩ and 10 nF: 2 µs don't get through |

**The older runs, for comparison:**

**Simulated as drawn (multisim, netlist `1e2d0d7`, 2026-12-22), not measured:** with `Q1` shorted `V12` reaches 18.2 V at worst (18.3 V in the audit's reading), over 17 V for 10 µs and over 15 V for up to 34 µs. The limits stay at 21.5 V. The audit has compared the chips on the rail with 18.3 V.

- **The latch doesn't always set.** If `U32` limits the current first, `V12` falls under 13.6 V before `U42` has reacted. `U32`'s own timer then opens `Q44` after 4.4 to 4.9 ms and it stays off. `Q44` takes 13 mJ instead of about 1. Otherwise the latch opens it after 77 to 116 µs.
- **Then nothing is stored and only `U36` keeps the head off.** Without a pack it switches on once more in the model, whether 48 V dropped or not, then stays off: as "no 12 V", or as over-voltage once the latch sets. With a pack, 48 V is held off after 4 s. A start onto a shorted `Q1` lets `V12` creep to 13.6 to 13.8 V, the latch sets after about 11 ms, the clamps carry nothing and `Q44` takes 49 to 97 mJ. 100 starts 15 s apart add up to under 1 °C. That is not yet a check against `Q44`'s safe area.
- **No false trips:** plugging in at 48 to 58 V with 20 bounces, load steps from 41 W to 1 W, 48 V gone for 0.05 to 3 ms.
- **Not covered (audit):** `U3`'s feedback pin during the step, the charger side behind `D44`, the module side behind `U24`, the ringing on the switch pins of `U6` and `U7`.
- **`Q1` and `Q15` both shorted: hart's 1 ms stays the limit until every condition below is met** (hart, coordinator, 2026-12-22, `PROTECTION_REVIEW.md` on hart's branch). The exception would allow 5 ms over 15 V and **19 V at most at the pack's contact, 21 V at hart's output for at most 50 µs.** multisim's 203 runs, `9359c4f0`, rose `8d05258`, predicted:

  | | Result | |
  |---|---|---|
  | Contact, fault while running, worst corner | 18.76 V at 54 V in, 18.98 V at 58 V, over 15 V for 3.8 ms | only just, **and only if `L1` keeps 0.5 µH at 100 A.** With 0.3 µH 19.23 V |
  | hart's output, pack's FETs off | 21.34 V at 54 V in, 21.55 V at 58 V, with `L1` at 0.5 µH (rerun, see below) | **no, over 21 V.** Over 19 V for 6 µs at most, that would be fine |
  | Into the pack, FETs on | 24 to 99 A for up to 16 µs | hart: no damage expected, stay under 150 A |
  | 48 V returns onto the fault | contact 13.99 V at most, 0.9 A into the pack, off by itself within 11 ms, 99 of 99 runs | met |

  **`L1` can't be proven yet:** the maker's figures end far below 100 A. A third clamp, SMC30J13A, was to make up for that. **It doesn't (multisim, rerun 2026-12-22, `9359c4f0`, predicted), so it isn't drawn.** hart's `C17` may keep only 3 to 10 µF under voltage and rings with the pack lead, worst at about 6 µF. The earlier 20.6 and 20.9 V used 3 µF. Highest contact / highest hart output, clamps at 85 °C and worst tolerance:

  | Lowest `L1` | three clamps, 54 V | three, 58 V | one of them open, 54 V | one open, 58 V |
  |---|---|---|---|---|
  | 0.1 µH | 19.41 / 21.95 V | 19.62 / 22.27 V | 19.72 / 22.57 V | 20.10 / 22.97 V |
  | 0.3 µH | 18.80 / 21.28 V | 18.95 / 21.56 V | 19.09 / 21.73 V | 19.35 / 22.08 V |
  | 0.5 µH | 18.66 / 20.95 V | 18.72 / 21.11 V | 18.78 / 21.34 V | 18.99 / 21.55 V |
  | 0.7 µH | 18.59 / 20.79 V | 18.64 / 20.94 V | 18.66 / 21.13 V | 18.77 / 21.33 V |
  | 1.0 µH | 18.51 / 20.59 V | 18.56 / 20.73 V | 18.57 / 20.88 V | 18.63 / 21.06 V |

  With all three it takes 0.7 µH at 58 V. With one open even 1.0 µH isn't enough, and the coordinator's condition was that it holds with one open. "One open" is also what the two clamps drawn today give.
  - **A single stronger clamp** would need, hot and with its leads and traces: at 0.1 µH 18 mΩ if it starts at 13.5 V, 12 mΩ at 14.5 V, 6 mΩ at 15.5 V, for 208 to 235 A and 11 mJ. At 0.3 µH 28, 18 and 10 mΩ. No number of SMC30J13A does it at 0.1 µH, its highest start is 16.6 V. No part chosen.
  - **Pass rule (coordinator):** both limits hold with one clamp fewer than fitted, hot and cold, 54 and 58 V. If the maker's curve ends below the fault current, the coil counts as fully saturated. Bench row 94 can only relax that later.
  - **A second switch in the 48 V feed doesn't do it,** see "Second switch or isolated converter" below.
  - **Next, all open:** `L1`'s real curve (bench row 94), and damping at hart's output, since the last 2 to 3 V there are ringing. Neither has been run or measured.

  1. The 48 V source is off and stays off without automatic retry, also when 48 V goes and comes back. **Shown for a dead short in `Q15` (table), not yet for 0.1 and 1 Ω, which hart asks for.** After 10 s without 48 V, `Q44` may close again, at most ten times an hour with a pack. hart accepts that if every such closing stays under 15 V, ends by itself and puts 5 A or less into the pack, or more for under 0.1 s. Such a start lifted `V12` to 13.8 V at most in multisim's runs, with everything empty before.
  2. The limits hold over all tolerances, cold and hot. **Not shown** as long as `L1` decides it.
  3. **`Q15` is tested at every start, and on every return of 48 V before `Q44` closes** (hart's first option, drawn 2026-12-22). The exception rests on these tests. If one is dropped or changed, the exception ends. **What they find:** under 0.1 Ω across `Q15` while running, up to 30 Ω at head start. That is enough for hart if the runs pass with 0.1 and 1 Ω too.

**Drawn since 2026-12-22:**

- **Three clamps, `D39`, `D47` and `D64`, SMC30J13A,** see the table at the top of this section. One SMC30J16A would have let 28.8 V through.
- **Exact trip point:** `U42` (TLV6710) trips at 13.44 V, 13.27 to 13.61 V with every tolerance **[C]**. It replaces the Zener `D40`, which tripped anywhere from 13.0 to 15.6 V. About 16 µs to the latch, 20 are allowed.
- **`U36` reads the latch itself** through `R1006` and `R1007`: while it holds, `L_VSYS` stays over 14 V. No pulse is too short to be noticed any more. **One of the two shorted:** at most 46 µA into the pin, its clamp takes that. **On the latch itself:** open, they add about 1 µA and 10 mV at `Q60`'s base, which needs 550; closed, they take 25 µA of the more than 4 mA `Q61` can give **[C]**.
- **The cameras no longer hang on `V12`** (2026-12-22): `U814` sits on +3V3, so a 12 V fault can't reach them.

**The earlier circuit, for comparison.** Calculated with `tools/v12_fault_model.rs`, 53 V in, `U3` dead, no help from firmware. 17,280 combinations of tolerances and loads for the peak, 480 for the switch. multisim found higher peaks.

| Fault | `V12` at most | `D39` at most | `U32` open after, worst load |
|---|---|---|---|
| `Q1` or `U3` dead short, 5 mΩ | **26.0 V** | 96 A, 21 mJ | 0.83 ms |
| 0.2 Ω | 23.7 V | 59 A | 0.83 ms |
| 1 Ω | 21.6 V | 19 A | 0.83 ms |
| 10 Ω | 21.2 V | 4 A | 0.93 ms |
| 30 Ω, up to 15 W | 21 V | 1 A | 1.6 ms |
| 100 Ω, up to 3 W | 19.5 V | under 1 A | 1.9 ms |
| 300 Ω, 0.2 W | 18 V | under 1 A | 2.8 ms |

- **The load hardly matters for the peak:** 26.0 V at 0.2 W, 25.7 V at 76 W.
- **It stays open without firmware.** Over the trip point on `V12`, `U42` starts a latch made of `Q60` and `Q61`. It holds `U32`'s UVLO pin low until 48 V is unplugged. The first version used the over-voltage pin instead; the audit found that `U32` would then switch on again and again into the short.
- **A fault with even more resistance** never lifts `V12` over that limit, because the load takes the current. Nothing is overloaded then, and nothing cuts.
- **`Q44` takes 25 mJ at most** before it opens, then nothing.
- **At a light load `V12` stays above 15 V for longer than 6 ms,** because nothing empties its capacitors. The pack's contact doesn't follow:

**hart's order condition: the pack's plus contact is back below 15 V within 1 ms.** `U15` turns `Q15` off within 0.75 µs of the first reverse current **[D]**, and `V12` has risen about 0.2 V by then. `Q15`'s own capacitance adds up to 1.3 V during the rise. So the contact reaches about 14.1 V at most **[C, by hand]**, **too low: it leaves out how late `U15` sees the reverse current, see "Second switch or isolated converter"**, with the pack unplugged, asleep or its FETs off. After that only leakage is left: 1 µA at 25 °C **[D]**, no figure for hot. **A `Q15` that is already shorted breaks this,** and nothing finds that today.

## Second switch or isolated converter, compared on paper

Asked by the coordinator, 2026-12-22. Nothing drawn, nothing measured. The fault: `Q1` and `Q15` both shorted while running. Limits: 19 V at the contact, 21 V at hart's output, **also for the few µs** (hart). Hand model `tools/second_switch_model.rs`, 58 V, one clamp working, coil at 0.05 µH as "fully saturated" **[E]**. It reads up to 1.8 V higher than multisim at the contact and up to 5.5 V higher at hart's output, so use it to compare, not as proof.

| | A: second switch in the 48 V feed | B: second FET in the pack's path, behind `Q15` | C: isolated converter |
|---|---|---|---|
| **Holds the limits whatever the coil does?** | **No.** 21.40 V at the contact even if it opens at once, 21.44 if not. **Dropped (coordinator)** | **Not at the contact, by this model:** 21 to 23 V. hart's output stays at 17 to 19.5 V | **One shorted transistor can't put 48 V on the rail.** The converter's own control failing is another fault: it relies on the module's over-voltage protection, whose voltage isn't on the maker's sheet |
| Why | the converter's input capacitors hold about 1000 µC and empty through `Q1` | it sees the fault late, see below | a transformer in between |
| Area | about 130 mm² **[E]** | 72 mm² of courtyards, about 110 with routing **[E]** | module 755 mm² **[D]**, less about 295 mm² for what goes: **about 460 mm² more** |
| Height | | about 1 mm | **10.5 mm** **[D]**. Under the module there are 5.4 mm, on the back 5.0 |
| Heat at 60 W | none | under 0.1 W | about 5 W at 92 % **[D, typical]**. Today about 4.5 W at 93 %, about 2.5 W with option D |
| Input | | | **36 to 75 V** **[D]**. Today the head runs down to about 31 V |
| Cost class **[S]** | a few dollars | a few dollars | $20 to $30, from a seller's old listing of a similar module |
| One failure in itself | shorted: unnoticed without its own test | shorted: `Q15` still protects. Open or no gate: the pack runs through its diode, 3 to 4 W | shorted on the input side: `U32` opens, the head runs on its pack |

**A correction for B:** the first version of this page had it open after 0.75 µs. That's only the LM74700's delay after it has seen reverse current. **It first needs 2 to 17 mV backwards across the FET** **[D]**, so 6.5 A at worst with 5 A from the pack before the fault, and the lead's inductance delays that current. **It opens after 1.8 to 2.6 µs** with the coil saturated:

| Coil | contact / hart's output, pack at 5 A before | the same at 1.3 A |
|---|---|---|
| 0.05 µH | 22.8 / 19.5 V | 21.2 / 16.9 V |
| 0.1 µH | 21.9 / 17.8 V | 19.4 / 15.4 V |
| 0.3 µH | 19.9 / 20.0 V | 16.8 / 14.0 V |

**The same delay is in today's `Q15`.** So `Q1` shorted alone also lets a short peak through to the pack: 19.0 to 21.4 V at the contact with both clamps and a coil at 0.1 µH or less, over 15 V for about 2 µs. "About 14.1 V at most" above didn't count that delay. hart's 1 ms rule holds, 19 V doesn't.

**C, a real part:** Advanced Energy AVD120-48S12, 12 V, 10 A, 33.0 × 22.9 × 10.5 mm, isolated 1500 V, over-voltage protection with automatic restart, starts into a charged output (maker's sheet, 2020). Not on it: the over-voltage limit, the start and stop voltages, derating with little air. Delta's 60 W V36SE12005 is 8.0 mm high **[S]**, its sheet sits behind terms of use and isn't read.

**C doesn't fit this board.** The parts already don't fit on 85 × 56 mm (`PLACEMENT_CHECK.md`: 67 to 71 % of the free area, 40 to 50 % should stay free for copper). C adds about 6 points. Only the lower end on the module's side has 10 mm of height, and `L11` needs that. The mini's second board has 9 mm of height, takes 0.7 W, and is smaller than C with its capacitors. A low isolated converter from single parts would need a transformer of its own, not looked into.

**Recommended:**
1. **C is the clean answer, but only with a bigger board or another place in the head.** That's a decision for the coordinator and skul, not a part change.
2. **On this board, B only together with something faster than an LM74700,** or with a coil proven to keep about 0.3 to 0.5 µH. B alone isn't enough.
3. **Cheapest thing to know first: the coil.** Bench row 94 on five parts would show whether "fully saturated" is far too strict. A coil with a softer core and a published curve up to 100 A could also help. None chosen.

**B's open points:** its own "off" line for the start test, and `U36` has no free pin. The contact goes below 0 V when it opens, because the lead keeps the current going; `D17` carries it, to about -0.8 V **[E]**. On the pack alone it's on without the 12 V rail, as `Q15` is today, and a load step of the head flows forwards, so it can't open it. multisim is asked for all of that, with hart's FETs on and off.

**`V12` itself with a fully saturated coil: not proven any more.** The 18.2 V for `Q1` alone, which the audit compared the chips with, rests on a coil that keeps its inductance. The hand model gives 21.6 V with both clamps and 23.2 V with one, against a limit of 21.5 V. It reads high. **multisim has run it since, see "48 V on the 12 V rail": 21.06 V with two clamps, 23.02 V with one, so a third one is drawn.**

## Second sensor, in the latch chip

**Coordinator, 2026-12-22.** `TH2` sits between the module socket and the SSD, away from `TH1` by the fan. Only the latch chip reads it. The chip also reads `TH1` through 470 kΩ, so it can check the comparator. Limits are starting points until the bench has compared both places.

| Rule | Limit | Result |
|---|---|---|
| `TH2` hot | 66 °C (64.2 to 67.9) | off, latched |
| `TH1` hot and the module still on for 1 s | 65 °C (61.4 to 68.8). The comparator should have cut by 61.5 °C | off, latched, "sensor fault" |
| the two differ | over 15 °C for 30 s while running, at once before a start | off or no start, "sensor fault" |
| either open or shorted | | off |
| start again | `TH1` under 47 °C and `TH2` under 55 °C | with the usual supply rule |

**No pin was free, so:** `TH2` shares the bootloader pin, whose pull-down is now the sensor's lower resistor. The chip no longer reads `TEMP_OK`. It sees a comparator cut when the module's supply goes, and calls it heat if `TH1` is over 57 °C. **All 20 pins are now used.**

**The bootloader is switched off in the chip's configuration:** `BOOTCFG2.BSLMODE` and `BOOTCFG1.BSL_PIN_INVOKE` both to "disabled" (SLAU847F). TI: it then "cannot be entered through any invocation mechanism". So a hot or shorted `TH2` at reset can't trap the chip there: the program runs, keeps the head off, and gives the reason at the next start. Without that setting, a pin over 80 °C, or a shorted `TH2`, could.

- **A blank chip** has TI's default, bootloader on. It waits there with the head off. `TP1` and `TP2` still program it.
- **No bootloader activity can look like the wave:** its pins are PA0, PA1, PA22, PA23, and `RUN_WAVE` and `LATCH_EN2` are on others, held low.
- **A damaged configuration** means the program never starts: off, with no reason visible. The settings block has its own checksum: write both together. A wrong one closes normal debugging too, so **factory reset over the debug pads stays allowed** (`BOOTCFG3`). Program and read back one chip first.

In the model, with the comparator stuck at "cool", the head goes off at 65 to 66 °C, also with `TH2` 10 °C cooler than `TH1`.

**Order at the extremes [C].** Thermistor 1 % in resistance and 1 % in B, resistors, comparator offset, 100 nA of pin leakage (TI's figure for a pin that is also an analog input, found by the audit) through 470 kΩ, and 2 % between the chip's supply and the sensors' (after a fixed correction in the program: the two diodes carry different currents, about 0.14 V apart).

| | Lowest | Highest |
|---|---|---|
| Comparator, new sum with `R889` doubled | 57.9 °C | 60.9 °C (61.5 in the earlier sum) |
| Chip on `TH1` | 61.4 °C | 68.8 °C |
| Chip on `TH2` | 64.2 °C | 67.9 °C |

Both chip and comparator read the same `TH1`, so its own error cancels: the chip acts at least 1.9 °C after the comparator, 1.5 °C in the audit's sum. If the program drives that pin by mistake, the comparator's cut moves by −1.1 to +2.0 °C **[C]**. Curves in 1/1000 of `TEMP_3V`, lowest to highest:

| °C | `TSENS` (`TH1`) | `L_TS2` (`TH2`) |
|---|---|---|
| 25 | 749 to 753 | 44 to 46 |
| 47 | 526 to 536 | 108 to 114 |
| 55 | 444 to 456 | 143 to 152 |
| 60 | 396 to 409 | 169 to 179 |
| 65 | 352 to 365 | 197 to 208 |
| 70 | 311 to 324 | 227 to 241 |

**Not shown yet:** that everything on the board and the module is still inside its limit when a sensor reads 61.5 or 68.8 °C. Hot parts run warmer than the sensors. That needs bench rows 25 and 34, and NVIDIA's module sheet.

## Fan supply

One adjustable supply for both heads, up to 12 V. **The lower end is open:** Sunon's catalogue doesn't say from which voltage the fan starts (skul), so 4.5 V was only an assumption. Fan: MF50101V1-1000U-G99, 70 mA at 12 V, speed signal with two pulses per turn, open output for up to 13.8 V. It has to go to the full 12 V with no firmware running or with the control line broken. The fan must be shown to start at the lowest voltage used, hot and aged. Not designed yet.

## Fan

**Drawn, pin check still to come.** Fan pulses hold `U29` in reset, a CD74HC4060 counter with its own RC clock. Without pulses it reports "stopped" after 43 s, **40.3 to 50.8 s** over 5 % capacitor, 1 % resistors, 30 to 70 % switching level and 1 µA leakage **[C]**. It never fires before 40 s, because the software needs that time for a clean shutdown. 0.13 to 0.25 s later `Q42` cuts the enable by itself.

It runs from +5V and is reset by `C906` at power-up, so it starts from zero when the module starts, and the fan has 40 s to begin. A signal stuck high or low counts as stopped. **It isn't complete without the latch:** its cut also removes its own supply, so after about a second the head would start again for another 43 s. The latch's "run" signal has to keep it off. If +5V fails, the timer is dead and only the temperature cut is left.

**A blocked fan twitches, so a few pulses must not count.** Each pulse puts a little charge on `C900`, which drains in about 1.5 s, and `U31` lets the counter reset only above a level. From `tools/fan_timer_model.rs` **[C]**, over tolerances:

- up to 25 Hz (750 rpm) counts as stopped, from 40 Hz (1,200 rpm) as running. **Never run a fan on purpose below 60 Hz, 1,800 rpm.**
- a burst of up to 26 pulses, 13 turns, doesn't reset it. Bursts of 2 to 20 pulses every 2 to 10 s are all reported as a stopped fan.
- a running fan that stops is reported after 40.4 to 52.7 s, a little later than above, because `C900` drains first.

**It can't tell a slow fan from a healthy one.** The software has to check the speed, and level 2 covers the rest.

## How to build it

**Approved: one configurable logic chip for the latch, restart rules and timers.** Two functions stay outside it as separate parts, so no single chip can keep a hot head on or hold ESTOP at "run":

- the level 2 temperature cut
- the ESTOP toggle detector

**Conditions before it goes in the netlist:**

1. A blank, wrongly loaded or unpowered chip means head off and ESTOP at stop. Pull resistors have to do that, not settings.
2. Programmed once. The design source, a readable truth table and a timing table are in the repo, and the version is on a label. How the parts get programmed before assembly, and the cost, are written down.
3. A test of the truth table: every restart rule, start-up, brown-out, and each input stuck high or low.
4. Real stock and price, and the audit's pin check.

**Open:** "the latch starts in run" and "a blank chip means off" have to hold together. The pull resistors say off, and only a correctly programmed, powered chip can drive "run".

## The rules as a runnable test

**Every input is also tested stuck high and low, from five different moments, over one long sequence** (starts, clean stop, heat, dead fan, empty pack), with the comparator good and stuck. Never over 60 °C with the comparator good, never over 50 s without a fan. **One case is left:** if "pack present" jumps to high and stays there while the head is latched off, the head starts once by itself. Heat and fan protection still work then. Accepted by the coordinator, bench row 38.

`tools/latch_model.rs` holds the rules, prints the full truth table and tests them. The rules themselves are in `tools/latch_rules.rs`, which the chip's program has to use unchanged. All checks pass. **It tests the rules, not the chip:** pins, clocks, watchdog and brown-out need the bench.

**Found and fixed 2026-12-22:** with the 48 V reading stuck low (`R943` open) and no pack, the chip thought it had no supply and ignored heat and fan stops. A stopped fan then ran 45 s over and over, and the head restarted after each heat stop. The chip now also takes `VSYS_OR` as a sign of supply.

**What a stuck input does** (starting on 48 V):

| Input | Stuck low | Stuck high |
|---|---|---|
| 48 V present, pack present | that supply no longer restarts the head | the same |
| Too hot | the separate cut turns it off at 60 °C, and the latch keeps it off | head stays off |
| Supply low | an empty pack isn't latched | head stays off |
| Shutdown request | head turns off after each start | **a clean shutdown isn't latched** |
| Module supply good | **a clean shutdown isn't latched** | normal |
| "Fan stopped", from the timer | the timer cuts the power itself after 45 s, and the latch keeps it off | head stays off |

No stuck input keeps the head on at 60 °C, because the temperature cut is a separate part. None hides a stopped fan for more than 45 s either. With the timer taken out, the test fails.

**Decided by the coordinator:**

- 48 V that returns while the head is still hot counts. The head starts once it has cooled. Only the head's computer starts: neck and body stay off until someone re-enables them. It reports why it had stopped. If hart's pack stopped for heat, its button rule wins.
- **Any hardware cut counts:** heat, a stopped fan, or the module losing its supply while the latch says "run" and a supply is there. After the second in a row it starts only to report. An empty pack doesn't count, because that is normal use. A supply dropout doesn't either.
- The risky stuck inputs are accepted (two are left: shutdown request stuck high, supply good stuck low), if the module checks at every start that each input has been seen in both states where possible, and reports a stuck one.
- A stopped fan must be caught by a path that doesn't share an input with "shutdown request" or "supply good". The fan timer is therefore a separate part, powered by the module's own supply. It tells the latch, and 0.2 s later it also cuts the power itself.

**To confirm:**

- The restart level is set to 50 °C in the model. skul has to confirm it.
- The count of heat stops is lost with no supply at all, after 13 s or more. The pack's button also clears it, because a person pressed it.

## Report mode, and the way out

After the second hardware cut in a row the head starts, but the latch raises a "report" signal. The module runs normally and can send its report. Neck and body stay off. The temperature cut still works.

**A person gets out of it in one of two ways:**

1. **On the head pack:** switch it off with its button, wait 1 s, switch it on.
2. **Unplug everything,** 48 V and the pack, and wait two minutes.

Nothing on the screen or in the app clears it (coordinator). The screen may explain what happened and what to do.

**Limits:**

- With a dead fan the module has 45 s to start and report. How long it takes to start isn't measured. So sending the report comes before anything else at start-up, and it is also saved, before the first shutdown and again at start.
- Without a pack, 13 s or more with no 48 V also clears it, on purpose or not.

## The sit time

One setting, in one place in the software, left open until nerv and rose have an answer. The hardware cut doesn't depend on it: it fires 40 to 50 s after the last fan pulse, whether the robot is down or not.

## Decided: a microcontroller for the latch

The coordinator chose a microcontroller over the TPLD1202 on 2026-12-22, separate from the heartbeat one. A programmable logic part (TPLD1202) was too tight.

**Conditions (coordinator):** the main loop makes the wave itself, one step per complete pass, never a timer, DMA or an interrupt. Watchdog and brown-out reset on. After any reset the output stays off until the inputs are read and the memory is known good. Memory in two opposite copies or with a checksum; damaged or unknown means latched off. Programming only through debug pads. The main computer may read version and state, and no message from it may clear a latch. The same Rust source for the tests and the chip.

**Chip: TI MSPM0L1306.** The STM32G031 fails on its current at rest:

| | Current at rest, 25 °C max | 85 °C max | Stops at | Memory at 85 °C **[C]** |
|---|---|---|---|---|
| STM32G031, Stop 1 | 16 µA | 120 µA | 2.08 V | 0.4 s |
| MSPM0L1306, standby with its timer | 1.7 µA | 6.2 µA | 1.61 V | 13 s |

From the makers' sheets, with `C890` at 70 µF real (estimate) from 2.8 V, without the short wake-ups. The memory has to last over 1 s. 

### The chip as drawn

`U36`, **MSPM0L1306SRHBR since 2026-12-22,** 32 pins, 5 × 5 mm, for the reading of `VWIDE`. Every signal stays on its port. Only `TRIP_OK` moved from PA21 to PA12, turned round by `Q75`. **Pins checked by the audit against TI's SLASEX0D, figure 6-2. Land pattern `RHB0032E` from KiCad, unchanged, checked by kore:** pads 0.875 mm long instead of TI's 0.6, so 2.875 mm from the centre stay free, and no track in the 0.275 mm between pads and ground pad. Our own vias there have to be filled, plugged or tented under paste. The 28-pin version was checked. PA13 is free, it can't measure.

| Pin | Net | Use | Held without a program by |
|---|---|---|---|
| 10 PA6 | `RUN_WAVE` | the wave | `R931` low: off |
| 15 PA11 | `LATCH_EN2` | second switch | `R941` low: off |
| 6 PA2, 27 PA23 | `TEST_HOT1`, `TEST_HOT2` | make one switch read "hot" | `R958`, `R959` low. High only means off |
| 31 PA27, 30 PA26, 20 PA16 | 48 V, pack, `VSYS_OR` | measured | dividers |
| 29 PA25 | `SYS_PU` | start test, measured | divider |
| 21 PA17 | module supply | yes or no | divider |
| 26 PA22 | `TSENS` | `TH1` | 470 kΩ in series |
| 28 PA24 | `SHUTDOWN_REQ*` | low = request, only while the module's supply is good | divider |
| 8 PA4 | `FAN_DEAD` | read | divider |
| 1 PA0 | `LATCH_TX` | version and state to the module's UART1 | open drain, `R942` to 1.8 V |
| 3 NRST | `TP3` | reset | `R934` high, `C916` |
| 22 PA18 | `TH2`, and the bootloader request | second sensor | `R935` low |
| 23, 24 | `TP1`, `TP2` | programming | chip's own pulls |
| 4, 32 | supply, `VCORE` | `C914` 100 nF with `C890`; `C915` 470 nF | |
| 19 PA15 | `V12` ahead of the ideal diode | measured | divider |
| 14 PA10, 13 PA9 | `OV_TEST`, `OV_CLEAR` | test of the over-voltage trip; `OV_TEST` also tests `Q15` when 48 V comes back, through `D55` | open: `D51`, `R1053` and `R1040`, no effect |
| 2 PA1, 7 PA3, 9 PA5 | `L_HDQ`, `CHG_FLOW_N`, `CHG2_ON` | second charging stop, `HEAD_POWER.md` | `R1063` low: no charging |
| 25 PA21 | `VWIDE` | measured | divider |
| 11 PA7 | `WB_HOLD` | holds the 12 V converter off, through `Q76` | `R1149` high: no 12 V |
| 12 PA8 | `L_EN` | enable contact at the plug | `R806` low: contact open |
| 16 PA12 | `L_TRIP_N` | go-ahead for the over-voltage test, upside down | `R1146` high: no test |
| 18 PA14 | `SW_HOLD` | opens only the 48 V switch, through `Q66` | `R1036` low: not held, but then there is no `RUN` either |

- **A blank chip** starts its bootloader. That uses PA0, PA1, PA22 and PA23. None of them can make the wave or drive `LATCH_EN2`.
- **The module can only listen.** The one line between them ends at a pin the chip only drives. That pin is also the bootloader's data line, but its clock is on `TP3` only.

**Watchdog (coordinator's rule: no first edge before it reads back as running).** It runs from its own 32 kHz clock. TI's manual (SLAU847F) has a running bit, `WWDTSTAT.RUN`, and a window:

- one pass of the main loop per 1 ms, so the wave is 500 Hz
- restarted every fifth pass, period 7.81 ms, first half closed
- so a loop that makes a wave under 320 or over 640 Hz resets the chip **[C]**, before clock tolerance. All of that is inside the detector's good range

**After a reset** all outputs are off until the inputs are read and the memory is checked. The memory is two opposite copies:

| Memory | Chip's own supply was gone | Any other reset |
|---|---|---|
| good, head was running | starts by the normal rules | latched off, counts as a hardware cut |
| good, latched off | latched off | latched off |
| bad | fresh start: both supplies were gone for over 13 s | latched off |

**For the program (audit):**

- `TH1` and `TH2` are measured against the chip's own supply, not its fixed reference. They run from `TEMP_3V`, which moves between 2.8 and 3.1 V with it.
- When both supplies go, all outputs off and asleep within 20 ms. The wave alone takes about 0.27 mA from `C890` and would cut the memory to about 0.3 s.
- The digital input of pin 17 is switched off, to keep its leakage low.

**Checked by the audit at f5572573:** `U36`'s 20 pins and supply parts, and the values of the temperature cut. Pins 13, 14, 17 and 20 at 03cd0bf9. All small N-channel FETs are now onsemi FDV301N (the audit's proposal), because the NX3008NBK sheet was missing. `R894`/`R936` went to 47 kΩ and `R895`/`R937` to 22 kΩ, so 19 µA of leakage can't switch `Q40` or `Q54` on.

### Two switches in series, tested at every start

**First board, no pack (2026-12-23): everything below about `Q15`, `U15` and `VBAT` doesn't apply.** The first step drives nothing. See `BATTERY_BLOCK.md`.

`Q40` and `Q54` both have to be on. Each has its own gate resistors, its own driver on `TEMP_OK` (`Q41`, `Q55`) and its own chip signal (`Q52` needs the wave, `Q56` a steady high). They carry only the enable signal, about 0.1 mA. **The head's current doesn't pass through them, so they add no voltage drop or heat.**

The chip measures `SYS_PU` while exactly one thing holds it off. Over a quarter of `VSYS_OR` (audit; less can be leakage when hot) means that part doesn't open, and the head doesn't start:

| Step | Time | Finds stuck |
|---|---|---|
| `TEST_HOT2` high, everything else off | 800 ms | `Q15` and `Q44`, see below |
| everything off | 500 ms | both chains |
| second on, no wave | 2 ms | `Q40`, `Q52` |
| wave, second off | 300 ms | `Q54`, `Q56` |
| both on, first reads "hot" | 2 ms | `Q41` |
| both on, second reads "hot" | 2 ms | `Q55` |

- **Good parts:** `SYS_PU` stays empty through the whole test, so the module and the pack notice nothing. With the test of `Q15` and `Q44` below, the start takes 1.6 s longer.
- **A stuck part:** `SYS_PU` has voltage for 1 to 2 ms. The chip then switches off every way it has, both "hot" pins included. `SYS_EN` needs about 8.5 ms to rise and reaches roughly 0.5 V of 2.3 V, so the converters and the module stay off **[C]**.
- **This includes `Q54` and `Q56`.** An earlier version let the module's supply come on for up to 0.2 s in that case. So there's no short supply pulse to compare with NVIDIA's sequence, unless two parts fail together.
- **Before the switches, the chip tests `Q15` and `Q44` (drawn 2026-12-22, audit hasn't read it).** The 48 V switch is held off for the whole step.
  - **`Q15`:** `TEST_HOT2` also turns `U15` off through `Q62` and loads `VSYS_OR` with 2.8 mA through `R995` and `R998`. A good `Q15` then drops 0.35 to 0.7 V in its body diode. The chip compares `VSYS_OR` before and after with the same divider, so the divider's error cancels. Under 0.2 V: shorted, found up to 30 Ω **[C]**.
  - **If `Q15` is shorted,** the head runs from the pack only while no 48 V is there, and says so. With 48 V it stays off. If the neck is plugged in meanwhile, the switch can stay on for the 0.1 to 0.2 s that `RUN_OK` needs to empty. That only matters if `Q1` or `U3` shorts in the same moment.
  - **Tested again on every return of 48 V** while the head runs from its pack, before `Q44` closes (`Q15Live`, hart and coordinator, 2026-12-22). `OV_TEST` now also turns `U15` off, through `D55`, for 8 ms. A good `Q15` lets `VSYS_OR` drop by 0.35 to 0.75 V, a shorted one doesn't. Three tries, then 48 V stays off and the head says why. Takes 0.2 s at most in the model, `VSYS_OR` 0.85 V lower for 8 ms. It waits until `V12` is under 6 V, because the pulse could set the over-voltage latch from 7.9 V up.
    - **Also after a break of a few ms.** The first version waited until `V12` was gone, so after a break under about 0.1 s `Q44` closed untested. Now one sample of 48 V under 29.8 V is enough: `U32` opens at 27.4 to 28.9 V, so it may have opened (audit; my 29.5 V missed dips to 31 V), and `Q44` stays open until the test has passed, also if 48 V comes back slowly.
    - **`Q3` shorted** (audit): the pack then holds `V12` up and `Q15` can't be tested. If `V12` hasn't fallen 0.3 s after 48 V went, or 0.6 s after it came back, 48 V stays off: "12 V switch doesn't open, the pack feeds the 12 V rail". The start test looks for it too: `V12` has to be under 3 V while 48 V is held off (`q3_opens()`). Then the head runs from the pack only without 48 V, as with a shorted `Q15`.
    - **Every dip in the audit's `cases12.rs` was tested with the old values** (28, 31 and 32.5 V, 40 to 300 ms). With the new ones, 25 to 29.5 V in my model, and a shorted `Q3` always ends in "held off". That also closes the case with `Q3`, `Q15` and `Q1` shorted.
    - **It finds less than the start test:** a short under about 0.1 Ω at 2 A, the start test up to 30 Ω.
    - **For the program:** the short hold (`soft`) has to be set within a few ms of `V12` going. `U32` closes by itself after 29 ms.
  - **Not covered:** a pack plugged in while the head already runs on the neck. The next return of 48 V or the next start tests it.
  - **`Q15` that never turns on** (`C790` shorted, `U15` dead): freeing `U15` changes nothing either, but `VBAT` stays 0.35 to 0.7 V over `VSYS_OR`. The head then runs from the neck, without walking, and doesn't start from the pack alone (`q15()` and `may_run()`).
  - **`Q44`:** 48 V is there and `VSYS_OR` is over 6 V and above the pack: it doesn't open, no start. **It can't be seen with a pack over about 12.0 V,** because that hides the rail's 12.3 V. The next start with a lower pack or without one finds it.
  - **`U15`'s enable comes from `VSYS_OR`, not from the pack,** so no part joins the 12 V rail to the pack here.
- **What the two still share:** `TEMP_OK` itself. The test can't see `U28` stuck high. The second sensor does, once it gets hot.
- The module's switch (`U24`) stuck on isn't covered by the test. After every stop the chip checks that the module's supply has gone and reports it if not.

### Run path

**Drawn, pin check still to come.** `RUN_WAVE` goes through a low-pass and a charge pump (`R932`, `C913`, `C911`, `D34`) into `RUN_OK`. `Q52` then allows the module, 5 V and 3.3 V, and `Q53` the 48 V switch. Without `RUN_OK` both are off. All values calculated, nothing measured.

| Wave from the chip | `RUN_OK` | Head |
|---|---|---|
| 320 to 640 Hz, the watchdog's range | 1.65 to 1.85 V; 1.55 to 1.75 V with 5 µA of hot leakage in `D34` | on |
| about 20 to 200 Hz, or 3 to 5 kHz | 0.4 to 1.5 V | not defined, may be on or off |
| 10 kHz and up, or none, or stuck high or low | 0 to 0.15 V | off |
| wave stops | under 0.6 V after about 0.12 s, 0.3 s with `R930` or `R933` open | off |

**One part failing:**

| Part | Effect |
|---|---|
| `D34` open or shorted, either half | off |
| `C912` open | still on with a wave, off without |
| `C911` shorted | works, but a pin stuck high would then count as run |
| `R930` or `R933` open | off takes twice as long |
| `C913` open | fast oscillation would count as run |
| `Q53` shorted | 48 V switch stays on, module and 5 V still go off |
| `Q52` shorted | the second switch still works. Found at the next start, which is refused |
| `Q40` shorted | the same |

**What only the chip's code catches:**

- A stopped fan: the fan timer cuts by itself, but without the latch the head starts again after about a second, for another 43 s, over and over. The temperature cut limits the heat.
- A clean shutdown: the module is off, but 5 V and 3.3 V stay on until the pack is empty.
- An empty pack: `U23` needs 10.3 V to start (9.9 to 10.7) and stops at 7.15 V (6.85 to 7.45). Until +5V is up, about 3 ms, the gap is only 0.5 V; the module's supply rises over 27 ms, so little is drawn by then. A weak pack that still drops out counts as empty, not as a hardware cut, and gets one try. A cold pack can recover to about 11 V, so voltage alone isn't enough. **hart is changing the pack:** after an empty cut without a charger it switches itself off within 1 s, and only its button or a charger brings it back. Draft PR #124, not merged, so **waits on hart**. Then the latch's "pack came back" always means a person or a charger, with no counting and no drain.
- The second hardware cut in a row: no report mode.

None of these can overheat the head as long as the temperature cut works.

**Out of date since 2026-12-22: the charger sits on this board now, USB-C no longer charges. See `HEAD_LFP.md`. `U12`, `U17`, `U19`, `U49`, `F1`, `U34`, `U35`, `U41` and `D12` are gone, `U48` is another chip.**

**The charge logic has its own supply since 2026-12-22** (`U41`, 1.8 V from +3V3, held under 5 V by `D45`). It can have power while the module is off or booting. Then both inputs are held low by `R919` and `R921`, `U34` sees no edges, `CHG_ALIVE` and `CHG_FULL` stay low and `U19` stays off. While +3V3 rises, a level change on "pack plugged in" can't start `U34` either, because its toggle input is low. Read from the circuit, not modelled or measured.

**Charging doesn't depend on this chip.** `U34` ends it within 0.1 s without the module's toggle, `U19` limits current and voltage, and the pack has its own protection. The links aren't fitted yet either.
