# nerv A3 redo: layout tools (backup)

Working copy of the scripts used to turn `nerv.loon` into a placed board, check it and route it. **Don't merge this branch:** the Python files are outside Muni's stack and are here only so they aren't lost. Paths point at `/tmp/a3tools`.

- `one.sh`: Loon to board to checks. `sync.py` and `netsync.py` build the board, `go.sh` runs clash checks and KiCad 10.0.9 DRC.
- `dc.sh`, `dcq.py`, `split.py`: resistance and current-split solves on the filled copper.
- `autop.py`, `place5.py`: free-spot placer and the port 5 placement.
- `router/`: the grid router (Rust).
