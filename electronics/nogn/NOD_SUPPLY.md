# nogn: supply, lock and speed cut-off of the nod motor

**On paper, by hand, 2026-12-22. Nothing drawn, simulated, measured or ordered. No layout before the audit and hart have read the circuit.** Owner of the drawing: nogn. What it has to do: hart (`battery/HEAD_LFP.md` 6b, #221), the speed cut-off nerv and gryp (`electronics/nerv/FIRMWARE.md`, "Nod too fast", #50).

**Two different 48 V nets in the head, see [BUS_VOLTAGE.md](../BUS_VOLTAGE.md). They stay apart, with 0.64 mm of bare copper distance or more:**

| | Hangs on | Built for |
|---|---|---|
| nogn's main board | port 5, pack side (`VIN_F`) | 58.1 V lasting and 95 V for 20 µs: 100 V FETs and capacitors, clamps and the 15 µH coil in front, see [MODULE_FIT.md](MODULE_FIT.md) |
| neck motors' switch and everything on this page | port 6, motor side | up to 57.6 V in strong braking, 64 to 94 V in a fault, **as long as nerv's clamps live.** So 150 V for the FETs. The measuring chip decides the real limit, not chosen yet |

**Above that:** not covered. Which way the limit fails then has to be shown with the chosen parts. Off is the aim, not proven.

**Agreed by hart (2026-12-22, `HEAD_LFP.md` 6b):** 39 W through and 45 W off, slow step 0.26 A minus 2.6 mA per volt, steady 0.1 A for filling, `SEAT1` at 2.25 V on the desk base. hart's part only pulls `SEAT1` to 0 V for gas, doesn't load it otherwise, and reads gas under 0.5 V. **gryp agrees to 39 W too:** clutch check about 34 W, the program stays at 38 at most, so about 4 W are left for the motor's electronics, whose draw isn't known. **Open:** nerv (jumps of port 6, and both switches shorted: then only nerv's port protection is left).

**No more refining on paper.** The limit can be drawn once the audit has read it. **The brake contact isn't drawn before the braking test on a motor.** No powered nod near people for now.

**Paused (coordinator, through nerv, 2026-12-22): the nod's protection gets a new shape from skul and the audit.** No sizing of parts for speed cut-off, discharge and brake contact until then. The messages stay valid.

- **Port 6 does jump by more than 1 V per ms** (nerv: the legs take or drop 30 A). So the 45 W step has to leave out what the motor's capacitors take, or tolerate it. Not solved.
- **nerv would keep discharge and brake contact apart:** otherwise one part carries both. nerv's sum with 4 Ω and 0.65 N·m is about 9 rad/s, 5 with a plain short; mine was 6 to 7 and 3.5 with 1 Ω. **gryp: 4 Ω is too fast,** about 8 rad/s and 175 mJ, the cover takes about 60. With 1 Ω 76 mJ, plain short 52. My figure had too little winding: it's 2.72 Ω between two wires (RobStride, by gryp). **So the brake contact gets its own path with as little resistance as possible, not shared with the 4 Ω.** Drawn only after the motor test (`ROBSTRIDE.md`, #234; gryp sends it to the bench list).

## The chain

`port 6 pad → neck motors' switch → turn motor` and from there `→ shunt → switch A → switch B → nod motor`

- **A and B in series, both off by default,** each with its own drive, its own memory and its own ways to be locked, see "Lock". The voltage behind each one is read, so each is tested alone at every start.
- **Neck motors' switch:** its body diode points from the pads to the motors. With it open the motors still get power through the diode if port 6 is on. **Limp comes from port 6 being off (gryp).** 2 A through the diode is 1.5 to 2 W: allowed for seconds, so `U37` reports "switch open, motors still fed" and nerv switches port 6 off.
- **Requirements for swapping the head (gryp, audit, 2026-12-22):**
  - it opens by itself when port 6 goes off. Then the pads only see the motors' capacitors if it's shorted
  - **the start test finds it shorted, at every start**
  - **a resistor at the pads empties them to under 10 V within about 10 s, also with the motors' capacitors on them:** 19 kΩ at most for 300 µF from 57.6 V, about 0.2 W all the time (audit). The 300 µF are assumed and get measured first. **Open: whose side, and whether 10 s are enough** (nerv has asked the audit). Not drawn until then, and only one. On the body's side it does nothing once the head is off: if the latch breaks and the switch is shorted, the head's pads stay charged. So this board's side is the better one
  - gryp's bolt follows the voltage at the pads, not a time
- **2 A for both motors, in hardware.** A stuck motor with a failed program could draw 5 A, both 10 (gryp, calculated).

## Limit, for the cell above the motor

**Fast step (hart, nerv, gryp, 2026-12-22, replaces "about 1.25 A"):** 45 W at most with tolerance, both switches open within 0.3 ms, latches, clears both memories, turns on the discharge resistor. 39 W have to get through for 0.5 s (first 40).

**Can that be built? 0.3 ms yes, 40 to 45 W only just.** By hand **[C]**, no parts chosen:
- **The threshold is a straight line,** 1.84 A minus 19.6 mA per volt: 1.13 A at 36 V, 0.90 at 48, 0.71 at 57.6. A line isn't a constant power. Between 36 and 57.6 V that alone uses up 5 % of the room.
- **What's left for all parts together:**

| Must let through | Tolerance left | |
|---|---|---|
| 40 W | ± 3.2 % | shunt 0.5 %, resistors 0.1 %, reference 0.2 %, all warm and aged. Possible, no reserve |
| **39 W,** the nod itself | **± 4.4 %** | **agreed with hart** |
| 38 W | ± 5.7 % | ordinary good parts |

- **Above 57.6 V it allows less** (32 W at 70 V, nothing at 94), so it fails to "off".
- **Speed:** filter about 50 µs, amplifier, comparator and gates together 0.1 to 0.2 ms **[E]**.
- **Catch: a jump of port 6 looks like too much current.** 300 µF take 0.3 A more when the voltage rises by 1 V per ms, that's 14 W. A braking leg can do that, and the nod would lock. Either port 6 rises more slowly than about 0.05 V per ms during a nod, or the threshold is lifted by a measured share of the rise. **nerv has to say how fast port 6 jumps.** It's never made blind for it.
- **Switching on:** a resistor of 576 Ω for 0.1 A doesn't work once the motor's electronics wake up: with 50 mA they'd hold it 29 V short **[C]**. **So a steady 0.1 A from a small current source,** 0.2 s for 300 µF, 0.35 s with 50 mA of electronics. Then A and B close with under 1 V across them. The limit measures all the time. The electronics' own current has to be measured first.
- **Test at every start:** a known current through the shunt, just over the threshold, has to open both switches. One just under it mustn't.

**Slow step:** average over about 10 s, latches. hart's example line and a proposal with room for tolerances. Tolerance assumed: 3 % on the fixed part, 1.5 % on the part from the bus voltage **[E]**.

| At the motor | hart's example | **Proposal: 0.26 A minus 2.6 mA per volt** | lowest | highest |
|---|---|---|---|---|
| 36 V | 5.9 W | **6.0 W, 166 mA** | 5.7 W | 6.3 W |
| 50 V | 6.8 W | **6.5 W, 130 mA** | 6.0 W | 7.0 W |
| 57.6 V | 7.0 W | **6.3 W, 110 mA** | 5.8 W | 6.9 W |
| 60 V | 7.0 W | **6.2 W, 104 mA** | 5.6 W | 6.8 W |
| 70 V | 6.8 W | **5.5 W, 78 mA** | 4.7 W | 6.2 W |
| 94 V | 4.8 W | **1.5 W, 16 mA** | 0.4 W | 2.5 W |

- **Why another line:** hart's reaches 7.0 W at 60 V without any tolerance, so it would go over. The new one is highest at 50 V. **The slow step is never over 7.0 W with tolerance, and at 36 V never under 5.7 W,** so gryp's 5.3 W still fit.
- **Price:** in a fault above about 85 V it may trip on just holding the head (2.3 W). There it should.
- **At 0.1 to 0.2 A the shunt gives only a few mV.** 0.1 Ω gives 13 mV at 50 V. The measuring chip may be off by 0.2 mV at most. That decides the choice.
- The motor's own electronics aren't in the 2.3 W. Measure first.

## Lock

**Off is the normal state, for every head, with or without a cell.**

- **Two memories, one for each switch,** both starting at "locked". One that's stuck at "free" leaves the other one working (audit):

| Who locks | A, memory 1 | B, memory 2 |
|---|---|---|
| port 6 under 30 V | clears it, **and holds A's gate down directly** | clears it |
| `U37`: its wave stops, see [U37_NOD_LOCK.md](U37_NOD_LOCK.md) | clears it, own pin | clears it, second pin, **and holds B's gate down directly** |
| computer | clears it | clears it |
| 30 minutes, 2 minutes | clears it | clears it |
| 2 hours, a counter of its own | | clears it |
| limit, speed cut-off | **gate directly,** and clears it | **gate directly,** and clears it |
| either button | clears it | clears it |

  Every arrow has its own resistor or diode, so one shorted input can't hold the other memory. "Clear" always wins over "set", and "set" is an edge, so a stuck "set" does nothing. **The two outputs are compared: different means fault, both locked.**
- **Set only by the two buttons:** right 1 s, let go, left 1 s within 2 s. **Can be done without a processor:** each button has its own resistor, a window for "open" and one for "closed", two delays, two flip-flops. One press later, or both at once, clears both memories.
- **Set only while port 6 is under 10 V,** cleared as soon as it's under 30 V after it was on. **Measured at the pads, in front of the neck motors' switch:** a motor turned by hand (up to 6 V, gryp) then can't disturb it.
- **Clocks in hardware, one counter like the fan timer `U29`:** 2 minutes until port 6 has to be there, 30 minutes, 2 hours. **Both long ones chosen, not calculated.** Nothing restarts them. With 30 minutes that can't be restarted the 2 hours only matter if the first counter is stuck, so they get a counter of their own. A warning a few seconds before the 30 minutes: signal to `U37`, tone by the computer.
- **`U37` locks by itself, also with a hung computer:** on nerv's "sit has begun" (`0x013` byte 4 bit 3), and after 0.3 s without nerv. It has its own CAN connection (`U40`) and 15 free pins. Two of them go only to "clear", never to "set", **and both have to keep moving:** a steady level, blank, hung, in reset or without supply means locked. nogn writes the program (coordinator), description in [U37_NOD_LOCK.md](U37_NOD_LOCK.md).
- **Robot or desk base?** The base has no nerv, so silence may not lock there. See the next part.
- **Every line that locks:** open or broken means locked.
- **Supply:** the head's own 3.3 V, so from port 5. That's on while port 6 is off, also without a cell. Head dark: forgotten, so locked.
- **Desk base:** its second output feeds both neck motors together. It can switch them off, and every off clears the memory. It can't unlock.
- **Report "nod is locked":** read by `U37` from both memories and from the voltage behind A and B, sent by `U37` itself.

## Robot or desk base, proposal

`U37` counts as "on a robot" unless **both** are true. The computer isn't asked.

1. **`SEAT1` stands at 1.95 to 2.55 V** (all tolerances added up in [U37_NOD_LOCK.md](U37_NOD_LOCK.md))**.** On the robot it's 1.05 V: 10k on nerv, 4.7k in the head. The base gets **2.2k instead of 10k,** so 2.25 V **[C]**. `SEAT1` is on the second board already, no wire is added.
2. **Not one valid message from nerv** since the supply came, for 2 s.

- **Read once, right after the 48 V comes, and kept until they go.** One message from nerv later: robot, at once, until the 48 V has gone. A level outside the window later: robot too.
- **Why the level is safe on a robot:** nerv's hardware only takes 0.95 to 1.35 V. With 2.25 V there it switches ports 5 and 6 off, so there'd be no motor voltage to unlock. A wrong "base" needs nerv's window dead **and** CAN dead.
- **All other levels mean something else:** 0 V gas, 1.65 V `SEAT2` in the wrong place, 3.3 V broken wire.
- **On the base nerv's silence doesn't lock, but the computer's does:** `U37` listens to the control loop's counter there. Besides that: STOP switches the motor output off and that clears both memories, 30 minutes, 2 hours, limit, speed cut-off, buttons.
- **To change:** the base's window for `SEAT1` (2.15 to 2.35 V instead of 0.95 to 1.35). **A robot's head fits both, a base plugged onto anything else switches nothing on.** hart's tap on `SEAT1` still sees gas at 0 V.

## Speed cut-off (nerv, gryp, audit; space only, not drawn)

- Input that opens A and B in under 0.2 ms.
- **Resistor of about 4 Ω behind B, a pulse of 0.45 to 0.5 J** (nerv: below 12 V the motor stops, by the manual). On only once both gates are measured low, off by itself after about 6 ms. **From 58 to 12 V in 1.9 ms with 300 µF [C]. Peak 14 A at 58 V, 24 A at 94 V.** It has to fail open. Final once the capacitance is measured.
- **After that a second one of about 1 kΩ stays on.** Somebody who turns the locked head makes about 0.8 V per rad/s, so 6 V with a quick hand (gryp). **To measure on a real RS05:** turn it by hand, locked, and read the motor's line.
- "Current, but no pulses" locks: a yes/no from the shunt. Test input that lowers the limit to about 30° a second.
- **The sensor is probably inductive (nerv), its chip sits on the sensor board.** Here arrive two analogue signals and supply, flat plug with 6 wires. **How speed comes out of them isn't settled, so 3 cm² stay free for it.** Both signals' size is checked too: wrong = locked.

## Shorting the motor without power, idea from hart and gryp

**Feasible, and there's room for it on a board of its own. Not planned in, a test on a motor comes first.** A contact that's closed without power, plus to minus on the motor's side of A and B. The falling head then goes at about 4 instead of 13 rad/s (gryp, by hand).

- **Part, as an example of the kind:** a signal relay like Panasonic's TQ2 in SMD: 2 changeover contacts, 2 A, 3 V coil with 0.14 W, about 14 × 9 × 5 to 6 mm **[S]**. With driver and checks about 2.5 cm² **[E]**. **Its sheet hasn't been read.** To look for: voltage across the open contact (94 V in a fault), inrush, and **that a stumble doesn't close the contact by itself.** A closed contact during running shorts port 6.
- **Closing:** only with both gates low, then after a pause (hart).
- **One path with the 4 Ω: dropped, it brakes too weakly (gryp), see "Paused" above.** So a head that goes dark is an open question again: the contact may not close onto a full motor line. What was thought: The resistor stays, a FET switches it on within µs, and the relay's contact lies beside that FET. A relay alone is too slow for the discharge.
  - Even onto a full motor line the contact then gets 14 A at 58 V for a few ms, 24 at 94 V, not several hundred. **So a head that goes dark is no longer a problem:** the relay drops by itself, whenever it likes. Whether the contact stands that: its sheet.
  - **Price: 4 Ω brake more weakly.** With 0.65 N·m about 6 to 7 rad/s instead of 3.5 with 1 Ω, by hand **[E]**, 0.8 N·m per A, two diodes, 0.5 to 1 Ω of winding. gryp has to say whether that's enough. If not: a second contact with 1 Ω, closing after a pause.
- **Before A and B close:** a small test current has to show that the contact is open. Welded: no enable.
- **Closes while A and B are on:** the fast step has to switch off into a dead short, 58 V. The FETs' limits have to show that. **If A and B are both shorted too, the limit can't end it, because it acts through A and B.** Then only port 6 is left. One shorted switch alone is fine.

**Second, lower fast step for the clutch check:** feasible, one resistor and a small FET at the reference. Its fault either trips too early or leaves the normal limit. `U37` may only ask for the lower one.

## Space **[E]**

| | Area |
|---|---|
| A, B, shunt, limit | 3 cm² |
| memory, buttons, clocks | 4 cm² |
| 4 Ω with FET and its lock | 1.5 cm² |
| speed: circuit for two analogue signals, memory, plug | 3 cm² |
| neck motors' switch | 1.8 cm² |
| relay, only if it comes | 2.5 cm² |
| **Together** | **about 13 cm², 16 with the relay. With 40 % left free for tracks: about 45 × 25 mm, or 50 × 27, parts on both sides** |

**That doesn't fit beside the 102 parts on the second board.** It needs a board of its own, best near the nod motor. The wires to it are short then, and the motor side stays away from everything else.

## One part fails

| Fault | Then | Found |
|---|---|---|
| A or B shorted | the other one still locks | start test, each alone |
| shunt open | motor dead | at once |
| measuring chip reads too little | slow step gone, fast one too. **A and B in the lock still work** | start test with a known current |
| one memory stuck at "free" | the other one still locks its switch, for every reason in the table | the two outputs differ: fault, locked. And "locked" has to be seen after every port 6 off, before arming (nerv) |
| 30 minute counter stands still | the second counter ends it after 2 hours, `U37` counts along and locks earlier | start test with a fast clock |
| button shorted | counts as closed over 10 s: locked | at once |
| 4 Ω FET shorted | the fast step trips as soon as A and B close | at once |

**Shared by both switches, so to be watched:** the 3.3 V supply (too high could take both memories: `U44` cuts at 3.5 to 3.72 V), the ground, and `U37`'s program. The first is covered, the last has port 6 as its second way.

**Before any powered nodding near adults** (audit): `U37`'s program has to exist and be tested. **And hart's limit, gryp's torque and nerv's speed cut-off measured on a real motor.**
