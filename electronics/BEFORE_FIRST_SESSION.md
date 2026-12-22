# Must exist before a session

**One list of things that don't exist yet and block a session with a robot.** Kept by kore, for the coordinator. State of 2026-12-22. **The page to tick before each session is [`../PRE_SESSION.md`](../PRE_SESSION.md).** Checks that repeat are in [`SERVICE_CHECKS.md`](SERVICE_CHECKS.md), bench tests in [`../body/BENCH.md`](../body/BENCH.md).

> **RULE (coordinator, 2026-12-22): no battery cell in a head on a robot with today's nerv.** It only becomes possible with the nerv board that carries the gas wire, and then everything below marked "cell in the head" still has to be done.

| What | Blocks | Owner | State |
|---|---|---|---|
| Stop button on a cable | every session | nerv | plan only ([`PLAN.md`](stop-cable/PLAN.md)) |
| Overhead support | every session | rose | requirements only, do not make or buy yet ([`SUPPORT.md`](../body/SUPPORT.md)) |
| Separate battery cut-off outside the robot | every test with a pack | *no owner known to me* | required in [`BENCH.md`](../body/BENCH.md), no part chosen |
| nerv arms only once both blowers report speed | every session, *proposed by rose* | nerv, firmware | not confirmed |
| Service functions A and B for the check "gas latch" | robots with a cell in the head | nerv, firmware | don't exist. Steps are in `SERVICE_CHECKS.md` |
| How a person clears nerv's gas latch | robots with a cell in the head | nerv | not written |
| Gas wire on pin 6 | robots with a cell in the head, see the rule above | nerv, next board; kore, panel | on paper |
| Label and manual text for gas, confirmed by a trained person | robots with a cell in the head | hart; **only Cam decides whether anyone outside is asked** | **draft, not approved, not to be printed on anything** |
| Naming the joint to a person when a drive reports "trips unproven" or "position unknown" | sessions with torc drives. **Not the mini's first ones, it has none** | nogn: the head's side. torc firmware: what the drive reports | not started |
| Test of `Q1` at every start | every test with power. **Until it exists: measure `Q1` by hand each time** | nerv | not drawn ([`BUS_VOLTAGE.md`](BUS_VOLTAGE.md)) |

**Not complete:** it has what the coordinator named and what kore knows of. Everybody adds their own.
