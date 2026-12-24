# Given measured inputs from a small offline caller class, when the R functions run, then the
# results, warnings and errors follow the uncertainty rules of the library.

# --- the caller's class: a linear form in independent unit variables ---
var_u <- function(nominal, sd, id = paste0("v", sample.int(1e9, 1L))) {
  terms <- stats_named(sd, id)
  structure(list(nominal = nominal, terms = terms), class = "uncertain")
}
stats_named <- function(sd, id) {
  out <- sd
  names(out) <- id
  out
}
fixed_u <- function(nominal, sd) {
  structure(list(nominal = nominal, terms = c(f = 0), fixed = sd), class = c("fixed", "uncertain"))
}
nominal <- function(x) x$nominal
std_dev <- function(x) if (is.null(x$fixed)) sqrt(sum(x$terms^2)) else x$fixed
covariance <- function(a, b) {
  shared <- intersect(names(a$terms), names(b$terms))
  sum(a$terms[shared] * b$terms[shared])
}
Ops.uncertain <- function(e1, e2) {
  terms_of <- function(x) if (inherits(x, "uncertain")) x$terms else c()
  nom_of <- function(x) if (inherits(x, "uncertain")) x$nominal else x
  sign <- switch(.Generic, "+" = 1, "-" = -1, "*" = NA, stop("unsupported"))
  if (is.na(sign)) {
    k <- if (inherits(e1, "uncertain")) e2 else e1
    u <- if (inherits(e1, "uncertain")) e1 else e2
    return(structure(list(nominal = u$nominal * k, terms = u$terms * k), class = "uncertain"))
  }
  a <- terms_of(e1)
  b <- sign * terms_of(e2)
  keys <- union(names(a), names(b))
  out <- vapply(keys, function(k) {
    (if (k %in% names(a)) a[[k]] else 0) + (if (k %in% names(b)) b[[k]] else 0)
  }, numeric(1L))
  structure(list(nominal = nom_of(e1) + sign * nom_of(e2), terms = out), class = "uncertain")
}
# S3 dispatch from inside the package looks in the registry, so register the caller operators.
registerS3method("Ops", "uncertain", Ops.uncertain)
coefficient <- function(x, v) x$terms[[names(v$terms)]] / v$terms[[1L]]

table <- function() {
  path <- file.path("..", "..", "..", "tests", "data", "uncertain_reference.tsv")
  if (!file.exists(path)) {
    return(NULL)
  }
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  lapply(strsplit(lines, "\t", fixed = TRUE), function(p) {
    list(name = p[1L], slot = as.integer(p[2L]) + 1L,
         inputs = as.numeric(strsplit(p[3L], ",", fixed = TRUE)[[1L]]), derivative = as.numeric(p[5L]))
  })
}

test_that("R plain compatibility: plain calls are unchanged", {
  expect_identical(true_from_eccentric(0.5, 0.3), true_from_eccentric(0.5, 0.3))
  expect_type(true_from_eccentric(0.5, 0.3), "double")
  expect_error(true_from_eccentric(0.5, -1), class = "ricemath_orbit_error")
  expect_error(true_from_eccentric("x", 0.3), "must be one number")
  expect_named(hohmann(6778, 42164, 398600.4418), c("dv1", "dv2", "tof"))
  expect_false("ricemathuncertain" %in% loadedNamespaces())
})

test_that("R measured arguments: result matches the reference derivatives", {
  rows <- table()
  skip_if(is.null(rows), "reference file not found")
  checked <- 0L
  for (row in rows) {
    if (grepl(":", row$name, fixed = TRUE) || !exists(row$name, envir = asNamespace("ricemathorbit"))) {
      next
    }
    f <- get(row$name, envir = asNamespace("ricemathorbit"))
    v <- var_u(row$inputs[row$slot], abs(row$inputs[row$slot]) * 1e-4 + 1e-6)
    args <- as.list(row$inputs)
    args[[row$slot]] <- v
    plain <- do.call(f, as.list(row$inputs))
    out <- suppressWarnings(do.call(f, args))
    expect_identical(out$nominal, plain, info = row$name)
    expect_equal(coefficient(out, v), row$derivative, tolerance = 1e-6, info = row$name)
    checked <- checked + 1L
  }
  expect_gt(checked, 20L)
})

