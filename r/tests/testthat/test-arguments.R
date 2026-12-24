# convert_exact, arguments, find_argument and check_argument against the exact fixture (tests/fixtures/exact.tsv).
run_row <- function(row) {
  p <- strsplit(row$args, ",", fixed = TRUE)[[1]]
  switch(row$fn,
    convert_exact = convert_exact(p[1], spec_unit(p[2]), spec_unit(p[3])),
    arguments = arguments(p[1], p[2], p[3]),
    find_argument = find_argument(p[1], p[2], p[3], p[4]),
    check_argument = check_argument(find_argument(p[1], p[2], p[3], p[4]), spec_unit(p[5]))
  )
}

argument_is_affine <- function(row) {
  p <- strsplit(row$args, ",", fixed = TRUE)[[1]]
  is_affine(find_argument(p[1], p[2], p[3], p[4])$unit)
}

fn_rows <- function(fn) Filter(function(r) r$fn == fn, read_rows("exact.tsv"))

test_that("each error row of the four functions raises the fixture error", {
  errors <- 0L
  for (row in read_rows("exact.tsv")) {
    if (!row$fn %in% c("convert_exact", "arguments", "find_argument", "check_argument")) next
    if (row$error == "-") next
    err <- tryCatch(run_row(row), unitsglue_error = function(e) e)
    expect_s3_class(err, "unitsglue_error")
    # The C library rejects a degC or degF input before any other check.
    affine <- grepl("deg[CF]", row$args) || (row$fn == "check_argument" && argument_is_affine(row))
    ok <- kind_matches(err, row$error) || (affine && inherits(err, "unitsglue_invalid_input"))
    expect_true(ok, info = paste(row$fn, row$args, row$error))
    errors <- errors + 1L
  }
  expect_gt(errors, 5L)
})

test_that("convert_exact replays the exact fixture", {
  seen <- 0L
  for (row in fn_rows("convert_exact")) {
    if (row$error != "-") next
    p <- strsplit(row$args, ",", fixed = TRUE)[[1]]
    if (is_affine(spec_unit(p[2])) || is_affine(spec_unit(p[3]))) {
      expect_affine_rejected(run_row(row))
      next
    }
    expect_identical(run_row(row), row$value, info = row$args)
    seen <- seen + 1L
  }
  expect_gt(seen, 5L)
})

test_that("arguments replays the exact fixture", {
  seen <- 0L
  for (row in fn_rows("arguments")) {
    if (row$error != "-") next
    rows <- run_row(row)
    got <- paste0(length(rows), "|", paste(vapply(rows, function(a) paste0(a$name, ":", a$role), ""), collapse = ","))
    expect_identical(got, row$value, info = row$args)
    seen <- seen + 1L
  }
  expect_gt(seen, 5L)
})

test_that("find_argument replays the exact fixture", {
  seen <- 0L
  for (row in fn_rows("find_argument")) {
    if (row$error != "-") next
    a <- run_row(row)
    parts <- strsplit(row$value, "|", fixed = TRUE)[[1]]
    expect_identical(c(a$role, a$stated, a$expression), parts[1:3], info = row$args)
    check_fields(list(value = parts[4], x = "-", args = row$args), a$unit)
    seen <- seen + 1L
  }
  expect_gt(seen, 10L)
})

test_that("check_argument replays the exact fixture", {
  seen <- 0L
  for (row in fn_rows("check_argument")) {
    if (row$error != "-") next
    p <- strsplit(row$args, ",", fixed = TRUE)[[1]]
    if (is_affine(find_argument(p[1], p[2], p[3], p[4])$unit) || is_affine(spec_unit(p[5]))) {
      expect_affine_rejected(run_row(row))
      next
    }
    m <- run_row(row)
    v <- strsplit(row$value, ";", fixed = TRUE)[[1]]
    ratio <- as.numeric(strsplit(v[1], "/", fixed = TRUE)[[1]])
    zero <- as.numeric(strsplit(v[3], "/", fixed = TRUE)[[1]])
    expect_equal(m$ratio, ratio[1] / ratio[2], tolerance = 1e-14, info = row$args)
    expect_identical(m$pi, as.integer(v[2]), info = row$args)
    expect_equal(m$zero, zero[1] / zero[2], tolerance = 1e-14, info = row$args)
    seen <- seen + 1L
  }
  expect_gt(seen, 10L)
})

test_that("invalid input is an R error and never crosses the C call", {
  m <- find_unit("m")
  expect_error(convert_exact("abc", m, m), class = "unitsglue_invalid_input")
  expect_error(convert_exact(1, m, m), "one text")
  expect_error(arguments("ricemath-nope", "x", "si"), class = "unitsglue_invalid_input")
  expect_error(check_argument(list(), m), "not an argument")
})
