# Does an unpowered motor slow a falling arm? Bench test (2026-12-22)

**One RS02, a drum and a weight. Not bought, not built, not run.** The [arm range](../study/arm-range/README.md) hangs on it: until it has passed, 60° outward and nobody near a raised arm stay in force. The first two parts need no power supply.

**Why the RS02 has to be checked (2026-12-24):** at a power loss the raised arm falls onto J2's bending tab. From 60 degrees the tab stays bent by 2.0 to 2.7 degrees if the motor doesn't brake at all, 1.0 to 1.6 if it brakes above 4 rad/s, 0.2 to 0.3 above 2 rad/s. From 90 degrees without braking it's 3.9 to 5.1. [Full table](../study/layout/SHEET.md). Until this is measured: one raised arm at a time, 60 degrees at most.

**Same day on the bench, motors in hand:** measure the depth of the threads, each from the surface the screw goes in at. RS02: nine M3 in front, six M4 in the output. RS00: six M3 in front, four M3 at the back, six M3 in the output. EL05: four M3 at the back, and the output. Write down the grade on J4's housing screws if it can be read from outside. Don't open anything.

## Set-up
- Motor clamped by its front face to a plate, the plate clamped to a bench or wall. Shaft level. The clamp has to take 4 N·m and 40 N, check it by hand with twice that.
- **Drum with 100 mm radius** on the output, cord wound on it. **4.1 kg gives 4 N·m.** A small drum would need 8 kg.
- The cord is longer than the drop and only hooked on, so it comes off at the end and the motor never winds it back up.
- Drop 0.5 m at most. The weight lands in a box with 100 mm of foam or sand. No higher than that: it brings 20 J with the full weight.
- A white mark on the drum, a phone at 240 frames per second. The motor's own encoder is silent without power.
- **Release:** a pin with a 2 m string.

## Keeping it safe
- **A closed box or cage around drum, cord and weight,** 1 m high, open only at the back for the camera behind clear plastic. A cord that snaps stays inside.
- **Nobody within 2.5 m while the weight hangs.** Eye protection. No hand, hair or sleeve near the drum. Never catch the weight.
- Hang the weight with the pin in and the drum blocked by a second pin. Take the second pin out last, from outside.
- **Small weight first:** 0.5 kg, then 1, 2, 4.1 kg. Go up only after the smaller one did what the table says. **If the weight isn't clearly slowed at 1 kg, stop there.** That already answers the question.
- Stop if the clamp moves, the cord rubs or the motor smells or gets hotter than 60 °C.

## Runs
Three times each. **a and b come first and need no supply.**

| | motor | needs |
|---|---|---|
| **a** | no power, input open | nothing |
| **b** | no power, **input shorted** with a short wire of at least 1 mm², firmly clamped, about 4 A flows. A loose contact looks like a motor that doesn't brake. **Supply unplugged and put away, input below 1 V on a meter first** | meter |
| a2 | as a, but `damper` set to 1 **and saved** before, see below | supply, USB-CAN |
| c | powered, not enabled, `damper` 0 and 1 | supply, USB-CAN |
| d | after the CAN timeout, `damper` 0 and 1. **The timeout is off by default:** set `0x7028` to 2000 (100 ms), save, read back | supply, USB-CAN |

