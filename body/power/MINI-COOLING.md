# Heat in the mini's chest

**A closed chest gets too hot. It needs a fan and vents, and the pack must not be used in a closed chest at all.** Nothing here is measured; the sums are rough, +-50 %. Fan, slots and air guide aren't drawn yet.

Sized for a 35 C room; the claim is 30 C. The lowest limit of any part counts for the whole robot, the head included.

## Heat going in
| Source | W | From |
|---|---:|---|
| Pack at 10 A, slow walking | 16 | 157 mohm pack resistance |
| nerv board at 10 A | 5 | nerv, calculated (21 W at 30 A and hot) |
| Neck motor, head moving a lot | 4 | gryp |
| Brake board | 3 | **guess** |
| **Walking, arms hanging** | **28** | |
| The motors' own electronics: neck, both J1, waist, 0.86 W each | **+3.4** | up to 18 mA at 48 V by the manual (EL05, RS02), through gryp; planning figure until measured |
| **Together** | **31** | |

**The tables down to "Limits" still use 28 W.** With 31 W a closed chest ends at about 87 C instead of 82. The blower table under "Air path" uses 31.

| Both shoulder motors together | RS02 | RS03 |
|---|---:|---:|
| Arms hanging | 0 | 0 |
| Arms straight out, empty | 32 | 7 |
| Arms straight out, 0.35 kg each | 57 | 13 |

Calculated by lymb. Cam hasn't chosen the shoulder motor.

## What it reaches in a 35 C room, after a long time
**Closed chest, or fan dead: about 82 C air just walking.** A closed chest sheds only about 0.6 W per degree, the low end of `../../battery/DESIGN.md`'s figure for a sealed box. The robot has to notice a dead fan and sit down or be carried off, not carry on.

**With 5 CFM really flowing through the chest:**

| | Air leaving | Rails, RS02 | Rails, RS03 |
|---|---:|---:|---:|
| Walking, arms hanging | 43 C | 46 C | 46 C |
| Both arms straight out, empty | 45 to 52 C | 72 C | **52 C** |
| Both arms straight out, 0.35 kg each | 47 to 60 C | **92 C** | **57 C** |

Rail temperatures assume the shoulder, neck and nerv heat spreads evenly over both rails (850 cm2) and air moves along all of it. Close to the motor they get hotter.

**In plain words: RS03 shoulders come out just under 60 C in every case here,** too close to call safe before it's measured. **RS02 shoulders don't:** with 0.35 kg in each hand the rails pass gryp's 75 C if the arms stay out. The plan for the first mini is RS02 with a time limit; Cam decides.

**How long both arms may stay out with RS02 and 0.35 kg: 1 minute,** lymb's limit from the motor's windings. The rails alone would take about 10 minutes to reach 75 C. After that the robot lowers its arms; it doesn't switch them off.

**Suspended until the blower is chosen (coordinator, 2026-12-22):** the rule below assumes 5 CFM, and no blower for that has been found yet.

**In any case, a limit in software:** the time the arms may stay out, and how hard they may hold, follow the measured motor temperature and go down when a motor gets too warm. That also has to work with a dead blower. The arms are lowered, never switched off. Not written yet.

**Again and again: 1 minute out, then 4 minutes down.** By this sum the rails then swing between about 54 and 57 C. With 1 out and 3 down they peak at 59, just under lymb's 60. Up to about 60 % of the time out would still keep gryp's plate at 75 C, but not the shoulder motors. Not checked: whether the windings cool enough in 4 minutes, the pack's own limit, and how much hotter the rail is right at the motor.

## Limits
| Part | Limit | From |
|---|---:|---|
| Neck plate | 75 C | gryp |
| Air at the neck motor | 50 C | maker's manual, through gryp |
| Air at the shoulder motors | 50 C | maker's range, through lymb |
| Rail where an RS02 shoulder bolts on | 60 C | lymb, so an empty arm can stay out |
| Pack surface, printed parts, wires, anything a person can touch | **open** | pack: the lower of 60 C and what hart gives |

## Air path, planned
**The blower sucks** (accepted on paper, 2026-12-22). Room air comes in through slots round the neck, at the front and sides only. It passes the neck motor and plate first, then nerv, pack and rails, and leaves low at one side, under the shoulder. The chest then has slightly less pressure than the room, so its warm air doesn't rise into the head's own inlet.

