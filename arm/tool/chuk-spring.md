# Chuk spring

A formed leaf, one on each of the arm half's three claws. It presses the tool's lug toward the rest face.

**Do not make yet. By hand only (`chuk-spring-load.mjs`), nothing tested. Don't rely on the clamp until it is.**

**Two heights, because one can't cover the tolerance.** The leaf stays on the arm half while tools change. So it is picked from the arm half alone, and every tool fits.

| | Stands up | Use it when the room is | Pressed | Each | Stress at most |
|---|---:|---:|---:|---:|---:|
| low, `chuk-spring.stl` | 0.57 ± 0.03 | up to 0.33 | 0.14 to 0.45 | 30 to 95 N | 1,202 MPa |
| high, `chuk-spring-high.stl` | 0.63 ± 0.03 | over 0.33 | 0.15 to 0.40 | 32 to 85 N | 1,202 MPa |

- **Room = C − leaf thickness − 2.55,** measured at every claw. C is the depth from the rest face to the claw's end lands. Measure to ± 0.02. Measure each leaf's height too and leave out any that is more than 0.03 off.
- **Never a high leaf where the room is 0.33 or less.** It would be overloaded.
- **Shape:** 17-7PH strip 0.75, ring piece r 24.95 to 28.1, 38.4 degrees long, arched along its length, resting on both ends of the claw.
- **Order of work:** cut from cold rolled strip (condition C), form, then age to CH 900 (482 C, 1 h).
- **Loaded along a line, not a point:** the lug's flat back meets the arch across its full width. Once the middle is flat the contact spreads and the stress there stops rising: 1,202 MPa for the low leaf, even pressed fully flat. Yield is 1,586, so 1.3 in reserve.
- **Files:** drawn by `chuk-spring.mjs`, both closed, nothing over 0.005 off the drawing. sha256 low `b516161aab8d78044707a969662c620318264e067abd323f80eaf4de8a3cfc68`, high `66f62ac82a2882005914b1bdcd370bca962e9a51bfe1d67c12332cbfd9e4e924`.

## What it holds

At the least, 89 N for all three: a tool tips at **2.05 Nm** (it tips over the rest face's rim, 23 from the middle). Moving = 0.3 g sideways on top, an assumption.

| | Still | Moving | Held, at the least |
|---|---:|---:|---:|
| head, robot leaning 20 degrees | 0.90 | 1.30 Nm | 1.6 times |
| gryp mini with 0.16 kg | 0.33 | 0.43 Nm | 4.7 times |
| gryp with 0.39 kg (pro) | 0.71 | 0.93 Nm | 2.2 times |
| gryp with 0.69 kg | 1.06 | 1.37 Nm | 1.5 times |
| **gryp with 2.39 kg (max, full)** | 2.99 | 3.89 Nm | **0.5 times, not enough** |

Above that the springs give and the tool rocks by at most the room, 0.17 to 0.43, until the lugs sit on the flat springs. The claws hold it then. The contacts reach 0.8.

**Corrected:** the first version said 3.6 / 2.1 / 0.6 Nm for one height of 0.55. It used a lever of 13 instead of 23, so those figures were too low.

## Keeping the leaf in

- Two dimples stand in the claw's relief with 0.16 of air and stop it from sliding along. With no tool in, only the silicone keeps it from falling out.
- **A small drop of neutral-cure silicone on each end face,** not the kind that smells of vinegar, it attacks metal and contacts. Both ends, or the free one can lift. Never under the leaf, a film there changes the force. Not higher than the leaf, the lug passes over it.
- **At every tool change: all three leaves there and tight?** Look before the tool goes in.
- **A loose leaf can short the power** when the chuk is empty: it is 18.5 long and steel, and power and ground are only a few mm apart. So **power on only with a tool locked in,** never with an empty chuk.

## Still open

- **Repeated locking:** up to 751 MPa there is no end in sight (567 MPa at 10 million, [maker's sheet](https://www.clevelandcliffs.com/_assets/_eb15314af477616a40b17eafbaeabe27/clevelandcliffs/db/1190/10504/file/CLF_ProductData_17-7-PH+Stainless+Steel_72024.pdf), table 3; how it was tested isn't stated). At 1,202 about 80,000 locks, a rough estimate.
- **Assumptions:** 0.05 on C and on the lug, 0.03 on the sheet, no friction where the ends slide on the claw.
- **To test before use:** force at 0.17, 0.30 and 0.43 of room, height after 100 presses flat, 5,000 locks, cracks at the dimples, silicone still tight after that.
