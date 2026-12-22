# Pad check

Compares every pad of the final KiCad board with its source footprint: the full copper outline with all its drawn pieces, place, size, turn, hole, layers, mask opening and paste. Copper, mask and paste drawn in the footprint itself are compared too.

vcad gets some pads wrong, in its Gerbers and in the boards it writes:

- copper that is offset from the hole is drawn in the wrong place
- pads drawn from several pieces lose some of them
- offset, chamfered and trapezoid pads aren't mirrored when the part is on the back (`vcad route` and `vcad fab-prep`, build 96ad2432b, found with this check)

**KiCad's DRC doesn't notice,** because it only sees the board it is given. A clean DRC on a board vcad wrote doesn't prove that the pads are right. This check uses none of vcad's code to read the board and the footprints.

```
node shared/pad-check/pads.ts board.kicad_pcb --footprints DIR [--footprints DIR]... [--loon board.vcad] [--json]
node --test shared/pad-check/pads.test.ts
```

Needs Node 22.18 or later. It has no dependencies.

- `--footprints` is a folder that holds `LIBRARY.pretty` folders. Give the product's own and KiCad 10.0.9's. **For the order gate only a run against 10.0.9 counts.** KiCad changes its footprints between versions, so a board made with 9.0.3 can differ without a mistake: a run against 9.0.3 tells the two apart.
- `--loon` is the Loon, exported with `vcad export board.loon board.vcad --no-cache` at the commit you're checking. With it, each part's footprint name, place, side and turn are compared too. **An order needs it.**

KiCad's own footprints, from the same image as the DRC:

```
c=$(docker create kicad/kicad:10.0.9); docker cp $c:/usr/share/kicad/footprints kicad-footprints; docker rm $c
```

| Result | Meaning |
|---|---|
| wrong | The pad differs from its source, is missing, or isn't in the source. Or the footprint has another number of keepouts than its source. The line gives both values, in the part's own axes in mm |
| not checked | No source found, two different sources for one name, or something this check can't read, such as a copper area inside a footprint. Never a pass |

Exit code 0: every pad matches. 1: something is wrong or not checked. 64: nothing could be compared, which isn't a pass.

Tolerance: 0.002 mm, and 0.05 degrees for a part's turn.

**What it doesn't check**

- The fab files. Export them from the checked board with KiCad, never with vcad.
- Whether the source footprint fits the real part. `lands.ts` checks that somebody compared it, see below.
- Nets, silkscreen and courtyard.
- The outline and rules of keepouts inside a footprint. It compares only their number, and names the footprints that have some.
- Pads on inner layers that KiCad leaves out because nothing connects there.

## Does the footprint fit the real part?

`pads.ts` can't tell: it only compares the board with our own source. kore's `U4` had a footprint with two pads lying across both of the chip's long pads, which would have shorted its 5 V input to its output, and every check passed.

`lands.ts` lists every footprint that isn't byte for byte the KiCad 10.0.9 one: drawn by us, edited, or from elsewhere. Each needs a record that a named person has compared it with the maker's drawing.

```
node shared/pad-check/lands.ts board.vcad|board.kicad_pcb --footprints DIR [--footprints DIR]... --kicad DIR [--json]
node --test shared/pad-check/lands.test.ts
```

- `--footprints` is the product's own folder, as above.
- `--kicad` is the complete footprint folder from the `kicad/kicad:10.0.9` image. The check hashes all of it and stops if it is another version or has been changed.

The record is a file beside the footprint: `NAME.land.json` next to `NAME.kicad_mod`.

```json
{
  "footprint_sha256": "sha256sum NAME.kicad_mod",
  "part": "TI TPS259470ARPWR",
  "drawing": "TI 4225183/A, land pattern, SLVSFC9C page 73",
  "date": "2026-12-22",
  "drawn_by": "who drew the footprint",
  "checked_by": "somebody else",
  "seen_from": "top",
  "fits": { "position": true, "size": true, "pin_numbers": true, "pin_1_mark": true }
}
```

- **Compare every pad** with the maker's drawing: position, size and pin number, seen from the top, and the pin 1 mark on the silkscreen. Work from the drawing, not from the notes of whoever drew the footprint. If the maker shows the part from below, turn the drawing over first and say so in `drawing`.
- Write `false` for whatever doesn't fit. The footprint then counts as wrong.
- `pin_1_mark` may be `"not needed: "` with a reason, for example two equal pads. The other three can't.
- For a footprint without a maker's drawing, such as a hole, a lug or a pad for a wire, `drawing` names what it was compared with: the screw, the lug's sheet, our own part's Loon.

| Result | Meaning |
|---|---|
| fits | The record is complete, belongs to exactly this file, and somebody other than the drawer signed it |
| wrong | The comparison found something that doesn't fit |
| not checked | No record, an incomplete one, one signed by the drawer, or the footprint has changed since. Its sha256 is printed. Any change counts, even a comment |

Wrong and not checked both block the order. The exit codes are the same as above. Footprints without pads, copper, mask or paste, such as art and notes, need no record.

**It can't tell** whether the comparison was done well, or whether an unchanged KiCad footprint is the right one for its part. The second is point 5 of the order gate in `LOON.md`.

**Same outline and pin count doesn't mean the same land.** TI has several packages under one name that differ only in the centre pad, told apart by the last letter: nogn's LM5145 is RGY0020B (1.7 x 2.7 mm), KiCad's footprint is RGY0020A (2.05 x 3.05 mm). That took 0.17 mm from the gap to the 48 V pins, and no check saw it. So compare the letter and the centre pad with the drawing at the end of the part's own data sheet.
