! Replays the rows of the repository value table (values_f32.tsv) through the Fortran module.
! Each row: |y - o| <= k * eps * scale; an error row must give the named error kind.
#define TSV 'values_f32.tsv'
#define T_STATE orbit_state_f32
#define T_CLASSICAL orbit_classical_f32
#define T_EQUI orbit_equinoctial_f32
#define T_J2 orbit_j2_rates_result_f32
#define T_HOHMANN orbit_hohmann_result_f32
#define T_BIELL orbit_bielliptic_result_f32
#define T_LAMBERT orbit_lambert_result_f32
program test_replay_f32
  use, intrinsic :: iso_c_binding
  use ricemath_orbit
  implicit none
  integer, parameter :: wp = sp
#include "replay_body.inc"
end program test_replay_f32
