# Heat in the mini's chest

**Decided on 23 December: no blower in the first mini,** its space stays free. nerv limits the chest to 50 C with its own sensor, and the robot rests when it gets there. What follows is the older calculation.

**A closed chest gets too hot. It needs a fan and vents, and the pack must not be used in a closed chest at all.** Nothing here is measured; the sums are rough, +-50 %. Fan, slots and air guide aren't drawn yet.

**Operating limit for the first mini (coordinator, 2026-12-22): a room of up to 30 C.** Between 30 and 35 C only standing, sitting and short walks. How long, and how long the arms stay out, follows the measured motor temperatures. The sums below use 35 C, to have a margin; they don't promise it. The lowest limit of any part counts for the whole robot, the head included.

## Heat going in
| Source | W | From |
|---|---:|---|
| Pack at 10 A, slow walking | 16 | 157 mohm pack resistance |
| nerv board at 10 A | 5 | nerv, calculated (21 W at 30 A and hot) |
| Neck motor, head moving a lot | 4 | gryp |
| Brake board | 3 | **guess.** Retired on 23 December (Cam). Still in the sums below; nerv now counts with 6 instead of 5 W, so walking comes to about 29 instead of 31 |
| **Walking, arms hanging** | **28** | |
| The motors' own electronics: neck, both J1, waist, 0.86 W each | **+3.4** | up to 18 mA at 48 V by the manual (EL05, RS00, RS02), through gryp; planning figure until measured. For the RS06 the same figure is a **guess** |
| **Together** | **31** | |

**The tables down to "Limits" still use 28 W.** With 31 W a closed chest ends at about 87 C instead of 82. The blower table under "Air path" uses 31.

| Both shoulder motors together | RS02 | RS03 |
|---|---:|---:|
| Arms hanging | 0 | 0 |
| Arms straight out, empty | 32 | 7 |
| Arms straight out, 0.35 kg each | 57 | 13 |

Calculated by lymb. Cam has chosen the RS02. Condition: the chest carries its heat away with both arms loaded, or the arms go down in time.

