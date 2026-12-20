# Python to Rust port plan (plan only, nothing written)

Rule: no new Python for CAD/ECAD. These exist today and are called from build.sh or the place flow.

| File | Lines | Job | Target | Needs from vcad |
|---|---|---|---|---|
| lib/gen_syms.py | 115 | generate .kicad_sym for nxhat parts | vcad (export reads loon part pins) | emit symbols from loon [part] pin maps, so the lib step disappears |
| lib/sch_attrs.py | 15 | PWR_FLAG and hole attrs off BOM/board | vcad export | loon attrs: exclude_from_bom, exclude_from_board on power flags and holes |
| stuff.py | 34 | DNP/variant/tier stuffing on the schematic | vcad export | variant and tier args to export, DNP attr output |
| netcheck.py | 53 | loon vs schematic netlist parity | vcad (loon netlist vs kicad_sch import) | a netlist diff command |
| lib/sodimm_block.py | 45 | SO-DIMM block gen | loon macro | loon function that emits the pin rows, no codegen |
| place/place.py | 378 | courtyard-aware placement, LOWZONE under tall sockets | Rust in vcad placer | courtyard/height model, per-side boxes, low-zone constraint, EcadPlace output |
| place/tools/astar_fix.py | 388 | A* fix-up routing of leftovers | vcad autorouter | targeted reroute of named nets, via-in-pad policy, DRC-aware |
| place/tools/hand_finish.py | 65 | final hand routing, writes hand_finish.log | vcad autorouter CLI | scripted route commands plus log |
| place/tools/via_stub.py | 91 | via stubs for pads | vcad router | via-in-pad generation with fill/cap flag |
| place/tools/{ripup,drop_added,drop_dangling,fill_zones}.py | 92 | board cleanup | vcad board ops | rip-up by net, dangling track removal, zone fill |

## Order
1. Ask vcad: does main compile against current tang, and which of the above exist already (autorouter, DRC, zone fill, export variants)? Message sent, no reply yet.
2. Move build.sh steps 9, 13-15 into vcad export (smallest, 217 lines total).
3. Placer and router tools only after the 18 open nets are decided, since they define what the router must do.
4. kicad-cli stays for ERC/PDF until vcad has its own; it is not CAD modeling.

Blocker today: neither vcad nor kicad-cli is installed on mew, so nothing here can be built or verified there.
