# Before a session: tick all thirteen

**For a session with the mini under its overhead support. One box you can't tick: no session.** Owner of this page: kore. Nothing here has been tried on a robot, because none is built yet.

Print it or copy it, one sheet per session.

**On paper**
- [ ] 1. **Service checks** done, passed and less than 3 months old: list in [`SERVICE_CHECKS.md`](electronics/SERVICE_CHECKS.md). Overdue? That page says how to do them now.
- [ ] 2. **Nothing in parts 1 and 2 of the [hold list](electronics/BEFORE_FIRST_SESSION.md) still blocks this session.** No battery cell in the head with today's nerv.
- [ ] 3. **No board or part on hold is built in:** parts 3 to 6 of the [hold list](electronics/BEFORE_FIRST_SESSION.md).

**Battery unplugged for at least 10 minutes**
- [ ] 4. **`Q1` on nerv measured by hand,** both readings written down below. **Both brake plugs unplugged as well.** First check that `VIN_F`, `VIN` and `VBUS48` are each below 5 V.
  - Meter on diode test, plus on `VIN_F`, minus on `VIN`: **0.3 to 0.7 V.** The other way round, after up to 30 s: **"open" or above 1.5 V.**
  - **Anything else: no session, board out.** Near 0 both ways means shorted, open both ways means broken. Nothing in the robot finds this today, only this box does.
  - Where to put the probes: nerv's `FIRMWARE.md`, "Required before every powered test" ([#50](https://github.com/muni-works/rose/pull/50), not on main yet). The voltages still have to be checked on a good board. Why at all: [`BUS_VOLTAGE.md`](electronics/BUS_VOLTAGE.md).
- [ ] 5. **Hip arms checked for cracks,** if due: after 10 minutes of walking, after 1 hour, then every 5 hours, and after every fall. After a fall or a service also: all metal still joined. Both in [`BENCH.md`](body/BENCH.md), section 8.
- [ ] 6. **Support:** wheels locked, 0.8 m clear all round, winch strap and second strap on, **at most 50 mm of slack,** no strap touches the head. See [`SUPPORT.md`](body/SUPPORT.md).
- [ ] 7. **Floor flat and level** over the whole area where the robot stands or can fall. Lay a 1 m straightedge everywhere: **no edge, rug or cable over 2 mm,** the stop cable neither. Slope at most 1°. The robot can't see an edge that small, and in rose's simulation it tipped over with 5 mm under one heel on a 3° slope. Details: [`SUPPORT.md`](body/SUPPORT.md).
- [ ] 8. **Both brake plugs back in. Stop cable plugged in,** hanging free from the frame. Always before the battery.

**Battery in, motors off**
- [ ] 9. **Panel:** at the start its lights come on and it beeps. **Both blowers move air:** check each one by hand. The robot can't tell from the speed, and if only one of the two is blocked it may never notice.
- [ ] 10. **Separate battery cut-off** pulled once with a small load: the motors lose power. One person stays at it and does nothing else.
- [ ] 11. **Charger check, once a day:** plug the charger in and try to arm. It must refuse (nerv). Unplug it again. **Stop button:** press test passed. Again after every plugging in and after 4 hours.
- [ ] 12. **Room at most 30 °C,** measured. In a warm room the robot may lower its arms and sit down for nothing. **That's annoying, not dangerous.** Let it sit, and treat it as real until someone has read the temperature.
- [ ] 13. **Nobody within 1.5 m of the feet,** in any direction, for as long as the motors are on. That includes the person with the stop button. **Nobody within reach of the head at all,** motors on or off, before, during and after the session, until the neck's finger protection has passed its test (coordinator, [`SIT.md`](body/sit/SIT.md)). Without power the head can fall and squeeze a finger. **Open: how somebody takes the head off or reaches the battery then. audit decides that. Until it's written down here, no session with a head on the robot.**

| Date | Robot | `Q1`, both readings | Minutes walked since the last crack check | At the cut-off | At the stop button |
|---|---|---|---|---|---|
| | | | | | |

**Something goes wrong:** press stop. The robot drops into its support.

**Afterwards:** the robot stays in its support, sitting too. A sitting robot is never left free. **Motors off doesn't make the head safe:** still nobody within its reach (box 13).
