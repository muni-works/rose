# Before a session: tick all thirteen

**For a session with the mini under its overhead support. One box you can't tick: no session.** Owner of this page: kore. Nothing here has been tried on a robot, because none is built yet.

Print it or copy it, one sheet per session.

**On paper**
- [ ] 1. **Service checks** done, passed and less than 3 months old: list in [`SERVICE_CHECKS.md`](electronics/SERVICE_CHECKS.md). Overdue? That page says how to do them now.
- [ ] 2. **Nothing in parts 1 and 2 of the [hold list](electronics/BEFORE_FIRST_SESSION.md) still blocks this session.** No battery cell in the head with today's nerv.
- [ ] 3. **No board or part on hold is built in:** parts 3 to 6 of the [hold list](electronics/BEFORE_FIRST_SESSION.md).

**Battery unplugged for at least 10 minutes** (with a head on, only with block and brace, see below)
- [ ] 4. **`Q1` on nerv measured by hand,** both readings written down below. **Both brake plugs unplugged as well.** First check that `VIN_F`, `VIN` and `VBUS48` are each below 5 V.
  - Meter on diode test, plus on `VIN_F`, minus on `VIN`: **0.3 to 0.7 V.** The other way round, after up to 30 s: **"open" or above 1.5 V.**
  - **Anything else: no session, board out.** Near 0 both ways means shorted, open both ways means broken. Nothing in the robot finds this today, only this box does.
  - Where to put the probes: nerv's `FIRMWARE.md`, "Required before every powered test" ([#50](https://github.com/muni-works/rose/pull/50), not on main yet). The voltages still have to be checked on a good board. Why at all: [`BUS_VOLTAGE.md`](electronics/BUS_VOLTAGE.md).
  - **Before the first power-on, and after any fall or pulled plug: also the four motor ports,** all motor plugs and the computer's plug out. Two readings per port, each **"open" or above 1.5 V.** A dead second transistor shows no other sign. Steps and probe points: "Meter check of the port transistors" in nerv's [`STATUS.md`](electronics/nerv/STATUS.md).
- [ ] 5. **Hip arms checked for cracks,** if due: after 10 minutes of walking, after 1 hour, then every 5 hours, and after every fall. After a fall or a service also: all metal still joined. Both in [`BENCH.md`](body/BENCH.md), section 8.
- [ ] 6. **Support:** wheels locked, 0.8 m clear all round, winch strap and second strap on, no strap touches the head. **Slack, measured in the pose the robot is held in: at most 50 mm for standing and walking. In a held squat none, the load cell shows a pull, knees bent at most 80°.** See [`SUPPORT.md`](body/SUPPORT.md). **One exception:** squat tests that have their own written procedure, with a dummy head, may have more slack while the robot moves. Never for walking or holding a pose. The second strap is 0.3 m longer and doesn't count as slack.
- [ ] 7. **Floor flat and level** over the whole area where the robot stands or can fall. Lay a 1 m straightedge everywhere: **no edge, rug or cable over 2 mm,** the stop cable neither. Slope at most 1°. The robot can't see an edge that small, and in rose's simulation it tipped over with 5 mm under one heel on a 3° slope. Details: [`SUPPORT.md`](body/SUPPORT.md).
- [ ] 8. **Both brake plugs back in. Stop cable plugged in,** hanging free from the frame. Always before the battery.

**Battery in, motors off**
- [ ] 9. **Panel:** at the start its lights come on and it beeps. **Both blowers move air:** check each one by hand. The robot can't tell from the speed, and if only one of the two is blocked it may never notice.
- [ ] 10. **Separate battery cut-off** pulled once with a small load: the motors lose power. One person stays at it and does nothing else.
- [ ] 11. **Stop button:** press test passed. Again after every plugging in and after 4 hours.
- [ ] 12. **Room at most 30 °C,** measured. In a warm room the robot may lower its arms and sit down for nothing. **That's annoying, not dangerous.** Let it sit, and treat it as real until someone has read the temperature.
- [ ] 13. **Nobody within 1.5 m of the feet,** in any direction, for as long as the motors are on. That includes the person with the stop button. **Nobody within reach of the head at all,** motors on or off, before, during and after the session, until the neck's finger protection has passed its test (coordinator, [`SIT.md`](body/sit/SIT.md)). Without power the head can fall and squeeze a finger. The only exception is "Taking the head off or pulling the battery" below. **It needs a block and a brace that don't exist yet, so until then no session with a head on the robot.**

| Date | Robot | `Q1`, both readings | Minutes walked since the last crack check | At the cut-off | At the stop button |
|---|---|---|---|---|---|
| | | | | | |

**Something goes wrong:** press stop. The robot drops into its support. **Nobody reaches for the pack,** only for the separate battery cut-off outside the robot.

**Afterwards:** the robot stays in its support, sitting too. A sitting robot is never left free. **Motors off doesn't make the head safe:** still nobody within its reach (box 13).

## Taking the head off or pulling the battery
**The only exception to "nobody within reach of the head"** (audit, 2026-12-22). **Not usable yet:** block and brace don't exist.

1. The robot sits, straps on. Motors off, battery switched off, nerv's lights out. **A brace on the support frame holds the trunk front, back and sideways.** It goes on from the side or back, without reaching near the neck.
2. One person holds the head by the crown with both hands.
3. The other puts the block in from outside, without reaching into a gap. Let go carefully: the head must rest on the block without moving.
4. Only now does anybody reach near the neck or chest. Hands still stay out of the gaps between head and neck and between head and chest.
5. The block stays until the head is off, or until everybody is out of reach again. It has a bright ribbon, so nobody switches on with it in.

If the head comes off, one person carries its weight before the last lock opens.

**Neither the block nor the brace exists yet. Until both are built and tested, the block with the real head's weight, nobody takes a head off a robot or pulls a battery with the head on.** So no session with a head on the robot either, because the battery is unplugged before every one.