## What it reaches in a 35 C room, after a long time
**Closed chest, or fan dead: about 82 C air just walking.** A closed chest sheds only about 0.6 W per degree, the low end of [`battery/DESIGN.md`](https://github.com/muni-works/rook/blob/mini-look-locked-2026-12-25/battery/DESIGN.md)'s figure for a sealed box. The robot has to notice a dead fan and sit down or be carried off, not carry on.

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
| Pack's cells at the start of a walk | up to 45 C at the hottest cell, if nerv expects at least 5 minutes of walking | coordinator |
| Pack's cells | stop walking and sit at 55 C, cut back from 60 C, no charging above 45 C | hart |
| Pack surface, printed parts, wires, anything a person can touch | **open** | pack: the lower of 60 C and what hart gives |

## Air path, planned
**The blower sucks** (accepted on paper, 2026-12-22). Room air comes in through slots round the neck, at the front and sides only. It passes the neck motor and plate first, then nerv, pack and rails, and leaves low at one side, under the shoulder. The chest then has slightly less pressure than the room, so its warm air doesn't rise into the head's own inlet.

- **A 40 mm fan has no place.** A flat blower of about 51 x 52 x 15 mm fits beside the pack, in a 20 mm slot that also holds the pack's plug.
- **Not confirmed: about 40 to 41 C at the neck in a 35 C room.** That's a rough sum for a bit under 2 CFM, against gryp's limit of 45. gryp asks for at least 2 CFM there, so this blower only just misses or meets it. It stays unconfirmed until there's a maker's sheet and the test in [`../BENCH.md`](../BENCH.md), section 6.
- **One quiet blower is too weak.** The tables above assume 5 CFM; the quiet type gives 2.2 with nothing in the way, so less once it's built in. Air leaving the chest in a 35 C room, as rough sums (first number: the walls shed heat like a closed box; second: they shed nothing):

  | | At 2 CFM | Flow needed to stay at 50 C |
  |---|---:|---:|
  | Walking, arms hanging | 54 to 64 C | 2.8 to 3.9 CFM |
  | 0.35 kg each, 1 minute out, 4 down (suspended), RS02 | 60 to 75 C | 4.2 to 5.3 CFM |
  | Both arms straight out, empty, for long, RS02 | 73 to 94 C | 6.7 to 7.8 CFM |

  In a 30 C room, which is the claim, walking needs 1.8 to 2.9 CFM and the second row 2.8 to 4.0. **Standing is no rest for the chest:** it still takes about 370 W from the pack.

  50 C is the limit for air at the shoulder motors. They sit partway along the path, so they see somewhat less than these numbers. **5 CFM is no longer a must for the first mini;** the operating limit at the top takes its place.
- **Decided for the first mini: two quiet 5 V blowers,** Same Sky CBM-5015BF-035-293 or alike, about 3 CFM together at 32 dB(A) (coordinator, 2026-12-22). All on paper, nothing measured or ordered.
  - **Safe speed is full speed,** also with a cut cable, a shorted signal wire or a silent head. Not checked yet: what the blower does when its control wire is shorted to minus.
  - **Each has its own current limit.** A shorted one must not pull down the 5 V of nerv's processor.
  - **Same mounting and plug as the stronger 5 V pair,** so that one can replace it.
  - **One dead means: sit and cool down.** Rough sums; sitting counts 12 W, with the leg motors off:

    | One blower dead | At the neck, 30 / 35 C room | Leaving the chest walking, 30 C room | Leaving the chest seated, 30 C room |
    |---|---:|---:|---:|
    | no flap, about 1 CFM | 39 / 44 C | 57 to 88 C | 40 to 52 C |
    | light flap on each outlet, 1.7 CFM | 35 / 40 C | 51 to 64 C | 38 to 43 C |

    So the robot may finish its step and then sits, with or without flaps. That's below the 2 CFM gryp asks for at the neck, but the neck's air stays under 45 C.
  - **What nerv does when a blower's speed signal is gone** (proposed, in nerv's firmware text, not programmed):
    - One dead: the other to full speed, arms down, warning, no new walking, finish the step, feet side by side, sit within 1 minute, sooner at a temperature limit. One blower can't carry the chest while standing for long.
    - Both dead: arms down after 5 s, sit 10 s later. While walking, the air at the neck passes 50 C after roughly 1 to 4 minutes in a 35 C room, 2 to 9 in a 30 C room.
  - **Supply: a separate small converter on nerv's next board, only for the panel and the blowers** (coordinator). nerv's 5 V is too small today. One real blower has to be measured first: running, start and blocked current, control wire open and shorted.
  - **Neck plate, rough, with 5.9 W from a moving neck** (gryp: motor 4, its board 0.86, brake board 1) or 1.9 W from a still one. Limit 75 C:

    | Walking | 35 C room, 2 CFM | 35 C room, 3 CFM | 30 C room, 3 CFM |
    |---|---:|---:|---:|
    | head moving | 59 to 81 C | 54 to 70 C | 49 to 65 C |
    | head still | 54 to 72 C | 50 to 63 C | 45 to 58 C |
    | head moving, 0.35 kg in each hand 1 minute out, 4 down | 72 to 107 C | 64 to 90 C | 59 to 85 C |

    So 75 C holds while walking with 3 CFM, but not surely with repeated arm work.
  - **Arm time is limited by the neck's tilt motor too, not only by the arm motors** (gryp's proposal): arms down once it reads 80 C at rest or 85 C while the head moves. It reads roughly 5 C more than the plate when the head is still. To be checked on the bench.
  - **After sitting down because both blowers are dead:** the leg motors are off, so the chest settles at roughly 50 C in a 30 C room and 55 in a 35 C room, not at 87, which is the figure for walking on. Both neck motors go off within a few minutes too: the friction ring holds the nod, and the turn stays put at a small lean (gryp). If there's time, the head goes to the middle and level first, slowly. Power goes off at once if a neck motor is already limp or only holding, a reading is missing, the head's computer is silent or something blocks the way. nerv has been asked.
  - **Flaps, to be tried on the bench:** one thin flexible strip per outlet, fixed at its upper edge, each on its own, so one that sticks doesn't block the other. If they stick or rattle, leave them out.
  - **Outlet 28 cm2 instead of 14** (half of it free) if the shell allows: about 5 % more flow for the quiet pair, 5 to 7 % for the strong one. The rest is limited by the blower itself.

  The options it was chosen from. Flow is with the chest's guessed resistance (20 to 43 Pa at 5 CFM, about half of it from the outlet) and only 5 mm of room in front of the inlet. Noise is for the pair at 1 m, one blower's figure plus 3.

  | Option | Flow at most | Noise at most | Flow at skul's 35 dB(A) | New board |
  |---|---:|---:|---:|---|
  | **Two quiet 5 V, Same Sky CBM-5015BF-035-293-22** (chosen) | 2.8 to 3.2 CFM | 32 | 2.8 to 3.2 | **none,** if nerv has 0.28 A |
  | Two stronger 5 V, -055-391-22 | 4.5 to 5.1 | 42 | 3.2 to 3.6 | larger 5 V supply on nerv |
  | Two 12 V, Sunon MF50151V1 | 5.2 to 6.1 | 43 | 3.5 to 4.2 | yes, 48 to 12 V |
  | Two 24 V in series, Sofasco sDB5015V24H | 3.8 to 4.6 | 41 | 2.8 to 3.4 | none, but **no:** the bus can reach 58 V, 29 each, and they allow 27.6 |
  | One 5 V, -055-391-22 | 2.7 to 2.8 | 39 | 2.2 to 2.3 | larger 5 V supply |

  - All are about 51 x 52 x 15 mm, so a stronger pair can replace a weaker one later in the same place.
  - No 48 V blower of this size was found.
  - Not checked: room for the second one next to the shoulder motor's screws and wires.
