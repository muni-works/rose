# Battery service: every 3 months at the latest

Decided by the Coordinator, 2026-12-22, for both packs (head and body). Read twice by audit, whose points are in: right by reading and sums. The limits in steps 9 and 10 need a real board. **On paper: there are no packs yet, HV has no firmware, and nobody has gone through this list once.** Lines marked *proposed* are hart's.

**Before the first real use, one person walks through the whole list with the first pack of each kind.** What doesn't work, takes too long or isn't clear gets changed first.

## When

- At the first build, for the body pack together with its resistance: at least 60 mΩ, fast part, warm and full, or it isn't used on nerv (`PROTECTION_REVIEW.md`, "One pro pack against nerv's input fuse"). Before that a pack doesn't start. For now there's only a partial service, below.
- **Every 3 months at the latest.** It warns from 14 days before. From 3 months on there's no new start.
- **Before the next use** after a crash, a drop, water, a short, an overheating message, or more than 3 months in storage. No extra time.
- **A crash is** a fall of the robot to the ground, or a hit on the pack or on the body around it. **It isn't** a controlled sit, or a drop into the overhead support during tests. A pack that fell out of somebody's hand counts as dropped. **If nobody can say, it counts.**

## The list

One person, in this order; step 8 needs somebody beside the pack the whole time. **Stop at the first thing that fails and go to "A pack that fails".** Tools: service plug with USB, multimeter (10 MΩ), a supply for the body pack's full voltage and 3 A with a **keyed lead (reversed, it destroys the board)**, and 9.0 V limited to 10 mA.

**First look, robot sitting, nothing plugged in**
1. Robot switched off, light out. Body: pack out. **Head: its pack is soldered in, so the head comes off the neck and the pack stays in.** **Hot, smoking, hissing, a sweet or sharp smell, swollen, wet, dented: stop.** Don't charge it and don't open it.
2. Case, seams, gas openings: no crack, nothing covering the openings.
3. Plug and latch: no black spots, no bent contact, gold not worn through. The latch has no play, and the red mark shows while it's open. Matings under 150, read from the pack. **Where the plug has two contacts per pole: measure between the two of each pole, under 1 Ω.** One open contact shows nowhere else.
   - **Body, freewheel diode `D25`:** output off, multimeter on diode test, plus lead on P-, minus lead on P+. A diode reading is good, "open" is failed.
   - Head, once that board can be reached (agreed by audit): on nogn's board (its bench row 121) `VBAT` to ground, then across `C997`: 3.5 to 3.8 % of the first, 0.36 V at 9.9 V. Within 2 % of the first build's value. Near 0 V or about double: no charging. The pads need series resistors (nogn). After a repair at `U54` or its divider also with the lab supply, as at the first build.

**With the service plug, no load. The program leads through it**

4. Read the stored faults. One that nobody can explain counts as failed.
5. Readings and cells, after an hour of rest:
   - The pack's own total against the multimeter: within 0.2 V (body), 0.1 V (head). All temperature sensors within 3 °C of each other. *(Proposed.)*
   - No cell ever under 2.0 V.
   - Body: "Cells" below, at 3.65 to 3.80 V per cell. Head: during step 8's charging.
6. The whole start-up test, once cold and once more right after.
7. **Body pack, two pulls. Support it, it's heavy.** Light out and output under 5 V first.
   - **Awake, output off:** pull it. The program shows in which order latch switch, `S3` and `S3B` opened, and the times. The latch has to come first, at least 100 ms before the power contacts could part.
   - **Asleep:** pull it, touch nothing for 5 s, no button, no service plug. Then the record has to say it was made by the pull, before anything else woke the pack.
8. **Charging. Body: 3 A, cells under about 80 %. Head: only over the neck with nogn's charger, 0.7 A, so NOT POSSIBLE YET** (charging is locked until audit signs it). Until then the head's part is done once at the first build, with a lab supply at the leads before they're soldered in: 10.65 V, 0.7 A. The program stops at every cell, temperature and time limit. **Current still flowing 25 s after the heartbeat stopped: supply off by hand, failed.**
   - Charge for 20 s first, then the heartbeat stops for 60 s.
   - Body: off after 1.4 to 3.0 s and `TRIP_SENSE_N` low. The current may come back for a few rounds, that's normal. From 24 s on none at all.
   - Head: no current within 0.7 s, and `SUP_SENSE_N` low. That proves the charge side; `Q2`'s gate comes in step 10.
   - Head: then charge to full for "Cells" below.

**At the test pads. NOT POSSIBLE YET: the boards have no such pads. Nobody opens a pack for these steps.**

