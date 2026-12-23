# Chuk spring

A formed leaf, three per arm half, one on each claw. It presses the tool's lug toward the rest face. Drawing `chuk-spring.loon` (written by `chuk-spring.mjs`), file `chuk-spring.stl`, sha256 `6e4c97df5dc3dcc8bebf01495b0c7341eef2eb6909f0cf0e64182ee023ea30ee`. Closed, nothing over 0.005 off the drawing.

**Do not make yet. By hand only (`chuk-spring-load.mjs`), nothing tested. Don't rely on the clamp until it is.**

- **Shape:** 17-7PH strip 0.75, ring piece r 24.95 to 28.1, 38.4 degrees long. Arched: 0.55 ± 0.05 under its middle, resting on both ends of the claw.
- **Order of work:** cut from cold rolled strip (condition C), form, then age to CH 900 (482 C, 1 h).
- **Loaded along a line, not a point:** the arch runs along the claw, the lug's flat back meets it across its full width. When the middle is flat the contact spreads, and the stress there stops rising. So it can't be overloaded: pressed fully flat it is 1,202 MPa at the most.
- **Way in:** at its ends the leaf lies flat, 0.30 under the lug (0.17 at the tightest). The lug slides up its slope, no edge in the way.

| | Pressed | Each | All three | Stress | Reserve to 1,586 |
|---|---:|---:|---:|---:|---:|
| tightest | 0.43 | 91 N | 274 N | 1,202 MPa | 1.3 |
| nominal | 0.25 | 53 N | 159 N | 751 MPa | 2.1 |
| loosest | 0.07 | 15 N | 45 N | 210 MPa | 7.5 |

Before: a shorter span and more height, 1,695 MPa at the tightest, over the limit. Lower stress costs force.

- **What the force holds:** a tool tilting with 3.6 / 2.1 / 0.6 Nm. Above that the springs give and the tool rocks by at most the room, 0.17 to 0.43, until the lugs sit on the flat springs. The claws hold it then. The contacts reach 0.8. The head leaning alone is about 0.9 Nm, so **at the loosest the head rocks a little.**
- **Repeated locking:** nominal under the lasting limit (567 MPa at 10 million, [maker's sheet](https://www.clevelandcliffs.com/_assets/_eb15314af477616a40b17eafbaeabe27/clevelandcliffs/db/1190/10504/file/CLF_ProductData_17-7-PH+Stainless+Steel_72024.pdf), table 3; how it was tested isn't stated). At the tightest about 80,000 locks, a rough estimate.
- **Held along the claw** by two dimples, 0.4 deep, that stand in the claw's relief with 0.16 of air. **Open: with no tool in, nothing keeps the leaf from falling out.** Proposal: a drop of silicone under one end, in the relief. It carries no load.
- **Assumptions:** the stack of 0.13 from `gryp-chuk-plate.md`, 0.05 on the arch, no friction where the ends slide on the claw.
- **To test before use:** force at 0.17, 0.30 and 0.43 of room, height after 100 presses flat, 5,000 locks, cracks at the dimples.
