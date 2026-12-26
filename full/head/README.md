# full head

**Drawing, do not print yet** (Cam decides on the first print). The shape is agreed: 160 wide, 188 deep, 216 high, on a 1.82 m robot. Inside it is the mini's head: same neck motors, chuk, tray, arms, computer, speaker and microphones. New are the printed parts below and the cameras. The mini's files are not changed.

| Part | File | Print |
|---|---|---|
| Shell, front half | `shell/shell-front.loon` | PETG or ASA, robot's color |
| Shell, rear half, with the air duct | `shell/shell-rear.loon` | same. Two bodies in one file, the slicer has to fuse them |
| Rear bracket, left and right | `shell/bracket-left.loon`, `bracket-right.loon` | same |
| Neck, one piece | `neck/neck.loon`, written by `neck/neck.mjs` from the mini's cover | robot's color. Replaces the mini's cover, same screws |

**Cameras, a proposal, not bought:** two [Arducam B0249](https://www.robotshop.com/products/arducam-123mp-imx477-hq-camera-module-w-cs-mount-jetson-nano-xavier-nx), IMX477 sensor, 6 mm lens, 65 degrees across, rolling shutter. The lens is 28 mm wide in front and stands right behind the 22 mm eye, so nothing else shows. [Data sheet](https://www.uctronics.com/download/Amazon/B0249_IMX477_HQ_Camera_for_Jetson_Datasheet.pdf). The length from lens to board isn't on it, so the four posts (`BOARD` in `shell-front.loon`) get their final length when a camera has been measured.

No metal except chuk, motors and screws. No battery in this head: 68 x 64 x 44 mm at the top stay free for one.

## How it goes together

1. Neck and arms as on the mini, with this neck instead of the mini's cover.
2. Each camera onto its four posts in the front half: M2.5 x 8, plug at the top, picture upside down.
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
| Cameras to the computer | 1.4 |
| Shell to cables | 1.8 |

Nothing is printed or tried. The cables are drawn by hand, their real plugs are not measured.

## Air

In through 37 round holes in three rows under the back of the head, 4.4 cm2, up the duct, through the computer's own fan, out at the neck and the ears. By hand at 20 W in a 25 degree room: 44 to 57 degrees at the nod motor, limit 50. **So start in the computer's 15 W mode (39 to 47)** and measure.

## Power

From the body's battery through the chuk, nothing new on the chuk:

- **Computer: 16.8 V, 2 A at most,** 1.2 to 1.3 A on average. Stays on when the motors are stopped.
- **Neck motors: the robot's 48 V, 2 A at most for both.** Position mode, current limit `0x7018` at 1.3 A for the nod and 0.9 A for the turn, written and read back at every start. If it doesn't match, the motors stay off. That gives 0.86 and 0.60 Nm. Holding the head at its steepest lean takes about 0.6 Nm, with an assumed 1 kg.
- After a dead short on the motors' supply: replace the chuk's plus pin and look at the pad opposite.

## Tools

`shell/head.rs` is the agreed shape, `shell/slices.rs` writes the slices the shell is made of, `shell/gaps.rs` measures gaps between STL files. The `skul3_*` files are old, a starting point only.
