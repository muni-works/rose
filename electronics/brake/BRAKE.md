# Brake board (mini, 48 V side)

> **RETIRED, not a plan any more. Cam, 2026-12-23: "Small brake on nerv. Retire brake board".** Nothing below gets built. What stays valid has moved to `electronics/brake/` in the pull request from `claude/brake-channel`: `CHANNEL.md`, `FIRST-ROBOT.md`, `BENCH.md`, `LOAD-BOX.md`.

**Circuit on paper. DO NOT MAKE. No layout before nerv, audit and multisim have signed it.** Nothing is measured, and multisim hasn't run it yet. Numbers come from `calc.ts` and `chatter.ts`. Requirements: nerv, `electronics/nerv/VALUES.md` "Regen".

**OPEN RISK, not covered by anything planned: the brake is gone and the robot falls.** Joints can reach about 13 rad/s then, up to about 1.5 kW come back (calculated), the bus goes above the motors' 60 V in under 1 ms. The motors' own damping only covers up to about 8.5 rad/s. It takes two faults once both plugs and the changes are in, with today's single plug one open contact. **So: no free walking, and no run outside the overhead support, before all of it is built and tested** (coordinator, 2026-12-22). See "Brake gone and a stumble".

The board turns what the motors push back into heat. It decides by itself from the bus voltage, without firmware, without the pack and without nerv.

**The pack takes nothing back in any sum on this page or in its scripts** (coordinator and hart, 2026-12-22: over 45 C its charge switches are open, and walking is allowed up to 48). nerv's `Q1` blocks that way anyway. Only if `Q1` is shorted could the pack take some, and that isn't counted on either.

```
BRK_BUS --+-- switch AX --- resistor A --- choke --- switch AY --- shunt --- GND
          +-- switch BX --- resistor B --- choke --- switch BY --- shunt --- GND
```

**Each of the four switches has its own supply, divider, 5 V reference and comparator.** A resistor carries current only while both of its switches say "too high". One part stuck on can't hold a channel on, and one part stuck off costs one channel. U20 only tests and reports.

**X sits on the plus side.** With both switches off, nothing feeds the resistor or its wires except 94k. X stays on for about 2 ms after its last "too high", so it's on all through a fall and only Y switches fast.

## Numbers

| | Typical | Worst case |
|---|---|---|
| Switches on | 53.3 V | 52.8 to 53.8 V |
| Switches off | 52.6 V | 52.1 to 53.1 V |
| Above the full pack (50.4 V) | 2.2 V | 1.7 V |
| Reaction from rest | | 15 us (limit 20) |
| 750 W, both channels: bus / motor ports | 54.6 / 55.3 V | |
| 1,000 W, one channel dead: bus / ports | 54.7 / 55.4 V | 54.5 / 55.3 V with the hottest resistor |
| Channel current | 23 A | 25.3 A |
| Own consumption at 50 V | 2.9 mA | |
| Lowest bus for full gate voltage while switching at 61 kHz | | 29 V |
| Four capacitors from 50 to 10 V with everything off | 3.5 min, to 5 V 5 min | |

**Peaks of a few microseconds.** nerv accepts at most 57 V at the ports. Highest of 50 random sets per run, up to three runs, at most 60 nH from the board to each capacitor. "Old" is end of life. At -10 C the resistance is 3.6 times the one at 20 C (Rubycon), old and cold 7.3 times.

| Ports, highest | Two capacitors | Four capacitors |
|---|---|---|
| new, 20 C | 55.1 V | |
| new, -10 C | 55.7 V | |
| old, -10 C | 56.6 V | **55.5 V** |
| one open, old, -10 C | **58.4 V, over the limit** | **55.9 V** |

**Second calculation, worst corners instead of random sets** (`peaks.ts`, written from the circuit, 1,000 W, ports 0.75 V above the bus):

| Four capacitors | Ports, highest |
|---|---|
| new, 20 C, both channels | **56.8 V** |
| old, -10 C | 56.2 V |
| one open, old, -10 C | 56.5 V |
| the same, capacity also 45 % down | 56.6 V |

**So only 0.2 V are left to nerv's 57 V, not 1.1 V. The coordinator doesn't sign below 1 V.** The highest row comes from both channels letting go in the same instant: up to 47 A stop at once, and 0.055 to 0.065 ohm sit in front of the ceramics. With real switching edges (60 to 200 ns) it is 56.6 V.

- **Counted in:** tolerance, drift and offset of the four deciders, delays, capacitance, resistance, 20 to 60 nH to each capacitor, 0.75 V for nerv's diode.
- **With both cables (`chain.ts`, 2026-12-22, calculated, not simulated by multisim or measured):** limb cable 0.3 to 0.8 uH, nerv's port, diode, brake cable 0.1 to 0.2 uH. The motor counts as only 1 uF, because nobody has measured one. 1000 W, one of four capacitors open, the others old, -10 C, highest voltage at nerv's ports:

  | | as drawn | with the planned changes |
  |---|---|---|
  | nothing added at nerv | **57.6 V, over the limit** | 56.5 V |
  | about 20 uF real value added at the port | 56.6 V | **56.1 V, 0.9 V of margin** |

  - Planned changes: R91-R94 0.15 ohm, air coil, and **no start above 0.165 ohm per capacitor.** Nearly all of the gain comes from that start block: with old capacitors in the cold the robot doesn't start.
  - With the planned changes and 20 uF: four old at -10 C 55.8 V, four new at 20 C 55.3 V. The motors' own terminals see up to 57.5 V, they report a fault at 60.
  - **With nerv's new coil in each port, between plug and diode (nerv, 2026-12-23, `chain.ts`, last number):** 0.6, 1.0 and 1.5 uH change nothing that counts. One capacitor open, old, -10 C: port 56.05 V as before, at the plug 56.1, motor 56.8 instead of 56.7. One open and a second one gone: 56.55 V, motor 57.3. The peak builds up over about 1 ms, far too slow for 1 uH to matter. **Without the 20 uF 56.6 to 56.7 V instead of 56.1 to 56.5,** motor up to 58.0 (three seeds). Counted with the 20 uF on the diode's side of the coil, which is where nerv puts it (confirmed 2026-12-23, not drawn yet). Not simulated by multisim, not measured.
  - The added capacitor may have up to 2 ohm (old, cold): port still 56.1 V. **Decided (coordinator, 2026-12-22): one each on nerv's four limb ports P1 to P4, none on neck and waist.** So a leg in the wrong port can't go over the limit. If four don't fit, two at the legs are ok, but only if a leg plug physically can't go into an arm port: a label or a software check isn't enough. **Only planned, not fixed (nerv `db2f44bb`): the inrush hasn't passed.** By nerv's hand sums 5.4 A and 270 W as drawn, with 100 uF of motors. With a gate resistor of 100k instead of 10k 0.5 A and 27 W over about 15 ms, with 300 uF 1.2 A and 62 W. Needs the port transistor's safe-area curve and the measured motor capacitance. Space (about 470 mm2) is open as well.
  - **If they don't pass:** the same capacitance on nerv's brake bus has no inrush through the port switches, because that bus is precharged through 2.35k. Calculated just as good (56.1 V). It then has to be two in series, so that one shorted capacitor doesn't take down all limbs. *Idea, not checked by nerv.* Without any: 56.5 V, and then one more fault has no room left. The motors' own capacitance is extra margin only.
  - **Why neck and waist don't need one:** Worst case again, planned changes in, this port without its own capacitor, the rest of the power through a port with one:

    | Part of the 1000 W through this port | highest voltage at it |
    |---|---|
    | 0.5 % (neck) | 55.5 V |
    | 10 % | 55.9 V |
    | 50 % | 56.0 V |
    | 75 % | 56.0 V |
    | 100 % | 56.5 V |

    Only a leg can carry nearly everything (stumble on one leg). Arms, waist and neck would have to return more than 75 % on their own, which is assumed not to happen. If a limb port's capacitor fails open: 56.5 V, accepted (coordinator). multisim runs four of them, and one of the four open.
  - nerv's `C7` (47 uF, 100 V) already sits on `VBUS48` and does the same for every port that is on. **It doesn't replace the ones at the legs:** after a stop all ports are off and `C7` is cut off, just when the robot falls.
  - Distance between port and capacitor hardly matters: 50 to 200 nH of track (50 mm are about 50 nH at most, estimate) change nothing, still 56.1 V.
  - **If nothing brakes at all** (both plugs open, or both channels dead): the bus goes from 54 to 60 V in about 0.6 ms at 1000 W with this board's capacitors, in about 0.02 ms without. No message is fast enough to prevent that. nerv calculates 64 to 94 V until the robot sits. This board can't limit it: with the plugs open the energy doesn't get here, and with both channels dead there's no third one.
  - *Proposed firmware:* bus above 58 V for 0.1 ms = both channels failed, `BRK_OK` stops at once and `BRK_STAT` goes to 80 %. nerv should watch its own bus for the same, because that also works with the plugs open.
  - The same 20 uF once at nerv's brake sockets instead of at every port gives the same 56.1 V. But one shorted capacitor there takes down the brake bus and with it all limbs, at a port only that limb.
  - 3 to 7 seeds for the main cases, finer time step checked. A longer run of 3 ms (fewer tries) gave nothing higher.
  - An earlier, simpler version with one cable (`peaks.ts ROW nH uF`) gave up to 58.6 V without added capacitance.
- **56.1 V accepted on paper (coordinator, 2026-12-22): planned changes and 20 uF together. Final only after multisim.** The start rule stays, refusing to start in the cold is the right failure.
- **Its own code: `BRK_STAT` 58 % = capacitors' resistance too high, no start** (*proposed* to nerv, not written yet). Only sent after a self-test, never while running. A failed channel, 72, 8 and 90 % go first. Neighbours are 50 and 65 %, a failed channel, so a misread blocks the start too.
  - **On the panel it shares code 4, Brake** (kore, *proposed* to nerv): only seven codes are possible. The computer at the stop box and the head show "Brake cold or worn: no start".
  - **Label, suggested to kore:** "Robot cold? Leave it in a warm room for 3 hours, then start again. Not cold, or same code when warm: don't use the robot. Unplug the battery, wait 10 minutes, have the brake board and its two plugs checked." Never just "switch off and check the plugs": they are live while the battery is plugged in, and for minutes after.
  - **The 3 hours are a rough estimate** from -10 C in a 20 C room. Old capacitors only have to reach about +3 C (ageing assumed). One alone takes 10 to 20 minutes, the chest with the battery is guessed at 1 to 3 hours. To be measured in the finished chest. Trying earlier does no harm.
