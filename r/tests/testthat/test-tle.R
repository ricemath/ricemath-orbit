# Given generated TLE cases, when R calls the C API, then values and errors match.
test_that("TLE parser and checksum replay generated cases", {
  rows <- readLines(file.path("..", "..", "..", "tests", "data", "tle.tsv"))
  fields <- c("satnum", "epoch_year", "epoch_day", "ndot", "nddot", "bstar",
              "eccentricity", "inclination", "raan", "arg_perigee", "mean_anomaly",
              "mean_motion", "rev_number", "element_number")
  accepted <- 0L
  for (row in rows[!startsWith(rows, "#")]) {
    f <- strsplit(row, "\t", fixed = TRUE)[[1L]]
    if (f[1] == "tle_checksum") {
      expect_equal(tle_checksum(f[3]), as.integer(f[4]))
    } else if (f[2] == "-") {
      tle <- parse_tle(f[3], f[4])
      expect_equal(unname(unlist(tle[fields])), as.numeric(f[5:18]), tolerance = 1e-14)
      expect_identical(tle$classification, substr(f[3], 8, 8))
      expect_identical(tle$designator, substr(f[3], 10, 17))
      accepted <- accepted + 1L
      if (tle$mean_motion > 10 && tle$eccentricity < 0.3) {
        for (gravity in 0:1) {
          model <- sgp4_init(tle, gravity)
          expect_s3_class(model, "orbit_sgp4")
          expect_type(model, "raw")
          expect_length(model, 512L)
        }
      }
    } else {
      error <- tryCatch(parse_tle(f[3], f[4]), ricemath_orbit_error = identity)
      expect_s3_class(error, "ricemath_orbit_error")
      expect_identical(error$kind_name, "invalid_input")
      expect_identical(error$field, f[2])
    }
  }
  expect_gt(accepted, 0L)
})

# Given invalid types and ranges, when wrappers run, then they reject them safely.
test_that("TLE wrappers validate types and report native details", {
  expect_error(parse_tle(NA_character_, ""), "line1")
  expect_error(tle_checksum(c("a", "b")), "line")
  expect_error(tle_checksum(1), "line")
  expect_error(sgp4_init(list()), "field")
  rows <- readLines(file.path("..", "..", "..", "tests", "data", "tle.tsv"))
  f <- strsplit(rows[startsWith(rows, "parse_tle\t-\t")][1L], "\t", fixed = TRUE)[[1L]]
  tle <- parse_tle(f[3], f[4])
  expect_error(sgp4_init(tle, 2), class = "ricemath_orbit_error")
  expect_error(sgp4_init(tle, NA_real_), "gravity")
  expect_error(sgp4_init(tle, 0.5), "gravity")
  tle$satnum <- -1
  expect_error(sgp4_init(tle), "satnum")
})
