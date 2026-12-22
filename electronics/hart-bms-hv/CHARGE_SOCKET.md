# Charge socket for the mini: proposal

2026-12-22, hart. **Paper only: no parts ordered, nobody contacted, nothing in the Loon.** Needs answers from rose and nerv, then the Coordinator and Cam decide.

**Recommendation: a magnetic charge socket of its own in the chest (Rosenberger RoPD, 60 V DC, 30 A, 2,500 matings), with its own switch board behind it.** The pack's plug stays the second way, for charging outside the robot. **It doesn't fit rose's space yet:** it needs a round 27 mm, and the space is 20 mm wide.

## Why not just the pack's plug

| | Socket of its own | Adapter lead on the pack's plug |
|---|---|---|
| 3 years, once a day | about 1,100 matings; the socket is rated for 2,500 | the plug lasts about 100, so 10 new leads or more |
| What wears | the charge socket only | the pack's half too, and nerv's half every time it goes back in |
| Opening the robot | no | yes, every day |
| Live contacts while handling | none, if the switch board works | pack voltage on the plug, up to 50.4 V |
| Robot can't arm while charging | needs the lock below | always true, the pack is unplugged |
| Someone trips over the lead | it pulls off | it pulls on the pack's plug |
| Cost and work | a socket, a small board, a lead | one lead |

The adapter lead is fine for the bench and for a pack that was taken out. Count its matings and replace it at 100.

## Connectors looked at

| | Rating | Matings | Size | Verdict |
|---|---|---|---|---|
| **RoPD M4S109** (panel half) | 60 V DC, 30 A, plus 4 signal pins (12 V, 3 A) [sheet] | min. 2,500 [sheet] | flange 27 mm round, 18.8 mm deep, 21.8 with pins [sheet] | **recommended** |
| Higo S828B | 50/12/2 A, 60 V [search result] | 3,000 | 29 × 31 mm | too big as well |
| Neutrik XLR, 4 pins | under 50 V, 10 A | over 1,000 | 26 × 31 mm flange | voltage too low for 50.4 V |
| Neutrik speakON | 25 A, only 250 V AC given | over 5,000 | 26 × 31 mm flange, not checked | maker says not for power supplies |
| Neutrik powerCON TRUE1 | 16 A, only 250 V AC given | over 5,000 | not read | **no:** a mains lead would fit the robot |
| Amphenol DuraSwap | 15 to 70 A, 2 power and 6 signal pins | 10,000 | not found | made for swapping packs: look at it for the pack's own plug |

**From the RoPD sheet:**
- **Its power pins may only be live while the signal pins are fully in.** So both sides need a switch, robot and charger.
- It pulls off at 20 N or more. −40 to 65 °C. IP65 open, IP64/67 mated.
- Its magnets have to stay 20 cm away from pacemakers and similar implants. That has to be on the robot and in the manual.
- **Not shown yet:** which cable half fits M4S109 (M5K201 is a candidate, 25 A), whether plus and minus can be swapped by turning it, and whether its contacts are safe to touch.

## How it works

```
charger ── lead ── socket ── fuse ── switch board ── P+ / P− ── pack's own FETs and shunts ── cells
```

1. **The current goes through the pack's protection.** The switch board joins on the pack's output side, so the pack measures the charge, limits it and can stop it. Nothing goes straight to the cells.
2. **No live contacts when unplugged.** The switch is open unless all of this holds: signal loop closed, voltage between 45 and 51 V, right polarity. In hardware, without a processor. It blocks both ways, so pack voltage never reaches the socket.
3. **Wrong polarity or wrong charger:** the switch stays open. It has to survive the pack at +50.4 V on one side and a charger at −50.4 V on the other, so 150 V parts. How high a wrong charger may go still has to be fixed; proposed 60 V.
4. **The robot can't arm while the charger is in.** Two separate signals to nerv, either one blocks the motors in hardware:
   - the plug's signal loop is closed;
   - there is voltage on the socket.

   One alone isn't enough: a broken loop wire looks like "unplugged". After unplugging, a person has to arm the robot again.
5. **Charging:** constant 5 A, the cell's standard (Molicel's public sheet: 1.5 h). Full at 49.8 V. Only below 45 °C, again from 43 °C. After a walk the pack has to cool first.
6. **Fuses:** one at the switch board for the socket's wires, and one at P+ for the wire from there. About 10 A, rated for DC above 60 V. Not picked.
7. **The lead's own end** must be dead when it's lying on the floor. So the charger may only switch on through the signal loop. **We haven't found such a charger;** otherwise a small switch goes into the lead.

## Where

- **Chest front, low, on the robot's left** (rose): 20 × 28 mm, 26 mm deep, if Cam picks chest A.
- **Needed: at least 28 × 28 mm for the socket,** a little more for its panel, and about 30 mm deep with wires. The switch board can sit elsewhere, close by: guess 25 × 35 mm.
- If the chest can't give that, the front of the pelvis. A smaller connector with 60 V, 5 A and 2,500 matings hasn't been found.
- Not near nerv's or the motors' angle sensors, because of the magnets.

## Outside the robot

The pack comes out and charges through its own plug and the adapter lead, with the same charger. The pack's own rules apply there too. It needs somebody present and a surface that can't burn.

## Questions

**rose:** 28 × 28 mm and 30 mm deep, in the chest or the pelvis? 20 to 40 N on that spot when the lead pulls off, sideways too?

**nerv:**
1. Two inputs that block the motors in hardware, each safe when its wire breaks?
2. Is there room for a second pair of wires at P+ and P− in front of your breaker, or do they join at the pack?
3. Which of your sensors mind a magnet 30 to 50 mm away?

## Bench, before it goes in

- Pull and plug 100 times at 5 A, and look at the contacts.
- Measure the open socket and the open lead: under 1 V within 1 s.
- Charger reversed, 60 V, a 36 V charger, a broken loop wire: no current, motors stay blocked.
- Bridge the open socket with a wire while the pack is on: no current.

## Sources

[RoPD M4S109](https://mouser.com/datasheet/2/704/M4S109_400B5_Y-2935401.pdf) · [RoPD M5K201](https://products.rosenberger.com/_ocassets/db/M5K201-16C003B5.pdf) · [RoPD range](https://www.rosenberger.com/product/ropd/) · [Neutrik NL4MPXX](https://www.neutrik.com/product/nl4mpxx) · [Neutrik TRUE1](https://www.neutrik.com/product/nac3m-true1-l) · [Neutrik XLR 4](https://neutrik.com/product/nc4md-l-1) · [DuraSwap](https://www.digikey.fr/en/product-highlight/a/amphenol-fci/duraswap-connectors). Higo's sheet couldn't be opened again; its figures are from search results.
