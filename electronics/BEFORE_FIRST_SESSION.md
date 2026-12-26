# Hold list: what must exist, and what must not be made

**The one list of everything on hold, who owns it and what closes it.** Kept by kore. State of 2026-12-22, from `main` and the open pull requests. **Before each session tick [`../PRE_SESSION.md`](../PRE_SESSION.md).**

- **A new hold goes in here first,** then as a notice into its own folder. A hold is lifted by its owner here and there, in the same pull request.
- **Not on this list doesn't mean free to order.** Nothing gets ordered without Cam.
- **Boards and parts that are only under the tag `mini-look-locked-2026-12-25` are closed.** Don't order or make anything from there.
- **Closed** as owner: not to be built, no owner needed (coordinator).

> **RULE (coordinator, 2026-12-22): no battery cell in a head on a robot with today's nerv.** It only becomes possible with the nerv board that carries the gas wire, and then everything in part 2 still has to be done.

## 1. Blocks every session with the robot
**The first four block everything else.** The stop button, the support and the cut-off don't exist yet, and the port transistors aren't changed.

| What | Owner | Closed when |
|---|---|---|
| **Stop button on a cable** ([plan](stop-cable/PLAN.md)) | nerv | built, and its bench tests passed |
| **Overhead support** ([requirements](../mini/SUPPORT.md)). Nobody within 1.5 m of the feet while motors are on. **A sitting robot is never left free** until its rests exist (part 4) | rose | built, and its drop test passed |
| **Battery cut-off outside the robot.** A physical cut that a person reaches and works in a hurry, with the robot powered and maybe moving. Depends on no board ([`BENCH.md`](../mini/BENCH.md), section 8) | hart | chosen, built, and pulled under load |
| **No real motors on nerv's ports 1-4, 6 and 7** (set by the coordinator, 2026-12-22) | nerv | the port transistors are changed |
| Reactions to faults ("Which reaction in which case", nerv's `FIRMWARE.md`). Blocks any session with the robot standing | nerv, rose | agreed, and simulated by rose |
| **`Q1` measured by hand before every session** ([steps](nerv/STATUS.md)). For the first robot in its support this replaces the test at every start, which this board can't do (coordinator, 2026-12-23); the gap that remains: a `Q1` that shorts during a session stays hidden until the next check, and if the brake channel fails too in that time, the bus voltage has no safe limit ([why](BUS_VOLTAGE.md)). **Open again before walking without a rope, and for the next board version** | nerv | both limits read on a known good board at the first power-up; after that a box before every session |
| Power to the legs only once both blowers report speed | nerv | programmed and tested. nerv has confirmed it as a requirement |
| First service check "heat switch" ([steps](SERVICE_CHECKS.md)) | kore | passed on the built supply |

## 2. Blocks some sessions

| What | Blocks | Owner | Closed when |
|---|---|---|---|
| Finish the step and stand still without the head | walking outside the support | rose, nerv | shown under the support |
| Gas wire on pin 6, and the panel's latch | a cell in the head | nerv, next board; kore | built, service check passed |
| Service functions A and B for "gas latch" | a cell in the head | nerv | programmed. Steps are agreed |
| How a person clears the lock after real gas | a cell in the head | nerv | decided and written down |
| Gas text for people. **Draft, not approved, not to be printed on anything** | a cell in the head | hart; only Cam decides whether anyone outside is asked | approved |
| **Finger protection at the neck.** Its shape is open, a ribbed soft cover is out (Cam). Rule (coordinator, 2026-12-22): until then nobody within reach of the head, in any pose on the robot ([`SIT.md`](../mini/sit/SIT.md)) | anybody near the head | skul: shape. hart: test | its test passed ([#221](https://github.com/muni-works/rook/pull/221), `battery/HEAD_LFP.md` 6b) |
| Naming the joint when a drive reports "trips unproven" or "position unknown" | torc drives. Not the mini's first sessions | nogn: head. torc firmware: drive | both exist |

## 3. Boards: do not order

| Board | Why | Owner | Closed when |
|---|---|---|---|
| [nerv](nerv/STATUS.md), rev A2 and A3 | 30 A input joined by 0.11 mm tracks | nerv | new power copper, gate passed, Cam |
| Brake board ([#222](https://github.com/muni-works/rook/pull/222)) | retired (Cam, 2026-12-23), replaced by a [small channel on nerv](brake/CHANNEL.md) | **closed** | never, not to be built |
| Back [panel](panel/PLAN.md) and its supply ([#231](https://github.com/muni-works/rook/pull/231)) | retired (Cam, 2026-12-23) | **closed** | never, not to be built |

## 4. Body: do not make

| Part | Why | Owner | Closed when |
|---|---|---|---|
| [Mini frame](../mini/TO-WALKING.md): legs, torso, waist, neck flange | wrong motor mounts, no screw holes | rose | redrawn, a real motor measured, each file measured |
| [Mini pelvis](../mini/body/PELVIS.md), hip arms, waist bracket | redrawn, not reviewed | rose | review, a real motor of each type, exports cleared |
| Mini: narrow shoulders, frame posts, shoulder plates, neck plate, chest skin (`NARROW.md`, [#192](https://github.com/muni-works/rook/pull/192)) | box sketch and hand sums only | rose; shoulder plates lymb | Cam has decided, drawn, a real motor measured, each file measured |
| Mini: rests for sitting without power | nothing drawn | rose | drawn, checked for fingers, tested |
| Mini covers: chest, pelvis, waist, legs | wrong or solid shapes | rose | hollow, exports checked |
| [Full body](../full/body/FASTENER_AND_METAL_AUDIT.md): all metal, chest, pelvis and waist covers, **and buying motor screws** | wrong motor mounts, wrong exports | rose | redrawn, exports checked |
| One RS06, RS02 and RS00 to measure | not bought | Cam | Cam decides |

## 5. Arm and tools: do not make

| Part | Why | Owner | Closed when |
|---|---|---|---|
| [Full arm redesign](../full/arm/REDESIGN.md) | on hold | Cam | Cam |
| [Mini arm](../mini/arm/build/MINI-BUILD.md): base hat-channel, turret | wrong holes, sketch only | lymb | redrawn |
