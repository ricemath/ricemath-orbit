Review repair: inspect user-page footer contract and retained Java/C# findings.
Preserve existing C number-form implementation and task scope.
Fix page sources, run focused page and number-form checks; full gate reserved for factory.
Joined repository parts; CodeGraph status matches checkout but its index is empty, so using direct reads.
Located retained page-contract failure; inspect exact footer and reproduce before repair.
Reproduced both exact-footer errors, then moved each existing exclusion list before its existing footer; no list entries changed.
Page checker and its self-tests now pass; user-text check and C generator inventory pass (98 exports, 73 examples).
Shared language coverage passes (431 functions, 13 languages); formatting and lint policy checks pass.
First mw-test invocation duplicated built-in offline flags; reran explicit C targets with --full and no duplicate flags.
C boundary and generated number-form tests pass through mw-test; generated target has 564 passing tests.
Workspace Clippy with warnings denied, cargo fmt, Ruff, lint policy/self-tests, and complete number-form inventory all pass.
Finished: all 7 plain C replay tests pass; exact-footer checks remain green. Only Java/C# footer placement and this required work record changed in this repair. Full gate intentionally left to factory under session rule.
