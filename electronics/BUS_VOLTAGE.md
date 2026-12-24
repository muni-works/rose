# 48 V side of the mini: which net can do what

**The rule (coordinator, 2026-12-22): a board states the net it hangs on, and is built for what that net can do. Not for a voltage it never sees.** This page is the only place for these numbers. Other pages link here.

> **94 V IS NOT A GUARANTEED CEILING. It only holds while nerv's clamp diodes live.**
> Without a working brake, a free fall can return up to 170 J (in the support at most 59 J by rose's simulation). One SMBJ58A takes about 0.6 J in 1 ms at 25 C, **a hot one only about half,** and less in a shorter pulse. After that the diodes fail. Usually short, but that's experience, not something to build on. **If they fail open, the ceiling is unknown.** So "built for 94 V" covers short events, not a fall. Anyone who writes "built for 94 V" on their page adds: "as long as nerv's clamps live".

**Status: calculated by hand, by brake; nerv agreed on 2026-12-22 (`420afb4a`). audit read it on 2026-12-22 and its corrections are in. Nothing simulated for this page, nothing measured.**

| | Pack side | Motor side |
|---|---|---|
| **Nets** | `VIN_RAW`, `VIN_F`: ahead of nerv's `Q1` | `VIN`, `VIN_S`, `VBUS48`, `BRK_BUS`, motor ports 1-4, 6 and 7: behind `Q1` |
| **What hangs there** | `F1`, `F2`, head (port 5) | `F3` (nerv's own supply), breaker, all motors with the neck, the small brake channel (not drawn yet). *Still drawn there:* `F4` for the back panel, which is retired (Cam, 2026-12-23) |
| Full pack | 50.4 V | 50.4 V |
| Fault in the pack, lasting | 58.1 V | 58.1 V |
| Braking in the support, small channel working | the pack's voltage | **up to 56.8 V at a motor's connector,** by hand, without cable inductance. Limit 57.0 (audit) |
| Breaker opens a dead short | 95 V for 20 us. After any sudden drop in current about 56 V for a few ms (nerv's estimate) | `VIN` the same |
| **Brake channel dead while the motors brake** | **the pack's voltage, as long as `Q1` is healthy** | **64 to 94 V, no guaranteed end, and 94 only while the clamps live** |

- **Why the pack side stays low:** `Q1` lets current through from the pack to the motors only. **Two faults undo it: brake channel dead and `Q1` shorted.** **Don't count on the pack to hold the voltage then** (hart, from the drawing and planned settings, nothing measured; rose#36, `electronics/hart-bms-hv/PROTECTION_REVIEW.md`, "When the charge switches open by themselves"). Its charge switches open by themselves:
  - **with a warm pack, the common case:** cells over 45 C or under -10 C, while walking is allowed up to 48 C
  - with a full pack: from 4.15 V a cell one hard fall can be enough
  - with a short, a hung processor and a few other faults

  Then the pack side sees the motor side's voltage. hart's cells stay protected; the clamp on the pack's output takes about 1 ms, not a fall. A lasting 94 V burns a resistor there, hart has it on the list.
- **A shorted `Q1` is found only by the hand check before every session** ([steps](nerv/STATUS.md)). For the first robot in its support that replaces the test at every start, which this board can't do (coordinator, 2026-12-23); the gap that remains: a `Q1` that shorts during a session stays hidden until the next check, and a dead brake channel in that time is the second fault that does the harm. **Open before walking without a rope, and for the next board version.** Without the hand check the left column doesn't count.
- **Not in the table:** a pack plugged in backwards, and the swing below zero when a port opens into a short. nerv has both in `VALUES.md`.
- **Opening nerv's breaker doesn't end it:** the body diodes of `Q2` and `Q3` still lead from `VBUS48` to `VIN`.
- **What can end it: only the motors themselves, if they switch off at 60 V.** Not proven, the test is in [`brake/BENCH.md`](brake/BENCH.md). **No motor type runs in the robot before it has passed** (audit). The brake board that was planned here is retired (Cam, 2026-12-23), what comes instead is in [`brake/CHANNEL.md`](brake/CHANNEL.md).

**What each page has to say:** "hangs on `<net>`, see `electronics/BUS_VOLTAGE.md`", and which row its parts are rated for.
