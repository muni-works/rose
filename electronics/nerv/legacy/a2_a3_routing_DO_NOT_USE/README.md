# Legacy: the programs that routed nerv A2 and A3. Do not use.

**These made the bad pours on A2 and A3. Do not use them for any new board.** They are kept only as a record of how those boards were made.

- `nerv_card_route/src/bin/fill_zones.rs` drew each power pour as a box around the net's pads plus 1.2 mm, all at priority 1. On A3, 29 pairs of pours for different nets overlap at equal priority (worst: `VIN_F` with `VIN_S`), so KiCad cut them into pieces.
- `nerv_card_route` and `nerv_handroute` then joined the pieces with 0.11 mm tracks. DRC passes, because it checks connection, not current.
- `nerv_eco` holds the later A2/A3 changes and fab output. `nerv_sim.rs` and `nerv_sim_a2.rs` are the ngspice decks.

Placement, pours and power vias now live in `../../nerv.loon`. See `../../POWER_COPPER.md`.

These were scratch programs that read and wrote files in `/tmp`. The input boards are not in git (59 MB). Local paths were replaced with `<rose>` and `<vcad>`, so nothing here builds as it is.
