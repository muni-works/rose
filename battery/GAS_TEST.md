# Gas test: one cell goes off on purpose

2026-12-22, by hart, for the Coordinator and Cam. One page, for the chest pack and the head pack. **No lab has been contacted, nothing ordered.** Background: [`HOT_GAS.md`](HOT_GAS.md).

**When:** before live cells go near people, for each pack by itself. The electronics can be built and tested without it. The case has to be nearly final, because the test is about the case.

**Question:** if one cell goes off, does it stay at one cell, and does everything that comes out go where nobody is?

## Setup

| | chest pack | head pack |
|---|---|---|
| Cells | 12 Molicel P50B, as built in | 3 Lithium Werks APR18650M1B, as built in |
| Around them | the real case (metal walls), rose's real openings and skin, a dummy board | skul's real tunnel with its flap, hart's boards behind their wall, a dummy head board |
| State | full, 45 °C | full, 48 °C |

- **Set one cell off** with a thin heating foil around it, about 5 to 10 K a minute. Its neighbours stay unheated.
- **Which cell:** the one with the most neighbours, and one at the end nearest to a person. Once with the vent end towards the worse opening, once the other way round.
- **A spark at each opening, running all the time.** Otherwise the gas may not burn by luck, and the test looks better than it is.
- **First two single cells of each type** in a closed vessel with a known hole. That gives the flow nobody has published, before a case is used up.

**Number of runs:** 2 single cells and 3 cases per pack, so 10 in all. Three, because the end that bursts changes from cell to cell. That doesn't prove it for good, but it finds the obvious. **Head pack: one of the cases on its back on a table, and one that has been through the six drops from 1.5 m.**

## What gets measured

