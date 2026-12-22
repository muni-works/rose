# Cables

> **Don't build any of these yet.** Nobody has put a meter on a real connector, and the open points below aren't settled.
> Before the first build, plug real parts together and check every contact from end to end.

The wiring is in the `.loon` files. If a table here disagrees with them, the Loon is right. Contact positions come from [`shared/amass.loon`](../../shared/amass.loon).

## Finding the contacts

Look **into the mouth of the plug on the board, the motor or the pack**, turned so + is on the left. The cable's plug is the mirror of this.

```
XT30(2+2), on nerv J11-J14 and RS00, RS02, RS06, EL05     XT90(2+2), on nerv J1

  +-----------+---------+                                  +-----------------------+
  |  (+)  (-)  \  CAN_L |                                  |        CAN_L           \
  |            /  CAN_H |                                  |  (+)            (-)     |
  +---[key]---+---------+                                  |        CAN_H           /
                                                           +-----------------------+
```

- **XT30(2+2):** the key notch is on the same side as `CAN_H`.
- **XT90(2+2):** the bevelled end is -. On nerv, `CAN_H` is the contact nearer the board. The housing is marked + and -.
- **AS150U:** + is at the end whose narrow face has a moulded +. Where `S1` to `S4` sit is **not known yet**.
- **RS03 and RS04:** with the CAN connector on the left and power on the right, the order is `CAN_H`, `CAN_L`, -, + (manuals, p. 13).

## hart to nerv: [`hart_nerv.loon`](hart_nerv.loon)

AS150U-M at the pack, XT90(2+2)-F (LCSC C3040693) at nerv `J1`. Agreed with hart on 2026-12-22.

| AS150U | goes to | why |
|---|---|---|
| + | XT90 + | |
| - | XT90 - | |
| S1 | XT90 CAN_H | |
| S2 | XT90 CAN_L | |
| S3 | -, inside the AS150U plug | breaks first on unplugging, so hart switches off |
| S4 | -, inside the AS150U plug | ground for hart's isolated CAN |

**Don't use it on nerv A2 or A3.** Their `J1` is wired backwards.

## nerv to a motor

| nerv `J11`-`J14`, XT30(2+2)-F (C19268028) | RS00, RS02, RS06, EL05: XT30(2+2)-F | RS03, RS04: XT30UW-F and GH 1.25 2-way |
|---|---|---|
| + | + | power + |
| - | - | power - |
| CAN_H | CAN_H | CAN_H |
| CAN_L | CAN_L | CAN_L |

Files: [`nerv_motor_22.loon`](nerv_motor_22.loon), [`nerv_motor_rs03_rs04.loon`](nerv_motor_rs03_rs04.loon). RobStride's own RS04 lead uses red +, black -, blue `CAN_H`, brown `CAN_L`. Use the same colours.

**Don't use them on nerv A2 or A3, or on torc A23 to A27.** Their CAN contacts are swapped.

## Open

1. A meter check of each mated pair.
2. The positions of `S1` to `S4` on both halves of the AS150U.
3. Overload protection for the hart lead. Amass rates the XT90(2+2) at 30 A, or 60 A for 1 minute, and hart trips at 60 to 66 A. A steady overload in between isn't covered. Either hart gets a lower limit in hardware or the lead gets a fuse: not decided.
   - Dead short: hart's MOSFETs open first. If they have failed, hart estimates that its 125 A fuse clears (about 38,000 A²s) well before a 10 AWG wire overheats (about 370,000 A²s). There is no such figure for the XT90's contacts.
4. Wire size and length. The hart lead's + and - are **10 AWG** for now, because the estimate above depends on it. Don't go thinner without redoing it. Nothing is chosen for the motor leads, the signal wires or any length.
5. Which ports have several motors in a chain, and where the 120 ohm terminators go.
6. A proper drawing made from the Loon. KiCad's picture of these schematics is too cramped to build from.
