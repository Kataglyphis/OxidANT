# Changed (2027-01-02, the tests no longer wait for the debug build)

- A pull request's Linux x64 check runs the debug build and the three browser modules beside the tests, in the job of fmt and
  clippy. They ran before and after the tests, and every check is still there.
- Each of the two jobs has a compiler cache that holds all it compiles. Together they outgrew one cache, and each run threw
  out what the next one needed.
