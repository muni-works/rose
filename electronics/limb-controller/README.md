# nerv · limb-controller v0.2

**HOLD · Do not fabricate, populate or power. NO FAB.** This is a routed study, not a release
candidate. Start with [the review](review/review.md): 11 Stop gates are open, and several are
circuit errors rather than missing tests.

nerv is the productized rose limb controller: STM32H723, LM5060 hot-swap, brake chopper, optional
e-stop, 3+1 CAN-FD, USB-C, Ethernet. Design intent is in [DESIGN.md](DESIGN.md). The source is
`arm_controller.loon` → vcad → KiCad.

| check (KiCad 9.0.3, no exclusions) | v0.2 |
|---|---:|
| layers / size | 6 / 150 × 46 mm |
| segments / vias | 1,829 / 914 |
| DRC violations / unconnected | 3 silk warnings / 0 |
| schematic parity issues | 84, none between named nets |
| ERC errors / warnings | 0 / 216 |
| opens with tracks < 0.70 mm removed from 48 V and GND | **17** |
| generic 4-layer DFM | fails on layer count; 259 via-in-pad sites |
| BOM, 82 of 97 lines priced (LCSC 2026-12-16) | ≈$67.62 at q1 / ≈$54.96 at 100 boards, partial |

## Reproduction

The **routed board does not rebuild reproducibly**. vcad is not pinned, the router is
non-deterministic, and hand-fix passes edit the board (gate S11). What does reproduce is the review:

~~~sh
sh review/check.sh   # verifies review/checksums.sha256, reruns DRC+parity, ERC, netcheck, DFM and strip tests on a scratch copy
~~~

`fab.sh` and `pcbway_bom.py` produce fabrication outputs. Do not run them while this HOLD stands.
No production plots, orders or quotes are included.
