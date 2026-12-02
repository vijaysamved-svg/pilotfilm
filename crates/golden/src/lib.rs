//! Golden-image tests for PilotFilm's renderer (test-only crate; the library is empty).
//!
//! `tests/golden.rs` builds small procedural projects (no media files), renders one frame of each
//! through the CPU reference compositor (`pilotfilm-render`) and compares it with a committed PNG
//! in `goldens/` using `pilotfilm_testkit::golden`. The same scenes are composited on the GPU
//! (`pilotfilm-gpu`) when an adapter is available and compared with the CPU result.
//!
//! Regenerate references with `PILOTFILM_BLESS=1 cargo test -p pilotfilm-golden`.
