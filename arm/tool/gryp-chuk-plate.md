# gryp's chuk plate

One part, 7075, the same for gryp and gryp mini. Drawing `gryp-chuk-plate.loon` (written by `gryp-chuk-plate.mjs`), file `gryp-chuk-plate.stl`.

**Not released for making yet.** sha256 of the file: `ca0b43fcdc7951eefc518c39887b67965f9b32cef46d2f0bda3ce47de56eed57`. Use exactly this file, a new export has to be measured again. The one before (`6b2be906…`, 5 thick) is **do not make**: gryp's top disc hits the claws of the final arm half by 1.0, and its lugs don't reach the springs.

**Don't rely on the clamp until the spring is drawn and tested.** Only its thickness is known. How far it stands up when free (0.6) is an assumption, and in the tightest case its stress may be at the steel's limit.

## Sizes to hold

![section](gryp-chuk-plate-sizes.svg)

| | Size | On | Why |
|---|---|---|---|
| A | rest face to the back of the lug, **2.55 ± 0.05** | plate | room for the spring |
| B | plate thickness, **7.0 ± 0.1** | plate | keeps gryp's top disc off the claws, 1.0 |
| C | rest face to the claw's end lands, **3.60 ± 0.05** | arm half | room for the spring |
| D | rest face to the end of the claws, **6.0 ± 0.1** | arm half | same as B |
| E | lug thickness, **2.35 + 0 / − 0.1** | plate | the front of the lug must stay behind the rest face |
| F | spring thickness, **0.75 ± 0.03** | spring | bought sheet |

**Assumption: 0.13 for the whole stack,** that is C 0.05 + A 0.05 + F 0.03, all at their worst at once. Not from a shop. If a shop can't hold it, work it out again before ordering.

## Along the axis (`chuk-mate.rs`, on the exported files, both final arm halves)

| | Room behind the flat spring | Spring pressed | Force of one spring, by hand |
|---|---:|---:|---:|
| tightest | 0.17 | 0.43 | 135 to 217 N |
| nominal | 0.30 | 0.30 | 94 to 151 N |
| loosest | 0.43 | 0.17 | 54 to 86 N |
| lug 0.2 too thick | 0.10 | 0.50 | doesn't jam |

The room is also how far the tool can be pulled off the face when the springs give. The contacts reach 0.8.

- **Way in, turn, lock:** goes in only one way, ground first, enable last, no wrong contacts, also with 0.4 of side play and 1.5 degrees of twist. Least room between lug and claw is the same all the way.
- **File against the drawing:** closed, 12.20 cm3, nothing over 0.05 off.
- **Lug, one taking everything, by hand:** 76 MPa at 487 N, 296 at 1,900 N. 7075 gives at about 500.

      rustc --edition 2021 -O chuk-mate.rs && DISC=28.5 ./chuk-mate arm-half.stl gryp-chuk-plate.stl pads.stl 0.4 1.5

## What it changes on gryp

- 2 mm further out. The plate is about 34 g, 10 more than the 5 thick one.
- **Four M3 x 10 flat heads, not M3 x 8.** The spines use M3 x 8 flat heads that look the same. In the 7 thick plate those would hold on less than 2 mm of thread.
- gryp mini comes to 444 g with the plate, contact ring and screws. Its limit was 442.
