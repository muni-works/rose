# Head battery with one cell: parts plan

2026-12-22, hart, for the Coordinator, audit and nogn. **On paper. Nothing drawn, simulated, measured or ordered, no maker asked. No signature.** Why one cell, and the rule for people nearby: [`HEAD_LFP.md`](HEAD_LFP.md) 6h and 6i. **No cells in a head near people until the tests there have passed. Charging stays locked in hardware until audit signs it.**

## 0. Until Cam decides: the head works without the cell

Coordinator, 2026-12-22. **The head is built so that it works fully without the cell, on the robot and on the desk base.** The cell's space, floor, gas opening and neck switches stay. Without it the head goes dark during a swap and starts again on the neck.

**What else is lost without the cell** (hart, on paper; nogn and skul are asked to check):

| | without the cell |
|---|---|
| neck contact opens for a moment, or nerv switches off | **the head goes dark while the robot is walking,** not only in a swap. nogn's capacitors carry it for 0.3 to 0.6 ms while walking, 0.7 to 1.7 ms at 15 W (nogn, by hand). **So any contact that opens means dark, and the legs must sit down without the head before it may walk freely.** That was a must already. **Now the rule (Coordinator): with no head at all the legs finish a step, stand still and sit the robot down.** rose owns the motion, nerv runs it. So a dark head is normal, not an emergency, and the battery side doesn't have to prevent it |
| planned swap | the computer has to shut down first. Pulled without asking, it loses power while writing: files must survive that |
| after a fall that breaks the neck's supply | no voice, no light, no message |
| our own beeper and light | not needed for gas, because there's no cell. For heat on nogn's board see the next line |
| **heat line on nogn's board** | was to run from the cell. **It has to work from the neck's 48 V alone,** and cut it. Today it doesn't: `Q44` only opens through a program. nogn's proposal: three sensors in series at `Q1`, `Q2`, `Q44`, fed from in front of `Q44`; heat or a broken wire opens `Q44` and pulls `SEAT2`, nerv locks. **A hardware heat line is a must for the first version (Coordinator, 2026-12-22). audit: yes with changes, nogn may draw it.** It has to act within 1 s at 130 W, 6 s at 21 W, 26 s at 5 W, also in pulses; the bench shows it. Open: nerv's half, and how fast nerv ends it below about 22 V at the neck |
| the computer's clock | stops off the neck, gets the time from the network after a start (nogn) |
| `SEAT1`, the two neck switches | nogn reads `SEAT1`. **No switch contacts for the battery in the first heads (hart, 2026-12-22):** nerv gives 48 V only with the flat lock's switches A and B both made, and without the cell nothing else feeds the head. nogn still has to say whether its board needs them. Only the space for the later contacts is kept |
| start on neck or base | nogn's board has to start from the 48 V alone, with nothing on our contact. Yes by the drawing, bench row 126 shows it |

**So that nobody fits a cell into an empty bay by accident:**
1. **A block fills the bay,** screwed from inside, marked "no battery, don't open". No loose cell fits beside it. skul agrees (2026-12-22): a closed aluminium box, 25 × 79 × 32 mm, 1.5 mm walls, about 40 g like the cell. **Welded or glued shut for good,** because an 18650 would fit inside it. It touches only the steel, no wire and no other metal. **Its weight is on purpose, don't save it (Coordinator):** balance and the figures for falls then hold for the head with and without a cell. The weight of our board still has to be added, once it's known. **In all 240 g (skul, by hand): steel round the space 120, gas way 80, block or cell 40.** The first heads weigh about 1.16 kg with it, without neck and turn motor. All first heads carry it (Coordinator). If Cam drops the cell for good, it all comes out.
2. **Our board, its leads and the plug for them aren't fitted.** Not only unplugged. nogn's pads for us (`J14`) stay unsoldered and covered.
3. **No holder, no bare 18650 clip,** ever. The later cell comes only as a finished unit with its board and a plug of its own shape. No shop cell fits.
4. **nogn's `Q15` and its chip `U15` aren't fitted.** So there's no path for our 11 V at all, whatever a program does.
5. No charging parts for the cell on nogn's board.
6. The head's label says "without battery", and the build list has a line for it.

