Feature: Measured inputs in every present binding
  The scenarios are proved by the gate steps and tests/uncertain_reference_replay.rs
  (this project has no pytest-bdd step module).

  Scenario: Binding coverage and pages
    Given the present language directories and docs/uncertainty-scope.md
    When coverage and user pages are checked
    Then every in-scope function is covered and tools/check_pages.py passes

  Scenario: Final offline gate
    Given the final head
    When all affected importer tests and tools/gate.sh run offline
    Then the gate exits 0 with final line GATE GREEN
