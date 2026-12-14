I will read the repository rules and the complete gate before changing setup.
I will compare gate requirements with the pinned setup and add regression checks.
I will keep the gate steps intact and run focused checks, then the project gate.
The setup omits maturin and Python venv support. Existing tests check gate preflight but do not verify setup coverage. I will add a setup recorder test and exact JavaScript pins.
