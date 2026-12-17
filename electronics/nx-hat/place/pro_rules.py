"""Make sure the board's .kicad_pro carries the nx-hat rules (vcad writes them; copy the routed one if absent)."""
import os, shutil, sys
p = sys.argv[1]; here = os.path.dirname(os.path.abspath(__file__))
if not os.path.exists(p):
    shutil.copy(os.path.join(here, 'nx_hat_routed.kicad_pro'), p)
