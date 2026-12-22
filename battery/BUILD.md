# Cleveland pack line (study; nothing bought)

## Flow, per pack
1. **Incoming cells**: lot record, OCV + 1 kHz ACIR on every cell (reject outside lot mean ± 3σ, ACIR > 8 mΩ
   [est vs 6.5 mΩ AC [page]]); store at 30–50 % SOC in fire-rated cabinets.
2. **Match**: group cells within 10 mV OCV / 0.3 mΩ for each pack (2P groups for max).
3. **Load holders**, fishpaper rings, polarity check by fixture (camera or poka-yoke jig).
4. **Weld**: capacitive or DC spot welder (pure Ni for mini/head; Cu/Ni clad for pro/max needs a DC/high-energy
   unit). Pull-test one coupon per shift. Later: laser welding.
5. **Sense leads + NTCs**, BMS connect in the maker's order (B− first), fuse, connector harness.
6. **Pre-close test**: every cell-node voltage, BMS reads match DMM ±10 mV, insulation 500 V DC pack-to-case
   (before close), balance active.
7. **Close**: gasket, case, vent, label (rating, UN38.3 ref, lot/serial, recycling marks, and **"Charge every month"**: the storage time of the robot packs isn't worked out yet, so the label carries the shorter interval).
8. **EOL test** (fixture on the real connector): CAN up + serial/lot written; charge 0.5C to 4.15 V/cell;
   discharge 2 A → 1C pulse 10 s (DCIR from ΔV); OC / short trip by electronic load; sense pin S3 timing
   (breaks ≥ 5 ms before power); gauge LEDs; ship mode + standby current; final SOC 30 %.
   **hv, every single pack: resistance at the plug, 1 kHz real part, warm and full, 60 mΩ or more after the tester's
   error, value written down. No value or less than 60: it never goes on a robot.** Before any short trip test. How:
   `electronics/hart-bms-hv/PROTECTION_REVIEW.md`, "a pack under 60 mΩ".
9. **Ship**: mini small-battery marks; pro 300 Wh highway mark; max Class 9 by trained staff.

## Equipment (capex, all prices [unverified] — no tooling page could be read)
spot welder (Ni) and a DC welder for clad strip; ACIR meter (YR1035-class); programmable charger/
electronic load per station (or a cycler, e.g. 8-channel); insulation tester; pull tester; fire-rated cell
storage cabinets; thermal-runaway quarantine bin (sand/vermiculite) and Class D / lithium extinguishing
media per the fire engineer; ESD + fume extraction; CAN interface for the EOL PC.

## Volumes [est]
One trained person, manual welding: ~4 pro or ~2 max packs per hour including EOL charge done in parallel
channels. 100 packs is about a week of one station.

## Fire code (Ohio)
2025 Ohio Fire Code (IFC 2021 base) adds an operational permit for Li-ion battery storage (105.5.53). Expect: permit from the Cleveland fire marshal, storage quantity limits per area, separation and suppression per IFC 320-class rules. Text not read; see SOURCES rev C.

## Needs a professional before the line runs
Fire-protection engineer + Cleveland fire marshal (storage quantities, sprinklers, separation); insurer;
OSHA review; Subpart H hazmat training for shippers; UN38.3 lab; DG consultant for packaging.
