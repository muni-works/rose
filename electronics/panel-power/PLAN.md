# Panel power board (one page, on paper, 2026-12-22)

Nothing is drawn or ordered. **The Loon source waits until the choice below is made** (coordinator). Numbers are from makers' sheets or calculated; nothing is measured.

## First: a finished module instead of our own board? (asked by the coordinator)

**Traco TMDC 06-4811:** fully potted, screw terminals, screwed down, no board of ours. 18 to 75 V in, 100 V for 1 s, 5.1 V 1.2 A out, isolated. Certified to EN/UL 62368-1, interference filter for class A built in. I found no comparable one in a metal case with a cable, in a short search.

| | Our board with the TMR 6 | Finished TMDC 06 |
|---|---|---|
| Our own parts | about 35 for heat and timer, plus clamp, crowbar, cut-off, limiter | cut-off and limiter, about 12, **on the panel's own board.** Clamp and bleed go to nerv, behind the 10 ohm |
| Size | 34 x 34 x 13 mm, plus sheets | **53 x 34 x 26.5 mm,** plus cables and tray |
| Material around a fault | open board, spots of 300 to 750 °C (own model) | potted in silicone, case and potting self-extinguishing (UL 94 V-0). Plastic case, not metal |
| Load in still air at 85 / 90 / 95 °C, by eye from the maker's curves | 0.56 / 0.37 / 0.19 A | **0.96 / 0.72 / 0.48 A** |
| Output if regulation fails | not stated | not stated either: the cut-off stays, and a crowbar if audit wants it |
| Panel cable, 5 V | behind our limiter | ahead of it: up to about 1.8 A, 9 W in a half short. A small fuse in the lead could end that |
| Lasting fault of 25 to 50 W | our thyristors end it | **nothing ends it yet** |

**The last row decides.** The simplest cut would be two one-time thermal fuses in series, clamped to the case: only two bought parts, and one may fail to open. The best I found is SEFUSE SM126G, 126 °C. **It's rated 50 V DC, we need 58 V lasting and up to 94 V in a fault.** It's also only specified for 96 °C in lasting use. So it doesn't fit yet.

**Recommendation: take the finished module, if two things work out:**
1. rose finds a place for 53 x 34 x 26.5 mm in a metal tray. The old place is only 13 mm deep, but it's open again anyway.
2. There's a heat cut rated for our voltage. Otherwise audit says whether something smaller does it, for example only the thyristor with one pair of sensors on the case. The potting spreads the heat, so far fewer sensors should be needed; that isn't calculated.

**audit's front timer (below) helps here too:** set to about 0.22 A right behind the fuse, it would end everything above about 14 W, also inside the finished module. **The rest, up to 14 W, still needs a heat cut:** the maker names 3.1 K/W for the case, but its own derating curve looks more like 17 (by hand), and that would be over 200 K. Where timer and heat cut would sit, on nerv or on a small board in the tray, is open. So the finished module wouldn't be quite as free of our own parts as the table says.

If either fails, our own board stays, in a closed metal tray with a mineral sheet towards the plastic (coordinator). Everything below describes that board.

