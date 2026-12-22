# 48 V side of the mini: which net can do what

**The rule (coordinator, 2026-12-22): a board states the net it hangs on, and is built for what that net can do. Not for a voltage it never sees.** This page is the only place for these numbers. Other pages link here.

> **94 V IS NOT A GUARANTEED CEILING. It only holds while nerv's clamp diodes live.**
> With the brake board dead, a fall can return up to 170 J. One SMBJ58A takes about 0.6 J in 1 ms. After that the diodes fail: normally short, which leaves the robot limp, but nobody guarantees it. **If they fail open, the ceiling is unknown.** So "built for 94 V" covers short events, not a fall. Anyone who writes "built for 94 V" on their page adds: "as long as nerv's clamps live".

**Status: calculated by hand, by brake; nerv agreed on 2026-12-22 (`420afb4a`). audit hasn't read it. Nothing simulated for this page, nothing measured.**

| | Pack side | Motor side |
|---|---|---|
| **Nets** | `VIN_RAW`, `VIN_F`: ahead of nerv's `Q1` | `VIN`, `VIN_S`, `VBUS48`, `BRK_BUS`, motor ports 1-4, 6 and 7: behind `Q1` |
| **What hangs there** | `F1`, `F2`, head (port 5). *Agreed, not drawn:* the panel's 48 V (`F4`, `R339`) | `F3` (nerv's own supply), breaker, all motors with the neck, brake board. *Today still:* the panel's `F4` |
| Full pack | 50.4 V | 50.4 V |
| Fault in the pack, lasting | 58.1 V | 58.1 V |
| Strong braking, brake board working | the pack's voltage | **up to 57.6 V as drawn,** 56.1 V with the planned changes |
| Breaker opens a dead short | 95 V for 20 us. After any sudden drop in current about 56 V for a few ms (nerv's estimate) | `VIN` the same |
| **Brake board dead while the motors brake** | **the pack's voltage** | **64 to 94 V, no guaranteed end, and 94 only while the clamps live** |

- **Why the pack side stays low:** `Q1` lets current through from the pack to the motors only. Braking voltage gets ahead of it only with three faults at once: brake board dead, `Q1` shorted, and the pack's own breaker open (kore). With only the first two, the pack holds the voltage.
- **A shorted `Q1` isn't found by anything today** (nerv). It could stay hidden for good, so only two faults are left in practice. **A test of `Q1` at every start is a requirement** (coordinator, 2026-12-22), nerv owns it, not drawn yet. **Until it exists: measure `Q1` by hand before every test with power.** Without that the left column doesn't count.
- **Not in the table:** a pack plugged in backwards, and the swing below zero when a port opens into a short. nerv has both in `VALUES.md`.
- **Opening nerv's breaker doesn't end it:** the body diodes of `Q2` and `Q3` still lead from `VBUS48` to `VIN`.
- **What can end it:** a third brake channel inside nerv, about 60 V. nerv is 90 x 110 mm now and keeps 6 cm2 free for it (coordinator). Whether it's built is decided by the 60 V bench test in `electronics/brake/BENCH.md` ([#222](https://github.com/muni-works/rose/pull/222), not merged yet). Reasons and other ways: `electronics/brake/BRAKE.md`, same place.

**What each page has to say:** "hangs on `<net>`, see `electronics/BUS_VOLTAGE.md`", and which row its parts are rated for.
