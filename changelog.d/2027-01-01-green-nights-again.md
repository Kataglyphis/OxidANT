# Fixed (2027-01-01, the nightly run's own faults)

- On a Windows PC that sets neither `HOME` nor `XDG_CACHE_HOME`, the speech model goes to `%LOCALAPPDATA%`. There was no
  place for it before: the app could not download it, and the nightly Windows tests failed.
- The nightly release build, rustdoc log and coverage no longer fill the compiler cache that pull requests read. They wrote
  1543 objects into it each night and pushed out many that the next pull request needed.
- A test makes and drops a scene through the box that C++ holds it in, and the coverage of `crates/cxx_bridge` is back at
  its floor of 100 %.
