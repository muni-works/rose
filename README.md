<p align="center">
  <img src="media/hero.jpg" alt="rook mini">
</p>

rook is [Muni](https://muni.works)'s humanoid robot. The first one is rook mini: 1.09 m tall, 25 joints, two grippers. A human-size version, rook full, is next.

<img src="media/lineup.jpg" alt="rook mini: frame, white, black">

<table>
<tr>
<td width="50%"><img src="media/face.jpg" alt="Head"></td>
<td width="50%"><img src="media/half.jpg" alt="Covers on one side, frame on the other"></td>
</tr>
<tr>
<td width="50%"><img src="media/reach.jpg" alt="Arms overhead"></td>
<td width="50%"><img src="media/back.jpg" alt="Frame from behind"></td>
</tr>
</table>

## rook mini

| | |
|---|---|
| Height | 1.09 m |
| Weight | 27 kg |
| Legs | 6 joints each |
| Arms | 5 joints each, plus a gripper |
| Neck | 2 joints |
| Waist | 1 joint |
| Motors | 27, RobStride |
| Frame | Aluminum |
| Covers | 3D printed, white or black |
| Computer | NVIDIA Jetson Orin Nano Super |
| Cameras | 2 |
| Battery | 48 V in the chest, a second one in the head |
| Electronics | [nerv](electronics/nerv), one board for power and motors |
| Status | In design |

<img src="media/arm.jpg" alt="Arm parts">

## Design files

The parts are written in [Loon](https://vcad.io) and built with [vcad](https://github.com/muni-works/vcad). [LOON.md](LOON.md) explains how.

| | |
|---|---|
| [mini](mini) | Body, arms, hands, head, desk base, [parts list](mini/PARTS.md) |
| [full](full) | Human-size robot |
| [electronics](electronics) | Circuit boards |
| [shared](shared) | Motor data and checking tools |
| [DECISIONS.md](DECISIONS.md) | Design decisions |

Read the [hold list](electronics/BEFORE_FIRST_SESSION.md) before making or ordering parts, and [PRE_SESSION.md](PRE_SESSION.md) before powering a robot.

<details>
<summary>Older designs</summary>
<br>

Earlier arms, heads, boards, frog and kywy are under the tag [`mini-look-locked-2026-12-25`](https://github.com/muni-works/rose/tree/mini-look-locked-2026-12-25). Anything before November 2026 is under [`pre-restructure`](https://github.com/muni-works/rose/tree/pre-restructure). To restore a folder:

```bash
git checkout mini-look-locked-2026-12-25 -- frog
```

The benchmark part from the [vcad paper](https://muni.works/research/vcad) and [irys](https://github.com/muni-works/irys) is [`shoA.loon` at `832192f`](https://github.com/muni-works/rose/blob/832192f32a1634ea856e0a8ded40eacd84e9d9e7/full/cad/links/shoA.loon).

</details>
