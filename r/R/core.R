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

.rmo_raise <- function(full, reply) {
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

.rmo_run <- function(name, single, args, shape, names, sizes) {
  full <- if (single) paste0(name, "_f32") else name
  flat <- unlist(args, use.names = FALSE)
  reply <- .Call(C_rmo_call, name, single, as.numeric(flat))
  if (reply$status != 0L) {
    .rmo_raise(full, reply)
  }
  .rmo_shape(reply$value, shape, names, sizes)
}

# Measured inputs: the code below runs only when an argument has the class "uncertain".
# The caller's class gives nominal(), std_dev() and, optionally, covariance(a, b); the caller's
# operators (+, -, *) build each result. C gives the plain value and the gradient.

.rmo_any_u <- function(args) {
  for (a in args) {
    if (inherits(a, "uncertain")) {
      return(TRUE)
    }
    if (is.list(a) && !is.object(a)) {
      for (b in a) {
        if (inherits(b, "uncertain")) {
          return(TRUE)
        }
      }
    }
  }
  FALSE
}

.rmo_find <- function(name, x) {
  for (env in c(rev(sys.frames()), list(globalenv()))) {
    f <- get0(name, envir = env, mode = "function")
    if (!is.null(f)) {
      return(f)
    }
  }
  NULL
}

.rmo_fault <- function(full, label, position, reason) {
  status <- 1L + 256L * (position + 1L)
  .rmo_raise(full, list(
    status = status, kind = .Call(C_rmo_kind, status, FALSE),
    kind_name = .Call(C_rmo_kind, status, TRUE), position = position, field = label,
    reason = reason, expected = NA_real_, found = NA_real_, index = NA_real_,
    expected_value = NA_real_, found_value = NA_real_
  ))
}

.rmo_read <- function(full, item, label, position) {
  if (!inherits(item, "uncertain")) {
    return(c(.rmo_num(item, 1L, label), 0))
  }
  get <- function(name) {
    f <- .rmo_find(name, item)
    value <- if (is.null(f)) NULL else f(item)
    if (!is.numeric(value) || length(value) != 1L) {
      .rmo_fault(full, label, position, sprintf("%s() must give one number", name))
    }
    as.numeric(value)
  }
  c(get("nominal"), get("std_dev"))
}

.rmo_flatten <- function(full, given, kinds) {
  items <- list()
  labels <- character()
  revs <- 0
  for (i in seq_along(given)) {
    x <- given[[i]]
    arg <- names(given)[i]
    kind <- kinds[[i]]$kind
    if (kind == "int") {
      if (inherits(x, "uncertain")) {
        stop(structure(class = c("ricemath_orbit_type_error", "error", "condition"), list(
          message = sprintf("%s: '%s' must be a plain whole number", full, arg), call = NULL)))
      }
      revs <- .rmo_num(x, 1L, arg)
    } else if (kind == "scalar") {
      items <- c(items, list(x))
      labels <- c(labels, arg)
    } else if (kind == "vector") {
      if (length(x) != 3L) {
        stop(sprintf("'%s' must be a number vector of length 3", arg), call. = FALSE)
      }
      items <- c(items, if (inherits(x, "uncertain")) list(x) else as.list(x))
      labels <- c(labels, sprintf("%s[%d]", arg, 1:3))
    } else {
      for (k in seq_along(kinds[[i]]$fields)) {
        field <- kinds[[i]]$fields[k]
        size <- kinds[[i]]$sizes[k]
        if (!(is.list(x) || is.numeric(x)) || !(field %in% names(x))) {
          stop(sprintf("'%s' has no field '%s'", arg, field), call. = FALSE)
        }
        part <- if (inherits(x[[field]], "uncertain")) list(x[[field]]) else as.list(x[[field]])
        if (length(part) != size) {
          stop(sprintf("'%s$%s' must have length %d", arg, field, size), call. = FALSE)
        }
        items <- c(items, part)
        labels <- c(labels, if (size == 1L) sprintf("%s$%s", arg, field)
                    else sprintf("%s$%s[%d]", arg, field, seq_len(size)))
      }
    }
  }
  list(items = items, labels = labels, revs = revs)
}

.rmo_corr <- function(items, sds) {
  n <- length(items)
  corr <- diag(n)
  linked <- FALSE
  for (i in seq_len(n - 1L)) {
    for (j in (i + 1L):n) {
      a <- items[[i]]
      b <- items[[j]]
      if (!(inherits(a, "uncertain") && inherits(b, "uncertain") && sds[i] > 0 && sds[j] > 0)) {
        next
      }
      rho <- 0
      if (identical(a, b)) {
        rho <- 1
      } else {
        f <- .rmo_find("covariance", a)
        if (!is.null(f)) {
          rho <- as.numeric(f(a, b)) / (sds[i] * sds[j])
        }
      }
      if (is.finite(rho) && rho != 0) {
        corr[i, j] <- corr[j, i] <- rho
        linked <- TRUE
      }
    }
  }
  if (linked) as.numeric(corr) else NULL
}

.rmo_native_propagate <- function(name, single, nominals, sds, corr, revs) {
  .Call(C_rmo_propagate, name, single, nominals, sds, corr, revs)
}

.rmo_condition <- function(text, classes) {
  structure(class = c(classes, "condition"), list(message = text, call = NULL))
}

.rmo_measured <- function(name, single, given, kinds, propagatable, shape, onames, sizes) {
  full <- if (single) paste0(name, "_f32") else name
  if (!propagatable) {
    stop(.rmo_condition(
      sprintf("%s takes plain numbers only; a measured number was given in an array", full),
      c("ricemath_orbit_type_error", "error")))
  }
  flat <- .rmo_flatten(full, given, kinds)
  items <- flat$items
  n <- length(items)
  read <- vapply(seq_len(n), function(i) .rmo_read(full, items[[i]], flat$labels[i], i - 1L),
                 numeric(2L))
  nominals <- read[1L, ]
  sds <- read[2L, ]
  reply <- .rmo_native_propagate(name, single, nominals, sds, .rmo_corr(items, sds), flat$revs)
  if (reply$status != 0L) {
    .rmo_raise(full, reply)
  }
  labels <- if (length(onames) == 0L) {
    sprintf("%s[%d]", name, seq_along(reply$value))
  } else if (shape == "list") {
    unlist(lapply(seq_along(onames), function(k)
      if (sizes[k] == 1L) onames[k] else sprintf("%s[%d]", onames[k], seq_len(sizes[k]))))
  } else {
    onames
  }
  if (shape == "scalar") {
    labels <- name
  }
  result <- vector("list", length(reply$value))
  lost <- character()
  near <- integer()
  for (k in seq_along(result)) {
    kind <- reply$note[k] %% 256L
    if (kind == 1L) {
      near <- c(near, reply$note[k] %/% 256L - 1L)
    }
    if (kind == 2L) {
      lost[labels[k]] <- reply$text[k]
      result[[k]] <- NA_real_
      next
    }
    total <- reply$value[k]
    for (i in seq_len(n)) {
      if (inherits(items[[i]], "uncertain")) {
        total <- total + reply$grad[(k - 1L) * n + i] * (items[[i]] - nominals[i])
      }
    }
    result[[k]] <- total
  }
  if (length(lost) == length(result)) {
    stop(.rmo_condition(
      sprintf("%s: unavailable (output %s: %s)", full, labels[1L], lost[[1L]]),
      c("ricemath_orbit_error", "error")))
  }
  for (position in sort(unique(near))) {
    warning(.rmo_condition(
      sprintf("%s: input %s is within 2 standard deviations of a limit", full,
              flat$labels[position + 1L]),
      c("near_limit", "ricemath_orbit_near_limit", "warning")))
  }
  out <- .rmo_shape(result, shape, onames, sizes)
  if (length(lost) > 0L) {
    attr(out, "unavailable") <- lost
  }
  out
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