9. Body pack:
   - **Backup against overcharge, without overcharging a cell:** charge with 3 A again and put 9.0 V on pad `VC1`. The chip then sees 4.4 to 4.6 V on cell 1; the cell itself stays where it is. After 1.8 to 2.3 s the current has to be 0 and `LAT_SENSE_N` low. Charge supply off: the output has to fall, although the AFE still says "on". **`SEC_TRIP_N` has to have been low while the 9 V was on `VC1`.** Never seen low: failed, don't clear, because `Q25` may be open and would always say "let go". **9 V off `VC1`, then wait until the program shows that `U2` has let go** (`SEC_TRIP_N` high) and all cells are fine. Only then the 9 V **reversed** for 2 s, plus on the minus pad and minus on `LAT`: cleared. Never with the cells disconnected from `U2` or `F1` open: `U2` has to be powered.
   - 9.0 V on `RAW_HI`: the light goes out (`Q37`), and `OVB` shows a voltage (`R152`), by hand 0.44 V or more on a good board, 0 V with `R152` open. The first board sets the limit. 9 V off: the pack comes back.
   - Heartbeat running: `HB_M` against minus, after 5 s. Near 0 V is good, 0.5 V or more means `C108` or `C109` is shorted.
   - Pack asleep, service plug out, 9.0 V on `TD+`: `TD` reads over 1 V (`D44`), and between `TD` and `TK` there's 0.05 V or more (`D46`). 0 V: shorted. **Afterwards the program clears the trip latch:** this test may set it, and set it draws 90 µA in storage.
10. Head pack:
    - Heartbeat stopped, AFE told to switch on, no load: `CHG_G` and `DSG_GB`, each against minus. Each has to be down by itself, no higher than about 1 V over the cells' total.
    - Running, no load: between `DSG_GB` and `GOK_S`, and between `CHG_G` and `COK_S`: about 1 V or more. 0 V: `D39` or `D41` shorted, the gate check acts too late.
    - Held off by the second source: `FEED_D` to `FEED_K`, and `FEED_K` to `SUP_G`. 0.000 V: `D43` or `D44` shorted.
    - Heartbeat running: `HB_M` as in step 9 (`C71`, `C72`). `CUT_TEST` high: `CUT_TC` near 0 V after 5 s, otherwise `C69` or `C70` is shorted.
    - `HTR` against minus: about the cells' total. 0 V: heater of `F5` open, or `Q8` shorted.

The limits in 9 and 10 are calculated by hand. The first board sets the real ones.

**End**

11. **The person checks the program's date against a phone or watch. No valid date, no service:** the 3 months would have no start, and a wrong date stays stored. Everything entered: name, date, values. **Only then does the pack store the service.** Label on the case with the date.

**Until the pads exist** steps 9 and 10 are done once, on the bare board at the first build, before the case is closed. After that only a partial service is possible.

## Partial service, until the boards with pads exist

Decided by the Coordinator, 2026-12-22.

- **The pack stores it as "partial", with the missing steps by number.** The robot's panel or computer shows that at every start.
- **Only for tests in the overhead support, with somebody present. Never walking freely.** The pack can't know whether the robot hangs in the support. The robot can't tell either (nerv, 2026-12-22), so a person confirms it at every start and nerv never stores that. No confirmation: it stays seated.
- **It lasts 1 month,** not 3, because less was checked. Warning from 7 days before *(proposed)*. A crash, water and so on end it at once, as with the complete one. Without a valid date: the same 10 starts or 20 hours. In all, a third of the complete one's: 50 starts or 67 hours *(proposed)*.
- **Every step that can be done is done each time.** Only steps that can't be done on that board may be missing: step 9 on the body pack, step 10 on the head pack. A step that failed is never "missing".
- **It ends for good with the boards that have pads:** from then on only the complete service counts. **A board without pads never gets a complete one,** so it never walks freely. The program knows the board's version and can't be told otherwise.

## Head: no cells in it for the first tests

**Rule (Coordinator, 2026-12-22). A head pack with cells goes in only after audit has signed the charging AND multisim has passed the board.** Until then it couldn't be recharged or fully serviced.

- Until then the head runs without a pack: nothing at the pack's contact, supply only through nogn's board. **First a current-limited bench supply at the neck's input** (agreed with nogn, its bench row 126), because it limits what a fault can do. The body's supply over the neck only once that has gone well.
  - **48.0 V, only through the keyed lead. First without computer module and second board: 0.3 A. Then with the module: 1.5 A.** nogn's values, by hand. The head should stay under 41 W, about 0.9 A.
  - **If the supply limits or the yellow light blinks: switch off and look for the reason.** After three failed starts the head stays off until it's serviced.
  - Pack contact: open, tied to nothing, pads covered.
  - Before that: system image written, system read-only, logs in memory or on a separate part, no updates during these tests, and shut down properly before switching off. A sudden loss can damage the drive's data. *None of that is set up yet.*
