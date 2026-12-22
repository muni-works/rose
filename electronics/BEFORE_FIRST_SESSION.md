# Must exist before a session

**One list of things that don't exist yet and block a session with a robot.** Kept by kore, for the coordinator. State of 2026-12-22. Checks that repeat are in [`SERVICE_CHECKS.md`](SERVICE_CHECKS.md), bench tests in [`../body/BENCH.md`](../body/BENCH.md).

| What | Blocks | Owner | State |
|---|---|---|---|
| Naming of the head's joints | every session | *to be confirmed by the coordinator* | named by the coordinator, no page known to me |
| Pre-session check | every session | *to be confirmed by the coordinator* | named by the coordinator, no page known to me |
| Service functions A and B for the check "gas latch" | robots with a cell in the head | nerv, firmware | don't exist. Steps are in `SERVICE_CHECKS.md` |
| How a person clears nerv's gas latch | robots with a cell in the head | nerv | not written |
| Gas wire on pin 6 | robots with a cell in the head, *proposed* | nerv, next board; kore, panel | on paper |
| Label and manual text for gas, confirmed by a trained person | robots with a cell in the head | hart | draft, nobody asked yet |
| Test of `Q1` at every start | every test with power. **Until it exists: measure `Q1` by hand each time** | nerv | not drawn ([`BUS_VOLTAGE.md`](BUS_VOLTAGE.md)) |

**Not complete:** it has what the coordinator named and what kore knows of. Everybody adds their own.
