# HARDEN-007 checkpoint

Implementation has not started. Existing fuzz targets generate narrow structured
source and small valid programs; no arbitrary bytecode, scheduler model, or
concurrency/IO/GC target exists. `cargo-fuzz` and `cargo-audit` were not
installed during the audit. Begin by mapping each hardened invariant to one
minimal target and CI budget.