- **Without a pack the head has no buffer.** Every break of the 48 V, also a short one in the neck contact, takes its computer down at once, in the middle of whatever it does. Nothing gets saved, and a crash at that moment may go unreported: then it counts as one.
- **So the robot has to sit down, or drop into the support, without the head.** **That isn't covered yet, so the robot hangs in the support and its legs carry nothing** (nerv agrees, 2026-12-22). No nerv board has been built and none of this is programmed or tested. Planned:
  - Head silent, legs with power: nerv reacts after 50 ms and sits by itself, but only with the feet side by side and the body upright. From a half step, on one leg, with a limp leg or without its tilt sensor it only damps, **and then the robot falls.**
  - While getting up it goes back down the same way (rose, simulated: 176 of 180 end sitting, none falls). "Arm blocked" doesn't count once the head is silent.
  - It stays stopped until a person enables it again, also when the head comes back.
  - **All 48 V gone: motors off. Only the support holds the robot.**
- nogn's rule "no pack, no walking" stays as it is.

## Cells

One reading says less than the change since last time. The program stores each value with its charge level and temperature and compares it with the previous service. It also stores how long each cell was balanced, because balancing hides a cell that drifts away.

| | body (P50B) | head (LFP) |
|---|---|---|
| measured at | 3.65 to 3.80 V per cell, about half full, after an hour of rest | **near full, while charging with 0.2 A, at the moment the first cell reaches 3.45 V, balancing off** |
| why there | every time the same place | LFP rests at 3.30 V half full and 3.33 V full: in the middle a small difference can hide a big one |
| failed over | 30 mV between highest and lowest | 50 mV |
| failed if it grew since last time by | 15 mV | 25 mV |

**All four limits are judgements, not measured.** The first services set better ones. Failed on the head pack for the first time: balance it with a full charge, then measure once more. Still over: failed.

## A pack that fails

- **Hot, smoking or hissing: leave it, everybody out of the room, call the fire department.** The gas is poisonous and can explode. Don't carry it.
- **Cool, but swollen, wet, dented or smelling:** don't charge it, don't open it. If it can be carried without risk, take it outside, on stone, away from anything that burns and from windows. Nobody uses it again.
- **An electrical test failed:** the program locks it: no output, no charging. Label "failed, step X". Put it with the same care; don't charge or discharge it for that.
- Only hart decides whether it gets repaired. After a repair the whole list again.

## How the pack knows it's due

No firmware for this yet.

**The date comes from the robot,** because neither pack has a clock that runs while it sleeps. The clock sits in the computer module on nogn's board. It has no coin cell: after the neck and the pack were both off it's wrong until the network sets it, and the head says "unknown" until then. The head pack gets the date over nogn's data line, the body pack through nerv (both in `battery/BMS.md` section 6, proposed). **The way from the head to nerv isn't agreed yet.** It comes once the computer has started, which nobody has timed, and the packs take it at any time while awake.

**A date is invalid** if it's before the firmware's build date, before the last date the pack stored, or if the sender says "unknown". The sender has to say that when its clock chip reports lost power.

**What blocks the next start, whichever comes first:**

| | warning from | no new start from |
|---|---|---|
| valid date | 14 days before | 3 months after the service |
| **starts without a valid date,** all of them since the service | the first | **10** *(proposed)* |
| **running hours in those starts** | the first | **20 h** *(proposed)* |
| all starts since the service, also with a date | 130 | **150** *(proposed)* |
| all running hours since the service, also with a date | 170 h | **200 h** *(proposed)* |

- The last two rows are for a clock that stands still. The numbers are judgements: 3 months with a start or two a day and about 2 h of running.
- **A pack that slept for a year and gets no date** is "unknown": it warns at once, and has what's left of its 10 starts. With a date it's blocked at once.
- **The counts only ever go up.** Only a finished service sets them to 0; a later start with a valid date doesn't. A start is written down as "without date" and read back **before the FETs close**. Can't be written: no start. If the date arrives during that same run, that one start is closed as "with date". If the power goes before that, it stays "without date". Without that every start would count, because the head needs longer to boot than the pack.
- **The date may come late, but before the robot stands up** *(proposed)*: the body pack says "waiting for the date" for at most 2 minutes. If the date then shows it's overdue, the robot is still sitting, nerv doesn't let it stand up, and the pack switches off. After 2 minutes the start counts as "without date". The head pack doesn't wait: if a late date shows it's overdue, that run goes on and the next start is blocked.
- **One wrong date far in the future** makes every real one "earlier", so invalid. The pack then runs out of its 10 starts and blocks. That's the safe side, and only a service clears it.
- **The warning has to be heard:** the head says it over its speaker and passes it on over the network. It has no display, and with its computer off nobody hears anything.
- **It never switches off a robot that's standing or walking.** A date or a limit reached in the run only blocks the next start.
- **A crash** nerv reports itself: over 60° of tilt for 0.5 s. nerv keeps the report until the pack has confirmed it. **Not noticed: a fall onto the knees, or a knock while upright.** The head pack hears of a crash from the head's computer. One that cuts the head's power at once may be missed. Those, water and a dropped pack only a person knows: "service now" in the service program. Shorts and overheating the pack notices itself.
- **No service record, or one that can't be read, or one with another serial number:** no start.
- **Only the completed list resets it.** The service program sends each result with its step number, the pack checks those it can measure itself, and stores the service only when none is missing, or as "partial" (above). No button does it.

