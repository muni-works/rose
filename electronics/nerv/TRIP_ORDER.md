# Who trips first: nerv and hart's pack

*Shared table asked for by the coordinator, 2026-12-22. nerv's side; hart adds the pack's column in detail. One 12S1P pack, 60 mohm or more. Nothing is built, drawn or measured.*

**Goal, in this order:** (1) neither trips on walking, a stumble or a plug bounce. (2) A short behind a port switches off only that port. (3) A dead short on the bus: either may open first, both stay within their limits, neither comes back by itself.

**nerv's breaker, next version:** opens for sure above 162 A, never below 132 A, after about 0.3 us of filter and at most 0.35 us of delay. `U2` behind it: about 32 A after 0.44 to 0.69 s. **The pack** (hart, `c9b3af02`, by hand): lowest 370 A for 3 us, 260 A for 5 us, 136 A from 0.1 ms, 71 A at 0.1 s, 59 A at 0.4 s.

| # | Event | Current from the pack | nerv | Pack, by hart's table | Wanted? |
|---|---|---|---|---|---|
| 1 | Walking | 11 A on average, short pulses on top (*not measured*) | nothing | nothing | yes |
| 2 | Stumble, 0.3 s | 64 A on average. Peaks 107 A with 57 A pulses at 20 kHz or more, each at most 25 us | nothing, 23 % of room | nothing: under 71 A at 0.1 s. **At 0.4 s 59 A is the limit, so it mustn't last longer** | yes, tight |
| 3 | Load jumps 0 to 64 A | 84 to 95 A for some 10 us | nothing | nothing | yes |
| 4 | 64 A right after braking | 96 A | nothing | nothing | yes |
| 5 | Motor pulses at 5 to 10 kHz instead | up to 124 to 140 A | **may trip** | **may trip** if it lasts 0.1 ms or repeats | **no.** Measure the first motor |
| 6 | Plug opens for 10 us, 28 A, 300 uF on the bus | 32 A | nothing | nothing | yes |
| 7 | The same at 55 A | 65 A | nothing | nothing | yes |
| 8 | Plug opens for 160 us, 28 A, 300 uF | 123 A | nothing | nothing, just | tight |
| 9 | Plug opens for 300 us, 28 A, 300 uF | 284 A, over 130 A for 58 us | **trips** | **may trip** | **no.** The plug must not do this |
| 10 | Plug opens for 100 us, 28 A, no motor capacitors | 206 A, over 130 A for 12 us | **trips** | probably not | **no.** At least 300 uF |
| 11 | Short behind a limb port | under 70 A behind nerv's filter | that port opens after 2.5 to 5 us, the breaker stays on | nothing | yes |
| 12 | Dead short on the bus | 169 to 216 A, over 130 A for 1.3 to 3.5 us, zero after 3 to 11 us | **opens, stays off** | **nothing by hart's table,** because it's too short | yes |
| 13 | The same, but nerv's transistor stays on (its own gate joint broken) | rises to 577 A or more | can't open; `F1` melts after some ms | **opens after about 3 to 5 us, stays off** | yes, and the fuse is behind it |
| 14 | Short ahead of nerv's breaker | up to 775 A | can't open; `F1` if the short is behind it | opens | yes |

**What follows**
- **Rows 9 and 10 can't be sorted by trip limits.** nerv's lowest trip and the pack's are practically the same from 0.1 ms on. Only a smaller surge helps.
- **Two requirements instead, *proposed*:** no break longer than **10 us** in plug, latch, screws and solder joints, tested under current while shaken; and at least **300 uF** on the bus in every state in which the robot stands.
- **A current limit at each port doesn't help here:** the ports are on when the plug bounces, and a port that limits 55 A for 0.3 ms takes power from the legs and needs far larger transistors. Reconnecting slowly means opening the breaker and precharging again, about 0.1 s without motor power. By then the robot is falling.
- **Row 12:** here nerv opens before the pack, unlike hart's first estimate. Please check.
- **Sources:** rows 2 to 5 and 9 to 12 are nerv's own runs of multisim's breaker model, 6 to 8 the same with the plug switch added. Lead 0.3 to 2 uH. multisim hasn't confirmed any of them.
- **Curves** of rows 9 and 10: `t, shunt current, VIN, bus` every 1 us, with nerv for multisim and hart.
