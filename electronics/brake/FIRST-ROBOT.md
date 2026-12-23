# What is the simplest brake that's enough for the first robot?

**Brake, 2026-12-23, read by audit.** For Cam, asked by the coordinator. The first robot only ever runs in its overhead support. By hand (`support.ts`), simulated or read from makers' pages. Nothing is measured, ordered or asked from a company. rose's figures and nerv's answers are in.

**Audit: yes in principle for the first robot in its support, on these conditions. Not for free walking. No order and no power from this page.** Nobody within 1.5 m.

## In short
**One small brake channel on nerv, and a lab supply outside instead of the battery.** No brake board, no big capacitors, no battery and no open resistor plates in the chest. Today's board stays on paper until the robot walks freely. **Before that, one bench test decides everything: do the motors switch off at 60 V by themselves?**

## Why a brake at all
A motor that brakes sends energy back. Nothing takes it: the battery counts as 0 (hart, audit) and nerv's input diode blocks. From 48 V up to the motors' limit of 60 V, nerv's own capacitors take **0.04 J with the limb ports off, 0.14 J with four on** (next board, 58 and about 210 uF, nerv's estimate). Arms and legs moving at only 1 rad/s hold 0.8 J. A calm sit stays below that, because the windings burn nearly everything, but a firm stop or a push may not. So without a brake the robot could switch off in the middle of ordinary movements.

## How much comes back in the support
**Expected: practically nothing.** rose simulated it on 2026-12-23 (`body/sit/SIT.md`, `c89251b8`, 16 or more runs each, no motor measured):

| Case | With losses | No losses at all |
|---|---:|---:|
| Slow sit, the planned one | 0 J | 46 J, 23 W |
| Push while standing / in mid-step | 0 J | 3 J, 93 W / 13 J, 92 W |
| Leg fault, motors off, strap catches | 0 J | 0.5 J standing, 22 J in the slow sit |
| Every joint stops at once in a sit at normal speed | 0 J | 23 J, 60 W |
| **Upper limit, motors on, whatever they are told** | **1.7 J, 26 W** | |
| Upper limit in the fall after a fault, when the motors should be off | 59 J, 141 W | |
| For comparison: real fall, what today's board is for | 170 J, 780 W | |

**Why so little:** the joints turn slowly, and a motor's own winding burns more than it returns, unless it brakes very gently. So weak damping is the setting to avoid (rose: under about 2.3 N.m.s/rad at hips and knees, 1.2 at arms, 0.9 at ankles).

**Not in it:** fast arms, somebody moving a limb by hand while the drives are on, a motor with a broken drive, the makers' winding data being wrong. brake's sums by hand for bad luck, with every motor braking exactly the way that returns most: all joints at once at 4 rad/s 13 J and 180 W, dropped into the strap with 50 mm of slack 10 J and 280 W. **The channel is sized for these, not for what's expected.** With the drives off, a limb turned by hand at 10 rad/s makes 15 V at most, harmless.

**So could it do without any brake?** For slow sits alone probably yes. But about 0.14 J is all nerv can take, and the upper limit is 1.7 J. One quick arm or one wrong setting would be enough. A brake is cheap against that.

