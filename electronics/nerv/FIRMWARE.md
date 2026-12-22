# nerv firmware interface

What the firmware must do, the limits, and what the hardware does if the firmware is dead or wrong. **No nerv firmware exists yet (2026-12-22).** Values marked *proposed* have no bench data behind them. Net names are from `nerv.loon`.

**Rule:** nothing safety-critical may depend on firmware alone. The places where that isn't true yet are listed under "Gaps".

## Must do

| # | Task | How | Limit |
|---|---|---|---|
| 1 | Stay stopped at power-up | The STOP latch (`U4`) powers up stopped. Pulse `STOP_PRE` low only on a deliberate arm command | Never hold `STOP_PRE` low |
| 2 | Precharge the bus | `HS_INP_G` high, wait for VBUS48 (INA228) to come within 2 V of the pack, then `HS_INP` high | Give up after 100 ms and wait 10 s (*proposed*). `R10` takes about 49 W into a shorted bus |
| 3 | Enable ports one at a time | `P1_ENM`-`P4_ENM`, watching `PORT_FLT` | At least 20 ms apart (*proposed*) |
| 4 | Check port 5 is off before each enable | `P5_VS` must read near 0 V. If not, `Q15` has failed: latch a fault, don't enable | Every enable |
| 5 | Enable port 5 only when seated | `SEAT_OK` high, and `SEAT1_F` and `SEAT2_F` in range | 0.95-1.35 V and 1.50-1.90 V for 100 ms. Off at once if either leaves |
| 6 | Warn before cutting the bus | Tell the motion controller, let it put the robot down, then raise `BUS_CUT` | Skip the wait only for a short or an E-stop |
| 7 | Budget the current | Keep the port total within the input limit and within hart's `discharge_limit_A` (CAN `0x300+n`, every 20 ms) | 30 A input, 10 A per limb port, 3 A neck. Message stale over 100 ms: ramp down (*proposed*) |
| 7a | Pack overload (max pack) | On hart's CAN warning, cut the load below 64 A | The pack opens after 10 s above 66 A (64-68 A). The warning comes within about 1.5 s, which leaves about 8 s |
| 8 | Low pack | Sit the robot down and open the ports at hart's 36 V cutoff | hart's firmware will open the pack at 36 V (not written yet), with its 30.4 V hardware trip behind it. This only makes it orderly |
| 9 | Relay regen limits | Pass the lowest `charge_limit_A` and `regen_ending` to torc with a freshness counter | torc clamps regen to 0 after 100 ms without one. If nerv ever lets current back into the pack: obey `charge_limit_A` within 100 ms, and treat a missing or stale frame as 0 A |
| 10 | CAN interrupts | Set the MCP2518FD INT pins to open-drain (IOCON): three share `CANX_INT` | At boot |
| 11 | Current sense | INA228: `ADCRANGE` 0, `SHUNT_CAL` 2097 | See `VALUES.md` |

## If the firmware is dead or wrong

| Function | Hardware behaviour | Firmware needed? |
|---|---|---|
| Blank or reset MCU | Hot-swap inputs, all port enables, `NECK_EN` and `BUS_CUT` have pull-downs: bus and ports off | No |
| Port short | Off within about 1.6 us of crossing 25-32 A (TPS48111) | No |
| Port overload | Off after about 0.22 s above about 20 A. Retries after about 340 s | No |
| Input overload | Off after about 0.48 s above about 32 A, instantly at about 80 A | No |
| E-stop | The latch cuts the hot-swap and all five ports. A stuck `STOP_PRE` can't override it | No |
| Low voltage | Hot-swap off at 26.4-28.2 V, logic off at 26.0-28.8 V. hart's 30.4 V trip is hardware too; its 36 V cutoff is firmware that isn't written yet | No |
| Head not seated | `U33` holds port 5 off whatever the MCU asks | No |
| MCU hangs with ports on | **Ports stay on.** Motor controllers must stop on their own command timeout | Yes, see gaps |

## Gaps: still depend on firmware, or not covered
1. **Regen.** Nothing on nerv absorbs it and the input diode blocks it from the pack. A hardware brake is being designed.
2. **Precharge into a short.** A firmware fault that holds `HS_INP_G` on keeps about 49 W in `R10`, which is a 2 W part. The breaker doesn't see it, because 1 A is far below its trip. Needs a hardware time limit.
3. **`Q15` shorted.** Port 5 can't turn off by itself, and finding that is firmware (item 4).
4. **Hung MCU.** Nothing on nerv drops the ports if the firmware stops. The STM32's own watchdog must be on from the first instruction; its reset turns everything off.

## Wiring rules
- **No second connection to pack minus** (chassis, charger, USB, debugger). If the pack is connected backwards, nerv's ground sits at pack +, and that path has no fuse.
- One nerv per max pack. No two max packs in parallel.
- Never connect or disconnect `J15` with 48 V on.
