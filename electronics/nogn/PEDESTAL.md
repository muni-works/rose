# One head, on the robot, in the hand and on the desk

For the coordinator, 2026-12-22, after Cam's decision: one head with a battery, swappable while it runs, also on a desk pedestal. **Paper only. Nothing drawn, ordered or measured.** **[D]** maker's sheet, **[C]** calculated, **[E]** estimate.

## Short version

- **Pedestal: a finished, certified 240 W USB-C supply at 48 V, and a small board in the base that only checks and switches.** No own voltage converter.
- **The head runs without cells today,** from the torso and from the pedestal. That's how the first ones should be used.
- **The open neck contacts are not dead with one part broken.** One more FET on my board would fix that. **Needs a yes.**
- **With charging locked, a battery is good for one trip:** about 10 minutes at 47 W, and nothing fills it up again.

## What the head needs

| At the neck, 48 V | Realistic | Worst |
|---|---|---|
| Computer in the 20 W mode | 36 W | 47 W |
| 40 W mode, needs 37 V or more | 59 W | 74 W with a Wi-Fi peak |
| Charging, once released (0.7 A) | | about 10 W more [C] |
| Both neck motors | 5 to 17 W [E] | 48 W for two small ones at their peak (24 V, 1 A each, gryp), 60 W reserved |
| **Together** | **about 45 to 75 W** | **about 145 W** |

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
7. **Energy from braking neck motors:** a USB-C supply can't take it back. Needs a capacitor or a brake resistor on the motor port, gryp's figures first.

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
  - **`Q3` shorted: 7 to 11 V from the pack,** through `L1`, `Q1`'s and `Q44`'s body diodes. Hardly a danger to a finger, but a ring or a key across the pads gets the pack's full short-circuit current. The latch chip notices it at the next test but can't stop it.
  - **Fix: a second FET back to back with `Q44`,** same gate drive. Then two parts have to break. It also makes the contacts dead at once instead of after 3 s, and its own failure can be tested at every swap. `U32`'s sheet has to be read for it first.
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
- [DP83TC812, TI](https://www.ti.com/lit/ds/symlink/dp83tc812s-q1.pdf), USB2514B DS00001692E and LAN7800 DS00001992F, Microchip
