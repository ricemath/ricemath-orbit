# Given input the C library rejects, when a function is called, then the caller gets an
# R error of class ricemath_orbit_error and the session goes on.

test_that("a bad radius gives a classed error with status, kind and field", {
  err <- tryCatch(hohmann(-7000, 42164, 398600.4418), error = function(e) e)
  expect_s3_class(err, "ricemath_orbit_error")
  expect_s3_class(err, "error")
  expect_equal(err$status, 257L)
  expect_equal(err$kind, 1L)
  expect_equal(err$kind_name, "invalid_input")
  expect_equal(err$position, 0L)
  expect_equal(err$field, "r1")
  expect_true(nzchar(err$reason))
  expect_match(conditionMessage(err), "invalid_input")
  expect_equal(hohmann(7000, 42164, 398600.4418)[["dv1"]] > 0, TRUE)
})

test_that("not a number, infinity and a bad eccentricity are rejected", {
  expect_error(true_from_eccentric(NaN, 0.1), class = "ricemath_orbit_error")
  expect_error(true_from_eccentric(NA_real_, 0.1), class = "ricemath_orbit_error")
  expect_error(true_from_eccentric(Inf, 0.1), class = "ricemath_orbit_error")
  expect_error(true_from_eccentric(0.5, 1.5), class = "ricemath_orbit_error")
  expect_error(true_from_eccentric_f32(0.5, 1.5), class = "ricemath_orbit_error")
})

test_that("a bad whole-number option is an error and not a stop of the process", {
  r1 <- c(7000, 0, 0)
  r2 <- c(0, 8000, 0)
  expect_error(lambert_multi(r1, r2, 3000, 398600.4418, "prograde", -1, 0),
               class = "ricemath_orbit_error")
  expect_error(lambert_multi(r1, r2, 3000, 398600.4418, "prograde", 1.5, 0),
               class = "ricemath_orbit_error")
  expect_error(lambert(r1, r2, 3000, 398600.4418, 7), class = "ricemath_orbit_error")
})

test_that("a wrong R type or length is an ordinary R error before the C call", {
  expect_error(hohmann("a", 2, 3), "must be one number")
  expect_error(hohmann(c(1, 2), 2, 3), "must be one number")
  expect_error(add(c(1, 2), c(1, 2, 3)), "length 3")
  expect_error(classical_to_state(list(p = 1), 1), "no field")
  expect_error(classical_to_state(1:6, 1), "named")
  expect_error(lambert(c(1, 0, 0), c(0, 1, 0), 1, 1, "sideways"), "prograde")
})

test_that("a good call returns the documented shapes", {
  state <- propagate(list(r = c(1, 0, 0), v = c(0, 1, 0)), pi / 2, 1)
  expect_named(state, c("r", "v"))
  expect_equal(state$r, c(0, 1, 0), tolerance = 1e-12)
  expect_equal(state$v, c(-1, 0, 0), tolerance = 1e-12)
  expect_equal(add(c(1, 2, 3), c(4, 5, 6)), c(5, 7, 9))
  expect_equal(dot(c(1, 2, 3), c(4, 5, 6)), 32)
  expect_equal(norm(c(3, 4, 0)), 5)
  expect_equal(cross(c(1, 0, 0), c(0, 1, 0)), c(0, 0, 1))
  expect_named(hohmann(7000, 42164, 398600.4418), c("dv1", "dv2", "tof"))
  lam <- lambert(c(7000, 0, 0), c(0, 8000, 0), 3000, 398600.4418, "prograde")
  expect_named(lam, c("v1", "v2"))
  expect_equal(lambert(c(7000, 0, 0), c(0, 8000, 0), 3000, 398600.4418, 0), lam)
  expect_true(is.finite(hohmann_f32 <- hohmann_f32(7000, 42164, 398600.4418)[["dv1"]]))
})

test_that("the error helpers and the version work", {
  expect_equal(error_kind(257L), 1L)
  expect_equal(error_kind_name(1L), "invalid_input")
  expect_true(nzchar(orbit_version()))
})
