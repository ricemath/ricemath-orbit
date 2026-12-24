Feature: Linked-input propagation through the C library
  The scenarios are proved by Rust and C99 tests in capi/tests/propagate.rs and
  tests/c_probe/propagate_abi.c (this project has no Python test).

  Scenario: Replay the propagation reference
    Given the exports and tests/data/uncertain_reference.tsv
    When each row is replayed through the _propagate export
    Then values and gradients agree with the reference

  Scenario: Propagate linked and exact inputs
    Given NULL, identity and non-trivial row-major correlations
    When propagation runs
    Then the variance is the sum of g[i] g[j] u[i] u[j] r[i][j]

  Scenario: Warn at input limits
    Given an input whose two-sigma interval crosses a range limit
    When propagation runs
    Then the note is kind 1 at that input position and the status is 0

  Scenario: Reject propagation errors atomically
    Given a negative std_dev, a bad nominal value or a NULL pointer
    When propagation runs with sentinel buffers
    Then the error is reported and every buffer is unchanged

  Scenario: Propagate safely on four threads
    Given four threads with valid, warning and error cases
    When they call the exports together
    Then each thread gets its own results
