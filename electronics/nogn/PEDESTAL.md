# One head, on the robot, in the hand and on the desk

**2026-12-23: the desk base belongs to skul now** (coordinator, after Cam). The parts about the base below are a handover, nogn doesn't draw it. They're for 48 V and older than the plan with about 20 V for the neck motors, see [DESK_NECK_LIMIT.md](DESK_NECK_LIMIT.md).

For the coordinator, 2026-12-22, after Cam's decision: one head with a battery, swappable while it runs, also on a desk pedestal. **Paper only. Nothing drawn, ordered or measured.** **[D]** maker's sheet, **[C]** calculated, **[E]** estimate.

## Short version

- **Pedestal: a finished, certified 240 W USB-C supply at 48 V, and a small board in the base that only checks and switches.** No own voltage converter.
- **The head runs without cells today,** from the torso and from the pedestal. That's how the first ones should be used.
- **The open neck contacts are not dead with one part broken.** One more FET on my board would fix that. **Needs a yes.**
- **Since then: capacitors instead of cells are the plan, and the first heads have neither.** See "Second round".
- **With charging locked, a battery is good for one trip:** about 10 minutes at 47 W, and nothing fills it up again.

## What the head needs

| At the neck, 48 V | Realistic | Worst |
|---|---|---|
| Computer in the 20 W mode | 36 W | 47 W |
| 40 W mode, needs 37 V or more | 59 W | 74 W with a Wi-Fi peak |
| Charging, once released (0.7 A) | | about 10 W more [C] |
| Both neck motors | 5 to 17 W [E] | RobStride EL05 or RS05 class (Cam, 2026-12-22): 96 W at the base's 2.0 A limit, until gryp has chosen |
| **Together** | **about 45 to 75 W** | **about 180 W** |

**Voltage:** 48 V, 40 V or more to start without cells, never over 58 V.

## Two ways to make 48 V

| | A: 48 V straight from USB-C | B: 20 V from USB-C, 48 V made in the base |
|---|---|---|
| Supply | 240 W class, with a 240 W cable | 100 W class, common |
| Own power electronics | none: switches only | a converter of 100 W or more that also has to be safe when it breaks |
| Enough for the worst case | yes | no: 100 W before losses |
| If the supply can't do 48 V | it stays lower, the head doesn't start | same |
| Converter fault | the supply's maker has to handle it | could put too much on the neck: a second protection needed |

**A.** Compared only on paper: TI's TPS26750 can ask for 48 V at 5 A, by its sheet. No supply chosen. FSP lists one with a CB certificate to 62368-1, others name ETL. Prices I found are only from guides, 69 to 129 dollars.

**Even less of our own:** a certified 48 V desk supply with a plain plug. No USB-C chip, no program. But then it isn't USB-C, that's Cam's choice.

## Blocks in the base

`supply → USB-C socket → 48 V request → main switch → head port and motor port → chuk`

1. **48 V request chip** with its switch.
2. **Two ports as on nerv,** each with its own current limit: head about 3.5 A, motors about 2 A.
3. **Seat check in hardware, as on nerv:** `SEAT1` 0.95 to 1.35 V, `SEAT2` 1.50 to 1.90 V, 10k each to 3.3 V. Anything else: both ports off. So the contacts are dead until the lock is closed, and dead again before it opens, as long as the lock contact opens first (gryp).
4. **A lock after gas or a burnt part goes with the head** (audit): hart's pack keeps its gas line up, so `SEAT1` stays low and the base stays off. After a burnt part my chip keeps `Q44` open, and if that one is stuck the base cuts again within 1 s at every try. How a base can refuse such a head before the first try is open.
5. **Off stays off:** a lock in hardware, cleared only by a button on the base. It covers "gas", a burnt part and a contact that opened. **It must also be off after a power cut,** so it starts locked and a person presses once. A fresh head on the base then needs one press too.
6. **Cut within 1 s:** by `SEAT2` to ground (gas is `SEAT1`), as proposed in [SAFETY_LATCH.md](SAFETY_LATCH.md). **Without nerv its two rules in software are missing,** so the base needs its own hardware rule: over about 90 W for 50 ms, head port off.
7. **Over-voltage cut-off and current limit that survive any one fault in the base,** the USB-C supply included (audit): two switches in series for the head port, each with its own sensing. Not worked out.
8. **`EN`** 3.3 V through 1k once both seats are good. **`ESTOP`:** 33k to 3.3 V, high or open cuts the motor port. **CAN:** 120 Ω in the base; the head is the other end and the neck motors answer.
7. **Energy from braking neck motors:** a USB-C supply can't take it back. A brake resistor on the motor port burns it, see "Second output".

