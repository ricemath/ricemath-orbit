Feature: Ada measured calls
  Scenario: Plain Ada calls remain compatible
    Given the Ada anomaly functions with plain literals
    When they compile and run
    Then plain results and errors are unchanged
  Scenario: Ada measured calls match the reference
    Given tests/data/uncertain_reference.tsv
    When the Ada measured anomaly overloads run
    Then values and gradients agree with the table
  Scenario: Ada propagates covariance and exact inputs
    Given independent, correlated, partly exact and all-exact inputs
    When Ada propagates uncertainty
    Then the variance is the full double sum
  Scenario: Ada distinguishes errors from range warnings
    Given bad deviations, bad nominal values and ranges near a limit
    When Ada evaluates each case
    Then errors name std_dev or the plain reason and warnings carry near_limit
  Scenario: Ada reports corners without mixing slopes
    Given a nearby seam with a small step
    When Ada propagates
    Then near_limit, u+s and a scaled gradient are returned
  Scenario: Ada reports unavailable jump outputs
    Given a nearby seam with a large step
    When Ada propagates
    Then the output is unavailable and reading it raises Unavailable_Error
