# Neck: two contacts per pole and a shake test

Plan for skul, rose, gryp and nerv (coordinator, 2026-12-22), with the answers from gryp, nerv and skul. **On paper. Limits marked "proposed" are mine. Nothing is ordered or built.** This page has the limits; gryp's `CONTACT-TEST.md` will point here.

**Why:** a break in the neck can switch off the head's supply from the body until a person comes. The head keeps three LFP cells (Cam, 2026-12-22, [HEAD_LFP.md](HEAD_LFP.md)) and runs on for some minutes, but the robot has to stop walking and sit.

## How long a break may last

**About 0.045 ms. After a longer one nerv keeps the 48 V off until a person comes, and the head lives on its cells.**

| What opens | How long | What happens |
|---|---|---|
| one or both **seat wires** | from about 0.045 ms | nerv cuts ports 5 and 6 in hardware, for good |
| **both 48 V contacts** | up to about 0.05 ms at 48 W, 0.1 ms at 20 W | nerv: nothing |
| **both 48 V contacts** | longer | our 16 µF refill, nerv's breaker takes that for a short and stays off. It trips at 7.0 to 9.1 A, and a drop of 2 to 2.5 V is enough |
| **both 48 V contacts,** our side alone | 0.23 ms at 48 V, 0.12 at 40 V, 0.07 at 36 V, 0.04 at 33 V | at 50 W `U32` may switch off at 28.9 V **[C]**. The cells take over |

nerv's figures are from the drawing, not simulated or measured. So count every break from **0.01 ms** up, seat contacts and 48 V contacts separately. An ordinary data logger misses them.

## With the cells in the head

- **The computer doesn't restart** at a break of any length, as long as the pack is good. So the limits above no longer decide about a fall.
- **But each break over the limit ends the walk:** no 48 V, about 12 minutes at 47 W (hart), then a person has to switch on again. The head ends the step, puts the feet together, sits and reports it.
- **A break shorter than the limit** isn't noticed by anyone. Count them anyway, they show wear.
- **A single short break must not end the walk** (coordinator). For that:
  1. **nerv: a slower seat filter.** The coordinator agrees, the audit has checked the times, not drawn yet. 470 nF on `SEAT1`, 390 nF on `SEAT2`, 5 %: **a single break up to 1.0 ms passes,** off after 3.3 ms at the latest. With one ground wire broken only about 0.4 ms pass. **Many short breaks add up:** it needs about 11 ms to recover, and 1 ms every 10 ms only just holds with typical values, not at worst. So **record the time between breaks as well.** The audit has another idea with a faster cut-off, and this test decides between the two.
  2. **The 48 V refill may not need anything new.** nerv counted with 1 µH and 0.12 Ω between the plug and our 16 µF. **There's more in the way: `L11`, 15 µH with `R912`, 4.7 Ω, beside it, then `U32`.** `U32` cuts at 3.6 to 5.9 A, nerv at 7.0 to 9.1 A **[C, by hand]**. So `U32` should open first and nerv's breaker stay closed. Only about 1 A of margin, and it depends on microseconds: multisim has to show it.
  3. **Then `U32` stays off after a refill of more than about 10 V.** With a good pack `U36` can release it: `SW_HOLD` low, then high again, one short pulse. Three tries, as today. The rule isn't written yet.
  4. **The head walks on through a gap of up to 1 s** if the pack is good and enough charge is counted. Longer: finish the step, sit. rose and nerv have to agree.
