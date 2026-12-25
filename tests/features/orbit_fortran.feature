Feature: Fortran measured calls
  Scenario: Plain Fortran calls remain compatible
    Given existing Fortran examples and plain procedure calls
    When they compile and run through the generic interfaces
    Then plain results, result bits and errors are unchanged
  Scenario: Fortran measured calls match the reference
    Given tests/data/uncertain_reference.tsv
    When the same-name Fortran procedures run
    Then values and gradients agree with the table
  Scenario: Fortran propagates covariance and exact inputs
    Given omitted and explicit correlation matrices and exact inputs
    When Fortran propagates uncertainty
    Then the variance is the full double sum
  Scenario: Fortran distinguishes errors from range warnings
    Given bad deviations, bad nominal values and ranges near a limit
    When Fortran evaluates each case
    Then errors name std_dev or the plain reason and warnings carry near_limit
  Scenario: Fortran reports corners without mixing slopes
    Given a nearby seam with a small step
    When Fortran propagates
    Then near_limit, u+s and a scaled gradient are returned
  Scenario: Fortran reports unavailable jump outputs
    Given a nearby seam with a large step
    When Fortran propagates
    Then the output is unavailable and a call with no available output is an error
  Scenario: Fortran documentation follows the page standard
    Given the Fortran user page
    When tools/check_pages.py runs
    Then plain usage comes first, then paired examples, note access and the unchanged-plain-call statement
  Scenario: Fortran passes the repository gate
    Given the Fortran changes
    When tools/gate.sh runs
    Then it ends with GATE GREEN
