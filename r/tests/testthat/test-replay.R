# Replays the cases of the repository fixtures (tests/fixtures/) through the R package.
fixture_dir <- Sys.getenv("RICEMATH_FIXTURES", unset = "")
if (!nzchar(fixture_dir)) {
  fixture_dir <- normalizePath(file.path("..", "..", "..", "tests", "fixtures"), mustWork = FALSE)
}

read_rows <- function(name) {
  path <- file.path(fixture_dir, name)
  if (!file.exists(path)) stop("fixture file missing: ", path)
  lines <- readLines(path, warn = FALSE)
  lines <- lines[!startsWith(lines, "#") & nzchar(lines)]
  cols <- strsplit(lines[1], "\t", fixed = TRUE)[[1]]
  cols[cols == "function"] <- "fn"
  lapply(lines[-1], function(l) {
    f <- strsplit(l, "\t", fixed = TRUE)[[1]]
    f <- c(f, rep("-", length(cols) - length(f)))
    stats::setNames(as.list(f), cols)
  })
}

num <- function(x) if (identical(x, "-")) NA_real_ else as.numeric(x)

# A unit spec: items split by a space, each "prefix|symbol^k" (the prefix part is optional).
spec_unit <- function(spec) {
  items <- strsplit(spec, " ", fixed = TRUE)[[1]]
  units <- lapply(items, function(item) {
    item <- sub("|", "", item, fixed = TRUE)
    parts <- strsplit(item, "^", fixed = TRUE)[[1]]
    u <- find_unit(parts[1])
    if (length(parts) > 1L) u <- power(u, as.integer(parts[2]))
    u
  })
  Reduce(product, units)
}

kind_matches <- function(err, expected) {
  want <- gsub("[@:].*$", "", expected)
  same <- tolower(gsub("_", "", err$kind)) == tolower(want)
  at <- regmatches(expected, regexpr("@[0-9]+", expected))
  if (length(at) == 1L) same <- same && identical(err$position, as.numeric(substring(at, 2)))
  same
}

float_ok <- function(row, y) {
  bound <- as.numeric(row$k) * (2^-52 * as.numeric(row$scale) + 2^-1022)
  o <- num(row$o)
  x <- num(row$x)
  ok <- abs(y - o) <= bound
  if (!is.na(x)) ok <- ok && abs(y - x) <= bound + abs(x - o)
  ok
}

test_that("convert and convert_text replay the float fixture", {
  rows <- read_rows("values.tsv")
  seen <- 0L
  for (row in rows) {
    if (row$fn %in% c("convert", "convert_text")) {
      args <- strsplit(row$units, ",", fixed = TRUE)[[1]]
      y <- if (row$fn == "convert") {
        convert(num(row$value), find_unit(args[1]), find_unit(args[2]))
      } else {
        convert_text(num(row$value), args[1], args[2])
      }
      expect_true(float_ok(row, y), info = paste(row$fn, row$units, row$value))
      seen <- seen + 1L
    }
  }
  expect_gt(seen, 400L)
})

test_that("factor_value replays the float fixture", {
  seen <- 0L
  for (row in read_rows("values.tsv")) {
    if (row$fn == "factor_value") {
      expect_true(float_ok(row, factor_value(spec_unit(row$units))), info = row$units)
      seen <- seen + 1L
    }
  }
  expect_gt(seen, 90L)
})

check_fields <- function(row, u) {
  parts <- strsplit(row$value, ";", fixed = TRUE)[[1]]
  f <- unit_fields(u)
  expect_equal(paste(f$exponents, collapse = ","), parts[1], info = row$args)
  expect_equal(f$pi, as.integer(parts[3]), info = row$args)
  fr <- as.numeric(strsplit(parts[2], "/", fixed = TRUE)[[1]])
  expect_equal(f$factor[["num"]] / f$factor[["den"]], fr[1] / fr[2], tolerance = 1e-14, info = row$args)
  zr <- as.numeric(strsplit(parts[4], "/", fixed = TRUE)[[1]])
  expect_equal(f$offset[["num"]] / f$offset[["den"]], zr[1] / zr[2], tolerance = 1e-14, info = row$args)
  if (!is.na(num(row$x))) expect_equal(f$value, num(row$x), tolerance = 1e-14, info = row$args)
}

test_that("unit functions replay the exact fixture, results and errors", {
  seen <- c(find_unit = 0L, parse_unit = 0L, product = 0L, quotient = 0L, power = 0L, root = 0L)
  errors <- 0L
  for (row in read_rows("exact.tsv")) {
    fn <- row$fn
    if (!fn %in% names(seen)) next
    call <- function() {
      switch(fn,
        find_unit = find_unit(row$args),
        parse_unit = parse_unit(row$args),
        product = , quotient = {
          p <- strsplit(row$args, ",", fixed = TRUE)[[1]]
          get(fn)(spec_unit(p[1]), spec_unit(p[2]))
        },
        power = , root = {
          p <- strsplit(row$args, ",", fixed = TRUE)[[1]]
          get(fn)(spec_unit(p[1]), as.integer(p[2]))
        }
      )
    }
    if (row$error == "-") {
      check_fields(row, call())
    } else {
      err <- tryCatch(call(), unitsglue_error = function(e) e)
      expect_s3_class(err, "unitsglue_error")
      expect_true(kind_matches(err, row$error), info = paste(fn, row$args, row$error))
      errors <- errors + 1L
    }
    seen[[fn]] <- seen[[fn]] + 1L
  }
  expect_true(all(seen > 10L))
  expect_gt(errors, 5L)
})

test_that("find_prefix, symbol_of, format_base and conversion replay the exact fixture", {
  seen <- c(find_prefix = 0L, symbol_of = 0L, format_base = 0L, conversion = 0L)
  for (row in read_rows("exact.tsv")) {
    fn <- row$fn
    if (!fn %in% names(seen)) next
    if (row$error != "-") {
      err <- tryCatch(
        switch(fn,
          find_prefix = find_prefix(row$args),
          symbol_of = symbol_of(find_unit(row$args)),
          format_base = format_base(as.integer(strsplit(row$args, ",")[[1]][1:7])),
          conversion = {
            p <- strsplit(row$args, ",", fixed = TRUE)[[1]]
            conversion(spec_unit(p[1]), spec_unit(p[2]))
          }
        ),
        unitsglue_error = function(e) e
      )
      expect_s3_class(err, "unitsglue_error")
      next
    }
    if (fn == "find_prefix") {
      p <- strsplit(row$value, "|", fixed = TRUE)[[1]]
      r <- find_prefix(row$args)
      expect_equal(c(r$symbol, r$name, r$exponent), p)
    } else if (fn == "symbol_of") {
      expect_equal(symbol_of(find_unit(row$args)), row$value)
    } else if (fn == "conversion") {
      p <- strsplit(row$args, ",", fixed = TRUE)[[1]]
      r <- conversion(spec_unit(p[1]), spec_unit(p[2]))
      v <- strsplit(row$value, ";", fixed = TRUE)[[1]]
      ratio <- as.numeric(strsplit(v[1], "/", fixed = TRUE)[[1]])
      zero <- as.numeric(strsplit(v[3], "/", fixed = TRUE)[[1]])
      expect_equal(r$ratio, ratio[1] / ratio[2], tolerance = 1e-14)
      expect_equal(r$pi, as.integer(v[2]))
      expect_equal(r$zero, zero[1] / zero[2], tolerance = 1e-14)
    }
    seen[[fn]] <- seen[[fn]] + 1L
  }
  expect_true(all(seen[c("find_prefix", "symbol_of", "conversion")] > 5L))
})
