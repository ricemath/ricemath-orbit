This attempt addresses the 447-line bloat finding without changing the task plan.
Inspect the existing documentation and tests, then remove duplication within the allowed files.
Preserve all five examples and both document checks; run the focused Go tests and project gate.
Reflowed guide prose to reduce line count while preserving tables, examples, and all required content; focused tests started.
Focused tests passed; removed redundant guide prose and duplicate commands to bring the complete task below 400 lines.
Full gate reached Go staticcheck but its default cache was read-only; rerun with caches under /tmp. Output-mutation check verifies the document mismatch names its line.
Complete: task content is 396 lines including this final note and README addition (389 without worker notes); all five examples, both document tests, mutation check, and full gate passed with final line GATE GREEN.
