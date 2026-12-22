# Polarity check

Checks that one-way parts are connected and drawn the right way round, and says what it did not check.

```
vcad export board.loon board.vcad --no-cache
node shared/polarity-check/polarity.ts board.vcad [--low NET]... [--read FILE] [--json]
node --test shared/polarity-check/polarity.test.ts
```

Needs Node 22.18 or later. It has no dependencies. `--low` names a lower rail that isn't called ground, such as `B_NEG` on hart-bms-hv.

| It checks | It fails when |
|---|---|
| Polarised capacitors | Plus is on ground or on the lower of two rails, or the symbol shows no polarity |
| LEDs | The cathode is on a supply, or the anode is on ground |
| Clamp chips (TVS2200, USBLC6, TPD) | A ground pin is off ground, or a supply pin is on it |
| TVS symbols | A one-way part is drawn with a two-way symbol, or the reverse |

Every part ends up in one list: failed, undecided, ok, no polarity, left to multisim, or not covered.

- **Undecided is not a pass.** A diode between two signals can be right either way round, so a person reads it. Exit code 2 means there are some.
- **Clamp and rectifier direction** is checked by multisim's `hart-check run=clamps`. Run both.
- **It can't see the footprint.** It trusts that the symbol's cathode pin lands on the cathode pad. That belongs to the pin check.

A person's reading goes in a JSON file, passed with `--read`. `ends` is the text the check printed. If the part or its nets change, the reading is void.

```json
{ "D9": { "value": "BAT54WS (STOP cuts the bus)", "ends": "depends on the circuit: anode HS_EN, cathode STOP_KILL", "by": "loon-sot", "why": "STOP_KILL low pulls HS_EN low" } }
```
