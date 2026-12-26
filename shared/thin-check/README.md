# thin-check

Finds the pads of a power net that only a thin track connects. KiCad's design rules don't see them: any track counts as connected. On nerv pro they let the 2.7 A charger current run through 0.15 mm tracks.

```
node shared/thin-check/thin.ts board.kicad_pcb board.thin.json [--json]
```

It takes every track thinner than `wide` (1 mm) out of each power net, and looks which pads are then cut off from the rest. The board must have its areas filled, so `drc.sh` runs it on the board KiCad just filled.

The file next to the board has:

- `nets`: the power nets. Every pad counts.
- `partly`: nets where only the named parts count. That's ground: chips and small parts carry little current to it.
- `thin`: the pads that may hang on a thin track, each with the reason. A pad that is listed but no longer cut off is an error too, so the list stays true.

The test makes sure that every net and ground part of the board's via-check file is in the list.

**What it doesn't check:** how wide or long an area is, a track of 1 mm or more that is still too thin for its current, and power nets that nobody listed.
