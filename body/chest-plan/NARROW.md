# Narrow shoulders for the mini: does it fit?

**Box check, started 2026-12-22. DO NOT MAKE.** Cam picked the direction ("full idea and mini idea are best so far"). No size here is final. Arm sizes are lymb's estimates, nothing is measured.

| | Planned |
|---|---|
| Torso | 55 mm longer, legs unchanged, 1.07 m tall |
| Shoulder motor's face | 78.5 mm from the middle, above the battery |
| From there to the upper arm's axis | about 63 mm (89 before), same motors |
| Across the shoulders | about 367 mm |
| Neck | skul's slim neck, its turn motor in the top of the chest. So the shoulder motors don't move further in |
| Battery | keeps its 10 mm per side for the barriers |

## Order
1. **The end stop that catches a falling arm. Open, lymb. Without one, no narrow shoulder.**
2. Shoulder: motors, bearing, cable loop over the full range. Open, lymb.
3. Chest: gas path, cooling air, nerv's board, brake board. Open.
4. Arm against the body: first result below.
5. Sitting down and getting up with the new widths. Not started.

## Arm against the body, first result
Script `narrow.ts`. Simple shapes, no tolerances, hand counted as wide as the forearm. "Limp" is an arm hanging straight down.

| Shoulder motor's face to arm axis | Across the shoulders | Limp arm to thigh | Outward lean for 8 mm of air | Upper arm to the chest's side | Hand past the middle in front, inner stop as today | Same, inner stop at that lean |
|---:|---:|---:|---:|---:|---:|---:|
| **63 mm** | **367 mm** | **-7 mm, touches** | **2.5 degrees** | **15 mm** | 158 mm | **137 mm** |
| 71 | 383 | 0 | 1.5 | 22 | 150 | 133 |
| 79 | 399 | 8 | none | 30 | 142 | 130 |
| 89 (before) | 418 | 18 | none | 40 | 132 | 120 |

- **At 367 mm a limp arm would rest on the thigh.** The inner stop has to hold it about 2.5 degrees outward. The hand still reaches further across the front than with the wider shoulder, because the shoulder sits further in.
- **Fingers can get pinched:** 15 mm between upper arm and chest is less than the 25 mm we ask for elsewhere. Either about 20 mm more in total width, or a soft or closed gap there. Open.
- **Not counted yet:** legs moving outward, a real gripper, thick clothes on the arm, twisting the upper arm near the chest, the arm while sitting.

## Top of the torso, one shared interface (draft: skul neck, gryp chuk, rose torso)
Heights from the chuk's top face, up is plus.

| | Value | From |
|---|---:|---|
| Space in the chest for the turn motor, plugs included, wires leading down | at most 50 mm wide, 30 mm deep | skul, rose |
| Air from there to each shoulder motor | about 7 mm, for tolerance, cables and heat | rose |
| Head's underside | +44 mm | skul |
| Nod axis | +71 mm | skul |
| Crown | about +164 mm | skul |
| Chin at its lowest, every nod | about +27 mm | skul |
| Weight above the chuk | about 1.3 kg, of it 0.95 nodding | skul, estimate |
| Balance of the nodding part | 8 mm behind the neck axis, 26 above the nod axis | skul, estimate |
| Chuk: outer size, screws, height, which way the wires go | **open** | gryp |
| Heat of three motors close together | **open** | rose |
| Does the neck motor block the gas path or a barrier? | **open** | hart |