**Open for both: the plastic.** rose allows at most 70 °C for good and 80 °C for a minute (softest candidate, PETG; the material isn't chosen). **rose's own guess for the chest's air with both blowers dead is 85 to 95 °C. That's already above it,** without any fault in this supply.

## What it does

It makes 5 V for the front panel and its two blowers from the robot's 48 V. Nothing else hangs on it, and **no signal runs over it.**

| | |
|---|---|
| **In** | 48 V and GND from nerv, 2 pins, locking, about 150 mm of cable |
| **Out** | 5 V and GND to the panel, 2 pins, locking, a different plug from the input, about 200 mm |
| **Load** | about 0.35 A running, up to 0.48 A with both blower limiters at their limit |
| **Voltage the panel takes** | 4.5 to 5.5 V lasting, under 6 V for a moment in a fault |

## Highest voltage at the input

At `F4`'s tap, from nerv (`30621fa7`), by hand and simulation, not measured:

| From | Height | How long |
|---|---|---|
| Full pack | 50.4 V | lasting |
| Fault in the pack | up to 58.1 V | lasting |
| Braking | up to 57.6 V (brake) | up to seconds |
| nerv's breaker opening a dead short | up to 86 V. **Plan for 95 V, 20 us** | about 10 us |
| Plugging the pack in | under 66 V, estimated | microseconds |
| **Brake board dead while braking** | 64 to 94 V | until the fault reaction |

- **95 V for 20 us:** the module is rated for 100 V for 1 s, and this board's own clamp behind the 10 ohm lowers it further.
- **Brake board dead: fuse opens, panel lost, robot sits. Accepted by audit, but not with Bel's 63 V fuse:** it would have to open with up to 94 V across it. **nerv is looking for a 0.5 A fuse for at least 100 V DC.** At about 75 V the clamp gets up to 50 W and the fuse may take 5 s or more; the clamp then usually fails short and the fuse opens. The clamp counts as used up. How long the 64 to 94 V can last: nerv.
- The proposed module takes 18 to 75 V lasting and 100 V for 1 s. **93.6 V is too close to that** (audit): it's the clamp's figure at 25 °C, and a hot one lets more through.
- **So this board gets its own SMCJ58A behind a 10 ohm resistor,** the larger size, away from plastic and plug. By audit's hand sum under 2 A flow in it then, and the module sees under about 80 V. If it fails short, the fuse opens. Parts on the 48 V side: rated 100 V.

## Proposal: buy the converter, build only the protection

**Traco TMR 6-4811WI**, a finished, isolated 5 V 1.2 A module, 21.8 x 9.1 x 11.2 mm. It replaces `U63`, `L5` and their small parts.

- **Why isolated:** with a plain step-down converter, one shorted switch puts 48 V on the 5 V side. Here a shorted input side ends at the fuse.
- **What it doesn't solve:** its sheet names no overvoltage protection at the output. If its regulation fails, the 5 V could rise. So a crowbar and a cut-off stay behind it.
- **Why not the TEN 8-4811WI,** which has its own output limit (6.2 V typical): 31.8 x 20.3 mm. With the rest that's about 950 mm² or more, too much for one side of 34 x 34. Its 100 V surge is also only allowed for 0.1 s.

Order of parts: fuse and 10 ohm on nerv → cable → **current timer** → SMCJ58A, 2.2 uF, bleed, two thyristors → module → crowbar → cut-off → panel limiter → panel.

## Protection

| Fault | What handles it |
|---|---|
| Short on the 48 V cable or at this board's input | **`F4` 0.5 A, 100 V DC or more** (part open, nerv) instead of 1.25 A, **`R339` 10 ohm** instead of 1, flameproof, both on nerv (audit). About 5 A flow in a short |
| Bad part drawing more than about 0.22 A | **Current timer:** after about 0.3 s it fires a thyristor, which shorts the board's own input. `F4` opens |
| Bad part drawing less | **Heat sensors** at 110 °C fire a thyristor the same way |
| Module puts out too much | **Crowbar** shorts the output at about 7 to 8 V, so the module goes into its permitted short. Behind it the cut-off at 5.30 to 5.48 V. The module may restart and the crowbar fire again, so capacitors ahead of the cut-off take 16 V or more. No 12 V clamp: it would burn at 10 W for good (audit) |
| Short or overload on the panel side | **TPS2553-1**, 0.53 to 0.66 A. Off after 3 to 11 ms, stays off until its supply has been gone (audit confirmed) |
| 48 V minus broken | Module goes off, no way back through the panel, because the two minuses don't meet here |

- **The two minuses** (audit agreed) meet only through GND in the panel's signal cable. 1 Mohm and 1 nF, 100 V or more, join them here so the 5 V side doesn't float with that cable off. No copper under the module on any layer.
- **Start:** the cut-off chip raises the 5 V slowly, about 20 ms, so the panel's 100 uF and the blowers don't trip the panel limiter. Simulate, then bench, also with a low battery.
- **Restart after a short or a heat trip:** pack off, **wait 10 s,** pack on (nerv: under 5 V after about 4 s, by hand). The stop button and the power button don't empty the 48 V. The panel's texts get that time.
- **nerv doesn't switch the panel off and on.** `PNL_EN` and `PNL_FLT` go (nerv).

### Too hot or too much for too long: the board opens its own fuse (audit's idea, coordinator's timer)

Between 0.5 and 1 A the fuse may never open: 25 to 50 W for good. So the board makes sure it opens. A small thyristor behind the 48 V plug shorts 48 V to minus, 2 to 4 A flow, and the fuse opens within about 0.2 s (Bel's curve; to check again with the new fuse). It stays off until somebody changes the fuse.

**Compared with the LM5069 limiter and heat switch** (coordinator: take the one with fewer parts that still works when one of its own parts has failed):

| | LM5069, heat switch, latch | Thyristor and fuse |
|---|---|---|
| Parts ahead of it covered | no | **yes, all on this board** |
| Works with one own part failed | **no:** a shorted transistor or dead chip, and nothing cuts | **yes, with two separate channels** |
| Lowest limit | 0.485 to 0.615 A, about 36 W | about 0.22 A by the timer, about 14 W |
| Small parts, estimated | about 25, and about twice that for two channels | about 35 with both channels and the timer |

**Chosen: thyristor and fuse.**

- **Two heat channels, A and B,** each with its own supply from the 48 V side, its own sensors, transistor, thyristor and series resistor. One dead part leaves the other channel. Sensor: TI TMP390, 110 °C, within 2.5 by its sheet. Thyristor: ST TS420-600B, 600 V, 4 A.
- **Current timer, right behind the 48 V plug** (audit), ahead of clamp, 2.2 uF, bleed and thyristors: a shunt of 1 ohm or less and **a comparator with a reference,** about 0.22 A within 10 %, hot and cold, for 0.3 s. It fires channel A. Its own supply comes from the 48 V. The 2.7 ohm and single transistor planned before could have tripped from 0.12 A when hot. Need at 30 V (audit): 0.07 A normal, 0.10 with both blowers stuck, 0.13 at the panel limiter's top.
  - Its input has to take about 5 A when plugging in.
  - It also opens the fuse when the brake board is dead and the clamp carries current for longer than 0.3 s. That's wanted.
  - Trip current at 30 V with 1 ohm: about 1.73 A. Bel's 0.2 s hold from 1.5 A. Check again with the new fuse.
- **The two channels share only** the plug, `F4`, `R339` and the 2.2 uF. No common supply, no common gate line.
- **TMP390:** version A2 (within 2.5 °C from 2.5 V up; A3 only 3.5). 6 V at most on its supply, so its voltage has to stay limited at 94 V, also with one part there failed. What it does with a broken setting resistor isn't clear from TI's sheet: trip test.
- **Thyristor:** ST's 5 V/us hold only with 220 ohm from gate to cathode. Check that the gate drive still fires it at -20 °C with that. The 4.7 ohm in series: pulse-proof, up to about 60 W until the fuse is open.
- **Without the timer** (its part failed) both heat channels still work.

**How fast, by a small heat model** (board 34 x 37 mm, copper on 60 % of both sides, still air, sensor at 112.5 °C, **timer still in its old place**). Rough. audit's own simple model gives similar values, up to about 1,000 °C at the far corner with cut-up copper:

| Fault | Time to the cut, air 20 / 85 °C | Hottest spot by then |
|---|---|---|
| Input part ahead of the timer, 50 W, sensor about 5 mm away | 3 / 2 s | **about 750 / 620 °C, only a few mm wide** |
| Part behind the timer, 14.5 W, sensor about 5 mm away | 8 / 3 s | about 320 / 300 °C |
| Module, 14.5 W, sensor right under it | 71 / 24 s | about 160 / 145 °C |
| **Far corner, 14.5 W, no sensor near** | 74 / 32 s | **about 850 / 800 °C: not acceptable** |

- **600 to 750 °C at the input isn't acceptable (audit). With the timer in front** 50 W there last 0.3 s, and audit's model gives about 180 to 260 °C. Below the timer's limit the heat channels are alone: about 270 to 460 °C locally. That goes to the bench.
- **One sensor for the whole board doesn't work.** So each channel gets three: at the input, under the module, at the module's output. **Layout rule: no part that can take 48 V or the module's full output sits further than about 8 mm from a sensor of each channel.**
- **At a hot spot the solder melts and the part may drop off or burn before the cut.** The model can't show that. Ahead of the timer only the plug, the shunt and the timer's supply sit there. The 2.2 uF has soft ends, or is two of 4.7 uF in series.
- **The module's case doesn't stay under 125 °C in this model.** That stays the aim, but it's a storage limit, not one for fire. Above it audit accepts: no smoke, no flame, and afterwards at least 1,000 Mohm between input and output at 500 V DC. The module is used up either way.
- **Heat pad under the module: allowed** (audit), about 120 °C then. Insulating by its own sheet, at least 1 kV through its thickness, V-0, 150 °C or more, no glue that takes up water. Under it solder mask, no vias, no copper in the gap. It lifts the module: tell rose.
- **What the heat does to the plastic nearby isn't calculated.** Bench decides: 3, 10, 25, 36 and 50 W, at the input and at the module, until the cut. **Pass: no plastic over its own limit, no smoke, no flame** (audit). rose: at most 70 °C for good, 80 °C for up to a minute, measured on the plastic's side facing the board.

**What could cause a false trip while walking,** and what stands against it:

| Cause | Against it |
|---|---|
| Fast voltage step on the 48 V fires the thyristor by itself (from 5 V/us at 125 °C with 220 ohm at the gate, ST) | 10 ohm and 2.2 uF: about 2.6 V/us when plugging in, less for a surge. The 2.2 uF sits right at the thyristors. **If it's missing or broken, plugging in can blow the fuse** |
| Chest air above about 105 °C | robot should sit long before (nerv: arms down at 70, sit at 80) |
| Current above about 0.2 A for 0.3 s in normal use | highest need 0.13 A at 30 V. Below about 20 V it comes close: only while the pack goes off |
| A sensor failing "hot", or a disturbed signal | short wires, a filter at each thyristor's gate. A sensor failing this way can't be ruled out. Either two of three have to agree, or it's accepted openly: panel dark, robot sits, it doesn't fall (coordinator) |
| Thyristor failing short or leaking when hot | rated to 125 °C, 600 V |

**Tests at build and at service:** each sensor chain and the timer, with a supply limited to about 20 mA, so no fuse is lost. Also the crowbar at build.

### Short between module and panel limiter

- **Dead short:** Traco allows it for good. Its sheet gives no power or temperature for it, so **there's no number yet.**
- **Half short is worse** (audit): up to about 11 W for good at the module's own limit (180 % typical). That may stay just under the timer; then only the heat channels end it.
- **So:** the cut-off chip sits right at the module's output, its limit set to about 1 A (0.85 to 1.15 A) instead of nerv's 2, with little copper and capacitance ahead of it.
- **Bench, before it goes into a robot:** 0 ohm and about 2.5 ohm at the module's output, up to an hour each or until the fuse opens, in place, blowers off, at 36 and 58 V, once with the timer out of action. Record input power and temperature. Pass as above; after a trip the module counts as used up (audit).

## Empty within the 10 minutes

Two 220k resistors side by side across the 48 V input, 1206 or larger. Counted with 10 uF, more than four times what is planned:

| | 58 V to under 5 V |
|---|---|
| both fitted | about 3 s |
| one open | about 6 s |

This holds with the cable off or `F4` open. With the cable on, nerv's bus decides (about 2 minutes by nerv's sum). About 15 mW each. The capacitance inside the module isn't in its sheet; measure it on the bench.

## If this board dies

The stop chain doesn't use this 5 V (audit read it in nerv's Loon). By nerv's plan:

