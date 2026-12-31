I read PLAN.md and inspected the four language gate scripts.
Each script currently exits successfully after printing a SKIPPED line when its tool is absent.
I will update only those guards and add the focused gate step requested.
The focused gate step passed after fixing status capture under set -e; all four scripts returned 1 with the expected tool line.
The old text search and SKIPPED search are clear, and modes remain unchanged; next I reviewed the diff and finished the notes.