**No processor needed** if the request chip starts from its own memory. For the test at every start (`EN` low first) a small sequence circuit or a tiny chip is needed. Open.

## The head without cells

- **Runs today:** the 48 V feeds everything, start and all tests work without a pack.
- **Limits:** a break in the contacts over about 0.05 ms switches it off hard, without saving. 41 W at most, by software. No walking (already a rule).
- **Missing:** a cap for the battery plug, a software setting "no battery fitted" so it doesn't warn all the time, and a file system that stands a hard switch-off. **The 41 W limit keeps it out of the 40 W mode;** on a pedestal that could be lifted, once the 12 V converter is measured at it (bench).

## Swapping while it runs

- **Order:** neck motors to the middle and off, computer slowed down, robot sits with its legs off, port 5 and 6 off, contacts dead, then open the lock. Back on: contacts closed, one press or nerv's yes, then my board tests for about 5 to 10 s and takes the 48 V again.
- **A removed plug isn't a failed start.** In the model a healthy head was pulled about 4,800 times without one count. No lock waits for a person on my side.
- **Neck motors** hang on nerv's port 6, or the base's, not on my board. In the hand they are dead. If the nod motor sits in the head, only friction holds the nod. After every return they start without torque until the software has checked their position.
- **Contacts in the hand:**
  - All good: under 5 V 3 s after the 48 V has gone, only 3.3 V signals through resistors and the CAN's 2.5 V.
  - **`Q3` shorted: still nothing,** `Q78` blocks. **`Q3` and `Q78` both shorted:** 7 to 11 V from the pack. Hardly a danger to a finger, but a ring or a key across the pads gets the pack's full short-circuit current. Each is tested at every start, see [HEAD_POWER.md](HEAD_POWER.md).
  - **How fast the pads are empty after the 48 V has gone:** under 10 V after about 0.1 s with the head drawing nothing, about 0.3 s with `Q44` and `Q78` both shorted **[C]**. The audit wants 1 s. Without a cell, and only this board's half.
  - **The second FET is `Q78`,** back to back with `Q44`, drawn. It also makes the contacts dead at once instead of after 3 s.
  - **USB-C:** two parts would have to break.

**How long it runs from its cells** (11 Wh, hart; 1 Wh kept for shutting down, on the 12 V side) **[C]:**

| Mode | Power | 10 Wh last |
|---|---|---|
| 20 W mode, worst case | 44 W | 14 min |
| 20 W mode, realistic | 34 W | 18 min |
| 15 W mode, realistic. **The lowest I can stand behind** | 28 W | 21 min |
| Awake but idle, or asleep | next table | |

hart plans with less, because not all of it may be used.

### How little for 1 to 3 minutes

For hart's choice between cells and capacitors. At the pack's side, neck motors, cameras, speakers and microphones off, one light on. **Nothing measured.** The computer's part is the largest and the least certain.

| | Awake, slowed down | Asleep, memory kept |
|---|---|---|
| Orin NX 16 GB | 10 W, NVIDIA's lowest mode, a budget [D]. One user reports about 6 W idle | **no figure from NVIDIA found.** 1 W assumed [E] |
| Ethernet chip (sheet of the sister part LAN7800) | 0.4 W | 0.2 W, 0.01 W in its deepest state [D] |
| Neck network chip DP83TC812 | 0.3 W [D] | 0.2 W in standby [D] |
| USB hub | 0.25 W [D] | under 0.01 W [D] |
| SSD, Wi-Fi | 1.5 to 2.5 W [E] | 0.5 to 1.3 W [E] |
| Fan | 0.8 W at full speed | the same: it must not stop, see below |
| Sensors, small chips, light | 0.6 W [E] | 0.3 W [E] |
| Converters, 85 to 90 % | | |
| **Together, plan with** | **16 W** (11 W if 6 W idle is right) | **5 W** (3.5 to 7 W) |
| Going in | about 3 s, up to 36 W | about 3 s, up to 36 W |
| Waking up | at once | **3 to 4 s,** up to 47 W |

The 3 to 4 s are one user's report for an Orin Nano, not our module.

| Energy for the swap alone | 1 min | 3 min |
|---|---|---|
| Asleep, 5 W, with going in and waking up | 0.6 kJ, 0.16 Wh | 1.2 kJ, 0.33 Wh |
| Awake, 16 W | 1.0 kJ, 0.3 Wh | 3.0 kJ, 0.8 Wh |
| 20 W mode, 36 W | 2.2 kJ, 0.6 Wh | 6.5 kJ, 1.8 Wh |

**Not in it:** the reserve for sitting down when the neck fails while walking, about 1 Wh. **That reserve decides the size, not the swap.**