test_that("R measured arguments: zero deviation, all measured, structs", {
  out <- hohmann(var_u(6778, 0, "a"), var_u(42164, 5, "b"), var_u(398600.4418, 0, "c"))
  plain <- hohmann(6778, 42164, 398600.4418)
  expect_identical(out$dv1$nominal, plain[["dv1"]])
  expect_null(attr(out, "unavailable"))
  expect_equal(std_dev(true_from_eccentric(var_u(0.5, 0), 0.3)), 0)
  state <- classical_to_state(list(p = var_u(1.2, 1e-3), e = 0.1, i = 0.5, raan = 0.2, argp = 0.3, nu = 0.4), 1)
  expect_identical(state$r[[1L]]$nominal,
                   classical_to_state(list(p = 1.2, e = 0.1, i = 0.5, raan = 0.2, argp = 0.3, nu = 0.4), 1)$r[1L])
  expect_s3_class(phasing(var_u(7000, 1), 0.5, 2, 398600.4418)$dv1, "uncertain")
})

test_that("R retained correlations: one input used twice has no spread in a difference", {
  x <- var_u(0.5, 1e-3, "x")
  d <- true_from_eccentric(x, 0.3) - true_from_eccentric(x, 0.3)
  expect_equal(std_dev(d), 0)
  seen <- list()
  ns <- asNamespace("ricemathorbit")
  real <- get(".rmo_native_propagate", envir = ns)
  unlockBinding(".rmo_native_propagate", ns)
  assign(".rmo_native_propagate", function(name, single, nominals, sds, corr, revs) {
    seen[[length(seen) + 1L]] <<- list(corr)
    real(name, single, nominals, sds, corr, revs)
  }, envir = ns)
  on.exit(assign(".rmo_native_propagate", real, envir = ns))
  true_from_eccentric(x, 0.3)
  expect_null(seen[[1L]][[1L]])
  y <- var_u(0.3, 1e-3, "y")
  mean_from_eccentric(x, x)
  expect_equal(seen[[2L]][[1L]], c(1, 1, 1, 1))
  a <- structure(list(nominal = 0.5, terms = c(p = 1e-3, q = 0)), class = "uncertain")
  b <- structure(list(nominal = 0.3, terms = c(p = 5e-4, q = 5e-4)), class = "uncertain")
  true_from_eccentric(a, b)
  expect_equal(seen[[3L]][[1L]], c(1, sqrt(0.5), sqrt(0.5), 1), tolerance = 1e-12)
  expect_gt(std_dev(true_from_eccentric(a, b)), 0)
  expect_s3_class(y, "uncertain")
})

test_that("R warnings and errors: near_limit, bad std_dev, bad nominal", {
  w <- tryCatch(true_from_eccentric(0.5, var_u(0.999999, 1e-3)), warning = function(w) w)
  expect_s3_class(w, "near_limit")
  expect_match(conditionMessage(w), "input e ")
  out <- suppressWarnings(true_from_eccentric(0.5, var_u(0.999999, 1e-3)))
  expect_true(is.finite(out$nominal))
  for (bad in c(-1, Inf, NaN)) {
    expect_error(true_from_eccentric(0.5, fixed_u(0.3, bad)), "std_dev", class = "ricemath_orbit_error")
  }
  expect_error(true_from_eccentric(0.5, fixed_u(2, 1e-3)), class = "ricemath_orbit_error")
  expect_error(true_from_eccentric(0.5, fixed_u(NaN, 1e-3)), "e", class = "ricemath_orbit_error")
})

test_that("R unavailable fields: lost fields are NA with reasons", {
  expect_error(apsidal_period(1.3, 0.1, 0.5, 1.0, var_u(0.001, 1e-3), 0.7), class = "ricemath_orbit_error")
  ns <- asNamespace("ricemathorbit")
  real <- get(".rmo_native_propagate", envir = ns)
  unlockBinding(".rmo_native_propagate", ns)
  on.exit(assign(".rmo_native_propagate", real, envir = ns))
  fake <- function(lost) {
    function(name, single, nominals, sds, corr, revs) {
      list(status = 0L, value = c(1, 2, 3), std_dev = c(0, 0, 0), note = lost,
           grad = rep(0, 9), text = c("none", "unavailable", "none"))
    }
  }
  assign(".rmo_native_propagate", fake(c(0L, 2L, 0L)), envir = ns)
  out <- hohmann(var_u(1, 0.1), 2, 1)
  expect_true(is.na(out$dv2))
  expect_identical(out$dv1$nominal, 1)
  expect_named(attr(out, "unavailable"), "dv2")
  expect_true(nzchar(attr(out, "unavailable")[["dv2"]]))
  assign(".rmo_native_propagate", fake(c(2L, 2L, 2L)), envir = ns)
  expect_error(hohmann(var_u(1, 0.1), 2, 1), "dv1", class = "ricemath_orbit_error")
})

test_that("R batch rejection: a measured number in an array gives a type error", {
  expect_error(add(list(var_u(1, 0.1), 2, 3), c(1, 2, 3)), "plain numbers only",
               class = "ricemath_orbit_type_error")
  expect_error(lambert(c(1, 0, 0), list(var_u(1, 0.1), 2, 3), 1, 1, 0), "plain numbers only")
})
