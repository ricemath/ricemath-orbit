Implement permanent public-function rustdoc section checks.
Inspect repository gate and lint conventions before changing them.
Add fast rejection checks and validate the crate, then run the full gate.
Keep fixture data and runtime Rust behavior unchanged.
Gate already denies rustdoc warnings; six newer public functions need Usage and See also. CodeGraph index has zero files; using direct reads.
Rust regression tests failed before implementation, then passed in 0.16 seconds. Added six missing doc section pairs and the gate lint step; existing rustdoc step retained.
