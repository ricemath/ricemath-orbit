I will inspect the plan and existing MATLAB changes before editing the named files.
I will finish the generated C gateway and wrappers against the public C header.
I will run focused validation and the declared gate, keeping all changes in the assigned checkout.
Initial tests fail without a built MEX; C lint found a signed Octave cell-index conversion. Installed style/lint tools lack --ci. I will fix these and add all four gate steps.
Tests now require actual matches against the native replay (corrected function IDs); added single vector, empty-array and N-D shape checks before gateway fixes.
Added the four MATLAB gate steps and the exact quality rule. Generator lint fixes remove dead code and repeated output conditions; gateway helper extraction addresses C lint.
Focused Octave tests pass (4/4), including both precisions of three native Rust functions. C lint fixes are in place; next run is the complete gate.
The generator drift probe rejects an edited wrapper and prints a diff; restored generated output. Full gate is running. cppcheck needs a compiler builtin definition to preprocess Octave system headers.
Full gate passed repository lint and is compiling the Rust tests. MATLAB checks remain green except cppcheck preprocessing of Octave headers; isolating that tool invocation now.
cppcheck does not accept GCC -isystem: it treated the include directory as input. Changed it to its supported -I and --config-exclude system-header options; no lint rules suppressed.
Missing-tool branch simulation passes. Added miss_hit --single to honor CPU limits and avoid multiprocessing socket paths exceeding the host limit. All local C checkers now pass.
MATLAB step run exposed one additional GCC signed-size accumulation warning; corrected offset to Octave mwSize. Re-running the MATLAB block with single-process miss_hit.