## The options
| | Brake in the chest | Bus at worst while it works | If it fails unnoticed |
|---|---|---|---|
| **0. No brake** | nothing | 60 V in about 1 ms at 180 W | that is the normal case |
| **1. Today's board** | 327 parts, 4 big capacitors, 4 plates, 2 plugs, 68 x 80 mm | about 56 V, up to 1,000 W | the other half goes on |
| **2. Small board of its own** | about 40 parts, 1 resistor, 1 plug | about 55 V, up to 430 W | bus goes to 60 V |
| **3. Small channel on nerv** | about 25 to 30 parts, 6 cm2 plus 2 capacitors, 1 resistor | about 55 V, up to 430 W, with the right capacitors | bus goes to 60 V |
| **4. Bought module inside** | ODrive 66 x 50 x 15 mm plus resistor | about 53 V | bus goes to 60 V. It stands only 58 |
| **5. Bought module outside, lab supply** | nothing but a cable | about 55 to 56 V with 5 m of cable | bus goes to 60 V. **Also when the cable comes off** |
| **6. maxon's module inside, in the battery's place** (audit's idea) | **doesn't fit** | about 54 V | bus goes to 60 V |

Part counts, area and voltages of 2 and 3 are guesses until someone draws them.

**What happens at 60 V, the same for 0 and 2 to 6:** the motors should switch off, and then they send nothing back. The robot goes limp and hangs in the strap. The makers' manuals only say that they report a fault. If they don't switch off, nerv's bus goes to 64 to 94 V, and nerv's protection takes only about 0.6 J. **So test 2 in `BENCH.md` comes first, for every option except today's board.**

## Option 3 in detail
- **On at about 53.3 V, off at about 52.6.** That's above a full battery (50.4), so the same channel also works with a battery later. It has to stay under 57.
- **Room: yes, on nerv's next board (90 x 135 mm), without growing it** (nerv, placed as boxes only, nothing routed). About 78 % full with the channel and two 47 uF capacitors, the same as with today's two brake plugs. The boards up to now have no room. The proof before every start adds about 0.5 cm2, ceramics about 1. Not counted yet: the resistor's plug.
- **Capacitors: nerv's two 47 uF cans plus about ten small ceramics** (2.2 uF/100 V, about 9 uF real in all at 50 V, nerv's estimate). **Then the channel has to switch within 2 us,** both on and off. `channel.ts`, by hand, worst corners, 336 W: **56.2 V at a motor's connector, limit 57.0** (audit), even if the cans have 1.4 ohm together. With 5 us it's 56.5 to 57.9, too much. The cans alone don't do it: their resistance is probably 0.35 ohm together when new and warm (a similar type, distributor's figure) and more in the cold, and until the switch comes back the motors' whole current goes through it. The 47 uF cans at the limb ports stay as planned and help a little, not counted. Down to 10 C in the room is enough for the first robot. Not in the sum: cable inductance, multisim runs it once the channel is drawn. Not read yet: resistance of nerv's cans in the cold, curves of the ceramics.
- **430 W, 7.9 A** with 6.8 ohm (decided by audit, 355 W were too tight). **The two sums side by side: 141 W by rose's simulation, with losses. 336 W by brake's hand sum, without any: 280 from the drop, about 56 from arms and waist. The brake is sized for the higher one.** The energy is small in both, 59 and 10 J, so nothing changes for the heat. At today's speed limit all joints at once would be too much. So the drives get a **limit of 4 rad/s** for the support. That's a program, accepted by audit because the 60 V cut-off sits behind it. In a drop the strap's jerk can still turn a knee at up to 10 rad/s, that is in the 280 W. **Not 240 W, though rose's 26 W with motors on would allow it** (audit): fast arms, a broken drive and wrong settings aren't in the simulation, and above the brake only the motors' own 60 V limit is left, which nobody has measured. The only reason to come back to it: no fuse found that carries the short pulses of about 8 A and still opens before the resistor gets dangerous. Then 12 ohm, but only with test 2 passed for every motor type used and the speed limit at 2 rad/s.
- **Heat:** 10 J warm a closed 50 W aluminium resistor by less than 1 K, and the frame not noticeably. About 50 x 30 x 16 mm. It's insulated all round, so no mica, no steel cover, no film to touch.
- **Two switches in series: not needed.** Yes from audit, with these conditions:
  - One stuck on makes 430 W. **A timer in hardware sets nerv's STOP latch after about 1 s, and that opens the breaker,** not only the ports. About 430 J by then.
  - The channel's own fuse opens before the resistor gets dangerous, shown by both sheets. No parts chosen yet.
  - **Resistor, wire, fuse and a stuck switch are watched all the time:** at rest the voltage at the switch is the bus voltage. If it stays 0, one of the four has failed. A normal braking pulse makes it 0 too, so only a lasting 0 counts.
  - **The channel still works after a STOP,** with breaker and ports off and the robot still moving. **Yes by the circuit (nerv):** the diodes from limbs, neck and waist sit behind the port switches, so nothing that opens comes between a motor and the brake bus. As long as the robot is plugged in, nerv's gentle charging also keeps that bus up after a STOP, about 6 V under the supply at 2.7 mA. **So the channel may draw 2.7 mA at rest at most.**
  - **Without any supply it has to wake up from the motors alone:** ready from 15 V of bus voltage, within 0.1 ms. At 336 W the bus takes 0.13 ms from 15 to 57 V (30 uF, by hand). To be shown once it's drawn.
  - The timer gets its own transistor beside nerv's 60 s backup timer, on the line that sets both STOP latches and opens breaker and ports (nerv: works).
- **Falls away on nerv:** 27 parts, among them both brake plugs and their contact checks. The diodes from the ports to the brake bus stay, and the gentle charging too: with a stuck switch the bus never comes up, so that shows before anything starts.
- **Falls away elsewhere:** the brake board, both plugs with cables and their contact checks, four big capacitors with wires and splash sheets, air coils, the hard-short trip, U20 and its program, the hot spot behind the battery's wires.
- **One fault is enough to be without a brake:** comparator, its supply or reference, switch, fuse, resistor or its wire. Switch, fuse, resistor and wire are noticed at once, the rest at the next start, by a short test. **That test has to lift the comparator's input, not drive the switch directly** (nerv), or it doesn't show that the channel really comes on at 53.3 V. A yes/no pin is enough to watch the switch, and nerv has free ones. The program ignores it while the channel brakes.
- **Acceptable in the support:** yes, **once test 2 has passed for every motor type used** (audit), because then it ends in the strap. Until then no untested motor type runs in the robot. **If a type doesn't switch off, it isn't allowed in the robot:** then it takes two brakes that don't depend on each other, or another motor. **Not acceptable for walking freely.**
- **Audit's conditions for drawing it (2026-12-23), the capacitors accepted in principle:**
  - One ceramic open: still 57.0 V at most. With nerv's ten that's about 56.4 V by hand, 0.9 uF real each.
  - The 2 us count from the voltage at the channel to current in the resistor, filter and switch included, over the whole temperature range. Measured once on every board.
  - The 9 uF are real ones at 57 V, warm and old, read from the maker's curve. Not read yet.
  - Before layout multisim runs it with cable inductance, 57.0 V at the motor's connector. In the same run: waking up from 0 V with the motors turning, and a STOP in the middle of a movement.
  - The timer gets its own start test: the input held high a little too long has to set the STOP latches. The short pulse of the normal test stays under 1 ms, so the lab supply doesn't trip.
  - **To solve while drawing (brake):** at the start only nerv's gentle charging feeds the brake bus. If the switch stays on there, the bus collapses and the channel loses its own supply long before 1 s. So the timer needs a supply that doesn't come from the brake bus, and its test has to work with the bus down.
