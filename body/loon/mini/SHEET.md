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
| Waist hub (1) | 7075 bar, turned | fine 1.5 | 147 | drawn, clamping rings open |
| Neck bracket (1) | 5052 sheet, 6 mm, two folds, radius 10 | fine 2.0 | 166 | drawn |
| Pelvis side plates (2), waist bracket (1) | 7075 plate | not calculated for the new hips | - | not drawn |
| Hip arm (2) | milled 7075 | fine 1.56 at 207 N.m, stays outside radius 45 round the roll motor (its lugs reach 44) | 281 | strength model only |
| Upper thigh (2) | milled 7075, flat plates with angles still to be compared | not final | about 170 | strength model only |
| Lower thigh (2) | milled 7075 | **below the goal of 1.5: about 1.3 at 408 N.m on the knee stop, about 1.1 at 475** (scaled from a fine run that reached 374), gets redrawn | 426 | strength model only |
| Shin (2) | milled 7075 | to be calculated again for the knee stop | about 440 | old drawing |
| Foot lugs (4), ankle crosses (2) | extruded bar, sawn, drilled | to be calculated again for the ankle stop | - | old drawing |
| Cranks (4), foot plates (2) | flat plate | over 2.5 with the old loads | - | old drawing |
| Handle for the hoist (1) | milled 7075 | 1.56 at 2.4 kN | 75 | [`HANDLE.md`](HANDLE.md). **Nothing hangs from the robot until it is made and tested with weights** |

**Why the hip arm is milled:** it turns a corner between two motors that stand at a right angle, with only 12 mm of room in front of the lower one. Folded from sheet it needs 8 mm of steel, weighs 625 g instead of 281 and stands 10 mm further back.

**Fatigue is open for every part in the path of the legs.** Nothing here covers it.
