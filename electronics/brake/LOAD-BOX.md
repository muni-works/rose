# Load box for the 60 V test

It catches the energy if the motor under test doesn't switch off at 60 V. **Paper only: drawn in `loadbox.loon` on 2026-12-22, nothing bought or built, nothing measured. The circuit passed audit on paper on 2026-12-22 at `668b6d02`, the circuit only.** Before anything is bought: the open ratings, fuses, 10 A diode, the clamp's sheet, and Cam's yes. Before it's used: the relay's release time and the box test. Numbers from `loadbox.ts` (power and heat), `loadbox-leads.ts` (leads, chatter) and `loadbox-parts.ts` (tolerances, timing).

**Without it the bus would go past 140 V within 10 ms** (RS00, 46 W on 50 uF). No person and no command is fast enough for that.

## What it does

| | Channel 1 | Channel 2 |
|---|---|---|
| Switches on at | **54 V** (53.4 to 54.5), for the test 64 V (63.3 to 64.6) | always 68 V (67.3 to 68.7) |
| Resistor | 2 x 20 ohm, 100 W each, in parallel | the same |
| Takes | 292 W at 54 V, 410 W at 64 V | 462 W |
| Worst motor returns | 162 W (RS06) | 162 W |
| Highest bus voltage, tolerances and leads included | 65.0 V | **69.1 V, if channel 1 is dead** |

- **54 V is the resting state.** 64 V only comes for a window of 0.2 to 0.4 s and then goes back by itself: a capacitor ends it, however long the signal stays. A broken wire means 54 V.
- **The box starts the window by itself.** The switch S1 only arms it. It starts once channel 1 has been switching at 54 V for 0.14 to 0.24 s. That can only happen if the motor really feeds the box, so no connection means no 64 V. One window per arming; for the next one S1 has to go off and on, and the proof at 54 V starts again from zero.
- **Good for 16 rad/s too, 18 for the RS00, with the parts as drawn** (nerv, 2026-12-24, calculated, nothing measured), see "At 16 and 18 rad/s".
- **Two channels that share nothing but the terminals and the metal plate:** each has its own divider, reference, comparator, switch, resistor and 12 V. A single failed part never leaves the bus without a load.
- **Each makes its 12 V from the bus itself.** No battery to forget: when the bus is up, the box works.
- **If either channel conducts during the 64 V window, a relay cuts the drive motor's supply and stays off** until someone resets it by hand. Channel 2 trips it at any time, channel 1 from 35 to 176 ms after the window starts and until S1 is off. (Before that, the signal from the 54 V is still fading.) The relay itself has to drop within 9 ms (Finder: 5 ms without a diode; a 47 V Zener keeps it fast): about 30 J from the worst RS06. So the energy ends after a fraction of a second. **If the relay and all other limits fail:** the drive motor gives at most 221 W at the shaft, and a part of that stays in the winding. Counted in full, 3 s are 660 J: the plate gets less than 1 C warmer, each resistor sees about its rated 100 W. A minute would be about 15 C at the plate. **The resistors take that:** TT's sheet for the WH100 gives 10 times its rating for 1 s, about 5 times for 5 s, once for good. Even all 221 W in one resistor is 2.2 times, by the curve good for about 35 s. *That holds on the maker's reference heatsink; our plate is judged by its weight, not measured.* With one of the two resistors open, channel 1 takes only 205 W at 64 V; the bus then climbs to at most 69.1 V, where channel 2 helps.

## At 16 and 18 rad/s

Calculated with one more rad/s, because the drive's own speed limit sits 1 above the test speed. 162 W was the figure up to 13 rad/s; now it's 197 W for an RS06 at 16, 214 at 17. That uses a cold winding. With rose's figures for a warm one it's less.

| | RS06 at 17 rad/s, 214 W | If all the drive's shaft power came back, 289 W |
|---|---|---|
| One channel takes, both resistors 5 % high | 272 W at 54 V, 382 at 64, 432 at 68 | enough at 64 and 68 |
| Bus at most, channel 1 / only channel 2 | 65.1 / 69.2 V | 65.3 / 69.3 V |
| Both resistors may take it for | about 200 s | about 100 s |
| All of it in one resistor | about 40 s | about 20 s |
| Plate of 1 kg gets warmer per second | 0.24 C | 0.32 C |

