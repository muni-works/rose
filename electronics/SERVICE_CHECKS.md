# Service checks: faults that nothing else finds

**Before each session, look at the list at the bottom. If a check is missing, failed or older than 3 months, the robot isn't switched on for a session.** No exceptions (coordinator).

**Overdue, and you need the robot today? Then do the check now.** The steps are below and need no lab:

- **Heat switch:** the robot in its support and access to the plug in the module's tray. Two waits of 10 minutes, so plan at least half an hour.
- **5 V cut-off:** done together with the heat switch, while the protection board's tray is open anyway. Needs the test lead with two buttons.
- **Gas latch:** the robot in its support. Nothing is opened.
- Passed: write it in the list, and the session can start. Failed: the part named in the step is swapped and the check done again.
- **Nobody there who may open the robot, or the service function is missing: no session.**

**Panel and panel supply are retired (Cam, 2026-12-23), so none of the checks below applies to the first robot.** "Gas latch" moves to nerv and only counts for a robot with a cell in its head. New hidden faults, on nerv for example, get their check here once they're known. The three checks stay as a pattern.

This is point 1 of [`../PRE_SESSION.md`](../PRE_SESSION.md).

All of them look for a protection part that has died without any sign in use. The boards are on paper so far, so nobody has tried these steps yet.

| Check | Finds | Applies to | Due |
|---|---|---|---|
| **Heat switch** | the panel supply's switch-off by heat is dead | every robot with the panel supply | first power-up of a board, after every opening of one of its two trays, every 3 months |
| **5 V cut-off** | one of the panel supply's two cut-offs for too much voltage is dead, or it doesn't stay off | every robot with the panel supply | together with the heat switch |
| **Gas latch** | the blowers would start again during gas | only robots with a cell in the head | before first use, after any work on the panel, every 3 months |

For all: robot in its support, motors never armed. **The person who opens the robot unplugs the battery first and waits 10 minutes.**

## Heat switches: is Q4 or Q101 shorted, is Q5 or Q102 dead?

Each tray has its own switch and its own thermal fuses. **Do steps 1 to 5 twice:** once with the plug in the module's tray (Q101, Q102, R104, R105), once with the plug in the protection board's tray (Q4, Q5, R18, R19). Never both plugs at once, that would hide a dead one.

1. Switch the robot off, unplug the battery, wait 10 minutes.
2. Pull the plug of the thermal fuses in this round's tray. In the module's tray also look at the four paint marks on the carrier's screws. Press lightly on the carrier's edge with a plastic rod: nothing may move. **If a mark has moved, a screw is missing or the carrier has play: that tray is out of use. Don't tighten it and carry on.** Four more screws sit out of sight under the tray, and play can mean that one of those is loose.
3. Plug the battery in, switch on, don't arm. **The panel has to stay completely dark for 10 seconds.** If any light comes on, this tray's switch is shorted, its small transistor is dead, one of its two resistors is open, or the two wires touch each other: swap the board and check the wires, don't use the robot.
4. Switch off, unplug the battery, wait 10 minutes, put the thermal fuses' plug back in.
5. Plug the battery in, switch on. **The panel has to light up as usual.** If it stays dark: the plug, a wire, a thermal fuse or the switch is open, or a wire touches ground. Don't use the robot.

**What this doesn't show:** whether a thermal fuse would open when hot. That can't be tested without using it up. Each tray therefore has two. It also doesn't show whether D1 or D101 is open; that only matters in a surge of 95 V.

**If a wire of the fuses touched ground:** replace both thermal fuses in that tray as well (audit; it was all four while they shared one string).

## D6 and the grounds: battery unplugged

Finds a shorted D6 (it keeps the brake bus out of the protection board) and two minus wires touching each other.