- **Nothing open at nerv for this decision.** All of it is read from the circuit, nothing is simulated or measured.

## Lab supply instead of the battery (hart's idea)
- Good with every option: nothing in the chest that can burn for long, the stop and the current limit are where the person stands, 48 V leave more room than 50.4.
- **If the cable comes off in the middle of a movement,** a brake outside is gone too. The bus then passes 60 V after at most 0.14 J, so in 0.8 ms at 180 W or 14 ms at 10 W. **A brake inside, like option 3, keeps working.** That's why I prefer it to option 5. The robot then goes limp because it has no power.
- **maxon's DSR 70/30 outside is the way that needs no new electronics:** 53 or 54 V can be set, 475 W for a short time, about 397 euros, 180 x 103 x 26 mm. No tolerance stated. When too hot, it stops protecting. A good second choice, and useful on the bench.
  - **Inside, where the battery would sit, it doesn't fit:** it's 180 mm long, the battery's place is about 98 x 95 x 122 mm, 140 high with the shield's room (rose's drawing).
  - Its 8,800 uF hold about 10 J at 48 V. nerv's gentle charging through 2.35k can't fill them, the module itself draws 15 mA. A supply with a 1 A limit does it in half a second. On the brake bus they can't feed a short at one of nerv's ports, the diodes block, but they do feed one in their own cable, so it needs a fuse.
  - It reports faults only by two lights. Test before each run, motors off: turn the supply slowly up to 55 V with 0.5 A as the limit. The voltage has to stop at 53 or 54.
  - **nerv needs a square wave of at least 5 kHz as proof that the brake works,** or it doesn't start. The module doesn't make one, and a fixed generator would defeat the check. So it does need something new after all, with audit.
- **What nerv needs from the supply:** below 51.8 V, or it doesn't start (48 is fine). Its output must not be tied to earth. If it limits its current and drops under about 27 V, the breaker opens.
- **Without the battery its CAN messages are missing, and nerv doesn't start.** Nothing fakes them: nerv gets its own setting for the lab supply (audit, comes with the next decisions).
- **Audit's conditions for the supply:** its cable goes into the battery's connector, so both can never be plugged in at once. Isolated output, at most 60 V by design, its own cut-off for too much voltage at 52 V, checked with a meter before every connection. Its switch is the emergency stop for the person standing there, on top of nerv's own.
- **Current, nerv's estimate:** 11 A walking, up to 19 A sitting down. Slow movements should need less, nobody has a figure.
- Open: the missing weight of the battery in the chest.

## audit's other questions
- **What can burn, how close to the battery?** Options 2 and 3: one closed resistor, 430 W for about 1 s. With the lab supply there is no battery. Option 1: up to 267 C on the rail behind the battery's wires.
- **Which limits, and who keeps them?** Power: the resistor, hardware. Slack: the strap, a person sets it. Speed: the motor drives' own setting, so a program. If it's broken, the bus reaches 60 V and the motors have to switch off.
- **Weakest part on the bus:** the motors, 60 V. ODrive's module 58 V, maxon's 70. nerv's parts are rated 100 V and stand 94 for a moment, but its clamps conduct from 64 to 71 V and only take short pulses. nerv can't promise that they survive motors that keep feeding. Audit's line: at most 0.11 J from all motors together after 60 V.

## Checked and out
ODrive's Regen Clamp: right voltage (2.35 to 2.5 V above its input), but shown as sold out, only for 0 to 40 C around it, and it would sit in nerv's main current. Outside the robot it would fit. Pololu: up to 35 V. AMC SRST50: 50 V, below a full battery. Bigger capacitors alone: 10 J would need about 28,000 uF.

## Before the first run (rose)
One motor turned from outside with the bus voltage watched, to check the winding losses all of this rests on.

## Before free walking
All of today's board has to come back, with its tests. Its papers and audit's signatures stay as they are.
