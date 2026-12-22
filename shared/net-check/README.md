# Net check

Every connection arrives on the board. The check takes the nets from the Loon and looks for them on the pads of the KiCad file.

```
vcad export board.loon board.vcad --no-cache
node shared/net-check/nets.ts board.vcad board.kicad_pcb [--read FILE] [--json]
node --test shared/net-check/nets.test.ts
```

Needs Node 22.18 or later. It has no dependencies.

| Line | Meaning |
|---|---|
| Wrong | A pin with a net in the Loon has no pad, no net or another net on the board. Or the board has a net, a part or a double part that the Loon doesn't have |
| Open | A pad without a net, a part without any net, or a net that reaches only one pin, and nobody has written why |
| Reason | The same, with a reason and a name |

Only "reason" counts as a pass. Pins that the symbol itself calls "not connected" and power flags are left out and counted.

**Compare the board with the Loon it was made from.** A board older than its Loon shows every change since as wrong.

Reasons go in a JSON file beside the Loon, passed with `--read`. `ends` is the text the check printed. If the pins change, the reason is void.

```json
{ "U26": { "ends": "without a net: 9 (INT2)", "by": "name", "why": "second interrupt, output, not used" } }
```

**A reason says what the pin does when it's left open.** An unused output is fine. An input needs the sheet's word that it may float, or the pull-up or pull-down inside the chip.

**What it doesn't cover:** whether the net in the Loon is the right one (pin check), and whether the pads are joined by copper (DRC).
