# Battery swap: how the head switches itself off

**This is for service. Moving a running head from robot to robot is something else (Cam, 2026-12-22), see [PEDESTAL.md](PEDESTAL.md).**

**A plan. No software exists, nothing is tested.** Whoever writes the head's software builds from this page. Until then the pack's own button is the way (coordinator, 2026-12-22).

**The idea:** everything is dead before anyone lifts the head. The neck's 48 V goes off first, then the computer, then the pack. Order from hart and nerv, 2026-12-22.

## Steps

| | Step | Who | Goes on when | Limit | If it fails |
|---|---|---|---|---|---|
| 1 | Robot sits on its support | person, nerv | nerv reports **both**: "motors off" and "a person confirmed the support". "Sit finished" isn't enough, the crouch still needs power | none | swap isn't offered |
| 2 | "Battery swap" is chosen, on the head or in the app | person | | | |
| 3 | Is the pack really on? Fresh data, output on, no stop active | head | yes | 1 s | **no:** go to "Pack isn't on" below |
| 4 | Charging off, then ask nerv to switch the neck's 48 V off | head, nerv | nerv reports "neck below 10 V" | 5 s | cancel and tell the person. nerv switches 48 V back on only when a person asks: if it doesn't fall, a switch may be shorted |
| 5 | Close all programs, save, mark a clean shutdown on disk | head | done | 60 s | end them by force, go on. The low-battery shutdown rule keeps running the whole time (hart) |
| 6 | Send "battery swap" to the pack until its data says "accepted" | head | state bit 2 is set | 3 s | no switch-off by command: tell the person, then power down anyway. The pack stays on |
| 7 | Power down | head | computer off | **20 s**, to be measured | the pack switches off 30 s after "accepted" in any case |
| 8 | The head draws under 100 mA for 1 s, the pack switches off | pack | head is dark | | see below |
| 9 | Switch the robot off, wait **10 s**, lift the head | person | | | |
| 10 | Inside lifted out: tap the pack's button, all four lights blink slowly together | person | that is the proof that the pack is off | | **no blinking: the pack is still on.** Hold its button |

- The lights in step 10 are planned at hart, not built.
- **A head that lights up again by itself means the pack is not off.** If the pack can't switch off within its 30 s, its output comes back and the head may start again (hart). Only then can it say so.
- **The battery plug counts as live even then.**
- **The 48 V then stays off,** also if nerv's processor restarts, until a person starts it or the robot is switched off and on (nerv). nerv has no sensor for the support, so step 1 rests on the person.
- nerv gives no restart pulse during a swap, and doesn't report "head doesn't start". The head's heartbeat stops in step 7. **Expected on nerv's side:** port 6 goes off with the head, and after 60 s nerv's timer sets the robot's STOP. The motors are off already.
- **Don't touch the neck contacts while the head is on.** One shorted part (`Q3`) would put 11 to 12 V from the pack on them. "Neck below 10 V" never comes then, so step 4 stops the swap.

## Pack isn't on

No fresh data, output off, or a stop is active: the head can't run without the neck, so the 48 V must stay until the computer is down.

1. Close programs and power down first. **No message to the pack.**
2. Tell the person before the screen goes dark: "The battery isn't on. Switch the robot off now, then lift the head."

## Messages

| From, to | What | Details |
|---|---|---|
| head to nerv | "battery swap wanted" | bit 3 in the pack message (`HEAD_POWER.md`) |
| nerv to head | `0x011` (provisional), every 100 ms, 8 bytes | byte 0: bit 0 sit finished, 1 motors off, 2 support confirmed, 3 neck below 10 V, 4 port 5 held off for a swap, 5 neck didn't fall within 5 s. Bytes 1-2 port 5 power in 0.1 W, 3-4 voltage in 10 mV, then version, sequence, checksum. nerv counts 50 ms per µF plus 0.1 s, the head has 19.5 µF at most, so about 1.1 s. nerv calls it a fault after 5 s (was 3): with the new checks the voltage can take up to 3.5 s if the converter is off |
| head to pack | `0x5C`, `0x01`, counter, CRC-8 over the first three | 9600 baud, 5 to 30 ms after the end of the pack's frame, once per frame, counter goes up each time. The pack acts on **two** matching messages within 1 s (hart) |
| head to pack | the same with `0x00` | cancels |
| pack to head | state bit 2, "accepted" | byte 26 of the 29-byte frame, every 100 ms |

- **"Battery swap" goes out only after the programs are closed.** The pack's 30 s then cover the power-down alone. A hung computer that keeps sending can't stretch them.
- Send path: `UART0_TXD`, module pin 99, through `D48`. It can only pull the line low. The head hears its own bytes and drops them.

## No wake pulse after "accepted"

Otherwise the head would wake the pack it has just switched off.

- **Set** when the pack has accepted. Stored on disk, so a restart of the computer or of a chip doesn't lose it.
- **While it is set:** no wake try, no charging.
- **Ends** when the neck's 48 V comes back after having been away. In this sequence it's already away when the pack accepts, and that counts. So a new pack gets woken as usual.
- If the 48 V is on by mistake when the block is set, it has to go away once first.
- With the computer off nothing can send a wake pulse anyway: `CHG_FULL` and the wake path need edges from the module. **Not proven yet,** bench row 68.

## What the person sees

| When | Text |
|---|---|
| step 1 not met | "Put the robot on its support and confirm it." |
| step 4 failed | "The neck power didn't go off. Don't lift the head." |
| steps 5 to 7 | "Switching off. Wait until the head is dark." |
| step 6 failed | "The battery didn't answer. It's still on. Use its button before you unplug it." |
| the pack lets go after 30 s, still on (rose#159) | "The battery couldn't switch off. It's still on. Try again." Shown after the head has started again by itself |

## Open

- How long the computer takes to power down (bench row 69). Near 20 s, hart asks for more than 30 s.
- Which screen or app offers the choice, and what shows a text while the computer goes down.
