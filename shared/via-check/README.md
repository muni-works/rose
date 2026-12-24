# Via check

Finds the places where a high current changes layers through too few vias. **KiCad's DRC doesn't see it:** for KiCad one via is a connection. On nerv one port's shunt got its whole current through three vias, and the brake transistor reached ground through one or two, and every check passed.

```
node shared/via-check/vias.ts board.kicad_pcb board.current.json [--json]
node --test shared/via-check/vias.test.ts
```

- Give it the board KiCad has refilled (`drc.sh` leaves it in `real/`, and runs this check on it). Without filled areas it stops with 64.
- `board.current.json` lists each high-current path: the net, the parts the current comes from and goes to, and the lasting current of all of them together.
- For each path it counts the smallest number of vias that have to carry the whole current side by side: taking out that many would cut the path. Many vias at one end don't make up for few at the other.
- A path needs its current divided by `each`, and never fewer than `fewest`.

Areas, pads and tracks from 1 mm wide count as conductors. Thinner tracks don't, so a path that only has those is reported as not connected.

Exit 0: every path has enough. 1: one has too few or isn't connected. 64: nothing compared.

**What it doesn't check:** how wide or long the copper between the vias is, how evenly the vias share, how warm they get, and whether the list of paths is complete. A new part on a high-current net has to be added by hand.