- **What 1 s and 5 s of capacitors would have changed** (coordinator's question, no longer needed): neither would have bridged a break as drawn, because nerv's breaker stays off. They'd only have given 1 or 5 s to save.

## Two contacts per pole

- **Two for +48 V and two for ground,** Mill-Max 0853-0-15-20-82-14-11-0 (gryp). All four with their own wire up to `J800`, **not joined at the plate** (skul). The plug has two contacts for each already (1 and 7, 2 and 8).
- **One alone has to carry the full 2.1 A,** at the end of its life. gryp's estimate for a worn, enclosed pin is 4.8 A. Not measured.
- **As planned today both pins of a pole would probably break together** (gryp): same pin, same depth, 4.5 mm apart. Two ways out:
  - **Different depth,** for example 0.9 and 1.4 mm. gryp plans it into the mini. **SEAT opens first only when turning** (gryp, corrected): at least 7.6° before the first 48 V pin, 5.7 ms in the worst case, about 4.8 with tolerances. *Pulled straight apart:* about 0.1 mm, count it as nothing. *Tipped like a hinge on the SEAT side:* both 48 V pins open first, under load. That takes broken claws, lugs or lock. gryp tries to put one SEAT pin beside the 48 V pins.
  - **Different sides of the plate.** Helps only against a tilt across that line, so front and back for each pole, or four at 90° with the poles crossed (skul). Needs new pockets in rose's plate. gryp would do it only if the test shows both breaking together.
- **Two separate ways up to this board (gryp and skul, 2026-12-22, planned, not drawn):** 48 V and ground each run in two strips through the neck, so one tear makes no arc. Each half has to carry the full 2.1 A by itself.
  - *One plug is enough electrically:* `J800` has two contacts for 48 V (1, 7) and two for ground (2, 8), and the wires stay apart up to there. Two plugs only if the wires have to arrive in two places. Room for a second one isn't checked, decide before the new placement.
  - *Measured in all four wires:* 20 mΩ in each, before they join on the board. 88 mW in one at 2.1 A, 3 mV in each at 15 W **[C]**. **A dead half reads zero while the other carries everything,** for 48 V and for ground. That finds a dead contact, a loose pin and a broken trace. A worn contact shows only roughly. Ground on the board then sits up to 42 mV over the plate, in the worst case.
  - *It needs a load,* about 15 W, so the check runs once the computer is up and before the motors are released, then all the time.
  - *The Orin reads it,* nothing here has to be fast. A missing or impossible reading counts as a dead half.
  - *Reaction:* no stop in mid-walk. The head reports it, keeps it stored through a power cut, and the next start isn't released until a person has confirmed the repair. **nerv has to refuse the motors then,** the head alone can't.
  - *Between the first and the second tear nothing protects.* So the walk should end at the next good moment, not go on for hours.
  - *Parts not picked, about 50 mm² **[E]**.*
- **One dead contact must not stay hidden:**
  - **At service:** each path measured with a four-wire meter from the pulled head plug, head open, to a point behind the neck. Includes about 17 mΩ of wire; a pin is 20 mΩ at most when new. A dead one shows clearly, a worn one poorly (gryp).
  - **With the head closed (skul would prefer it):** the four current measurements above.

## Shake test

1. **Set-up:** real chuk plates, springs and cable. **A solid bolt instead of the mini's break bolt,** which gives way at 5.7 to 6.7 N·m (gryp, calculated). **The real leaf springs, and at least once more than 3.8 N·m of tipping, but not over 5.7:** only then do the plates open, by 0.15 mm, 0.25 at worst (gryp). 36 V and 48 V, load 2.1 A constant and with steps from 0.6 to 2.1 A.
2. **Weight:** 1.30 kg, balance point x -10, y -1, z 84 in head coordinates (skul, calculated). Again with about 0.9 kg: a light head can shake at another frequency.
3. **Measure** each of the four power contacts and both seat contacts by its own voltage drop, plus the voltage at `J800`. A comparator with a counter for each, set to 0.01 ms, and a scope that keeps the worst break. **Count separately when both of a pole are open at once.**
   - **Service socket at the neck plate** (rose's place, nerv's conditions, 2026-12-22), 12 contacts: both sides of each of the four power contacts, `SEAT1`, `SEAT2`, `HEAD_EN`, and a second ground from the head's side. **Only for measuring, never for feeding anything in.** That has to stand beside it. Covered when not in use, 0.5 mm between bare pads.
   - **In each line two 47 kΩ in series,** right at the contact. A slip to ground then leaves both seat wires in nerv's window, a slip to 48 V switches off. Not more than 100 kΩ, and the amplifier right at the socket: 100 pF of cable already cost 0.01 ms.
4. **Pins:** new, after 5,000 and after 10,000 head changes with the real slide and power off (gryp), dusty, and once with one contact of each pole taken out.
5. **Movement:** rose's planning values, guesses and hand sums, no simulation of the mini yet: **walking 0.5 g, mostly up and down; hard step or stumble 2 to 3 g for 20 to 50 ms; caught by the support 4.5 to 6 g, mostly upwards.** Test at 1.5 times those *(proposed)*, in all three directions, head turned to its end stops too. **One run at the nod end stop, hanging down:** the weight then pulls on the plates (skul).
6. **How long:** one hour for each direction and state of the pins *(proposed)*. That's 3,600 steps at one a second (rose, planning figure), far too few for the target below. **To show the target: 3 million steps' worth of jolts, without a break.** At 25 jolts a second that takes about 33 hours.
7. **Temperature** of every contact at 2.1 A through one pin, at 40 °C around it.

The maker promises no break over 1 µs at 20 g and 50 g shock, for one new pin pressed straight (gryp). That says nothing about our plates.

## Result

| What was seen | What follows |
|---|---|
| Single power contacts break, both of a pole never together for 0.01 ms or more, seat contacts neither, `J800` stays over 34 V | passed |
| Both 48 V contacts of a pole together, 0.01 ms up to 1 ms | springs, depth or places first, repeat. If it stays: `L11` and `U32` have to carry it, see above |
| A seat contact, 0.01 ms up to 1.0 ms, one at a time | passes with nerv's new filter, not with today's. Springs, depth or places first all the same |
| Longer than 1 ms after that | the neck isn't fit for walking. The cells keep the head alive, but every such break ends the walk |

**Passing once doesn't prove "never".** No break in N hours only says that breaks are rarer than about once in N/3 hours (95 %). **rose's proposal: less than one break in a million steps,** shown by none in 3 million. **Agreed (coordinator, 2026-12-22) as the goal before the robot walks freely. For first tests in the support none in 300,000 is enough,** about 3.5 hours at 25 jolts a second. **Without the overhead support a single break must not matter at all** (rose): that's what the cells are for.

## Still open

| From | What |
|---|---|
| rose | how long the support's jolt lasts, the service socket at the neck plate, all values again once the mini is simulated |
| gryp | whether opposite sides fit, one SEAT pin beside the 48 V pins |
| skul | weight of the pro's head |
| nogn | refill current into the 16 µF |
