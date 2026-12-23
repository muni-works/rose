# The battery in the first robot: what's still missing

2026-12-23, hart. **On paper, by hand. Nothing here is measured, bought or approved.** First robot means: always in the overhead support, adults only, nobody within 1.5 m. Cam: "the robot needs a battery". Still in force: no battery on nerv with power before a version has passed in simulation and been measured (audit).

## The way there, in order

| | what | who | must |
|---|---|---|---|
| 1 | Short circuit: the circuit change passes in simulation | hart, multisim, audit | yes |
| 2 | Everything collected gets drawn once: item 1, second switch-off, start checks, list in `NEXT_LAYOUT.md`. Read by somebody else | hart, audit; kore the pads | yes |
| 3 | The changed circuit simulated as a whole: short at a leg, plug-in, normal switching, switching off at full current | multisim, audit | yes |
| 4 | Pack's size and plug fixed | rose, hart | yes |
| 5 | Board laid out new for the upright pack, checked in KiCad | hart, audit | yes |
| 6 | Firmware for this board. None exists yet | hart | yes |
| 7 | **Buy boards and parts, a few cells later** | **Cam: money** | yes |
| 8 | Bare board: measure the short-circuit loop, 25 nH at most, error included | **Cam's hands** | yes |
| 9 | Board alone on a lab supply, no cells: every switch-off once, processor running and stopped, second switch-off too | **Cam's hands,** hart's steps | yes |
| 10 | Pack built: cells welded, barriers, case, sensors. A step by step page and a second person | **Cam's hands,** hart's page | yes |
| 11 | Pack measured: at least 60 mΩ fast resistance warm and full, real resistance from 15 °C up, every sensor | **Cam's hands** | yes |
| 12 | Pack on a resistor, then on nerv without motors, then in the robot in its support | **Cam's hands,** nerv, audit's yes each time | yes |
| 13 | **Gas test of the whole pack in its chest** | a lab, **Cam: money** | **open, audit decides.** Written so far: before live cells go near people |

Items 4 and 6 can start now. **5 waits for 1 to 4, and 7 for 5.**

**Can wait for the second robot:** charging in the robot and the charge socket (the pack is charged outside, in a safe place, with somebody there), walking without the support, the lower voltage levels (set B), cold, months of storage, the larger pack for the pro, any pack in the head.

**What makes it simpler, proposals:** one pack only. Aged packs aren't used, so there's one set of limits. No sleeping in the robot: the pack comes out after every session. No taking energy back.

## When the pack refuses to start

audit, 2026-12-23: no new limit in nerv, the pack decides. For every start:

| | the pack has to read | real value then |
|---|---|---|
| **coldest cell sensor** | **15 °C or more,** 40 °C or less | 12 °C or more, with ±3 °C |
| **voltage at rest** | **45.0 V or more,** every cell 3.65 V or more | 44.8 V or more, about half the charge or more |
| **resistance at nerv's plug,** from a load step | **190 mΩ or less** | 210 mΩ or less, with ±10 % |

- A missing or impossible value counts as a refusal.
- **While running: `sit_now` as soon as the rest voltage falls to 44.0 V.** That replaces 42.1 V for the first robot. The robot then has 60 s, about 0.5 V.
- **Why these three belong together:** in a short at one leg 64 A may flow for a moment (nerv, simulated). 43.5 V minus 64 A × 210 mΩ is **30.1 V at nerv,** the pass mark is 30. Sitting with 23 A leaves about 38.7 V.
- **Price: only about half the charge is used,** and a pack that has aged a good deal no longer starts. With a measured pack both can be loosened: rest voltage for `sit_now` = 30.5 V + 64 A × real resistance.
- **The load step:** about 7 A for 0.5 s through nerv's small brake channel (6.8 Ω), before any motor has power. At 190 mΩ the voltage falls by 1.3 V. nerv and brake have to agree. Voltage and current are read at the pack, nerv reads its own plug too: a bad contact lies between the two.
- **Not shown by it:** what changes after the start. A contact that gets bad while running shows in the same sum during normal movement, as a warning only.

**Pack's resistance at nerv's plug, for simulation.** 12 cells in series plus 10 mΩ for board, leads and fuse:

| | new | aged | where from |
|---|---|---|---|
| warm, half full, after seconds | **167 mΩ** | 253 mΩ | maker's public sheet for new (12.8 mΩ a cell); aged is our assumption, 20 a cell |
| the first moment, up to about 1 ms | about 90 mΩ | not known | the same sheet, 6.5 mΩ a cell AC |
| 10 to 15 °C | not known | not known | nobody publishes it for this cell |
| 0 to 10 °C | 730 mΩ | – | a guess, on the high side |
| nearly empty | higher, not known | – | |

