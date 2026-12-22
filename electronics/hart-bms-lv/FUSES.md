# The two fuses in the head pack: `F1` and `F5`

For the Coordinator's decision, 2026-12-22. By hand and from data sheets; **nothing is measured, simulated, drawn or ordered.**

`F1` is the plain fuse, `F5` the protection fuse with a heater that cuts the pack off for good on overcharge.

**Recommendation: `F1` = Littelfuse 0456020.ER (20 A) and a 30 A protection fuse as `F5`, for both head packs.** `F1` is backed by its data sheet. The 30 A `F5` isn't yet: no sheet for one could be read, so it has to pass the table under "Way 1" first.

## What's wrong today

- **`F1`: the part number 0456010 doesn't exist.** The series runs from 20 to 40 A. The parts list has 0453010, which breaks only 300 A at 32 V DC.
- **`F5` (SFH-1212A) is too small.** It carries 12 A at 40 °C and 10 A at 60 °C (Sony, 2004), and the pack may give just under 10 A without a trip.
- **The worst short is higher than 338 A.** That sum used the old FETs. With today's (0.7 mΩ each) it's 400 A.

| dead short at the output, new warm P50B cells, 12.6 V | total | current | times 1.5 |
|---|---|---|---|
| old sum, FETs 7.2 mΩ | 37.3 mΩ | 338 A | 507 A |
| today's parts, FETs 1.4 mΩ | 31.5 mΩ | 400 A | 600 A |
| `F1` 2.3 mΩ and `F5` 1.3 mΩ (way 1) | 26.5 mΩ | **475 A** | **713 A** |
| the same, nothing counted for the FETs | 25.1 mΩ | 502 A | 753 A |

## Real currents

"Mini" means two packs: the mini robot's **head pack** (3 × 18650) and kywy's **body pack** (2S), which is parked. The 20 A belongs to the parked one.

| pack | average | 10 s | peak | basis |
|---|---|---|---|---|
| mini's head, 3 × P28A | up to 4.3 A; 5.2 A nearly empty (47 W at 9.0 V) | the same | under 10 A for 1 s, 20 A for 0.1 s, 40 A for 30 µs: the AFE's trips | skul's worst case; trips from the firmware |
| full's head, 3 × P50B | the same board, so the same. If the 40 W mode ever runs from the pack: 66.5 W, 7.4 A nearly empty | the same | the same | estimate |
| kywy's body, 2S, parked | 4.2 A walking, design 10 A | not known | 20 A for 1 s if the firmware limits torque; 38 A without | guesses in `kywy/LOW-VOLTAGE.md` |
| pro and max body | – | – | – | HV has no `F5`; its `F1` is a separate choice |

Charging puts 2 A the other way through both fuses.

**At 60 °C on the board:**

| part | carries | head at 5.2 A | at 7.4 A | at 10 A, the trip |
|---|---|---|---|---|
| `F5` today, 12 A | 10 A | 52 % | 74 % | **100 %** |
| 0456020.ER | 13.9 A (20 A, less 7 % for heat, less the usual 25 %) | 37 % | 53 % | 72 % |

Plugging in costs about 0.05 A²s against the 18 A²s that melt the 0456020, so it doesn't wear.

## `F1`: Littelfuse 0456020.ER

- **Breaks 1,000 A at 32 V DC** (sheet of 2019-11-22): 2.1 times 475 A, 2.0 times 502 A. 500 A at 72 V DC. Enough for the charge side's 20 V too.
- 2.30 mΩ, −55 to 125 °C.
- No smaller fuse found that breaks 713 A at DC. The Autofuse named earlier (317 series, 15 A) is slower, and its sheet hasn't been read.

**With today's 12 A `F5`, `F1` doesn't reliably open first.** Average curves, both at 25 °C:

| short | `F1` 20 A | `F5` 12 A | `F5` / `F1` | both may be off by |
|---|---|---|---|---|
| 45 A | 1.5 s | 1.3 s | 0.9 | – |
| **50 A** | 0.36 s | 0.87 s | 2.4 | **5 % each** |
| 60 A | 0.07 s | 0.43 s | 6 | 16 % |
| 100 A | 5.5 ms | 57 ms | 10 | 28 % |
| 150 A | 0.8 ms | 8.8 ms | 11 | 44 % |
| 400 A | 18 A²s | about 200 A²s | 11 | over 60 % |

