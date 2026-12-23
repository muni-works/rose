# Panel and blowers on the first robot: what it really needs

**OUTDATED, 2026-12-23: the panel is retired (Cam), see [`RETIRED.md`](RETIRED.md).** What's left of this is one blower on nerv's 5 V, of the next size: [`BLOWER_TEST.md`](../../body/power/BLOWER_TEST.md). Kept for the reasons.

*kore, 2026-12-23. For the first robot, which only runs in its overhead support. By hand from makers' highest values, nothing measured. **Way 1 is the working plan (coordinator, 2026-12-23), until the heated box has passed. Cam the same day: a small brake on nerv, no brake board. The first robot has its battery pack in the chest.** audit: right from the safety side, with the conditions below. nerv: its 5 V carries it.*

**Recommendation: way 1. One blower instead of two, everything on nerv's own 5 V. The separate supply goes: 64 parts, two trays, their tubes and the 48 V tap.**

| What draws | Highest |
|---|---|
| Light, sounder, chips, sensors | 0.07 A, an estimate (light alone about 0.02 to 0.05) |
| Each blower | 0.14 A running, 0.20 A starting or stuck (its limiter) |

**Leaving out the light saves almost nothing,** and it carries the warnings and the power button. It stays.

**Why it left nerv, and whether that still holds:**
- *Two blowers were too much for nerv's 5 V.* It gives at least 1.04 A, nerv's logic takes up to 0.55. **With one blower it fits,** and stays inside the 0.27 A for the panel that nerv's signed budget already has.
- *A short in the panel must not take the processor's 5 V along.* The blower now has its own limiter on nerv, so `U56` only feeds the panel's 0.07 A. ***Proposed to nerv:* 154k as for the blower, 0.150 to 0.204 A.** Then even a dead short leaves reserve.
- *No room on nerv.* `U56` is all that comes back, about 10 mm².
- **Everything after that** (module, limiter, crowbar, heat switches, trays) only protects the extra 48 V converter. No converter, no need.

| On nerv's 5 V | Total | Reserve |
|---|---|---|
| **One blower running / starting or stuck** | 0.76 / 0.82 A | **37 / 26 %** |
| Panel cable shorted, blower running / stuck too (`U56` with 154k) | 0.89 / 0.96 A | 16 / 9 %, until `U56` switches off |
| Two running / one of them stuck | 0.90 / 0.96 A | 16 / 8 %, 20 wanted |

| | **1. One blower, nerv's 5 V** | 2. Two blowers, small converter on nerv | 3. 48 V fans |
|---|---|---|---|
| Extra parts for power | **about 5 on nerv:** `U56` and what belongs to it | about 45: that plus `U63`, `U64`, drawn until today | none on 5 V, but limiter and fuse per fan |
| Room | none in the chest | about 350 mm² on nerv, which it needs badly | 60 x 60 x 25 mm each, there are 15 |
| Weak spot | half the air, no spare blower | nerv's board | found only 36 to 60 V or 28 to 52 V, the pack goes from 30 to 58; pack voltage in the fan cable |

**What falls away with way 1:** 48 V limiter, crowbar, second 5 V chip, heat switches, thermal fuses, `D6`. nerv's own cut-off (`U58`, 5.3 to 5.5 V) and fuse `F3` do that job for the panel too.

**What it costs:**
- **One blower moves at most 2.2 CFM, less inside the chest.** **By rose's sums that's probably too little for walking with a pack in the chest:** it takes 1.8 to 2.9 CFM in a 30 °C room, one blower gives about 1.7 there. **The first robot has one, so I expect one quiet blower to fail,** unless the pack passes on much less heat during a walk than it makes. **The second blower's place stays free.** In between there's one blower of the next size. **The heated box decides it, see [`BLOWER_TEST.md`](../../body/power/BLOWER_TEST.md).** If it isn't, way 2.
- If the blower fails, the robot sits within a minute, as already planned for both.
- If nerv's 5 V fails, the panel is dark. Then nerv's latch 2 stops the motors as well, it hangs on the same 5 V.
- **Pin 1, solved by leaving the brake board out:** the panel's 5 V comes over nerv's plug again. With a brake board under that cable nobody had a simple protection against its voltage. **Before a big brake board comes back, that has to be solved.**
- **The blower's place** (rose): on the left, high, inlet through a 36 mm opening in the left rail.

**audit's conditions, all still open:**
- A sagging 5 V has to end in a stop, never in a half-working processor. **nerv: yes in the end, but not always by the latch.** The latches come at 2.93 V on the 3.3 V, before the processor leaves its range. Between about 3.5 and 4.5 V on the 5 V the CAN chips aren't guaranteed, there the motors stop only by their own timeout. audit has to say whether that's enough.
- After a lasting short `U56` switches off and stays off until the next start. Its latching version, TPS2553-1, does that. Without the brake board nerv has a free pin to switch it.
- `U56` shorted is a hidden fault. At every start nerv switches it off, and the panel's 5 V has to go away. **Test, agreed with nerv:** within 2 s, until the bench has the real time, the panel either stops answering or reads its own 5 V below 2 V (`R42`, fourth input of the measuring chip). Afterwards on again, and it answers with a normal 5 V. **Silence alone isn't to be relied on:** nerv's pull-ups feed up to about 2 V into the panel's 3.3 V through both data lines, and some chips may live on that. Not audited.
- **A half short in the panel** can make about 1 W for good (0.204 A; it was 2.2 W with the higher limit) without any limiter noticing. Either no plastic gets too hot from it, or nerv notices the current. Neither is shown.
- The heated box shows the chest as it will be, with the pack's dummy, without brake board. With the blower dead, the temperature limits alone have to stop the robot, not only the missing speed signal.

**Before free walking:** a second blower with its own supply, and a warning that doesn't hang on nerv's 5 V or that cable.

**Simpler still: the blower's plug on nerv,** right beside it. nerv has room for plug, limiter and speed signal and would take it. The gas cut-off has to move there too, but the gas signal comes from nerv in the first place, so it needs no wire. Only the latch that remembers it is on the panel today. **nerv agrees:** plug, limiter, speed signal and off switch there, always full speed, so the three-wire blower without speed control is enough (CBM-5015BF-035-293-20). The gas latch is left out of the first robot, which has no cell in its head, and gets room for later.
