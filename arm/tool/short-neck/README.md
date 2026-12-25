# Short mini neck: lock and catch ring in the torso
> **This neck does NOT meet the finger requirement yet** (coordinator, audit, 22 December 2026). How the neck looks and how far it stands out isn't decided. Cam doesn't want the ribbed soft cover, skul is drawing smooth necks. **The lock is the same for all of them. Stem, clamp ring, stop bars and guard will change with skul's shape.** The first robot is for adults only, on the bench and under the overhead support. Children near it: not allowed.

**Drawing only, do not make.** Plain shapes to see whether it fits. No springs, threads, wires or tolerances. **Version A from [`ROBSTRIDE.md`](ROBSTRIDE.md): two RS05, turn motor deep in the lock, 47 mm visible, base 56.** Neck plate at +110 assumed, which is the working height until Cam has seen it. Sized for 1.9 kg above the lock.

![Cut open from the side, upright](upright.png)
![Cut open, leaning by 15.3 degrees](leaning.png)
![Cut open from front to back, through the bolt](latch.png)

- **Blue** comes off with the head, **green** are the nod motor's plug and the two switches that feel the neck, the unproven strip is orange and sits outside these three cuts, **yellow** is the torso's half of the lock, **red** are lip, crush ring, latch and bolt. Dark beside it: the shoulder motors' nearest metal.
- **Hard fall:** blue and yellow lean together, the crush ring folds, and the yellow flange ends up behind the lip. The lip stands still on two legs, front and back.
- **Latch:** one steel piece at the back right, 45 degrees from the back, because a leg stands at the back. A spring holds it up in a notch of the head's half, so it holds without power. Its tab ends level with the ring's top. Pressed down by 3 mm it lets go.
- **Bolt:** while there's voltage on the pads, a coil holds it up in a hole in the head's half. Then the lock can't turn, even with the latch pressed. Without voltage a spring pulls it down.

- **UNPROVEN, the turn motor's connection (orange):** no plug fits beside the motor any more, there's only about 1 mm. A flat strip runs from its socket down to the contacts, through a window in the sleeve. How it joins the socket is open: soldered, or a small flat board with four contacts that sits inside the socket and can be pulled out. The socket hasn't been measured. **Not approved.**
- **The nod motor's plug** points straight down into the holder. The cap below has a shallow recess for it. A head swap doesn't touch either plug, both motors come off with the head.
- **Hard ends of the nod:** two fixed steel bars on the head meet the holder's edges at 35 degrees down and 22.5 back. In a hard fall they get about 30 Nm, by hand. The rubber in front of them isn't drawn.
- **Rear stop at 22.5 degrees: NOT met.** 28.4 mm are left between head and chest there (skul), and tolerances and wear may take up to 3.3, by hand. That leaves 25.1 of the 25 required, which is no margin. A whole hand needs about 40 (audit). With a neck of 55 mm the stops would be 30 down and 16 back. Not drawn until the neck is chosen.
- **The rubber has to be flat at 0.5 Nm,** so the head stands on steel before the clutch check pushes harder. By hand it still takes up about 13 mJ, a normal nod has 7.
- **Clamp ring, r 17 to 21:** it was for the soft cover that's out now. Still in the drawing, goes with the next neck.
- **Two switches** sit in the other two gaps. The side of a claw presses them in the last bit of the turn, so only a locked head counts as seated.

`lock_and_catch.mjs side | front | back | latch | turn | nod`, 0.2 mm grid:

| Check | Result |
|---|---|
| Leaning 0, 4, 8, 15.3 degrees to the side, front, back and toward the latch | no clashes |
| Turning by 6, 25 and 45 degrees, latch pressed, bolt down | free |
| Turning with the latch up | blocked by the latch |
| Turning with the bolt up | blocked by the bolt |
| Nodding 32.5 degrees down, 19.5 back | free |
| Nodding 35.5 down, 23 back | blocked by the hard ends |

The crush ring is only in the upright check, folding isn't modelled. Figures: `body/chest-plan/NARROW.md`, "Lock and catch ring".