**So simulate with 210 mΩ, all of it from the first moment on, and 43.5 V behind it.** That's worse than the pack really is in a short dip.

## Second way to switch off, from outside the 1.5 m

audit asks for one that doesn't go through nerv.

```
 pack:  latch switch ──┐            stop box, outside:
        (is there)     └── 2 wires ── second contact of the stop button ── back to the pack
                                      closed = may run
```

- **It hangs in the line of the pack's latch switch (`LSW`), which is drawn already.** No new chip. Two more signal contacts in the pack's plug, two wires in the stop box's cable, one contact in the button that nerv doesn't use.
- **Pressed, wire broken, plug pulled: battery off after 30 to 64 ms,** in hardware, without the pack's processor. It stays off until a person starts it again.
- **Only two wires shorted together make it blind.** So at every session: press the button once, the pack has to switch off and report the open line. No start without it. The two wires don't lie side by side with others in one sleeve.
- **What it shares with every other switch-off: the discharge transistors.** If they've failed shorted, it doesn't help. The start test has to find one that's shorted before the second one goes. After that only the plug is left.
- **At full current:** the same as pulling the pack, which is worked out by hand for 55 A: 70 to 86 V at the transistors, 90 allowed. **Not simulated. multisim should run it at 64 A,** and during a short. The board is meant to take it every time. On the bench it gets done 20 times.
- **The motors' energy stays with the small brake channel.** It has to work on without the battery. After pressing, nerv's side still has voltage: wait and measure, as in the rule for people.
- **The robot falls into its support at once.** It's the second stop, not the first.

**nerv agrees with the idea** (2026-12-23): a pair of its own, closed in normal use, in the stop cable's path but not over nerv's board, two more contacts in the box.

## The pack switches itself off when its cells get too hot

**Yes by the drawing, but not finished.** Sensors at the cells (`J2`, `J7`) go to the measuring chip `U1`, no panel, nerv or blower involved.
- The pack's processor: `sit_now` at 48 °C, off at 50, at once from 55.
- `U1` by itself, also with a hung processor: *proposed* 55 °C. It opens both directions.
- **Missing:** the firmware that sets this and reads it back. A broken or missing sensor has to stop the pack too, that's the same firmware.
- **`U1` dead isn't covered by a second temperature switch.** The backup chip `U2` only watches voltage. audit: is that enough for the first robot?

## Who opens first when a leg draws too much

audit's rule: nerv's port before the pack.

| | nerv's port (nerv) | pack | in this order? |
|---|---|---|---|
| short at a leg's plug | 153 A peak, 182 without its capacitor, a few µs | about 191 A steady, 204 at 5 µs | yes by these figures, multisim checks the pack's lead |
| port being charged | 3.1 A, 46 ms | far below everything | yes |
| **overload just under the port's instant trip** | up to 61.5 A, for 0.85 to 1.6 s or longer | **59 to 77 A for 0.4 s, or 33 A on average over 3 s** | **no, the pack may go first** |

The last row needs a program that lets one leg draw 61.5 A, although the whole robot is limited to 28 to 55. Then everything goes dark instead of one leg. In the support that's safe, but it breaks the rule. **audit decides whether it's fine for the first robot.** The pack's limits don't go up for it.

## A battery that is hot, smells, hisses or was hit

**Before each session:** nobody works alone. A door to the outside is known and free. Phone at hand. Nothing that burns within 2 m of the robot.

**It smokes, hisses, smells sweet or sharp, or gets hot by itself:**
1. **Press stop. Everybody out, close the door. Don't breathe the smoke,** it's poisonous.
2. **Call the fire brigade and say "lithium battery".**
3. Don't go back in, don't pull the battery out, don't carry it, don't try to put it out.
4. Nobody goes in again until the fire brigade says so. It can start again after hours.

**It was hit, the robot fell, or a drop into the support was harder than planned, and it seems fine:**
1. Press stop. Stay outside the 1.5 m and watch it for one hour: smoke, sound, smell. Anything of that: see above.
2. Still quiet: measure that the robot has no voltage, then take the battery out. Hot, swollen, dented or wet: don't touch it, get everybody out, call.
3. Bring it outside, away from walls, cars and anything that burns. Don't charge it, don't use it, don't open it.
4. It only comes back after the service list (`SERVICE.md`).

*The hour and the 2 m are hart's judgement, no test. audit reads this before anybody relies on it.*
