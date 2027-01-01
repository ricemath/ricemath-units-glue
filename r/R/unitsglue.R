#' Check the result of a call of the C library and raise an R error.
#' @noRd
check_result <- function(res, call = sys.call(-1)) {
  if (res$code == 0L) {
    return(res$value)
  }
  kind <- bitwAnd(res$code, 255L)
  name <- .Call(C_error_kind_name, kind)
  position <- if (res$index >= 0) res$index else NA_real_
  text <- paste0(name, if (nzchar(res$field)) paste0(": ", res$field) else "",
                 if (nzchar(res$reason)) paste0(": ", res$reason) else "")
  if (!is.na(position)) {
    text <- paste0(text, " (at byte ", position, ")")
  }
  stop(structure(
    class = c(paste0("unitsglue_", tolower(name)), "unitsglue_error", "error", "condition"),
    list(message = text, call = call, kind = name, code = res$code,
         position = position, field = res$field)
  ))
}

#' @noRd
as_unit <- function(x) {
  if (!inherits(x, "unitsglue_unit")) {
    stop("the argument is not a unit: use find_unit or parse_unit", call. = FALSE)
  }
  unclass(x)
}

#' @noRd
new_unit <- function(raw) structure(raw, class = "unitsglue_unit")

#' @noRd
text_arg <- function(x) {
  if (!is.character(x) || length(x) != 1L || is.na(x)) {
    stop("the argument must be one text", call. = FALSE)
  }
  x
}

#' @noRd
number_arg <- function(x) {
  if (!is.numeric(x)) {
    stop("the value must be a number", call. = FALSE)
  }
  as.double(x)
}

#' @noRd
int_arg <- function(x) {
  if (!is.numeric(x) || length(x) != 1L || is.na(x) || x != round(x) || abs(x) > 2147483647) {
    stop("the argument must be one whole number", call. = FALSE)
  }
  as.integer(x)
}

#' The unit of a symbol, with or without a prefix.
#' @param symbol One text, for example "ft".
#' @return A unit.
#' @export
find_unit <- function(symbol) {
  new_unit(check_result(.Call(C_find_unit, text_arg(symbol))))
}

#' The unit of a unit expression, for example "kg*m/s^2".
#' @param text One text.
#' @return A unit.
#' @export
parse_unit <- function(text) {
  new_unit(check_result(.Call(C_parse_unit, text_arg(text))))
}

#' The prefix of a symbol.
#' @param symbol One text, for example "k".
#' @return A list with symbol, name and exponent.
#' @export
find_prefix <- function(symbol) {
  check_result(.Call(C_find_prefix, text_arg(symbol)))
}

#' A list with `nominal` and `std_dev` is a value with its standard deviation.
#' @noRd
is_measured <- function(x) {
  is.list(x) && !is.null(x$nominal) && !is.null(x$std_dev)
}

#' @noRd
measured_call <- function(symbol, value, from, to) {
  n <- length(value$nominal)
  res <- check_result(.Call(symbol, number_arg(value$nominal), number_arg(value$std_dev), from, to))
  list(nominal = res[seq_len(n)], std_dev = res[n + seq_len(n)])
}

#' Convert values from one unit to another.
#' @param value A numeric vector, or a list with `nominal` and `std_dev`, which gives
#'   a list with the same two names.
#' @param from,to Units.
#' @return A numeric vector.
#' @export
convert <- function(value, from, to) {
  if (is_measured(value)) {
    return(measured_call(C_convert_u, value, as_unit(from), as_unit(to)))
  }
  check_result(.Call(C_convert, number_arg(value), as_unit(from), as_unit(to)))
}

#' Convert values between two unit expressions.
#' @param value A numeric vector.
#' @param from,to Texts, for example "ft" and "m".
#' @return A numeric vector.
#' @export
convert_text <- function(value, from, to) {
  if (is_measured(value)) {
    return(measured_call(C_convert_text_u, value, text_arg(from), text_arg(to)))
  }
  check_result(.Call(C_convert_text, number_arg(value), text_arg(from), text_arg(to)))
}