With the strip in place, all 22 cases. An earlier version of the check turned the parts along when leaning to front or back, so the latch was looked at in the wrong place. Corrected, and everything repeated.

## What a user sees and does
Proposal, for torso and desk base alike. Nothing of it has been tried.

### Taking the head off
1. **Press the swap button.** The robot has to sit or hang in its support. The head looks as far left as it can and lowers its chin onto its soft stop.
2. **Wait for the green light, about 2 seconds.** Until then the robot switches off the neck's plug, checks that it's dead, and the bolt drops. If the light stays off, the lock doesn't turn. Don't force it.
3. **One hand on the head. With the other thumb press the tab at the back right,** right beside the visible ring.
4. **Turn the head left by an eighth of a turn, until it stops.** The tab can be let go after the first bit.
5. **Lift it straight up.**

**No light at all because the robot is dead or its battery is out?** Then the bolt is already down. Turn the head left by hand until it stops, and go on with step 3.

### Putting a head on
1. **Look at the little window on the head.** If it's red, don't use this head.
2. **Put the mark on the head over the open mark on the chest and set it down.** It only fits one way.
3. **Turn right until it clicks.** The neck may turn along first, just keep going.
4. **Look at the tab at the back right: level with the ring means locked.** If it's lower and red shows above it, it isn't locked.
5. **The head comes on by itself after a moment** and looks ahead. If not, take it off and start again.

### After a hard fall
How it shows: the head leans, or the window on the head is red, or the robot refuses to start.
1. **Don't bend the head back and don't start the robot.** Switch it off.
2. **Treat the head's battery as damaged, even if everything still works:** no charging, no use.
3. **Take the head off as above, if the lock turns easily.** The head and the lock lean together, so it should. If it's stuck, leave it and call the service.
4. **Head outdoors, or in a fire-proof place without people, for 24 hours.** Then the service. If it couldn't come off, the same goes for the whole robot.
5. **Don't put this head on another robot, and no other head on this robot.** Robot and head are meant to refuse to start by themselves.

### What the service swaps
- **One part: lip, legs, crush ring, flange and the torso's half of the lock with latch and bolt,** about 97 x 72 x 64 mm. Four screws from above through the neck plate, one plug. It comes out upwards together with the neck plate (rose).
- Then look at the neck plate for bends, check the head's lugs and bearing, clear the stored "hard fall" and replace the shock indicator.
- After that try the lock and the plug's dead check once before use.

## Wires, a rough plan
By hand, not drawn. skul checks the loop at the nod. Printed strips, 3 mm wide and 0.2 mm thick, because round wires don't fit.
- **Six strips:** 48 V head, ground head, 48 V motors (up, and switched back down to the turn motor), ground motors, CAN with four single signals, network pair with ground. A seventh for the nod motor only crosses the nod axis.
- **Way:** up between turn motor and neck wall, a coil on top of the turn motor between r 8 and 14.6 (takes about 257 degrees by hand, 180 needed), through the holder, one loop round the nod axis beside the motor's closed end.
- **The strips are clamped to the motor's housing beside the socket,** so no joint carries pull.
- **Not settled:** how they cross the turn motor's top, where there's hardly any height, and how long they last. That needs a test.

## Still open
- Springs, coil and the switch that shows whether the bolt is up. The bolt has to rise at 27 V. The coil has to be sealed (hart).
- **The two switches:** pressed = closed, good for 0.3 mA at 3.3 V, two cables with two plugs (hart).
- **Heat:** the plate gets 45 to 55 °C while walking (rose), and people touch the visible ring. Idea: a plastic cover on the ring and the latch's tab.
- **Shock indicator:** with the heavier head the ring's limit gives only about 62 g at the crown, and a 50 g tube may need up to 58. So it can't be the only sign of a hard fall.
- **If the bolt jams while up,** only a pull from inside through the rear hatch frees it. In the desk base there's no depth for the coil below the bolt, so there it has to sit beside the lock with a small lever.
- How far left the head can turn, and an end stop that takes the hands' 10 Nm. The motor's gears mustn't carry that.
- The bolt's hole in the head's floor needs a cover against water and dirt.
- Where button and light go. The light alone isn't the lock, the bolt is.
