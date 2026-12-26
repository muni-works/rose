# electronics

**Before each session:** tick [`../PRE_SESSION.md`](../PRE_SESSION.md). [`SERVICE_CHECKS.md`](SERVICE_CHECKS.md) has two checks for faults that nothing else finds. **Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](BEFORE_FIRST_SESSION.md).

| board | what it is |
|---|---|
| [`nerv/`](nerv) | **DO NOT ORDER yet** ([`STATUS.md`](nerv/STATUS.md)). One per robot: power, stop and the motor buses. |
| [`nerv-pro/`](nerv-pro) | **Routed on 6 layers, nothing ordered.** The bigger power board for rook full. The mini keeps `nerv`. |
| [`stop-cable/`](stop-cable) | **Plan only, nothing drawn.** Stop button on a 5 m cable for the person at the overhead support ([`PLAN.md`](stop-cable/PLAN.md)). |
| [`panel/`](panel) | **Plan only, nothing drawn.** Power button, light, sounder and chest fan on the robot's back ([`PLAN.md`](panel/PLAN.md)). |
| [`brake/`](brake) | **On paper, nothing built.** Small brake channel for nerv, the load box and the 60 V test for the motors. |
| [`brand/`](brand) | The Muni logo as SVG and KiCad footprints, for board art. |

**Anything on the mini's 48 V: which net can reach which voltage is in [`BUS_VOLTAGE.md`](BUS_VOLTAGE.md).** Each board states its net and links there.

nerv builds from its own folder: `nerv/build.sh`, then `nerv/drc.sh`. What each needs is at the top of the file.
