Feature: COBOL measured calls
  Scenario: COBOL preserves plain calls and exposes measured calls
    Given the existing COBOL replay and the new example program
    When they compile and run
    Then plain results are unchanged and the -U entries call the C propagate functions by reference
  Scenario: COBOL measured calls match the reference
    Given tests/data/uncertain_reference.tsv
    When cobol/tests/UREF.cob runs the -U entries
    Then values and gradients agree with the table
  Scenario: COBOL propagates covariance and exact inputs
    Given omitted and explicit correlation and exact inputs
    When the example propagates uncertainty
    Then the variance is the full double sum and exact inputs give zero deviation
  Scenario: COBOL distinguishes errors from range warnings
    Given bad deviations, a bad nominal value and a range near a limit
    When the example checks each case
    Then errors name std_dev or keep the plain status and warnings carry near_limit
  Scenario: COBOL reports unavailable jump outputs
    Given a nearby seam with a large step
    When the example runs the call
    Then a call with no available output is an error
  Scenario: All supported bindings have complete coverage and documentation
    Given the scope document
    When tests/cobol_measured_binding.rs and tools/check_pages.py run
    Then every in-scope function with an export has a -U paragraph and the page shows plain usage first
