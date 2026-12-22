# Trial placement for upright cells (mini, 80 × 74 mm)

2026-12-22, by hart. **Do not order, do not build. Nothing is routed, simulated or measured.** It only answers whether the parts have room, before rose builds a chest around it.

**Result: they do.** All 358 parts of the mini's version fit on 80 × 74 mm with parts on both sides. Front 60 % full, back 27 %. KiCad 10.0.9 finds no overlapping parts, no shorts, and no pads of two parts closer than 0.5 mm where the 48 V rule asks for it. **Second version, same day: soldered leads instead of the M5 lugs, which are too tall, and three spots corrected by hand.**

**Mistake in the first version, corrected here:** all four transistors were turned the wrong way, their source leads facing away from the bars. The "short current path" I reported wasn't one. Now the sources sit at their bars and the drains face each other in the middle.

![front](renders/upright-trial-front.png)
![back, seen through the board](renders/upright-trial-back.png)

Red outline: front. Blue: back. Orange: the isolated CAN side. Centres of all outlines are in [`renders/upright-trial.csv`](renders/upright-trial.csv).

## What was asked

| | result | |
|---|---|---|
| **Both sides** | fits, with room for tracks | about 70 % of the back is free, but the window behind the transistors has to stay empty |
| **Large parts** | fit | only the four transistors the mini needs. The other four, for the big robot's pack, have no place here. **So it's a board of its own** |
| **Current path** | short | plus: lead `J1`, 26 mm bar, `Q1`/`Q2`, `Q5`/`Q6`, 56 mm bar, lead `J3`. Minus: lead `J5` top, 7.5 mm bar, both shunts, 7.5 mm bar, lead `J5` bottom. All on the front, no part of it through vias |
| **Heat** | small | by hand at 11 A about 0.3 W in the transistors and shunts, at 30 A about 2.2 W, plus under 1 W in copper. A window of 24 × 28 mm behind the transistors is free for a heat pad |
| **48 V distances** | kept between parts | 0.5 mm between bare pads, 1.4 mm between the CAN side and the pack side. Tracks aren't there yet |

## Height: 14 mm are available

| | with M5 lugs | leads soldered on instead |
|---|---|---|
| front | about 9 mm | about 4.1 mm (plugs, `D25`) |
| board | 1.6 mm | 1.6 mm |
| back (`L2`) | 4.2 mm | 4.2 mm |
| **total** | **about 14.8 mm, too much** | **about 10 mm** |

That leaves about 4 mm for the plate against hot gas, insulation and the heat pad. **Decided (Coordinator): soldered leads instead of lugs, for the mini.** Conditions:
- **Strain relief,** so that no movement reaches the solder: the lead is clamped to the case or board within 15 mm of the joint, with a small free bend in between.
- **Hole and copper for 30 A with margin when hot.** Planned: 12 AWG, a plated hole of 3.0 mm with a pad of 6 mm on both sides, joined to its bar. To check at 85 °C: board copper and joint for 40 A.
- **48 V with a bent strand in mind:** 3 mm of bare board around each pad to any other net (kept in the placement, checked), a sleeve over the joint, and a mask ridge or slot between plus and minus.
- **Order of work: leads get soldered to the board before the cells are connected.** Goes on the board's print and into the build steps.

## What isn't good yet

- **Gate resistors: done.** All four sit within 2.5 mm of their gate pin. **The turn-off transistors `Q11` and `Q12` don't yet:** `Q11` is about 14 mm from `Q1`'s gate and 26 from `Q2`'s, `Q12` 5 and 17 mm from `Q5`'s and `Q6`'s. multisim has to say how much track they may have.
- **The shunts are 43 mm from the measuring chip `U1`,** 40 today. As a pair of its own through the board that should work. multisim has to include it.
- **The 5 V converter: done.** Both input capacitors sit right at `U7`'s pins 1 and 2 on the same side, the coil beside it.
- **`U1` and the backup chip `U2` need all 13 cell lines from one plug.** Drawn close together, but the lines cross.
- **Lights, button and debug plug: done,** in one row at the bottom edge between the two plugs. Whether the case has an opening there is rose's to say.
- Fixing: four free corners of 7 × 7 mm. **Leads: `J5` (cells minus, robot minus) and `J3` (robot plus) on the right, seen from the front. `J1` (cells plus) on the left.** So one lead from the cells has to come to the left side.

