#' Check the result of a call of the C library and raise an R error.
#' @noRd
check_result <- function(res, call = sys.call(-1)) {
  if (res$code == 0L) {
    return(res$value)
  }
  kind <- bitwAnd(res$code, 255L)
  name <- .Call(C_error_kind_name, kind)
  position <- if (res$index >= 0) res$index else NA_real_
  text <- paste0(name, if (nzchar(res$reason)) paste0(": ", res$reason) else "")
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

#' Convert values from one unit to another.
#' @param value A numeric vector.
#' @param from,to Units.
#' @return A numeric vector.
#' @export
convert <- function(value, from, to) {
  check_result(.Call(C_convert, number_arg(value), as_unit(from), as_unit(to)))
}

#' Convert values between two unit expressions.
#' @param value A numeric vector.
#' @param from,to Texts, for example "ft" and "m".
#' @return A numeric vector.
#' @export
convert_text <- function(value, from, to) {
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
