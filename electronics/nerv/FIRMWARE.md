# nerv firmware interface

**This nerv is for the mini only** (coordinator, 2026-12-22). The full body needs more ports and a bigger input, and gets its own design.

What the firmware must do, the limits, and what the hardware does if the firmware is dead or wrong. **No nerv firmware exists yet (2026-12-22).** Values marked *proposed* have no bench data behind them. Net names are from `nerv.loon`.

**Rule:** nothing safety-critical may depend on firmware alone. The places where that isn't true yet are listed under "Gaps".

## Must do

| # | Task | How | Limit |
|---|---|---|---|
| 1 | Stay stopped at power-up | The STOP latch (`U4`) powers up stopped. Give `STOP_ARM` one low-to-high pulse, only on a deliberate arm command | It arms on the edge; idle low. An edge while `ARM_BLOCK` is high stops the robot |
| 2 | Precharge the bus | `HS_INP_G` high, wait for VBUS48 (INA228) to come within 2 V of the pack, then `HS_INP` high | Give up after 100 ms and wait 10 s (*proposed*). `R10` takes about 49 W into a shorted bus |
| 3 | Enable ports one at a time | `P1_ENM`-`P4_ENM`, watching `PORT_FLT` | At least 20 ms apart (*proposed*) |
| 4 | Check port 5 is off before each enable | `P5_VS` must read near 0 V. If not, `Q15` has failed: latch a fault, don't enable | Every enable |
| 5 | Enable port 5 only when seated | `SEAT_OK` high, and `SEAT1_F` and `SEAT2_F` in range | 0.95-1.35 V and 1.50-1.90 V for 100 ms. Off at once if either leaves |
| 6 | Warn before cutting the bus | Tell the motion controller, let it put the robot down, then raise `BUS_CUT` | Skip the wait only for a short or an E-stop |
| 7 | Budget the current (**mini**) | Set every motor's torque limit in advance so the sum of the port shares stays inside the pack's limit. See "Pack limits" | Reacting to a measured peak is too late: the pack can trip on undervoltage after about 0.25 s |
| 7a | Pack warning | On hart's CAN warning, cut the load at once | The pack opens about 3 s later |
| 7b | Limit joint speed, stop a joint that exceeds it | nerv first, then nogn. The drive's own speed limit (RobStride `0x7017`) only counts once a bench test shows that it works in our control mode; write it and read it back anyway. nerv brakes with damping only: position gain 0, target speed 0, extra torque 0 | 7.6 rad/s mini. Never hold, never push in the direction of motion. Limp only if the bus keeps climbing with the brake on (voltage to be set, below 60 V) |
| 8 | Low pack | Sit the robot down and open the ports at hart's 36 V cutoff | hart's firmware will open the pack at 36 V (not written yet), with its 30.4 V hardware trip behind it. This only makes it orderly |
| 9 | Send torc a regen limit | From **brake health**, not from the pack: both channels good = normal, one = reduced, failed = zero. See "Limb messages" | Never relay hart's `charge_limit_A` as torc's limit. nerv's input diode keeps regen out of the pack, so that limit doesn't apply and would switch the brake's energy source off |
| 9a | Own each limb port's current budget | Measure the port, send each torc its share, subtract the RobStrides on that port. See "Limb messages" | 17 A for 1 s and 10 A averaged over 10 s, for the **whole port** |
| 9b | Set and check RobStride's CAN timeout | It is **off by default**: a motor then stays on its last command. Set parameter `0x7028` to 2000 (100 ms), save it (type 22), read it back | Every arming. Refuse to arm unless **every** motor reads back 2000 |
| 10 | CAN interrupts | Set the MCP2518FD INT pins to open-drain (IOCON): three share `CANX_INT` | At boot |
| 11 | Current sense | INA228: `ADCRANGE` 0, `SHUNT_CAL` 2097 | See `VALUES.md` |

## If the firmware is dead or wrong

