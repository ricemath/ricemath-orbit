Feature: Java plain-call compatibility
  Scenario: Compile and run unchanged plain calls
    Given plain Java calls with double, float and mixed arguments
    When they compile and run without casts
    Then overload resolution is unambiguous and plain results keep their bits and types
  Scenario: Preserve the plain Java contract
    Given the plain API and its invalid input cases
    When the binding is checked
    Then signatures and error messages are unchanged and no plain method takes a Measured argument
  Scenario: Preserve plain call performance
    Given repeatable loops of plain and measured calls
    When they are timed
    Then plain calls are faster than measured calls and run no uncertainty propagation
  Scenario: Present plain and measured examples
    Given java/README.md
    When its section order is checked
    Then the plain example comes first and a later section shows plain and measured calls side by side
  Scenario: Run the documented examples
    Given the documented measured example
    When it compiles and runs
    Then the nominal result equals the plain result bit for bit
  Scenario: Verify scope and repository checks
    Given the completed head
    When the generators, page check and java tests run offline
    Then all pass
  Scenario: Pass the final offline gate
    Given the completed head
    When tools/gate.sh runs
    Then it exits 0 with the last line GATE GREEN
