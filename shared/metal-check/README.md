# Metal check

Finds copper of another net under or beside a part's own metal.

A terminal, a cooling face or a shunt's end often reaches past its solder pad. If a via, a track or a copper area of another net lies there, only the solder mask is between them. **KiCad's DRC doesn't see it:** it knows the pads, not the part. On nerv the shunts' ends are 2.21 mm long and the footprint was the one for 1.19 mm, so 48 V metal lay on vias of the stop line, and every check passed.

```
node shared/metal-check/metal.ts board.kicad_pcb board.metal.json --parts board.parts.json --volts board.volts.json [--filled] [--table] [--json]
node --test shared/metal-check/metal.test.ts
```

- Give it the board KiCad has refilled (`drc.sh` leaves it in `real/`), with `--filled`. A board without filled areas still gets its vias, tracks and pads checked, but not its areas.
- `board.metal.json` holds, for every order number, the maker's drawing with its page and the largest metal it allows. **A part that isn't in it fails the check.** `open` marks a part without a drawing: its metal is an assumption.
- Each part's metal is the largest the drawing allows, set down out of place. How far, and how much must be left, depends on its class:

| Class | Which parts | Out of place | Left at a dangerous pair | Left at any other pair |
|---|---|---|---|---|
| Large | everything that isn't in `light`, and every chip with a metal pad underneath or bare metal at its side | 0.15 mm | **0.3 mm** | 0.15 mm |
| Small (`light`) | 0402 to 0805, SOT, SOD, crystals, chips without a metal pad: the solder pulls them straight | 0.1 mm | **0.13 mm** | must not touch |
| Lead wholly on its own pad | any part | as its part | must not touch | must not touch |

- Dangerous: one side can be above 5 V, or above 10 V when something fails, or is on the stop chain, or the part is named in `danger.parts`. A net without a voltage counts as dangerous. "Must not touch" is 0.01 mm.
- A lead that stays on its own pad when it's centred has the pad's clearance, so it only must not touch.
- `accepted` holds named exceptions: one via at one place, how close it may be, who agreed, why, and when it ends. Moved, closer or no longer needed, it fails the check.
- Copper of a net on the part's own next pad may come as close as that pad: its maker put it there.

`--table` prints every part type once: its drawing, its largest metal, its footprint, and how far the metal reaches past the pads.

Exit 0: nothing too close, every part known. 1: something is. 64: nothing compared.

**What it doesn't check:** metal of two parts against each other, metal above the board such as a tall can, screws and washers, and whether the numbers in the file are the drawing's. Somebody has to compare those with the drawings.
