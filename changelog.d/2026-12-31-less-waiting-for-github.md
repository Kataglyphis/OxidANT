# Changed (2026-12-31, less waiting for GitHub)

- A pull request whose Linux x64 jobs ran green on the owner's machine skips them on GitHub. `prove-lane.sh` runs them and
  signs the receipt ([docs/ci.md](../docs/ci.md#the-build-on-your-machine)).
- Python, PowerShell, the lockfile audit, the Renovate entry point and the submodule pins run in the lint job. Each had a
  runner of its own for a check of seconds. `security-audit.yml` keeps its weekly report.
- Each change writes its changelog entry as a file in `changelog.d/`, so pull requests no longer conflict in this file.
