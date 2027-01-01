# Text inputs and mixed TLE records use dedicated native entries.
.rmo_text_arg <- function(x, arg) {
  if (!is.character(x) || length(x) != 1L || is.na(x)) {
    stop(sprintf("'%s' must be one non-missing string", arg), call. = FALSE)
  }
  x
}

.rmo_tle_reply <- function(name, reply) {
  if (reply$status != 0L) .rmo_raise(name, reply)
  reply$value
}

tle_checksum <- function(line) {
  .rmo_tle_reply("tle_checksum", .Call(C_rmo_tle_checksum, .rmo_text_arg(line, "line")))
}

parse_tle <- function(line1, line2) {
  .rmo_tle_reply("parse_tle", .Call(C_rmo_parse_tle,
    .rmo_text_arg(line1, "line1"), .rmo_text_arg(line2, "line2")))
}

sgp4_init <- function(tle, gravity = 0) {
  fields <- c("satnum", "epoch_year", "epoch_day", "ndot", "nddot", "bstar",
              "eccentricity", "inclination", "raan", "arg_perigee", "mean_anomaly",
              "mean_motion", "rev_number", "element_number", "ephemeris_type")
  values <- .rmo_struct(tle, fields, rep(1L, length(fields)), "tle")
  for (field in c("satnum", "epoch_year", "rev_number", "element_number", "ephemeris_type")) {
    x <- values[match(field, fields)]
    limit <- if (field == "ephemeris_type") 255 else 4294967295
    if (!is.finite(x) || x < 0 || x > limit || x != floor(x)) {
      stop(sprintf("'tle$%s' must be a whole number in range", field), call. = FALSE)
    }
  }
  classification <- .rmo_text_arg(tle$classification, "tle$classification")
  designator <- .rmo_text_arg(tle$designator, "tle$designator")
  if (nchar(classification, type = "bytes") != 1L || nchar(designator, type = "bytes") != 8L) {
    stop("classification and designator must contain 1 and 8 bytes", call. = FALSE)
  }
  gravity <- .rmo_num(gravity, 1L, "gravity")
  if (!is.finite(gravity) || gravity != floor(gravity) ||
      gravity < -2147483648 || gravity > 2147483647) {
    stop("'gravity' must be a signed 32-bit whole number", call. = FALSE)
  }
  structure(.rmo_tle_reply("sgp4_init", .Call(C_rmo_sgp4_init,
    as.numeric(values), classification, designator, gravity)), class = "orbit_sgp4")
}
