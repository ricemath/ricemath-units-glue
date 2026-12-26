# Bulk calls: one C call for a whole column (criteria of the bulk row for R).
test_that("a bad row is NA and its code is in the status", {
  rows <- c(1, 2, NaN, 4)
  r <- call_batch("convert", list(rows, 0, 1))
  expect_equal(r$status[3], 1L)
  expect_true(is.na(r$results[[1]][3]))
  expect_equal(r$status[-3], c(0L, 0L, 0L))
  # each good row equals the call on that row alone
  for (i in c(1, 2, 4)) {
    one <- call_batch("convert", list(rows[i], 0, 1))
    expect_identical(r$results[[1]][i], one$results[[1]][1])
  }
})
test_that("a constant input is the same as a repeated column", {
  v <- c(0, 1, 10, 100)
  a <- call_batch("convert", list(v, 0, 1))
  b <- call_batch("convert", list(v, rep(0, 4), rep(1, 4)))
  expect_identical(a, b)
})
test_that("an unknown unit index has status 4", {
  r <- call_batch("convert", list(1, 1e9, 1))
  expect_equal(r$status, 4L)
})
test_that("edge lengths agree with the C call", {
  e <- call_batch("convert", list(numeric(0), 0, 1))
  expect_length(e$results[[1]], 0L)
  expect_length(e$status, 0L)
  expect_error(call_batch("convert", list(c(1, 2), c(0, 1, 2), 1)), "wrong length")
  expect_error(call_batch("nothing", list(1)), "unknown bulk function")
})
test_that("convert_u has two results", {
  r <- call_batch("convert_u", list(c(1, 2), c(0.1, 0.2), 0, 1))
  expect_length(r$results, 2L)
})
