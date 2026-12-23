# electronics

**Before each session:** tick [`../PRE_SESSION.md`](../PRE_SESSION.md). [`SERVICE_CHECKS.md`](SERVICE_CHECKS.md) has two checks for faults that nothing else finds. **Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](BEFORE_FIRST_SESSION.md).

| board | what it is |
|---|---|
| [`brain/`](brain) | **Superseded by [`nogn/`](nogn), kept for reference. Unrouted, do not order.** The compute board: RK3588S2 + STM32H7, split into a compute module and a carrier. Schematic and placement exist; routing and the pre-order checks in its [`DESIGN.md`](brain/DESIGN.md) are open. That file also has the electronics plan: one [`nerv/`](nerv) per robot, with nogn as the brain. |
| [`limb-controller/`](limb-controller) | **DO NOT ORDER, superseded by [`nerv/`](nerv)** (see its [`DESIGN.md`](limb-controller/DESIGN.md)). The original per-limb board: its 10 A power path is joined by 0.15 mm tracks. Kept because `brain/` builds with its footprints and scripts. |
| [`hart-bms-lv/`](hart-bms-lv) | **DO NOT ORDER, on fab hold** (see its [`DESIGN.md`](hart-bms-lv/DESIGN.md)). 3S smart BMS for the head pack; the mini variant is parked because that pack is 2S (BQ76952 + BQ7718 + RP2350A + optional BQ25713 charger block). Schematic written in loon, exported to KiCad via vcad ([`DESIGN.md`](hart-bms-lv/DESIGN.md)). |
| [`stop-cable/`](stop-cable) | **Plan only, nothing drawn.** Stop button on a 5 m cable for the person at the overhead support ([`PLAN.md`](stop-cable/PLAN.md)). |
| [`panel/`](panel) | **Plan only, nothing drawn.** Power button, light, sounder and chest fan on the robot's back ([`PLAN.md`](panel/PLAN.md)). |
| [`brake/`](brake) | **On paper, nothing built.** Small brake channel for nerv, the load box and the 60 V test for the motors. |
| [`brand/`](brand) | The Muni logo as SVG and KiCad footprints, for board art. |

**Anything on the mini's 48 V: which net can reach which voltage is in [`BUS_VOLTAGE.md`](BUS_VOLTAGE.md).** Each board states its net and links there.

Both boards build from their own folder:

```bash
(cd limb-controller && ./build.sh)   # loon -> KiCad schematic, netcheck, ERC, PDF
(cd brain && ./build.sh)             # uses limb-controller's shared footprints and scripts
```
