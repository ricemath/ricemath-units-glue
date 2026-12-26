# Bulk calls: one C call for a whole column (criteria of the bulk row for R).
test_that("a bad row is NA and its code is in the status", {
  rows <- c(1, 2, NaN, 4)
  r <- call_batch("convert", list(rows, 1, 2))
  expect_equal(r$status[3], 1L)
  expect_true(is.na(r$results[[1]][3]))
  expect_equal(r$status[-3], c(0L, 0L, 0L))
  # each good row equals the call on that row alone
  for (i in c(1, 2, 4)) {
    one <- call_batch("convert", list(rows[i], 1, 2))
    expect_identical(r$results[[1]][i], one$results[[1]][1])
  }
})
test_that("a constant input is the same as a repeated column", {
  v <- c(0, 1, 10, 100)
  a <- call_batch("convert", list(v, 1, 2))
  b <- call_batch("convert", list(v, rep(1, 4), rep(2, 4)))
  expect_identical(a, b)
})
test_that("an unknown unit index has status 4", {
  r <- call_batch("convert", list(1, 1e9, 2))
  expect_equal(r$status, 4L)
})
test_that("edge lengths agree with the C call", {
  e <- call_batch("convert", list(numeric(0), 1, 2))
  expect_length(e$results[[1]], 0L)
  expect_length(e$status, 0L)
  expect_error(call_batch("convert", list(c(1, 2), c(0, 1, 2), 2)), "wrong length")
  expect_error(call_batch("nothing", list(1)), "unknown bulk function")
})
test_that("convert_u has two results", {
  r <- call_batch("convert_u", list(c(1, 2), c(0.1, 0.2), 1, 2))
  expect_length(r$results, 2L)
})

# Statistics in a bulk call (criteria of the bulk statistics row for R). The reference is a second
# pass over the stored results, as the Rust test of the library does.
stats_rows <- c(1, 4, NaN, 2.5, 9, NaN, 7, 3, 8, 0.5)
stats_call <- function(rows, ...) call_batch("convert", list(rows, 0, 0), ...)
test_that("the statistics equal a second pass over the results", {
  r <- stats_call(stats_rows, summary = TRUE)
  good <- r$results[[1]][r$status == 0L]
  s <- r$statistics[[1]]
  expect_equal(c(s$count, s$failed), c(length(good), length(stats_rows) - length(good)))
  expect_equal(s$mean, mean(good))
  expect_equal(s$std_dev, sd(good))
  expect_equal(c(s$min_value, s$max_value), c(min(good), max(good)))
  expect_equal(c(s$min_row, s$max_row), c(9, 4))
})
test_that("limits and histogram equal a second pass", {
  r <- stats_call(stats_rows, limits = c(2, 8), histogram = c(0, 10, 5))
  good <- r$results[[1]][r$status == 0L]
  s <- r$statistics[[1]]
  expect_equal(s$limit_counts$below, vapply(c(2, 8), function(l) sum(good < l), 0))
  expect_equal(s$limit_counts$at_or_above, vapply(c(2, 8), function(l) sum(good >= l), 0))
  expect_equal(s$histogram$counts, vapply(0:4, function(b) sum(good >= 2 * b & good < 2 * b + 2), 0))
  expect_equal(c(s$histogram$below, s$histogram$above), c(0, 0))
})
test_that("a call with no statistics argument is unchanged", {
  r <- stats_call(stats_rows)
  expect_named(r, c("results", "status"))
  expect_identical(r$results, stats_call(stats_rows, summary = TRUE)$results)
})
test_that("the merge of two parts equals the statistics of the joined input", {
  a <- stats_call(stats_rows[1:4], summary = TRUE, limits = 3, histogram = c(0, 10, 5))
  b <- stats_call(stats_rows[5:10], summary = TRUE, limits = 3, histogram = c(0, 10, 5),
                  first_row = 4)
  whole <- stats_call(stats_rows, summary = TRUE, limits = 3, histogram = c(0, 10, 5))
  m <- merge_statistics(a$statistics[[1]], b$statistics[[1]])
  w <- whole$statistics[[1]]
  for (f in c("count", "failed", "min_row", "min_value", "max_row", "max_value")) {
    expect_equal(m[[f]], w[[f]])
  }
  expect_equal(m$mean, w$mean)
  expect_equal(m$std_dev, w$std_dev)
  expect_equal(m$limit_counts, w$limit_counts)
  expect_equal(m$histogram, w$histogram)
  other <- stats_call(stats_rows, summary = TRUE, limits = 4)$statistics[[1]]
  expect_error(merge_statistics(m, other))
})
test_that("empty and one-row input agree with the Rust edge cases", {
  e <- stats_call(numeric(0), summary = TRUE)$statistics[[1]]
  expect_equal(c(e$count, e$failed), c(0, 0))
  expect_true(all(is.na(c(e$mean, e$std_dev, e$min_value, e$max_value))))
  o <- stats_call(5, summary = TRUE)$statistics[[1]]
  expect_equal(c(o$count, o$mean, o$min_value, o$max_value, o$min_row), c(1, 5, 5, 5, 0))
  expect_true(is.na(o$std_dev))
  bad <- stats_call(NaN, summary = TRUE)$statistics[[1]]
  expect_equal(c(bad$count, bad$failed), c(0, 1))
  expect_error(stats_call(1, histogram = c(0, 1, 0)))
})
