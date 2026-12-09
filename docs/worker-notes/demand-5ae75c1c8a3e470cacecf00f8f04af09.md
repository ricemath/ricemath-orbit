# Notes demand-5ae75c1c
- Plan: replace old pypa pin in .github/workflows/wheels.yml with 7245906f (# v1.14.3), add tools/check_action_pins.py with --self-test, call from tools/gate.sh, run actionlint and gate.
- gate rerun in background after E501 fix; actionlint cannot run (permission denied)
