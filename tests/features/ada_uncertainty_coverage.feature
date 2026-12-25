Feature: Ada uncertainty coverage in the gate
  Scenario: all functions covered
    Given the C header and ada/
    When the coverage test runs
    Then it passes and every function with an uncertainty form has an Ada overload or is in the reasoned exception list
  Scenario: removed form fails the test
    Given a copy of ada/ with one overload removed
    When the coverage test runs on the copy
    Then it fails and names the function
  Scenario: exceptions have reasons
    Given the exception list in the test
    When it is read
    Then each entry has a reason and no reason is "not written yet"
  Scenario: gate runs coverage test
    Given tools/gate.sh
    When it runs
    Then it runs the coverage test and its last line is GATE GREEN
