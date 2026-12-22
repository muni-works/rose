# Mini cooling bench test

Nothing is ordered. The shell print waits for the check of the exported shell, and for Cam's choice of openings.

## Measure, in this order

1. **Air drawn back in.** Probes in the room air, at the intake and at the outlet. Share drawn back = (intake - room) / (outlet - room). Repeat with smoke, and with a wall 50 mm behind the head.
2. Fan speed needed for 33 W, and for 26 W, with clean foam and with a quarter of the foam taped over.
3. Outlet air temperature at the head board's top corner (design limit 55 C) and shell temperature.
4. Fan stopped at full heat: time until the shell reaches 48 C, and the temperature at the board's top corner at that moment. This sets nogn's 57 and 60 C limits.
5. Noise at 1 m, if a sound meter is at hand. Also record with the crown microphones in place: head fan alone, chest blower alone, both together, each with someone speaking 2 m away. Aim: speech 15 dB louder than the noise, 10 at the least (estimate, no agreed limit).
6. **Fan start at low voltage.** Raise the voltage slowly from 0 with the fan still, and note where it starts. Ten tries each, at room temperature and after an hour in 60 C air, upright and flat, for the mini and the pro fan. An aged fan can't be tested, so the lowest voltage in use is at least 1.5 V above the worst start of a hot, new fan. 4.5 V is only a distributor's range, not a proven start.
7. **Blocked fan.** Hold the fan still for two minutes and record the speed signal, then let go. Note whether it retries, how often, and whether a retry gives pulses. nogn's stopped-fan timer has to handle that.
8. **Soft fan ring.** One hour at 60 C with the fan running. It must not droop, swell or come near the blades.
9. **Yaw motor.** One RS00 in the mini shell, powered: housing temperature after an hour standing still, holding 0.5 N m and turning slowly, and the temperature of a dummy cell 1.5 mm beside it. Same with an EL05 if that becomes the turn motor, with its cage on, plus the air beside it with the fan running and for 15 minutes after the fan stops.
   Also measure the housing on the side facing the battery legs, standing still and in slow motion, first with the printed spine, then with a metal plate.
10. **Heatsink 3.5 mm off the fan's centre.** Repeat item 2 with the heatsink centred and shifted.
11. **Knock on the chin.** Printed shell and base in the final material and print direction, screwed together, with 1.4 kg in total, held at the neck. A 0.5 kg steel ball (about 50 mm) swings on a string against the lowest front edge, from 100, 200 and 400 mm of height: 0.5, 1 and 2 J. Three hits each, at room temperature and again still warm, straight after an hour at 60 C, because warm plastic is weaker. The warm base must take 1 J. Why: a 1.4 kg head walked into a door frame at 1 m/s brings 0.7 J, so 1 J covers that and 2 J is about three times as much. Pass: no crack at 1 J. At 2 J cracks are allowed, but nothing may come off, and the base stays held.

12. **Battery leads.** Pull each soldered lead bundle at its clip with 20 N for a minute. The joints on the board must not move.

13. **Test piece for the base's layers.** Final material and print direction: pull a printed bar across its layers and bend one like the rear bars, at room temperature and at 60 C. The base needs up to 9.1 MPa across the layers with any one screw missing and 50 N upwards (calculated, goal 10). Also press a loose post against a printed half: a small spot there reaches 46 MPa in all directions together. Nobody relies on the base before that.
14. **Air steps.** Room at 30 and 35 C, full power: the head has to slow down before nogn's cut fires. Log the air at the fan and the software's reaction time, 5 s at most.

15. **Air through the real foam.** Flow and fan speed with the foam on its ridges: clean, with half its area taped over, and with household dust vacuumed into it. Note at which point the air at the fan gets 2 C warmer.

## Parts

Prices seen on 22 December 2026, before shipping. "Guess" means no price was looked up.

| Part | For | Price |
| --- | --- | --- |
| Mini shell and base, ASA, about 170 cm3 | the head | about $6 of filament (guess) |
| Sunon MF50101V1-1000U-G99, 12 V | the real fan | about $4 (guess; the 5 V version is $3.83 at TME) |
| 5 aluminium-cased resistors, 10 ohm 25 W | heat | $15.19, Walmart |
| Heatsink 40 x 57 mm, 2 mm base, 4 mm fins | the real heatsink, cut to size | about $15 (guess) |
| 30 ppi filter foam, 1/4 inch, half sheet | dust filter | $6.99, The Foam Factory |
| Small adjustable converter | fan voltage | about $5 (guess) |
| Incense or smoke pen | item 1 | about $5 (guess) |
| 4-channel thermometer with logging and 4 probes | temperatures | $144.87, Gain Express on eBay |
| Bench supply 30 V 5 A | heat | $52.99, Wanptek on eBay |

About $57 without the thermometer and supply, about $255 with both.

Heat at 12.2 V: one resistor on the heatsink gives 15 W. Two pairs in series on a dummy board give 7.5 W each. 30 W in total at 2.5 A. Raise to 12.9 V for 33 W.
