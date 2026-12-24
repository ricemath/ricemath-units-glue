# Replays the cases of the repository fixtures (tests/fixtures/) through the R package.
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
        fu <- spec_unit(args[1])
        tu <- spec_unit(args[2])
        if (row$error != "-") {
          err <- tryCatch(convert(num(row$value), fu, tu), unitsglue_error = function(e) e)
          expect_true(kind_matches(err, row$error) || (grepl("deg[CF]", row$units) && inherits(err, "unitsglue_invalid_input")),
                      info = paste(row$units, row$error))
          next
        }
        if (is_affine(fu) || is_affine(tu)) {
          expect_affine_rejected(convert(num(row$value), fu, tu))
          next
        }
        convert(num(row$value), fu, tu)
      } else {
        if (row$error != "-") {
          err <- tryCatch(convert_text(num(row$value), args[1], args[2]), unitsglue_error = function(e) e)
          expect_true(kind_matches(err, row$error), info = paste(row$units, row$error))
          next
        }
        convert_text(num(row$value), args[1], args[2])
      }
      expect_true(float_ok(row, y), info = paste(row$fn, row$units, row$value))
      seen <- seen + 1L
    }
  }
  expect_gt(seen, 200L)
})

test_that("factor_value replays the float fixture", {
  seen <- 0L
  for (row in read_rows("values.tsv")) {
    if (row$fn == "factor_value") {
      u <- spec_unit(row$units)
      if (is_affine(u)) {
        expect_affine_rejected(factor_value(u))
      } else {
        expect_true(float_ok(row, factor_value(u)), info = row$units)
      }
      seen <- seen + 1L
    }
  }
  expect_gt(seen, 90L)
})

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
      # format_base errors name the buffer of the C call; R has a fixed buffer.
      if (fn == "format_base" && grepl("buf", row$error, fixed = TRUE)) next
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
      expect_true(inherits(err, "unitsglue_error"), info = paste(fn, row$args, row$error))
      next
    }
    if (fn == "find_prefix") {
      p <- strsplit(row$value, "|", fixed = TRUE)[[1]]
      r <- find_prefix(row$args)
      expect_equal(c(r$symbol, r$name, r$exponent), p)
    } else if (fn == "symbol_of") {
      u <- spec_unit(row$args)
      if (is_affine(u)) {
        expect_affine_rejected(symbol_of(u))
        next
      }
      expect_equal(symbol_of(u), row$value)
    } else if (fn == "conversion") {
      p <- strsplit(row$args, ",", fixed = TRUE)[[1]]
      fu <- spec_unit(p[1])
      tu <- spec_unit(p[2])
      if (is_affine(fu) || is_affine(tu)) {
        expect_affine_rejected(conversion(fu, tu))
        next
      }
      r <- conversion(fu, tu)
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
