# Hot gas from a cell in thermal runaway

2026-12-22. From published tests only, none of our own. For the head packs (mini, pro), the chest pack and rose's hatch vent. **No head gets live cells before this is settled (Coordinator).**

**Short answer**
- **Free area: 7 cm² for one cell as a middle figure, 14 cm² to plan with, 27 cm² as the worst case put together by hand.** 2 cm² per side is too little. Three times that is enough only for the milder cases.
- **A barrier that surely keeps one cell from setting off the next: the published tests aren't good enough.** That needs a lab test.

## What was measured

| what | figure | cell | source |
|---|---|---|---|
| gas per cell | 0.059 mol/Ah high-power, 0.072 mol/Ah high-energy. That's 6.1 and 8.8 L at 25 °C | 21700 NMC, 4.2 and 5 Ah | [1] abstract |
| | 9.7 L at 0 °C | 21700, 4.8 Ah | [3] p. 13 |
| | 1 to 3 L/Ah | review, many cells | [4] p. 7 |
| | 1.7 L/Ah on average, high-nickel cells the most | 1,703 tests | [5] |
| average flow while it blows, hot | **58 L/s and 97 L/s**; the abstract says 50 to 100 | 21700, high-power and high-energy | [2] p. 33, quoting [1] |
| how long | **0.38 s and 0.29 s**; after that a flame for about 4 to 18 s | the same; the flame: another 21700 | [2] p. 33 |
| gas temperature, 5 cm from the vent | **719 °C and 780 °C on average, single tests 640 to 930 °C** | the same | [2] p. 36 |
| inside the cell | up to 1,109 °C | 21700, 4.8 Ah | [3] p. 14 |
| cell's skin | 712 to 794 °C | the same | [3] p. 14 |
| what burns | about 28 % CO and 22 % H2; burns from about 8 to 9 % in air | NMC | [4] |

**The flow and time come from a thesis that quotes [1].** We only read the abstract of [1] itself; its range fits. **They're averages; nobody gives the peak.**

## Which end it leaves from

**Both ends, and sometimes the side near the top.** NASA heated 810 cells of 21700 size, full, each in a thin aluminium tube [6]:

| cell | bottom burst | side, groove or tube broken through |
|---|---|---|
| Molicel P45B, 4.5 Ah (270) | 31 % | 33 % |
| LG M52V, 5.1 Ah (270) | 49 % | 12 % |
| Samsung 50S, 5 Ah (180) | 16 % | 26 % |
| Samsung 53G, 5.3 Ah (90) | 4 % | 1 % |

(p. 19 to 27.) Almost all side breaks sit at the groove near the plus end, hardly any in the middle (p. 32). NASA also warns that loose cells look safer than cells in a pack (p. 4, 5). **Our P50B and P28A aren't in it.** So plan a way out at both ends, and nothing that burns or carries wires beside the groove.

## Free area, by hand

Gas of 28 g/mol through a sharp-edged hole (0.6), against the pressure the case may hold:

| case | hot flow | 0.05 bar | **0.1 bar** | 0.2 bar |
|---|---|---|---|---|
| high-power cell, average | 58 L/s | 6 cm² | **4 cm²** | 3 cm² |
| high-energy cell, average | 97 L/s | 10 cm² | **7 cm²** | 5 cm² |
| **the same, peak twice the average (assumed): plan with this** | 194 L/s | 19 cm² | **14 cm²** | 10 cm² |
| worst: also 3 L/Ah and 1,080 °C | about 450 L/s | 38 cm² | **27 cm²** | 19 cm² |

- **0.1 bar is a choice, not a strength:** on a wall of 71 × 78 mm it already pushes with 55 N.
- **It's the narrowest place that counts,** all the way outside, also through ribs, foam, a grille or a closed flap.
- **One end has to manage it alone:** nobody knows which end opens. So the area counts for each end, unless both ends open into the same space.
- **One cell at a time.** If the next one follows within the same half second, it's double.
- **A smaller cell** (P28A, 2.8 Ah) gives about 40 % less gas by its charge. No flow measured for that size here.
- **Pieces come along:** cells can throw out their winding. They can block a grille or a narrow slot. Not in the figures.
- **Outside, the gas can burn.** It has to leave away from the face, hands and the other pack.

