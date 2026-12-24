# Braking on the first robot

**Cam, 2026-12-23: "Small brake on nerv. Retire brake board".** One small brake channel on nerv, and hart's battery in the chest. By hand (`support.ts`), simulated or read from makers' pages. **Nothing is measured, ordered or built.** Circuit: [`CHANNEL.md`](CHANNEL.md).

**It only holds for the first robot in its overhead support, nobody within 1.5 m** (audit). **Walking freely isn't covered by anything planned,** see the end.

## Why a brake at all
A motor that brakes sends energy back, and nothing takes it: the battery counts as 0 (hart, audit) and nerv's input diode blocks. From 48 V up to the motors' limit of 60 V, nerv's own capacitors take 0.04 J with the limb ports off and 0.14 J with four on (next board, nerv's estimate). One quick arm or one wrong setting brings more than that.

## How much comes back in the support
rose simulated it on 2026-12-23 (`body/sit/SIT.md`, `c89251b8`, 16 or more runs each, no motor measured):

**The rows with a sit are from the old legs.** There's no valid way to sit down for the new ones (coordinator, 2026-12-24), so nothing may count on it. How a session ends now: nerv's `STATUS.md`, "Ending a session".

| Case | With losses | No losses at all |
|---|---:|---:|
| Slow sit, old legs, no longer planned | 0 J | 46 J, 23 W |
| Push while standing / in mid-step | 0 J | 3 J, 93 W / 13 J, 92 W |
| Leg fault, motors off, strap catches | 0 J | 0.5 J standing, 22 J in the slow sit |
| Every joint stops at once in a sit at normal speed | 0 J | 23 J, 60 W |
| **Upper limit, motors on, whatever they are told** | **1.7 J, 26 W** | |
| Upper limit in the fall after a fault, when the motors should be off | 59 J, 141 W | |

**Not in it:** fast arms, somebody moving a limb by hand while the drives are on, a broken drive, wrong winding data. **brake's sum by hand for bad luck, without any losses: 336 W,** 280 from a drop into the strap with 50 mm of slack, about 56 from arms and waist. **The channel is sized for the higher one: 430 W** (audit).

Weak damping is the setting to avoid (rose: under about 2.3 N.m.s/rad at hips and knees, 1.2 at arms, 0.9 at ankles).

## What has to be true before the robot runs in the support
Each powered step needs its own written procedure and a yes from audit and Cam.

1. **Every motor type used has passed the [60 V test](BENCH.md#test-2-what-does-the-drive-do-at-60-v),** with its firmware, and every fitted motor its short check up to 60.0 V. If the channel fails, that's all that's left. A type that doesn't switch off isn't allowed in the robot. **The test isn't released and needs Cam's own yes.**
2. The channel has passed multisim, audit and its tests on the board.
3. The drives' speed limit is 4 rad/s. That's only a program, accepted by audit because of point 1.
4. One motor turned from outside with the bus voltage watched, to check the winding losses all of this rests on (rose).
5. Several drives on one bus: shown once in the strap with the channel unplugged, slowly, one limb first. Procedure not written.

## Battery and lab supply
- **The first robot runs on hart's battery** (Cam, 2026-12-23: "hart is non-negotiable - the robot needs a battery"). The channel's thresholds fit a full one, see [`CHANNEL.md`](CHANNEL.md#with-harts-battery).
- **The lab supply is a bench tool.** nerv gets no battery with power before a version has passed in simulation and been measured (hart), so the first powered runs use it. Conditions for it: audit, in `DECISIONS.md`.
- **If the battery switches off in the middle of a movement,** the channel keeps working, because it lives from what the motors push back.

## Looked at and not taken

| | Why not |
|---|---|
| No brake | 60 V in about 1 ms at 180 W |
| The brake board, 327 parts | retired. Its papers stay readable in [#222](https://github.com/muni-works/rose/pull/222) |
| Small board of its own | the same circuit plus a board and a plug |
| ODrive Regen Clamp | sold out in the shop, stands 58 V, only for 0 to 40 C |
| maxon DSR 70/30 | doesn't fit inside. Outside it hangs on a cable that can come off, and nerv needs a proof that it works |
| Pololu, AMC SRST50 | 35 V and 50 V, too low |

## Walking freely: covered by nothing

**No run outside the support. There is no plan for a brake that would allow it.** These are requirements, not a design. By hand or simulated, nothing measured.

| What a robot without its support needs | Why |
|---|---|
| **Takes a real fall: about 170 J, 780 W** in the model, up to about 1.5 kW if joints get pushed to 13 rad/s | more than three times what the small channel takes |
| **At most 57.0 V at every motor's connector during that,** with worn, cold and single failed parts | the motors give up at 60, and then the robot falls |
| **Counts on the battery for nothing,** full, warm or cold | over 45 C it takes no charge, and nerv's input blocks |
| **No single failure ends all braking:** no switch, comparator, supply, fuse, resistor, wire or plug contact | without the strap nothing catches the robot |
| **A failure is noticed while walking,** after 5 minutes at the latest, and the robot can then get down safely. **There's no valid way for the new legs yet** (rose) | a hidden fault plus a new one counts as one |
| **Still brakes after a STOP and without a supply** | the joints keep moving |
| **Several falls in a row without anything getting dangerously hot,** a stuck switch included. Battery case at most 80 C for 5 minutes, its plug 85, its wires 105 (hart) | the battery sits close by |
| **The motors' own switch-off at 60 V shown for every type** | the last resort, and even then the robot falls |
| **A way to sit down with no brake at all** | nothing valid for the new legs, nothing programmed |

A larger channel on nerv is one way to look at later, not now (coordinator).
