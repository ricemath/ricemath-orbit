# ORBIT-X07 Izzo/Gooding Lambert (Rust)

Review failed because `tools/gate.sh` exits 101 on rustdoc: unresolved `crate::lambert_multi`, and `crate::lambert` is both a function and a module.

Plan: read `src/lambert_izzo.rs` and the crate docs around the bad links, fix the intra-doc links so rustdoc resolves, then run the focused Lambert tests and `tools/gate.sh`.

Do not change the Petri net, fixtures by hand, or pause controls. Keep existing Izzo/Gooding math if it already matches the expansion doc.