**What stands in the way today:**
- **Asleep:** the board never tried it. The fan has to go on at 1,800 rpm or more, otherwise the timer switches the head off after 40 s. The latch chip's rules don't know a sleeping computer, and nothing switches the 5 V and 3.3 V parts down.
- **10 W mode:** changing to it may need a restart, like the 15 W mode. Then only "idle in the 20 W mode" is left: about 11 W, but nothing in hardware keeps it there.
- Going to sleep has to finish **before** the lock opens.
- **Nothing in hardware slows the computer down within milliseconds.** When the neck fails without warning, count on 47 W for up to 3 s, 140 J, before the software has reacted.
- Hub, Ethernet, SSD and Wi-Fi have no switch of their own that the computer could use before sleeping. With one the 5 W could become about 3 to 4 [E].

**A part that burns while the head is in the hand:** at 5 to 7 A hart's 8 A trip doesn't see it (audit). `Q15` can't help, its body diode always lets the pack through, so **only hart's switches can end it.** Proposal to hart: with no neck, the pack's own limit goes down in hardware to about 2.5 A for longer than 0.5 s. A sleeping or idle head stays well under it, a burning part doesn't. **It has a price:** in the hand the head may never leave the slow mode. A burn under about 25 W still isn't seen.

**At empty:** clean shutdown by the rule agreed with hart, then the pack switches off. The head is dark until it's back on a neck. **It isn't charged there as long as charging is locked,** and the next lift switches it off at once.

## Second round, after the coordinator's decisions (2026-12-22)

**Plan now: capacitors instead of cells (hart, `HEAD_LFP.md` 6e and 6f), if Cam agrees that the head may sleep during a swap. The first heads have no store at all.** Everything below is a proposal, by hand, nothing drawn or measured.

**Decided by the coordinator, same day:**
- **"Ok" first is the rule for the base,** and for the robot too if nerv can do it at port 5 without much work. Locked after gas, a burnt part or a hard knock: no pattern.
- **Hold-up: yes, but nerv never waits.** Port 5 goes off at once when a seat contact opens and comes back by itself once the seat has been closed for about 1 ms. The capacitors bridge that gap. Several in a short time: loose plug, controlled sit.
- **Chip for `Q78`:** only one with which a healthy head is surely accepted. An open `Q78` is to be found without a calibration per board if possible, otherwise at service.
- **Cam wants a battery in the head for good** (later the same day). Capacitors as a store are parked, the supply lead is dropped. Until the gas test has passed the head has no cells: it shuts down on a button press before it's moved and starts again on the next neck.
- **Before the base is drawn:** one fault that hits both fuses, and the braking energy of the neck motors, both solved on paper.

### Second FET behind `Q44`: dead contacts

- **`Q78`,** same type as `Q44`, the other way round, between `Q44` and `VWIDE`. Both sources meet at `SW_MID`.
- **No driver chip of its own (2026-12-22, replaces LM5050-1).** Since the hold-up capacitors are dropped, nothing has to switch off by itself within ns. `Q78` takes its gate from `U32`'s `SW_G`, and **has its own way to off:**

| Part | Job |
|---|---|
| 100k from `SW_G` to `Q78`'s gate | feeds it |
| 100 V FET, **Infineon BSS123N,** at `SW_ASK_N` through 1M, with **10k, 0.5 W** to `Q78`'s gate | pulls the gate down when "told to open", **also when `SW_G` is stuck high.** Then up to 5.7 mA and 0.33 W at 58 V (audit), until the cut comes |
| 15 V zener and 4.7M from gate to `SW_MID` | keep the gate within -0.7 and +15.6 V (it takes 20), and empty it when everything is dead |

- **So one fault in `U32` or at `SW_G` still can't open the way back,** and the 3 mA of leakage that LM5050-1 brings are gone. What's left is `Q78`'s own leakage, 100 µA hot: `VWIDE` loses 0.2 V in 40 ms, `Q1Probe` allows 7 %.
- **Off how fast:** well under 1 ms after "told to open" or after the 48 V has fallen under 28 V **[C]**.
- **The small FET must not leak:** `U32`'s gate gives 10 µA at least, the 4.7M take 2.7. The audit's limit is 5 µA at the hottest board and 67 V. onsemi allows its BSS123 60 µA at 125 °C. **Infineon's BSS123N: 5 µA at most at 100 V and 150 °C** (sheet rev 2.3, page 2) **[D]**.
- **Small FET shorted, zener shorted, or `Q78` shorted from gate to source: `Q44` goes off too** (audit, corrected). `U32`'s 10 to 22 µA through the 100k leave only 1.0 to 2.2 V between `SW_G` and `SW_MID`. No 48 V behind it, failed start. **Open:** when it happens while running, `Q44` may stay half on for a while. multisim has to show how long. **Small FET open:** `Q78` only follows `Q44` any more, nobody notices. Tested at service.
- **Finding a broken one, at every start:**