## Between two cells

What the barrier has to stand, from the figures above:
- on the neighbour's side: 800 °C on the cell's skin, for as long as the flame lasts, up to about 20 s, then slowly cooling;
- at both ends and beside the groove: a jet of 720 to 930 °C, with particles, for half a second, then flame;
- the neighbour has to stay well under **86 to 95 °C, where heating by itself begins, and never reach 196 °C** (21700, 5 Ah, [7]).

**What was tried:**
- 18650, 2.8 Ah, with 1 to 4 mm of air between them: the neighbours didn't go off and got to 78 to 125 °C [8]. A smaller, tamer cell.
- 18650, 5 mm gaps with different barriers: "None of the tested mitigation strategies completely prevented propagation" [9]. 3.2 mm of ceramic fibre with steel was the best.
- NASA's packs put each cell in aluminium that carries the heat away, with mica over the ends [6].

**We found no test of a high-nickel 21700 in a small plastic pack with a barrier. Not good enough, so a lab test has to decide.** Until then: assume that all cells of a pack go off, one after the other.

## Robot on its back (rose's question, 2026-12-22)

**Decided by Cam: the mini sits for parking, no lying down.** This stays for a fall.

The chest pack blows out to the back, through one opening per end, about 82 × 16 mm, 13 cm² each. **All estimates, nothing tested.** No charging while lying.

- **Free gap behind the openings: 30 mm,** measured with the robot's weight on it, open on at least three sides, 60 cm² in all. By hand one opening's edge gives 20 cm² at 10 mm (about 1.4 times the pressure in the case), 39 cm² at 20 mm (1.1 times), 59 cm² at 30 mm (hardly more). 30 mm leaves room for pieces and for the worst case.
- **The gap only solves the pressure, not the fire.** The gas leaves at 640 to 930 °C, then burns for up to about 20 s, against the floor right under the robot.
- **Floor under it and 0.5 m around: stone, tile or concrete.** No carpet, wood, vinyl, foam or mat.
- **So not on its back as a normal way to park.** On its side the openings point into free air: at least 0.5 m clear in front of them, no wall, no furniture, no people. Sitting stays the best.
- **A fall can put it on its back anyway,** just when the pack may be damaged. So spacers that keep the 30 mm are worth having even if it never lies down on purpose. rose checks in the next chest layout whether they fit; they make the back 30 mm deeper.

## Lab test

Written out in [`GAS_TEST.md`](GAS_TEST.md). In short:

Our real cells in the real holder and case, full and at 45 °C. Heat one cell until it goes off. Measure the pressure in the case, the temperature of the neighbours and of the outside, film where the gas comes out. Repeat it, because the end that opens changes from cell to cell. Not requested from anybody.

## Sources

1. Arcand and others, 2025, [Evaluation of Thermal Runaway Venting Characteristics for 21700-Format NMC Cells](https://doi.org/10.2514/6.2025-3064). Abstract only.
2. [Thesis, Politecnico di Torino](https://webthesis.biblio.polito.it/41246/1/tesi.pdf). Pages of the PDF.
3. Vendra and others, 2022, [21700 battery fires, Warwick](https://wrap.warwick.ac.uk/id/eprint/163033/1/WRAP-numerical-experimental-characterization-high-energy-density-21700-lithium-ion-battery-fires-Wen-2022.pdf). Pages of the PDF.
4. Bugryniec and others, 2024, [Review of gas emissions](https://doi.org/10.1016/j.est.2024.111288).
5. [Batteries 2026, 12(7), 240](https://www.mdpi.com/2313-0105/12/7/240).
6. Trillo and others, NASA, [Sidewall Rupture Characterization, 21700](https://ntrs.nasa.gov/api/citations/20240012828/downloads/Sidewall%20Rupture%20Characterization%2021700-Update2.pdf).
7. Ohneseit and others, 2023, [Batteries 9(5), 237](https://www.mdpi.com/2313-0105/9/5/237).
8. Lopez and others, 2015, [J. Electrochem. Soc.](https://iopscience.iop.org/article/10.1149/2.0921509jes).
9. Lee and others, 2020, [J. Electrochem. Soc.](https://iopscience.iop.org/article/10.1149/1945-7111/ab8978).