#' The product of two linear units.
#' @param a,b Units.
#' @return A unit.
#' @export
product <- function(a, b) {
  new_unit(check_result(.Call(C_product, as_unit(a), as_unit(b))))
}

#' The quotient of two linear units.
#' @param a,b Units.
#' @return A unit.
#' @export
quotient <- function(a, b) {
  new_unit(check_result(.Call(C_quotient, as_unit(a), as_unit(b))))
}

#' The power of a linear unit.
#' @param u A unit.
#' @param k A whole number.
#' @return A unit.
#' @export
power <- function(u, k) {
  new_unit(check_result(.Call(C_power, as_unit(u), int_arg(k))))
}

#' The root of a linear unit.
#' @param u A unit.
#' @param n A whole number.
#' @return A unit.
#' @export
root <- function(u, n) {
  new_unit(check_result(.Call(C_root, as_unit(u), int_arg(n))))
}

#' The value of the factor of a unit.
#' @param u A unit.
#' @return One number.
#' @export
factor_value <- function(u) {
  check_result(.Call(C_factor_value, as_unit(u)))
}

#' The conversion map from one unit to another.
#' @param from,to Units.
#' @return A list: ratio, pi and zero.
#' @export
conversion <- function(from, to) {
  v <- check_result(.Call(C_conversion, as_unit(from), as_unit(to)))
  list(ratio = v[1] / v[2], pi = as.integer(v[3]), zero = v[4] / v[5])
}

#' Convert an exact fraction from one unit to another.
#' @param value One text for an exact fraction, for example "32/1" or "-5".
#' @param from,to Units.
#' @return One text, a fraction such as "0/1".
#' @export
convert_exact <- function(value, from, to) {
  check_result(.Call(C_convert_exact, text_arg(value), as_unit(from), as_unit(to)))
}

#' The arguments of a function of another ricemath library.
#' @param krate,function_name,variant Texts, for example "ricemath-psychro", "calc_from_rel_hum", "si".
#' @return A list of arguments. Each has krate, function, variant, name, stated,
#'   expression, role ("input" or "output") and unit.
#' @export
arguments <- function(krate, function_name, variant) {
  rows <- check_result(.Call(C_arguments, text_arg(krate), text_arg(function_name), text_arg(variant)))
  lapply(rows, new_argument)
}

#' One argument of a function of another ricemath library, found by its name.
#' @param krate,function_name,variant,name Texts.
#' @return An argument (see `arguments`).
#' @export
find_argument <- function(krate, function_name, variant, name) {
  new_argument(check_result(.Call(C_find_argument, text_arg(krate), text_arg(function_name),
                                  text_arg(variant), text_arg(name))))
}

#' Check the unit of your value against an argument.
#' @param argument An argument from `find_argument` or `arguments`.
#' @param unit The unit of your value.
#' @return A list: ratio, pi and zero, the map from your unit to the stated unit.
#' @export
check_argument <- function(argument, unit) {
  if (!inherits(argument, "unitsglue_argument")) {
    stop("the argument is not an argument: use find_argument or arguments", call. = FALSE)
  }
  v <- check_result(.Call(C_check_argument, as_unit(argument$unit), as_unit(unit)))
  list(ratio = v[1] / v[2], pi = as.integer(v[3]), zero = v[4] / v[5])
}

#' @noRd
new_argument <- function(row) {
  row$unit <- new_unit(row$unit)
  structure(row, class = "unitsglue_argument")
}

#' @export
print.unitsglue_argument <- function(x, ...) {
  cat("<argument>", x$name, x$role, x$stated, "\n")
  invisible(x)
}

