# nogn

**Everything on hold, in one list:** [`BEFORE_FIRST_SESSION.md`](../../electronics/BEFORE_FIRST_SESSION.md).

> **DO NOT ORDER nogn, any variant (head, nerv or mini). On fab hold since 2026-12-22.**
> The power nets are joined almost entirely by 0.1 mm tracks, with no pours. The 48 V input (`J800` to `U800`) is a single chain of 0.1 mm tracks and 0.2 mm-drill vias; its inner sections suit about 0.17 A (IPC-2221, 20 °C rise, calculated) against a 1.5 A limit. `V12`, `VSYS_OR`, `+5V_MOD` (about 8 A, estimate), `+5V`, `+3V3_M2` and the charger path have the same fault.
> No DRC checks current capacity, so none of them flagged this. All three variants are stuffing options of the same board file. Mini leaves out the 48 V input parts (`J800`, `U800`), so that net is unused there, but its other power nets have the fault.
> The board also has 3 shorts, all from the through-hole conversion in #18: `GND` vias on `U1` pad 187 (module `I2C0_SDA`), `U851` pin 19 and `J31`'s mounting pad. There are clearance errors too: 57 (22 distinct pairs) in a run without the board's net classes, which doesn't count, and at least 499 with them (KiCad stops listing there), including `WB_COMP` 0.007 mm from `WB_CZ` (12 V buck compensation) and `VWIDE` (48 V) 0.032 mm from `PCIE_RX3_P` (module PCIe lane). Source: KiCad 10.0.9 DRC, zones refilled. `vcad` DRC and `fab-prep` miss them, so they are not evidence that this board is clean.
> **Three protection diodes are in backwards.** `D17` (SMBJ15A, pack input), `D808` (SMAJ51A, 48 V input) and `D12` (SMBJ24A, USB-C input) have pad 1, the cathode, on `GND`. Each conducts forward as soon as its supply is connected, so `D17` shorts the pack, `D808` shorts the 48 V input and `D12` shorts USB-C power. Fix: swap the two nets on each part. KiCad's checks can't see it, because `Device:D_TVS` is a two-way symbol.
> **`L5`, the coil of the `+3V3` supply (`U8`, TPS629210), has the wrong value: 0.47 µH.** TI designed the chip for 2.2 µH and lists nothing under 1 µH (SLVSGE0B, 9.2.2.3.2 and Table 9-3). `+3V3` may not regulate properly. Fix: a 2.2 µH coil, with a new footprint. KiCad's checks can't see it, because the value is only text.
> Also open: the 48 V input turns off at about 34 V (calculated), so a deep pack sag can reboot the head.
> Lift this only when the power-copper pass is verified and Cam approves the order.

Head carrier board for a Jetson Orin NX/Nano module. Current state: [STATUS.md](STATUS.md). Spec: [SPEC.md](SPEC.md).
