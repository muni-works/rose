# Trial placement for upright cells (mini, 80 × 74 mm)

2026-12-22, by hart. **Do not order, do not build. Nothing is routed, simulated or measured.** It only answers whether the parts have room, before rose builds a chest around it.

**Result: they do.** All 358 parts of the mini's version fit on 80 × 74 mm with parts on both sides. Front 58 % full, back 28 %. KiCad 10.0.9 finds no overlapping parts, no shorts, and no pads of two parts closer than 0.5 mm where the 48 V rule asks for it. **But the M5 lugs have to go, they're too tall.**

![front](renders/upright-trial-front.png)
![back, seen through the board](renders/upright-trial-back.png)

Red outline: front. Blue: back. Orange: the isolated CAN side. Centres of all outlines are in [`renders/upright-trial.csv`](renders/upright-trial.csv).

## What was asked

| | result | |
|---|---|---|
| **Both sides** | fits, with room for tracks | about 70 % of the back is free, but the window behind the transistors has to stay empty |
| **Large parts** | fit | only the four transistors the mini needs. The other four, for the big robot's pack, have no place here. **So it's a board of its own** |
| **Current path** | short | plus: lug, 26 mm bar, `Q1`/`Q2`, `Q5`/`Q6`, 56 mm bar, lug. Minus: lug, 7.5 mm bar, both shunts, 7.5 mm bar, lug. All on the front, no part of it through vias |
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
- **Hole and copper for 30 A with margin when hot.** Planned: 12 AWG, a plated hole of 2.6 mm with a pad of 6 mm on both sides, joined to its bar. To check at 85 °C: board copper and joint for 40 A.
- **48 V with a bent strand in mind:** 3 mm of bare board around each pad to any other net, a sleeve over the joint, and a mask ridge or slot between plus and minus.
- **Order of work: leads get soldered to the board before the cells are connected.** Goes on the board's print and into the build steps.

## What isn't good yet

- **`Q2`'s gate resistor sits 19 mm of track away, `Q6`'s 8 mm.** Has to get closer by hand.
- **The shunts are 47 mm from the measuring chip `U1`,** 40 today. As a pair of its own through the board that should work. multisim has to include it.
- **The 5 V converter's input capacitors** are spread over 24 mm. Has to be tightened.
- **`U1` and the backup chip `U2` need all 13 cell lines from one plug.** Drawn close together, but the lines cross.
- **Lights, button and debug plug** aren't placed for hands yet.
- Fixing: four free corners of 7 × 7 mm. The leads aren't placed.

**How it was done:** large parts by hand, the rest by a program that shortens the connections, outlines from the footprints of KiCad 10.0.9, 0.2 mm between outlines. The two bars are cut to length. Three starts out of five gave a placement without overlaps, so it isn't a lucky one.

## The big robot's pack: parked

This board can't carry it. It would need: four more transistors (`Q3`, `Q4`, `Q7`, `Q8`) with their gate resistors, longer bars, lugs or thicker leads for 60 to 100 A, about 30 × 28 mm more on the front, and its own short-circuit runs. The 110 × 66 mm board in the loon was meant for both.

## Next, in this order

1. rose confirms the inside of the case, with metal walls: **80 × 74 mm of board, 10 mm thick, plus plate and insulation.**
2. Leads instead of lugs, and the four points above by hand.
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
