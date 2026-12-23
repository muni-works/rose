# Bench test: a short at one port, seen at the sense pins

**Draft by nerv, 2026-12-23. Not a released procedure:** a powered run needs the written steps plus the yes from Cam and audit. First multisim runs the ports as drawn, with the real Schottky.

**Question:** do the port chip's sense pins stay inside TI's limits, and do the neighbours stay on?

| | |
|---|---|
| **Board** | one limb port (`U11`) and its neighbour (`U12`) as drawn 2026-12-23, coil and four 2.2 uF fitted. Test board or first nerv, no motors anywhere |
| **Source** | robot pack, or a supply with at least 1,000 uF behind it, 50.4 V, with its own fuse |
| **Short** | switched by a transistor or contactor from behind a screen, at the plug, then through 1 m of limb cable |
| **Scope** | 4 channels, 200 MHz or more, ground spring at the pin: `P1_CSN`, `P1_CSP`, `P1_SRC`, coil current (Rogowski or 1 mohm). Second pass: `P2_CSN` and `P2_ISCP` to `P2_CSN`. Third: `U2` pin 17 |

**Pass, in every one of ten shorts:**
1. `CS-`, `CS+` and the `ISCP` tap: never below -1 V, at most 60 V/us
2. `SRC` never below -27 V, transistor never over 90 V
3. Peak at most 320 A at a limb. Second run at port 7: at most 175 A (both are 80 % of the transistor's pulse rating)
4. Neighbour stays on, no false trip, also with 30 A flowing through it
5. Trip point before and after the ten shorts the same within 5 %, and the port still switches off
6. The coil hasn't moved and the clamp and Schottky still block

**Start small:** 12 V first, then 24, 36, 50.4 V. Stop at the first value over a limit, or when the next step would by the trend so far go over one.

**Port switched on into an existing short** (audit): port test bypassed on purpose, short closed first, then the port's enable. **Only after a transistor has been chosen that passes on paper,** today's doesn't. Start at 12 V, one try per minute, case temperature noted. Pass: port trips, stays off, transistor still blocks and its on-resistance is unchanged within 5 %.

**The same setup, one more run:** 1,880 uF on the brake bus, 6 V and then 9 V below the pack, first limb port on. Pass: no trip, at most 10 A.

**Not part of it:** a short on the motor bus itself. It can damage every port chip, so it comes last, on a board that's written off.
