#!/usr/bin/env Rscript

# Compatibility wrapper.
# The full R implementation lives at `R/starlight.R`. This wrapper keeps the
# historical entrypoint (`./starlight.R`) working.

args <- commandArgs(trailingOnly = FALSE)
file_arg <- grep("^--file=", args, value = TRUE)
this_file <- if (length(file_arg) > 0) sub("^--file=", "", file_arg[[1]]) else "starlight.R"
repo_dir <- dirname(normalizePath(this_file))
target <- file.path(repo_dir, "R", "starlight.R")

if (!file.exists(target)) {
  stop("Missing R implementation: ", target)
}

source(target, local = TRUE)