| Function | Hardware behaviour | Firmware needed? |
|---|---|---|
| Blank or reset MCU | Hot-swap inputs, all port enables, `NECK_EN` and `BUS_CUT` have pull-downs: bus and ports off | No |
| Port short | Limbs: off within about 1.6 us of crossing 39-50 A. Head 7-9.1 A, neck motors 6.1-7.9 A (TPS48111) | No |
| Port overload | Limbs: off after about 0.48 s (at least 0.31 s) above about 20 A. Head and neck motors after about 0.22 s, at 3.7 A and 4.8 A | No |
| Input overload | Off after about 0.69 s (at least 0.44 s) above about 32 A, instantly at 70-90 A | No |
| E-stop | The latch cuts the hot-swap and the four limb ports. It also cuts port 6 (neck motors) directly. Port 5 (the head) stays on, so the brain survives a STOP. A stuck `STOP_ARM` can't re-arm it, during the press or after. A second contact opens the input breaker through its own transistor and sets the same latch | No |
| Head asks for a stop, or its line opens | Neck motors off at once. Ports 1-4 stay on for the damped sink; a backup timer (about 10 s, `R172`, fitted by default) then sets the STOP latch | No |
| No sign of life from the MCU for 71-142 ms | `U46` sets the STOP latch, opens the input breaker and resets the MCU. Everything stays off until a deliberate arm | No |
| Low voltage | Hot-swap off at 26.4-28.2 V, logic off at 26.0-28.8 V. hart's 30.4 V trip is hardware too; its 36 V cutoff is firmware that isn't written yet | No |
| Head not seated | `U33` holds port 5 off whatever the MCU asks | No |
| MCU hangs with ports on | **MCU hang: the robot may fall.** Ports stay on. Motors stop on their own CAN timeout, and only if it was set (task 9b). RobStride's timeout stops the motor; it is not a damping mode | Yes, see gaps |

**Every port and the input latch off after a trip** (coordinator 2026-12-22). Firmware may try again twice, then must stay off and report. Port 6 needs a fresh enable after any loss of head power, head stop or E-stop.

## Stop path
**The real E-stop button goes on `J5` only, with two separate normally closed contacts** (pins 1 and 9, 2 and 10). `J7` is an extra stop input, never the only one, and needs a shunt on 1-2 when no HAT is fitted. It has its own transistor, so it can't bypass `J5`.

