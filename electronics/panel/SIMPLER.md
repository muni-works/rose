# Panel and blowers on the first robot: what it really needs

*kore, 2026-12-23. For the first robot, which only runs in its overhead support. By hand from makers' highest values, nothing measured. **Way 1 is the working plan (coordinator, 2026-12-23), until the heated box has passed.** audit: right from the safety side, with the conditions below. nerv: its 5 V carries it.*

**Recommendation: way 1. One blower instead of two, everything on nerv's own 5 V. The separate supply goes: 64 parts, two trays, their tubes and the 48 V tap.**

| What draws | Highest |
|---|---|
| Light, sounder, chips, sensors | 0.07 A, an estimate (light alone about 0.02 to 0.05) |
| Each blower | 0.14 A running, 0.20 A starting or stuck (its limiter) |

**Leaving out the light saves almost nothing,** and it carries the warnings and the power button. It stays.

**Why it left nerv, and whether that still holds:**
- *Two blowers were too much for nerv's 5 V.* It gives at least 1.04 A, nerv's logic takes up to 0.55. **With one blower it fits,** and stays inside the 0.27 A for the panel that nerv's signed budget already has.
- *A short in the panel must not take the processor's 5 V along.* With one blower nerv's limiter `U56` can stay at its earlier value (66.5k, 0.36 to 0.44 A), so even a dead short stays below 1.04 A. With two it can't.
- *No room on nerv.* `U56` is all that comes back, about 10 mm².
- **Everything after that** (module, limiter, crowbar, heat switches, trays) only protects the extra 48 V converter. No converter, no need.

| On nerv's 5 V | Total | Reserve |
|---|---|---|
| **One blower running / starting or stuck** | 0.76 / 0.82 A | **37 / 26 %** |
| Panel cable shorted | 0.99 A | 5 % |
| Two running / one of them stuck | 0.90 / 0.96 A | 16 / 8 %, 20 wanted |

| | **1. One blower, nerv's 5 V** | 2. Two blowers, small converter on nerv | 3. 48 V fans |
|---|---|---|---|
| Extra parts for power | **about 5 on nerv:** `U56` and what belongs to it | about 45: that plus `U63`, `U64`, drawn until today | none on 5 V, but limiter and fuse per fan |
| Room | none in the chest | about 350 mm² on nerv, which it needs badly | 60 x 60 x 25 mm each, there are 15 |
| Weak spot | half the air, no spare blower | nerv's board | found only 36 to 60 V or 28 to 52 V, the pack goes from 30 to 58; pack voltage in the fan cable |

**What falls away with way 1:** 48 V limiter, crowbar, second 5 V chip, heat switches, thermal fuses, `D6`. nerv's own cut-off (`U58`, 5.3 to 5.5 V) and fuse `F3` do that job for the panel too.

**What it costs:**
- **One blower moves at most 2.2 CFM, less inside the chest.** **By rose's sums that's probably too little for walking with a pack in the chest:** it takes 1.8 to 2.9 CFM in a 30 °C room, one blower gives about 1.7 there. Without the pack about half the heat is gone and it could be enough. **The heated box decides it, see [`BLOWER_TEST.md`](BLOWER_TEST.md).** If it isn't, way 2.
- If the blower fails, the robot sits within a minute, as already planned for both.
- If nerv's 5 V fails, the panel is dark. Then nerv's latch 2 stops the motors as well, it hangs on the same 5 V.
- **The weak spot: pin 1.** The panel's 5 V comes over nerv's plug again, past the brake board, so nerv has to protect that pin too against the brake bus. **Clamp and fuse don't solve it (nerv):** `U56` takes 7 V, a clamp lets about 9 through, and a small fuse can't break the brake bus. No simple part known. **No panel cable over the brake board with power on** (audit). Without a brake board the question goes away. A diode would cost too much voltage: 4.6 V are left at the blower at worst, it needs 4.5. Sleeve and sheet over the brake board stay.
- **The blower's place depends on the brake board too** (rose): without it on the left beside the pack, with it outside the right rail.

**audit's conditions, all still open:**
- A sagging 5 V has to end in a stop, never in a half-working processor. **nerv: yes in the end, but not always by the latch.** The latches come at 2.93 V on the 3.3 V, before the processor leaves its range. Between about 3.5 and 4.5 V on the 5 V the CAN chips aren't guaranteed, there the motors stop only by their own timeout. audit has to say whether that's enough.
- After a lasting short `U56` switches off and stays off until the next start. Its latching version, TPS2553-1, does that. **But nerv only has a free pin to switch it if the brake board goes.**
- `U56` shorted is a hidden fault. At every start nerv switches it off, and the panel's 5 V has to go away. **Proposed test:** the panel then either stops answering or reads its own 5 V below 2 V (`R42`, fourth input of the measuring chip). Afterwards on again, and it answers with a normal 5 V. **Silence alone isn't to be relied on:** nerv's pull-ups feed up to about 2 V into the panel's 3.3 V through both data lines, and some chips may live on that. Not audited.
- **A half short in the panel** can make about 2.2 W for good without any limiter noticing. Either no plastic gets too hot from it, or nerv notices the current. Neither is shown.
- The heated box shows the chest as it will be, without brake board and pack if those go. With the blower dead, the temperature limits alone have to stop the robot, not only the missing speed signal.

**Before free walking:** a second blower with its own supply, and a warning that doesn't hang on nerv's 5 V or that cable.

**Simpler still: the blower's plug on nerv,** right beside it. nerv has room for plug, limiter and speed signal and would take it. Then no blower cable crosses the brake board. The gas cut-off has to move there too, but the gas signal comes from nerv in the first place, so it needs no wire. Only the latch that remembers it is on the panel today. **nerv agrees:** plug, limiter, speed signal and off switch there, always full speed. The gas latch is left out of the first robot, which has no cell in its head, and gets room for later.
