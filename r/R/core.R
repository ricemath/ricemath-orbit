# Helpers shared by the generated functions. Nothing here keeps state.

.rmo_num <- function(x, n, arg) {
  if (!(is.numeric(x) || is.logical(x)) || length(x) != n) {
    what <- if (n == 1L) "one number" else sprintf("a number vector of length %d", n)
    stop(sprintf("'%s' must be %s", arg, what), call. = FALSE)
  }
  as.numeric(x)
}

.rmo_struct <- function(x, fields, sizes, arg) {
  if (!(is.list(x) || is.numeric(x)) || is.null(names(x))) {
    stop(sprintf("'%s' must be a named list or a named number vector", arg), call. = FALSE)
  }
  parts <- vector("list", length(fields))
  for (k in seq_along(fields)) {
    if (!(fields[k] %in% names(x))) {
      stop(sprintf("'%s' has no field '%s'", arg, fields[k]), call. = FALSE)
    }
    parts[[k]] <- .rmo_num(x[[fields[k]]], sizes[k], paste0(arg, "$", fields[k]))
  }
  unlist(parts, use.names = FALSE)
}

.rmo_direction <- function(x) {
  if (is.character(x) && length(x) == 1L) {
    pick <- match(x, c("prograde", "retrograde"))
    if (is.na(pick)) {
      stop("'direction' must be 'prograde' or 'retrograde' (or 0 or 1)", call. = FALSE)
    }
    return(as.numeric(pick - 1L))
  }
  .rmo_num(x, 1L, "direction")
}

.rmo_shape <- function(value, shape, names, sizes) {
  if (shape == "scalar") {
    return(value[[1L]])
  }
  if (shape == "vector") {
    return(value)
  }
  if (shape == "named") {
    names(value) <- names
    return(value)
  }
  ends <- cumsum(sizes)
  result <- lapply(seq_along(names), function(k) value[(ends[k] - sizes[k] + 1L):ends[k]])
  names(result) <- names
  result
}

.rmo_run <- function(name, single, args, shape, names, sizes) {
  full <- if (single) paste0(name, "_f32") else name
  flat <- unlist(args, use.names = FALSE)
  reply <- .Call(C_rmo_call, name, single, as.numeric(flat))
  if (reply$status != 0L) {
    text <- reply$reason
    if (nzchar(reply$field)) {
      text <- sprintf("%s: %s", reply$field, text)
    }
    condition <- structure(
      class = c("ricemath_orbit_error", "error", "condition"),
      list(
        message = sprintf("%s: %s (%s)", full, reply$kind_name, text),
        call = NULL,
        status = reply$status, kind = reply$kind, kind_name = reply$kind_name,
        position = reply$position, field = reply$field, reason = reply$reason,
        expected = reply$expected, found = reply$found, index = reply$index,
        expected_value = reply$expected_value, found_value = reply$found_value
      )
    )
    stop(condition)
  }
  .rmo_shape(reply$value, shape, names, sizes)
}

#' Version of the C library.
#' @export
orbit_version <- function() {
  .Call(C_rmo_version)
}

#' Kind number of an error status.
#' @export
error_kind <- function(code) {
  .Call(C_rmo_kind, as.integer(code), FALSE)
}

#' Kind name of an error status.
#' @export
error_kind_name <- function(code) {
  .Call(C_rmo_kind, as.integer(code), TRUE)
}