| Broken | How it shows | Then |
|---|---|---|
| `Q44` shorted | `VWIDE` stays at 48 V although it's told to open. Exists today | head asks for the cut (`SEAT2`) |
| `Q44` open | `VWIDE` never comes. Exists today | failed start |
| `Q78` shorted | **`Q1Probe` finds it at every start,** see below | counts like a shorted `Q1`: failed start, no run. The message has to name `Q78` too |
| `Q78` open | its body diode carries the current: 0.6 to 0.8 V less behind it, up to 1.6 W | message at service. The two readings are too close together for a test at every start |

- **A shorted `Q78` in `Q1Probe`** (the audit asked what else empties `VWIDE`): `Q44` charges `VWIDE` and opens, then it may lose 0.5 V in 3 ms and 7 % in 40 ms. On it hang 16 µF nominal (`C16` to `C19`, `C793`), 9 to 19 µF counted at 48 V, and only 102k of dividers, `U3` switched off (16 µA) and `Q78`'s 100 µA. `Q76` keeps the 12 V converter off meanwhile, nothing else is connected. **A good board loses 0.2 V and 2.5 V at most, one with a shorted `Q78` 1.1 V and 13 V at least [C]** (`tools/stuck_model.rs`), because the 22k and 10k at `SW_MID` empty it. **In the probe's own model now (2026-12-22): `C905` has to be 4.7 nF instead of 10,** then good boards always pass and a shorted `Q78` is refused in 576 of 576 cases, after 2 closings and 123 ms at most, without changing a rule. 3.9 and 5.6 nF pass too. An open `Q78` still passes in half the cases, so nothing relies on that.
- **`SW_MID`,** the point between the two FETs, gets 22k to ground. The cut in [SAFETY_LATCH.md](SAFETY_LATCH.md) measures there.
- Without a store the check has to finish while `C890` still carries the latch chip, about a second.

### Hold-up for 10 ms, first heads without a store

**Dropped by the coordinator (2026-12-22), kept as a note.** A loose plug means a dark head and a controlled sit.

**Two electrolytic capacitors, 560 µF 80 V each, on the 48 V side behind `Q78`.** About 10 cm³ together **[E]**, no type chosen.

| Bridged at 47 W, capacitors 36 % under their label | |
|---|---|
| from 48 V | 15 ms |
| from 45 V | 13 ms |
| from 33 V (robot nearly empty) | 6 ms |
| 74 W (40 W mode), from 48 V | 10 ms |

- **Not on the 12 V side:** there it takes over 10,000 µF, and the converter would have to fill them at its start.
- **Inrush at port 5: under 60 mA.** They fill through 1 kΩ and are 90 % full after about 3 s. That path only closes after `Q1Probe` has said "good", otherwise it would look like a short. They give back through a diode.
- **Contacts:** `Q78` keeps the charge away from them. Inside the head up to 2.3 J stay: running empties them to 10 V in about 40 ms, otherwise a resistor in over a minute.
- **The price:** if `Q1` and `Q2` burn through, up to 2.3 J more go into them at once. **audit accepts it for heads without a store,** it goes into bench row 127.
- **They have to be empty before `Q1Probe` asks** (audit), otherwise "it holds" only shows the capacitors, and that would take over a minute. So 2.2 kΩ and a FET empty them whenever `Q44` is told to open: under 5 V after 8 s at worst. That's how long a new start then waits. FET stuck on: 1.5 W in the resistors, made for it. Before "good" they are never charged.
- **Place (skul):** in the empty battery chamber, 15 to 40 mm from the board, with room for a third.
- **I'd drop them** (2026-12-22): gryp has measured nothing yet and says a contact can stay open for tens of ms while the lock is turned or leans in a fall. 6 ms don't help there, and once a battery is in they aren't needed. They'd also bring 2.3 J more into a burning `Q1`.
- **Only if nerv's port can come back in hardware within 1.5 ms without weakening the cut** (coordinator). Otherwise a loose plug means a dark head and a controlled sit, and none of this gets built.
- **The board has to sit still for 10 ms:** today `U32` opens 0.1 ms after the 48 V goes, and my rules ask about `Q1` again after every break, 1.5 s or more. `U32`'s filter, `EN`'s filter and the rule "48 V away" all have to wait about 12 ms, but only for a loose contact: told to open, `Q44` opens at once as today. When the 48 V comes back, `U32` limits the current to 2.2 to 2.8 A for under 0.3 ms.
- **On the robot it doesn't help alone:** nerv switches port 5 off for good after a break of about 0.05 ms, today's seat filter included. **Waiting is out** (audit, nerv): the power contacts would part under current, gryp counts on about 0.36 ms between seat and power. **Instead the port comes back by itself** (coordinator):

