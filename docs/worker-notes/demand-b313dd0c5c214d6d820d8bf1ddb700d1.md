Plan: add wasm/ crate (call + exports for 27 functions); numbering = 28 C exports, then 27 appended in module order of src/lib.rs.
Owner answer said "root re-exports order"; appended functions are not root re-exports, so module order of src/lib.rs is used.
Next: cargo test, clippy, AGENTS.md edit, docs/wasm.md, wasm build, gate.
