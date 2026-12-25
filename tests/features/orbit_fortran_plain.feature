Feature: Plain Fortran binding over the C API
  Scenario: Plain Fortran binding builds over the C API
    Given fortran/fpm.toml and the C library
    When gfortran builds the Fortran module
    Then each in-scope function with a C export has a specific procedure that calls C
  Scenario: Plain Fortran results match C bits
    Given inputs for each bound function
    When the Fortran procedures and the C functions run on the same inputs
    Then the results are equal bit for bit
  Scenario: Plain Fortran calls report C errors
    Given invalid arguments for each bound function
    When the Fortran procedure runs
    Then it returns the C status code and detail
  Scenario: Plain Fortran binding lists missing functions
    Given in-scope functions that have no C export
    When tests/fortran_plain_binding.rs runs
    Then the list is empty and the test fails if it changes
  Scenario: Plain Fortran example runs
    Given fortran/example/orbit_example.f90
    When it compiles and runs
    Then it prints the expected plain results
  Scenario: Plain Fortran documentation follows the page standard
    Given the Fortran section in docs/pages/functions.md
    When tools/check_pages.py runs
    Then the section shows plain usage and the check passes
  Scenario: Plain Fortran binding passes the repository gate
    Given the binding and tools/gate.sh with gfortran required
    When the gate runs
    Then it ends with GATE GREEN
