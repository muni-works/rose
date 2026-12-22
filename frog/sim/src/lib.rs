//! frog v2 analysis and sim, in Rust (the v2 Python was deleted; see frog/FROG.md).
//!   leg      knee four-bar kinematics + the y stack (from legu.py)
//!   sizing   torque / thermal / payload / hop / runtime per variant    -> frog/out/sizing.json
//!   linkage  knee four-bar strength                                    -> frog/out/linkage.json
//!   bom      costed BOM and margins                                    -> frog/BOM.csv, frog/out/bom.json
//!   walk     phyz walk sim                                             -> frog/sim/out/traj.json
//!   anim     jointed .loon + vcad timeline from the walk               -> frog/sim/out/frog-pro-anim.loon, timeline.json
//! Each has a bin that prints its report and, with --write, regenerates its outputs. The committed outputs
//! are the frozen v2 baselines the tests check against.
pub mod anim;
pub mod bom;
pub mod leg;
pub mod linkage;
pub mod sizing;
pub mod walk;

use std::path::PathBuf;

/// the frog/ directory
pub fn frog_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// JSON the way the v2 Python wrote it (json.dump indent=1)
pub fn to_json(v: &serde_json::Value) -> String {
    use serde::Serialize;
    let mut buf = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, serde_json::ser::PrettyFormatter::with_indent(b" "));
    v.serialize(&mut ser).unwrap();
    String::from_utf8(buf).unwrap()
}

/// `--write` on the command line
pub fn write_flag() -> bool {
    std::env::args().skip(1).any(|a| a == "--write")
}
