# Copper check

Checks that every via, trace and copper area laid by hand in the Loon is in the final board file, at the same place, size or outline, layer and net. It can also check that the fab files hold all of the board's vias and traces.

`vcad route` and `vcad fab-prep` can delete or shorten hand-laid copper. KiCad's DRC doesn't notice while the net stays connected: hart-bms-hv lost 102 of 112 heat vias on `FET_MID` that way.

It also finds **vias on copper of another net**: in a pad, only over its edge, on a trace, or on another via. KiCad can hide these: unless the via hangs on its own trace, it gets the net of the copper it touches, and no short is counted. nerv had a 48 V via in a 3.3 V pad that way, with 0 shorts in KiCad 10.0.9.

```
vcad export board.loon board.vcad --no-cache
node shared/copper-check/copper.ts board.vcad board.kicad_pcb [--fab DIR] [--signal NET]... [--finished] [--json]
node shared/copper-check/copper.ts board.vcad [--json]
node --test shared/copper-check/copper.test.ts
```

Needs Node 22.18 or later. It has no dependencies. `--fab` takes the folder with the unzipped Gerber and drill files that go to the shop. Export the Loon at the commit you're checking.

**With the Loon alone** it only looks for vias on foreign copper. Use it while laying vias, before there is a board. It doesn't replace the run with the board file.

| Result | Meaning |
|---|---|
| kept | There, within 0.01 mm, with the same size, layers and net. A trace may be split or joined |
| changed | In the right place, with another size, layer span or net. For an area: another outline, net or priority |
| shortened | Only part of the trace is left |
| missing | Not there |
| SHORT | A via's copper overlaps a pad, trace or via of another net. "net none" is a pad without a net: give it one in the Loon if the connection is meant |
| not filled | The area's outline is right, but there's no copper in it. Refill the board and save it |

Exit code 0: everything is kept and no via touches foreign copper. 1: something isn't, an area is only on the board, or the fab files lack a via or trace. 64: nothing could be compared, which isn't a pass.

**If it says parts are elsewhere, the board was made from another Loon.** The missing copper then says the board is out of date, not that the router deleted it.

**An area that's on the board but not in the Loon fails too**, because a board made again from the Loon won't have it.

- `--signal NET` allows it for a net that carries no power. Say why in the fab README.
- `--finished` only lists such areas. It's for boards finished before 2026-12-22, until they're redone.

**What it doesn't check**

- Shorts that KiCad hid before it saved the board, on vias the Loon doesn't have. For those the check only knows the board's net. If the via's own trace is still there, it shows up as a short.
- Clearance. A via close to foreign copper without touching it is KiCad's job, and KiCad does report that. Traces on foreign copper too.
- Vias inside filled areas of another net.
- How much of an area is filled, and areas in the fab files.
- Keepouts. It prints how many the Loon has.
- Curved traces. It prints how many the board has.
- Extra vias and traces that aren't in the Loon. Routed copper is expected there.
- Nets in the fab files, which name none. There it compares place, size and layer, and for vias the hole only.