- **A run stays at 1 s at most, as up to 13 rad/s.** A shorter one isn't needed for the box, and wouldn't do: proof at 54 V and window together take up to 0.7 s.
- **Rest: 2 minutes between runs, as in `BENCH.md`.** The box needs none, a run warms the plate by a quarter of a degree. The rest is for the motors.
- **If a run had to be cut by hand after more than 3 s:** no further run that day before the plate is back at room temperature and the box test has passed again, resistors measured.
- **One of two resistors open:** 191 W at 64 V in the worst case, no longer enough for the RS06. The bus climbs until channel 2 helps, 69.2 V at most. Same end as before, and the box test finds it first.
- **If the drive runs away, the box still holds** (its speed limit may not work in speed mode, see `BENCH.md`). Worst case an RS02 that's 10 % fast, driving an RS06: 371 W back at about 35 rad/s, up to 406 W at the shaft. Channel 1 takes at least 382 W at 64 V, channel 2 432 at 68. Bus at most 65.5 V, 69.5 with channel 1 dead. The resistors may take that for about 45 s. From `BENCH.md`'s limits and RobStride's curves, calculated.
- **The relay cuts after about 40 J** instead of 30.
- One combination of leads and resistor makes a channel switch at up to 80 kHz instead of 35. The transistor, its driver and the 12 V take that for a second, `R11` and `R31` get up to 0.9 W of their 1 W. Short leads avoid it.
- The resistor times are read off TT's overload curve and hold on the maker's reference heatsink, our plate is judged by its weight.

## Parts

**Four circuits that don't touch inside the box:** channel 1, channel 2, the supply with capacitor and clamp, and the drive motor's supply with the relay. The first three only meet at the motor's connector. The relay is only told by light (optocouplers).

| Part, per channel | Why this one | Sheet |
|---|---|---|
| 2 x TT WH100, 20 ohm, on a shared plate of about 1 kg | overload, see above. One second at 162 W warms the plate by about 0.2 C | read |
| IRFB4227, 200 V 24 mohm, low side | room above the bus even with ringing leads | read |
| MUR420, 200 V, across the resistors | they're wound, so they have inductance | read |
| LM2903B, LM4040 5 V 0.1 %, divider 0.1 %, 1 V of hysteresis | output open = channel on = seen at once | read |
| **TC4420, driver for the transistor** | the comparator alone would take about 30 us, the box needs about 5 | read |
| 12 V: MJE340 and a 13 V Zener | gives 9.7 V at a bus of 15 V, where a plain resistor wouldn't | read |
| 1 uF, and 10 uF with 1 ohm, both film 250 V | **without the damping and the 3 us filter the leads ring and the channel chatters at up to 175 kHz.** With them 10 to 35 kHz, up to 80 with an RS06 above 13 rad/s | - |

| Shared part | |
|---|---|
| Finder 62.32.9.048.4800 | breaks 16 A at 48 V DC, coil on the drive's own 48 V: no supply, no drive. Sheet read |
| 1.5KE75CA | conducts from about 71 V. **Sheet missing,** on Cam's list |
| Added capacitor | motor + this + 22 uF in the box = 50 uF (RS06: 150). The motor's own is measured first |
| Fuses, 10 A diode | types open |

**In the lid:** S1 arm the window, S2 RUN / TEST, S3 reset, two red lights (channel conducts), green (drive has voltage), yellow (test lamp).

**S2 is the "jumper".** In TEST channel 1 is off and the relay's coil has no current, so the drive is off and can't be reset. The yellow lamp then takes the coil's place: it goes out when channel 2 would trip the relay.

## Rules for wiring it

1. **Nothing between the motor under test and the box: no fuse, no switch, no plug that can come off. Each channel has its own plus and minus lead** (audit), screwed, 0.3 m at most, joined as close to the motor's connector as possible. So that connector is the only joint both share. It's checked by hand and meter before every run, and under load in every run: the window only starts once channel 1 has been switching at 54 V.
2. The fuse and the diode sit in the supply's lead only.
3. The oscilloscope measures at the motor's terminals, not in the box. **A grounded probe on a test point inside the box joins two of the separate grounds** (audit): inside only with a differential probe or a battery-powered meter.
4. Metal lid. Bus and resistors can't be touched. The capacitor is below 5 V within 10 s of switching off (6.7 s at 170 uF).

## What a failed part does

