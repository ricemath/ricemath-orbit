# Worker notes ORBIT-PYTHON-PUBLIC-TYPES-ARE-COMPLETE
- Plan: add pyright --verifytypes step to tools/gate.sh (Python steps), fix the 7 incomplete public names in pyrmathorbit, keep behaviour and names.
- Gate prerequisites test (.github/workflows/gate-prerequisites.mjs) expects setup to install pyright (provider pyright); fix that first.
- Not running whole gate (time limit); run focused checks only.