- **Refuse to arm unless `STOP_R1` and `STOP_R2` (PE4, PC14) both read low.** That means both `J5` contacts are present and closed.
- **First arm after power-up needs a real press *(proposed)*:** both `STOP_R1` and `STOP_R2` must have been seen open, then closed again. This finds a jumper or pinched cable across a `J5` contact, which nothing else does. Arm only on a new edge after the release.
- **`STOP_T1`/`STOP_T2` stay inputs except during the self-test.** Driven low with a shorted diode, they would hold one path closed.
- **Self-test, every start, before motors may enable, one path at a time:** `STOP_T1` high with `STOP_T2` as input: `STOP_Q` must fall **and `VBUS48` must fall** (`STOP_Q` alone doesn't prove `Q6` or `D9`). Re-arm, then the same with `STOP_T2`. Also check that every port output fell.
- **What the self-test misses:** the button, its cable, and whether contact 2 still opens the breaker directly (its latch half hides that). So besides the press at power-up, ask for one regularly, watching `STOP_R1` and `STOP_R2` separately, and test the direct half on the bench.
- **Backup timer test:** at start, armed with the ports off and the head still asking for a stop, `STOP_Q` must fall by itself after about 10 s.
- **Watchdog:** toggle `WD_KICK` from the control loop, never from a free-running timer output. After a trip its output stays low 140-280 ms, and the first kick must come within 71 ms of release or the board resets forever. If the latch is dead too, the breaker cut repeats in 140-280 ms pulses; that needs two failures plus a hang (accepted by the coordinator).
- **Order blocker:** the stop path isn't approved until the audit has reread it and the bench test below has passed.

## Neck motors (with gryp and nogn) *proposed*
- Tilt torque: clamp every command to **1.5 N·m**, and write the drive's own limit (`0x700B`) to 1.5 and read it back. Off at 2.0 N·m for 50 ms, 3.0 N·m for 10 ms, or no replies.
- `damper` (`0x702A`) read back as 0, `0x7028` read back as 2000, or don't enable.
- E-stop: limp at once. Damping for up to 1.0 s only on a commanded stop, ending early after 200 ms below 0.1 rad/s.
- **Broken neck:** if both `SEAT` lines open for 20 ms while port 5 is on, store "neck opened under power" in flash, report it and refuse to enable, also after a power cycle, until someone confirms the pins were checked. A head pulled off live gives the same fault on purpose. **Gap:** a neck that breaks with 48 V off isn't detected.

## Head-off sink *proposed, not simulated; walking needs an overhead support until it is proven*
- If the head goes silent (10 ms heartbeat, gone after 100 ms), nerv sends every leg and waist joint damping only: position gain 0, speed 0, extra torque 0, at 100 Hz. Then it opens the ports.
- A stored sit is allowed only near the known standing pose and while the IMU shows the robot upright. Otherwise damping, also if the IMU is silent or its readings are frozen.
- nerv reads its own IMU (`U26`): it needs nothing from the head. Check it at every start with its built-in self-test and against gravity.
- Losing `J11` also loses the waist's damping.
- The E-stop still cuts everything at once.
- *Proposed* damping (N·m·s/rad at the output): hip roll 12, hip pitch 8, hip yaw 5, knee 8, each ankle motor 5, waist 5. Each drive's allowed range still has to be checked.
- Hand estimate, two legs: 1.3 s to sink, 67 W peak and about 32 J into the brake. On one leg: 0.6 s and 134 W. 100 Hz to six motors is about 19 % of a 1 Mbit/s bus.
- A bus that fails completely: its motors stop on their own 100 ms timeout, so that leg goes limp and the robot falls. One missing motor: the others keep damping. **Damping alone probably lets the robot topple**: an unheld robot goes from 2 to 30 degrees in about 0.8 s.

## Brake channels
Test each of the three at start and regularly while standing. A dead or stuck channel: no walking, controlled sit, and the status line names the channel. Cutting motor damping above 56 V is only an extra. Don't count on the RobStride drives limiting returned power.

## Pack limits (mini, 12S1P on a 30 A lead)
From hart, 2026-12-22 (rose#36, `PROTECTION_REVIEW.md`). Calculated, not measured. **Nothing in hardware enforces these**: nerv's own trips are at about 32 A after 0.44-0.69 s and 70-90 A at once.

| Limit | Value |
|---|---|
| Peak, up to 1 s | 55 A total, or the pack's `discharge_limit_A` if that is lower |
| Longer | never above 26 A for more than 4 s |
| Average | 25 A rms over 60 s |

- **Total means everything the pack delivers.** The head and nerv's own logic (up to about 4 A) bypass the input breaker and its current sensor, so the limb ports get 51 A at most, less nerv's reading error (about 0.6 A, estimated).
- **If `discharge_limit_A` is missing,** use hart's table with the pack's voltage **at rest**. At 10 C or more: 55 A from 46 V, 48 A at 44 V, 40 A at 42 V, 31 A at 40 V, 23 A at 38 V, 15 A at 36 V. At 0-10 C it's far lower (24 A at 50 V down to 5 A at 36 V). Below 0 C there is no figure: don't walk.
- **Lower limits in this order** (rose): both arms, waist, the lighter leg, the loaded leg last. Never cut a port and never reduce the head's supply. If nogn doesn't say which foot carries weight, assume it's the leg drawing more current.
- **A single leg at low pack voltage** needs about a 35 A cap: at 36 V its peak would be 40 A, above the low end of the port's 39-50 A trip.
- **Hot battery plug:** `U42` next to `J1` reads the board temperature. Lower the current well before 90 C at the contacts; the offset between the two isn't measured.

## Limb messages (nerv to torc)
All *proposed*; agreed in principle with torc 2026-12-22.

| Item | Value |
|---|---|
| Content | regen limit and current share, in one frame per torc |
| Rate | 100 Hz |
| Counted as lost | after 30 ms |
| No message yet | regen zero, current at the default |
| Message lost | regen reduced, current at the default |
| Default current | 10 A divided by the number of motors on the port (3.3 A each with three) |
| Cutting a share | effective at once |
| Raising a share | only after the other motors' cuts have had 30 ms to act, so the sum never goes over |

- **Against the trip:** a limb port opens after at least 0.31 s (0.48 s typical) above about 20 A (18.4 A at the low end). Measuring, sending and acting takes about 40 ms.
- **Messages can't prevent the instant trip** at 39-50 A. Fixed limits in the motors must keep the sum on one port below 38 A. torc proposes 7 A each with three on a port (not confirmed by its firmware).
- **RobStride** has no bus-current message. nerv limits it through the motor's own torque or current limit and counts it at that worst case.

## Arming checks (each start, each with its own reported reason)
1. Pack side no higher than 51.8 V nominal (51.18-52.42 V). Hardware keeps the limb ports off above it; firmware reports why. `U38` does it in hardware by making the arm edge a stop; `HV_BLOCK` tells the firmware.
2. Brake board answers with its square wave, and each channel passes its self-test: current pulse right, and each of its two switches proven to block alone. Leave time between channels to recharge: a 100 us pulse takes about 4.4 V out of 1,000 uF.
3. Each limb diode: with ports off and the brake bus charged, every limb output must read near 0 V (not shorted). With one port on at a time, a brake pulse must draw current through that port (not open).
4. Every RobStride reads back its CAN timeout (task 9b).
5. Every torc reports its fixed bus-current limit and limb position. The sum per port must be 38 A or less. **Gap:** RobStride has no bus-current limit that we know of, so this can't be guaranteed on a mixed port.

**Brake fault while moving:** don't cut the limbs, because moving motors still return energy. Set the regen limit to reduced or zero, tell nogn and slow every joint down under control, sit the robot down, then disarm. Do this at the **first** failed channel, RobStrides first. If the second channel fails during that stop, nothing holds the bus under the RobStrides' 60 V rating. *The exact sequence is still to be agreed with torc firmware and nogn.*

## Gaps: still depend on firmware, or not covered
1. **Regen.** Until the brake board exists, nothing absorbs it: the input diode blocks it from the pack.
2. **Precharge into a short: closed in the schematic, not tested.** `U34` limits each precharge to one pulse of about 50 ms every 10 s, whatever the firmware does. `R10` is now 100 ohm: 25 W into a short, against about 33 W on TE's curve for 50 ms every 10 s.
3. **`Q15` shorted: closed in the schematic, not tested.** `Q38` is a second switch in series with port 5. Finding a shorted one is still firmware (item 4).
4. **Hung MCU: the robot may fall.** This stays true until a bench test on a real motor passes.
   - Planned: a hardware latch holds the ports for about 200 ms through a reset, then opens them. A second reset within a minute opens them too. STOP beats the latch. In the schematic (`U35`, `U36`, `U41`), not simulated; the one-minute lockout's capacitor isn't settled.
   - Target: under 50 ms from the hang to the first damping command. *Proposed* budget: watchdog detects 20 ms, reset and clock start 5 ms, CAN controllers up 10 ms, first command to every motor 10 ms, spare 5 ms.
   - If the test fails, a small second controller must send the damping commands. Board area and a way onto the limb CAN buses are to be reserved for it.
   - After a restart the firmware may only damp. Driving again needs a deliberate arm command.
5. **Brake.** nerv's side (limb diodes, precharge, plugs) is in `nerv.loon`. The brake board isn't designed.

## Wiring rules
- **No second connection to pack minus** (chassis, charger, USB, debugger). If the pack is connected backwards, nerv's ground sits at pack +, and that path has no fuse.
- The brake board's two plugs (`J17`, `J18`) must be in before arming. nerv must refuse otherwise.
- One nerv per max pack. No two max packs in parallel.
- Never connect or disconnect `J15` with 48 V on.

## Bench tests before relying on any of this
One plan, owned by nerv, with lymb, rose and gryp. In this order:
1. **Worn chuk pin** at 8 A for 0.3 s, and 3.8 A steady (gryp). It decides whether two pins per net are enough: with one open, the other carries everything.
2. **CAN timeout** (`0x7028`): which frames reset it, whether the motor stays stopped when frames return, how exact 100 ms is, and whether the setting survives a power cycle.
3. **What the motor does after a timeout,** loaded: torque, bus voltage, time to stop, `damper` at 0 and 1.
4. **Restart in 50 ms** with damping commands only: no torque step.
5. **`limit_spd` (`0x7017`)** in operation control mode, and damping past 7.6 rad/s at several Kd values: torque and bus power.
6. **Unpowered motor on a live CAN bus,** and what voltage its CAN pins take.
7. **Input capacitance** of each motor type.
8. **XT30(2+2)** at 35 A for 0.3 s, repeated. **Reversed battery** at -50 V, current-limited.
9. **E-stop:** press the button and time every port and `VBUS48` down to zero, hot and cold, then again with one part failed at a time (`Q7`, `Q6`, `Q50`, each half of `D80`, `D9`, each contact shorted).
10. **MCU dead for 10 minutes** with ports on.
11. **Dead short on `VBUS48`** with the full 1.0 uH battery lead: `VIN_F` at most 80 V, `Q2`/`Q3` unhurt.
12. **Offset between `U42` and the battery plug's contacts** at 25 A.
