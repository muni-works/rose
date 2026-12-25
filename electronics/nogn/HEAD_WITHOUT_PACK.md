# Does the head need its own battery? nogn's part

**Decided by Cam, 2026-12-22: option B, three LFP cells, no capacitors.** What that changes here: [HEAD_LFP.md](HEAD_LFP.md). This page stays as the comparison.

For the one-page table of hart, skul and nogn (coordinator, 2026-12-22). hart's reason: hot gas from a cell needs about 14 cm² at each end for 5 Ah, about 8 cm² for the mini's P28A (rose#36). **On paper only. The board isn't changed for it.**

**[D]** maker's sheet, **[C]** calculated, **[E]** estimate. **Nothing here is measured.** One board serves mini and pro with the same computer, so the figures are the same for both.

## Short version

- **The board runs from the neck alone today.** Any brief break in the neck then ends the computer's run. **Over about 0.05 ms the head stays off until a person comes,** because nerv's breaker takes the refill for a short (nerv, from the drawing).
- **Clean shutdown: 470 J for 13 s, 720 J for 20 s.** That's five capacitors of about 110 to 180 F, too big for this board.
- **A small buffer for 1 s is enough to save files,** about 36 J, five capacitors of about 10 F. The system then has to stand a hard switch-off. It has to today as well, because the pack can cut off without warning.
- **About 124 of 763 parts and 10 cm² of part area could go,** if USB-C stays for data only. Nothing is dropped until it's decided. The buffer takes some of that back.
- **If cells stay: three LFP cells in series fit the board better than four.**

## 1. Load

| At the 48 V input, not charging | Realistic | Worst |
|---|---|---|
| Computer in the 15 W mode, taken as "idle" | 30 W | 42 W |
| 20 W mode, the most while walking (coordinator's rule: 47 W on the 12 V side) | 36 W | 47 W |
| 40 W mode, standing | 59 W | 71 W |
| the same with a Wi-Fi peak | | 74 W |

Loads **[E]**, converters at 93 % **[E]**, sum **[C]** (`HEAD_POWER.md`). True idle isn't known. How long a Wi-Fi peak lasts isn't known, nor are the module's own short peaks (bench row 101).

## 2. The neck alone

**By calculation it carries all of it, if the neck is built for 3 A.** Highest load at 36 V: 2.1 A.

| Limit | Value | |
|---|---|---|
| nerv's port 5 | 3.45 to 3.9 A | [C] nerv, proposed. Boards of today 1.74 to 1.96 A |
| Our input switch `U32` | from 2.2 A | [C]. At 34 V that's 58 W for certain with room, 74 W needs about 36 V |
| Our 12 V converter | designed for 60 W, limits near 84 W | [C]. The 40 W mode's worst case needs 66.5 W, no margin |
| Contact in the neck | **the open question** | Pins not tested at 3 A. A worn one may be good for only 1 A [E] |
| Cable, slip ring | gauge and length not chosen; no slip ring in my papers | nerv and gryp |

**A break is worse than a sag:** our capacitors last under 1 ms. The power is back 2.7 s later by the latch rules, then the computer boots. **How long that takes isn't measured.** The pack bridges such breaks today.

## 3. Shutdown

- **"Power is going" to "off": not measured.** Bench row 9 wants under 20 s; our plan uses 13 s.
- **To "files are safe": about 1 s [E],** if programs save as they go and only the rest has to be written. Not measured.
- **Shedding load first: yes.** Speakers go off without software, then the 20 W mode: **36 W at 12 V, worst case [C]**. The mode change isn't timed; the rule gives it 3 s. In the first second it may still be 58 W with the speakers and microphones off.
- **Lowest voltage:** 34 V at the neck plug. On the 12 V side the module wants 8.0 V; I count with 9 V.

**Buffer on the 12 V side,** from 12 to 9 V, 93 %, 30 % lost to age:

| For | Energy | Whole buffer | Five in series, each | Size [E] |
|---|---|---|---|---|
| 1 s at 36 W, save files | 36 J | 1.8 F | 9 F | about 15 cm³ |
| 1 s at 58 W | 58 J | 2.8 F | 14 F | about 20 to 25 cm³ |
| 13 s at 36 W | 470 J | 23 F | 115 F | about 110 cm³ |
| 20 s at 36 W | 720 J | 35 F | 175 F | about 160 cm³ |

**A longer buffer, to carry the robot over a break in the neck while walking** (coordinator). At 47 W, the most while walking:

| Break bridged | Energy | Five in series, each | Size [E] | Weight [E] | What the robot can do in it |
|---|---|---|---|---|---|
| 1 s | 47 J | 11 F | 15 to 20 cm³ | 20 g | save, report. **It doesn't walk on** |
| 3 s | 141 J | 34 F | 35 cm³ | 45 g | a bouncing contact, no more |
| **5 s** | 235 J | 57 F | 55 cm³ | 70 g | finish the step, stand, save |
| 10 s | 470 J | 115 F | 110 cm³ | 130 g | same time as today's rule for "48 V back, may go on" |
| 15 s | 705 J | 172 F | 160 cm³ | 200 g | a whole sit, about 13 s |

- **As drawn today no buffer bridges a break in the neck** (nerv, from the drawing). A break of both 48 V contacts over about 0.05 ms, or of a seat contact over 0.045 ms, makes nerv switch the head's power off until a person comes. The table only holds once nerv's seat filter is slower and our 16 µF refill gently ([NECK_CONTACT_TEST.md](NECK_CONTACT_TEST.md)). Until then the buffer gives time to finish and save, not to carry on.
- **I'd take 5 s:** walking stops at once when the neck breaks, and nerv does the sit. How long finishing a step takes isn't measured, that's rose's figure.
- **10 s is already about twice the volume of the mini's three P28A cells** (about 50 cm³), and about as big as the whole pack with its case (110 cm³, hart).
- **After a break it has to fill up again:** 235 J take about 25 s at 10 W. No walking until then.
- **It only uses 44 % of what's stored,** because the voltage may only fall from 12 to 9 V. A small converter behind it that works down to 6 V would use 75 % and save about 40 % of the volume. That's one more part that can fail.
- **At 47 W about 5.6 A flow.** Small capacitors lose too much voltage at that; the maker's figures decide the final size.
- **It covers a break in the neck only.** If the body's 48 V is gone, the legs have no power either.
- **Better first: make the break unlikely.** Two contacts for each pole, and a count of breaks from the shake test. That decides whether 1 s or 5 s is needed. Plan: [NECK_CONTACT_TEST.md](NECK_CONTACT_TEST.md).

- **It also needs** a charging limiter, voltage balancing for each capacitor and an ideal diode into the 12 V rail, so `Q15` and `U15` or something like them stay.
- **Voltage drop inside the capacitors isn't in the table.** With 10 F parts at 4 to 6 A it may cost about 1 V **[E]**, so the size may grow.
- **Not harmless either:** their liquid can burn, there's just much less energy in them. Most are rated to 65 °C, and heat ages them. No type chosen, no sheet read.

## 4. The board without a pack

**Goes [C], from the netlist, areas from the pads:** charging from USB-C and neck with both switches, `U12` and its memory, `F1`, the pack's leads `J14`, its data wire, the wake-up, the latch chip's second supply `U27`, `Q15` with `U15` if there's no buffer.

**Changes:**
- **The 19 and 21 V limits at the pack contact go.** The 12 V rail's clamps and the cut-off stay, the module and our own parts still need them.
- **Start from the neck works today,** from 40 V up at the first start (3.33 V per cell).
- **The clock loses the time** without power: it hangs on the pack. It needs a coin cell, a capacitor or the network.
- **Tests with the pack carrying the head** (48 V switch, pack resistance) go. The 48 V switch is then tested only at start.
- **"No pack, no walking" falls.** Something else has to take its place, see 6.
- The latch chip's and supervisor's rules for the pack have to be written again.

The pack's 12 V isn't needed anywhere else.

## 5. LFP

| | Fits? |
|---|---|
| **3 in series,** 7.5 to 10.95 V | **Yes, most of the range.** Always under our 12 V, so the neck keeps feeding the head. Usable down to about 3 V per cell at rest; below that the module's 8.0 V gets close. The lower voltage means about 10 to 15 % more current |
| **4 in series,** 10 to 14.6 V | **Not as drawn.** At rest about 13.2 V, more than our 12 V rail: the pack would feed the head on the neck too. 14.6 V is over our switch-off at 13.3 to 13.6 V and may trip the module's cut from 13.5 V |

The charger sits in hart's pack and is set to 12.45 V. Our board only feeds it.

## 6. What gets lost without a pack

| Today with a pack | Who needs it |
|---|---|
| **Bridging a break in the neck.** Without it the computer is gone, also in the middle of a step | **The robot while walking. The only big loss** |
| Bringing a sit to its end, reporting "arm blocked" | nerv runs the sit itself. Without a report it takes the arm as blocked, so a sit after a dead head may not happen. **1 s of buffer is enough to send that message** |
| Staying on while the body's battery is swapped | Convenience: one restart for each swap |
| Running off the robot | Nothing in my papers needs it. For service the head can sit on a bench supply |
| Shutting down cleanly after 48 V is lost | replaced by "saved at any time" |

## My view

**C with a 5 s buffer if the robot has to walk without help, or 1 s while it's on the overhead support, and only if the neck passes a contact test** (vibration, worn pins, 3 A, breaks counted). Two contacts for each pole, a stop that nerv finishes without the head, and a restart that's been timed come first. If the neck fails the test, **B with three LFP cells** is the next best for this board. Hot gas and room are for hart and skul to judge.
