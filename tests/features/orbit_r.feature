Feature: Measured inputs through the R functions
  The scenarios are proved by testthat tests in r/tests/testthat/test-uncertain.R,
  test-errors.R and test-replay.R (this project has no pytest-bdd step module).

  Scenario: Plain R compatibility
    Given plain numeric arguments for an in-scope function
    When valid and invalid calls run
    Then signatures, errors, result types and bits are unchanged

  Scenario: R measured arguments
    Given an uncertain S3 object with nominal and std_dev in any scalar position
    When the function runs
    Then each output is value + sum of g[i] * (x[i] - x[i].nominal) and matches tests/data/uncertain_reference.tsv

  Scenario: R retained correlations
    Given correlated objects or one object used twice
    When the binding propagates the inputs
    Then C receives the correlation matrix

  Scenario: R warnings and errors
    Given a near-limit input or a bad std_dev
    When the function runs
    Then a near_limit warning is signalled or the binding error names the field

  Scenario: R unavailable fields
    Given C reports a jump for an output
    When the result is returned
    Then the field is NA and unavailable names the reason

  Scenario: R batch rejection
    Given an uncertain number in a batch array
    When an R batch function runs
    Then it raises ricemath_orbit_type_error