1. Panel, its lights and the blowers go out.
2. nerv counts the panel as lost after 2 s at most, tells the head, and the robot **starts its controlled sit right then,** not 10 s later, because the blowers are gone too (coordinator). No new arming.
3. The stop button works throughout: own cable, own 5 V on nerv. The power button too: 3.3 V on nerv.
4. **Lost:** the warning light and sound before the 60 s cut-off. The sit must be finished well before that. **The head should speak then** (coordinator): open for nogn.

**The sit doesn't wait for heat** (audit): without blowers nerv's breaker warms up, and at 95 °C both latches stop and the robot drops.

**Bench, a condition (audit):** cut the 5 V while standing and while walking, in a support. The robot must sit, and the stop button must work during the sit.

## Size, place, heat

- **Size:** about 420 mm² of parts, plus the larger surge clamp, crowbar, two thyristors with their resistors and about 35 small parts. **They won't all fit on one side by estimate; the small parts go on the back.** Under it the 10 mm of air to the skin and rose's metal sheet must stay free. Settled only by the layout. 2 holes for M2.5.
- **Height: about 13 mm with the board,** 1 mm more than nerv estimated. **rose agrees** (box check, no tolerances counted). About 10 mm of air then stay to the chest's skin; they stay free, no cables over the module.
- **The place is open again** (rose, 2026-12-22): with sheets on all sides it's too tight. rose looks for one with more air once the frame is laid out. **What follows is the old place:** y 27 to 64, z 182 to 231 with plugs, x 52 to 65, a frame post 1 mm behind it at y 54 to 59.
- **Old place:** upright, left of nerv, above the battery plug, both plugs on the top edge, 15 mm for plug and bend. The room is 38 mm wide and 53 high. Pushed to the top, 7 mm stay to the battery plug; there rose plans a steel plate of about 1 mm with 3 mm of air on both sides.
- **Plastic nearby, as drawn today (rose):** chest skin about 9 mm, blowers about 15, nerv's board edge about 3, this board's own plug and cable 0. **Not enough if 25 to 50 W can stay on.** No distance is enough for a lasting fault, so heat ends it (audit). In addition: **a thin metal sheet towards the skin and towards nerv's edge,** about 3 mm of air on both sides, earthed and fixed so it can't touch the board if it comes loose. Where that doesn't fit, mica or glass fibre.
- **Heat, estimated:** 0.5 to 0.6 W running, about 0.8 W at the panel limiter's highest current. **nerv: only all right after nerv in the air stream, never ahead of it.** By rose's plan nerv gets its own closed air guide and this board sits beside it. The guide isn't laid out yet: **condition, closed on this board's side.** The module's case may reach 100 °C.
- **Air at the place with both blowers dead: plan with 85 °C** (rose, a guess; up to about 95 right under the shoulder motor if nerv's load steps don't work). No moving air is counted on.

