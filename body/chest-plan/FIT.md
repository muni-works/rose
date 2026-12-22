# Does everything fit in chest E? No.

**On paper only. DO NOT MAKE.** Drawn sizes and assumed tolerances, nothing measured. `fit.ts` holds every part as a box with its tolerance, the outside as Cam picked it (within 0.5 mm), and the shoulder motors in their real, stepped shape, tilted. The tolerances (0.3 to 1.0 mm per part and side: size, bend, joint, play) are added up, not averaged. Overlaps with the rails and the neck plate where a plug has to pass through are marked `hole`: those openings aren't drawn.

`node fit.ts today 0 0 0 drawn`, then `node fit.ts [today|barrier] [deeper] [wider] [shoulders out, each] [moved|drawn]`

| | Battery without barriers, 86 x 83 x 122 | With 5 mm barriers, 95 x 97.5 x 122 |
|---|---|---|
| **Stays inside E's skin** | yes, by 0.3 mm at the lower back corners. Its plug doesn't, by 2 mm. **Nothing left for tolerances or to crush** | **no:** the pack stands 8 mm out of the back, its plug 10 |
| Deeper by, so that nothing touches | 4 mm | 20 mm |
| Deeper by, with 5 mm to crush behind the pack | 8 mm | 24 mm |
| Wider | not for the pack itself | about 4 to 5 mm, and the pack's plug needs a new place |
| Each shoulder further out, rail closed | 7 mm | about 10 mm, because the rails move apart too |

**122 mm is the pack's fixed height.**

## Direction since 2026-12-22 (Cam): 24 mm deeper, shoulders 10 mm out
**Not final.** Cam likes the look of this chest. The exact sizes still need Cam's yes, and nobody places parts to them before that. The 24 mm go half to the front, half to the back. Planned on the pack with barriers.

| After tolerances, mm | 5 wider, shoulders 10 out | **8 wider, shoulders 11 out (proposal)** |
|---|---|---|
| Closed rail to shoulder motor | 1.7 | 1.2 |
| Pack's plug, 44 x 19 x 90, beside the pack | **1.6 short** | 1.2 |
| Brake board, turned: 68 front to back, 80 across, 8 high, behind the strip | 1.2 | 1.2 |
| Four single capacitors within 35 mm of it | two fit (1.5 and 1.0), two are 0.3 and 0.5 short | all fit, 0.5 to 2.0 |
| nerv's battery plug to the skin | 0.4 short | 0.3. The front plate has to move about 1 mm forward for the pack, so nerv plans the plug 1 mm further in |

- **7 mm per shoulder isn't enough with barriers.** The clash is sideways, so more depth doesn't help.
- **The pack's plug isn't picked.** 19 mm is the room we had, not a real plug. With the blowers 4 mm further forward, up to about 20 mm wide and 49 long fits at 8 mm wider, or 17 wide at 5 mm. Until hart has a plug, the outer width can't be final. Details: `CARTRIDGE.md`.
- **nerv's waist plug needs a clip or cover towards the blowers:** 48 V, and the blowers vibrate.
- **nerv's board may grow 5 mm upward,** kept free here.
- **gryp's wires** leave the neck hole at x 5 to 23, y 0 to 54, in the 8 mm under the neck plate, in front of the brake board.
- Not calculated: the new frame's strength, the left rail's heat, wire paths of the capacitors.
- `fit.ts` still draws the board, the strip, the capacitors and the pack's plug in their old places, so it reports clashes there. The new places come from a separate search.

## What clashes, whatever the battery's version
1. **Shoulder motors.** They tilt by 10 degrees, so the lower edge of the back comes to y 53.0 (lymb, from the maker's drawing), not 58 as the old plan's straight boxes said. It goes through the rail, 1 mm into the blower's box, and leaves 1.0 mm to the pack on the right. A motor that can get hot shouldn't sit that close to the cells.
   - **3 mm further out on each side:** 4 mm to the pack, 2 to the blower, and the rail still needs an opening.
   - **7 mm further out:** 8 mm to the pack, and the rail can stay closed: 2.0 mm drawn, 1.2 left with the tolerances. At 6 mm only 0.3 is left, so that needs a shallow pocket in the rail (found by lymb).
   - Both show from the front. Moving the pack to the left doesn't help: only 5 mm lie between it and the blower.
2. **Blower against nerv's waist plug:** 4 mm in the same place. E's pack sits 15 mm further back than in the old plan and pushed everything together lengthwise.
3. **The frame hasn't followed the pack.** The front plate now stands at x 28 to 30, but the strip over the pack and the brake board are still drawn at the old place, so the plate runs into the board and nerv's upper plugs into the strip. Moved back with the plate, the strip runs into the first two capacitors by 11 mm at most. So frame and brake board need one new drawing together.

## Agreed with nerv, for the new frame
- **The front plate stays flat behind nerv's board:** four round 6 mm spacers, no brackets, ribs or wider spacers at the holes, at least 9 mm from plate to board, insulated on the board's side. nerv puts parts up to 2 mm high on the back, outside an 8 mm circle around each hole.
- **The right rail ends at the front plate, x 30, over its whole height.** nerv's board has parts and plug cables along that whole edge (`J5`, `J22`, and `J23` on the back at about z 131 to 142), and board and rail overlapped by 1 mm.
  - By hand (`rail.ts`), with the motor's hole: alone it yields at 0.4 kN sideways instead of 1.4. With the front plate screwed on as its edge the sum gives about 6 kN, **which only counts once the screws and the buckling of the 2 mm plate are calculated.**
  - Fore-aft it's 0.5 kN instead of 0.7, or 1.1 at 5 mm thickness. A closed rail, with the motor 7 mm further out, also gives 1.1.
- **Room for those plugs:** 4.3 mm off the board and 15 mm past its edge for each of the three, cable bend included (nerv, from distributors, not measured). `J22`'s cable goes to the USB-C socket and mustn't be bent tighter. A real plug with its cable has to be measured before the frame is final.
- **Capacitor 4 has to stay clear of those cables as well,** not only of the shoulder motor.

## Would another battery help? (sizes and times from hart, rough)
| Layout | Outside, wide x deep | Here |
|---|---|---|
| Same 12 cells, 3 rows of 4 | 104 x 65 | fits between the rails (110), but then blower and pack plug lose their place beside it. In front of it they need about 17 to 21 mm, which uses up the 18 saved |
| The same with 5 mm barriers | 122 x 74 | **no,** wider than the space between the rails |
| 12 smaller cells | 72 x 74 | fits. Walking about 11 minutes instead of 23, with aged cells about 3 instead of 12 |
| Two layers | 82 x 46 x about 200 high | no, about 80 mm too tall |

So a deeper chest is the better way, if Cam agrees.

## The extra requests
| Request | Result |
|---|---|
| Brake board, full 8 mm, pack at 122 | fits in height, with nothing to spare: 1.2 mm to the strip and 1.3 to the neck plate, both used up by tolerances |
| Capacitors 3 and 4, single, outside the right rail | room to the skin and rail. Capacitor 4 is 0.7 mm from the shoulder motor, so it needs the motor further out or a new place |
| Cover over the resistor plates | fits: about 8 mm to the skin. A loose plate that has reached 180 C holds little heat: all four together would warm a 0.5 mm steel cover by about 30 K. By hand, plates taken as ceramic |
| Rail with openings for the capacitors | **not calculated.** The rail has to be redrawn for the motors first |
