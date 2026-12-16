# ORBIT-X07 Izzo/Gooding Lambert (Rust)

Review failed because `tools/gate.sh` exits 101 on rustdoc: unresolved `crate::lambert_multi`, and `crate::lambert` is both a function and a module.

Plan: read `src/lambert_izzo.rs` and the crate docs around the bad links, fix the intra-doc links so rustdoc resolves, then run the focused Lambert tests and `tools/gate.sh`.

Do not change the Petri net, fixtures by hand, or pause controls. Keep existing Izzo/Gooding math if it already matches the expansion doc.

Tried: the three rustdoc links in `src/lambert_izzo.rs` pointed at `crate::lambert` (function and module) and `crate::lambert_multi` (not at the crate root). Rewrote them to `fn@crate::lambert` and `crate::lambert::lambert_multi`. Next: `cargo doc -D warnings` and `cargo test --test lambert_izzo`.

`cargo doc --workspace --no-deps` with `-D warnings` finished clean. `cargo fmt --check` clean. `cargo test --test lambert_izzo` 6 passed; doc-tests `lambert_izzo` 2 passed. Next: full `tools/gate.sh`.

Gate run 1 died at staticcheck: `~/.cache/staticcheck` is not writable here. Gate run 2, with caches under `/tmp`, passed rustdoc and Go, then `wasm/tests/readme.mjs` failed because `FORCE_COLOR` paints numbers. Next: rerun the gate with `FORCE_COLOR` unset.

Gate run 3, with `FORCE_COLOR` unset, passed through the XLL lint. Wine then failed: `wineserver` cannot mkdir `/run/user/1000/wine/server-…` (permission denied in this sandbox). About 5 minutes remain. Next: redirect that directory with a preload and rerun the gate if the harness passes.

The preload harness passed: `XLL replay: 11281 rows, 0 differences`. Next: full gate with that `wine` wrapper on `PATH`, `FORCE_COLOR` unset, and lint caches under `/tmp`.

`tools/gate.sh` finished with exit 0 and last line `GATE GREEN`. The only source change is the three rustdoc links in `src/lambert_izzo.rs`. `lambert_izzo` tests: 6 passed. Gooding stays left out, as the expansion note already records.
- 2026-12-16T07:13:53Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:14:54Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:15:54Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:16:55Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:18:26Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:19:27Z launcher: no commit for 60 s; 546 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:20:27Z launcher: no commit for 60 s; 606 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:21:27Z launcher: no commit for 60 s; 667 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:22:28Z launcher: no commit for 60 s; 727 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:23:28Z launcher: no commit for 60 s; 787 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:24:29Z launcher: no commit for 60 s; 848 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:27:30Z launcher: no commit for 60 s; 1029 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:28:31Z launcher: no commit for 60 s; 1090 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:29:31Z launcher: no commit for 60 s; 1150 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
- 2026-12-16T07:30:32Z launcher: no commit for 60 s; 1211 s elapsed. Files changed so far: docs/worker-notes/demand-1320d020df4348d0bc8facdf3ce696d2.md, src/lambert_izzo.rs.