1. Switch the robot off, unplug the battery, wait 10 minutes. Open the protection board's tray, pull its 48 V plug and its 5 V plug.
2. Meter on diode test, red on D6's side towards Q2, black on its other side (the stripe): **about 0.4 to 0.7 V.** That shows that both probes touch.
3. Swap the probes, wait 5 seconds (a capacitor charges first): **the meter has to show "open".** Any other value: D6 is shorted, swap the board.
4. Meter on resistance, between the 48 V minus and the 5 V minus: **0.9 to 1.1 megohm.** Much less: the two minus wires touch somewhere, don't use the robot.
5. Between the 48 V minus and the brake board's ground: **more than 10 megohm.** Less: a wire has rubbed through over the brake board. Look at tubes and sheet, don't use the robot.

## 5 V cut-off: do both chips cut off, and does it stay off?

**The test lead:** a three-pin plug, about 50 cm of cable, two buttons. It only touches the 5 V side.

1. Switch the robot off, unplug the battery, wait 10 minutes. Plug the test lead into `J6` of the protection board and lead it out. **Nobody reaches into the tray from here on: there are up to 58 V in it.**
2. Plug the battery in, switch on, don't arm. The panel lights up as usual.
3. Hold button 1 for 2 seconds. **The panel has to go dark, and stay dark for 10 seconds after you let go.**
4. Switch off, wait 15 seconds, switch on. The panel lights up again.
5. The same with button 2. **Dark, and it stays dark.**
6. Switch off, unplug the battery, wait 10 minutes, take the test lead out, close the tray. Plug in, switch on: the panel lights up.

- **It stays lit while a button is held:** that chip's cut-off is dead (or the lead is broken). Swap the protection board, don't use the robot.
- **It lights up again after letting go:** the stay-off is dead. Swap the protection board.

**What this doesn't show:** the exact voltage at which it cuts off. That's measured once on the bench before a board goes in.

## Gas latch: do the blowers stay off?

**Needs service functions in nerv's firmware. They don't exist yet.** Part B also needs nerv's next board.

**Part A, the latch:**

1. Switch on, don't arm. Both blowers run.
2. Start service function A. nerv's program sets the panel's latch, then takes the signal and its own switch-off away again.
3. **Both blowers have to stop and stay at 0 for 30 seconds.** Look at them or feel for air as well, don't only trust the reading. If one runs again, the latch or its double transistor is dead: swap the panel, don't use the robot.
4. Switch the pack off, wait until the panel is dark, switch on again. **Both blowers have to run.** If not, the latch is stuck or a blower is dead. Don't use the robot.

**Part B, the direct wire:**

*Also after every time the panel cable's plug was opened.*

5. Start service function B. nerv makes its own circuit see gas for 0.2 s and **doesn't** tell the panel through the program.
6. **Both blowers have to stop.** If they keep running, wire 6 or its parts are dead: check the cable, swap the panel, don't use the robot.
7. Unplug the pack, wait until the panel is dark, plug it in again. **Both blowers have to run.** Nothing else needs clearing after this test (nerv). After real gas it's different: that lock stays, and how a person clears it isn't decided yet.

**What this doesn't show:** whether the head notices gas and nerv passes it on. That's for hart's and nerv's own tests.

## After "5 V too high": what gets replaced

The panel supply cuts its 5 V off by itself above 5.3 to 5.5 V and stays off until the pack was off. nerv then reports "panel lost", or "5 V too high" if it still caught it. **Don't just switch on again and carry on.**

1. Switch the pack off. Look at the panel cable's plug at both ends: a badly corroded contact gives nerv the same "5 V too high" reading.
2. Measure the module's 5 V at its wires, on the bench. Above 5.2 V, or if it can't be measured: **replace the module and its protection board** (audit). **The panel board too,** unless a measurement shows that never more than 5.5 V got through. Normally there is none, so it gets replaced.
3. A dark panel with a healthy module and a healthy plug: look for a short in the panel or its cable. That also makes the supply stay off.

## List

| Date | Robot | Check | Step 3 | Last step | Who |
|---|---|---|---|---|---|
| | | | | | |