**Friction comes along in step a** (rose, steps in `body/BENCH.md` once #192 is merged): input open, pull the cord slowly with a scale, both directions, well under 1.5 rad/s. Note the pull that starts it and the one that keeps it moving. The second one is part of the braking in every run, so subtract it before comparing with the table.

**`damper` is lost at power-off unless it's saved** (nerv). For a2: write 1, save with type 22, switch off and on, read it back, only then unplug. Otherwise a2 is just a again. Afterwards write 0, save and read back.
**Read `damper` once before a if a supply is there,** or else as soon as there is one. The default is 0, but a used motor may be set differently, and then a and b count only for that value.

For c and d the falling weight feeds power back, about 40 W at most (nerv):
- a diode in the plus lead from the supply, 10 A and 100 V
- behind it, across the motor's input, two 100 Ω resistors of 100 W in parallel on a metal plate. They take 46 W all the time and get hot
- supply at 48 V, limited to 3 A at first. Stop at 55 V

## What counts as passed
Settled speed, read over the last 0.2 m:

| weight | torque | **as calculated** | **still accepted** |
|---|---:|---:|---:|
| 1 kg | 1.0 N·m | about 2.2 rad/s | up to 2.9 |
| 2 kg | 2.0 | 2.9 | 4.3 |
| **4.1 kg** | **4.0** | **4.4** (0.44 m/s of cord) | **7** (0.7 m/s) |

- Faster than that with the full weight: not accepted, the range stays as it is and the choice goes back to Cam.
- **If a alone passes,** no relay is needed. The RS00 manual (4.2.5) promises "a certain damping force" when an unpowered motor is turned fast, but no speed or figure.
- At 4.4 rad/s the shorted motor turns about 18 W into heat for less than a second.
- Repeat with the motor cold, at 10 °C, and with the RS00 before J4 counts as covered.

## If J2 gets one RS06 instead of two RS02
**Only if Cam picks the slim arm. Not bought.** Passing with an RS02 says nothing about an RS06, so it needs its own test. **It's the same purchase as the friction test of rose's leg motor, one RS06 for both.**

- Same runs, same rules, same order. **Its one motor has to do the work of two, so the full weight is 8.2 kg on the 100 mm drum (8 N·m).** That lands with 40 J, so 200 mm of foam or sand. The clamp has to take 8 N·m and 80 N, check it with twice that.
- Weights: 0.5, 1, 2, 4.1, then 8.2 kg. If 2 kg isn't clearly slowed, stop there.
- **Other screws:** 8 × M3 on 82 mm in front, 8.5 mm deep. The drum sits on 6 × M4 on 24 mm, 6 mm deep. Output and fixed ring are flush, so the drum needs a spacer no wider than 37 mm.
- **Only runs a and b for now.** a2 as well if there's a supply. For c and d the falling weight feeds back up to about 56 W, more than the two resistors above take, so nerv has to size that first.

| weight | torque | as calculated | still accepted |
|---|---:|---:|---:|
| 2 kg | 2.0 N·m | about 2.2 rad/s | up to 2.9 |
| 4.1 kg | 4.0 | 3.0 | 4.3 |
| **8.2 kg** | **8.0** | **4.5** (0.45 m/s of cord) | **7** |

"As calculated" is weaker here than for the RS02: the RS06's winding figures come from the leg calculation, not from a measurement.

**Price and plug, public pages, 2026-12-22. Nothing ordered, nobody asked:**
- [Seeed](https://www.seeedstudio.com/Robostride-06-Actuator-p-6668.html): $210 plus shipping, one XT30(2+2) cable included. The page doesn't say whether it's in stock.
- [Robotics Center](https://www.roboticscenter.ai/store/product/robstride-06/): $312 plus about $67 shipping, in stock, 1 to 3 weeks. Cable not mentioned.
- Plug: XT30PB(2+2)-M on the motor, XT30(2+2)-F on the cable (RS06 manual, 2.3). The same as on the RS02.

## The 60 V test: a second motor, no weight
Proposed by the brake board, lymb and the coordinator agree (2026-12-22). **Rose hasn't answered yet, so the mounting and the speed aren't settled.** Drawn on paper, nothing built or bought. **No powered test before Cam has said yes to a supply.** **The runs above, without a supply, stay with the weight, 4 kg at most on an RS00.**

**Why no weight:** the drive switching off is what the test wants to see, and then the weight falls freely. After 0.5 m at 1.3 m/s to start with, it lands with 40 J (RS00, 7 kg), 75 J (RS02, 13 kg) or 144 J (RS06, 25 kg).

| tested | driven by | torque | by RobStride's figures |
|---|---|---:|---|
| RS00 | RS00 | 7 N·m | turning: 94 s |
| RS02 | RS00 | 11 N·m, 1 s at most | turning: between 10 and 20 s. At 13 rad/s (124 rpm) the RS00's curve ends at about 13 N·m, so 11 leaves some room |
| RS06 | RS02 | 17 N·m, 1 s at most | turning: 10 s, the curve allows it up to about 220 rpm |

**Layout, by hand:** two flat plates face to face, one motor on each, joined by four spacers. The torque stays between the plates. A coupling that forgives a small offset joins the outputs, a closed cover goes round it.
- For 34 N·m (twice 17) each output screw takes about 470 N (six M4 on 24 mm), the housing's M3 about 100 N each. For 14 N·m on the RS00's outputs (six M3 on 27 mm) it's about 170 N.
- The driving motor has its own supply, so the 60 V don't reach it.

![Cut through the motor pair](bench/motor_pair.png)

*[Drawing](bench/motor_pair.loon), do not make. Cut lengthwise, left through the output screws, right through the coupling's pins. Dark blue: motors, RS02 below as the drive, RS06 above. Grey: plates, 140 × 140 × 8 mm. Green and orange: the coupling's halves. Black: six 8 mm pins. Yellow: urethane sleeves. Light blue: closed cover.* No overlaps found in the drawing (0.6 mm grid). At 34 N·m each pin carries about 260 N, a sleeve 3.2 MPa. Another motor needs another plate and coupling half, the RS00's are in the same file. About 1.2 kg without motors.

**Screws into the motors** (audit, 2026-12-22: all right on paper at `dc6fb7a0`; lengths by the drawing, not measured). Depth counts from the output's own surface or from the motor's front face. No washers. **Measure every hole and every screw first:** at most hole depth minus 1.5 mm at an output, minus 1.0 at a front.

| motor | front | reaches in | output | reaches in |
|---|---|---:|---|---:|
| RS02 | nine M3 × 14 | 6.0 of 8 mm | six M4 × 10 | 5.0 of 7 mm |
| RS06 | eight M3 × 14 | 6.0 of 8.5 | six M4 × 10, hub 6 mm thick under the heads | 4.0 of 6 |
| RS00 | six M3 × 8, heads sunk 4 mm, raised ones would hit the hub | 4.0 of 5.5 (RobStride's STEP only) | six M3 × 8 | 3.0 of 5 |

- **RS06 with 4.0 mm of thread, at 34 N·m:** 470 N across each screw, 54 MPa in the screw and about 30 MPa where the thread presses. That holds with plenty of room.
- **Tightening is what the short thread limits.** By estimate it strips at about 2.7 kN if it's cut in aluminium, nobody knows the material. So by hand, about 1.2 N·m. The screws then carry the torque sideways, not by friction, so **check all of them for tightness after every run at full torque** (audit).

### Closed cover for the pair
**On paper, do not make.** Asked for by brake, 2026-12-23. **Audit, 2026-12-23: enough of a reason on paper for the RS00 marked B up to 13 rad/s** (at `f074d051`). That's not a release to make or run it. In the same [drawing](bench/motor_pair.loon). Checked on a 1.3 mm grid with the RS00 pair and with RS02 + RS06: nothing overlaps, and both layers are closed (cable holes aside).

![Two cuts through the covered pair](bench/pair_cover.png)

*Left: cut lengthwise, two RS00. Right: cut across, through the coupling. Red: steel ring. Light blue: clear box. Dark grey: base. Brown: bars under it. The other colours as above.*

| part | material | what it's for |
|---|---|---|
| ring round the coupling | steel tube 133 × 4, S235 or better, 23.8 long | lies loose between the two plates, the four spacers keep it in the middle (**now at ±53.5, not ±58**). 1.2 mm of play there and 3.5 to the base, because ordinary tube can be 0.7 mm off on the radius (audit) |
| box, five sheets | **polycarbonate, 6 mm,** inside 190 × 190 × 170 high | round both motors, above too. Never acrylic, it shatters |
| its edges | aluminium angle 20 × 20 × 3 | M4 with large washers, at most 60 mm apart, holes in the sheet 5 mm |
| base | 6061, 8 mm, 250 × 290 | the plates stand on it, two M4 each from below, 10 mm into their lower edges. The box is screwed to it |
| two bars under the base | wood or aluminium, 30 mm high, across the shaft | clamp the base to the bench above them |

**Cables go down through the base,** one 30 mm hole beside each motor, edges with a rubber ring, then out sideways under it. The coupling has no line to the outside at all: ring, plates and motors close it. From the motors a line leads through the holes only onto the bench. The load box has to stand right beside it: about 180 of the 300 mm of lead are used up by then.

**Why the ring holds the coupling:**
- **Flying bits are harmless.** The coupling is 32 mm in radius. At 14 rad/s a piece leaves at 0.45 m/s, and at the drive's no-load speed (43 rad/s) at 1.4: 0.14 J for 150 g.
- **What counts is a piece that jams while the motor pushes.** 7 N·m at 32 mm are 220 N: 71 MPa in the ring. The RS00's peak of 14 N·m gives 142 MPa, the RS02 with 17 N·m 172. Steel yields at 235. Beyond that it bends, by hand it gives way at about 1,000 N. **A wedge can push harder than that.** Then the box is still outside it.

**Why the box holds a bursting capacitor:**
- **Measured by others** ([Mewes and Trapp, 2000](https://portal.ciop.pl/CIOPPortalWAR/file/72548/2013121202733&R2000-V6-N4-str507-520.pdf), table 3): a blunt 100 g steel cylinder, 20 mm across, is held at 85 m/s by 4 mm of polycarbonate and at 100 m/s by 6 mm. That's about 360 and 500 J. New sheet, 500 × 500 mm, held in a frame.
- **The most a can could bring, by hand:** its whole inside filled with gas at 4.5 MPa, all of it turned into speed. 4.5 is a guess, three times the highest vent pressure I found (1.3 ± 0.21 MPa, one patent). Plus brake's 0.7 J.

| can | energy at most | what 6 mm holds, scaled down to the can's width |
|---|---:|---:|
| 13 × 25 mm (50 µF) | 25 J (audit's sum, mine was 22) | about 210 J |
| 18 × 36 mm (150 µF) | 68 J (audit's sum, mine was 62) | about 400 J |

- **So a factor of about 6 to 8, but not proven** (audit accepts the scaling as an estimate)**:** the scaling is mine, our sheets are smaller and screwed, and a sharp splinter goes through more easily than a blunt cylinder. The motors' own housings aren't counted. Nobody has measured how hard a lid really flies.
- **Pressure:** the same gas raises the box by at most 3 kPa, about 145 N on the largest sheet. The box isn't airtight, and that's right.
- **A battery fire or a hydrogen flash is not covered.** There's no battery in this test.

**Heat:** RS00 at 7 N·m loses about 50 W (from brake's 26 W at 5 N·m). Two motors for 1 s every 2 minutes are 0.9 W on average, and one run warms a motor by about 0.3 °C. Even 10 W all the time would warm the box by only about 8 °C. For the bigger pairs this has to be calculated again. **No long runs under this cover.**

**Rules for the sheets:** no threadlocker, oil, brake cleaner or solvent near them, polycarbonate cracks from it (the same study saw old, oily sheets break into pieces). Look for cracks at the screw holes before every test day. After any hit: new sheet, new ring.

**Audit's conditions:**
1. The motor's capacitance is measured first (#236). **More than 150 µF, or a can bigger than 18 × 36 mm: calculate again before the run.**
2. **If anything pops or smells:** supply off, brake's waiting time, air the room, then open. New sheets and a new ring afterwards.
3. **Only the RS00 marked B.** Every other pair goes to the coordinator with its own numbers.

**Not covered:** the capacitor inside the load box (its metal lid), smoke, and anyone who opens the box too early. Brake's waiting times stay.

**If the driving motor doesn't stop:**
- **Hardly any energy is stored:** about 2 J at 13 rad/s, 5 with the most cautious guess for the rotors. If it ran away to its no-load speed (43 rad/s) it would be about 18 J, 55 at most. RobStride doesn't publish the rotors' inertia, so **measure it first,** by timing a run-up at a small known torque.
- **What counts is the power it keeps pushing in:** 17 N·m at 13 rad/s is about 220 W, for as long as it runs. So it has to be cut, not waited out.
- **Four limits, each on its own:** its supply's current limit, set just above what the run needs. Torque limit `0x700B` and speed limit `0x7017`, a bit above the test speed, written and read back. **The manuals name `0x7017` only for position mode (CSP), and this test runs in speed mode. So it doesn't count until a test at 3 rad/s has shown it acts** (limit 2, command 3, output free). If it doesn't, the program watches the speed and ends the run. The motor's own timeout, `0x7028` = 2000 (100 ms, **off by default**), so it stops when the computer does. And a run of 1 s at most, ended by the program.
- **One switch in reach cuts the driving motor's supply,** by hand and without any program. **It may cut both supplies at once** (brake, 2026-12-22): the load box feeds itself from the bus as long as the motor turns. **What must never be interrupted is the lead from the tested motor to the box:** no switch, no fuse, no loose plug. By calculation the box takes the 220 W for a minute.
- **First run without a tested load:** the switch, then the timeout, each has to stop the drive at 3 rad/s before anything faster.

**Above 13 rad/s** (checked on paper up to 20 rad/s, 2026-12-24; **not released,** needs a new written yes from the coordinator and Cam's):
- **Test speeds:** 16 rad/s, the RS00 pair 18. Limits 17 and 19, checked at 3 rad/s first. The manuals don't say how accurate the speed reading is.
- **Cover, plates, screws and coupling hold.** 150 g fly off with 0.03 J at 20 rad/s. Stored: about 5 J, 12 at most, 65 at runaway. Torque is what loads the plates, and it stays the same.
- **RS00 driving an RS02: 10 N·m at 16,** not 11. The curve gives 11.9, a motor at the low end of its tolerance 11.0. The other pairs have enough.
- **What still limits the drive without a program:** its own timeout, torque limit plus supply limit, the hand switch. **None of them limits the speed.** Against a runaway there's the program's speed watch and the hand switch. The load box's relay doesn't count for that, it only trips during and after the short test window.
- **RS02 as the drive:** the manual gives 0 to 14 N·m for `0x700B` but 17 in another table. Read back. If it stays at 14, the RS06 is tested with 14.
- With the run-up a run takes about 2 s, the maker allows 10 s at full torque.
- **A sudden jam of the coupling isn't calculated.** That's one reason for where people stand, below.
- The EL05 has no plate and no coupling half yet.

**Rules as for every powered bench run** (coordinator): nobody in the plane the coupling turns in, nobody in line with the shaft or the box. So everyone stands off to one side at an angle, at least 2 m away, behind something solid, until both supplies are off (agreed with nerv, 2026-12-24). Cover closed before power, eye protection. Motors off, supply unplugged and below 1 V on a meter before anyone opens the cover.

## Can it be decided without a motor?
**No.** Read 2026-12-22: RobStride's manuals and product page say nothing about reverse-polarity protection at the input or give a braking figure, and a search found no teardown and no measurement by anyone. The manuals do name the power transistors, and six plain transistors would let current back through. What sits between them and the plug isn't shown.
**Two RS00 are already here (2026-12-22), and they can tell part of it without buying anything.** They're called A and B. **Use B for the runs with the shorted input,** it's the one we risk (brake). Friction comes from `body/FRICTION-TEST.md` (#236), its second reading b. Runs a and b show whether an RS00's input lets current through without power, and how hard it brakes. That counts for J4, and for J3 if the slim arm is picked. **It says nothing certain about the RS02 or RS06.**
- **By hand first, no supply and no weight** (2026-12-23, not run): motor clamped, a bar about 20 cm long on the output, screws at most 3.5 mm in. Turn slowly, then swing it at about one turn per second, once with nothing plugged in and once with plus and minus joined, only the two big contacts. Slowly both should feel the same. Fast and shorted it should take about 3.5 N·m more, 17 N at the end of the bar. If it's as hard with nothing plugged in, the motor brakes by itself (manual 4.2.5). No difference anywhere: no weight test needed.
- **Pass mark, set before any result, stricter since 2026-12-23:** input shorted, 2 kg on the 100 mm drum on top of the weight that just makes up for friction: at most **4.5 rad/s**, all three runs. As calculated it's about 4. The 6.3 from before stood for half the calculated braking, and with bare metal stops that isn't enough: J1 would get up to 125 N·m, the arm may feel 80. **The RS02's 7 rad/s in the table above has the same problem** and gets a new figure before that test.
- Friction comes off first because it may be as large as 1.5 N·m. **Never more than 4 kg in all,** no supply at any step, weight in a closed box, 1.5 m of distance is enough here (coordinator).
- Front: 6 × M3 on 50 mm; drum on 6 × M3 on 27 mm, at most **3.5 mm** deep (was 4), counted from the output's surface. Measure the holes first.
