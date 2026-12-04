Implement MATLAB error forms and fixture replay in the three authorized MATLAB files.
Write error tests first; compare public wrappers against Rust fixture results.
Run focused Octave checks, MATLAB lint, and the project gate; record counts and timing.
The generated public wrappers and MEX each permit only one output; MEX errors discard the numeric status and validity bits.
Added the first required public-wrapper error tests; Octave fails before entering MEX because true_from_eccentric has too many outputs.
The only complete fix needs protected generator/generated wrappers and MEX changes; preparing an owner scope decision without changing those files.
Stopped for the protected-interface decision recorded in NEEDS_OWNER.json; helper and protected files remain unchanged. Full gate not run because the required API is unavailable.
