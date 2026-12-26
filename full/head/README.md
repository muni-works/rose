# full head

**Drawing, do not print yet** (Cam decides on the first print). The shape is agreed: 160 wide, 188 deep, 216 high, on a 1.82 m robot. Inside it is the mini's head: same neck motors, chuk, tray, arms, computer, speaker and microphones. New are the printed parts below and the cameras. The mini's files are not changed.

| Part | File | Print |
|---|---|---|
| Shell, front half | `shell/shell-front.loon` | PETG or ASA, robot's color |
| Shell, rear half, with the air duct | `shell/shell-rear.loon` | same. Two bodies in one file, the slicer has to fuse them |
| Eye mount, left and right | `shell/eye-mount-left.loon`, `eye-mount-right.loon` | **black** |
| Rear bracket, left and right | `shell/bracket-left.loon`, `bracket-right.loon` | same |
| Neck, one piece | `neck/neck.loon`, written by `neck/neck.mjs` from the mini's cover | robot's color. Replaces the mini's cover, same screws |

**Cameras, a proposal, not bought:** two [Waveshare IMX219-120](https://www.robotshop.com/products/waveshare-imx219-120-camera-120-fov-applicable-for-jetson-nano): color, 8 MP, rolling shutter, 120 degrees corner to corner, about 100 across (by hand). The black mount is one piece with a dark ring round the lens, so lens and ring look like one lens. Sizes come from the [maker's 3D file](https://docs.waveshare.com/IMX219-X-Camera/Resources-And-Documents).

No metal except chuk, motors and screws. No battery in this head: 68 x 64 x 44 mm at the top stay free for one.

## How it goes together

1. Neck and arms as on the mini, with this neck instead of the mini's cover.
2. Each camera into its black mount, plug down: two 2.0 x 6 plastic screws on the nose side, a pin on the outer side. Each mount behind its eye: two more.
3. The two brackets under the arms' rear holes: one M3 x 16 low head each, from below, into the nut in the arm.
4. Front half on from the front: two M3 x 16 from below, as on the mini.
5. Rear half on from behind until the hook at the crown clicks. Two M3 x 8 from below into the brackets.

A lip inside the front half reaches 6 mm into the rear half all round, so the seam can't step. To open: two rear screws out, then pull the rear half back at the top.

## Measured on the exported files

Closed surfaces, nowhere more than 0.1 off the drawing. Smallest gaps in mm:

| | |
|---|---|
| Shell to neck, nodding 20 down | 1.8 |
| Shell to neck, nodding 20 back | 3.7 |
| Brackets to neck, 20 back (the neck stops at 19) | 1.5 |
| Shell and duct to the computer, also while the rear half slides on | 1.0 |
| Shell to microphones | 1.1 |
| Cameras to the wall | 0.15 at the plug, on purpose: 1.1 of wall in front of it |
| Shell to cables | 1.8 |

Nothing is printed or tried. The cables are drawn by hand, their real plugs are not measured.

## Air

In through 37 round holes in three rows under the back of the head, 4.4 cm2, up the duct, through the computer's own fan, out at the neck and the ears. By hand at 20 W in a 25 degree room: 44 to 57 degrees at the nod motor, limit 50. **So start in the computer's 15 W mode (39 to 47)** and measure.

## Power

From the body's battery through the chuk, nothing new on the chuk:

- **Computer: 16.8 V, 2 A at most,** 1.2 to 1.3 A on average. Stays on when the motors are stopped.
- **Neck motors: the robot's 48 V, 2 A at most for both.** Position mode, current limit `0x7018` at 1.3 A for the nod and 0.9 A for the turn, written and read back at every start. If it doesn't match, the motors stay off. That gives 0.86 and 0.60 Nm. Holding the head at its steepest lean takes about 0.6 Nm by hand, with an assumed 1 kg.
- After a dead short on the motors' supply: replace the chuk's plus pin and look at the pad opposite.

## Tools

`shell/head.rs` is the agreed shape, `shell/slices.rs` writes the slices the shell is made of, `shell/gaps.rs` measures gaps between STL files. The `skul3_*` files are old, a starting point only.
