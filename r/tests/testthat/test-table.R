test_that("Given shared scalar data, table replay gives the same results", {
  path <- file.path(fixture_dir, "..", "data", "plain_api.tsv")
  rows <- readLines(path)
  row <- rows[startsWith(rows, "convert_text(") & grepl("_f64", rows, fixed = TRUE) &
              grepl("Ok(", rows, fixed = TRUE)]
  expect_length(row, 1L)
  value <- as.numeric(sub("^convert_text\\(([^_]*)_f64.*", "\\1", row))
  expected <- as.numeric(sub(".*Ok\\(([^)]*)\\).*", "\\1", row))
  got <- convert_table(value, "mi/h", "m/s")
  expect_equal(got$values, expected, tolerance = 1e-14)
  expect_equal(got$status, 0L)
  expect_equal(got$converted, 1)
  expect_equal(got$failed, 0)
  expect_true(is.na(got$first_failed))
})

test_that("Given mixed rows, table errors stay local and empty input works", {
  got <- convert_table(c(32, 1, 2, 300), c("degF", "kg", "xyz", "K"), "K")
  expect_equal(got$converted, 2)
  expect_equal(got$failed, 2)
  expect_equal(got$first_failed, 1)
  expect_true(all(is.nan(got$values[2:3])))
  expect_equal(got$status[1], 0L)
  expect_equal(got$dimension, c(0L, 0L, 0L, 0L, 1L, 0L, 0L))
  expect_length(convert_table(numeric(), character(), "m")$values, 0L)
  expect_error(convert_table(1, character(), "m"))
  expect_error(convert_table(1, NA_character_, "m"))
  expect_error(convert_table(1, "m", "unknown"), class = "unitsglue_error")
})