#' The base form of 7 exponents.
#' @param exponents Seven whole numbers (kg, m, s, A, K, mol, cd).
#' @return One text.
#' @export
format_base <- function(exponents) {
  if (!is.numeric(exponents) || length(exponents) != 7L || anyNA(exponents) ||
        any(exponents != round(exponents)) || any(abs(exponents) > 2147483647)) {
    stop("the exponents must be seven whole numbers", call. = FALSE)
  }
  check_result(.Call(C_format_base, as.integer(exponents)))
}

#' The symbol of a unit of the table.
#' @param u A unit.
#' @return One text.
#' @export
symbol_of <- function(u) {
  check_result(.Call(C_symbol_of, as_unit(u)))
}

#' The version of the C library.
#' @return One text.
#' @export
unitsglue_version <- function() {
  .Call(C_version)
}

#' The seven exponents of a unit.
#' @param x A unit.
#' @param ... Not used.
#' @return An integer vector.
#' @export
exponents <- function(x, ...) {
  readBin(as_unit(x)[1:28], "integer", n = 7L, size = 4L)
}

#' @noRd
i128_double <- function(raw16) {
  w <- readBin(raw16, "integer", n = 4L, size = 4L)
  u <- ifelse(w < 0, w + 4294967296, w)
  lo <- u[1] + u[2] * 4294967296
  hi <- u[3] + w[4] * 4294967296
  lo + hi * 18446744073709551616
}

#' The fields of a unit: exponents, pi, factor and offset as fractions of doubles.
#' @param u A unit.
#' @return A list.
#' @export
unit_fields <- function(u) {
  r <- as_unit(u)
  list(
    exponents = readBin(r[1:28], "integer", n = 7L, size = 4L),
    pi = readBin(r[29:32], "integer", n = 1L, size = 4L),
    factor = c(num = i128_double(r[33:48]), den = i128_double(r[49:64])),
    offset = c(num = i128_double(r[65:80]), den = i128_double(r[81:96])),
    value = readBin(r[97:104], "double", n = 1L, size = 8L)
  )
}

#' @export
print.unitsglue_unit <- function(x, ...) {
  cat("<unit> exponents", paste(exponents(x), collapse = ","),
      "factor", format(factor_value(x), digits = 15), "\n")
  invisible(x)
}

#' The id and the shape of a bulk function.
#' @param name One text: `convert`, `convert_u` or `factor_value`.
#' @return A list with `id`, `inputs` and `results` (the numbers of columns).
#' @export
bulk_shape <- function(name) {
  v <- check_result(.Call(C_bulk_find, text_arg(name)))
  if (v[1L] < 0L) {
    stop(paste0("unknown bulk function: ", name), call. = FALSE)
  }
  list(id = v[1L], inputs = bitwAnd(v[2L], 255L), results = bitwShiftR(v[2L], 8L))
}

