# Mini J1 end stop: sketch (2026-12-22)

**SKETCH ONLY, not for making. The rubber as drawn is too small.** It waits for Cam's chest and J1 motor choices. Drawing: `j1_stop.loon`.
**Being replaced.** The stop will be a soft steel spring without the ring: see [COIL.md](COIL.md) for the shape now planned and [COMPARE.md](COMPARE.md) for the ones before it. This page stays for the lug, the cable and the numbers until that is drawn.
Numbers are calculated from the arm model unless marked **guess**. Nothing has been tested.

**Why:** if power drops, the arm falls around J1. A rigid stop would bend the arm.

## Requirements (agreed with rose, except the travel)
| | |
|---|---|
| Angles | 0° is hanging, + is forward and up. The motor stays within −60° to +170° |
| Soft stops start at | −65° and +175° |
| Most the arm may feel | 28 N·m, which is 1.5 under yield at part 4's screw holes |
| Worst fall | from +170° holding 0.35 kg: 8.9 J left at −65° |
| Travel past each soft stop | **35°**, so −100° to +210° in all. The first version of this sketch said 30°; rose has not agreed 35° yet |

## How it works
1. A **lug** on part 2 swings round with the arm. It has a rubber block on each side.
2. The rubber meets one of two **posts** on a ring, and squashes over about 9° (2 N·m per degree).
3. At about 18 N·m the **ring** slips between friction linings and uses up the rest of the energy.
4. After 22° of slip the ring's slots end. From there only the rubber is left.

**Why not friction alone:** it grabs suddenly and the arm whips on past it. At 27 N·m of friction the arm would feel 50.

### How much the friction can vary
All figures are simulated: the worst of an empty gripper and 0.35 kg, with a motor rotor inertia between 0 and 0.03 kg·m² (guess), and no losses in the rubber. The ±30% band is a **guess** for wear, temperature and setting. "Stiff" is rubber 25% stiffer, as it might be in the cold.

| ring slips at | travel | most the arm feels | with stiff rubber |
|---|---:|---:|---:|
| 8 N·m (oil on the linings) | 35° | 27 N·m | **32 N·m** |
| 12.5 N·m (−30%) | 32° | 24 N·m | 26 N·m |
| **18 N·m (setting)** | 27° | 21 N·m | 24 N·m |
| 23.5 N·m (+30%) | 24° | 27 N·m | 26 N·m |
| never (seized) | 21° | **39 N·m** | **43 N·m** |

- **Inside the band the arm stays under 28 N·m.** At the top there is only about 1 N·m to spare, so a ring that measures above 23 N·m must be reset.
- **Oil** can take it over 28, but not to yield (42 N·m). Keep oil off the linings.
- **A seized ring can bend the arm.** The slip torque has to be measured when it's built and again at intervals.
- The first version was set at 20 N·m. +30% on that is 26, which is over the limit.

### The motor and the ring
**The ring only meets the arm outside the software range.** Capping J1's torque below the ring's lowest slip torque (12.5 N·m, or 8 with oil) would give up too much of the motor: an RS03 may use 20 N·m here and an RS02 peaks at 17.
- The motor stays within −60° to +170°. The rubber starts 5° further out.
- So J1 has to slow to 2.5 rad/s or less by those limits. It then stops in 1.8 to 2.5°, plus 1.4° for every 10 ms of delay.
- If the software fails, a motor can still push the ring round.

### After a fall
The ring stays where it slipped, and the next fall the same way has less travel left. So before the arm moves again:
- Someone pushes the ring back to its mark, about 50 N at the flange.
- The software must know it is back. See "Still open".

## Lug on part 2
- A flat 6.35 mm plate on top of part 2's floor, held by the same six J1 screws. **Part 2 doesn't change.** It has holes for the RS02 and the RS03.
- It pushes at 61 mm from the axis, with about 295 N at 18 N·m. It sits 8 to 14 mm above J1's output face. That replaces the 55 mm and 1.6 to 8 mm I first gave rose.
- The J1 screws would grow from M4×14 to M4×20: 5.7 mm of thread, in 7 mm (RS02) or 6 mm (RS03).
- It adds about 41 g to the arm, close to the axis.

