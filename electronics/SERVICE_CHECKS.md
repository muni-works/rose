# Service checks: faults that nothing else finds

**Before each session, look at the list at the bottom. If a check is missing, failed or older than 3 months, the robot isn't switched on for a session.**

Both checks look for a protection part that has died without any sign in use. The boards are on paper so far, so nobody has tried these steps yet.

| Check | Finds | Applies to | Due |
|---|---|---|---|
| **Heat switch** | the panel supply's switch-off by heat is dead | every robot with the panel supply | first power-up of a board, after every opening of one of its two trays, every 3 months |
| **Gas latch** | the blowers would start again during gas | only robots with a cell in the head | before first use, after any work on the panel, every 3 months |

For both: robot in its support, motors never armed. **The person who opens the robot unplugs the battery first and waits 10 minutes.**

## Heat switch: is Q4 shorted, is Q5 dead?

1. Switch the robot off, unplug the battery, wait 10 minutes.
2. Pull the plug of the thermal fuses in the module's tray.
3. Plug the battery in, switch on, don't arm. **The panel has to stay completely dark for 10 seconds.** If any light comes on, Q4 is shorted, Q5 is dead or the two wires touch each other: swap the board and check the wires, don't use the robot.
4. Switch off, unplug the battery, wait 10 minutes, put the thermal fuses' plug back in.
5. Plug the battery in, switch on. **The panel has to light up as usual.** If it stays dark: the plug, a wire, a thermal fuse or Q4 is open, or a wire touches ground. Don't use the robot.

**What this doesn't show:** whether a thermal fuse would open when hot. That can't be tested without using it up. Each tray therefore has two.

## Gas latch: do the blowers stay off?

**Needs a service function in nerv's firmware. It doesn't exist yet.**

1. Switch on, don't arm. Both blowers run.
2. Start the service function. nerv sets the latch, then takes the gas signal and its own switch-off away again.
3. **Both blowers have to stop and stay at 0 for 30 seconds.** Look at them or feel for air as well, don't only trust the reading. If one runs again, the latch or its double transistor is dead: swap the panel, don't use the robot.
4. Switch the pack off, wait until the panel is dark, switch on again. **Both blowers have to run.** If not, the latch is stuck or a blower is dead. Don't use the robot.

**What this doesn't show:** whether the head notices gas and nerv passes it on. That's for hart's and nerv's own tests.

## List

| Date | Robot | Check | Step 3 | Last step | Who |
|---|---|---|---|---|---|
| | | | | | |
