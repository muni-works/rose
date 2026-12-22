# Short mini neck: lock and catch ring in the torso
**Drawing only, do not make.** Plain round shapes to see whether it fits. No gaps between the lugs, no springs, threads, wires or tolerances. Assumes the neck plate 20 mm higher, which Cam hasn't decided yet.

![Cut open from the side, upright](upright.png)
![Cut open, leaning by 10.8 degrees](leaning.png)
![Cut open through latch and bolt, the back is on one side, the front on the other](latch.png)

- **Blue** comes off with the head, **yellow** is the torso's half of the lock, **red** are lip, crush ring, latch and bolt. Dark beside it: the shoulder motors' nearest metal.
- **Hard fall:** blue and yellow lean together, the crush ring folds, and the yellow flange ends up behind the lip. The lip stands still on two legs, front and back.
- **Latch:** one steel piece at the back. A spring holds it up in a notch of the head's half, so it holds without power. Its tab ends level with the ring's top. Pressed down by 3 mm it lets go.
- **Bolt:** while there's voltage on the pads, a coil holds it up in a hole in the head's half. Then the lock can't turn, even with the latch pressed. Without voltage a spring pulls it down.

`lock_and_catch.mjs side | front | back | turn`, 0.2 mm grid:

| Check | Result |
|---|---|
| Leaning 0, 4, 8, 10.8 degrees to the side, front and back | no clashes |
| Turning by 6 and 45 degrees, latch pressed, bolt down | free |
| Turning with the latch up | blocked by the latch |
| Turning with the bolt up | blocked by the bolt |

The crush ring is only in the upright check, folding isn't modelled. Figures: `body/chest-plan/NARROW.md`, "Lock and catch ring, first drawing".

**Outdated since 22 December:** the drawing still shows the two slim motors. Cam wants RobStride motors only, see [`ROBSTRIDE.md`](ROBSTRIDE.md). Lock, lip, crush ring, latch and bolt stay as a principle, their sizes change.

## What a user sees and does
Proposal, for torso and desk base alike. Nothing of it has been tried.

### Taking the head off
1. **Press the swap button.** The robot has to sit or hang in its support. The head looks as far left as it can and lowers its chin onto its soft stop.
2. **Wait for the green light, about 2 seconds.** Until then the robot switches off the neck's plug, checks that it's dead, and the bolt drops. If the light stays off, the lock doesn't turn. Don't force it.
3. **One hand on the head. With the other thumb press the tab at the back,** just behind the visible ring.
4. **Turn the head left by an eighth of a turn, until it stops.** The tab can be let go after the first bit.
5. **Lift it straight up.**

**No light at all because the robot is dead or its battery is out?** Then the bolt is already down. Turn the head left by hand until it stops, and go on with step 3.

### Putting a head on
1. **Look at the little window on the head.** If it's red, don't use this head.
2. **Put the mark on the head over the open mark on the chest and set it down.** It only fits one way.
3. **Turn right until it clicks.** The neck may turn along first, just keep going.
4. **Look at the tab at the back: level with the ring means locked.** If it's lower and red shows above it, it isn't locked.
5. **The head comes on by itself after a moment** and looks ahead. If not, take it off and start again.

### After a hard fall
How it shows: the head leans, or the window on the head is red, or the robot refuses to start.
1. **Don't bend the head back and don't start the robot.** Switch it off.
2. **Treat the head's battery as damaged, even if everything still works:** no charging, no use.
3. **Take the head off as above, if the lock turns easily.** The head and the lock lean together, so it should. If it's stuck, leave it and call the service.
4. **Head outdoors, or in a fire-proof place without people, for 24 hours.** Then the service. If it couldn't come off, the same goes for the whole robot.
5. **Don't put this head on another robot, and no other head on this robot.** Robot and head are meant to refuse to start by themselves.

### What the service swaps
- **One part: lip, legs, crush ring, flange and the torso's half of the lock with latch and bolt,** about 97 x 66 x 41 mm. Four screws from above through the neck plate, one plug. It comes out downwards and through the rear hatch, if that's big enough. Rose has to check.
- Then look at the neck plate for bends, check the head's lugs and bearing, clear the stored "hard fall" and replace the shock indicator.
- After that try the lock and the plug's dead check once before use.

## Still open
- Springs, coil and the switch that shows whether the bolt is up. The bolt has to rise at 27 V.
- **If the bolt jams while up,** only a pull from inside through the rear hatch frees it. In the desk base there's no depth for the coil below the bolt, so there it has to sit beside the lock with a small lever.
- How far left the head can turn, and an end stop that takes the hands' 10 Nm. The motor's gears mustn't carry that.
- The bolt's hole in the head's floor needs a cover against water and dirt.
- Where button and light go. The light alone isn't the lock, the bolt is.
