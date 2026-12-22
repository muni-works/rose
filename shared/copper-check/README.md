# Copper check

Checks that every via and trace laid by hand in the Loon is in the final board file, at the same place, size, layer and net. It can also check that the fab files hold all of the board's vias and traces.

`vcad route` and `vcad fab-prep` can delete or shorten hand-laid copper. KiCad's DRC doesn't notice while the net stays connected: hart-bms-hv lost 102 of 112 heat vias on `FET_MID` that way.

```
vcad export board.loon board.vcad --no-cache
node shared/copper-check/copper.ts board.vcad board.kicad_pcb [--fab DIR] [--json]
node --test shared/copper-check/copper.test.ts
```

Needs Node 22.18 or later. It has no dependencies. `--fab` takes the folder with the unzipped Gerber and drill files that go to the shop. Export the Loon at the commit you're checking.

| Result | Meaning |
|---|---|
| kept | There, within 0.01 mm, with the same size, layers and net. A trace may be split or joined |
| changed | In the right place, with another size, layer span or net |
| shortened | Only part of the trace is left |
| missing | Not there |

Exit code 0: everything is kept. 1: something isn't, or the fab files lack a via or trace. 64: nothing could be compared, which isn't a pass.

**If it says parts are elsewhere, the board was made from another Loon.** The missing copper then says the board is out of date, not that the router deleted it.

**What it doesn't check**

- Copper areas, on the board or in the fab files.
- Curved traces. It prints how many the board has.
- Extra copper that isn't in the Loon. Routed copper is expected there.
- Nets in the fab files, which name none. There it compares place, size and layer, and for vias the hole only.