| Gap, at 47 W | |
|---|---|
| contact open | up to about 2 ms |
| seat steady | 1 ms |
| port 5 back up, 40 V per ms (nerv, estimated) | 0.8 ms at 33 V, 1.2 ms at 48 V |
| nerv's hardware switching on again | 0.5 ms assumed |
| **Together** | **about 4.5 ms.** The capacitors give 6 ms at 33 V, 15 ms at 48 V |

  With a nearly empty robot 1.5 ms are left over. A third capacitor would make it 9 ms.
- **On my side `Q44` has to stay closed through the gap.** If it opens, `U32` needs about 40 ms to close it again (7 ms start delay, about 30 ms for the gate) and the bridge is useless. Today `V48F` has only 100 nF and is empty after about 1.5 ms **[C]**. **It needs about 2.2 µF, 100 V.** Then `U32` keeps its supply for 5 ms or more. Up to 4 mJ more into a short, nothing beside the 2.3 J.
- **Only a power contact bounces, seat stays good:** port 5 stays on. Today it trips there because it has to refill the head's 16 µF. Behind `Q78` with the capacitors these are hardly empty, and `U32` limits the refill to 2.2 to 2.8 A.
- **With hart's capacitors in, this isn't needed.** So it should be a part that can be left out.

### Sleeping during a swap: what has to change

| | Today | Needed |
|---|---|---|
| Fan | keeps turning or the head goes off after 40 s | full speed in sleep, that works without the computer. 0.8 W |
| Latch chip `U36` and `U37` | don't know "asleep" | `MOD_SLEEP*` (module pin 178) to both, not connected today |
| Waking up | only the computer itself | `SLEEP/WAKE*` (pin 240), not connected today: `U37` pulls it when the 48 V is back and steady, or when the store runs low |
| Hub, Ethernet, SSD, Wi-Fi, sensors' 3.3 V | always on | one switch, opened by `MOD_SLEEP*`. Whether SSD and USB come back cleanly is for the bench |
| Order | none | sleep has to be reached before the lock opens. If it isn't within 5 s: no swap, message |

**The store has to give, on top of the sleep itself:** 36 W for 3 s going in, 110 J, only if the neck is already off by then. **Better: go to sleep while still on the neck,** then it costs the store nothing. Waking also only once the 48 V is back. **Then only the 5 W count.** What stays is the neck that fails without warning: 47 W for up to 3 s, 140 J, then the clean shutdown.

