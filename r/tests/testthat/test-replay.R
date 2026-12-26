# Given the native results of the fixture cases, when every R function runs on the same
# inputs, then status, error field and result bits equal the native ones.

native_order <- c(
  "true_from_eccentric", "eccentric_from_true", "mean_from_eccentric", "true_from_hyperbolic",
  "hyperbolic_from_true", "mean_from_hyperbolic", "eccentric_from_mean", "hyperbolic_from_mean",
  "true_from_parabolic_mean", "parabolic_mean_from_true", "true_from_mean", "stumpff_c2",
  "stumpff_c3", "classical_to_state", "state_to_classical", "equinoctial_to_state",
  "state_to_equinoctial", "classical_to_equinoctial", "equinoctial_to_classical", "propagate",
  "j2_rates", "hohmann", "bielliptic", "plane_change", "combined_plane_change",
  "universal_anomaly", "sun_synchronous_inclination", "lambert", "classical_to_delaunay",
  "delaunay_to_classical", "flight_path_angle", "radius_at_true", "speed_at_true",
  "true_at_radius", "mean_longitude_from_true", "eccentric_longitude_from_mean",
  "true_longitude_from_mean", "nodal_period", "apsidal_period",
  "sun_synchronous_semi_major_axis", "time_of_flight", "true_at_time", "lambert_multi",
  "lambert_min_energy", "lambert_parabolic_time", "departure_delta_v", "phasing",
  "rendezvous_phase_angle", "propagate_j2_secular", "add", "sub", "scale", "dot", "cross",
  "norm", "lambert_izzo", "lambert_izzo_multi"
)

# The relative-motion and low-thrust functions have no native replay rows; test-relative.R runs them.
relative_names <- c(
  "hill_drift_per_orbit", "hill_drift_rate", "edelbaum_delta_v", "edelbaum_start_yaw",
  "constant_acceleration_time", "oberth_excess_speed", "ground_track_shift",
  "cw_state_transition", "cw_propagate", "cw_two_impulse", "repeat_ground_track_semi_major_axis"
)

to_hex <- function(x) {
  paste(as.character(writeBin(x, raw(), size = 8L, endian = "big")), collapse = "")
}

from_hex <- function(text) {
  if (text == "-") {
    return(numeric())
  }
  vapply(strsplit(text, ",", fixed = TRUE)[[1L]], function(h) {
    bytes <- as.raw(strtoi(substring(h, seq(1L, 15L, 2L), seq(2L, 16L, 2L)), 16L))
    readBin(bytes, "double", n = 1L, size = 8L, endian = "big")
  }, numeric(1L), USE.NAMES = FALSE)
}

unflatten <- function(spec, values) {
  args <- list()
  at <- 0L
  for (arg in spec) {
    if (arg$kind == "scalar") {
      args[[length(args) + 1L]] <- values[at + 1L]
      at <- at + 1L
    } else if (arg$kind == "vector") {
      args[[length(args) + 1L]] <- values[at + 1:3]
      at <- at + 3L
    } else {
      item <- list()
      for (k in seq_along(arg$fields)) {
        item[[arg$fields[k]]] <- values[at + seq_len(arg$sizes[k])]
        at <- at + arg$sizes[k]
      }
      args[[length(args) + 1L]] <- item
    }
  }
  stopifnot(at == length(values))
  args
}

results_path <- Sys.getenv("RICEMATH_ORBIT_RESULTS")

test_that("the function list is the exported list", {
  specs <- ricemathorbit:::.rmo_specs
  # The three-body and covariance functions have no row in the native fixture replay;
  # test-three-body.R covers them against tests/data.
  not_in_fixtures <- c(
    "cr3bp_mass_ratio", "cr3bp_acceleration", "jacobi_constant", "lagrange_points",
    "cr3bp_angular_rate", "cr3bp_to_si", "cr3bp_from_si", "cr3bp_time_to_si",
    "cr3bp_time_from_si", "state_transition_matrix", "propagate_covariance",
    "propagate_covariance_with_noise"
  )
  expect_setequal(setdiff(names(specs), not_in_fixtures), c(native_order, relative_names))
  for (name in c(native_order, relative_names)) {
    expect_true(is.function(get(name, envir = asNamespace("ricemathorbit"))))
    expect_true(is.function(get(paste0(name, "_f32"), envir = asNamespace("ricemathorbit"))))
  }
})

test_that("every native result row is reproduced bit for bit", {
  skip_if(results_path == "", "RICEMATH_ORBIT_RESULTS is not set")
  specs <- ricemathorbit:::.rmo_specs
  lines <- readLines(results_path)
  end <- grep("^END ", lines)
  expect_equal(length(end), 1L)
  expect_equal(end, length(lines))
  rows <- strsplit(lines[-end], "\t", fixed = TRUE)
  expect_gt(length(rows), 1000L)
  seen <- character()
  differences <- character()
  for (row in rows) {
    expect_equal(length(row), 8L)
    # Numbers from 62 up are functions that the R package does not offer yet.
    if (as.integer(row[3L]) >= length(native_order)) {
      next
    }
    name <- native_order[as.integer(row[3L]) + 1L]
    suffix <- if (row[2L] == "f32") "_f32" else ""
    spec <- specs[[name]]
    args <- unflatten(spec, from_hex(row[5L]))
    expected_status <- as.integer(row[7L])
    if (expected_status == 1L && spec[[1L]]$kind == "struct") {
      expected_status <- expected_status + 256L
    }
    status <- 0L
    field <- "-"
    output <- "-"
    result <- tryCatch(
      do.call(get(paste0(name, suffix), envir = asNamespace("ricemathorbit")), args),
      ricemath_orbit_error = function(e) e
    )
    if (inherits(result, "ricemath_orbit_error")) {
      status <- result$status
      field <- if (nzchar(result$field)) result$field else "-"
    } else {
      output <- paste(vapply(unlist(result, use.names = FALSE), to_hex, ""), collapse = ",")
    }
    seen <- c(seen, row[4L])
    got <- paste(status, field, output, sep = "\t")
    want <- paste(expected_status, row[8L], row[6L], sep = "\t")
    if (got != want) {
      differences <- c(differences, sprintf("%s %s %s: want %s got %s", row[4L], row[2L], name, want, got))
    }
  }
  expect_equal(anyDuplicated(seen), 0L)
  expect_equal(head(differences, 10L), character())
})
