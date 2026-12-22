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
- Whether the source footprint fits the real part. That is the pin check's job.
- Nets, silkscreen and courtyard.
- The outline and rules of keepouts inside a footprint. It compares only their number, and names the footprints that have some.
- Pads on inner layers that KiCad leaves out because nothing connects there.