**Charging an overdue pack** (so it doesn't run empty and die), only if all of this is true:
- Not locked, and not marked after a crash, a drop, water, a short or overheating.
- Its start-up test and charge check pass right then.
- **Somebody is there:** they press the button to start it, and again every 30 minutes, or it stops *(proposed)*.
- **Only up to storage level** *(proposed)*. Body: stops when the highest cell reaches 3.70 V, so a bit under half. Head: only if a cell rests under 3.20 V (about a tenth full), and then 0.5 Ah at most, about 40 % of the pack, because its voltage can't show "half". Once, then it needs the service.
- **Charging stays off in hardware until audit signs it** (nogn's rule, unchanged).

## What it finds, and why 3 months

These faults stay hidden in daily use. One alone does no harm; it takes a second one, except for `D25`.

| what may be broken unnoticed | what it would need as well | step |
|---|---|---|
| body: backup against overcharge (`U2` at cell 1, `D19`, `R83`, `Q15`, `Q16`, `Q13`, `Q14`) | the AFE dead while it charges | 9 |
| body: wake-up when pulled asleep | latch switch stuck closed, and somebody pulls the pack under load | 7 |
| body: latch switch opens too late, or it or `S3B` stuck | a pull under load | 7 |
| body: quicker cut-off while charging (`U17`, `D49`, `R175`), hold after count 16 (`U18` pin 6), `D43` or `R151` open | the program hangs while charging | 8 |
| body: freewheel diode `D25` open | **nothing more:** a short or a pull under load is enough | 3 |
| body: 5 V too high (`Q37`, `R152`) | the 5 V run away | 9 |
| body: one of two parts in series shorted (`D44`/`D46`, `C108`/`C109`) | the other one too | 9 |
| head: one gate isn't pulled down (`R74`, `R75`, `D30`, `D31`) | the program hangs and the other switch is shorted | 10 |
| head: gate check acts too late (`D39`, `D41` shorted) | a gate drive that fades | 10 |
| head: one of two parts in series shorted (`C71`/`C72`, `C69`/`C70`, `D43`/`D44`) | the other one too | 10 |
| head: heater of `F5` open | overcharge with the AFE dead | 10 |
| both: one of two power contacts open, worn contacts, cracks, water | – | 1 to 3 |
| both: a wrong cell or temperature reading, a cell drifting away | – | 5, 8 |

**Not found by the service:**
- **Head: `U2` itself, `D5`, `Q8` open, and whether `F5` really opens.** The only real test blows the fuse. **What limits the damage if they're dead:** the AFE opens `Q1` by its own hardware (3.69 V per cell), the program stops earlier, and the charger's voltage is limited to 10.65 V. It takes the AFE dead or `Q1` shorted, *and* a charger that gives too much, *and* the dead backup. Then nothing in the pack stops the overcharge: the charger, on nogn's board, is the last one.
- Body: `U2`'s inputs for cells 2 to 12. The test only uses cell 1.
- Body, first build only: one of the six clamps `D21` to `D23` and `D26` to `D28` open, one of the parallel power FETs not conducting, `R150`, `D48`, `D51`, `D41` open, and `D40` open until there are two of them. `U12`'s exact threshold: first build, and after every 5 V fault.
- Head, first build only: `D1` open (the output's clamp; nogn's board sits in parallel, so a meter can't tell), `D34`, `R80`, `Q18` (3.3 V too high), `D40` and `D42` upper half shorted, `R72` or `R82` shorted.

**Why 3 months: a judgement, not a calculated number.** We have no failure rates for these boards, and none are claimed. The reasons for it:
- Two faults have to come together, and the daily start-up test finds most first ones within a day. Three months only leaves the small rest above.
- Contacts wear with use, and with a swap a day 3 months stay well under the 200 matings.
- An emptied pack lasts about 2 months in storage, 3 weeks in the worst case. A longer interval would find dead packs instead of weak ones.

**If one of the first services finds anything hidden, the interval gets shorter,** for all packs, until the reason is clear. It only gets longer with the Coordinator's yes.