## Ring
- Ø165 mm, outside the chest plate, and up to 15.4 mm tall at the posts. About 180 g on the chest side.
- Four screws squeeze it with about 90 N each, assuming a friction coefficient of 0.35 (**guess**). Set it by measuring the slip torque, not by screw torque.
- Its slots end after 22° each way. That is the hard end.
- It could go inside the chest instead, with only the posts coming through two short slots, if the chest has room.

### Posts, on paper
A pin pressed into the 3.175 mm ring fails: 204 MPa at the hole's edge at 18 N·m, against 193 yield. So each post is now 7 mm steel on a 24 × 5.8 × 3 mm foot, held by two M3 screws from below. The slots are turned 10° so that both posts stand between slots.

| J1 torque | post | foot | pull per screw | ring (yields at 193) |
|---|---:|---:|---:|---:|
| 23.5 N·m | 82 MPa | 72 MPa | 138 N | 41 to 105 MPa |
| 28 N·m | 98 MPa | 85 MPa | 165 N | 49 to 125 MPa |
| 42 N·m (arm yields) | 147 MPa | 128 MPa | 247 N | 73 to 187 MPa |

- The higher ring figure counts only the narrow strip beside a slot, less a screw hole. That is the pessimistic end.
- These are hand sums, not a stress analysis. The screw heads have to be countersunk, which leaves a 0.7 mm lip at the ring's inner edge.

### Rubber, on paper
- **Needed:** 9.6 mm of squash at 295 N, and 12.5 mm at 385 N for the top of the band.
- **Drawn:** 1.1 cm³ on each side. It is about half as stiff as needed or less, and would squash by more than half.
- **Real size:** roughly 7 to 18 cm³ a side, 31 to 42 mm thick. That is tall and thin, so it needs a guide to stop it buckling.
- **It doesn't fit in the space drawn.** The turret's cheeks and the cable coil are in the way. The choices are guided rubber, springs, or moving the coil outward. Decide with the chest.

## Cable across J1
- **A coil around the turret's neck,** 2.4 turns at one end of travel and 3.3 at the other, so it takes the full 310°.
- About 1.3 m of cable, assuming it is 5 mm thick (**guess**). The tightest bend is 64 mm radius, 13 times its thickness.
- It needs a ring of space from 62 to 90 mm radius and 20 mm tall, 16.5 to 36.5 mm above J1's output face. It needs a cover so it can't snag.
- One end is fixed to the chest, the other to part 2's cheek. Neither clamp is drawn.

## Checked
Sampled on a 0.9 mm grid:
- The lug, rubber and part 2 clear the ring, screws and plate at 15 angles from −64° to +174°. Past the soft stops, out to −100° and +210°, only the lug and rubber touch anything, and only the posts.
- The rubber first touches the posts between 64° and 66° back, and between 174° and 176° forward.
- The ring slips 22° each way without touching its screws.
- The cable space clears the stop, part 2, part 3, J2 and the shoulder shell with the arm straight.
- The ring, posts, linings and screws clear both motors. **The chest plate is drawn for the RS02 only;** an RS03 needs a bigger opening and its own holes.

## Still open
- **Knowing the ring is back.** It needs a painted mark across ring and plate, plus either a sensor that is checked at start-up or a person's confirmation after any unexpected power loss. Neither the sensor nor the software exists.
- **The rubber's size and guide,** and where they go.
- **The real friction band.** ±30% is a guess until a ring is built and measured cold, warm, worn and oily.
- **35° of travel** needs rose's agreement.
- Room in or on the chest (rose), after Cam's chest choice.
- The slow-down near −60° and +170° has to be written and tested.
- Desk base: J1 turns about a vertical axis there, so this only has to stop a powered swing. The lug can be the same. Not drawn.
