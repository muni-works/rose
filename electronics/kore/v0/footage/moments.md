# kore v0 routing: moments

> **Made with a wrong memory footprint (rows 0.65 mm apart, the chip has 0.7).** The routed percentages aren't kore's result, see [FOOTPRINTS.md](../FOOTPRINTS.md).

## Smart calls (agent)
- **Reused brain's flow instead of starting over.** fanout.py came from the brain board (the first RK3588 design) and only needed kore's 10-layer stackup and rail→layer map swapped in.
- **Split DRAM rails across two layers.** LPDDR5 balls interleave VDD2H, VDDQ and VDD2L. One plane layer can't hold them all, so VDD2H went on In6, VDDQ on In3 (free under the DRAMs, beside the SoC), and the rest are routed as traces.
- **DDR-only routes first.** Routing just the 149 DDR nets took 12 s (fast) and 14 min (full), against ~45 min for a whole board. That made the failure cheap to diagnose.
- **Read the log rather than re-running harder.** The full route gave the same 10.8 % as the fast one, and the log showed why: DDR nets "blocked by" PCIe, camera I²C, eMMC escape stubs. The escape step plans exits for *every* signal ball, so non-DDR stubs filled the SoC's channels.

## Wrong (agent)
- **Ran the full route before reading the fast one.** The fast pass already showed the escape problem; 14 min of the full route bought no new information.
- **Earlier, in the 3D models:** the eMMC and PHY markings on the back side rendered mirrored, then upside down. That took three tries, partly because KiCad cached the old models and the agent didn't notice at first.
- **A wrong commit hash in a status summary** (said f19ac7d, was 4634e6a), caught only afterwards.
- **Several power rails still split into islands** on In3 after fanout (VDDQ in 19 pieces). This was noted but not fixed before routing.

## Human in the loop (Cam)
- **Picked what to work on.** After placement, Cam chose "BGA fanout + DDR" over closing design questions or writing the device tree.
- **Moved the work into the tool.** Cam asked for a new session to port the per-board Python scripts into the vcad router itself (vcad PR #1299) so they can improve over time, instead of patching kore's copy.
- **Chose "try vcad-fanout"** over a one-off DDR-only escape hack in this session.
- **Steered the look:** black mask, "legendary" silk, more render detail, the 9:16 orbit.
- **Set the rules:** no orders, no vendor contact, no paid compute; label every number sourced/estimate/guess; don't touch the carrier board's files, ask its session instead.
- **The carrier (nogn) changed under kore mid-route.** Pin 211 became the battery-gauge HDQ line and POWER_EN's range rose to 3.5 V; kore was rebuilt to match before routing continued.

## decap pass (ddr-fast-3-decap)
- Twitter called the MLCC grid around the edge random. Moved the SoC power-map and LPDDR5 caps (220) to the back under their rail's balls: 0201s median 2.75 mm from a same-rail ball, 0402s ~7 mm, bulk ~11 mm. The Jetson thermal-bracket keepout (bar under the SoC, arms under both DRAMs) is what pushes the rest out.
- First try took every cap on a BGA rail (273), including buck output caps; the advisor flagged that as pulling bulk away from its inductor. Trimmed to the decap sections only.
- Routing barely moved (10.8 -> 12.8%): the blocker is still the escape over all signal nets, not the caps.
