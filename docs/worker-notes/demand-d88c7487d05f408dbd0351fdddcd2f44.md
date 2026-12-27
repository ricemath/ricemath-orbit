# Worker notes ORBIT-PYTHON-PUBLIC-TYPES-ARE-COMPLETE
- Plan: add pyright --verifytypes step to tools/gate.sh (Python steps), fix the 7 incomplete public names in pyrmathorbit, keep behaviour and names.
- Gate prerequisites test (.github/workflows/gate-prerequisites.mjs) expects setup to install pyright (provider pyright); fix that first.
- Not running whole gate (time limit); run focused checks only.
- Checked: pyright --verifytypes already 100% (241/241) on HEAD; gate.sh step present; ruff check/format pass on python/.
- Blocker: 5 gate-prerequisites tests fail because gate-setup.sh lacks pyright; that file is outside allowed scope. Wrote NEEDS_OWNER.json (option: allow that path and pin pyright).
- Did not run full gate (time limit). Python pytest not run (needs built C library).
