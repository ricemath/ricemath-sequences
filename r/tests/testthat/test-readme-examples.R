# Runs the R examples of r/README.md in order, in one new environment, and compares each
# printed result with the text block that follows it on the page.
# Installation commands (sh blocks) and call-only lines are not run, because they are not r blocks.
# Criterion: the examples of the page run in a new R session and give the output of the page;
# a page that is missing fails the test.

readme_path <- function() {
  candidates <- c(
    file.path(test_path(), "..", "..", "README.md"),
    file.path("..", "..", "README.md"),
    file.path("..", "README.md")
  )
  found <- candidates[file.exists(candidates)]
  if (length(found) == 0L) NA_character_ else found[[1L]]
}

# Fenced blocks of one language, each with the text block that directly follows it (or NULL).
page_examples <- function(lines) {
  examples <- list()
  i <- 1L
  while (i <= length(lines)) {
    if (identical(lines[[i]], "```r")) {
      close <- i + which(lines[(i + 1L):length(lines)] == "```")[[1L]]
      code <- lines[(i + 1L):(close - 1L)]
      expected <- NULL
      if (close + 2L <= length(lines) && identical(lines[[close + 1L]], "") &&
        identical(lines[[close + 2L]], "```text")) {
        rest <- lines[(close + 3L):length(lines)]
        end <- which(rest == "```")[[1L]]
        expected <- rest[seq_len(end - 1L)]
      }
      examples[[length(examples) + 1L]] <- list(code = code, expected = expected)
      i <- close + 1L
    } else {
      i <- i + 1L
    }
  }
  examples
}

test_that("the examples of the R page run in order and give the output of the page", {
  path <- readme_path()
  expect_false(is.na(path), info = "r/README.md is missing, so its examples cannot run")
  skip_if(is.na(path))
  examples <- page_examples(readLines(path, warn = FALSE))
  expect_gt(length(examples), 0L)
  env <- new.env(parent = globalenv())
  for (k in seq_along(examples)) {
    ex <- examples[[k]]
    out <- tryCatch(
      capture.output(source(exprs = parse(text = ex$code), local = env, echo = FALSE, print.eval = TRUE)),
      error = function(e) {
        fail(paste0("example ", k, " stopped: ", conditionMessage(e)))
        character(0)
      }
    )
    if (!is.null(ex$expected)) {
      expect_equal(sub("\\s+$", "", out), sub("\\s+$", "", ex$expected), info = paste("example", k))
    }
  }
})
