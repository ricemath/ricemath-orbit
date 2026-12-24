Feature: Measured inputs through the Python functions
  The scenarios are proved by pytest tests in python/tests/test_uncertain.py
  (this project has no pytest-bdd step module).

  Scenario: Python plain compatibility
    Given plain numeric arguments for an in-scope function
    When valid and invalid calls run
    Then signatures, errors, result types and bits are unchanged

  Scenario: Python measured arguments
    Given a caller object with nominal and std_dev in any scalar position
    When the function runs
    Then each output is value + sum of g[i] * (x[i] - x[i].nominal) and matches the reference

  Scenario: Python retained correlations
    Given correlated objects or one object used twice
    When the binding propagates the inputs
    Then C receives the correlation matrix

  Scenario: Python warnings and errors
    Given a near-limit input or a bad std_dev
    When the function runs
    Then NearLimitWarning is emitted or the binding error names the field

  Scenario: Python unavailable fields
    Given C reports a jump for an output
    When the result is returned
    Then the field is None and unavailable names the reason

  Scenario: Python batch rejection
    Given a measured number in an array argument
    When an array function runs
    Then it raises TypeError

  Scenario: Python public interface and pages
    Given the stub and the pages
    When they are read
    Then the plain signature comes first and no number library is imported

  Scenario: Python change checks
    Given the completed change
    When the page checks and tools/gate.sh run
    Then the gate ends with GATE GREEN