**"No store fitted":** the latch chip sees it already (no voltage at the pack's leads, no data). New: a setting in the computer that says whether that's intended. Intended: no warning, no swap while on, no walking. Not intended: "store missing or broken".

### The head says "ok" before it gets power

A head without a store is dark, so it can't say anything before it has power. **So it gets a little first:**

1. Both seat contacts good: the base gives **24 V, 20 mA at most.** That's under the 28 V at which `Q44` may close, so nothing but the latch chip runs.
2. `U36` reads its flash: no gas, no burnt part, no hard fall, not locked. Then it pulls `SEAT2` low for 10 ms, 25 times a second. Not 2 ms: the seat filter would swallow that (nerv). The lock takes 20.
3. **Only while that pattern comes, for 0.5 s, the base gives the full 48 V.** No pattern, a steady level, a broken or shorted wire: no power.

- **Audit's conditions:** flash can't be read: silent. The base checks the rate too, so a bouncing contact isn't a pattern. The pattern ends before the 48 V come. Seats good before the 24 V.
- Same idea as our wave for `RUN_OK`: a broken part can't fake a pattern.
- **Not on the robot** (coordinator), provided a locked head refuses by itself on any neck. **Today that's true for a burnt `Q1` and three failed starts, not yet for gas and a hard knock,** see the table in [SAFETY_LATCH.md](SAFETY_LATCH.md).
- **Hard knock stored: no pattern, so no power,** also without a store (coordinator). Who clears it, and how, is open: a dark head can't be cleared over its own computer.
- **nerv needs one bit "hard fall stored" before it switches port 5 on** (nerv, through gryp). `U37` has no power then, unless the 24 V or the store feed it. With this pattern the head simply stays silent instead. **Charging never starts by itself with that mark;** it's locked in hardware anyway.
- `U36`'s last free pin is already planned for the cut's start test. I think one pin can do both, not worked out.

### Desk base: protection that survives any one fault

- **Certified supply first:** by the standard it should stay at 60 V or less with one fault inside. **Not checked** for a real one.
- **For each output two electronic fuses in series, of two kinds** (audit: two TPS2660 aren't enough, one over-voltage kills both). First, towards the supply, one for 100 V: LM5069 with a 100 V FET, as on the head, off above about 56 V. Behind it the TPS2660, 60 V in use, 62 V limit **[D]**. **More than 62 V from the supply then stops at the first and never reaches the second.** TI allows 0.1 Ω at most for its shunt (audit). One dead: the other still switches.
- **Limits:** head about 1.5 A, so 72 W. At a steady 48 V the limit can sit close, much closer than on the robot. Motors about 1.2 A. **So the 40 W mode doesn't go together with charging there.**
- **Both are allowed only by hardware:** seats good, "ok" pattern, lock not set. A small chip may only test and light the lamp, it can't switch anything on by itself.
- **At every start each fuse is opened once alone:** if the voltage behind it stays, it's broken, no power.
- **Lock:** set by `SEAT1` low (gas), `SEAT2` low over 20 ms (stuck `Q44`) or a fuse that tripped. Set after every power-up of the base. Only the button clears it.
- **Energy from braking neck motors:** RobStride motors at 48 V (Cam, 2026-12-22), see "Second output" below.
- **Not solved:** what the real supply does with a fault inside still has to be shown (audit).

**The chain, second look (2026-12-22, by hand, for the audit).** Board 80 x 30 mm, 12 high (skul).

| | First fuse, towards the supply | Second fuse, towards the chuk |
|---|---|---|
| Type | LM5069, 100 V, with a 100 V FET | TPS26600, 62 V |
| Off above | 54 V set, 51.6 to 56.6 V with tolerance | 54 V set, 53 to 55.6 V. TI allows 55 V as the highest setting |
| Current, head | 1.7 A, 32 mΩ | 1.5 A |
| Current, motors | 2.4 A, 23 mΩ | 2.0 A, TI allows 2.23 |
| Allowed by | **the "ok" pulses themselves,** through a pump like the one for `RUN_OK`. They set a latch that holds as long as both seats are good | **a small chip** that checks the rate of the pulses and has to send a wave itself |

A supply gives 48 V within 5 %, so 50.4 V at most: 1.2 V away from the first trip. The audit takes that, a false trip only makes it dark. To measure: overshoot at switch-on and when the head is switched off.

**Speed:** the first fuse needs roughly 50 µs to open **[C]**. In that time the supply may rise by 5.4 V before the second fuse's 62 V are reached, so by less than 0.1 V/µs. A supply that loses its regulation charges its own capacitors with some 10 A, so 0.01 to 0.1 V/µs **[E]**. **So 100 µF between the two fuses, 60 µF or more when old, and no clamp** (audit: one for 60 V only starts at about 64). The first fuse limits to 1.9 A, at the motor output about 2.7, so that point rises by 1.6 V in 50 µs, or 2.3 V: from 56.6 to 59 V at most, however fast the supply is **[C]**. **Condition: the first fuse really limits in that moment.** multisim: supply jumps to 80 V, capacitor empty and full.

| One fault | What happens | Found |
|---|---|---|
| supply gives too much | first fuse opens, second never sees over 62 V | at once |
| first fuse shorted | second still limits current and voltage up to 62 V | start test |
| second fuse shorted | first limits | start test |
| chip hung or its pin stuck | no wave, second fuse off | at once |
| pump or latch stuck "on" | second fuse still waits for the chip | start test: chip silent, voltage behind the first fuse has to be zero |
| `SEAT1` wire broken | 3.3 V, outside the window, both off | at once |
| `SEAT1` shorted to ground | gas: both off, locked | at once |
| `SEAT2` stuck at a level | no pulses, no 48 V | at once |
| seat check stuck at "good" | **the contacts stay live when the head is lifted** | **so it has to be there twice,** once for each fuse, and each is tested at start by pulling a seat wire aside |
| button stuck | clears the lock again and again | the lock only takes a press after it has seen the button released |
| 24 V source shorted to 48 V | through its resistors 40 mA at most, a locked head's `Q44` stays open | start test |

**Two faults, not covered:** first fuse dead and a supply over 62 V. By the audit's rule that's allowed only if the first is found at the next start, which the test does.

**Second output: two RobStride neck motors, most likely RS05, both coming off with the head (gryp, #234, not final).** By hand, nothing measured. gryp's newer figures, upper bounds: holding 0.05 A, typical, 0.1 at most; a fast nod 0.8 to 1.0 A for 0.3 s; stuck at 2 N·m 0.7 to 1.4 A; torque limit failed 5 A for one motor, 10 for both. So 2.0 A are enough, **but that limit has to be hardware.** **After STOP nothing holds the head,** it sinks onto its soft stop.

They sit straight on 48 V and give their braking energy back. The makers' manuals allow 60 V (gryp's page), and neither the supply nor the TPS26600 can take that energy. **So it has to stay on the motor side and be burnt there.**

| Part | Job |
|---|---|
| diode, 100 V, 3 A, behind the second fuse | keeps the motors' voltage away from fuses, supply and head. About 1 W at 2 A |
| brake resistor 100 Ω with a 100 V FET, own comparator: on at 54 V, off at 52 V | burns up to 29 W |
| thermal fuse on the resistor | FET shorted: 23 W all the time, then the fuse opens |
| 220 µF, 100 V | takes the first moment |

| How much comes back | |
|---|---|
| both axes stop from top speed (gryp's figures for the other motors) | 0.12 J |
| the head sinks by about one radian | 0.3 J |
| **somebody turns the head by hand against the motor,** 2 N·m at 5 rad/s | **up to 10 W, for as long as they push** |

29 W are enough for all of that. **The resistor has to stand 10 W for good,** about thumb-sized (skul has kept that free), on the base's steel.

- **FET or comparator dead:** the voltage rises until the motors switch off by themselves at about 60 V. Everything behind the diode is made for 100 V. Tested at every start: resistor on for 5 ms, the current has to show.
- **Diode shorted:** the second fuse still blocks backwards by itself **[D]**, but it only takes 62 V. Found at start: port off, motor side charged, the voltage in front of the diode has to stay at zero.
- **Before the lock opens:** port off, resistor on. Then the motor pads are under 5 V after about 0.1 s, with 300 µF **[E]**. The motors' own capacitance isn't published. **On the robot that's nerv's part, the same pads are live there too.**
- **Both outputs together:** 1.5 and 2.0 A, 168 W of the supply's 240.
- **STOP** cuts the motor output only. What the head does then is gryp's.
- **At the port:** 2.0 A, on the robot nerv allows about 4.8 A. **If a motor asks for more on the base, the voltage falls and the neck gets weak.** So the head's program has to use low speed and torque limits on the base. How it knows it's on a base: [NOD_SUPPLY.md](NOD_SUPPLY.md), by `SEAT1` at 2.25 V and no nerv. **So the base gets 2.2k to 3.3 V on `SEAT1` instead of 10k** (proposal).

**Open at the second output (audit):**
- switching on into about 500 µF: 0.58 J, slow ramp of 0.3 to 0.5 s, to show from the TPS2660's sheet
- the thermal fuse has to break more than 60 V DC
- a supply between 54 and 55.6 V: the brake resistor runs all the time
- the brake circuit gets its supply from the motor side
- how hot the steel gets where a hand can touch it
- test current with the output off; something has to empty the point in front of the diode for its test

**The common point left is the 3.3 V supply** for chip, windows and latch: too low, everything is off; too high could take both paths along. So the pump path gets its own small regulator, and that one is tested at start too (audit).

## A supply lead for swapping, instead of a store

**Dropped by the coordinator the same day, kept as a note.** Nothing here gets built.

**The coordinator's proposal to Cam (2026-12-22), on paper only.** The lead is plugged into the head before it's lifted and pulled after it sits on its new neck. No cells, no capacitors, no sleep.

**Where the 48 V come in**

| | A: USB-C socket in the head | B: lead from the desk base, round sealed plug |
|---|---|---|
| To carry along | supply and cable | supply, cable and the base's box |
| New in the head | socket, request chip, both fuses and the second input | only the second input |
| "Ok" first | the supply gives 5 V until it's asked for 48 V. A locked head doesn't ask | the base's 24 V and pattern, as at the neck |
| Cut within 1 s | the head opens the socket's CC wires and the supply switches off. From memory the standard allows it up to 0.65 s for that. With my 0.41 s **that's over 1 s** | `SEAT2` to ground, the base cuts after ms |
| Limits | have to be built into the head | the base's, about 1.5 A |
| Mix-ups | looks like the service socket beside it | fits nowhere else |
| Rain | open contacts under a cover | sealed types exist, with a cap |

**I'd take B:** no second set of protection in the head, and one circuit to test instead of two. Five contacts: 48 V, ground, `SEAT1`, `SEAT2`, `EN`. **Plug:** 48 V, 58 V at most, limit about 1.5 A. skul has 12 × 12 mm, 22 mm deep, in the underside beside the neck. M8 with five contacts is only sold for 30 V **[S]**, so no; with four it's 60 V and 4 A **[S]**, one contact short. Left: small push-pull plugs with five contacts, IP68, 5 to 6.5 A **[S]**. Voltage in use and outer size not read yet, **no part chosen.** **Two heads on one base,** one on the chuk and one on the lead: the seat resistors are then in parallel, outside the window, so it stays off.

**Changing over without a break**

1. Lead in. The base checks the seats, gives 24 V, hears "ok", gives 48 V.
2. The head tests the lead's own two FETs and closes them. Both inputs are on now, the higher voltage carries.
3. The head opens `Q44`. **There's no gap:** the lead's `Q78` conducts through its body diode at once. If the 12 V don't hold, `Q44` closes again and the message is "don't lift".
4. nerv switches port 5 and 6 off. The head sees its own neck contacts fall under 5 V.
5. **Only then "you can lift it now".** Without that message the head isn't lifted.
6. Back the same way round: neck checked, neck carries, lead opened. The base goes off when it sees under 10 mA for 2 s, so the plug is dead when it's pulled.

**Neither input can feed the other or the open neck contacts:** each has two FETs back to back, `Q44` and `Q78` and a second pair for the lead. **It takes two broken parts,** and step 4 finds them before anyone lifts the head. The lead's plug in the head is dead the same way while the head stands on the robot. The cut for a stuck `Q44` measures between the pair, so the lead's voltage behind it can't set it off.

**The same for the lead:** its own cut circuit on the lead's `SEAT2`, the same lock, no charging, no plugging with 48 V on.

**What it costs in the head:** two FETs, two driver chips, a second cut circuit, a plug, about 40 parts **[E]**. **`U36` has no free pins for a second input,** it needs a larger chip or a second one. That's the largest open point. Place for the plug: head's underside, left beside the neck opening, facing down (skul). A clip on the frame takes the pull.

**Rain:** cap on a strap, sealed with the plug in or the cap on. Swapping only in the dry. A wet plug is dead until the head has said "ok".

**What stays:** if the lead is torn out while the head is in the hand, it goes dark hard, without saving. So short, 2 to 3 m, and held against pulling. Neck motors are dead in the hand.

## Open risks

1. **Gas beside people** (hart, `HEAD_LFP.md` 6b). No cells near anyone until the full test has passed.
2. **Dead contacts** need the second FET.
3. **The cut within 1 s** is only a proposal, for the robot and the base.
4. **240 W at 48 V over USB-C:** pulling the cable under load can draw an arc. Certified supplies are supposed to handle that, not checked.
5. **A drop is only noticed while the computer runs.** The motion sensor `U701` only reports to it. Its second signal could go to `U37`, which can store it and tell nerv even if the computer hangs. One wire over the flat cable, not drawn. It reads 16 g at most, so it can say "hard knock", not how hard. A head that's off notices nothing.
6. **Neck motor power** hangs on which neck Cam picks.

## What we'd buy, not chosen, not ordered

1 supply 240 W with certificate, 1 cable 240 W, 1 board with about 40 to 60 parts **[E]**, 1 chuk as on the torso, 1 button, 1 light.

## Sources

- [TPS26750, TI](https://www.ti.com/product/tps26750), [FSP240-A2AR3](https://www.fsp-ps.de/en/product/adapter/1729004950-1788.html), [240 W adapter, ETL named by the shop](https://www.newegg.com/p/16J-02CB-01YM1?item=9SIC7P6M9W6045), [price guide, not checked](https://electronics.alibaba.com/buyingguides/usb-c-240w-guide-what-you-actually-need)
- [Orin NX data sheet, preliminary copy at Connect Tech](https://connecttech.com/ftp/pdf/jetson_orin_nx_datasheet.pdf), [idle, a user's reading](https://forums.developer.nvidia.com/t/orin-nx-se-hardware-engine-and-power-consumption/292675), [sleep and wake times, Orin Nano, a user's reading](https://forums.developer.nvidia.com/t/sleep-and-wakeup-latency/332242)
- Plugs, search results only: [M8, Same Sky and others](https://docs.rs-online.com/8af7/A700000013654185.pdf), [M9 push-pull, RS Pro](https://int.rsdelivers.com/product/rs-pro/rs-pro-circular-connector-5-contacts-panel-mount/2406418), [JBX size 0, Souriau](https://www.eaton.com.cn/cn/zh-cn/skuPage.JBXHC0G05FPSDSR.html)
- [DP83TC812, TI](https://www.ti.com/lit/ds/symlink/dp83tc812s-q1.pdf), USB2514B DS00001692E and LAN7800 DS00001992F, Microchip
