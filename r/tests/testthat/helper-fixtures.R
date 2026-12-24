# Shared readers of the repository fixtures (tests/fixtures/), read in place.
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
  if (identical(spec, "1")) return(parse_unit("1"))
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


# The C library takes a linear unit as input: it rejects degC and degF with invalid_input.
is_affine <- function(u) unit_fields(u)$offset[["num"]] != 0

expect_affine_rejected <- function(code, info = NULL) {
  err <- tryCatch(code, unitsglue_error = function(e) e)
  expect_s3_class(err, "unitsglue_invalid_input")
}

kind_matches <- function(err, expected) {
  want <- gsub("[@:].*$", "", expected)
  same <- tolower(gsub("_", "", err$kind)) == tolower(want)
  at <- regmatches(expected, regexpr("@[0-9]+", expected))
  if (length(at) == 1L) same <- same && identical(err$position, as.numeric(substring(at, 2)))
  same
}