**How it was done:** large parts by hand, the rest by a program that shortens the connections, outlines from the footprints of KiCad 10.0.9, 0.2 mm between outlines. The two bars are cut to length. Two starts out of six gave a placement without overlaps, the other four had one or two parts overlapping. The four large leads leave less spare room than the first version had.

## How the board lies in the chest (rose's proposal, agreed on paper)

- **Flat, below the upright cells, parts facing down,** the edge with button and lights towards the robot's back. Then `J5` and `J3` are at the robot's left, where the pack's plug is. "Left" and "right" elsewhere in this file mean looking at the parts.
- **Heat:** the back of the board, and with it the empty window behind the transistors, then faces the cells. **No heat pad there:** it would warm the cells. At 11 A it's about 0.3 W, at 30 A 2.2 W for seconds. If anything is needed, a soft pad from the tops of the four transistors to the metal floor. Insulation between floor and parts everywhere else.
- **Both cell leads come down through the plate,** plus at the robot's right, minus at the left, both near the front edge (13 to 14 mm from the board's front edge). The plate has to be tight around them. rose shows where they pass between the cells.
- **Button, lights and debug plug behind a tight cover** in the back of the case, reached with the pack pulled out or the skin off.

## The big robot's pack: parked

This board can't carry it. It would need: four more transistors (`Q3`, `Q4`, `Q7`, `Q8`) with their gate resistors, longer bars, lugs or thicker leads for 60 to 100 A, about 30 × 28 mm more on the front, and its own short-circuit runs. The 110 × 66 mm board in the loon was meant for both.

## Next, in this order

1. *Done:* rose confirmed the case, 83 × 77 mm inside with 1.5 mm metal walls around the board.
2. *Done:* leads, gate resistors, 5 V converter, lights and button.
3. multisim: short circuit with the new copper. The old runs don't count here.
4. Audit. Then the re-route, with the heartbeat and the 3.3 V watch in it.

## Heat on a walk: what each way out brings

By hand. Limit: `sit_now` at 48 °C. The highest room temperature at which a whole normal walk (11 A, down to the voltage limit) still fits, with cells at room temperature at the start. ±3 K, and more for the cooling lines.

| | new, 20 min | aged, 9 min | price |
|---|---|---|---|
| **today** | **25 °C** | **32 °C** | |
| air over the closed case | 30 °C | 34 °C | a fan or an air path from rose. The heat transfer is a guess |
| air between the cells | 34 °C | 35 °C | **not possible together with the gas:** the case would have to be open |
| **stop at 55 instead of 50 °C,** with a lower overload stop | **30 °C** | **37 °C** | see below |
| walking at 9 A instead of 11 | 29 °C | 35 °C | rose: slower or lighter. Also walks about a fifth longer |
| walking at 8 A | 31 °C | 36 °C | same |
| **55 °C and 9 A** | **34 °C** | **40 °C** | |
| 55 °C and air over the case | 35 °C | 39 °C | |

- **What makes 55 °C safe again:** the overload stop has to open at 35 A at the latest, instead of 45. Then the worst case after a hung processor (24 s, one bad cell) ends at about 74 °C, less than the 81 of today's 50 °C with 45 A.
- **What that costs the robot:** at most about 29 A averaged over any 3 s, where today 26 A for 4 s plus 1 s above 38 A is allowed. rose's simulated getting up takes about 18 A. **I'd do it,** if nerv and rose agree.
- **I'd plan "55 °C and 9 A" and keep the air as a reserve.** 34 °C covers a home in summer. Before that counts: real cell resistance and one measured walk.
