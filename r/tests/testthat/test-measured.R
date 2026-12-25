# Replay of the measured conversion rows that the Rust library computed.
bits <- function(x) {
  vapply(x, function(v) paste(rev(as.character(writeBin(v, raw(), endian = "little"))), collapse = ""),
         character(1))
}
from_bits <- function(h) {
  readBin(rev(as.raw(strtoi(substring(h, seq(1, 15, 2), seq(2, 16, 2)), 16L))), "double", endian = "little")
}

measured_rows <- function() {
  path <- Sys.getenv("RICEMATH_MEASURED", unset = "")
  if (!nzchar(path)) stop("RICEMATH_MEASURED names the file measured_results.tsv")
  lines <- readLines(path, warn = FALSE)
  expect_equal(lines[length(lines)], paste0("END ", length(lines) - 1L))
  strsplit(lines[-length(lines)], "\t", fixed = TRUE)
}

test_that("the rows of Rust replay with equal bits and named errors", {
  rows <- measured_rows()
  expect_gt(length(rows), 1000L)
  for (r in rows) {
    m <- list(nominal = from_bits(r[4]), std_dev = from_bits(r[5]))
    if (identical(r[6], "ok")) {
      got <- convert_text(m, r[2], r[3])
      expect_identical(c(bits(got$nominal), bits(got$std_dev)), c(r[7], r[8]))
    } else {
      expect_error(convert_text(m, r[2], r[3]), "std_dev", class = "unitsglue_invalid_input")
    }
  }
})

test_that("the plain call is unchanged and std_dev 0 is exact", {
  expect_identical(convert_text(2.5, "km", "m"), 2500)
  got <- convert_text(list(nominal = 68, std_dev = 0), "degF", "degC")
  expect_identical(got$std_dev, 0)
  expect_identical(bits(got$nominal), bits(convert_text(68, "degF", "degC")))
})

test_that("a temperature std_dev is a difference with no offset", {
  got <- convert_text(list(nominal = 68, std_dev = 1.8), "degF", "degC")
  expect_equal(got$std_dev, 1)
  expect_equal(got$nominal, 20)
  expect_equal(convert_text(list(nominal = 25, std_dev = 0.3), "degC", "K")$std_dev, 0.3)
  u <- convert(list(nominal = c(1, 2), std_dev = c(0.5, 1)), find_unit("km"), find_unit("m"))
  expect_equal(u$nominal, c(1000, 2000))
  expect_equal(u$std_dev, c(500, 1000))
})

test_that("a std_dev that is negative, infinite or NaN is an error that names std_dev", {
  for (bad in c(-1, Inf, -Inf, NaN)) {
    expect_error(convert_text(list(nominal = 1, std_dev = bad), "m", "km"), "std_dev")
  }
})