- **A 40 mm fan has no place.** A flat blower of about 51 x 52 x 15 mm fits beside the pack, in a 20 mm slot that also holds the pack's plug.
- **Not confirmed: about 40 to 41 C at the neck in a 35 C room.** That's a rough sum for a bit under 2 CFM, against gryp's limit of 45. gryp asks for at least 2 CFM there, so this blower only just misses or meets it. It stays unconfirmed until there's a maker's sheet and the test in [`../BENCH.md`](../BENCH.md), section 6.
- **This blower is too weak for carrying.** The tables above assume 5 CFM; the quiet type gives 2.2 with nothing in the way, so less once it's built in. Air leaving the chest in a 35 C room, as rough sums (first number: the walls shed heat like a closed box; second: they shed nothing):

  | | At 2 CFM | Flow needed to stay at 50 C |
  |---|---:|---:|
  | Walking, arms hanging | 54 to 64 C | 2.8 to 3.9 CFM |
  | 0.35 kg each, 1 minute out, 4 down (suspended), RS02 | 60 to 75 C | 4.2 to 5.3 CFM |
  | Both arms straight out, empty, for long, RS02 | 73 to 94 C | 6.7 to 7.8 CFM |

  In a 30 C room, which is the claim, walking needs 1.8 to 2.9 CFM and the second row 2.8 to 4.0. **Standing is no rest for the chest:** it still takes about 370 W from the pack.

  50 C is the limit for air at the shoulder motors. They sit partway along the path, so they see somewhat less than these numbers. **So the plan stays at 5 CFM, and the blower's type is open again.**
- **Not decided: which blower.** Options for the coordinator, all on paper, nothing measured or ordered. Flow is with the chest's guessed resistance (20 to 43 Pa at 5 CFM, about half of it from the outlet) and only 5 mm of room in front of the inlet. Noise is for the pair at 1 m, one blower's figure plus 3.

  | Option | Flow at most | Noise at most | Flow at skul's 35 dB(A) | New board |
  |---|---:|---:|---:|---|
  | **Two quiet 5 V, Same Sky CBM-5015BF-035-293-22** (suggested first) | 2.8 to 3.2 CFM | 32 | 2.8 to 3.2 | **none,** if nerv has 0.28 A |
  | Two stronger 5 V, -055-391-22 | 4.5 to 5.1 | 42 | 3.2 to 3.6 | larger 5 V supply on nerv |
  | Two 12 V, Sunon MF50151V1 | 5.2 to 6.1 | 43 | 3.5 to 4.2 | yes, 48 to 12 V |
  | Two 24 V in series, Sofasco sDB5015V24H | 3.8 to 4.6 | 41 | 2.8 to 3.4 | none, but **no:** the bus can reach 58 V, 29 each, and they allow 27.6 |
  | One 5 V, -055-391-22 | 2.7 to 2.8 | 39 | 2.2 to 2.3 | larger 5 V supply |

  - All are about 51 x 52 x 15 mm, so a stronger pair can replace a weaker one later in the same place.
  - No 48 V blower of this size was found.
  - **With one dead, air runs back through it.** The quiet pair then gives only about 1 CFM, or 1.7 with a light flap on each outlet.
  - Not checked: room for the second one next to the shoulder motor's screws and wires.
- **Noise, agreed with skul: at most 35 dB(A) at 1 m for the pair** whenever the robot should understand someone. All estimated. A stronger pair would run slower at rest.
  - Louder than that only when the chest is really hot, and quieter again while someone speaks. Temperature always wins. **The robot hears badly then.** The quiet pair never gets that loud.
  - The two run at least 10 % apart in speed, and their tones at least 10 % from the head fan's. They change slowly and together. If the head goes silent, both go to a safe speed; if one fails, the other ignores the noise limit.
  - Each has its own speed signal and a light flap.
- **If a control signal is missing or stuck, high or low, the blower runs at its safe speed; it never stops.** No blower current should flow through the panel board (coordinator). **The quiet 5 V pair doesn't meet that yet:** kore's plan feeds it through the panel. Either that's accepted for 5 V, or its two current limits go somewhere else. nerv sets the safe speed when the head is silent. With a blower dead, the motors' temperature limit takes over.
- Needed from the maker's sheet before choosing a type: start current, highest voltage, what it does when blocked, flow against pressure, blade count, speed control.
- Slots: 5 mm wide at most, with a lip and a coarse filter, and nothing live straight below. Closed at the back, where the head's warm air comes out.

- it stays off the pack; the outlet doesn't blow on the pack, on a person's hands, or back toward the inlet
- slots small enough to keep fingers and loose screws out, and nothing that drips in from above
- the fan's speed signal plus a temperature sensor show a failed or blocked fan
- speed set by a controller on the panel board; a safe speed if that controller hears nothing or its cable comes off

## Three measurements that would help most
1. **A shoulder motor holding 4.7 N.m,** bolted to a rail-sized plate: input power and plate temperature over time.
2. **Pack resistance,** warm, at 10 A.
3. **A printed chest-sized box with a 30 W heater inside,** closed and then with a fan: air and wall temperature.