| Fails | Then | Noticed |
|---|---|---|
| Transistor shorted, or comparator output open | the box loads the supply, which goes to its 3 A limit | at once: the bus doesn't reach 48 V |
| Transistor, divider or comparator dead, channel 1 | channel 2 holds 69.1 V at most and trips the relay | box test before every run; and in the test, bus above 65.5 V |
| The same, channel 2 | nothing, channel 1 holds | **only by the box test** |
| One of two resistors open | still takes 146 W at 54 V, 205 at 64, 231 at 68. **At 54 V too little for the worst RS06 (162 W),** channel 2 then catches it | box test: current |
| Reference drifts | the wrong threshold | box test |
| Window circuit stuck: its transistor shorted | channel 1 always at 64 V | step 2: nothing at 54 V. And no window can start |
| C22 shorted | the window doesn't end until S1 is off | step 3 |
| Relay contact welded, or S3 stuck | the drive keeps or gets back its supply. The box still holds the bus, the switch by hand cuts the drive | steps 3 and 5: green light |
| Light to the relay dead | the relay doesn't trip. The box still holds the bus | steps 3 and 4 |
| One channel's lead open | the other channel holds | box test, light |
| The motor's connector open | **NOTHING HOLDS THE BUS.** The drive is probably destroyed, its capacitors can burst | check before every run, and at 54 V under load before every 64 V window. The cover has to hold it |

## Box test before every run, without either motor

The bench supply at 0.2 A, the drive's supply at 48 V. **The drive motor isn't connected.**

1. Supply at 48 V, S1 off, S2 on RUN: no red light, current below 0.1 A. Press S3: green on.
2. Raise it slowly: channel 1 comes on between 53.3 and 54.6 V. Green stays on.
3. Supply's limit to 66 V, S1 on. On the oscilloscope: the bus jumps to 63.2 to 64.7 V, **after 0.2 to 0.4 s it's back at 54 V by itself. Green goes out and stays out.** S1 off.
4. S3: green on. **S2 to TEST:** green goes out, S3 doesn't bring it back, yellow comes on. Raise the supply: channel 2 on between 67.2 and 68.8 V, **yellow goes out.** Supply down, **S2 to RUN, repeat step 2.**
5. Green is still out until someone presses S3.
6. Measure all four resistors: 20 ohm +-5 %, with everything off and unplugged.
7. All leads to the motor: under 20 mohm, pull on each by hand.
8. **Supply's voltage limit back to 62 V, checked with a meter, before the motor is connected** (audit).

**This needs 70 V,** for example two supplies in series at 35 V each, limits and sum checked as in `BENCH.md`. Which supply Cam has is still open.

## Checks (on the vcad export)

| Check | Result |
|---|---|
| Polarity | 0 backwards. 12 diodes undecided by the program, read by hand by brake |
| Supply parts | **8 chips, no rule for any of them.** Not a pass |
| Voltage (`loadbox.volts.json`) | 0 over, **43 parts not checked by the program,** most of them because it doesn't know the type |
| Bridges (`loadbox.bridges.json`) | 18 of 18 answered by the designer |

**Found while drawing, all three fixed:** comparator inputs swapped, the window's holding circuit kept the "channel 1 conducts" signal high (the relay would have dropped after every good run), film capacitors for 100 V too tight.

**Before it's wired from a printed drawing:** compare that drawing's connections pin by pin with `loadbox.loon`.

## Open

- **Once, right after building, before anything else: how long does the relay take to drop?** From Q1 switching off until contacts 13-14 and 23-24 are both open. Pass: under 9 ms, ten times in a row. If not, the signal A_H, B_H has to last longer
- Not covered by audit: the 43 open ratings (41 when audit read it), clamp, fuses, 10 A diode, the 18 bridge answers. To be closed before anything is bought
- Sheet of the clamp 1.5KE75CA. Types of the two fuses and the 10 A diode
- Inductance of the resistors, and whether the leads ring as calculated: only a measurement shows it
- After a good run the bus has to fall from 60 V to below 53 V before the window ends, or channel 1 comes on and trips the relay without reason. The box alone draws about 15 mA: under 0.1 s even with 172 uF
- Building it needs its own yes (coordinator, Cam). So does every powered test of it

**Settled:** switching on with a channel stuck on: references and comparators work from a bus of 12 V up. While S2 is on TEST the drive stays off. The window can't get stuck by its signal, step 3 checks it.