- **nerv's port 6 (turn motor of the neck) sees the braking voltage too:** it hangs on `VBUS48`, and a limb port that is switched on conducts both ways. Braking only starts at 53.3 to 54.6 V at the ports, so **more than 54 V is normal in any strong braking,** with the peaks above on top. Port 5 (head) hangs on the pack's side behind nerv's ideal diode and D45 and doesn't see it.
  - gryp dropped the DM-J3507 for that (54 V maximum). Planned instead: RS05 or EL05, 60 V maximum and overvoltage reported at 60 (gryp, from the manuals).
  - **No clamp starting at 54 V on port 6:** it would take the legs' energy. The neck motors' own braking goes through nerv's D56 to the brake bus, also with port 6 off.
  - Both neck motors together return at most about 5 W for 0.3 s (gryp, by hand, not measured): about 10 mV more at the ports, so the 56.1 V stay.
  - **Open, bench (gryp):** if the neck plug opens while the motor brakes, D56 doesn't help. The motor can reach 60 V then and has to switch its drive off by itself in time.
  - **Open:** ringing of the neck cable with the motor's capacitance. Length and capacitance aren't known.
  - May change to two 24 V motors behind a step-down converter on port 6 (gryp, Cam hasn't chosen). Its input then sees these peaks: rated 100 V, not 60 or 65. The motors' braking energy lands on the 24 V side.
- **Not counted in:** voltage steps from the motors' own switching, a tolerance of the 57 V themselves. Above them come the motors: they report a fault at 60 V.

**What brings 1 V** (`margin.ts`, 220 to 300 tries per value, one seed; for after multisim's run, nothing changed yet):

| Change | New, 20 C | Four old, -10 C | One open, old, -10 C |
|---|---|---|---|
| as drawn (0.22 ohm) | 56.6 V | 56.1 V | 56.5 V |
| R91 to R94: 0.15 ohm | 56.0 V | 56.1 V | 56.5 V |
| the same, and no capacitor above 0.165 ohm | 56.0 V | 55.6 V | **55.9 V** |
| the same, R14 and its likes 1.3 times larger | | 55.6 V | 55.8 V |

- **Smaller resistors alone don't do it:** with old, cold capacitors their own resistance counts. A weaker kick alone doesn't either: 0.4 V at most, and the switches then run at up to 150 kHz.
- **0.165 ohm per capacitor** is 5 times the new value. New ones at -10 C stay below (3.6 times), old ones at -10 C don't (7.3). **Proposal: the self-test measures it.** At 21 A three capacitors at the limit make the bus jump by about 1.2 V. Above that no start: too old or too cold. Firmware only.
  - **Can U20 see it? Yes on paper (`esr.ts`, not measured), with both channels pulsing together and the ports off.** Every error at its limit (4 steps, filter +-15 %, current +-5 %, capacitance +-20 %): 0.165 ohm reads as 0.134 to 0.203, a new 0.033 as 0.013 to 0.058. **The firmware blocks from a reading of 0.11 (audit).** Price: new capacitors at -10 C (about 0.119) read 0.09 to 0.15 and can be refused too.
  - **One channel isn't enough, also not for an open capacitor:** its sag then disappears in the errors. So this is a pulse of its own in the self-test, with both channels (audit agrees, 2026-12-23).
  - **Both channels must have carried their current in that same pulse (audit).** U20 reads each one's own shunt (`A_SHM`, `B_SHM`) 60 to 75 us after the pulse began. **Each between 75 and 120 % of bus voltage / 2.4 ohm,** at 50 V so 15.6 to 25 A. Good resistors, cold to hot, give 82 to 110 %, one of two parallel resistors open about 50 %, a dead channel 0. Outside: test failed, no start. The resistance is worked out with the measured sum of both, never with an assumed current: with one channel silent, 0.165 ohm would otherwise read as about 0.08 and pass.
  - **The stored sag (audit):** only taken after a person has measured all four capacitors with the LCR meter, again after every capacitor change, never by the firmware alone. Missing or implausible: no start.
  - **One bad among three good stays hidden for long.** Surely seen, by the reading, the sag against the value stored at the first start (10 % drift assumed) or the slow rise up to 4 ms after the pulse: fully open always. Full capacitance: from about 1 ohm. Capacitance down to 80 %: from 2 ohm. Down to half: from 5 ohm. Down to 5 %: always.
  - **So it counts as a hidden fault, and one more capacitor may open on top (audit's rule).** `chain.ts` row 3, -10 C, 1,000 W, planned changes and nerv's 20 uF, the other two at the start limit, three seeds: **bad one 0.5 ohm 56.3 V, 1 ohm 56.4 V, both gone completely 56.6 V. All under 57.** Without nerv's 20 uF as well (a third fault): 57.3 V. Our own model. **Accepted by audit as the direction. Settled if multisim stays at 56.8 V or less in all its sets** (bad one at 0.5, 1, 2, 5 ohm with matching capacitance, and gone). Above that: back to audit before anything changes.
  - **Until then, for runs in the support (audit):** each capacitor measured one by one with the LCR meter before the first run and at every service, written down with the board's number. Over 0.07 ohm at room temperature: replaced.
  - U20 has to take its filter's lag out: the sag alone shifts the reading by about 19 steps, as much as the limit itself.

**So the board takes four (J8 to J11).** The random sets left 1.1 V in the worst row. nerv and the coordinator have ruled out two. Each switch then runs at up to 24 kHz. The model is simple, multisim has to confirm it.

Already used up: wires at most 60 instead of 100 nH, weaker extra hysteresis. Without gain: twice the ceramics (nothing), switching earlier (0.07 V, nerv's lower limit), no hold-off after switching off (0.9 V, but too hot for the switches at 100 kHz).

After each switching the threshold moves away by up to 3.7 V, fading with 29 us, so the deciders don't chatter. While braking the bus also swings down to about 48 V for microseconds. A quiet bus below 52.1 V never starts braking.

## Resistors

Per channel two **TT WDBR1/2-4R7KLW** in parallel: 2.35 ohm +-10 %, plates of 32 x 28 x 1 mm, screwed flat to rose's left rail with grease. Four in all. Stock and price aren't checked for this value.

| | Result |
|---|---|
| Fall of 170 J into one channel | 85 J and 500 W for 0.17 s each. TT's curve, read off the graph: about 180 J and 1.1 kW at 0.16 s |
| Steel plate in that fall | +26 K. The film itself gets hotter, roughly +180 to 200 K (estimate, for the bench) |
| 5 falls, 30 s apart | rail +8.5 K of the 10 K allowed (50 to 60 C), no cooling counted |
| Sitting down | at most 0.4 J comes back per sit after the losses, 2.6 J with half the winding loss and no gear loss (rose, simulated). **Worst case without any losses: 44 J.** Plate +7 K per sit, rail +10 K after 23 sits in a row without cooling |
| **Plate loose, no contact to the rail** | see "Heat around the plates" |

The film side is live only during a fall. For the mounting (rose):

- fixed cover that can't be pushed onto the plate, about 20 mm to the chest's skin
- **M2 screws must not stick out on the inside:** the rail is 3.2 mm thick, and the pack's plug sits about 1 mm behind it
- the rail is frame metal, so the insulation of the plate has to hold the bus. TT's sheet: 2.5 kV, and still 1 kV after an overload has burned the film open
- rose mills one flat spot for all four plates (TT: flat within 0.05 mm, finish below 6.3 um) and puts a countersunk screw through from the inside, nut outside
- TT names M2 and 0.6 Nm only as a typical figure. By rose's sum that is too much for an 8.8 screw. Open

## A resistor touching ground

Before, this meant 1.1 kW without end beside the battery: rail +11 K per second. Three layers now, in this order:

1. **Wires that can't get there:** short, insulated twice, fixed at both ends. Checked at every assembly.
2. **Switch X ends it by itself.** At rest a touch only draws 0.6 mA. During a fall it draws brake current until the bus is below the threshold and 2 ms are over, about 2 J. No program, nothing from nerv.
3. **If X is stuck on as well (second failure):** a light in U37/U57 is on only while a resistor carries voltage. After about 0.7 s (0.50 to 0.89) U21 pulls `BRK_CUT` low, and nerv stops both latches. No program. The longest fall is 0.23 s. **Rail +10 K** until nerv is off: from 50 C that just reaches the limit of 60. **No room left: the 0.89 s must not grow.** X stuck on alone is harmless, and U20 sees it all the time.
   - **The timer counts how long a resistor is live, so it counts energy, not pulses.** Worst of 96 random sets of parts per power (four seeds), also with one capacitor open or one channel dead (`cutoff.ts`):

     | Braking | Sensor lets go within 30 us | 45 us | 60 us |
     |---|---|---|---|
     | 250 W | for ever | for ever | 1.4 s, 350 J |
     | 300 W | for ever | 1.3 s, 390 J | 0.88 s, 264 J |
     | 400 W | 1.2 s, 494 J | 0.76 s, 304 J | 0.57 s, **226 J** |
     | 500 W | 0.75 s, 373 J | 0.53 s, **266 J** | 0.50 s, 248 J |
     | 750 W | 0.54 s, 400 J | 0.50 s, 370 J | 0.50 s, 370 J |

   - **So at least about 225 J pass, in any split, at any power.** rose's wish of 250 J needs a sensor within 45 us. The hardest fall has 170 J, and rose's catching steps (400 W for 0.1 s, every 0.3 s) come nowhere near it.
   - **The sensor is TI's ISOM8110:** 9 us to let go plus 4 to 21 us of storage at 10k and below (SLLSFS9G, typical, no maximum). **60 us is the limit, to be measured hot and cold before the first run.** The TLP185 is out: its sheet couldn't be had.

| Way | Ends 1.1 kW after | Cost |
|---|---|---|
| **X on the plus side (chosen)** | 2 ms | per channel one TO-263 and 10 small parts, about 15 x 20 mm. 62 W in X during a fall |
| Y on the plus side | the same | Y switches fast. A P-channel is too slow for that, an N-channel needs a floating supply |
| Fuse | up to about 10 s (8 A slow, IEC curve from memory), rail +110 K | it sees the same 21 A in a fall as in the fault and can only tell them apart by time. It ages, and an open one costs the channel |
| Thermal cut-off on the plate | seconds to minutes | small ones don't break 50 V DC at 21 A, as far as I know. No sheet checked |

**X (IRF5210S, 100 V, 60 mohm):** 14 J in the longest fall with one channel dead. Its chip gets to about 120 C from 50 C (tab +26 K, estimated from 1.4 g of copper, plus 46 K from IR's 0.75 K/W). Allowed 150.

| Longest falls, one every | Both channels | One channel dead |
|---|---|---|
| 10 s | 104 to 114 C | **157 to 179 C, too hot** |
| 30 s | 92 to 95 C | 134 to 141 C |

Both channels good, three falls 0.8 s apart and another after 10 s: 86, 99, 111 and 110 C at most. With one channel dead the third fall in a row gets to 172 C, **too hot.** Each of these counts as a full 170 J.

**Caught stumbles with one channel dead** (40 J in 0.1 s, one every 0.8 s, rose's guess): at least 15 in a row before X passes 150 C, counted pessimistically. One full fall after up to 4 of them still fits, two full falls 0.8 s apart just do (148 C), three don't.

(Tab to air 25 to 40 K/W, audit's assumption. Start 50 C.) **So: at least 30 s from one fall to the next start, and the self-test before every start.** A dead channel is then found before the next fall. In the layout X gets copper for 25 K/W.

- **Opening into a touch to ground:** at most 344 W for 28 to 42 us, 10 mJ, chip +20 K. IR's curve allows about 50 A at 25 V for 100 us, here it's 13 A, and even hot (a quarter of the curve) 12 A would last 100 us, over twice as long as needed.
- **10 V on its gate, not 12:** X then limits a hard short by itself, see below.

## Heat around the plates

| Case | Plate | Film, for a moment | Rail |
|---|---|---|---|
| 5 falls in a row, plates tight | about rail temperature between falls | about +200 K | 58.5 C from 50 C |
| 5 falls in a row, one plate loose | **about 180 C** | **about 380 C** (TT's limit: 450) | no hotter than above: all of the plate's 425 J would be +4 K |

- **New place in the narrow chest (rose, 2026-12-23, #192 `66dce906`): 35 mm higher, cover z 130 to 198, 6.8 mm to the printed skin instead of 12. Enough by `cover.ts` (by hand, nothing measured),** counted pessimistically: loose plate without any contact, no heat spreading sideways, chest 55 C, rail 60 C.

  | Case | Cover | Skin inside at 6.8 mm | at 4.8 mm |
  |---|---|---|---|
  | 5 falls in a row, one plate loose | 78 C | 55 C | 55 C |
  | touch to ground with X stuck on, that plate loose too | 88 C | 55 C | 56 C |
  | the same right after those 5 falls | 115 C | 64 C | 66 C |

  rose's limits for ASA: 70 C for good, 80 for a minute. **Yes from audit on paper (2026-12-23), only for the first robot in its support, not for walking or falling without it.** **Conditions:** at least 4 mm left after all tolerances and with the skin pushed in, because a skin that touches gets the cover's 115 C. **Held by something solid outside the hot area (spacers, ribs), tested with 200 N on a flat palm-sized block (audit).** Cover connected to the frame like the rail, so a burning film that touches it shows as a touch to ground (audit). Cover closed toward the skin, mica inside, 5 mm to the plates stay: a burning film may spit. Flame-retardant polycarbonate, not ASA, behind the cover and 20 mm around it, **with a maker's sheet: flame rating at the printed wall thickness, **softening above 125 C** (audit, 2026-12-23, it was 115). No order before that (audit).** Screws flush on the inside, the blowers are only 0.2 mm from the rail. **Resistor and sensor wires come in from above over the rail's top, never between cover and skin,** the last 15 mm in 200 C insulation.
- **Cover 1 mm further out: 5.9 mm to the skin instead of 6.8 (audit and rose, 2026-12-23).** `cover.ts` and `touch.ts`, by hand, nothing measured, skin 2.5 mm thick (assumed). Skin inside / outside, in C. The higher figure is for a skin that is already warm outside (52 instead of 40):

  | Case | 6.8 mm | 5.9 mm | 4 mm, worst |
  |---|---|---|---|
  | 5 falls in a row, one plate loose | 55 / 50 to 52 | 55 / 50 to 52 | 55 to 56 / 51 to 53 |
  | touch at the far end, X stuck on | 55 to 58 / 52 to 55 | 56 to 59 / 53 to 55 | 57 to 60 / 54 to 56 |
  | the same right after those 5 falls | 64 to 66 / 60 to 62 | **65 to 67 / 61 to 62** | **67 to 68 / 62 to 64** |
  | touch in the middle, dead U20, plate already warm | 80 to 83 / 74 to 77 | 81 to 84 / 75 to 77 | 83 to 86 / 77 to 80 |

  **So 0.9 mm less costs about 1 K, the 4 mm about 3 K.** The first three stay under 70 C. **Accepted by audit on paper, 86 C too, for the first robot in its support only.** After such a fault skin, cover and film are looked at before the next start. The test with 200 N and the one with a hot plate and real skin stay. **The ribs must stand on the mount outside the hot area, never on the cover:** cover up to 115 C, in the middle case 160.
- **The rail right behind a plate gets much hotter than the +10 K, which are only the whole rail's average (rose's question, 2026-12-23).** `railspot.ts`, by hand, plates' places assumed, no delay in plate and grease (pessimistic). Inside of the rail where the pack's wires go up, rail at 50 C before. After 5 falls in brackets:
  - 5 falls: 63 C. Touch at the far end with X stuck on: **108 C (119).** In the middle: **167 C (179).** At 1/4: 255 C (267). With the fast cut-off none of the last three.
  - The first one is over 70 C for about 6 s, after 5 falls for a minute or more. So the pack's wires and plug must never touch the rail there: **1 mm of mica on the rail, wires held at a distance, insulation for 180 C or more.** The line above that the plug sees at most 60 C no longer holds.
  - **audit: the 267 C count, because the fast cut-off is a program.** First choice: the pack's wires don't pass behind a plate at all. Otherwise mica fixed mechanically, at least 3 mm of air to the wire at worst, insulation for 200 C, wire at least 20 K below its rating, later a test with a hot plate and a piece of the real wire, no battery.
  - **Calculated for that case (`railspot.ts`, wire and plug sizes assumed):** the spot is over 200 C for 1.3 s, over 150 for 3 s, over 100 for 10 s. With 1 mm of mica and 3 mm of air the wire goes from 65 to **76 C,** the plug's surface from 60 to **71,** the mica's outside to about 146. With the 0.7 mm that are left at the plug now: 77. Wire touching the mica: 94. Pack's own side, 20 mm away, nothing between: 55 to 79 at the surface. So the heat is short, and distance matters more than the mica.
- **A touch in the MIDDLE of the film is worse than 490 J (audit's question, `touch.ts`, by hand, nothing measured).** Only part of the film then lies between plus and rail, so more current flows. X stuck on, bus 52 V, 0.89 s, loose plate already at 127 C, 4 mm to the skin, **if the film lasts that long:**

  | Touch at | Current | Into this plate | Cover | Skin inside | Rail |
  |---|---|---|---|---|---|
  | the far end | 21 A | 470 J | 111 C | 66 C | +10 K |
  | 3/4 of the film | 22 A | 690 J | 130 C | **73 C** | +10 K |
  | the middle | 28 A | **1,010 J** | 160 C | **83 C** | +12 K |
  | 1/4 | 46 A | 1,770 J | 243 C | 114 C | +19 K |

  - **The 0.89 s still hold:** the light sees at least 24 V in all these cases, enough to stay on.
  - **But the energy isn't limited by them any more, and the rail passes its 60 C.** Probably the film burns open much earlier: in the middle case it's loaded like 2,000 W on the whole plate, TT allows about 1,100 W for 0.16 s. That's a permitted load, not a promise that it opens, and an arc could go on. So it doesn't count as protection.
  - **Fast cut-off by U20: a condition for the first run with this chest (audit, 2026-12-23). Firmware, not written.** It comes on top, the slow one without a program stays exactly as it is, also for a dead U20. **It trips only if all three hold for 5 ms:**
    1. more than 10 V across the resistor (`A_PM` minus `A_DM`),
    2. under 2 A in its shunt, so the current takes another way,
    3. **bus under 51.5 V, so X should be off** (audit's idea). Braking only happens from 52.1 V up. A touch pulls the bus down to 50.9 V at most: pack 52.4, minus 0.5 for nerv's diodes, minus 21 A through at least 50 mohm. X holds on for up to 2.8 ms after braking, that's inside the 5.
    - **So one dead shunt amplifier alone can't drop the robot any more:** in real braking the bus is too high.
    - **Between 50.9 and 52.1 there's little room, so each board's bus reading is calibrated** with a multimeter at about 50 V, to 0.3 % (0.15 V). **Closed with audit on paper (2026-12-23), with these rules:**
      - Stored with the board's number, a date and a checksum, measured again at every service. More than 4 % from the calculated value, checksum wrong or missing: no start.
      - **Every start checks it for gross drift** (after the ports are on, before the plug test, motors not enabled): U20 compares the bus with the port voltages on `BRK_S1` and `BRK_S2`, minus the diodes' 0.3 to 0.5 V, and its 2.85 V with the reference inside the chip. The second one is needed because all inputs share the 2.85 V, so the first alone wouldn't show it drifting. Over 1 V off (*proposed*): no start. The pack voltage itself can't be used, no wire brings it here.
      - Calibration and temperature drift together at most 0.5 V from -10 C to the board's hottest value (bench). More: back to audit.
      - The 50.9 V rest on at least 50 mohm of pack and wires. **Measured on the real pack before the first run,** the same figure as in the plug test.
      - Off anyway, it fails to the safe side: read too high, only the slow cut-off acts. Read too low, the shunt still stops a false trip.
    - U20 then fills C18 through `CUT_T`: 13 ms by hand, 9 to 17 with tolerances. **`BRK_CUT` falls at most 30 ms after the touch.** Middle case about 34 J, cover 80 C.
    - **Accepted by audit: a touch while the motors push back more than it takes** keeps the bus above 51.5 V. The fast cut-off then waits until it falls, at most 0.23 s: about 260 J in the middle, still less than the 470 J that keep the skin at 66 C.
    - **A false trip is accepted in the support only.** For walking without it audit looks again once the bench figures are in.
    - **Tested at every start** with the cut-off's test (step 6): `BRK_CUT` has to fall 8 to 25 ms after U20 starts filling C18. Earlier means C18 has lost capacitance. Voltage and shunt of each channel are checked in step 4. Once on the bench with a real current past the shunt, per channel.
    - The shunt amplifiers have to stay on for it, but only once the ports are on, so the 2.7 mA during precharge don't grow.
  - **Left over with a dead U20:** up to 1,010 J in the middle, more near the plus end. Accepted by audit for the support only. So the skin's plastic is part of the protection, see its conditions above.
- **What was near in the wider chest (rose, 2026-12-22):** the chest's skin, printed plastic, 18 to 30 mm away: **it can burn.** The pack's plug, plastic, 1 mm behind the rail, sees at most 60 C. Shoulder motor 6 mm above. rose plans a cover of 0.5 mm steel with mica or ceramic inside, 5 mm in front of the plates, 12 mm free to the skin, cables at least 15 mm away.
- **A loose plate blocks the next start.** Each plate has its own sensor on its steel edge, two per channel in parallel. 30 s after a fall a tight plate is back at the rail's temperature, a loose one still 11 to 22 K above it. The pair then reads about half of that. U20 compares with its own reading before the fall, so the parts' tolerances (up to 3 K) mostly cancel.
- **Hot is reported at a reading of 90 C.** One plate at 120 C beside a cool one reads 90 to 113 C.
- Locked screws and a hand check stay.

## Capacitors

**All places below are void until Cam has chosen the chest size** (rose, 2026-12-22: the front plate stands 15 mm further back, the board and the strip have to move and then meet capacitors 1 and 2. PR #192, `body/chest-plan/FIT.md`).

**Four Rubycon 100ZLH470MEFC16X31.5** (470 uF, 100 V), 1,880 uF. Two lie end to end in rose's first place, capacitors 3 and 4 stand singly outside the right rail: **3 has room, 4 is only 0.7 mm from the shoulder motor.** Each is at most 16.5 mm thick and 33.5 mm long. The first place **fits on paper** at x -54 to 22, 76 x 19 x 17 mm, drawn by rose with tolerances: 4.0 mm left in height, 1.5 mm in length, if both battery cables lie flat side by side. Condition: capacitors clamped to the left rail, battery cable below clamped too.

- **Narrow chest: places for all four (rose `cf1a2b47`, #192, `NARROW.md`, 2026-12-23, nominal). Fits, with conditions (brake, by hand).** Each pair 76 x 16.5 x 16.5, x -40 to 36, z 207 to 223.5. 1 and 2 left, y 51.6 to 68.1. 3 and 4 right, y -80.1 to -63.6. 10 mm to the pack, as hart wants.
  - **9 mm above the resistors' cover is enough, no shield:** about 1 W for a few minutes on two capacitors of roughly 18 J/K each, so 5 to 10 K more on 55 to 60 C. They take 105. The cover has to be closed on top too, with mica.
  - **Being planned, not settled (hart and audit still to answer on the vents): turn them round, leads at the outer ends, vents facing in the middle** (rose, 2026-12-23). hart lets wires in over the shield only at z 232.5 or higher, and in the middle the shoulder motor hangs down to 231.7. By brake, by hand and `chain.ts`:
    - **Vents: Rubycon asks for at least 2 mm in front of each** at 6.3 to 16 mm diameter (catalogue, cautions, read 2026-12-23). They bulge before they open. **So at least 4 mm between the two after all tolerances,** nothing in that gap. The gas is over 100 C and the electrolyte conducts, so Rubycon says no wiring around a vent: kore's cables pass the gap at 2 mm, they need a sleeve there and no joint. hart has to agree to where the gas goes.
    - **Length: 80 mm per pair at least:** twice 33.5 mm at most, 4 between the vents, 4.5 at each end for the leads. rose has 82 on both sides (x -41 to 41, `180998bc`), the 2 mm over are for tolerance.
    - **Each capacitor its own pair, at most 60 mm,** lying flat and touching: about 0.65 nH per mm with a sleeve on each wire, so 39 nH plus about 20 of the capacitor's own (estimate). rose's boxes (`e6f2de53`): right 54 with square corners, 48 pulled tight, left 42, without the soldered end. **So the right pair lands right at the board's edge.** One sleeve round both would have allowed 70, but audit wants one each.
    - **Way over the shield accepted as a plan by audit and hart (via rose, 2026-12-23), for the old direction of the capacitors. If they turn round, audit has to hear of it.** Conditions: a glass fibre sleeve on each wire, over the whole crossing and about 10 mm past the shield's edge. 3 mm of air from the sleeve to the shield, after tolerances, sag, shaking and someone pulling at the wire, so tied down right at the shield's edge and right at the board. The wires go into hart's gas test: afterwards no contact between the two or to the shield, measured at 100 V.
    - **More than 60 nH doesn't raise the ports' voltage in the calculation:** 56.05 V with one open, 56.43 with one open and one at 1 ohm, the same at 60, 80 and 100 nH. The limit stays 60 until multisim has run 80.
    - **Board:** J8 to J11 go near its four corners, x about -36 and 32. Plus and minus planes between them without a gap. Not laid out.
    - **Resistor wires, newest (rose `fc2ebe4e`, 2026-12-23, boxes only): two pairs, x 21 to 31 and x -32 to -22, 2 mm to the capacitors' wires, one stand with a rib between, underside z 234, about 5 mm thick.** Four side by side hit the shoulder motor once hart's glass sleeve and audit's 3 mm of air are in. **Yes from brake:** A+/A- in one pair, B+/B- in the other, never mixed. Longer wires don't matter electrically up to about 400 mm each way (0.26 uH; multisim ran normal switching with 1 uH in all without a false trip). Glass sleeve on top of the two insulating layers, not instead of one (audit agrees): it's there for the heat, unless its maker states a voltage. If 5 mm gets too tight, rose finds the room or it goes back to audit. The conditions below stay.
    - **Vents and the board: yes on paper from hart and audit (2026-12-23), with all of this:**
      - **Board:** no bare joints, connectors or test points within 20 mm of x 0 along both edges, 10 mm deep. Coating helps but doesn't count.
      - **Splash sheet, L-shaped, on both sides:** standing between gap and board, x -20 to 20 (15 if tight), open at the top. **A foot under the gap with a small lip,** because spray must not run down: the pack's plug sits 21 mm below, then blowers and battery cables. At least 5 mm to the vents, 3 to the shield, 10 to the pack's case.
      - **Rigid mica (phlogopite), 0.5 to 1 mm,** foot as a second piece, riveted or screwed, clean edges. No polycarbonate, no FR4, no bare metal. Not only glued, not fixed to the capacitors' sleeves.
      - **A small sheet under the shoulder motor too, until rose knows its housing is closed: a condition** (audit).
      - Both pieces of the splash sheet held mechanically, so they stay put when a capacitor opens. Both capacitors held so they can't creep towards each other, the 4 mm count after tolerances. Nothing else in or over the gap, no kore cables either (audit).
      - **After a capacitor has opened: robot off, all four capacitors and the splash sheets replaced** (audit).
      - One is made to open on purpose before anyone is near a robot with this chest, see BENCH.md.
    - **Resistor wires, before that (rose): side by side at x 16 to 32,** over the left front capacitor, down outside it and into the cover from above. **Fine by hand:** a whole stop warms 2 mm2 by less than 1 K, 1 mm to the capacitor is enough, the vent is 14 mm away. Conditions:
      - order A+, A-, B+, B-, two layers of insulation, together at most 4 mm thick each, good for at least 180 C: the cover's top gets 115 C;
      - the capacitor's sleeve doesn't count as insulation, so clamp them so that they can't rub on it;
      - insulated, closed bushings where they enter the cover, mica stays closed around them, no pull on the resistors;
      - they cross the shield's edge (y 41.5) right beside the board, so hart's rule for wires near the shield counts here too: to be asked.
  - **As planned before that: their vents sit at the outer ends** (leads meet in the middle). At least 2 mm free there (Rubycon).
  - **Wires to the board as a tight pair or flat strip, at most 40 mm on the left. Right side up to 55 mm,** because they have to go up and over the edge of hart's shield: about 31 nH for a tight pair plus the capacitor's own, just under the 60 nH. To be measured on the first one built. hart has to agree to the way past the shield.
  - Clamped to the rail on an insulating, soft pad, never metal on the sleeve: the sleeve doesn't count as insulation. On the right the skin is 4 mm away: ribs there too, so nobody can press it onto the capacitors.
  - **Resistor wires:** 7 mm in front of the left pair are enough if the four stand on top of each other (about 4 mm deep, 16 high) and are fixed, so 3 mm stay to the vent. rose has them at x 39 to 43, z 206.5 to 223, over the left rail and **right against post and tab, which are frame metal.** So: each wire at most 3.9 mm thick **including its second insulation** (four then make 15.6 of the 16.5 mm), no sharp edge or screw where they touch, clamped so they can't rub. A 3.9 mm wire with a sleeve on top wouldn't fit. In rose's `NARROW.md` since `fa61c58a`, with an M4 head 1.2 mm beside them (nominal). They can't move off the metal: both vents need their 3 mm. **At 3.9 mm only 0.1 mm of depth is left, so look for at most 3.6 mm** and leave the rest to the clamp's tolerance. Wire not chosen yet.
  - **kore's 5 V and blower cables 2 mm beside the left pair:** fine if tied down, without a plug there, and the capacitors' wires cross them at a right angle with 3 mm between.
- Both lead ends face each other in the middle and leave toward the board: 9 mm for the leads of both. To be checked in the drawing.
- Each has its own pair of wires. One open joint loses one capacitor, and the self-test finds it.
- **At most 60 nH from the board to each capacitor,** as a wide strip or tight pair. rose has about 30 mm of way: roughly 20 to 30 nH plus the capacitor's own (estimate).
- They carry about 11 A of ripple together for 0.2 s. Rubycon allows 2.4 A each for good.
- The board has four strings of 0.22 ohm and two ceramics against the ringing of these wires. The resistors belong there.

## Switches and short circuit

CSD19532Q5B, 100 V. While braking 5.5 W conduction plus up to 3.6 W switching at 30 kHz, 1.6 J in a fall. **Land: TI's own pattern,** drawn by nogn, checked against SLPS414B.

**Hard short of the resistor or its wires:** above about 43 A switch Y opens and stays open until the board is without voltage. That means until the pack is off, because nerv's precharge keeps the bus alive.

| Short | Current | Over after |
|---|---|---|
| **at the pads, X on as it really is** | **about 102 A,** X limits | 1.6 us |
| at the pads, choke down to 0.2 uH, X ignored | 312 A | 1.3 us |
| at the pads, choke down to 0.33 uH, X ignored | 234 A | 1.6 us |
| at the far end of 20 cm of wire | 124 A | 2.6 us |
| at the pads, without the choke, X ignored | 1,500 A | |

- **Y ends the short, alone. After a hard short X may be dead, also stuck on** (audit). Even without any limit from X, Y sees at most 312 A of its 400. After any short-circuit trip nerv doesn't arm until the whole self-test has passed, X alone included.
- **X takes less than Y: IR allows 140 A pulsed.** What follows is a bonus and not counted on. With 10 V on the gate it passes about 102 A at 50 V (112 with the highest Zener) and then has nearly the full bus across it: 6 to 7 mJ, chip about +15 K. That's IR's typical curve (fig. 3), the sheet gives no maximum. With 12 V it would be 140 A. multisim checks whether the falling drain pushes the gate higher for a moment.
- TI allows 400 A pulsed in Y. What flows is about 0.02 A2s and warms neither copper nor wires noticeably. The choke then returns about 8 mJ through D35/D38.
- **The demand on the choke stays,** although X limits as well: X's limit is only a typical curve. Without both, 1,500 A would flow, far over the 400 of Y. It must keep 0.2 uH at 310 A and be at most 6 mm high.
- **Proposal, not decided: an air-core coil of 220 nH.** Without a core nothing saturates, so no curve up to 310 A is needed. Calculated with 0.22 uH: 302 A at most without any limit from X, Y takes 400. **Coilcraft 2222SQ-221 in 2 % (2222SQ-221G), sheet 720 read 2026-12-23:**
  - **0.216 uH at least,** 0.209 in 5 %. The 2 % one leaves room for metal nearby. 5.94 mm high at most, 9.9 mm long, 11 mohm at most.
  - **The 5.7 A on the front page is the best of the series, this one has 5.0 A. That is +20 K for good, and Coilcraft says it is no absolute limit.** Up to 145 C in all. Pulse of 25 A for 0.23 s: 1.6 J into 0.55 g, **about +8 K** (calculated). 330 A for some microseconds: under 0.1 K. The sheet says nothing about pulses.
  - A channel stuck on at 25 A would heat it by about 30 K per second.
  - **"May not be used in medical or high risk applications without prior Coilcraft approval."** For Cam and the coordinator to decide before anything is ordered.
  - 2222SQ-271 isn't needed: 4.3 A, 2 mm longer.
  - **Open:** measured on the finished board.

  Estimated before the sheet, with 14 turns of 1 mm wire, 4.5 mm mean diameter:
  - **Heat:** +1.6 K in the longest fall. At 250 W for 5 s in one channel +6 K. The 5 A only count for longer than the rail lasts anyway
  - **Stray field on its axis at 25 A:** 1.1 mT at 10 mm, 0.14 at 20 mm, 0.04 at 30 mm, 0.01 at 50 mm (the earth's: 0.05). In a hard short 12 times that for about 1 us
  - **Short-circuit sensing:** a loop of 10 mm2 picks up 7.5 mV behind the filter at 10 mm, 2.2 at 15 mm, 0.9 at 20 mm. It trips at 79. So at least 15 mm away, axis not pointing at the shunt, sense wires as a tight pair. The light sensor's signal is a slow 2.85 V and isn't bothered by that
  - **Motor encoders:** at least 50 mm away. In rose's present place the shoulder motor's housing is only about 21 mm from the board's edge, so the coils belong in the rear right corner or need a shield. What field an RS motor's encoder takes isn't known
  - **Height:** 5.7 mm of the about 6.4 above a 1.6 mm board. **Shaking:** two solder joints aren't enough for a coil on its own, so glue it down along its length

   The bus peaks don't get worse with 0.2 to 0.25 uH (`peaks.ts`). With a shunt of 5 nH normal switching reaches 80 mV and could trip the short-circuit switch-off (79 at the lowest), so the shunt must then stay at 3 nH or less
- **Hard short and false trips simulated by multisim (2026-12-23, rose `1700a2b0`, values of `7ff6347f`, nothing measured):**
  - **Y stays under 400 A at a hard short at the pads, on two conditions.** 0.2 uH, 56 V, filter 10 % slow, trip at 86 mV. Worst with a LOW shunt inductance (0.5 nH): 254 A with 0.35 us of comparator delay, 309 with 0.6, 394 with 1.0. With 3 nH 155 and 213 A.
  - **Condition 1, the comparator's delay: at most 0.6 us from crossing the threshold, measured on every board** (audit; limits and steps in BENCH.md). **TI gives no maximum at all,** only typical figures (SNOSD50A, 12 V, by eye from fig. 39): 0.27 us at -40 C, 0.25 at 25 C and 0.25 at 125 C for a STEP of 100 mV over the threshold, about 0.6 at 20 mV. They hold at half the supply on the inputs, not near 0 V.
  - **In a short the voltage doesn't step, it climbs, so it really takes about 0.45 to 0.5 us** (brake, by hand from TI's curves, typical, hot and cold nearly the same). So 0.6 us is only 1.2 to 1.3 times the typical value, not twice. At 1.0 us Y reaches 394 A, which isn't a pass.
  - Extra margin, not counted: switch X passes only so much current. In multisim's runs with X as a transistor Y stays at 203 A at 0.35 and 0.6 us, but that rests on a typical curve.
  - **Condition 2, a layout rule: the coil current's whole return path** (Y's drain, both diodes, bus capacitors, back to the shunt) **at most 10 nH.** Y's voltage then reaches 89 V, 77 with 5 nH. With 20 nH it reaches 100 V and Y breaks down.
  - **False trips: none with up to 3 nH** (57 mV at the filter, trips from 79), also with the filter's capacitor 10 % low. **With 5 nH it trips by mistake** (80 to 88 mV). That channel is then off until the board has been without voltage. The BVR is under 3 nH, so with the tracks and what the coil couples in it must stay at 3 or little more.
  - **Slower filter? Searched by multisim (2026-12-23), decided by brake: C320 and C520 stay at 1.5 nF.** audit's rule was both at once: no false trip at 5 nH and Y at about 309 A at most. No value does that:

    | C320, C520 | Filter at most in normal use, 3 / 4 / 5 nH (trips from 79 mV) | Y in a hard short, 0.6 us | 1.0 us |
    |---|---|---|---|
    | **1.5 nF, stays** | 57 / 72 / **88 mV** | **309 A** | 394 A |
    | 1.8 nF | 53 / 62 / 75 mV | 324 A | 408 A |
    | 2.2 nF | 53 / 53 / 64 mV | 342 A | 425 A |
    | 2.7 nF | 53 / 53 / 54 mV | 363 A | 445 A |

    So shunt with tracks and pickup must measure 3 nH at most on the board. **Over 3 nH: the board isn't used, back to audit,** with 1.8 nF as the first candidate. A slower filter also makes the comparator itself a little slower, which these runs with a fixed delay don't show.
  - **Freewheel diodes in that short: NOT signed, the current is over their rating.** About 300 A at the peak in both, 210 A after 1 us, 130 after 3, 57 after 6, gone after about 13 us (multisim, rough). **onsemi's sheet (FSV20100V, Rev. 4, read 2026-12-23) allows 270 A once, without any pulse length and without a pulse curve.** audit wants 375 A or more with a pulse length, or to be asked first.
    - **Other diodes looked for, none fits cleanly.** Vishay VB60100C (D2PAK, 320 A at 8.3 ms per diode, two in one case in parallel): by hand 11 to 13 nH in the return path instead of 7, over the 10 allowed, and up to 1 mA of leakage per diode at 25 C. PANJIT STR60100CB: 210 A per diode.
    - **Proposed by brake, not decided: the next bigger air coil, Coilcraft 2222SQ-301G** (300 nH, 2 %, 12.3 mm long at most instead of 10.3, same height, 13.8 mohm). By hand, scaled to multisim's runs, coil at 294 nH: **Y about 240 A instead of 309 at 0.6 us, about 300 instead of 394 at 1.0 us, diodes about 230 A.** That's 15 % under onsemi's 270. Normal use hardly changes. With it 2.2 nF would pass at 5 nH too (Y about 270 A), but then the diodes carry about 250. multisim has to confirm.
    - **audit would accept the FSV20100V with 300 nH on paper (2026-12-23),** if multisim shows at most 240 A per diode (coil 2 % low, 0.6 us, 56 V, short at the pads). **After a real hard short the board is used up:** nobody puts it back into use after a passed self-test. A shorted diode must be found before Y switches for the first time: the check of the middle point has to move from step 4 to step 3 (Y alone).
    - **What changes with 300 nH, by hand:** the filter climbs 0.17 V/us instead of 0.21, so the comparator typically takes 0.48 to 0.50 us, and the test pulse in BENCH.md becomes 0.42 V. Inductance test: 3 nH are 1.0 %, the zero check 0.17 %. One diode open: about 0.45 mJ per switching into Y instead of 0.4. Coil in the longest fall: +8 to 9 K as before.
    - 100 V: with the bus at 94 V (nothing brakes) 47 V per diode, 94 if one is shorted. Holds, 6 V to spare.
    - Land: KiCad's TO-277A against onsemi's drawing (case 340BQ): cathode pad 4.8 x 4.72, at least 4.15 x 4.65 wanted, fine. Pins right. **The two anode pads are 1.40 wide, onsemi wants 1.45 at least:** to be widened to 1.45.
  - **Found on the way: hot diodes fool the self-test.** Their leakage (typical, fig. 4) is about 0.01 mA at 25 C and **0.35 mA at 75 C.** At rest only about 0.15 mA pull the resistor down. By hand its two ends then sit at 0.87 of the bus at 50 C, 0.95 at 60 and **at the bus from about 65 C on: that reads as "X stuck on".** The robot would sit down or not start, though nothing is broken. Safe side, but wrong. **"X stuck on" must still be found at every temperature (audit).**
    - **Proposed, not drawn:** a fixed load of 15k from the resistor's low end to ground, two 7.5k in series, per channel. By hand the ends then rest at 0.14 of the bus cold, 0.21 at 75 C and 0.55 at 100 C (typical leakage), and only X stuck on brings them to the bus. An open load shows at rest as today's 0.8. Price: 3.6 mA per channel all the time, 0.2 W, and a touch to ground through more than some 10 kohm is no longer seen.
  - Not modelled: the coil's field in the sense wires, heating of Y, the diodes' pulse rating at 300 A.
- **Older, simpler sum for normal switching:** with a shunt of 5 nH 71 mV arrive behind the filter, it trips at 79 to 86. The BVR now drawn is under 3 nH by its sheet, the tracks come on top. **To be measured on the bench before the first run.**
- The latch can only hold from about 8 to 9.5 V of supply up (D39), because TI promises the comparator's output from 3.3 V only.

## Self-test

nerv pulses `BRK_TEST` with the motors off, at most every 2 s. U20 can only pull a reference down through 3.3 nF, so every test pulse ends by itself after about 80 us, whatever U20 does. It costs 0.09 J at 50 V.

| Step | Must see | Otherwise |
|---|---|---|
| 1. At rest, all the time | both ends of the resistor at about 0.8 of the bus | plus end at the bus: **X stuck on.** Both at 0: ground touched or **Y stuck on.** Only the plus end at 0: resistor or wires open |
| 2. X alone | both ends rise to the bus, no current. **Still up 0.8 ms after the pulse, down after 4 ms** (hold: 1.3 to 2.8 ms, audit) | no rise: **X stuck off,** or R343 open. Down too early or too late: D310, C329 or R342 open or shorted |
| 3. Y alone | both ends fall to 0, only 0.6 mA | no fall: **Y stuck off** |
| 4. X and Y | current that fits 2.35 ohm at the bus voltage just read | half: **one of the two parallel resistors open** |
| In step 4 too | point between the freewheel diodes near half the bus, `LIVE` high | at 0 V or at the bus: one diode shorted. `LIVE` low: the cut-off is blind |
| Right after step 4 | drain back at the bus | jump of 0.3 to 0.45 V at U20's pin for about 2 us: **a freewheel diode is open** |
| 5. After step 4 | bus sags as it should | compare with the value stored at the first start: a capacitor or its wire open |
| 6. Cut-off | U20 fills C18, `BRK_CUT` goes low, nerv sees both latches stop | no arming |

**2.35 against 4.7 ohm is told apart with all tolerances added up,** +-10 %, resistor at -20 to +105 C: at least 0.65 mV per volt of bus against at most 0.53, both at 50 V and at 24 V. The converter's error is assumed (4 steps), because the firmware doesn't exist yet.

Any failed step marks that channel in `BRK_STAT`, and nerv doesn't arm.

| Signal | |
|---|---|
| `BRK_OK` | 10 kHz square, 0 to 2.85 V, while U20 runs. Goes on with one failed channel |
| `BRK_STAT` | 250 Hz, on-time: 20 % testing, 35 % both good, 50 % A failed, 65 % B failed, 58 % capacitors too cold or worn (*proposed*), 72 % a plug contact open, 80 % both failed or an open ground, 90 % resistor hot or waiting after a fall, **8 % ground touched: nerv switches the ports off (agreed: 5 to 12 %, twice in a row)** |
| X stuck on (agreed with nerv, 2026-12-22) | counts as a failed channel, 50 or 65 %: the robot finishes its step and sits. **Only if both ends of the resistor sit at the bus and `LIVE` is low. In any doubt U20 sends 8 %** |
| 90 % (agreed with nerv) | no new start. A running robot carries on. After 35 s nerv takes it for a hot resistor, finishes the step and sits. **So the wait must end after 30 s if the sensors read below 90 C** |
| `BRK_CUT` | J2 pin 5, open drain, low = stop both latches. Pulled up by nerv |

## What one failure does

| Failure | Effect | Found by |
|---|---|---|
| A switch, comparator, reference or divider stuck **on** | the second switch still decides. Nothing burns. Without it: 1,081 W without end | self-test |
| The same stuck **off** | one channel dead, the other holds 1,000 W | self-test |
| One of two parallel resistors open | that channel holds 585 to 715 W at 55 V | self-test, step 4 |
| Resistor or its wires shorted | switch Y opens, see above | next test: channel dead |
| One freewheel diode shorted | the second one still blocks | self-test, step 4 |
| **An electrolytic capacitor shorted** | shorts the brake bus. The motors can't push the voltage up then. Every limb port that's on switches off within microseconds above 39 to 50 A, the robot falls into its support, the head stays on. **No fuses, accepted by nerv on 2026-12-22:** one that opens unnoticed can cost every motor | at once. Before arming the bus doesn't come up |
| One capacitor or its wire open | higher peaks, table above | self-test, step 5 |
| Ceramic shorted | the second one in series takes the bus | not found |
| 12 V regulator shorted | 15 V Zener holds, the block goes on | not found |
| Monitor or its supply dead | braking goes on, `BRK_OK` stops, nerv doesn't arm | `BRK_OK` |
| **U20 gone wild on every pin** | test lines: at most 27 W per channel. Shutdown nets: 1M lets it reach 0.2 V there, off is certain from 2.0 V only | `BRK_STAT` |
| **A sensor wire touches the film** | signal wire: 100k and a diode, 3.8 V at U20 at most. Ground wire: 22k, 2.5 mA, at most 16 mW per sensor (audit). Only live during a fall. Plug: JST PH, 100 V from memory | **firmware rule:** a reading near full scale is a fault and never "cold". That channel counts as failed |
| **A resistor or its wire touches ground** | X ends it after 2 ms, see above | U20, at rest |
| **The plus wire behind X touches ground, or the film near its plus end** | at rest nothing. In a fall X shorts the bus through itself and dies, nerv's ports switch off. The motors can't push the voltage up then | U20, at rest: no arming |
| One freewheel diode open | 0.4 mJ per switching go into Y instead, 1.3 J in a fall at 15 kHz, 2.7 J at 30 kHz. TI allows 274 mJ in one pulse | self-test, after step 4 |
| **D311 or D511 open** | the gate of X gets more than the 20 V it takes and breaks: that channel is dead or X is stuck on. Y still decides | self-test, or at rest |
| Cut-off trips wrongly | **robot falls.** Needs one failed part: a stuck light, U21, Q1 or C18 open. **Accepted by nerv on 2026-12-22 for everything in the overhead support only.** For walking without it the coordinator decides | nerv, before arming |
| One of the two 10k in front of the light shorted | 5.4 mA through the light (50 allowed), 0.29 W in the other 10k, an 0805, for as long as the resistor is live. Fine for a fall (audit) | not found |
| Light broken through to its output (U37, U57) | from either pin at most 5.4 mA through 10k. Into the 2.85 V supply directly or through D5, D1 holds 3.0 V (15 mA allowed). `LIVE` stays high, `BRK_CUT` trips: **robot falls** | self-test |
| Light sensor slower than 60 us | less than 225 J pass, at 150 us only about 100 J | bench, before the first run |
| Test amplifiers' supply gone | both channels lose their test reading at once | self-test: both failed |
| Ground of J1 open | before arming 0.27 V across R16. While running, D2 and D3 carry the current through J2, **for one event.** S5BC: 100 A for 8.3 ms, 1.15 V at 5 A (Diodes DS16007) | U20, before arming |
| **Plus of J1 open while running** | the board lives on its capacitors, nothing brakes | **firmware rule:** bus and `BRK_S1`/`BRK_S2` more than 2 V apart for 50 ms while a port is on, then `BRK_OK` stops and `BRK_STAT` shows 80 % for as long as the capacitors last. nerv can then tell it from a dead monitor, where both stop |

### The brake plug: no single contact may end all braking (coordinator, 2026-12-22)

**This board's side is drawn in `brake.loon` (2026-12-23). audit read it at `7ff6347f`: no wiring fault found, three amplifiers are enough. No signature, the fuses' sheet is missing. nerv has drawn its second plug (`J21`), without a place yet.** Two plus and two ground contacts, four wires, one common bus. Each contact alone has to carry 19 A for a whole fall (0.23 s).

- **nerv's end: two XT30 as well, one plus and one ground each,** cable clip right beside each (nerv, 2026-12-22, planned, no place yet: on hold until the chest is decided). The locking Molex Mega-Fit 2x2 is out: mated it stands 16.8 mm high, nerv has 11. **XT30 have no latch,** so the clips have to hold them.
- **This board's end: two XT30PW-F side by side,** because only 8 mm of height are allowed. Each carries one plus and one ground. Amass's sheet for this socket (V1.2, read 2026-12-23): 500 V DC, 15 A rated, 30 A "momentary" **without a time**, 0.80 mohm, -20 to 120 C, 5.0 mm high, V0.
  - **One contact carrying a full stop still holds:** 21 A for 0.23 s is under the 30 A, and makes 0.35 W and 0.08 J in 0.80 mohm (calculated). How long 30 A may last is only on the sheet of the plug half (a minute).
  - **-10 C is inside its range, below -20 C is outside.** New capacitors may pass the start block at -20 C, so that block doesn't protect the plug. **No start below -10 C (audit, 2026-12-23):** the lowest NTC counts, a broken wire means no start.
- **Measuring resistors: Isabellenhuette BVR-I-R002-1.0 for all six (RS1, RS2, RS3, RS5, RS7, RS8), drawn 2026-12-23, audit agreed.** Sheet of 12-September-2024:
  - 2 mohm, 1 %, 50 ppm/K, 4 terminals, **under 3 nH,** 10.1 x 6.6 mm. At most 0.5 % after 2000 h with its inside up to 140 C, 1 % up to 170.
  - Replaces Vishay's WSK2512: 250 ppm/K, up to 5 nH, and each ageing test allows 1 % **plus 0.5 mohm,** 26 % of 2 mohm. With that an open ground 2 could have read 43.8 % and passed.
  - **Footprint from KiCad (`R_Shunt_Isabellenhuette_BVR4026`), checked by brake against the sheet's pad drawing: fits** (0.9, 0.8, 5.5, 10.6 and 7.3 mm). **Compared by audit pad by pad: right (`FOOTPRINTS.md`).** It also fits turned by 180 degrees and then reads its own solder joints: mark on the silkscreen, and a look at all six before the first power.
  - **Six of them take about 330 mm2 more board** than before. If that doesn't fit: Bourns CSS2H-2512K-2L00F for RS1, RS2, RS7, RS8 only (1 % after 2000 h, 0.5 % from soldering, 75 ppm/K, two terminals, under 5 nH).
  - **Pulses:** a whole stop through one contact makes 0.2 J in 0.23 s. The sheet's curves allow about 3 J there for 3 mohm and more for smaller values, repeated for good (read by eye, 2 mohm has no curve of its own). A hard short makes under 1 mJ.
  - Its height isn't in the sheet, **4 mm assumed** until one is measured. Price and stock not looked up.
  - **Measured on the finished board and stored (audit, 2026-12-23):** at two currents, so the zero drops out, at least 10 A, through the board's own amplifiers and converter. Before the first run, after the first 10 hours with motors, then at every service. Stored like the bus calibration with board number, date and checksum, missing or wrong: no start. U20 corrects with the stored values. Steps in `BENCH.md`.
  - **Replaced at more than 3 % from the first value (audit).** With 0.3 of temperature and 0.5 of calibration that's 3.8 % in all, counted as 4. Longer intervals can be proposed once there are measurements.
  - RS8 has no amplifier. In the same run its voltage is measured with a voltmeter at its own small pads.
- **Not one plug per channel:** with one open, the other channel has only two capacitors, up to 57.3 V in an older, simpler sum.

**How an open contact is found: a 2 mohm resistor in series with each of the four, and an amplifier on three.** What goes in through the two plus contacts comes out through the two grounds, so ground 2 is plus 1 + plus 2 - ground 1.

| | Measuring resistors (chosen) | A transistor per contact |
|---|---|---|
| Finds an open contact | before every start | about once a second |
| Finds a bad contact | yes, the two currents of a pair differ | only from some tens of ohms up |
| Costs margin to 57 V | 0.08 V with one contact open, half with both good | up to 0.8 V if a gate supply fails, on each side |
| Own faults that end braking | none: an open resistor is one open contact, and is found | shorted or open transistors hide faults |
| Parts | 4 resistors, 3 amplifiers | 4 transistors, 2 floating gate supplies, switched load |

- **Test before the start, motors off but nerv's ports on: both channels pulse together for 80 us** (changed 2026-12-23). That pulls the bus down by about 1.7 V, and the pack refills it through the contacts: 9 to 19 A at the top, 7 to 14 A while reading (`contacts.ts`, pack and wires 50 to 130 mohm assumed). **The 9 to 15 A given before were too high for one channel:** they left out nerv's port diodes. With one channel it's only 4 to 9 A at the top.
- **While walking nothing is measured, and that's enough (audit, 2026-12-23), because one contact alone carries a whole stop.** 21 A for 0.23 s, calculated in `contacts.ts`: 0.9 W and 0.2 J in its 2 mohm (rated 1 W lasting), a 2 mm2 wire gets 0.1 K warmer, a contact of 10 mohm turns 1 J into heat. Amass allows 30 A for a minute, 15 A for good (sheet of the plug half, the socket's is missing). So ending braking takes two failed contacts, the second within the same run.
- `BRK_STAT` 72 % (nerv's choice): one contact open, no start. Only comes after a plug test, never while running. A failed channel goes first and sends its own value.
- **When (nerv):** after the start code and 5 s of beeps the ports come on, then this test, then the motors. If it fails, all ports go off. The rest of the self-test runs earlier with the ports off.
- **How U20 tells the two tests apart (agreed with nerv, 2026-12-22, not written yet):** by the length of the pulse on `BRK_TEST`, about 10 ms for the self-test, about 50 ms for the plug test, at least 2 s apart. nerv enables the motors only after it has seen 20 % and then a fresh 35 % following the long pulse.
  - U20 measures the length first, so the test starts when the line goes low again. *Proposed limits:* 5 to 20 ms = self-test, 35 to 70 ms = plug test.
  - **High for more than 100 ms = stuck line (nerv's rule):** no test and no 35 %. U20 sends 20 % for as long as it lasts, and after it until a valid test has passed. Failed channel, 72, 8 and 90 % go first.
  - Any other length: no test, and no 35 % until a valid test has passed.

**As drawn (2026-12-23, calculated in `contacts.ts`, nothing measured):**

| | |
|---|---|
| Plus contacts | RS1 (J1) and RS2 (J12), INA290A2 x 50: inputs work up to 120 V, take 122 (TI SBOS961C). The bus reaches 93.6 at most |
| Ground contacts | RS7 (J1) with INA180A2 x 50. RS8 (J12) without an amplifier, it only keeps the two sharing evenly |
| 19 A in one contact | 1.9 V of the amplifiers' 3.0 |
| U20 | now STM32C031**C**6T6, 48 pins, same chip and same 7 x 7 mm body. The 32-pin one had no measuring input left. This one had three, that's why three amplifiers. **None is left now.** Pins from KiCad's symbol, not from ST's sheet |
| Supply | **its own 3.0 V** (D101 behind 2x 8.2k), never +2V85. U20 switches it on (Q2, Q3) for the plug test only. **Off while nerv precharges:** through nerv's 2.35k it would leave the bus about 8 V lower, and the ports would then switch on into that gap |
| To U20 | 47k, 330 pF (16 us), a diode into the clamped 2.85 V |

- **An amplifier that shorts:** puts the bus on its own supply and all three can die. At most 6 mA get through the three 47k. Together with a light shorted to its output (5.4 mA) that's 11.4, D1 takes 15 (audit): U20 and U21 live, braking doesn't notice. The plug test fails, no start.
- **It matters (audit agrees they belong there): F11, F12, F21, F22, a small fuse in front of each plus input.** Without them a shorted amplifier lies across the bus with nothing to limit it. TI allows at most 10 ohm there, so a resistor can't do it. Needed: 1206, about 125 mA, at most 10 ohm cold with tolerance, at least 100 V DC, and it has to break the current the bus pushes through its **lowest** cold resistance (1 ohm: 94 A). **Sheet read 2026-12-23, Littelfuse 0466.125NRHF:** 125 V, breaks 50 A at 125 V DC, 3.925 ohm nominal at 25 C, -55 to 90 C.
  - At 56.1 V 14 A flow, at 93.6 V 24 A. About 29 A at -20 C (estimated, copper's temperature behaviour). To pass 50 A at 93.6 V it would have to be under 1.9 ohm, half the nominal.
  - **The sheet gives no lowest or highest resistance.** **So each one is measured (audit): 2.5 to 6 ohm at room temperature, with at most 10 mA, before fitting and again on the board after soldering.** 2.5 ohm is about 2.1 at -20 C, so 45 A at 93.6 V. **With that audit's yes on paper for F11 to F22, U22 and U23 (2026-12-23).** audit has read the sheet itself and signed U22 and U23 on paper, as long as every fuse measures that.
  - Blown it still has only "over 10,000 ohm": up to 5.6 mA at 56 V, 0.3 W. The plug test fails then, no start.
- One fuse open: that contact reads wrong, no start.
- **Why not fewer amplifiers:** four unknown currents, one rule (in = out), so three have to be measured. With only plus 1 and ground 1, a plug 2 that isn't plugged in at all looks like two good contacts at a higher current. Telling those apart would hang on how well the total is known, and that depends on the pack (7 to 14 A).
- **Firmware rules for the plug test (audit's conditions, numbers from brake):**
  - Supply on at least 5 ms before the pulse, off after it.
  - **First reading 110 us after the pulse began, then every 10 us: plus 1, plus 2, ground 1, ground 1, plus 2, plus 1.** Averaged per contact, so the falling current (0.02 to 0.1 A per us) cancels out.
  - **Total (plus 1 + plus 2) at least 6 A,** otherwise the test failed: no start.
  - The total has to fit the bus's drop, so the same fault on both contacts of a pair shows.
  - **Each amplifier's zero is read right before the pulse. Above 30 mV at its output: failed (25 is the healthy limit, the converter adds a step or two, audit). It isn't subtracted:** an amplifier can't go below its lowest output (up to 25 mV, TI), so a negative error looks like zero, and subtracting makes a good contact look worse.
  - Whether U20 catches this cleanly: bench.

**audit's reading (2026-12-22): no single contact and no single part on this board ends braking. One thing still could: a single 2x2 plug at nerv.** If its latch breaks or it isn't pushed in fully, all four contacts can go together, also after a good test. Help: a latch that is visibly closed, the cable fixed close to the plug, a pull test at assembly. Two separate plugs would solve it. **Decided (coordinator, 2026-12-22): both XT30 at nerv from the first build on, in the overhead support too. nerv doesn't start if either is missing or open.** Each cable has its own clip, so one loose clip can't free both plugs. The shaking test in the support checks the clips.

**Can a brake plug be swapped with another 48 V plug? (read from the circuits and parts lists 2026-12-22, not tried with real plugs)** The sockets on both boards are female, so a brake cable is male at both ends. nerv's limb ports and the RobStride motors are male, so limb cables are female at both ends.

| Swap | What happens |
|---|---|
| The two brake plugs with each other | nothing: same bus, same contacts |
| Brake cable into a limb port or a motor | doesn't fit, both male |
| Limb cable into a brake socket | doesn't fit, both female |
| Brake cable into the **loose end of a limb cable** | **may fit** (Amass: the 2+2 type fits other XT30). + meets + if both cables are wired right. The motor on it gets the brake bus but no CAN, or the brake board hangs on a limb port. Either way a motor is missing on CAN or a brake contact is open: **no start** |
| Battery, neck, waist | doesn't fit: XT90 and Molex Nano-Fit |

- **This needs nerv to enable no motor until every motor on its list has answered.** Asked nerv to write it down.
- **A brake cable pulled at one end has live pins at the other:** from this board's capacitors, or from nerv's precharge (2.35k) whenever the pack is plugged in. So only with the pack unplugged and the bus below 5 V. Turning the sockets round would be worse: the brake cable would then fit limb ports and motors.

**What the test has to do as well (audit):**
- compare plus 1 + plus 2 with what the bus's rise calls for, so equal faults on both contacts of a pair show. This replaces plus against ground (audit)
- each amplifier: zero before the pulse, a signal during it, zero again after it
- four wires of the same length and size

**Limit between good and bad: 35 % of the pair's current.** All fixed errors at their limit, wires 10 % apart, up to 0.3 mV from the fuses' resistance, falling current (`contacts.ts`):

| | plus 1, plus 2 | ground 1 | ground 2 (from the others) | audit wants |
|---|---|---|---|---|
| Good contact shows at least, both channels pulsing | 44.3 % | 44.1 % | **41.3 %** | at least 36 |
| Good / open at the end of the allowed ageing (4 % in all) | 43.0 / 4.0 % | 41.9 / 1.8 % | 38.0 / 12.9 % | |
| Open contact shows at most | 3.9 % | 1.8 % | 8.2 % | below 25 |
| Good / open at 6 A steady | 43.9 / 5.1 % | 42.5 / 2.2 % | 40.8 / 10.9 % | |

With one channel only, ground 2 would fall to 37 to 41 %. That's why both pulse. **Assumed, the bench decides:** pack and wires 50 to 130 mohm, four port diodes, 2 steps of the converter after averaging. The motors' own capacitors are left out. They can feed the refill too, which changes the total (the 6 A and the comparison with the bus's drop), not the shares. **Passed by audit on paper at `a61fafef`, with 1 % for the measuring resistors. The new ones count with 1.3 %. A good contact has to show at least 36 % (audit, 2026-12-23), so that ageing fits.** The plug test runs only after all four limb ports are on, the bus has filled up and the ramp of 2 to 4 ms is over (agreed with nerv).

**`Q3` stuck on isn't noticed by this board (audit), nerv blocks the start then** (nerv `9fa56d11`, 2026-12-23, by hand, nothing simulated). The board's own 2.7 mA cost 6 to 7 V behind nerv's 2.35k, `Q3` stuck on makes it about 14. nerv now measures the brake bus: **no port comes on more than 9 V below the pack** (nerv `7106946e`; accepted by audit). The ports also rise slower, so filling this board's capacitors takes 6 to 8 A instead of about 65.
- **The self-test's pulses come on top (brake, by hand):** 0.85 V per channel and pulse, 1.7 V for both together, refilled only through 2.35k (4.4 s time constant). Three single pulses and one double right after each other: up to 11 V below the pack, about 3 to 5 s until it's under 9 again. From empty about 15 s. **So nerv waits and asks again instead of reporting a fault, for up to 20 s. After that it's a fault and there's no start (audit, 2026-12-23).** With `Q3` stuck on it never gets there. **The ports will rise faster (nerv, 2026-12-23):** the limb transistor isn't chosen, the first candidate failed. Expect about 20 A for about 1 ms into this bus at a 9 V gap, not 8. nerv sends rise time, current and voltage drop before drawing it, then the plug test's numbers get checked again. *nerv is also looking at charging everything slowly first, now planned with 1 A per port, so this bus is full after about 20 ms (audit hasn't agreed). The 9 V check has to come before that: it would hide a stuck `Q3`, which only draws a few mA.* **The ports really must stay off then (nerv, by hand, read from TI's curve by eye, multisim will run it):** the port's transistor stands a gap of 9 V, 14 V not. **Only about 2 V are left to the limit: tell nerv before the 2.7 mA or the pulses grow.**

**One ground contact open:** 19 A through the other one put 0.15 V between the two boards' grounds. D2 and D3 are silicon and carry next to nothing at that voltage, also hot (estimate, the sheet has no value that low), R16 lets 1.5 mA through.

### Single failures that can drop the robot, or end all braking

For Cam's decision about free walking. Each one is a single part or contact.

| One failed part | What happens |
|---|---|
| Light sensor U37 or U57 stuck on, D5 shorted, U21 or Q1 stuck, C18, R23 or R21 open, C19 or R22 shorted, or `BRK_CUT` touching ground | the cut-off trips wrongly, some at once, some at the next braking: **motors off, robot falls** |
| U20 sends the "ground touched" code (8 %) twice without reason | nerv switches the ports off: **robot falls** |
| One electrolytic capacitor or its wires shorted | brake bus shorted, ports off: **robot falls** |
| Plus wire behind X, or the film near its plus end, touches ground during a fall | X dies, ports off. The robot is already falling |
| Plus of J1 opens | **no braking at all.** Noticed after 50 ms, only once the firmware exists. To be designed out, see above. Until then a **remaining risk:** nerv reacts after about 70 ms and sits down slowly. At 1 rad/s all body motors together return at most 11 W. **Corrected 2026-12-22: the head takes none of that.** It hangs on `VIN_F`, the pack's side of nerv's ideal diode Q1, which blocks braking energy. Only nerv's own 5 W or so are left (idle motors don't count). **So at most 0.25 rad/s, with the head on or off** (at most 0.7 W with any torque, audit counts more carefully with 2.75 W), **accepted by audit 2026-12-22 for a slow, undisturbed sit,** see "Brake gone and a stumble". The earlier "54 W are enough" was wrong. A stumble or fall in those seconds isn't covered |
| Ground of J1 opens | braking goes on through D2 and D3, for one event |
| U20, U1 or D1 dead while walking | braking goes on, `BRK_OK` stops. nerv (planned, not programmed): limbs stay on, finish the step, no joint above 0.25 rad/s (nerv can't be sure that the brake still works, was 1 rad/s), sit, then off. No new start until a person has checked, also if the signals come back (audit) |

A dead decider, switch, choke or resistor costs one channel only, the other holds 1,000 W.

**Firmware rule:** after the test of the cut-off U20 must make `CUT_T` an input. Driven low with D4 shorted it would hold C18 empty and blind the cut-off, and the self-test would still pass.

**Never plug J1 in while nerv is live.** nerv's J17 is live as soon as the pack is connected, even with every port off. So: pack unplugged **and** brake bus measured below 5 V. With the bus arriving at once, the deciders say "on" for about 1.5 ms with only 3.3 to 4.7 V on the gates (audit). The empty capacitors would also short nerv's bus. With nerv's precharge neither happens.

## Open questions and what brake recommends (work goes on since 2026-12-23)

| Open | Recommendation | Who |
|---|---|---|
| 10 V limit for the brake bus before a port comes on, wait up to 20 s | accepted by audit on paper, heat of the port at that gap isn't checked | nerv |
| Double plug: the four small fuses | decide with the maker's sheet. No layout without it | brake, audit |
| Double plug: nerv's side | `J21` drawn like `J17` (`9fa56d11`), place once the chest is fixed. Four wires of the same length and size | nerv |
| Start block at 0.165 ohm per capacitor: **part of the protection (audit, 2026-12-23)** | no run with motors before the firmware has it and it was tested with added resistors (BENCH.md). No program path skips it. A measurement that fails or makes no sense also means no start | brake |
| Coil 2222SQ-221G | sheet read, fits. Coilcraft wants to approve "high risk" uses | Cam, coordinator |
| Load box: open ratings, two fuses, 10 A diode | only once Cam agrees to the build | brake, audit |
| multisim's cases not run yet: **a short at the pads with 220 nH first** (the coil alone has to keep it under 400 A), nothing brakes at all, false trips, **one capacitor open and one hidden bad one** | needed before anyone signs | multisim |

## After multisim's run: what is drawn and what is still open

**multisim's search at 1,000 W is in (2026-12-22, predicted, 250 sets of tolerances per case, `9d20d95f`).** Highest voltage at nerv's port, one of four capacitors open, the others old, -10 C:

| | port | with nerv's 20 uF open too | motor |
|---|---|---|---|
| Before the changes | 56.53 V | **57.30 V, over 57** | 56.9 / 58.3 V |
| **With all changes and capacitors under the start limit** | **55.96 V** | 56.11 V | 56.2 / 57.2 V |

**The lower capacitor resistance does it, not the 0.15 ohm or the coil:** without it the changed board gives the same 56.53 V. So the start block at 0.165 ohm per capacitor (58 %) is part of the protection, and it only exists once the firmware does. 250 sets don't prove the worst case, so our own higher figures stay (56.1 and 56.5 V). Not run yet: nothing brakes at all, a short at the pads, false trips.

**Drawn in `brake.loon` on 2026-12-22 and passed by audit on 2026-12-23 at `f57512ae`: every row except the brake plug, which followed on 2026-12-23 (see "The brake plug").** Up to then only these connections differed from before: A_OCL and B_OCL with two resistors more each, U20's `LIVE` input behind R26.

| Change | Why |
|---|---|
| **R324, R524: two 150k in series (R324 + R348, R524 + R548). R325, R525: two 200k in parallel (R325, R349, R525, R549)** | found by audit: with 300k shorted or 100k open the shutdown pin of Y's comparator gets 12 V once the short-circuit latch trips, it takes 5.5. U20 gets the same 12 V through 1M. Hidden until a hard short, so it takes two faults. With the change one failed resistor gives 4.96 V at most, 3.0 V in normal use. **U20 must read A_OCM and B_OCM as plain inputs without pull resistors,** never with its converter (4 V at most then) |
| **47k between `LIVE` and U20's pin (R26)** | audit: that pin failing low blinds the cut-off at once. With 47k it can't. Failing high it only lifts `LIVE` to 0.5 V, the cut-off trips from 1.58 V on: one single failure less that drops the robot |
| R91 to R94: 0.15 instead of 0.22 ohm | margin to 57 V |
| Air coil instead of the powder core: L3, L5 = Coilcraft 2222SQ-221G, sheet read | conditions below |
| **Two plus and two ground contacts, each with its own 2 mohm, three amplifiers (2026-12-23).** See "The brake plug". Every other connection of the board stays the same, checked net by net, only U20 has the bigger package. **nerv's second plug has no place yet and the fuses' sheet is missing, so nobody signs this yet** | one open contact ends all braking |
| Comment at D39, D59 | the latch holds from about 9 to 9.5 V of supply up, not 6 (audit) |

**Air coil, audit's conditions:** at least 0.2 uH as built, one measured on the finished board. No copper under it on any layer, distance to the metal plate. The 3 nH of the shunt include what the coil couples into the sense wires: 1 nH adds about 15 mV, and with the wrong direction it delays the trip. About 330 A at 0.2 uH, the switch's 400 A are reached near 0.17 uH. **Distances count from the coil's centre,** and the fields of both coils add up at each shunt. **Metal above and below takes little** (`plate.ts`): with rose's 10 mm aluminium neck plate 2.5 mm above the board's 8 mm and the battery's case 3 mm below it about 1 %, with a plate 1 mm above the coil about 2 %, with copper right under the coil up to 5 %. So no copper under it, and 1 mm of air above is enough. With 5 % part tolerance (assumed) and 3 % for metal, 220 nH leave about 203. To be measured with everything mounted. A 270 nH type of the same series would leave more room (about 280 A calculated), if its height fits. Peaks with 0.2 to 0.25 uH are no higher (56.5 V with one capacitor open, 56.7 V new).

**Steel above and below the coils (rose, 2026-12-22: motor backs 1.5 mm above the board's 8 mm, hart's steel sheet below at an open distance), calculated in `plate.ts`, not measured:** steel conducts and is magnetic, so both limits were calculated. Real steel lies between them, whatever the motor housing is made of.

- Sheet 1 mm below the board: **2.2 % less to 1.5 % more inductance.** 3 mm: 1.6 % less to 1.2 % more. 10 mm: about 1 % either way. The 3 % kept for metal still cover it, so the 203 nH stay.
- Stray field at the shunt, 15 mm away: at most 1.5 times as strong as without metal, about 3 mV per coil. It trips at 79.
- Stray field at 50 mm: at most about 5 times, roughly 0.05 mT at 25 A, as much as the earth's. The 50 mm to every encoder stay, and more is better.
- **kore's power module in an aluminium tray over the rear edge (rose, 2026-12-22, x -42 to -25, y -33 to 28):** 4.5 mm above the board's 8 mm height. Minus a 0.5 mm insulating sheet and 2.0 mm of tolerance (rose's worst case), 2.0 mm are left. **Enough:** the coils need 1 mm of air and lose about 1 % even at 2.5 mm. The 8 mm already are 1.6 mm of board plus 6.4 of parts, so nothing more is hidden in there. Conditions, all with rose: aluminium only, no steel within 10 mm of a coil, sheet fixed to the underside and good for 94 V and the heat, tray hangs from frame metal and can't sag. It's joined to the frame only, nerv watches the frame. **Heat (kore):** its underside gets to 65 to 70 C in 55 C air, and in a fault its fuses only open at 89 to 95 C. **So the sheet and every part under it have to take 105 C for a while.** U20 (STM32C031C6**T6**, 85 C) and the LM4050A**I** references (85 C) must not sit there, or get their 105 or 125 C versions. Connectors only with a sheet that says 105 C. *(Ratings by the type codes, from memory, to be read before the layout.)* **The module** (Traco THR 10-4811WI, 50.8 x 25.4 x 11 mm, flat in the tray, lower face at z 248 to 250, kore): has ferrite inside, place unknown, so all of it counts as magnetic. It covers 7.7 mm of the board (x -42 to -34.3), confirmed by kore. Its face is 8 to 10 mm above the coils' tops, 6 with all tolerances. **Fine: the 10 mm rule is for steel beside a coil. Above it even an endless magnetic plate at that distance changes the coils by well under 1 %.** Their field at the module: 2 to 3 mT at 25 A in both, 20 to 36 mT for about 1 us in a hard short, without counting the tray as a shield. Ferrite saturates at a few hundred. Estimated, not measured. It also counts as a source: shunts and sense wires at least 15 mm from it.
- Assumed: endless flat plates, nothing closer than 1 mm to the board. A steel screw, clip or edge right beside a coil isn't covered: keep those 10 mm away (a guess).

**Self-test, step 6, after it (audit):** U20 pulls `CUT_T` low for about 1 us, makes it an input without pull resistors and reads it within a few microseconds. High means D4 is shorted: no arming. Read time to be confirmed on the bench, hot too.

## Can the 94 V be ended at the source? (brake and nerv, for the coordinator, 2026-12-22)

**Joint answer, nerv agreed (`420afb4a`).** By hand from nerv's circuit. Nothing simulated, nothing measured.

**Short answer: with today's parts no. The bus behind nerv's `Q1` can't be held below 60 V once this board is gone. But the pack's side of `Q1` never sees it, so the panel and the head don't have to be built for it.** That rests on `Q1` being whole, and nothing checks that today. A test at every start is a requirement (coordinator), and until then `Q1` is measured by hand before every test with power.

**1. Which net sees what: [`electronics/BUS_VOLTAGE.md`](../BUS_VOLTAGE.md), the only place for it** (rule by the coordinator, 2026-12-22). This board hangs on the motor side.

**2. 94 V ISN'T A GUARANTEED CEILING. It only holds while nerv's clamp diodes live, and a fall destroys them.** After that the ceiling is unknown. Every "takes 94 V" on this page rests on that.

- `F1` (72 V) is fine where it is. `F3` (63 V) isn't: nerv swaps it for a 125 V type. It should stay on `VIN`, so that nerv keeps running for a moment when the pack goes.

**3. What could end it:**

| | Below 60 V and held? | Known end? |
|---|---|---|
| Clamp diodes | no, they start at 64 V | no, 25 or more for one fall |
| Thyristor that shorts the bus | no, it can only trip above about 70 V | yes, about 70 V plus its delay. Robot limp |
| **Third brake channel inside nerv** | **about 60 V, the only way.** 2.35 ohm takes 1.5 kW at 60 V, as much as the worst fall in the model | yes, as long as it works. It needs its own test at every start |
| Drives switch themselves off at 60 V | no, a short peak above it: 61 to 82 V, a guess | yes, if the bench shows it. All joints limp |

The third channel isn't free: about 6 cm2 and a resistor's heat, both decided: nerv is 90 x 110 mm now and keeps the 6 cm2 free (coordinator, 2026-12-22). It has to sit between this board's 56.1 V peak and 60 V, and react within about 4 us at 1000 W with only nerv's 25 uF, 18 us with the four planned port capacitors. Not designed.

**4. Does the bench test at 60 V settle it? It decides whether the third channel is needed, but it doesn't remove the bus side's rating.** Steps and limits for each motor type: [`BENCH.md`](BENCH.md#test-2-what-does-the-drive-do-at-60-v). All types pass: a peak of known height and length. **One fails: it isn't allowed in the robot with a single channel** (audit, 2026-12-23, replaces "the third channel gets built").

**So:** kore draws version C on `VIN_F` (nerv agreed) and doesn't wait for the bench. The bus side stays "64 to 94 V, no guaranteed end" until the bench has spoken. **No run outside the support before that.**

## Brake gone and a stumble: last resort (for the coordinator, 2026-12-22)

**Decided (coordinator, 2026-12-22): way 1 is the plan, way 4 only the fallback.** nerv agreed on 2026-12-22, nothing is programmed. Calculated (`selfbrake.ts`, motor data from rose's `regen.ts`), nothing measured.

**What the motors do at 60 V.** The manuals only say that they report overvoltage at 60 V. What the bridge does then isn't stated (nerv). If it switches off, a motor returns nothing below its no-load speed (33 to 50 rad/s), so the bus stops rising. **nerv's 64 to 94 V are the range in which its clamp diodes hold (SMBJ58A), so they need energy that still comes.** Two sources: the time until the drives react (at 1000 W 60 V are reached after about 0.5 ms with this board's capacitors, after less than 0.1 ms with both plugs open), and what the windings still hold. With 0.05 to 0.2 J (guess) that gives 61 to 62 V with this board connected, 66 to 82 V without. So a short spike, not a lasting state, **if the drives really switch off.** The price: all joints go limp at once and the robot falls.

| Way | Costs | Saves |
|---|---|---|
| **1. Motors burn it themselves** (recommended) | firmware only, one bench test per motor type | the electronics, and the joints don't go limp: the robot sinks slowly. **It can still tip over,** damping doesn't balance |
| 2. Clamp that sacrifices itself | about 170 J in the worst event, one 5 kW diode takes roughly 5 to 7 J: 25 or more | nothing practical |
| 3. Thyristor that shorts the bus above about 70 V | about 8 parts and 2 cm2 at nerv (estimate) | nerv's parts, not the robot: it goes limp. A false trip makes it fall. Can't sit below 60 V, 56.1 V is too close |
| 4. Third small brake channel at nerv, before the plugs | resistor, switch, own comparator and supply, about 6 cm2 and heat (estimate). Has to switch between 57 and 60 V | also a stumble with both plugs open. The only way that leaves the robot its full control, so it can still catch itself |

**How way 1 works:** a braking motor returns torque x speed minus the loss in its winding. From a certain damping on the winding burns everything: **1.1 N.m.s/rad for RS00, 2.0 for RS02, 3.8 for RS06.** That holds up to 8.5 rad/s (RS02), 9.4 (RS06), 12.9 (RS00) at full peak torque. nerv limits joints to 7.6. With the worst possible torque instead, the same joints would return 655 W.

- **It has to be active before the second fault.** After 0.5 ms no command is in time. So: from the first fault noticed until the robot sits, nerv keeps **normal position control and adds damping on top,** at least these values in every joint. Never damping alone, see below. They already count with a cold winding (10 % less resistance).
- **Not much more than 1.2 times that at higher speeds:** the motors then draw from the pack. At 1.2 times, all joints at once: about 160 to 290 W at 3 rad/s, 0.9 to 1.7 kW at 7.6 (the breaker allows about 1.4 kW). nerv's planned values (up to 12) are far above and could draw about 1.9 kW at 3 rad/s, over the breaker's limit.
- **Limits:** torque limits must not be lowered (at half the peak torque power comes back from 4.2 rad/s on). A fall can push joints to 13 rad/s, then up to about 1.5 kW come back in spite of it. Winding resistances are partly calculated, not from the maker.
- **The motors' own power-off damping** (`damper`, on by default) is said to work when an unpowered motor is turned fast. Whether it works after an overvoltage fault with power still on isn't known. Bench.

**Is every single fault noticed at once (coordinator's condition)? Not yet:**

| Single fault | Noticed today, on paper |
|---|---|
| Monitor U20 dead | after 20 ms |
| X stuck on, Y stuck on, resistor open, touch to ground | all the time |
| **X or Y stuck off (channel dead)** | only at the self-test before the start. At a real braking once the firmware compares both channels |
| **One plug contact open** | only at the test before the start |

So two of them can stay hidden while walking. **Test pulses while standing with the motors on: yes in principle (coordinator),** with these bounds:

- Only in the support until the board has been measured there.
- A pulse right before each walk starts. Failed or missing: no walk, sit down.
- A stated longest time a fault can stay hidden. **5 minutes, accepted by audit,** a choice, not calculated. nerv agreed and starts ending a walk at 4.5 minutes. Each pulse has to show both channels and each plug contact by itself. It finds an open contact, not a bad one. So a pulse at least every 5 minutes while standing, and a walk ends after 5 minutes at the latest: stand, pulse, walk on. A real braking counts for the two channels only, the contacts need the pulse (their amplifiers are off otherwise).

**audit's conditions for no extra hardware (2026-12-22):**

- 1 rad/s is out. The 0.25 rad/s were replaced by the rule below.
- nerv's own load on `VIN` measured at its lowest, and at least twice what comes back. The ceiling at 0.25 rad/s is 0.7 W (audit agrees, the 2.75 W are off).
- multisim runs a push and a fall with this board dead: energy into the clamps on `VBUS48`, and does one fail short? **I expect the fall to fail:** up to 170 J, and an SMBJ58A is rated for about 0.6 J in 1 ms. It only works out if the drives switch off at 60 V. If not, audit wants something in hardware (way 4).
- Everything on `VBUS48` and `VIN` takes 94 V lasting. nerv replaces `F3`; `F4` moves to `VIN_F` if nerv agrees, see "Can the 94 V be ended at the source?".
- Both separate plugs in the first version. With today's single plug audit doesn't accept it.
- Bench, in the support: this board unplugged, sit at 0.25 rad/s, highest voltage on `VBUS48` recorded.

**The rule for sitting without a brake (direction from the coordinator, accepted on paper by audit, 2026-12-22; audit signs the sit only with rose's numbers and the bench):** at every point of the sit

1. **the bus stays below 57 V** (accepted by audit, the same limit as at nerv's ports, 3 V below the drives' overvoltage). It covers the sit with small pushes only, not a real push or a fall. The clamp diodes only start at 64 V, so they stay idle and inside their rating.
2. **every motor stays inside what its maker allows, from a warm start** after a long walk, not from cold. That goes for **every window of the sit, 1, 11, 15 and 200 s,** not only the mean over 14 s (audit). Hips and ankles too.
3. **nerv ends a walk while the motors still have enough left for the slow sit** (audit, coordinator). Without that the warm start is only an assumption. nerv decides that itself, never the head.

**The number for nerv: heat reserve left, per leg motor, in percent** = (limit - now) / (limit - 25 C), from the winding's temperature. The motor with the least counts.

- What the slow sit needs = its root mean square torque squared x its length x 0.29 / 1,260 J for the RS06. Example: 12 N.m over 14 s needs 47 %.
- **End the walk at that value plus 10 points** (accepted by the coordinator, here 57 %). No new walk below it either. Final value after rose's runs, own values for RS02 and RS00.
- A missing or implausible temperature counts as 0 %.
- **Which temperature: not settled, and the whole rule hangs on it** (lymb, from RobStride's English manuals 260713). The normal answer carries only a "current temperature"; winding or board, measured or calculated isn't stated there. In the chapter on another protocol the same value is called winding temperature. Separately readable: `motorTemp` 0x3006 (the motor's own sensor, its place not stated), `mcuTemp` 0x3005, `boardTemp` 0x301F.
  - **Two cut-offs:** one calculated per phase from current and sensor (winding limit 145 C; that it trips exactly there isn't stated), one from the sensor: RS00 145 C, RS02 135 C, RS06 135 or 145 C, its manual contradicts itself, so 135.
  - The winding is class B, 130 C, **so the limit here is 120 C** (as in lymb's `MINI-POWER.md`).
  - Standing still, one phase gets 1.414 times the heat. The sensor probably lags behind it in a short overload (lymb's conclusion). **If the bench shows a long lag, this rule doesn't work as written and needs another trigger** (coordinator), for example torque squared added up over time by nerv.

**Does any of this need the head's computer? (coordinator, 2026-12-22)**

| Step | Who decides | Works with a dark head |
|---|---|---|
| Braking, both channels | this board, from the voltage alone | yes |
| Noticing a brake fault, test pulses, heat reserve, 5 minutes | nerv, *planned* | yes |
| The slow sit from standing | nerv: path stored, own tilt sensor. The shaped version has to be stored there too | yes, once built |
| **Finishing a step and putting the feet side by side** | **the head: the angles for walking come from there** | **NO** |

**So if the head goes dark in the middle of a step, there's no safe way down yet.** nerv's rule for that is damping only, and that topples in rose's simulation. **Decided (coordinator, 2026-12-22): "finish the step and stand still, without the head" is a requirement of its own, and a condition for walking outside the support.** rose owns the motion, nerv runs it from its own store and tilt sensor. It has to work from any point in a step, and with a brake fault at the same time. rose shows it in simulation before any free walk. nerv's damping rule stays listed as a fault until the replacement exists. Not this board's job.

nerv's backup timer cuts the legs 60 s after the head goes dark at the earliest. Up to 10 s for ending the walk and sitting (nerv's figure, with 2.8 s of lowering) become about 20 s with a 14 s sit. That fits, also into nerv's 30 s limit for "sit finished".

A joint's speed isn't the limit, 0.25 rad/s was only a stand-in. The sit may be shaped: slow where much comes back, faster where the robot is low and little does.

**Budget 1, the bus** (`slowsit.ts`, calculated): nerv's own load takes 1.5 W at its lowest (nerv's estimate, before that 5 W; not measured). What comes back above that lifts the bus from 50.4 to 57 V with only

| | Energy | 10 W back lasts |
|---|---|---|
| this board unplugged, only C7, old and cold (25 uF) | 9 mJ | 1 ms |
| the same with 20 uF at each limb port | 37 mJ | 4 ms |
| this board connected but dead | 530 mJ | 62 ms |

**KNOWN WEAKNESS: with this board unplugged there is almost no margin.** 10 W coming back for 1 ms are enough to reach 57 V. The motors' own capacitance comes on top, it isn't known.

**audit's "at least twice what comes back" now means 0.75 W at most, lasting.** The ceiling at 0.25 rad/s is 0.7 W, so that just fits on paper. **audit doesn't accept it on an estimate:** either nerv measures at least 1.4 W at the lowest, with the panel already on `VIN_F`, or the sit gets slower (with 1.0 W left about 0.21 rad/s). The panel isn't part of the 1.5 W, so moving it to `VIN_F` changes nothing here (nerv).

**What margin would cost (number only, no part planned):** every 100 uF real value takes 35 mJ, so 4 ms more at 10 W.

| Added on nerv's side of the brake plugs | Energy up to 57 V | 10 W back lasts |
|---|---|---|
| nothing | 9 mJ | 1 ms |
| 100 uF real | 44 mJ | 5 ms |
| 300 uF real, one like the four here (470 uF, 100 V, old and cold) | 115 mJ | 14 ms |
| 1,400 uF real, about five of them | 500 mJ | 59 ms |

- It only helps on nerv's side of the plugs. The best place electrically is `BRK_BUS`: slowly precharged there, and still connected after a stop. On `VBUS48` it would be cut off after a stop and would slow nerv's precharge.
- **The catch:** if it shorts, all limbs lose their supply. So it needs its own fuse or two in series. And 16 x 32 mm doesn't fit under nerv's 11 mm of height, so it would have to sit elsewhere on short wires. No safe place is known.
- It helps against short peaks, not against a fall (170 J).

**Budget 2, heat of the RS06 at the knee** (from the maker's stall table, about 1.26 kJ of winding loss from cold in 11 to 15 s). 8 N.m for good already bring it to its limit, so a walk uses up part of it. *Rough model, assumed: what's left is 1 - (walk / 8)^2.*

| Torque while walking, root mean square | left | allowed over 8 s | 11 s | 14 s |
|---|---|---|---|---|
| cold | 100 % | 23 | 20 | 18 N.m |
| 4 N.m | 75 % | 20 | 17 | 15 N.m |
| 5 N.m | 61 % | 18 | 15 | 14 N.m |
| 6 N.m | 44 % | 15 | 13 | 12 N.m |
| 7 N.m | 23 % | 11 | 10 | 8 N.m |

**WALKING ITSELF IS ALREADY AT THE MOTORS' LIMIT (rose, 2026-12-22).** From 14 short recordings of a lighter robot, scaled to the mini (`body/power/POWER.md`), +-30 % (rose's guess), worse leg, root mean square: **knee 10 to 11 N.m, hip roll 10.5 to 12.3,** hip pitch 5, hip yaw 7 (RS02), one ankle motor 4 to 5 (RS00). RobStride rates the RS06 at 11 N.m turning. So the walk can't go on for long, with or without a slow sit.

The table above uses the lasting torque standing still (8 N.m) for the walk too. **That's too strict for a walk,** because the motor turns then. Split (`slowsit.ts`, part 5): walking by the maker's table for turning (11 N.m rated, 13 for 1,360 s, 15 for 280 s), the sit by the one for standing still. rose's first simulated slow sit (14.2 s, knee 10 N.m root mean square) needs **33 % of the knee's reserve, hip pitch 18 %, hip roll almost nothing.** With 10 points on top the walk ends at 43 % for the knee:

| Knee while walking | mounted as well as on the maker's plate | 15 % worse |
|---|---|---|
| 7.3 N.m (30 % less) | more than 2 h | 52 min |
| 10.5 N.m | **11 min** | **2.4 min** |
| 11.1 N.m (highest recording) | 6 min | 1.6 min |
| **13.7 N.m (30 % more)** | **1.1 min** | **0.5 min** |

From a cold start each time, after that the motor has to cool down. Hip roll ends the walk later than the knee (23 to 39 min, 4 to 8 with the worse mounting). **So the slow sit still fits on paper, but only after short walks.** Rough model, nothing measured. The mounting in the leg and rose's +-30 % decide it. **rose expects the covered thigh to cool worse than the maker's plate, so the right-hand column is the likelier one.**

**Range instead of one number (coordinator, rose `5398a4c1`): it depends on how the robot walks.** Same method, RS02 and RS00 with the tables lymb read from the English manuals:

| Joint, walking | sit needs | as the maker's plate | 15 % worse |
|---|---|---|---|
| Knee RS06, 5 to 11 N.m | 33 % | over 2 h to 6.5 min | over 2 h to 1.7 min |
| Hip roll RS06, 7 to 12 N.m | almost 0 | over 2 h to 29 min | over 2 h to 5 min |
| Hip yaw RS02, 2.2 to 7.4 N.m | 7 % | over 2 h to 28 min | over 2 h to 7 min |
| **Ankle RS00, 3.4 to 5.2 N.m** | 18 % | over 2 h to **4 min** | over 2 h to **1.4 min** |

**So hip roll has the higher torque, but the ankle and the knee run out first,** because the sit needs nothing from hip roll. With the ankle a small change counts a lot: at 5 N.m 11 minutes, at 5.2 only 4. **The bench needs a warm RS00 too, not only an RS06.**

**rose's 105 simulated sits (2026-12-22, narrow body, hip stop 95 degrees, 2 N.m of friction, 14.1 s, random starts): 99 sit by the strict rule, 6 stay upright, none falls. Highest bus voltage 50.45 V.** Heat per motor against the budgets above (`slowsit.ts`, part 7), 10 points on top:

| Joint, worst single motor | sit needs, typical / worst start | walk of 4.5 min before it fits up to, worst start | mount 15 % worse |
|---|---|---|---|
| Knee RS06 | 19 / 42 % | 10.4 N.m | 8.9 N.m |
| Hip pitch RS06 | 6 / 23 % | 12.4 | 10.5 |
| Hip yaw RS02 | 4 / 17 % | 8.5 | 7.2 |
| **Ankle RS00** | **21 / 63 %** | **3.2** | **2.7** |

**Cold everything fits. After a walk the ankle doesn't fit in every start:** it needs 3.4 to 5.2 N.m for walking. With the typical start up to 5.0 N.m would fit, 4.3 with 15 % worse cooling. The high values aren't one outlier: 30 of 105 starts are over 200 N2m2s, 11 over 300, the highest 457. It's always one foot carrying more than the other (rose; the motion could change that, but friction decides it too, so rose waits for the friction test). The knee walks with 5 to 11 N.m, its worst start fits up to 10.4. So the 4.5 minutes don't cover every start. The required sit is now about 8 s instead of 14, which heats less; those numbers are missing. Rough model, the lasting limits aren't measured. **audit, 2026-12-22: the slow sit after walking counts as NOT SHOWN,** only from cold. Later nerv has to end the walk while every joint still has enough left for the WORST start; if walks get short, they get short. Until then the overhead support takes the robot after a walk. **More sums won't settle it: a warm RS00 on the bench will** (test 1, then its warm step).

**In a warm leg it gets much tighter** (audit's point: the maker's 8 N.m hold on a 130 x 155 mm aluminium plate). Highest torque, root mean square over any 15 s:

| Walk | holds 8 N.m for good | 7 N.m | 6 N.m |
|---|---|---|---|
| 4 N.m | 14.7 | 14.0 | 12.7 |
| 5 N.m | 13.3 | 11.9 | 9.4 |
| 6 N.m | 11.2 | 8.8 | **nothing left** |

The other windows are in `slowsit.ts`. **When nerv has to end the walk:** a sit with 10 N.m root mean square over 14 s needs 32 % of the reserve, 12 N.m 47 %, 14 N.m 63 %. So at 12 N.m at the latest when the winding is 47 % of the way from its limit back to cold.

**These tables are the figure most likely to be wrong.** They rest on two points of the maker's table, the maker's heat sink, and an assumed law for the warm start. A second model by audit allows a little more (13.7 instead of 12 N.m over 14 s after 6 N.m). The motor in the leg cools worse or better, nobody knows. **What settles it, one RS06 on the bench, mounted as in the leg:**

0. **First of all, before any sit (coordinator): is the reported temperature real?** Test 1 in [`BENCH.md`](BENCH.md), starting with the RS00 that's already here.
1. Hold the walking torque (rose's root mean square for the knee) until the temperature no longer rises.
2. Straight after that, the torque of the slow sit for its whole length.
3. Record: the temperature the motor reports itself, a thermometer on the case, and the winding's resistance right before and after. **The case alone isn't enough:** in 14 s the winding gets hot long before the case does.
4. The same from cold, to check the 1.26 kJ. Stop at the maker's temperature limit.

**If the knee needs more than 6 N.m in a long walk, the coordinator is told before the sit is reshaped.** **Decided: already from 4 N.m on** (coordinator), because in a warm leg 6 may leave nothing. It may decide whether this plan works at all.

**Four numbers decide it (coordinator), once rose's 280 runs are in:** how many sit, how many fall, the highest bus voltage, the worst motor temperature from a warm start.

**Which reaction in which case: one place only, nerv's table in `electronics/nerv/FIRMWARE.md`** ("Which reaction in which case", there since `64f4594c`; audit and coordinator, 2026-12-22). rose simulates each row. Here is only what each kind of reaction does to the bus **with the brake gone.** With a working brake all of them are fine up to 1000 W.

| Reaction | Comes back | Bus below 57 V |
|---|---|---|
| Position control, slow, with at least the damping above | nothing while a joint sinks. A little if the control pushes the other way, after a push | yes, if rose's bus sum shows it: with this board unplugged only 9 mJ are left |
| Damping alone, at least the values above | nothing up to 8.5 rad/s (RS02), 9.4 (RS06), 12.9 (RS00) | yes up to there. **But the robot topples,** and in a fall at 13 rad/s up to 1.5 kW come back: **no** |
| Damping alone, below those values | up to 655 W at 7.6 rad/s | **no** |
| Torque limit lowered to half | power comes back from 4.2 rad/s on | **no,** above that speed |
| Holding still | nothing | yes |
| Limp, drive off | nothing below the no-load speed (33 to 50 rad/s) | yes, but the robot falls |

**nerv's rows checked for returned energy with the brake gone** (brake, 2026-12-22, by hand from the table above, table as of `64f4594c`):

| Row | Bus below 57 V |
|---|---|
| 1 too fast, 2 processor back within 50 ms, 3 stop by program, 4 arm or waist fails, 5 brake dead, 6 bus climbs, 9 head silent: standing | yes on paper, **if the damping above stays on top the whole time and the torque limit isn't lowered.** Holding torque against the motion adds to the damping, so it returns no more. Rows 1 and 2 only up to the speeds above |
| 3b stop button | yes, limp. **The row should say: if a motor doesn't go limp, it isn't covered** |
| 4b leg fails, 7 leans too far, 7b until it exists | **no.** The robot falls, up to 1.5 kW at 13 rad/s |
| 8 tilt sensor silent, crouch over 2 s | **not shown.** Seven times faster than the slow sit. rose's bus sum has to include it |

**DAMPING ALONE DOESN'T WORK. It topples the robot every time, please don't propose it again** (rose, simulated, within about 1.6 s). A knee with 20 N.m would sink at nearly 5 rad/s. **So: normal position control, slowly, with the damping always on top.** While a joint sinks, both brake together, the torque is at least the damping torque, and nothing comes back. Only when the control pushes the other way at that moment, for example after a push, a little can.

- rose's controller has at least these values already: RS06 5, RS02 3 to 5, ankles 6.7 per joint (two RS00).
- First three simulated sits (one with a 10 N push): all sat, 0.0 W back, about 14 s. Too few to judge, 280 more are running.
- Joints briefly reach 0.56 to 0.72 rad/s when settling onto the end stops. One RS06 returns at most 0.5 W at that speed. Fine with audit if the bus stays under the mark.
- **Heat, new:** RobStride allows an RS06 standing still 17 N.m for 15 s and 20 N.m for 11 s (cold start, on its heat sink). A slow sit takes about 14 s with up to 20 N.m at the knee. So what counts is the torque over the whole sit, and how warm the motor is after walking.

**Way 1 only counts once (coordinator):**

- a bench test for each motor type shows (a) from which damping on nothing comes back, over speed and temperature, (b) what the drive really does at overvoltage and how fast, (c) how hot the winding gets over one full slow sit

**Room for way 4: 6 cm2 stay free on nerv, now 90 x 110 mm** (coordinator, 2026-12-22). **If the bench shows that the drives keep feeding at 60 V, way 4 gets built** (audit and coordinator, 2026-12-22). 

## Checklist: assembly and before every run

For work in the overhead support. **Not usable yet: the board, the plug and the firmware don't exist.** One copy per assembly, every line with the name of who checked it.

**At every assembly**, pack unplugged and brake bus measured below 5 V:

| | Check | Checked by, date |
|---|---|---|
| [ ] | Brake cables measured before they are plugged in: + to +, - to -, no short | |
| [ ] | Both brake plugs at nerv pushed in fully, **each with its own clip** | |
| [ ] | No loose limb cable end near the brake plugs (they may fit each other) | |
| [ ] | **Pull test** on each plug with its clip closed: it doesn't move (force open) | |
| [ ] | Each cable **fixed right beside its plug**, no pull on the contacts | |
| [ ] | Both XT30 on the brake board fully in, cables fixed | |
| [ ] | Four wires of the same length and size | |
| [ ] | Resistor wires insulated twice, fixed at both ends, nowhere near bare metal | |
| [ ] | Resistor plates: locked screws tight, checked by hand | |
| [ ] | New or repaired board, before its first power: all six measuring resistors have their narrow legs at the silkscreen mark | |

**Before every run:**

| | Check | Checked by, date |
|---|---|---|
| [ ] | Robot hangs in the overhead support | |
| [ ] | Brake plugs fully in, clips closed, looked at | |
| [ ] | Start test passed: `BRK_STAT` 35 %, all four contacts good | |

## Before free walking (this board's part)

nerv keeps the full list (`electronics/nerv/STATUS.md`).

- Both brake plugs at nerv fitted, as from the first build on, and their clips have passed the shaking test in the support (coordinator, 2026-12-22)
- Cam's decision about the single failures that drop the robot, see the table above
- Test pulses while standing with the motors on, a pulse before every walk, and a longest hidden time for a fault (coordinator, 2026-12-22). Allowed outside the support only once the board has been measured in it
- Way 1 (motors burn their own energy) shown on the bench for every motor type

- "Finish the step and stand still, without the head", from any point in a step and with a brake fault at the same time (rose and nerv, coordinator 2026-12-22)
- The heat reserve rule at nerv, with a motor temperature that is shown to be real

## For the layout

- **This board gets a new place:** Cam's direction is a torso 55 mm longer with the shoulders much closer, and the shoulder motors above the battery (rose, 2026-12-22, only a check in boxes so far). Every place and distance in this file is from the old chest.
- **Upright is out for now:** about 50 mm of height are free behind the shoulder motors, the board needs 68. Flat between battery and shoulder motors works on paper, but 5 to 8 mm of height are missing for hart's air gap and fire shield (rose). So 8 mm stay the limit. In another place it may stand upright if each capacitor keeps its at most 40 mm of wire and is clamped to something solid, the board is held on at least two opposite edges, and no plug can fall out downwards. Coils at least 50 mm from every encoder, the neck's turn motor too. Steel above and below the coils is fine, see the air coil above.
- **68 x 80 mm may get tight** with the second XT30, four measuring resistors, three amplifiers with fuses and two air coils. Not checked by a layout. About 10 mm spare (a guess) could only go front to back, which rose hasn't checked: across, 85 mm are free.
- Resistors stay on the left rail, the shoulder motor now about 50 mm above them. Resistor wires about 150 to 250 mm, cables to nerv about 120 to 200 mm (rose, a guess).
- From the old chest: All four capacitors fit from 8 mm more chest width on, not from 5.
- **Not before Cam has chosen the chest size and rose has given new places.** The board then moves back about 15 mm (x -54.5 to 25.5 for now). Where tall parts can go is open again.
- **Height 8 mm, not more.** At 122 mm of pack it fits with nothing to spare: 1.2 mm to the strip and 1.3 mm to the neck plate, both used up by tolerances (rose).
- Both wires of each resistor: away from ground copper, insulated twice, fixed at both ends.
- Minus of U35, U36, U55, U56: straight from the shunt, not from the plane.
- NTC insulated against the film.
- RS1, RS2, RS7, RS8: sense tracks straight from each resistor's own small pads. All current of a contact only through its resistor, no copper past it.
- **kore's panel cables over this board (kore, 2026-12-23, proposed to rose, audit not asked yet):** bundle of 4 mm at z 243 to 247, x -50 to -20 at y 29 to 33, then x -20 to 44 at y 25 to 29. **Yes from brake, with conditions:** fixed insulating sheet for 94 V between board and cables, resting on something solid, not on parts. Tied down so they can't sag. For that, in the strip y 22 to 36: no coil, no part taller than 5 mm (top z 239.1), neither RS3, RS5 nor their sense tracks. Coils at least 15 mm beside it. With 2 mm of tolerance and 0.5 mm of sheet about 1.4 mm are left. The coils induce about 0.1 V for 0.1 us per switching there, 0.6 V right above one (rough, as a dipole). **Newest (kore, 2026-12-23): 5 mm thick with its sleeve, not 4, so z 243.5 to 248.5,** y 22.5 to 27.5 over this board. Sheet at z 242.5 to 243, the 1.4 mm to the parts stay. Only together with nerv's next board.
- **kore's pairs between its trays (changed by kore, 2026-12-23, `5b5c8ba6`, #231, audit has to agree): yes from brake.** Only two are left, 48 V to the module and 5 V back. They no longer lie in this board's strip but run from tray to tray at y 18 to 28, z 252 to 257, each in its own closed, stiff 600 V tube held at both trays, nothing tied to this board. 11.5 mm over the 8 mm box. The thermal fuses' pair is gone. Before the pairs sits F4 on nerv (0.25 A, breaks 100 A at 125 V DC). Below the tubes, y 18 to 22: parts up to the usual 8 mm.
- **Coil current's return path at most 10 nH** (multisim): Y's drain, both diodes, bus capacitors, back to the shunt, as one small loop. **By hand about 7 nH, 5 to 10 with the guesswork in it:** two diodes 2 nH each, Y 1.5, 40 mm of copper 8 mm wide 1.3, ceramics and vias 0.8. **That needs a ground plane 0.2 mm under it, so four layers: a condition (audit, 2026-12-23).** With two layers (1.6 mm) the copper alone is 10 nH: fails. Calculated again from the finished layout, then measured. RS3's and RS5's sense tracks as a tight pair, away from the coil.
- **BVR: a silkscreen mark at the side with the narrow legs,** on all six (audit). 4 mm of height assumed.
- **TP6 on the contact amplifiers' supply** (new, 2026-12-23): only for the bench test, not beside a high net. **Only with 1 kohm in front, never a supply directly** (audit).

## Before the order

**To be decided by Cam before the order** (coordinator, 2026-12-23: nobody asks the makers for now). Word for word from their sheets:

- **L3, L5: Coilcraft 2222SQ-221G** (document 720-1, revised 12/01/21): "This product may not be used in medical or high risk applications without prior Coilcraft approval."
- **F11, F12, F21, F22: Littelfuse 0466.125NRHF** (466 series, revised 06/21/23): "Littelfuse products are not designed for, and shall not be used for, any purpose (including, without limitation, automotive, military, aerospace, medical, life-saving, life-sustaining or nuclear facility applications, devices intended for surgical implant into the body, or any other application in which the failure or lack of desired operation of the product may result in personal injury, death, or property damage) other than those expressly set forth in applicable Littelfuse product documentation."
- **RS1, RS2, RS3, RS5, RS7, RS8: Isabellenhuette BVR-I-R002-1.0** (12-September-2024): no such line. It says: "It is the customer's responsibility to validate that a particular product with the properties described in the product specification is suitable for use in the application intended." Vishay's WSK2512, which it replaces, and Bourns's CSS2H, the fallback, both have one.

Littelfuse's is the strictest: it names no approval that would allow it. Amass's sheet has no such line. The other makers' sheets haven't been searched for such lines.

## Open

1. multisim: peaks, chatter, hard short, bus arriving at once, and the new switch X. My model is simple.
2. The measuring resistors' inductance with their tracks (about 3 nH at most) and the delay of U35 and U55 (0.6 us at most), both on the bench before the first run, steps not written yet. The freewheel diodes' pulse rating at 300 A (sheet asked for, downloads no. 73), JST's PH sheet, the 4.7 uF 100 V ceramics (assumed 5 to 10 uF together).
3. rose: new places for the board, the strip and all four capacitors. The right rail has to be redrawn (shoulder motor and openings) and then calculated.
4. The short-circuit switch-off itself isn't covered by the self-test.
5. TLV1805's own hysteresis is 14 mV typical without limits. 0 to 28 mV is assumed.
6. U20's pin functions against ST's sheet, by a second person. Firmware isn't written.
7. nerv: `BRK_CUT` on J18 pin 5 with its pull-up, not drawn yet. 30 s from a fall to the next start.
8. The light sensor's delay, hot and cold (bench).
9. Firmware of U20: 90 % for 30 s after a fall. nerv waits 30 s after every stop and after its own restart, so switching off doesn't shorten it. After a stumble that was caught nothing stops.

**Label on the capacitors and the board: dangerous voltage for 4 minutes after switching off, over 5 minutes until 5 V.** Distances: 0.3 mm under mask, 0.5 mm between bare pads. Coating doesn't replace them here: rose#213 allows that only for named parts, and none is on this board.

## Checks (on the vcad export of `brake.loon`)

| Check | Result |
|---|---|
| Polarity | 0 backwards, 23 diodes undecided |
| Supply parts | 0 wrong, 5 of 24 chips partly checked, 19 without a rule |
| Voltage (`brake.volts.json`) | **0 over** (U42 and U62 were, fixed 2026-12-22). **33 parts not checked by the program** (see below). **D311 and D511 are among them:** these Zeners hold the gate of X at 10 V and conduct on purpose. The 12 V type was marked red for that, the 10 V type isn't in the list, so this is no pass. audit checked both by hand on 2026-12-22 and agrees, for the BZT52C10 with 2.2k only |
| Bridges (`brake.bridges.json`) | 45 of 45 answered by the designer. **The answers for U22 and U23 only hold with the right fuses, each one measured. audit's yes on paper: 2026-12-23.** U37 and U57 aren't listed since both their pins sit behind 10k: see the table of failures. audit agreed by name on 2026-12-22 (`25963a7e`) to U37, U57, R346, R347, R546 and R547. **That is void if R21, D5, D1, R1, R2 or one of these 10k change, or if anything else feeds the 2.85 V.** *D111 to D113 came later. audit's approval stands (2026-12-23): 5.4 + 6 = 11.4 mA at worst. No fourth path.* U20, the diodes, J7 and the capacitors: see the table of failures |

**The 33 that are left:**

| Parts | Why | Needs |
|---|---|---|
| Q31, Q41, Q51, Q61 (NX3008NBKW) | sheet missing | Nexperia's sheet |
| J1, J12 (XT30PW-F), J7 (JST PH) | J1, J12: 500 V DC in Amass's sheet, not in the program's list. J7: sheet missing | JST's sheet |
| J3, J5, J8 to J11 | solder pads, no maker's rating. The capacitors on J8 to J11 take 100 V (Rubycon ZLH) | wire chosen, distances in the layout |
| U31, U41, U51, U61, D1 | references: the sheet limits their current, not a voltage. 0.14 mA (R39 and its likes shorted: 10.6) and at most 11 mA (U1 shorted). 15 mA lasting, 20 absolute | **passed by audit** |
| U32, U35, U42, U52, U55, U62 (TLV1805) | supply and shutdown pins pass. Inputs may be 0.3 V above the supply, or more below 10 mA. Before the 12 V is up at most 0.5 mA flow in | **passed by audit.** Shutdown pins: see below |
| D101, U22, U23, U24, Q3 (contact amplifiers, new) | D101: a reference, like D1, 3 mA, at most 11. U22 to U24: supply and inputs pass, the output has no rating in the list. Q3: base and emitter always within 1 V | audit |
| D39, D59, D311, D511 | Zeners that conduct on purpose. The check can't say that | all four **passed by audit** by hand |

```
VCAD_KICAD_SYMBOLS=<KiCad symbols + lib> VCAD_KICAD_FOOTPRINTS=<KiCad footprints + lib> vcad export brake.loon brake.vcad --no-cache
node calc.ts; node chatter.ts 60 11; node cutoff.ts 24 11; node peaks.ts 7 500; node margin.ts 2 7 220; node plate.ts; node contacts.ts; node esr.ts; node cover.ts; node touch.ts
node chain.ts 3 2 20 0 7 250 .2 1 20 3 1 0 1   # one capacitor open, one at 1 ohm (last number, 0 = gone too)
```
