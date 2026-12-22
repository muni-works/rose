# Charge socket for the mini: proposal

2026-12-22, hart. **Paper only: no parts ordered, nobody contacted, nothing in the Loon.** The Coordinator prefers the magnetic socket with its own switch board, "but not at any price". rose and nerv have answered; the Coordinator and Cam decide. Nothing gets drawn before that.

**Recommendation: a magnetic charge socket of its own in the chest (Rosenberger RoPD, 60 V DC, 30 A, 2,500 matings), with its own switch board behind it.** The pack's plug stays the second way, for charging outside the robot. **It has a place on paper** (rose), if Cam picks chest A.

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

   **Each signal is a closed contact that means "no charger",** so a torn wire, a pulled plug or a dead switch board blocks the motors too. After unplugging, a person has to arm the robot again.
5. **Charging:** constant 5 A, the cell's standard (Molicel's public sheet: 1.5 h). Full at 49.8 V. Only below 45 °C, again from 43 °C. After a walk the pack has to cool first.
6. **Fuses:** one at the switch board for the socket's wires, and one at P+ for the wire from there. About 10 A, rated for DC above 60 V. Not picked.
7. **The lead's own end** must be dead when it's lying on the floor. So the charger may only switch on through the signal loop. **We haven't found such a charger;** otherwise a small switch goes into the lead.

## Where

