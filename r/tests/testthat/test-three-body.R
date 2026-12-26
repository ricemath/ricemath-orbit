# Given the three-body and covariance functions, when they run on the rows of
# tests/data/three_body.tsv, then each value is within 64 eps of the oracle; when an
# input is invalid, then the call stops with the argument named.

eps <- .Machine$double.eps
sample_cov <- function() {
  m <- numeric(36L)
  m[c(1L, 8L, 15L, 22L, 29L, 36L)] <- c(1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12)
  m[c(4L, 19L)] <- 3e-10
  m[c(11L, 26L)] <- -5e-10
  list(m = m)
}

test_that("oracle rows agree through R", {
  path <- file.path("..", "..", "..", "tests", "data", "three_body.tsv")
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#")][-1L]
  rows <- 0L
  for (line in lines) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    a <- suppressWarnings(as.numeric(f[3:10]))
    a <- a[!is.na(a)]
    a <- c(a, numeric(8L - length(a)))
    oracle <- as.numeric(f[11L])
    scale <- as.numeric(f[12L])
    d <- function(i) as.integer(substr(f[2L], i, i))
    st <- list(r = a[1:3], v = a[4:6])
    loose <- max(abs(oracle), 1)
    name <- f[1L]
    if (name == "lagrange_points") {
      got <- lagrange_points(a[1])[[d(2L)]][1L]; bound <- loose
    } else if (name == "jacobi_constant" && startsWith(f[2L], "L")) {
      p <- lagrange_points(a[1])[[d(2L)]]
      got <- jacobi_constant(p, c(0, 0, 0), a[1]); bound <- loose
    } else if (name == "jacobi_constant") {
      got <- jacobi_constant(a[1:3], a[4:6], a[7]); bound <- loose
    } else if (name == "cr3bp_acceleration") {
      got <- cr3bp_acceleration(a[1:3], a[4:6], a[7])[d(1L) + 1L]; bound <- loose
    } else if (name == "state_transition_matrix") {
      got <- state_transition_matrix(st, a[7], a[8])$m[6L * d(1L) + d(2L) + 1L]; bound <- scale
    } else if (name == "cr3bp_mass_ratio") {
      got <- cr3bp_mass_ratio(a[1], a[2]); bound <- abs(oracle)
    } else if (name == "cr3bp_angular_rate") {
      got <- cr3bp_angular_rate(a[1], a[2]); bound <- abs(oracle)
    } else if (name == "cr3bp_time_to_si") {
      got <- cr3bp_time_to_si(a[1], a[2]); bound <- abs(oracle)
    } else if (name == "cr3bp_time_from_si") {
      got <- cr3bp_time_from_si(a[1], a[2]); bound <- abs(oracle)
    } else if (name %in% c("cr3bp_to_si", "cr3bp_from_si")) {
      o <- do.call(name, list(st, a[7], a[8]))
      got <- c(o$r, o$v)[d(1L) + 1L]; bound <- abs(oracle)
    } else if (name == "propagate_covariance") {
      got <- propagate_covariance(st, sample_cov(), a[7], a[8])$m[6L * d(1L) + d(2L) + 1L]
      bound <- scale
    } else if (name == "propagate_covariance_with_noise") {
      got <- propagate_covariance_with_noise(st, sample_cov(), sample_cov(), a[7], a[8])$m[6L * d(1L) + d(2L) + 1L]
      bound <- scale
    } else {
      stop(paste("unknown function", name))
    }
    expect_lte(abs(got - oracle), 64 * eps * bound)
    rows <- rows + 1L
  }
  expect_gt(rows, 500L)
})

test_that("an invalid input names the argument", {
  expect_error(cr3bp_mass_ratio(1, 2), "m2")
  expect_equal(cr3bp_mass_ratio_f32(1, 1), 0.5)
})
