# Mini chest, option A (33 mm deeper): space plan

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

1. **Blowers and nerv's back plugs overlap by 2 mm**, over y 39 to 49 and next to the waist cable. nerv has 10 mm behind the board.
   It goes away if those plugs with cable stay within 7 mm behind the board (5 mm for a 3 mm gap), or if they and their bends end at y 36.
2. **The pack touches the chest's lower back corners**: 1 mm too deep there, about 4 mm short of a 3 mm gap, below about z 150.
   The back corners have to get about 4 mm fuller. The middle of the back has room.
3. **The pack only comes out at the back if the new side rails have no rear lips.** Today's lips are in the way. The rails lose stiffness,
   and they already need to be stiffer for a fall.

## Tight

- The layer between pack and neck plate is 17.5 mm high. The brake board, the neck wires, the pack lead and the incoming air share it.
  The air has only the part in front of the neck wires. Whether that is enough for the blowers is not calculated.
- The blowers have 5 mm beside the pack to breathe through.
- Brake board to right rail: 0.3 mm. It needs insulation there or a narrower board.
- Charge socket to pack: 0.5 mm. Socket to nerv: 1 mm.
- The leads of the charge switch board need about 1 mm more in the front left corner; that corner may get 6 mm fuller.
- All other gaps under 3 mm are in `gaps.txt`. Gaps to the panel and stop plate are measured to parts that sit on the wall on purpose.

Not in the plan: the shoulder plates, screws, brackets for the two small boards, and the wires from nerv to the shoulders.
