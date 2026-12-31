# Dependency updates

Crate versions live in `Cargo.toml`/`Cargo.lock`. The `third_party/ANTfrastructure`
gitlink is a dependency too, and the one that silently changes every gate
([AGENTS.md § 3](../AGENTS.md#3-critical-invariant-submodule-pins)).

## What is behind: Renovate as a local CLI

The Renovate GitHub App opens the upgrade pull requests. The local CLI answers what is behind: the
submodule gitlink and the workspace crates. **A run only reports; `--apply` only when the owner asked
for it** ([the hub's rule](../third_party/ANTfrastructure/docs/dependency-updates.md)).

```bash
bash scripts/linux/renovate-local.sh                    # report: every manager the tree has
bash scripts/linux/renovate-local.sh --managers cargo   # only the workspace crates
bash scripts/linux/renovate-local.sh --apply --dry-run  # the plan
bash scripts/linux/renovate-local.sh --apply            # gitlink, manifests and Cargo.lock
```

Here `--apply` moves both direct gitlinks to each remote's latest default-branch commit,
regardless of `.gitmodules branch =`. It initializes a missing checkout, rewrites
`Cargo.toml` values and refreshes `Cargo.lock`; it stages and commits nothing.
Report and dry-run do not clone, so they need the hub checkout already initialized.
`.github/renovate.json` skips Cargo scans inside the two documented patched crates under
`third_party/`: `tract-linalg` and `burn-dispatch`.
None is a submodule. Dependabot is off.

The `burn-dispatch` patch keeps the deprecated Torch backend unavailable. Burn demos use Flex;
the old optional Torch path pulled `zip 0.6.6` and vulnerable `zstd-safe`/`zstd-sys` into
`Cargo.lock` even though no workspace feature selected them. Cargo audit checks the entire
lockfile. The [patch record](https://github.com/Kataglyphis/OxidANT/blob/develop/third_party/burn-dispatch/PATCHED.md) gives its source,
proof and removal conditions; do not add advisory ignores for that unused branch.
The root Burn pin is exact because cargo lock maintenance otherwise drops a versioned patch;
Renovate reports a newer Burn but requires review before applying it. Upgrade Burn and the
vendor copy together, then run `python3 scripts/linux/check-burn-lock-graph.py Cargo.lock`,
`cargo audit`, and the Burn tests. The local `--apply` wrapper fails if its lock maintenance
reintroduces the old chain; the CI script suite tests that verdict with mutated lockfiles.

Each patched copy in `third_party/` holds one exact version, and cargo only warns when lock
maintenance moves past it: the copy silently stops building. So `tract-onnx` is pinned exactly,
as Burn is, and `scripts/linux/check-cargo-patches-used.py` fails when any `[patch.crates-io]`
copy is missing from `Cargo.lock`. The `--apply` wrapper runs it after every write, and the CI
script suite proves it red on a lockfile that moved past a patched version.

The folder of a patched copy has the crate's name without a version; `PATCHED.md` holds the version.
To update a copy, replace the folder's content. A path that another repository names then stays right
([Consumers](crates.md#consumers)). The same script fails a folder with any other name.

Run it from WSL. For a Windows Git checkout, the bootstrap uses native Git so CRLF-only
`.gitmodules` differences do not block a clean update. Why the CLI is local, what `--apply`
writes per ecosystem, its exit codes, and `GITHUB_COM_TOKEN` for managers that ask
`api.github.com`: ANTfrastructure's
[`dependency-updates.md`](https://github.com/Kataglyphis/ANTfrastructure/blob/develop/docs/dependency-updates.md).

## Moving the crates with cargo

The newest versions your constraints already allow (`Cargo.lock` only, no manifest
edit):

```bash
cargo update
```

The manifests as well:

```bash
cargo install cargo-edit
cargo upgrade --dry-run --verbose
cargo upgrade --incompatible
```

[cargo-outdated](https://github.com/kbknapp/cargo-outdated) answers the same question.

## Installed cargo binaries

```bash
cargo install cargo-update   # once
cargo install-update -a      # update every installed package
```
