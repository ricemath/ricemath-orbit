# Given the relative-motion and low-thrust functions, when they run on the check values of
# docs/expansion/relative-motion-and-low-thrust.md, then they match, and a bad input is a classed error.

test_that("cw_propagate and edelbaum_delta_v give the check values", {
  s <- cw_propagate(list(r = c(100, -250, 40), v = c(0.2, -0.1, 0.05)), 0.00113, 1700)
  expect_equal(s$r, c(431.46014095872, -1136.9446519209, 27.838508181995), tolerance = 1e-12)
  expect_equal(edelbaum_delta_v(7.726, 3.0747, 28.5 * pi / 180), 5.95097410826, tolerance = 1e-11)
  expect_equal(length(cw_state_transition(0.00113, 1700)), 36L)
})

test_that("a bad acceleration is a classed error", {
  expect_error(constant_acceleration_time(1, -1), class = "ricemath_orbit_error")
})
