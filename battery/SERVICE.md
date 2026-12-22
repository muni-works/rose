# Battery service: every 3 months at the latest

Decided by the Coordinator, 2026-12-22, for both packs (head and body). **On paper: there are no packs yet, HV has no firmware, and nobody has gone through this list once.** Lines marked *proposed* are hart's and still need a yes.

## When

- At the first build. Before that a pack doesn't start.
- Every 3 months at the latest.
- **Before the next use** after a drop, a crash, water, a short, an overheating message, or more than 3 months in storage.

## The list

One person, in this order. **Stop at the first thing that fails and go to "A pack that fails".** Tools: service plug with USB, multimeter, lab supply with a current limit.

**First look, robot sitting, nothing plugged in**
1. Robot switched off, light out, pack out. **Hot, smoking, hissing, a sweet or sharp smell, swollen, wet, dented: stop.** Don't charge it and don't open it.
2. Case, seams, gas openings: no crack, nothing covering the openings.
3. Plug and latch: no black spots, no bent contact, gold not worn through. The latch has no play, and the red mark shows while it's open. Matings under 150, read from the pack.

**With the service plug, no load. The program leads through it and measures by itself**

4. Read the stored faults. One that nobody can explain counts as failed.
5. Cells after an hour of rest: all within 30 mV *(proposed)*. None ever under 2.0 V.
6. The whole start-up test, once cold and once more right after.
7. **Only by hand, body pack:** put the pack in, let it fall asleep, pull it out. It must have stored a removal, with latch, `S3` and `S3B` all open.
8. **Heartbeat stopped for 60 s while charging with 3 A:** off after 1.4 to 3.0 s, and no charge current at all from 24 s on (body pack). Head pack: both sides off within 0.7 s.

**Measured at the board, cells connected: short leads, one hand, never bridge two pads by accident**

9. Body pack: `D44` and `D46`, voltage across each while the program holds `CUT_TEST`. 0 V: failed. Then `Q37` and `Q38`, each on its own.
10. Head pack: `Q1`'s and `Q2`'s gate, each pulled down on its own. The gate voltage at which each gate check acts, 2.5 to 6 V. `D43` and `D44`, voltage across each. The voltage across `C71` and `C72`.

**End**

11. Everything entered: name, date, values. **Only then does the pack store the service.** Label on the case with the date.

**Not doable yet:** steps 9 and 10 need test pads behind the cover beside the debug plug. *Proposed for the next layout of both boards.* Without them the pack has to be opened, and that isn't a job for one person with a short list.

## A pack that fails

- **Hot, smoking or hissing: leave it, everybody out of the room, call the fire department.** The gas is poisonous and can explode. Don't carry it.
- **Cool, but swollen, wet, dented or smelling:** don't charge it, don't open it. If it can be carried without risk, take it outside, on stone, away from anything that burns and from windows. Nobody uses it again.
- **An electrical test failed:** the program locks it: no output, no charging. Label "failed, step X". Put it with the same care, at about half charge if it has that already; don't charge or discharge it for that.
- Only hart decides whether it gets repaired. After a repair the whole list again.

## How the pack knows it's due

No firmware for this yet.

- **Neither pack has a clock that runs on while it sleeps.** The date has to come from the robot: the head's computer has a clock chip (`kore`). To the head pack over nogn's data line, to the body pack through nerv. **Both messages are still to be agreed.**
- The pack stores the date of its last service and the last date it heard. A date before that one, or none within 10 s of a start, counts as "unknown".
- **Unknown counts as due.** The message comes at once, and every start without a date counts as one day, every 24 h of running as another.
- **Due:** a clear message at every start, for 14 days or 14 counted days, whichever comes first. **After that no new start.** Charging still works *(proposed)*, so that a forgotten pack doesn't run empty and die. Not for a pack that is locked or marked after a drop, water, a short or overheating.
- **After an event there are no 14 days.** Shorts and overheating the pack notices itself. A fall nerv has to tell it *(to be agreed)*. Water and a dropped pack only a person knows: "service now" in the service program.
- **No service record, or one that can't be read:** no start.
- **It never switches off a running robot.** The date is only looked at when a person switches on. A restart by itself in the middle of a run doesn't look at it.
- **Only the completed list resets it.** The service program sends each result with its step number. The pack checks those it can measure itself, and stores the service only when none is missing. No button does it.

## What it finds, and why 3 months

These faults stay hidden in daily use. One alone does no harm; it takes a second one.

| what may be broken unnoticed | what it would need as well | step |
|---|---|---|
| body: wake-up when pulled asleep | latch switch stuck closed, and somebody pulls the pack under load | 7 |
| body: latch switch or `S3B` stuck since the last removal | the other one too, or a fast pull | 7 |
| body: quicker cut-off while charging (`U17`, `D49`, `R175`), hold after count 16 (`U18` pin 6) | the program hangs while charging | 8 |
| body: one of two diodes in the 5 V cut-off's test (`D44`, `D46`), one of `Q37` and `Q38` | the 5 V run away | 9 |
| head: one gate isn't pulled down (`R74`, `R75`, `D30`, `D31`) | the program hangs and the other switch is shorted | 10 |
| head: gate check acts too late (`D39` to `D42`) | a gate drive that fades | 10 |
| head: one of two parts in series shorted (`C71`/`C72`, `D43`/`D44`) | the other one too | 10 |
| both: worn contacts, cracks, water, a cell drifting away | – | 1 to 5 |

**Not found by it:** `D43`, `R150` to `R152` and `D40` open on the body pack, `U12`'s exact threshold, `D48` open. Those are measured at the first build only, for now.

**Why 3 months: a judgement, not a calculated number.** We have no failure rates for these boards, and none are claimed. The reasons for it:
- Two faults have to come together, and the daily start-up test finds most first ones within a day. Three months only leaves the small rest above.
- Contacts wear with use, and with a swap a day 3 months stay well under the 200 matings.
- An emptied pack lasts about 2 months in storage, 3 weeks in the worst case. A longer interval would find dead packs instead of weak ones.

**If one of the first services finds anything hidden, the interval gets shorter,** for all packs, until the reason is clear. It only gets longer with the Coordinator's yes.