#' Run a bulk function on a whole column with one call of the C library.
#'
#' A bulk call has no formula of its own: each row uses the plain function (`convert`,
#' `convert_u`, `factor_value`; the sources are in the function list). A unit is its index in the
#' unit table, written as a real number. A column of length 1 is used for every row.
#' @param name The name of a bulk function.
#' @param inputs A list of numeric vectors (or data frame columns), one for each input.
#' @param summary `TRUE` to get the count, the mean, the standard deviation, the smallest and the
#'   largest result of each result column, made by the library in the same pass.
#' @param limits A numeric vector (at most 16): for each limit, the results below it and at or above it.
#' @param histogram `c(low, high, bins)` (1 to 512 bins): a histogram with counts below and above.
#' @param first_row The number of the first row of this call in the whole file (for the row numbers
#'   of the smallest and the largest result when the file is read in chunks).
#' @return A list with `results` (a list of numeric vectors) and `status` (integer codes).
#'   A failed row is NA in each result and its code is in `status`. When a statistics argument
#'   is given, the list also has `statistics`: one `unitsglue_statistics` for each result column,
#'   with named fields; join two of them with `merge_statistics`. The statistics describe the
#'   results of the formula, not the uncertainty of the inputs; a failed row is counted and left
#'   out of the mean, the limits and the histogram.
#' @export
call_batch <- function(name, inputs, summary = FALSE, limits = NULL, histogram = NULL,
                       first_row = 0) {
  shape <- bulk_shape(name)
  inputs <- lapply(unname(as.list(inputs)), number_arg)
  if (length(inputs) != shape$inputs) {
    stop(paste0(name, " takes ", shape$inputs, " inputs"), call. = FALSE)
  }
  lens <- vapply(inputs, length, 0L)
  long <- lens[lens != 1L]
  rows <- if (length(long)) long[1L] else 1L
  if (any(long != rows)) {
    stop("a column has a wrong length", call. = FALSE)
  }
  wanted <- isTRUE(summary) || !is.null(limits) || !is.null(histogram)
  stats <- NULL
  if (wanted) {
    request <- list(summary = isTRUE(summary),
                    limits = if (is.null(limits)) NULL else as.double(limits),
                    histogram = if (is.null(histogram)) NULL else as.double(histogram))
    res <- check_result(.Call(C_call_batch_stats, shape$id, inputs, as.double(rows),
                              as.double(first_row), request))
    stats <- lapply(res[[3L]], new_statistics)
  } else {
    res <- check_result(.Call(C_call_batch, shape$id, inputs, as.double(rows)))
  }
  status <- res[[2L]]
  results <- lapply(res[[1L]], function(x) {
    x[status != 0L] <- NA_real_
    x
  })
  out <- list(results = results, status = status)
  if (wanted) {
    out$statistics <- stats
  }
  out
}

#' The named fields of the statistics of one result column.
#' @noRd
new_statistics <- function(col) {
  view <- col$view
  fields <- list(state = col$state, limits = col$limits, counts = col$counts, edges = col$edges,
                 view = view)
  if (!is.null(view)) {
    fields$count <- view[1L]
    fields$failed <- view[2L]
    fields$mean <- view[3L]
    fields$std_dev <- view[4L]
    fields$min_row <- view[5L]
    fields$min_value <- view[6L]
    fields$max_row <- view[7L]
    fields$max_value <- view[8L]
  }
  if (!is.null(col$limits)) {
    n <- length(col$limits) %/% 3L
    fields$limit_counts <- data.frame(limit = col$limits[seq_len(n)],
                                      below = col$limits[n + seq_len(n)],
                                      at_or_above = col$limits[2L * n + seq_len(n)])
  }
  if (!is.null(col$counts)) {
    fields$histogram <- list(counts = col$counts, below = col$edges[3L], above = col$edges[4L])
  }
  structure(fields, class = "unitsglue_statistics")
}

#' Join the statistics of two parts (for example two threads or two chunks of a file).
#'
#' Both must have the same limits and the same histogram. The counts, the smallest and the largest
#' result agree with one call over the joined input; the last bits of the mean and the standard
#' deviation can differ.
#' @param a,b Two `unitsglue_statistics` of the same result column, from `call_batch`.
#' @return A `unitsglue_statistics`.
#' @export
merge_statistics <- function(a, b) {
  if (!inherits(a, "unitsglue_statistics") || !inherits(b, "unitsglue_statistics")) {
    stop("the arguments are not statistics: use call_batch", call. = FALSE)
  }
  new_statistics(check_result(.Call(C_stats_merge, unclass(a), unclass(b))))
}

#' Convert values with individual unit texts to one target unit.
#' @param values Numeric values, one for each source unit.
#' @param from A character vector of unit texts with the same length as values.
#' @param to One target unit text.
#' @return A list with values (NaN for failed rows), integer status, converted, failed,
#'   first_failed (zero-based, NA when absent), dimension and has_first_failed.
#' @export
convert_table <- function(values, from, to) {
  values <- number_arg(values)
  if (!is.character(from) || anyNA(from) || length(from) != length(values)) {
    stop("from must contain one unit text per value", call. = FALSE)
  }
  check_result(.Call(C_convert_table, values, enc2utf8(from), enc2utf8(text_arg(to))))
}
