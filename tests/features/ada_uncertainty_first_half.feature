Feature: Ada measured overloads, first half of the uncovered C functions
  The sorted list of C functions with a _u or _propagate form that ada/ lacked
  has 34 names; the first half is 17 names, up to parabolic_mean_from_true.
  Scenario: overload exists for each function
    Given the sorted list of C functions that lack an Ada form
    When the first half is built
    Then each function of that half has a same-name Ada overload taking Measured inputs
  Scenario: value bits equal plain result
    Given a plain Ada call
    When the overload for the same function is called with zero standard deviation
    Then the value has the same bits as the plain result
  Scenario: agrees with reference data
    Given tests/data/uncertain_reference.tsv
    When each new form runs on the reference inputs
    Then value, standard deviation and gradient agree with the reference
  Scenario: correlated case
    Given two correlated inputs
    When a new form runs with a correlation matrix
    Then the variance uses the full gradient and the correlation
  Scenario: seam and near-limit cases
    Given an input at a seam and an input near a limit
    When a new form runs
    Then the seam rule, the near_limit note and the unavailable output are as in the Rust core
  Scenario: gate stays green
    Given the existing ada/ tests and SPARK checks
    When tools/gate.sh runs
    Then the plain call signatures and results are unchanged and the last line is GATE GREEN
  Scenario: fixed rules
    Given the fixed rules
    When the new tests run
    Then each runs under 1 minute, reads no whole board and changes no Petri net
