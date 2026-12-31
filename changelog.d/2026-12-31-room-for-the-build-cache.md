# Fixed (2026-12-31, the build job's compiler cache is large enough)

- The Linux build job's compiler cache keeps 2500 MB, no longer 1500. One run writes about 2 GB, so each run threw out the
  crates that the next one needed, and nothing was ever reused.