The gas opening stays closed by its foil or flap, so no water or fingers get in. The weight of cell and board, about 40 g and the board's, is missing at the back: skul checks the balance, the block can make up for it.

## 1. What it has to give

From nogn, by hand: **26 W at the contact from 2 ms after the neck fails, 18 W after about 1 s.** That needs the computer in a 14 W mode while walking, which rose still has to confirm. For a planned swap 18 W from the start.

The cell: LithiumWerks APR18650M1B, 1.2 Ah, 3.96 Wh, under 16 mΩ at 1 kHz, 30 A steady, not under 2.0 V [1]. **Its own limits are far away. Age, cold and heat limit it.** Converter 90 %, 5 mΩ of wires and switches, cell half full:

| cell | assumed resistance | at 18 W | at 26 W | at 30 W |
|---|---|---|---|---|
| new, warm | 26 mΩ | 6.5 A, 3.1 V | 9.7 A, 3.0 V | 11.4 A, 3.0 V |
| **aged, warm** | 52 mΩ | 7.0 A, 2.9 V | **10.9 A, 2.7 V** | 13.3 A, 2.6 V |
| aged, cool | 78 mΩ | 7.6 A, 2.7 V | **13.4 A, 2.2 V, hardly any margin** | **no** |
| aged, cold | 156 mΩ | **no** | **no** | **no** |

- **How long, aged, from 40 °C:** 18 W for 3.5 minutes, then it reaches 53 °C. The 26 W for a second don't count in that. From 45 °C only about 2 minutes.
- **The resistances are guesses.** The sheet has no figure for an aged or a cold cell. The page before said "three times the aged value at 10 °C", but the sums there used three times the *new* one. **So the cold figures there were too good.**
- **So the cold decides at the start, not a table:** the board takes a known current for a second and works out the resistance. **Over 60 mΩ at the cell: no walking and no swap,** until it's warmer. That's 26 W with about 2.6 V left. **Once at the start isn't enough (audit),** a robot can walk from a warm room into the cold: again with every daily test, and no walking with the cell under 10 °C, the rule we already have for the body.

## 2. 25, 28 or 30 W?

**On the neck: 28 W for about 1 s, then about 23 W. In the hand: about 21 W from the start.** Decided by the Coordinator, 2026-12-22; audit judges the version for the hand.

- 26 W plus nogn's peaks need more than 25. An aged warm cell gives 30 W just about, a cool one doesn't.
- **An output switch with a timer does it without a program** [2]: over its limit for longer than the timer, it switches off and stays off.

  | setting | typical | with all tolerances |
  |---|---|---|
  | **neck seated:** limit, 2.1 A at 11 V | 23 W | 20.8 to 25.4 W |
  | time over it, 2.2 µF | 1.9 s | 1.1 to 3.2 s |
  | **no neck:** limit, 1.9 A | 21 W | 18.8 to 23 W |
  | time over it, 0.12 µF | 0.1 s | 0.06 to 0.18 s |

- **On the neck 26 W for 1 s always work. In the hand everything over 23 W is cut within 0.2 s, without a program.** The rule says 1 s.
- **18 W in the hand is close to the lowest limit of 18.8.** So nogn aims for **15 W or less** on average during a swap (2026-12-22, a goal, nothing measured). Its guess for the peaks: the computer 18 to 20 W for up to 20 ms, which fits. The SSD up to 23 W for up to 1 s, which doesn't, so it's read-only before "you can lift it". Bench row 132 measures it. If the average ends up at 17 or 18 W, the head sleeps at about 5 W during a swap instead. **An accepted fallback (Coordinator).** It needs a few more wires on nogn's board and nobody has tried it.
- **nogn's capacitors don't help against this switch:** it lets the full current through until its time is up, so the voltage never sags. **A sister part, TPS259470L, holds the current at its limit instead** [2]. **Not taken:**
  - It would gain little: 0.35 to 0.5 J against 4 W too much is about 0.1 s. 0.22 µF instead of 0.12 at the timer gives about the same, 0.11 to 0.32 s, and still switches off.
  - It doesn't switch off when the time is up. It only stops once the chip is too hot, about 154 °C. A fault would go on being fed at the limit, and "over 23 W is cut within 0.2 s" would be gone.
