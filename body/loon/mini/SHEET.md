# Mini body: which metal part is made how

**DO NOT MAKE, nothing released.** Calculated, nothing weighed or tested. Everything structural is aluminium. Steel only for screws, pins and bearings. Arm and head parts aren't in here.

- **Order of choice:** flat plate or folded sheet first. Folded parts must not need hardening afterwards. Milled only with a reason.
- **Margin** = lowest yield accepted on the certificate divided by stress. Goal 1.5. 7075 at 435 MPa, 6061 at 240, 5052 at 160.
- **Coarse** = 2 mm blocks, a first look only. **Fine** = 1 mm blocks. No part gets released on a coarse number.
- 7075 can't be folded, and its cut edges shouldn't be lasered: waterjet or routed.

| Part (number) | Made from | Margin | Grams each | State |
|---|---|---|---:|---|
| Chest uprights, front and rear (1 + 1) | 7075 plate, 8 and 10 mm, flat | fine 2.6 and 2.2, [`CHEST-SHEET.md`](CHEST-SHEET.md) | 465, 706 | drawn |
| Chest deck (1) | 7075 plate, 8 mm, flat | fine 9.3 | 148 | drawn |
| Angles at the deck (4) | 6061 angle, sawn | fine 2.4 | 17 | drawn |
| Waist hub (1) | 7075 bar, turned | fine 5.5, [`PELVIS.md`](PELVIS.md#waist-joint) | 162 | drawn |
| Clamping rings for the waist bearing (1 + 1) | 7075, 2 mm | not calculated | 10, 9 | drawn |
| Neck bracket (1) | 5052 sheet, 6 mm, two folds, radius 10 | fine 2.0 | 166 | drawn |
| Pelvis halves (2), waist cage (1) | milled 7075 | coarse 2.1 and 1.50, [`PELVIS.md`](PELVIS.md) | 315, 263 | drawn |
| Hip arm (2) | milled 7075 | fine 1.57, [`PELVIS.md`](PELVIS.md) | 329 | drawn |
| Upper thigh (2) | milled 7075 | fine 1.51, [`LEG.md`](LEG.md) | 297 | drawn |
| Lower thigh (2) | milled 7075 | fine 1.50, [`LEG.md`](LEG.md) | 520 | drawn |
| Shin (2) | milled 7075 | coarse, **below 1.5 in 23 of 95 simulated falls,** see [`LEG.md`](LEG.md) | 559 | drawn |
| Foot (2) | milled 7075 | fine 1.51 | 294 | drawn |
| Cranks (2 + 2), crosses (2), rods (2 + 2) | 7075 | 1.46 and 1.43 the cranks, [`LEG.md`](LEG.md) | 18, 17, 32, 12, 4 | drawn |
| Handle for the hoist (1) | milled 7075 | 1.56 at 2.4 kN | 75 | [`HANDLE.md`](HANDLE.md). **Nothing hangs from the robot until it is made and tested with weights** |

**Why the hip arm is milled:** it turns a corner between two motors that stand at a right angle, with only 12 mm of room in front of the lower one. Folded from sheet it needs 8 mm of steel, weighs 625 g instead of 329 and stands 10 mm further back.

**Fatigue is open for every part in the path of the legs.** Nothing here covers it.