What the module may give in still air (0.1 m/s), read by eye from Traco's curve for this model: full load up to about 68 °C, then falling in a straight line to nothing at 100 °C. The sheet's 84 °C holds only with moving air.

| Panel | Load | Air up to about |
|---|---|---|
| Both blowers switched off, lights and chips only | about 0.07 A | 98 °C |
| Normal, both running | 0.35 A | 90 °C |
| Both blowers stuck, at their limiters | 0.48 A | 87 °C |
| At the panel limiter's highest current | 0.66 A | 82 °C |

**So 85 °C is enough on paper, with little margin while both blowers are stuck. At 95 °C the blowers must be off.** *Proposed to nerv:* a blower that doesn't turn after its three tries stays off. The panel with its warning light and sound then keeps working up to about 98 °C. The heat sensors trip at 110 °C on the board, above all of this, so they don't take the warning away in a hot chest.

## Open

- [ ] nerv: a part for `R339` that opens by itself without a flame (2.5 to 10 W may stay in it). `BTN_PWR` at 5.5 V isn't shown to be safe; nerv plans 10k in series
- [ ] nerv: 0.5 A fuse for 100 V DC or more; how long the 64 to 94 V last. Then audit checks clamp and module
- [ ] audit has agreed to the two heat channels on paper, with the timer in front
- [ ] rose: new place, also for 53 x 34 x 26.5 mm; plastic against the hot chest air
- [ ] rose: no plastic close to the board and the battery plug below it
- [ ] rose: measure the air at the place, blowers stopped (sensor planned in the chest's bench test)
- [ ] nerv: both blowers off when both don't turn
- [ ] Traco's filter for class B uses 4.7 uF capacitors at the input, more than the 2.2 uF planned. That's about half of what melts a 0.5 A fuse (audit). First: is class B needed, or does a filter with 2.2 uF in total do it?
- [ ] No layout before `R339` has a part and the air temperature is known. nor before the heat sum holds and audit has agreed to it (coordinator)
- [ ] Question for Traco, not sent, Cam decides: what does the output do if regulation fails, and how much power does a shorted module draw?
- [ ] nogn: the head speaks when the panel is gone
- [ ] Not checked by audit yet: Traco's EMC note, module pinout and land, plugs, heat in place
- [ ] Does the module disturb the radio or the pack current meter? Input filter after Traco's advice
- [ ] Buzzer that sounds with the pack gone: not planned here, there may be room on the back
- [ ] Source in Loon in this folder (next), then audit checks pinout, land and plugs from it, then the row for `U63` in `CONVERTER_FAULTS.md` changes

Sources: Traco TMR 6WI (8 Oct 2026), its characteristic curves (page 11) and EMC note, TEN 8WI, TMDC 06 with its curves (page 9); SEFUSE catalog, 8th edition; TI TPS2553, TPS25947 (SLVSFC9C), LM5069, TMP390, TPS2490; ST TS420; nerv's `SECOND_BOARD.md`, `VALUES.md` and `nerv.loon` on `nerv-power-copper`; brake's `BRAKE.md` on `claude/brake-board`.
