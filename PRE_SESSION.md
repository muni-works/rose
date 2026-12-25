# Before a session: tick every box

**No session at all right now: there is no valid support.** The bow and lugs that box 5 speaks of are dropped (Cam, 2026-12-23), a handle for a hoist replaces them and isn't drawn yet. Box 5 and the arm limits in box 7 get rewritten for it.

**For the first mini, under its overhead support, with motors that may switch on. One box you can't tick: no session.** Nothing here has been tried, because no robot is built yet. Written for the robot as planned on 2026-12-23: bought 48 V pack, one nerv board, motors only.

Print it, one sheet per session. **Two people at least:** one at the stop button and the winch, one at the battery cut-off.

## What must exist first
Once, not per session. Until all of it is ticked, there is no session at all.

- [ ] **The support** is built and has passed steps 1 and 2 in [`SUPPORT.md`](mini/SUPPORT.md). Every part is rated for 2,000 N, no steel cable or chain.
- [ ] **A stop button on a cable** that stays pressed until it's turned, reaching outside the circle in box 11.
- [ ] **A separate battery cut-off** in the pack's lead, outside the robot, that can break the full current at 58 V DC.
- [ ] **Every motor's torque limit and joint limits are written into the motor and read back.** No motor is enabled otherwise. Hip and knee 26 N.m, waist 8.5. Hip yaw (45 degrees each way) and ankle roll (20 each way) have no metal stop, only this limit.
- [ ] **nerv's first power-up is done,** with every step in its status page passed (`electronics/nerv/STATUS.md`).
- [ ] **The metal of the RS06's turning disc is known,** line 14 in [`RS06.md`](shared/motors/RS06.md), and strong enough for its M4 threads. Four joints per leg hang on them. **Until then the robot never stands on its legs without the hoist.**
- [ ] **Before the robot ever leaves the hoist:** a straight arm hitting the floor is solved, together with free falls. In simulation that hit puts up to 6 kN and 316 N.m on the shoulder. Chest and shoulder are sized for 199 N.m. **Today's metal isn't made for it. Open.**
- [ ] **All metal of the robot is joined,** measured as in [`BENCH.md`](mini/BENCH.md), section 8.

**Only for walking on the battery:** the program keeps everything under 28 A, worked out again every 5 ms, and under 15 A on average over any 1 s. Written, read back and tested.

## Battery cut-off open, nothing has power
- [ ] 1. **Cables:** none is bare, half-assembled, pinched or rubbing. Every new or repaired cable was checked for shorts, each pin against every other, before it was plugged in. All plugs sit tight.
  - **No open contacts where a hand or the head is missing.** Battery unplugged first. **An arm without a hand:** cover its contacts, or that arm's port stays off the whole session. **A neck without a head: always cover it,** its 16.8 V (the head has its own battery, charged over the neck) is there as soon as the battery is in, with every port off too. The cover doesn't conduct and can't fall off.
- [ ] 2. **`Q1` on nerv, two readings.** nerv's program can't test it. **nerv's `J2`, the plug to the head's module, has to be out.** **Needed:** lab supply at 15 V with a 0.5 A limit, meter, test cable (XT60 to two banana plugs, polarity checked before its first use).
  - Stop button pressed, battery unplugged from nerv for at least 10 minutes, front cover off. Test cable into `J1`, supply not connected yet.
  - **Point A:** plus of the test cable. **Point B:** upper metal end of `F2`, the big fuse to the right of the battery plug. A and B to minus: both below 5 V, otherwise wait.
  - **First reading,** supply not connected, meter on diode test. Plus on A, minus on B: **0.3 to 0.7 V.** The other way round, after up to 30 s: **open or above 1.5 V.**
  - **Second reading,** supply connected and on, meter on DC volts. B to minus: about 15 V. Then plus on A, minus on B, for 5 s: **below 0.05 V is good.** 0.05 to 0.3 V: clean the contacts, repeat once. Still there, or above 0.3 V: bad.
  - Write down all readings. **Anything else: no session, board out.** Afterwards supply off, test cable out, and only then the battery.
  - **After a port trip: no session until that port was checked with the meter,** by the steps and the replacement rule in nerv's `STATUS.md`. **After a dead short at a port both of its transistors and its chip get replaced, even if they measure good.** Only exception: the port was already on, and the short is known to be farther than 30 cm from the plug. If the cause isn't known, it counts as a dead short.
  - The limits come from data sheets (nerv). They get checked on a board known to be good at the first power-up.
  - **Before the first power-on, and after any fall or pulled plug: also the four motor ports,** all motor plugs and the computer's plug out. Two readings per port, each **open or above 1.5 V.** A dead second transistor shows no other sign. Steps and probe points: "Meter check of the port transistors" in nerv's [`STATUS.md`](electronics/nerv/STATUS.md).
