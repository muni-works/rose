# Layout notes, protection board

No layout before rose has fixed the place. These conditions are fixed before that.

## Hard conditions

1. **No heat path to metal is needed in normal use** (version C, under 0.5 W). The earlier 3 K/W and 2.5 K/W belonged to the voltage holder, which is gone. A faulty part's heat ends through Q4 and the thermal fuses, see "Switch-off by heat" in `PLAN.md`. **TF1 and TF2 sit right beside U1, D3 and C1,** the parts that can fail half shorted, with good contact to the tray.
2. **The tray's metal is not the module's tray's metal.** Kept as a rule until the places are fixed.
3. **The two grounds, GND48 and GND5, meet only through R14 and C10,** and neither touches the tray.
4. **Sense lines of R2** straight from its pads to U1, short.
5. Wires to the module at most 150 mm (my judgement), the pair to TF3 and TF4 twisted, away from the brake resistors.
6. **J5 must be reachable** with the tray in the robot, for the service check. Ground stays on its contact 3, so a wire of TF3 or TF4 that touches the frame does nothing.

## Service check "heat switch": is Q4 shorted?

Nothing notices that in use. At every service, and before the first start of a new board:

1. Switch the robot off, unplug the battery, wait 10 minutes.
2. Pull the plug of `J5` (thermal fuses in the module's tray).
3. Plug the battery in, switch on, don't arm. **The panel has to stay completely dark for 10 seconds.** If any light comes on, Q4 is shorted: swap the board, don't use the robot.
4. Switch off, unplug the battery, wait 10 minutes, plug `J5` back in.
5. Battery in, switch on. The panel has to light up as usual. If it stays dark: the plug, a thermal fuse or Q4 is open.

**What this doesn't show:** whether a thermal fuse would open when hot. That can't be tested without using it up. Each tray therefore has two.