- **Chest front, just below nerv's board, from the middle to 28 mm left, 92 to 120 mm up** (rose): 28 × 28 mm, 30 mm deep, if Cam picks chest A. The pelvis has no room.
- **The switch board has a place on paper** (rose, 2026-12-22, rose#192, ±2 mm): upright just left of the charge socket, 55 × 16 × 8 mm, x 58..66, y 31..47, z 93..148. The size is our guess, nothing is drawn.
- **The charge wires join in the pack's lead,** on the robot's side of the pack plug and not on nerv, so the pack can still be swapped. With their own fuse at that point.
- Not near nerv's or the motors' angle sensors, because of the magnets.

## What can go wrong at the contacts

| | robot's socket, unplugged | contacts mated or the lead's own end |
|---|---|---|
| **Coin** | nothing: the switch is open and blocks both ways | on the lead's end it must not switch the charger on. So the signal loop is an ID resistor inside a narrow range, not a plain wire: a coin is a short and counts as "no robot" |
| **Wet finger** | no voltage | the same: the lead's end is dead until it recognises a robot |
| **Steel dust** | the magnets collect it, but nothing is live | **the real risk:** it can bridge live contacts while mated. Fuse, the charger's current limit, a cap, wiping, and a temperature sensor at the socket. Test with iron powder |

**Does the switch stay off until the charger is recognised? Yes.** For at least 0.5 s all of this has to hold: ID resistor in range, 45 to 51 V, right polarity, motors blocked.

**Pulled off while charging:**
- Normal is 5 A, and the electronics should cut off at about 8 A. The socket's 30 A never flow in our use.
- The sheet forbids unmating live. It doesn't say whether the signal pins open before the power pins. **If they don't, every pull at 5 A makes a small arc** and wears the contacts. To measure.
- At 30 A an arc at 50 V would damage the contacts. Only a fault could get there, and the electronics and the fuse have to stop it first.

**Charger plugged in while the robot is armed** (conditions below): it must not drop. No new walk, the robot sits down, then the motors are blocked, and only then the switch closes. A person has to arm it again after unplugging.

## If the width can't be found: a narrower plug

**LEMO 2B, `EGG.2B.304`** ([sheet](https://www.lemo.com/pdf/EGG.2B.304.KYM.pdf)): 4 contacts, 15 A, 5,000 matings, push-pull, keyed, panel hole M15, IP50. Tested at 3.2 kV DC.
- **It latches, so tripping over the lead pulls on the robot.** It needs a weak link in the lead.
- The sheet gives no working voltage, and no size for the outer nut or the depth. All three have to be asked before choosing it.
- Anderson's Powerpole lasts 10,000 matings with silver contacts and may be plugged live ([page](https://www.andersonpower.com/?p=301)), but we found no panel version.

## Outside the robot

The pack comes out and charges through its own plug and the adapter lead, with the same charger. The pack's own rules apply there too. It needs somebody present and a surface that can't burn.

## Still open

- **nerv** has no hardware input that blocks arming yet, in its circuit or its area figure (its answer, 2026-12-22). Proposal below. nerv knows of no compass or Hall sensor on its board.
- **"Motors blocked"** from nerv: accepted by the Coordinator with conditions, see the section below.
- **The magnets' field at 30 mm** isn't in the sheet. It has to be measured or asked for.
- **What the magnets do to encoders** (distances from rose's drawing, ±10 mm): waist motor at least 75 mm, left shoulder about 130, right about 145. nerv's board is only about 15 mm above the magnets' middle. Bench: socket mated and unmated at 75 mm from a waist motor with its output free, and watch the angle.
- **The switch board** could lie flat on top of the pack, beside its leads (rose); there are about 25 mm. Its heat at 5 A: by hand under 1 W with two FETs of 10 mΩ and a shunt, not designed.
- **rose:** 20 to 40 N on the socket's spot when the lead pulls off.

## Charger plugged in while the motors are armed

**No charging inside the robot until nerv has the two hardware inputs** (Coordinator, 2026-12-22). They're planned on nerv's current board version, not drawn. Until then the pack charges outside the robot.

Coordinator, 2026-12-22: nerv's CAN message "motors blocked" is accepted for this case. The conditions, and how they're met. **Nothing is built, simulated or tested.**

1. **The message.** Missing for 300 ms, out of order or with a wrong checksum: the charge switch stays off or goes off. A restarted nerv has to say it afresh; the pack takes nothing over from before.
2. **nerv sends it only when its own readings say so:** sitting is finished, both stop latches are stopped, and the motor supply reads off. The sit command alone isn't enough.
3. **The pack's second look, without nerv's word.** Any one of these switches the charge off, and it stays off until the plug has been out and in again:

   | the pack measures | for | why |
   |---|---|---|
   | before switching on: more than 3.5 A out, or a change of more than 1 A | any time in the last 2 s | the head may draw 3 A; walking takes about 5 A and more, and it swings |
   | more than 1 A **out** of the pack while charging | 50 ms | the charger's 5 A covers everything except motors |
   | more than 6 A **into** the pack | 20 ms | more than the charger gives, so it's braking energy |

   **What it can't see:** motors that draw a steady current the charger covers, so less than about 5 A altogether. The message and nerv's hardware inputs cover that. The numbers are a first choice; multisim runs them against a walking load, a standing one and the head switching on and off.
4. **The switch before the contacts.** The RoPD sheet says its power pins may only be live while the signal pins are fully in. It doesn't say the signal pins open first. If they do, the switch has to be open within 0.2 ms of the loop breaking (half a millimetre at 1 to 2 m/s), in hardware. If they don't, the contacts take an arc of up to about 0.5 J per pull at 8 A (50 V, about 3 ms, by hand). That pits them, and the sheet doesn't allow it. **To measure on a sample before choosing it;** nobody gets asked.
5. **Magnetic socket only.** It lets go by itself, so walking off with the lead is harmless there. A LEMO latches, so with the fallback **this decision is open again.**
6. **Sitting down with a person next to it.** rose, 2026-12-22, side-view sums without covers: nothing closes on a hand at the socket. 14 to 15 cm stay open to thigh and knee. The socket sinks from 66 to 42 cm. **Two risks remain:** the arms sweep through where the person stands, and the waist can catch a finger in its 18 mm gap. Decided (Coordinator), in this order:
   - Warning, sound and light, then about 2 s wait.
   - Arms down to the sides and waist straight, slowly. The arms stop on resistance.
   - A second, short warning, then the sit, in the 2.8 s that's been simulated.
   - The waist gap gets closed or guarded (rose); moving slowly isn't enough.
   - The lead leaves to the front, never down between the legs.

**Bench:** plug in while armed, once with nerv's message blocked and once with a false one. The charge switch must stay off or go off both times.

**The two inputs, agreed with nerv on paper** (changed 2026-12-22 after audit: a crushed cable could have made both read "no charger"). Two outputs on the switch board, each conducting only while there's **no** charger:

| path | while no charger is there | free on nerv |
|---|---|---|
| A, "loop free" | joins signal A to nerv's 3.3 V | high |
| B, "voltage free" | joins signal B to nerv's GND | low |

- If the two signal wires touch they have the same level, so at least one path blocks. A torn wire blocks too.
- **Four wires, in this order: A, B, 3.3 V, GND.** The GND is nerv's, isolated from the pack's minus. JST GH with 5 pins, one empty: a 4-pin one would fit the stop button's socket.
- **The two outputs sit in separate packages, and each has its own measurement,** with no shared part whose failure would switch both on (audit). audit checks it once it's drawn.
- About 0.3 mA per signal. Still to check on the part: at least 0.3 mA at the end of its life with 0.3 V at most across it, and under 0.02 mA of leakage when hot. nerv's resistor values follow.
- **Self-test:** both signals have to change every time a charger is plugged in, and match the pack's CAN message.
- A robot without a charge socket gets a labelled bridge plug: A to 3.3 V, B to GND.
- The switch board needs a little power from the pack for it, all the time.

**CAN identifier proposed for "motors blocked": 0x378**, nerv to all packs, every 100 ms.

## Iron powder test: it decides between the magnetic socket and the LEMO

Coordinator, 2026-12-22: the magnetic socket comes first, the LEMO 2B is the fallback. **Until this has passed, charging only while a person is around.**

1. Iron powder on both halves, as much as the magnets hold, then mate them. Behind a screen, with a camera on the contacts.
2. 58 V, 5 A, for one full charge (1.5 h). Thermocouples on both power contacts.
3. Unmate and mate ten times with the powder still on, each time with the switch working as designed.
4. Separately: bridge plus and minus at the mated contacts on purpose, first through 10 Ω, then with a wire.

| | pass | fail |
|---|---|---|
| arc or spark at the contacts, steps 2 and 3 | none | any |
| hottest contact | 70 °C at most | above |
| bridged through 10 Ω (5.8 A on top) | the limiter cuts off | the current stays |
| bridged with a wire | limiter or fuse opens, nothing burns or melts | anything else |
| fuse, tested alone without the limiter | opens | doesn't |

One fail is enough for the LEMO.

## Bench, before it goes in

- Pull and plug 100 times at 5 A, and look at the contacts.
- Measure the open socket and the open lead: under 1 V within 1 s.
- Charger reversed, 60 V, a 36 V charger, a broken loop wire: no current, motors stay blocked.
- Bridge the open socket with a wire while the pack is on: no current.

## Sources

[RoPD M4S109](https://mouser.com/datasheet/2/704/M4S109_400B5_Y-2935401.pdf) · [RoPD M5K201](https://products.rosenberger.com/_ocassets/db/M5K201-16C003B5.pdf) · [RoPD range](https://www.rosenberger.com/product/ropd/) · [Neutrik NL4MPXX](https://www.neutrik.com/product/nl4mpxx) · [Neutrik TRUE1](https://www.neutrik.com/product/nac3m-true1-l) · [Neutrik XLR 4](https://neutrik.com/product/nc4md-l-1) · [DuraSwap](https://www.digikey.fr/en/product-highlight/a/amphenol-fci/duraswap-connectors). Higo's sheet couldn't be opened again; its figures are from search results.