5 % isn't enough: a cold `F1` alone carries about 8 % more, and a hot `F5` opens in half the time (24 A: 21 s at 25 °C, 10.5 s at 80 °C). The sheets give only average and typical values, no limits. Above 150 A both columns are extended at constant energy. So **the rule fails from 50 to about 80 A**, and any 12 A part fails it.

## Way 1: a stronger `F5`, 30 A (recommended)

Candidates: Dexerials SFK-1230 (30 A, 9.5 × 5.0 × 2.0 mm, about 1.3 mΩ, from a search extract of the sheet dated 2025-10-08) or Littelfuse ITV9550L1230. **Neither sheet has been read.** Breaking current, heater voltage and curve are missing. The part has to show:

| what | needed |
|---|---|
| current at 60 °C on the board | 14 A or more |
| breaking current | 50 A or more at 13 V DC |
| heater | works from 9.0 to 12.9 V, all three cells |
| time to open at 50 / 60 / 80 / 100 / 200 A | longer than 27 / 4 / 0.11 / 0.03 / 0.0009 s (`F1`'s time at 70 % of the current: 30 % for cold, heat and spread together) |
| energy to open above 200 A | more than 37 A²s |

**For safety:** keeps the last barrier, which works without firmware even if both FETs have failed shut, and never comes near its limit.

**The price:**
- **Nothing opens below about 28 A** if both FETs have failed shut. The 0456020 takes about 5 minutes at 30 A and over 15 minutes at 28 A. Today's `F5` opens 24 A in 25 s. So board, plug and leads must carry 28 A for that long, not 15 A as now.
- A very cold pack (−20 °C, P28A) gives only 22 to 32 A into a short. The cells then heat up, the current rises, and `F1` opens late. That's three things at once: both FETs failed, a short, deep cold.
- About 50 mm² of board instead of 12.

## Way 2: two 12 A fuses side by side

- Resistance runs from 2 to 4 mΩ, so one may carry two thirds: 6.7 of 10 A, against 10 A at 60 °C. Passes.
- `F1` then opens first with room to spare: at 50 A the busier one takes about 4.7 s, `F1` 0.36 s.
- **Both heaters must fire.** If one doesn't, the pack stays connected and keeps charging. The heaters need up to 60 W together. No sheet covers two in parallel.
- **For safety:** a weaker last barrier, with one more part that has to work. The SFH may also be out of production. Not recommended.

## Way 3: no `F5`

`U2` (overcharge, own chip) would open the second charge switch instead, which is planned anyway.

- **For safety:** still two barriers, but both are FETs. One surge can short both, and then only the charger chip's own 12.45 V limit is left. It isn't permanent, and it needs a self-test at every start to notice a shorted switch.
- Saves the space, the heater circuit and the search for a part. Only if no 30 A part passes.

## One pair or two?

- **Both head packs: the same pair.** Same board, same load.
- **kywy's body pack: decide when it's un-parked.** `F5` needs the 2-cell heater version there. The 0456020 fits its 10 A design figure, not the 38 A peak.

## Firing `F5` above 50 A

- **The firmware can't fire it today.** It never sends the command (0x001D), and the AFE's setting "blow the fuse on permanent failure" is off and read back every 10 s. It stays that way.
- **If it's ever wanted, the rule is:** open both FETs first. Fire only after the measured current has stayed under 40 A for 100 ms. Above that, or if the current can't be read: don't fire, keep the FETs off, report the fault. `F1` breaks anything larger. Never through the AFE's own automatic, because that doesn't look at the current.
- **`U2` fires in hardware** and doesn't look at the current either. It needs a cell above 4.30 V for 4 s. `F1` opens within 0.4 s above 50 A, and a shorted cell sags far below 4.30 V. So the two can't meet, except with a wrong cell reading at the same moment.

## Still open

- Sheets for Cam's list: Dexerials SFK series, Littelfuse ITV9550 (30 A), Littelfuse 451/453, and the current SFH and ITV4030 ones.
- multisim: the 475 A with a fresh, warm P50B pack, then `F1` against `F5`: −20, 25 and 60 °C, new and aged, every current above 50 A.
- Bench: a few of each fuse at 50, 60 and 80 A, cold and hot. The sheets give no limits, so only that shows the spread.
- `U2`'s output voltage at 13 V supply; its sheet gives it at 18 V only.
- Copper for 28 A, and a land record for the new `F1` by someone who didn't draw it.
