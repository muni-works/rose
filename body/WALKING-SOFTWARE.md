# What the mini's walking software needs from the body

Nothing here has been weighed or measured. For the first steps: no covers, head or arms, with weights where they will sit.

## Weight
**Train for 24.5 kg and check at 26 kg.** The parts list adds up to 22.3 kg, and the redrawn pelvis is about 0.6 kg heavier than the old one.

Positions are in mm from the robot's middle: x forward, y left, z up from the waist's zero, which is 572 mm above the floor when standing straight.

| Stand-in weight | kg | x | y | z |
|---|---:|---:|---:|---:|
| Head and neck | 1.5 | 4 | 0 | about 390 |
| Each arm, hanging, with gripper | 3.1 | 0 | about +-125 | 51 (155 below the shoulder) |
| Each shoulder motor | 0.38 | 0 | about +-120 | 206 |
| Chest cover | 0.53 | 0 | 0 | about 185 |
| Waist cover | 0.08 | 0 | 0 | about 75 |
| Pelvis cover | 0.35 | 0 | 0 | about -5 |
| Each leg's covers | 0.55 | 0 | +-79 | about -370, spread along the leg |

- "About" means read off the drawing's outside, not calculated from a finished part.
- **A hanging arm swings.** A fixed weight doesn't, so the first gait won't carry over to real arms unchanged.
- **Moments of inertia per link aren't available yet.** They follow when the leg frames are redrawn.

## Leg lengths
Hip pitch to knee 190 mm, knee to ankle 218, ankle to floor 38. Hip pitch axes are 158 mm apart; hip roll axes 96 mm apart and 96 mm higher.

## Joint limits, as drawn
| Joint | From | To | |
|---|---:|---:|---|
| Waist turn | -90 | 90 | |
| Hip roll | -24 inward | 48 outward | **not both legs at 24 inward together: they meet in the middle** |
| Hip pitch | -110 | 50 | |
| Hip yaw | -45 | 45 | |
| Knee | 0 | 128 | |
| Ankle pitch | -35 | 35 | |
| Ankle roll | -20 | 20 | |

Hip pitch, yaw, knee and ankle still have to be swept again with the redrawn frames. With the old solid covers on, the hips moved much less.

## Motor limits
| Joint | Motor | Peak N.m | Holding still N.m |
|---|---|---:|---:|
| Hip roll, hip pitch, knee | RS06 | 36 | 8 |
| Hip yaw (option C, Cam hasn't picked) | RS06 | 36 | 8 |
| Each of two ankle motors | RS00 | 14 | 3.6 |
| Waist | RS02 | 17 | 6 |

- **"Holding still" is the maker's figure** for a stalled motor on a particular metal plate. A smaller plate gives less.
- **Speed: 7.6 rad/s at most, every joint,** also enforced in each drive. The brake is sized for it.
- **CAN timeout:** set in every drive and read back before enabling it.
- **Total pack current under 55 A.** Cut motor power as the voltage falls.
- **Ankles:** two motors drive pitch and roll together through rods. As drawn, pitch gets about 0.82 of the motors' torque. This linkage will be redrawn.

## Asked of the gait
- **Turn the hips less.** With option C, hip yaw needs 7.3 N.m on average at 24.5 kg and 7.7 at 26, against 8 when stalled. That is the thinnest margin in the legs.
- **Limit hip-yaw motor temperature in software,** with less torque as it warms and a safe stop at the end. The threshold comes from the bench.
- **Lower leg torque means more time.** 20 % less gives about 30 minutes on a new pack instead of 23.
- **Walk only under an overhead support** until a safe landing without the head computer is proven.
