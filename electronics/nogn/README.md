# nogn

> **DO NOT ORDER nogn, any variant (head, nerv or mini). On fab hold since 2026-12-22.**
> The power nets are joined almost entirely by 0.1 mm tracks, with no pours. The 48 V input (`J800` to `U800`) is a single chain of 0.1 mm tracks and 0.2 mm-drill vias; its inner sections suit about 0.17 A (IPC-2221, 20 °C rise, calculated) against a 1.5 A limit. `V12`, `VSYS_OR`, `+5V_MOD` (about 8 A, estimate), `+5V`, `+3V3_M2` and the charger path have the same fault.
> DRC passes because it checks connection and minimum width, not current capacity. All three variants are stuffing options of the same board file. Mini leaves out the 48 V input parts (`J800`, `U800`), so that net is unused there, but its other power nets have the fault.
> Also open: the 48 V input turns off at about 34 V (calculated), so a deep pack sag can reboot the head.
> Lift this only when the power-copper pass is verified and Cam approves the order.

Head carrier board for a Jetson Orin NX/Nano module. Current state: [STATUS.md](STATUS.md). Spec: [SPEC.md](SPEC.md).
