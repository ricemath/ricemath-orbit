! Replays the rows of the repository value table (values.tsv) through the Fortran module.
! Each row: |y - o| <= k * eps * scale; an error row must give the named error kind.
#define TSV 'values.tsv'
#define T_STATE orbit_state
#define T_CLASSICAL orbit_classical
#define T_EQUI orbit_equinoctial
#define T_J2 orbit_j2_rates_result
#define T_HOHMANN orbit_hohmann_result
#define T_BIELL orbit_bielliptic_result
#define T_LAMBERT orbit_lambert_result
program test_replay_f64
  use, intrinsic :: iso_c_binding
  use ricemath_orbit
  implicit none
  integer, parameter :: wp = dp
#include "replay_body.inc"
end program test_replay_f64
