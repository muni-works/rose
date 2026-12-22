# Mini chest, option A (33 mm deeper): space plan

**Depends on option A, which Cam hasn't chosen yet.**

Boxes on paper. **Do not make anything from this.** Positions are good to about 2 mm, and several part heights are still guesses.
`node plan.ts` prints the list in `gaps.txt`; `node plan.ts pictures` also redraws `top.svg` and `side.svg`.
`wall.json` is the inner face of today's chest wall, every 4 mm.

![from above](top.svg)
![from the side](side.svg)

## Has a place

| Part | Place |
|---|---|
| nerv 88.5 x 80 | in front of the pack, front right corner filled by about 6 mm |
| panel and blower board, 38 x 38 x 12 | upright, left of nerv, above its battery plug; plugs on the top edge. Separate from the brake board |
| charge switch board, 55 x 16 x 8 | upright, left of the charge socket, below nerv's battery plug |
| battery lead from the rear plug to nerv | forward over the blowers, then down in front of the left rail |
| USB-C | small socket on a cable, inside the rear hatch, above the pack |

## Does not fit yet

1. **The pack touches the chest's lower back corners**: 1 mm too deep there, about 4 mm short of a 3 mm gap, below about z 150.
   The back corners have to get about 4 mm fuller. The middle of the back has room.
2. **The pack only comes out at the back if the side rails have no rear lips.** See "Rail" below.

**Solved on paper:** nerv's back plugs no longer overlap the blowers. By distributor listings they are 7 mm high (`J20`) and 4.3 mm
(`J4`, `J18`), so only 1 mm is left between `J20` and the lower blower. That needs a real, mated plug to be measured. The battery lead
over the blowers is clear of them too: `J4` and `J18` end at z 172.5, the lead starts at z 198.

## Short gaps

Positions are good to 2 mm, so **every gap under 2 mm may be zero**. `gaps.txt` sorts them into three groups. The ones that need something:

| Gap | mm | Needs |
|---|---:|---|
| **Has to slide:** pack plugs to blowers, rail and pack | 1.0 to 1.5 | the slot is only 2.8 mm wider than the plugs, so 2 mm on each side isn't possible. A smooth guide sheet in front of the blowers and the rail |
| Has to slide: pack lead to brake board | 0.5 | lead exit as far left as hart can put it, or a narrower brake board |
| Has to slide: pack to charge socket | 2.0 | was 0.5; the socket moved 1.5 mm forward. It now has 0.8 mm to the wall it goes through |
| **Must not touch:** brake board to right rail | 0.3 | a board about 2 mm narrower, plus an insulating sheet |
| Must not touch: nerv to right rail, charge socket and brake board plugs | 1.0 to 2.0 | insulating sheet, and a check on the real parts |
| Must not touch: `J20` to the lower blower | 1.0 | plug to be measured; otherwise another plug |

hart takes 118 x 86 x 80 as the pack's largest size over its whole life, swelling included. That doesn't cover a cell that vents.

## Rail

`rail.ts`, by hand. Nothing is drawn or measured, and no load for a fall of the whole robot is known.

| Both rails | Sideways at the shoulder until it bends for good | Fore-aft, 60 mm outside the rail | Weight |
|---|---:|---:|---:|
| today, bent sheet, lips front and back | 1.7 kN | 0.6 kN | 335 g |
| the same without the rear lip | 0.8 kN | 0.5 kN | 303 g |
| **proposal: milled from 6061-T6, no rear lip, front lip 4 mm thick and turned outward** | **1.4 kN** | **0.7 kN** | **306 g** |

- **The proposal is about 15 % weaker sideways than today, about 10 % stronger in twist, and slightly lighter.** The weight leaves out nerv's tabs.
- It stays inside the chest if its rear edge steps forward to x -32 below z 165, where the load is smaller.
- **No rail here survives a free fall.** That's about 4.4 kN on average if the robot stops within 10 mm. After a fall the robot stays off until it's checked.
- A rear lip turned outward would bring today's strength back, but its corner stands up to 11 mm outside the back of the chest.
- A frame around the rear opening needs the same place as that lip: the opening is as wide as the space between the rails.
- A hatch that carries load works on paper, but then nobody may move the robot with the hatch open. Not needed for the proposal.
- **Open:** the shoulder motor's connector points to the front and low, where the front lip is. Only 0.7 mm between motor and lip. nerv's tabs.

## Air

`air.ts`, rough: guessed loss factors, both quiet blowers at full speed.

| | Flow |
|---|---:|
| assumed so far | 2.8 to 3.2 CFM |
| through the layer above the pack, as planned here | 2.3 to 2.9 CFM |
| only from above, front of the blowers blocked | 1.8 to 2.3 CFM |
| with an extra inlet in the rear hatch | 2.4 to 2.9 CFM |

**The narrow layer costs about 15 %. A rear inlet hardly helps,** because the blowers and the other narrow places set the flow.

**The heat is the bigger problem.** In a 30 C room, walking until temperatures settle:

| | Heat | Chest air at 2.3 to 2.7 CFM |
|---|---:|---:|
| usual: new pack | 39 W | about 50 C |
| worst case: aged pack 38 W, nerv 20 W | 78 W | **about 70 C** |

- Worst case would need about 3.7 CFM to stay at 60 C, the highest air nerv has calculated its board for. These blowers don't reach that.
- A walk ends after about 22 minutes, and the pack has to stop at 55 C in its hottest cell. So an aged pack ends the walk by heat before that.
- hart counts the pack's heat with the effective (RMS) current. There's no such figure for walking yet, only an average.

Not in the plan: the shoulder plates, screws, brackets for the two small boards, and the wires from nerv to the shoulders.