- [ ] 3. **Hip arms checked for cracks,** if due: after 10 minutes of walking, after 1 hour, then every 5 hours, and after every fall or drop. Magnifier and dye, at the inside corner between leg and foot.
- [ ] 4. **After a fall, a new knee motor or new knee bars:** the zero of both knees is set again, [`KNEE-ZERO.md`](mini/KNEE-ZERO.md). **After a fall or a repair:** screws tight, nothing bent, all metal still joined. **Arms:** [the checks after every fall](mini/arm/study/layout/SHEET.md#checks-after-every-fall), the thin wire after J4 included. **After a fall with a raised arm also the play at the waist:** no more than when it was new ([line 13](shared/motors/RS02.md)). More play: no more raised arms.
  - **Bars at the hip and the ankle side: all six are in,** none missing, none squashed. Without the one at the hip's forward/back stop the metal behind it doesn't hold. **After any bar was changed, measure what sticks out:** 11 mm at the hip, 9 at the ankle side and at the knee's second place. The 14 mm bar has a coloured band. A 16 at the ankle side only shows while walking.
  - **No screw is missing at the ring in front of each hip-pitch motor,** all paint marks in one line. The two lowest holes are empty on purpose. (For the new legs and pelvis, not drawn yet.)
- [ ] 5. **Support:** wheels locked, 0.8 m clear all round, main strap and second strap on, no strap touches the head. Both pins of the bow are in, with their split pins. **Don't lift the robot by the head.**
  - **All eight lug screws are tight:** the paint mark across each head and lug is in one line. If not: no session until it's tightened again (outer pair 7 N.m, inner pair with the flat heads 4) and marked anew. Both straps hang on them.
  - **Slack: at most 50 mm. More than 50: no session.** Measured before every session, standing upright with the legs straight, and again after every change of strap or hoist, even a small one.
    How: feet flat on the floor, legs straight. Raise the hook slowly until the load cell first shows 20 N, the feet stay down. Clamp the stop on the hoist's mast right under the hook's carriage. Lower the hook until the **gauge** just fits between the two: a metal bar 40 mm long, with a 50 mm bar on the same chain. **The 40 fits, the 50 doesn't.** No tape measure by eye. Do this before the feet leave the floor for the first time.
    Why so strict: with 100 mm a straight hanging arm hits the floor in a fall, and the shoulder isn't sized for that (simulated). The other parts are sized for 100
  - **Stretch of strap and hoist together: at most 10 mm under the robot's own weight.** More than 10: no session. Measured before the first session and again after every change of strap or hoist, even a small one.
    How, two readings, added up:
    - **Strap:** a mark on the hoist's hook and one on the strap's lower end. Measure between them with the load cell at 20 N and the feet on the floor, then again with the robot lifted a few cm, **motors off, nobody under it.**
    - **Hoist:** without the robot. The hoist stands still, the height of the hook's mark is read against a fixed stand on the floor. Hang 27.3 kg of weights on the hook, don't move the hoist, read again
    In simulation, with 60 mm of slack and a hard floor, 9 mm of stretch puts 154 N.m on the shoulder when a hand hits the floor. 27 mm puts 276 on it, and it's sized for 199
  - **Strap: short, low-stretch polyester or a chain, rated for at least ten times the worst pull.** The worst pull in simulated falls is 2.4 kN with a very stiff strap, so **at least 24 kN**. Not ordered. This changes the older "no chain" rule and the 2,000 N per part in [`SUPPORT.md`](mini/SUPPORT.md): **open, the parts of the hoist have to be checked again at 2.4 kN**
  - **Held squat:** none, the load cell shows a pull. Knees bent at most 80°.
  - The second strap is 0.3 m longer and doesn't count as slack. Squat tests with their own written procedure and a dummy head may differ while the robot moves.
- [ ] 6. **Floor flat and level** over the whole area where the robot stands or can fall. Lay a 1 m straightedge everywhere: **no edge, rug or cable over 2 mm,** the stop cable neither. Slope at most 1°. In simulation the robot tipped over with 5 mm under one heel on a 3° slope.
- [ ] 7. **Hands and arms:** for tests in the support the hands are empty and the upper arms at most 20° forward, or the elbows straight, so that the bow can't hit them. **For a test with a raised arm:**
  - **one arm only,** the other hangs
  - not before the new chest and waist parts are built and measured, the first RS02 has passed its brake check, and the coordinator has said yes in writing. Until then raised arms are tied down or left off, and no arm goes more than 60° outward
  - only in the support, or seated without it as in [`MINI-TO-WALKING.md`](mini/TO-WALKING.md), "Testing a raised arm". With its own written procedure: bow and lugs of the support are in the way of a raised arm, some poses touch from 75° on ([`SUPPORT.md`](mini/SUPPORT.md))
  - **no arm above 60°, forward, back or outward, on any robot. Not under power, and not lifted by hand and let go,** also not in this support or seated. Two arm parts don't hold a drop from overhead yet ([why](mini/arm/study/layout/SHEET.md#every-part-against-every-stop)). **The robot hangs upright on the hoist, less than 10° of lean before an arm goes up. If it leans more, the arm comes down first.** If the power goes with an arm above 60° anyway, that counts as a hit: checks as after a fall. Coordinator, 2026-12-24. This comes before every other line here that would allow more
  - **with the new legs raised arms stay closed on the hoist too:** in simulated falls they put up to 249 N.m of tilt on the shoulder without touching a stop. Chest and shoulder plate are sized for 199. J2's stop would also see 9.1 J, and its limit is 8
  - **nothing in the hand of an arm raised above level**
- [ ] 8. **Charger out. Charge only with the battery cut-off open:** nothing on the robot notices a charger. **Stop cable plugged in,** hanging free from the frame with a loop of slack.

## Cut-off closed
**The motors switch on for the first time in box 12, so box 11 comes before it and stays ticked until the end.** After every start nerv only arms once the stop button was pressed and turned back.

- [ ] 9. **Battery** charged for the session. The robot sits down and switches its motors off at 42 V at the latest. **Battery or bench supply at 44 V or more, otherwise the ports stay off.** That's intended, not a fault.
- [ ] 10. **Limits read back:** the program shows the torque and joint limits of every motor, and they are the ones above. **Again after every power-up:** the motors forget a limit written this way when the power goes. **J7 and the hand: 2.5 N.m,** before either is switched on ([why](mini/arm/study/layout/LIMITS.md#current-before-j4-is-powered)).
- [ ] 11. **Nobody within 1.5 m of the feet,** in any direction, as long as the motors can switch on, the person with the stop button included. **2.5 m from the shoulder** if anything is in a hand. **Nobody within reach of the head,** also with the motors off: without power it can drop to its stop and squeeze a finger.
- [ ] 12. **Battery cut-off** pulled once with the motors holding a small load, the strap tight: they lose power. Close it again. One person stays at it and does nothing else.
- [ ] 13. **Stop button,** pressed once with the motors unloaded and the strap tight: they lose power and stay off until somebody turns the button and starts again. Pull its plug once: the same. Again after every plugging in and after 4 hours.

| Date | Robot | `Q1`, all readings | Minutes walked since the last crack check | At the cut-off | At the stop button and winch |
|---|---|---|---|---|---|
| | | | | | |

## Something goes wrong
**Press stop.** The robot drops into its support. If it still has power, open the battery cut-off. **Nobody reaches into the robot or for the pack.** After a fall it stays off until a person has checked it (boxes 3 and 4).

## Afterwards
1. **Arms down first, then motors off.** On every normal stop the program lowers the arms before it cuts the power.
2. The robot stays in its support, sitting too. A sitting robot is never left free.
3. Open the battery cut-off.
4. Write down the minutes walked.

**The battery normally stays in** and charges through the socket. Taking it out: [`CHEST.md`](mini/body/CHEST.md), "Taking the battery out". **That and taking the head off need a hand near the neck, so not yet with a head on:** something has to hold the head and the trunk first, and neither is built ([`SUPPORT.md`](mini/SUPPORT.md)).