- **Noise, agreed with skul: at most 35 dB(A) at 1 m for the pair** whenever the robot should understand someone. All estimated. A stronger pair would run slower at rest.
  - Louder than that only when the chest is really hot, and quieter again while someone speaks. Temperature always wins. **The robot hears badly then.** The quiet pair never gets that loud.
  - The two run at least 10 % apart in speed, and their tones at least 10 % from the head fan's. They change slowly and together. If the head goes silent, both go to a safe speed; if one fails, the other ignores the noise limit.
  - Each has its own speed signal.
- **If a control signal is missing or stuck, high or low, the blower runs at its safe speed; it never stops.** No current from a 48 V blower board may flow through the panel board. **For the 5 V pair it may** (coordinator): through kore's two current limits, 0.28 A at most in normal use, with its return wire in the same cable. A shorted blower or plug or a broken return wire must not disturb the power button, the stop contacts or the panel's lights; audit checks that. nerv sets the safe speed when the head is silent. With a blower dead, the motors' temperature limit takes over.
- Needed from the maker's sheet before choosing a type: start current, highest voltage, what it does when blocked, flow against pressure, blade count, speed control.
- Slots: 5 mm wide at most, with a lip and a coarse filter, and nothing live straight below. Closed at the back, where the head's warm air comes out.

- **temperature ends the walk, not the clock** (hart, by hand, 11 A): about 20 minutes (14 to 30) with a new pack. An aged one walks only about 9 (6 to 15), because its charge runs out first. A warm pack may have to wait one to two hours, so it must be swappable from outside. No opening for that is drawn yet
- an insulated film, stuck down all round, on the rail's side of the gap keeps heat off the pack. No loose metal foil: next to a pack that is a short waiting to happen. Standing for an hour in a 30 C room: rail about 41 to 48 C, air around the pack 33 to 40 C (rough sums)
- **the pack doesn't touch a rail:** the rails are warmer than the pack may get. A gap or insulation there. The blowers' air takes off only a few degrees during a walk: about 0.2 to 0.3 W per degree from the cells to the air, and even perfect contact inside the pack would stay under 0.5 (rough sums)
- it stays off the pack; the outlet doesn't blow on the pack, on a person's hands, or back toward the inlet
- slots small enough to keep fingers and loose screws out, and nothing that drips in from above
- the fan's speed signal plus a temperature sensor show a failed or blocked fan
- speed set by a controller on the panel board; a safe speed if that controller hears nothing or its cable comes off

## Three measurements that would help most
1. **A shoulder motor holding 4.7 N.m,** bolted to a rail-sized plate: input power and plate temperature over time.
2. **Pack resistance,** warm, at 10 A.
3. **A printed chest-sized box with a 30 W heater inside,** closed and then with a fan: air and wall temperature.
