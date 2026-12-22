# Mini J1 end stop: sketch (2026-12-22)

**SKETCH ONLY. Not strength-checked, not for making.** It waits for Cam's chest and J1 motor choices. Drawing: `j1_stop.loon`.
Numbers are calculated from the arm model unless marked **guess**. Nothing has been tested.

**Why:** if power drops, the arm falls around J1. A rigid stop would bend the arm.

## Requirements (agreed with rose, except the travel)
| | |
|---|---|
| Angles | 0° is hanging, + is forward and up. The motor stays within −60° to +170° |
| Soft stops start at | −65° and +175° |
| Most the arm may feel | 28 N·m, which is 1.5 under yield at part 4's screw holes |
| Worst fall | from +170° holding 0.35 kg: 8.9 J left at −65° |
| Travel past each soft stop | **30°**, so −95° to +205° in all. rose has 25° and has been asked for 30° |

## How it works
1. A **lug** on part 2 swings round with the arm. It has a rubber block on each side.
2. The rubber meets one of two **pins** on a ring, and squashes over about 8°.
3. At about 20 N·m the **ring** slips between friction linings and uses up the rest of the energy.

**Why not friction alone:** it grabs suddenly and the arm whips on past it. All figures are the worst of an empty gripper and 0.35 kg, with a motor rotor inertia between 0 and 0.03 kg·m² (guess), and no losses in the rubber.

| stop | travel | most the arm feels | energy thrown back |
|---|---:|---:|---:|
| friction only, 27 N·m | 17° | 50 N·m | not worked out |
| plain rubber | 27° | 28 N·m | 8.9 J, less what the rubber absorbs |
| **rubber + ring slipping at 17 N·m** | 28° | 23 N·m | 1.9 J |
| **rubber + ring slipping at 20 N·m** | 25° | 25 N·m | 2.5 J |
| **rubber + ring slipping at 23 N·m** | 23° | 26 N·m | 3.0 J |

**The catch:** the ring stays where it slipped to. After a fall, someone has to push it back (about 56 N at the flange) before the arm is used again, because the next fall in the same direction has less travel left.

## Lug on part 2
- A flat 6.35 mm plate on top of part 2's floor, held by the same six J1 screws. **Part 2 doesn't change.** It has holes for the RS02 and the RS03.
- It pushes at 61 mm from the axis, with about 330 N at 20 N·m. It sits 8 to 14 mm above J1's output face. That replaces the 55 mm and 1.6 to 8 mm I first gave rose.
- The J1 screws would grow from M4×14 to M4×20: 5.7 mm of thread, in 7 mm (RS02) or 6 mm (RS03).
- It adds about 41 g to the arm, close to the axis.

## Ring
- Ø165 mm, outside the chest plate, and up to 15.4 mm tall at the pins. About 180 g on the chest side.
- Four screws squeeze it with about 100 N each, assuming a friction coefficient of 0.35 (**guess**). Set it by measuring the slip torque.
- Its slots end after 22° each way. That is the hard end.
- It could go inside the chest instead, with only the pins coming through two short slots, if the chest has room.

## Cable across J1
- **A coil around the turret's neck,** 2.35 turns at one end of travel and 3.2 at the other, so it takes the full 300°.
- About 1.3 m of cable, assuming it is 5 mm thick (**guess**). The tightest bend is 64 mm radius, 13 times its thickness.
- It needs a ring of space from 62 to 90 mm radius and 20 mm tall, 16.5 to 36.5 mm above J1's output face. It needs a cover so it can't snag.
- One end is fixed to the chest, the other to part 2's cheek. Neither clamp is drawn.

## Checked
Sampled on a 0.9 mm grid:
- The lug, rubber and part 2 clear the ring, screws and plate at 15 angles from −64° to +174°, and at both hard ends.
- The rubber first touches the pins between 64° and 66° back, and between 174° and 176° forward.
- The ring slips 22° each way without touching its screws.
- The cable space clears the stop, part 2, part 3, J2 and the shoulder shell with the arm straight.
- The ring, pins, linings and screws clear both motors. **The chest plate is drawn for the RS02 only;** an RS03 needs a bigger opening and its own holes.

## Still open
- Strength of the pins where they join the 3.175 mm ring: the likely weak spot.
- The rubber: about 330 N at 7.6 mm of squash on a small block. That is a lot for this size, so it may need to be bigger.
- Room in or on the chest (rose), after Cam's chest choice.
- **An RS03 at its 20 N·m limit can slip the ring,** so the software limits have to keep it off the stops.
- Desk base: J1 turns about a vertical axis there, so this only has to stop a powered swing. The lug can be the same. Not drawn.
