# Who trips first: nerv and hart's pack

*Shared table asked for by the coordinator, 2026-12-22. nerv's side; hart adds the pack's column in detail. One 12S1P pack, 60 mohm or more. Nothing is built, drawn or measured.*

**Row 12 isn't shown any more (2026-12-22): nerv's breaker leaves its limits when it opens, if the freewheel path has more than about 4 nH.** **A clamp at each gate pad cures it in simulation** (multisim, predicted; accepted by audit, may be drawn, no routing). Who trips first doesn't change. `VALUES.md`, "What rests on the 5 nH runs".

**Goal, in this order:** (1) neither trips on walking, a stumble or a plug bounce. (2) A short behind a port switches off only that port. (3) A dead short on the bus: either may open first, both stay within their limits, neither comes back by itself.

**nerv's breaker, next version:** opens for sure above 162 A, never below 132 A, after about 0.3 us of filter and at most 0.35 us of delay. `U2` behind it: about 32 A after 0.44 to 0.69 s. **The pack** (hart `b920028d`, by hand, sums checked by audit; replaces `c9b3af02`):

| Lasts | 2 us | 3 | 5 | 10 | 20 | 30 | 50 us | 0.1 to 90 ms | 0.1 s | 0.4 s | 1 s |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Never trips below | 255 A | 235 | 215 | 199 | 162 | 147 | 138 | 136 | 71 | 59 | 42 |
| Surely trips above | not sure | 695 | 370 | 235 | 209 | 207 | 205 | 185 | 185, 89 from 0.11 s | 89, 77 from 0.45 s | 77 |

A surge up to 130 A is safe if it's under 70 A after 100 ms. **Conditions:** one pack, 60 mohm or more at 1 kHz, 840 A at most, 2.5 uH for the whole loop (1 in the pack, 1.5 outside).

| # | Event | Current from the pack | nerv | Pack, by hart's table | Wanted? |
|---|---|---|---|---|---|
| 1 | Walking | 11 A on average, short pulses on top (*not measured*) | nothing | nothing | yes |
| 2 | Stumble, 0.3 s | 64 A on average. Peaks 107 A with 57 A pulses at 20 kHz or more, each at most 25 us | nothing, 23 % of room | nothing: under 71 A at 0.1 s. **59 A at 0.4 s, so nerv's firmware must end it by 0.3 s** (*not written*) | yes, the tightest |
| 3 | Load jumps 0 to 64 A | 84 to 95 A for some 10 us | nothing | nothing | yes |
| 4 | 64 A right after braking | 96 A | nothing | nothing | yes |
| 5 | Motor pulses at 5 to 10 kHz instead | up to 124 to 140 A | **may trip** | **may trip** if it lasts 0.1 ms or repeats | **no.** Measure the first motor |
| 6 | Plug opens for 10 us, 28 A, 300 uF on the bus | 32 A | nothing | nothing | yes |
| 7 | The same at 55 A | 65 A | nothing | nothing | yes |
| 8 | Plug opens for 160 us, 28 A, 300 uF | 123 A | nothing | nothing, 10 % of room | tight |
| 9 | Plug opens for 300 us, 28 A, 300 uF | 284 A, over 130 A for 58 us | **trips** at 132 to 162 A | **trips,** unless nerv cuts the surge short | **no.** The plug must not do this |
| 10 | Plug opens for 100 us, 28 A, no motor capacitors | 206 A, over 130 A for 12 us | **trips** | probably stays on: 158 to 174 A behind its filter, trips from 193 | **no.** At least 300 uF |
| 11 | Short behind a limb port | under 70 A behind nerv's filter | that port opens after 2.5 to 5 us, the breaker stays on | nothing | yes |
| 12 | Dead short on the bus | 169 to 216 A, over 130 A for 1.3 to 3.5 us, zero after 3 to 11 us | **either may open first,** stays off | **either may open first:** at most 181 A behind its filter, trips from 193. Only 6 % between two hand sums | yes, both are allowed |
| 13 | The same, but nerv's transistor stays on (its own gate joint broken) | 577 to 840 A | can't open; `F1` melts after some ms | **open after 10.5 us at 0.3 uH, about 22 us at 3 uH, stays off.** Only drawn, not on hart's board yet | yes, and the fuse is behind it |
| 14 | Short ahead of nerv's breaker | up to 840 A | can't open. **`F1` helps only against a short behind `F1`. Between plug and `F1` only the pack is left** | opens | yes |

**What follows**
- **Rows 9 and 10 can't be sorted by trip limits.** nerv's lowest trip and the pack's are practically the same from 0.1 ms on. Only a smaller surge helps.
- **Two requirements instead, *proposed*:** no break longer than **10 us** in plug, latch, screws and solder joints, tested under current while shaken; and at least **300 uF** on the bus in every state in which the robot stands.
- **A current limit at each port doesn't help here:** the ports are on when the plug bounces, and a port that limits 55 A for 0.3 ms takes power from the legs and needs far larger transistors. Reconnecting slowly means opening the breaker and precharging again, about 0.1 s without motor power. By then the robot is falling.
- **Row 12:** if the pack trips first, nerv's own supply is gone too: it can't report or store anything. multisim has to run this one.
- **Row 13:** audit would accept it on paper once multisim has run hart's trip with 577 to 840 A and the loop stays under the fuse's limit.
- **Sources:** rows 2 to 5 and 9 to 12 are nerv's own runs of multisim's breaker model, 6 to 8 the same with the plug switch added. Lead 0.3 to 2 uH. multisim hasn't confirmed any of them.
- **In both curves nerv's breaker is switched off on purpose** (it stays on throughout). The real one would cut them at 132 to 162 A.
- **Curves** of rows 9 and 10: `t, shunt current, VIN, bus` every 1 us, with nerv for multisim and hart.