- **Over about twice the limit the switch opens at once** and tries again after 30 µs with the current held. nogn's capacitors do carry that gap.
- **The head doesn't start in the hand.** Nobody knows what the computer draws while booting. Only both switches at "seated" allow a start. If it goes dark in the hand, it stays dark until it's back on a neck, also after a trip. In a normal swap it stays on (Coordinator agrees, 2026-12-22).
- **How the switch knows:** two small switches in the head feel the neck itself, not over its plug. gryp has places for them in the head's half of the lock (2026-12-22): two separate gaps, about 13 × 5 × 6 mm each, pressed by the claws only once the head is fully locked. No part chosen, no wires drawn. Each one drives a small transistor on our board, and those change the limit's resistor and the timer's capacitor, without a program. **The long wires never go to the limit pin itself:** noise or a second reader there would shift the limit. Nothing connected means the lower limit. A neck whose supply fails still counts as seated. nogn reads both lines too, each through a resistor of its own, big enough that neither 0 V, 3.3 V nor a dead chip on its side can make "seated": 100 kΩ there, our pull-up 10 kΩ or less (nogn). `SEAT1` comes to us through about 220 kΩ, if audit agrees, because the gas signal runs on that line too.

  **With the flat lock (gryp, #234, 2026-12-22; audit says yes through gryp, and reads this page before the switch is chosen):** nerv reads switch A (latch fully up) and B (last bit of the turn) and wants nothing else on those wires. For the head with a cell, A and B each get a second, separate contact for our board. No third and fourth switch. nerv's message can't replace them: in the hand there's no nerv, and the limit has to work without a program.
  - **One that sticks sticks for nerv and for us. That's acceptable here:** A and B feel different things, so ours then disagree (table below: no start), and nerv finds it at the next swap, where both have to open.
  - **Conditions:** the two contacts in a switch share no terminal; pressed = closed; good for 0.3 mA at 3.3 V (small-signal contacts, such as gold); A and B on two separate plugs, as before; the desk base presses both too.
  - Pressing the latch opens A first. The limit stays at 28 W until B opens as well.
  - **audit's conditions:**
    1. Our contacts and nerv's are electrically separate.
    2. A and B disagree on our side, or we and nerv read different things: no start, and the cell gives nothing to the neck. The 28 W in the table go only to the head's own board.
    3. **"Head on a neck" alone never puts the cell's voltage on the neck's pads.** Two stuck switches would leave open pads live.
  - **How hart meets 3: the cell never feeds the neck at all,** with any switch position. Our board only gives about 11 V to nogn's. **It can't get back to the pads through nogn's board with one part failed (nogn, 2026-12-22, on paper, #54 `b0b693f5`, `HEAD_POWER.md`, "Pack voltage").** `Q1` and `Q44` conduct backwards and don't count. `Q3` and `Q78` block, and both would have to be shorted. Then 7 to 11 V are on the pads, and only our limit holds the current.
    - Both are tested at every start: `Q78` together with `Q1`, `Q3` by the 12 V rail falling under 3 V while the 48 V are held off. So far only in nogn's models.
    - **Before a head with a cell: a bench test with each of the two shorted** (nogn).
    - A hot `Q78` leaks up to 100 µA, about 2 V on open pads.
  - **No third contact for nogn (gryp).** `U37` reads *our* two lines, through 100 kΩ each, and compares them with nerv's message. No start if A and B disagree, if they don't match nerv for about 0.5 s, or if nerv says nothing. Not programmed, the two inputs aren't drawn, and nogn is asking nerv for the bit.
  - **A difference only stops the start, it doesn't switch our output off (hart).** While the robot walks, the head keeps its power so it can sit down. The neck gets nothing from us either way.

  | the two say | limit |
  |---|---|
  | both "seated" | 28 W for a second |
  | **both "no neck"** | **21 W, no start** |
  | they disagree | stays at 28 W for a second, no start and no swap, and the robot sits if it's walking |
| both "no neck", but nogn's `SEAT1` says seated | 21 W, fault, the robot sits |

- **The two switches come in on two separate plugs** (audit). The last row finds a loose one before the neck fails.

- So one bad switch can't take away the power for sitting down. One that's stuck at "seated" shows up at the next lift. A wire that breaks reads "no neck".
- **A head that's lifted without asking goes dark within 0.2 s.** hart and audit had accepted that.
- **On the neck the 3.2 s stay, but only with one more wire (audit).** 25.4 W for 3.2 s are 81 J. On top of up to 95 J before nogn's cut that's 176 J, more than the 130 J the hot wall is planned for. **So nogn's cut and the heat line also switch off our output switch, in hardware, and it stays off.** A neck that only loses its supply must not do that.
  - **As a loop (nogn, 2026-12-22, paper):** our board feeds it from the cell, it runs through heat sensors on nogn's board and back. No voltage back means off: heat, a broken wire, or nogn's cut pulling it to ground. Our board remembers it. nogn's board without supply doesn't trip it, that would break the takeover.
  - **nerv's start test must leave the loop alone.** It pulls for 0.13 to 0.57 s (nogn, calculated), maybe also after every seating; nerv is asked. The head lives from the cell alone then, for about 5 to 10 s. So waiting 20 ms, hart's first idea, doesn't work.
    - **nogn's way, agreed:** a second small transistor in series with the one that pulls the loop, opened by nerv's enable wire. Enable is low during the test, so nogn's cut can't pull the loop. In a real fault enable is high. Our board acts at once.
    - Heat on nogn's board still trips the loop at any time, also with enable low.
    - **Its own daily test:** with the head running from the neck, nogn's cut pulls the loop once, our switch has to go off and be armed again. Nothing goes dark, the neck feeds the head.
  - **Arming again:** only with both neck switches at "seated" and the loop whole, by an edge from our processor, so a stuck pin can't hold it armed. Never in the hand.
  - The loop is tested at every start on the neck.
  - **Must be closed before anybody is shown a swap (Coordinator, 2026-12-22), not only before shipping. Tested by really putting a head on a neck,** not only in the drawing: at least 100 times in all (hart's figure), slowly, fast and crooked, on a robot that's running and on one that's just starting. The head stays on each time, also a minute later. **One failure at any point: find the cause, fix it, and the count starts again at zero (Coordinator).** With a cell only after the rule in 6i allows it; before that on the bench with a supply in the cell's place.
- **The timer starts again each time the current drops below the limit.** A part that burns in pulses can last longer.
- **A part burning under about 21 W isn't seen here at all.** For that there's only the line with heat sensors on nogn's board. **So it has to be drawn and tested, it's not an extra.**
- **Overload:** the converter then gives what it can, the voltage sags, nogn's board switches off under 7.15 V.

## 3. Parts

**Output 11.0 V,** so that nogn's board starts from the pack alone (10.8 to 11.2 V).

| | what | example | why it's needed |
|---|---|---|---|
| 1 | cell, welded tabs | [1] | |
| 2 | **fuse right at the cell,** about 25 A | not chosen | the only thing that works when everything behind it is shorted. By hand 100 A and more in a dead short |
| 3 | **main switch `QD`,** one N-FET, about 1 mΩ | not chosen | opens on overcurrent, empty cell, heat |
| 4 | **first guard:** voltage and current, drives `QD` and charge switch 1 | ABLIC S-82N1B family: 3.5 to 4.6 V ±15 mV, empty from 2.0 V, no charging near 0 V [3] | set to 3.75 V and 2.3 V, about 20 A |
| 5 | **second guard,** overcharge only, drives charge switch 2 | TI BQ29706: 3.85 V ±20 mV [4] | shares nothing with the first |
| 6 | **charge line of its own,** 1 A fuse, two small switches in series | | **the big current never flows through them, so they can be small** |
| 7 | **converter 2.3 to 3.6 V up to 11 V** | see below | |
| 8 | **output switch** | TI TPS259474L: 2.7 to 23 V, limit ±10 %, adjustable timer, stays off, never lets current back in [2] | overvoltage off at 12.5 V, limit, contact dead when it's off |
| 9 | processor, straight from the cell | as on the body boards | measures, tests, talks |
| 10 | two temperature sensors: cell, converter. The cell's also on a comparator of its own | | heat opens `QD` without a program |
| 11 | gas line, heat line, own beeper and light, run from the cell | as planned. **On `SEAT1` 1.05 V means robot, 2.25 V desk base (nogn, 2026-12-22), 0 V gas:** our part of it only pulls to 0 V and must neither load nor clamp the 2.25 V; if it reads the line, gas is under 0.5 V. Not drawn | work without nogn and nerv |

**The converter is the hard part.** The Coordinator, 2026-12-22: a finished module or two chips in parallel, whatever has the known way of failing. No hurry. TI's TPS61288 fits by voltage (from 2.0 V, up to 18 V), **but only 12 A of its 15 A limit are certain** [5]. An aged cell at 26 W needs 10.9 A on average and about 12.2 A at the peak, at 30 W 14.6. **So one isn't enough.** Either two side by side, if they can share the load (not in its sheet), or a controller with switches of its own. Not chosen.

**Gone, compared with three cells:** the big measuring chip, its backup chip, the fuse that's blown on purpose, one of the two big switches, balancing. nogn's charger for 10.65 V must never reach this cell: other plug or other key, so it can't be mixed up.

## 4. One fault, and one that nobody noticed

| danger | first | second | how a dead one is found |
|---|---|---|---|
| **overcharge** | charger's own 3.55 V | guard 1 with switch 1 at 3.75 V, guard 2 with switch 2 at 3.85 V | each switch opened alone at every start of charging: the current has to stop. **The guards' own thresholds can't be tested that way: at service** |
| **too much voltage at nogn's contact** (converter runs away, up to 19.5 V) | output switch at 12.5 V, within about 1 µs | nogn's clamp from about 17 V, only for a short time | the switch's input is pulled up by the processor at every start, the output has to go dead |
| **short on our board** | `QD` by guard 1 | fuse | `QD` opened at every start: the converter's input has to fall. The fuse can't be tested |
| **half short, 12 to 20 A** | heat sensor at the converter opens `QD` | the cell's own heat sensor, on its own comparator | both sensors compared with each other when cold |
| **short or overload at nogn's** | output switch | the converter's own limit, then `QD` | as above |
| **empty cell** | processor at 1 Wh left | guard 1 at 2.3 V | reading compared with the processor's |
| **charging an empty or cold cell** | processor | guard 1 blocks near 0 V. **Cold, or between empty and 2.0 V: a comparator of its own blocks charge switch 2, without a program. To be drawn** | comparator tested at every start of charging |
| **current back from the neck into the cell** | output switch | converter blocks from 11 V down | at start, on the neck |
| **program hangs** | watchdog | switch, guards and comparator don't need it | at start |

- **Tests instead of double parts:** they cover a part that died before the last start, not one that dies after it. **So the daily test is a must, not advice (audit):** `QD` stands behind three rows of the table, and at 12 to 20 A the fuse doesn't open. No test for a day: no walking and no start.
- **Each guard has its own two wires to the cell's tabs** (audit). One open wire must not blind both.
- **A cell that was under 2.0 V is never charged again,** it's swapped. After months on a shelf the idle drain can get it there.
- The guards' thresholds are checked at service, every 3 months like the body pack.
- **While it walks nothing is tested that could interrupt it.**
- **A cell that fails inside by itself: nothing here helps.** That's what the opening, the chamber and the tests in 6i are for.

## 5. With nogn's board

- **Taking over:** our 11 V are always there while the robot walks, and the output switch lets nothing back. So there's no switching in the moment the neck fails.
- **nogn's 10 to 15 mF move behind `Q15`, away from our contact** (nogn, 2026-12-22). So the contact is dead when we switch off, and we don't have to start into them.
- **Charger:** another key at the plug, and the parts of the 10.65 V charger aren't fitted on a head board for one cell (nogn).
- **If the computer hangs when the neck fails, the head stays at 23 to 26 W** and our switch may turn it off after 1.1 to 3.2 s. nerv has to sit alone then anyway.
- **"You can lift it" only after our own reading has been under 18 W for 1 s,** because the limit in the hand may be as low as 18.8 W. nogn's reading comes ten times a second and misses short peaks. **So our processor should sample every millisecond and also say no if anything over 18 W lasted longer than 20 ms.** Proposal, to be written.
- **"Refused: too cold or too old" is a message of its own,** not a fault, so the head can say "no walking and no swap until it's warmer".
- Idle, converter and switch take some milliwatts from the cell. Until charging is allowed, it's charged outside the head.

**Where our board sits:** outside the cell's chamber, beside nogn's boards, close to the cell because up to 13 A flow between them. In the chamber are only the cell, its heat sensor and, if it fits, the fuse at its tab. Plus and minus go through the wall in a gland each ([`HEAD_LFP.md`](HEAD_LFP.md) 6b). **Size, a rough guess by part area:** about 50 × 22 or 36 × 30 mm, parts on both sides, 9 mm thick. The converter isn't chosen, and it decides. **The only place skul sees is upright beside the computer, 23 × 10 × 70 mm** (2026-12-22, by boxes). 50 × 22 × 9 fits with 1 mm to spare, 36 × 30 doesn't. About 2 to 3 W of heat go in there, right beside the computer.

## 6. Open

1. **audit has read this at `fe226ea4`: good on paper with the additions above. No signature.** A stop for cold charging without a program is its condition for one. Not checked by audit: the sheets [3], [4], [5], the converter, the certificates, and what came after `fe226ea4`.
   - nogn: one wire from its cut and the heat line to our output switch.
   - gryp, skul, nogn: where the two neck switches sit, and their wires to our board.
2. Converter: two in parallel or a controller. Then heat: at 26 W about 3 W are lost, at 18 W 2 W, in a closed box.
3. nogn: do the computer's peaks fit under the limit in the hand? On paper yes, bench row 132 decides. 11.0 V, the dead contact and the charger's key are settled on paper.
4. rose: is 14 W enough for walking?
5. Resistance of an aged and a cold cell: measured on real ones, no order yet.
6. Drawing the comparator that stops charging when it's cold or too empty.
7. **Then** Loon, multisim and a layout.

## 7. The cell's certificates, for Cam's list

**I haven't opened any of them.** The numbers are from search summaries and a file name. The sheet itself names UL 1642 and IEC 62133-2 [1].

| | number | where a person looks it up |
|---|---|---|
| **UL 1642** | certificate 20181128-MH61931, so UL file **MH61931**. Lithium Werks (China) Manufacturing Co., Ltd., 2018. A "recognized component", so not a finished product | UL Product iQ, free account: <https://productiq.ulprospector.com>, search MH61931. The maker's copy: <https://lithiumwerks.com/wp-content/uploads/2023/10/UL-1642-18650.pdf> |
| **IEC 62133-2** | Intertek report **220725016GZU-001** (the summary says GZC, the file name GZU). **Not confirmed that it's for this cell** | the maker's copy: <https://lithiumwerks.com/wp-content/uploads/2023/10/220725016GZU_iec62133_2b_2021-08-31-Z2_Security.pdf>. The CB certificate's number should be in it, then: <https://certificates.iecee.org> |
| EU declaration | names APR18650M1B, part 300741-001, IEC 62133-2:2017 with A1:2021 | <https://lithiumwerks.com/wp-content/uploads/2024/08/EU-declaration-of-conformity-APR18650m1b-080924.pdf> |
| UN 38.3 | not found | the maker's page: <https://lithiumwerks.com/environmental-responsibility/certifications/> |

**To check:** is it exactly APR18650M1B? Is the part number the one we'd buy (another sheet says 300749-006)? Is the UL file still active? Up to which charging voltage and temperature does the report hold?

## Sources

[1] <https://www.batteryspace.com/prod-specs/6612-APR18650M1B.pdf>
[2] TI TPS25947: <https://www.ti.com/lit/ds/symlink/tps25947.pdf>
[3] ABLIC S-82N1B: <https://www.ablic.com/en/doc/datasheet/battery_protection/S82N1B_E.pdf>. Whether a version with our settings can be bought isn't checked.
[4] TI BQ2970 family: <https://www.ti.com/lit/ds/symlink/bq2970.pdf>
[5] TI TPS61288: <https://www.ti.com/lit/ds/symlink/tps61288.pdf>. Ripple by hand for 1.5 µH and 500 kHz.
