Feature: Ada measured overloads, second half of the uncovered C functions
  The sorted list of C functions with a _u or _propagate form that ada/ lacked
  has 34 names; the second half is the rest after parabolic_mean_from_true, plus the five PARTIAL names of the first task.
  Scenario: overload exists for each function
    Given the sorted list of C functions that lack an Ada form
    When the second half is built
    Then each built function has a same-name Ada overload taking Measured inputs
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
  # Proof is in ada/tests/ricemath_orbit_uncertain_tests.adb (AUnit), run by tools/gate.sh;
  # this project has no pytest, so no step module exists.
  # Built (12): phasing radius_at_true speed_at_true true_at_radius plane_change rendezvous_phase_angle
  #   true_from_parabolic_mean sun_synchronous_inclination sun_synchronous_semi_major_axis
  #   true_longitude_from_mean stumpff_c2 stumpff_c3
  # PARTIAL, not built: classical_to_delaunay classical_to_state delaunay_to_classical
  #   equinoctial_to_state (7 inputs: Max_Inputs is 6) bielliptic propagate_j2_secular time_of_flight
  #   true_at_time true_from_mean universal_anomaly sgp4