- Pressure inside the case, at least 5,000 readings a second, at two places.
- Temperature of every cell, of the case outside, of the nearest skin a person could touch, and of the board's place.
- Voltage of every cell.
- Film from two sides, one of them fast (1,000 pictures a second), and a heat camera.
- Weight before and after. The gas from the single cells: amount, CO, H2, HF.
- **Chest pack, what stands around it (audit, 2026-12-23):** the real distances, metal and mineral sheets, blowers, battery cables and the capacitors' wires with their sleeves, the skin's fields and the part that turns the gas down. Temperature of the back right tab and the front right post too.
- **How far the pack swells,** outside, on every side: new, warm and full, at the test pressure, and after the run. Planned: 1 mm per side at most, an allowance by hart, not a known figure.
- **Does the skin's field come off in time,** seen on the fast film together with the pressure. Planned: at 0.01 bar, at the latest at 0.02 (1.3 to 2.6 N on 13 cm²).
- **Afterwards, at 100 V: no contact** between the capacitors' wires, or from any of them to the shield.
- **Head pack, if a head with cells is ever to be near people (2026-12-22, `HEAD_LFP.md` 6b in #221): HF, CO and the other poisonous gases at a face 0.5 m away,** in front, beside, behind and above, sitting and standing height. Closed room of a stated size, no ventilation, fan on and off, with and without the spark. A method made for HF, gas-washing bottles as a second one.
- **Inside the chest too, for a head with a cell (Coordinator, 2026-12-22).** The chest sucks in air right under the head, and a slow, cold leak sinks without any flame or alarm. First with the harmless test gas: motor, brake board, body pack and blowers, blowers at full speed and off, **under 1.1 % everywhere.** Then with a real cell in the whole head on a chest with working blowers.

## Harmless test gas: what we need to do it ourselves

By hand, 2026-12-22. Nothing chosen, nothing ordered, no price looked up. **It shows where gas goes. It doesn't show heat, flame, poison or pressure, so it doesn't replace the lab. A passed run with test gas is never a passed gas test (Coordinator), and every report of one says so in its first line. If the sensors were too slow for the 1 s and 10 s bursts, those count as not tested, not as passed.**

| what | why |
|---|---|
| **test gas 1:** 40 % CO2, 60 % helium | weighs the same as the cell's gas (`HEAD_LFP.md` 7) |
| **test gas 2:** pure CO2 | heavy, sinks like the electrolyte's vapour, **the case of the slow, cold leak** |
| pressure reducer, small flow meter, valve, a 2 litre bag or syringe | 1.5 litres let in at the cell's place, once in 1 s, 10 s and 60 s, and as a slow leak over 10 minutes |
| **about 8 CO2 sensors up to 5 %,** read once a second or faster | head: motor, fan, boards, neck coil, neck plug. Chest: blower inlet, brake board, beside the pack |
| one CO2 alarm for the room, a window or fan | CO2 is harmless only in small amounts. Never in a closed small room, never alone |
| the head with block and foil, the chest with its real slots and blowers | an open mock-up would show the wrong way |

- **Pass: under 1.1 % of test gas everywhere.** For gas 1 that's only 0.44 % CO2, because just 40 % of it is CO2. For gas 2 it's 1.1 %. The room's own 0.04 % is taken off.
- **Cheap CO2 sensors often take 20 seconds or more to react and miss a short peak.** For the slow leak that's enough, for 1 s and 10 s it isn't. So check each sensor's reaction time before buying, or let in gas for longer at the same flow until the reading stands still.
- Blowers and head fan at full speed, half and off. Head straight, turned, nodded to its stops. The slot free, half covered and fully covered.
- **Cost, a guess: 500 to 2,000 dollars,** mostly the sensors. Fast ones could make it more.

## Pass and fail

| | pass | fail |
|---|---|---|
| **Next cell** | none goes off, watched for 1 hour. Stays under 85 °C | any second cell goes off |
| **Pressure** | at most half of what rose or skul calculated the case to hold | above that |
| **Case** | stays closed except at its openings | a crack, a lost part, a hole burnt through |
| **Around the chest pack** | air still left at every sheet, wires without contact at 100 V, swelling at most 1 mm per side | a sheet or wire touching the case, a contact, more swelling |
| **Openings** | open by themselves and stay open | stuck or blocked by pieces |
| **Flame and gas** | only out of the planned opening and in the planned direction | towards face, hands, the other pack or a blower |
| **Outside** | under 60 °C where a person touches the robot, for the first minute | above that |
| **Poison at the face, head pack** | HF for adults never over 5 mg/m³, not even for a moment, and no flame or jet to the front, anywhere with children 1.5 mg/m³ over 15 minutes as well (Coordinator). **Our own mark, stricter than its source on purpose, not to be loosened;** reasons in `HEAD_LFP.md` 6b, #221; CO never over 200 ppm. Limits for healthy workers, stricter ones for others are open | above that |
| **Fire, head pack** | nothing else in the head goes on burning | boards, plastic or cables burn on |

- **All runs have to pass.** One fail means change the case and repeat all three.
- 85 °C, half the pressure and 60 °C are my proposals. The neighbour limit comes from tests in which self-heating began at 86 to 95 °C, on another 21700. For the LFP cells it's cautious.
- **If the chest pack fails only at "next cell":** more distance or a barrier between the cells, not a bigger opening.

## Rough cost

**About 10,000 to 40,000 dollars for both packs, a guess.** The only published figures we found are a vendor's blog on a larger standard test (UL 9540A): 8,000 to 20,000 dollars for cells alone, 15,000 to 40,000 for a module [1]. Ours is smaller and needs no certificate. A real figure needs a lab's quote, and nobody gets asked before Cam says yes.

- **Cheaper order:** the four single cells first. If their flow is far above our plan, the cases change before any get burnt.
- Our own parts: 6 cases with openings, about 60 cells, heating foils.

## A smaller first step

| | what it shows | what it doesn't | rough cost, a guess |
|---|---|---|---|
| **A. Two single cells of each type** in a vessel with a known hole | how much gas, how fast, how hot. So whether our openings are the right size | anything about the case and the next cell | 5,000 to 10,000 dollars |
| **B. A, and one run with the head pack** | the same, and whether three LFP cells stay at one. The smaller, tamer pack | the chest pack, and whether it was luck | 8,000 to 18,000 dollars |
| **C. A, and one run with the chest pack** | the case that can hurt most, once | the head pack, and whether it was luck | 10,000 to 20,000 dollars |

**I'd start with A.** It's the number everything else rests on, and it can send us back before a case is built. A single run that fails is a clear no. **A single run that passes is no yes.**

**Without the full test for that pack, these stay forbidden:**
- walking or working near people, also in a demonstration;
- charging or leaving a pack in the robot indoors with nobody there;
- a head with cells beside a face, so no talking to the robot up close;
- giving, lending or selling it to anybody, or shipping it with the cells built in.

**Still allowed:** the robot on a lab supply or a long cable, without cells. Real cells only in the open or behind a fire-proof wall, nobody within 5 m (my proposal), a way to put out what burns around it, and not in a closed room. Passing A, B or C changes nothing in this list.

## Not at home, not in the workshop

The gas is poisonous (CO, HF), it can explode in a room, and a P50B gives a jet of over 700 °C. This belongs in a lab with extraction and a fire crew's equipment.

[1] [Sunlith Energy, UL 9540A guide](https://sunlithenergy.com/2025/09/page/2/), read as a search extract, not checked.
