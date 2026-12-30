# Release 0.1.0

A person publishes this release. No tool of this repository publishes, tags or pushes by itself.

The line `publish = false` in the root `Cargo.toml` is the guard of the development branch. Only the release copy on `main` removes that line; nothing else removes it.

## Before the tags

1. `tools/gate.sh` ends with `GATE GREEN` and the check on GitHub is green.
2. Every package file says `0.1.0` (the test `tests/release_version.rs` checks this).
3. `cargo package --offline --locked -p ricemath-edl` succeeds. The crate has one dependency, `libm`, from crates.io. It has no dependency given only by a path, so there is no blocker.

## Order of the registries

Push one tag at a time. Wait for its workflow and check the package before the next tag.

| Order | Registry | Tag | Command | Check after the release |
|---|---|---|---|---|
| 1 | crates.io | `v0.1.0` | `git tag v0.1.0 && git push origin v0.1.0` | `cargo info ricemath-edl` shows 0.1.0; in an empty project `cargo add ricemath-edl@0.1.0 && cargo build` |
| 2 | C archives (GitHub) | `c-v0.1.0` | `git tag c-v0.1.0 && git push origin c-v0.1.0` | the archives are in the workflow output; unpack one and compile `capi/examples/batch.c` against it |
| 3 | PyPI | `py-v0.1.0` | `git tag py-v0.1.0 && git push origin py-v0.1.0` | in a new virtual environment `pip install pyrmathedl==0.1.0` and import it |
| 4 | npm | no workflow yet; from `wasm/js`: `npm publish --access public` | `npm view @ricemath/edl version` gives 0.1.0; `npm install @ricemath/edl` in an empty folder |
| 5 | Go | `go/v0.1.0` | `git tag go/v0.1.0 && git push origin go/v0.1.0` | `go list -m github.com/ricemath/ricemath-edl/go@v0.1.0` |

The npm row has no tag. Its command is run by hand.

## Workflows that a `v*` tag starts

A tag `v0.1.0` starts each workflow whose `on:` part has the tag `v*` (or `**`):

- `release` (`release.yml`): checks the tag against `Cargo.toml`, runs the gate, packages the crate and publishes it to crates.io.
- `release-ci` (`release-ci.yml`).
- `C archives` (`c-release.yml`): also starts for `c-v*`.
- `gate` (`ci.yml`): starts for every tag (`**`).

A tag `py-v0.1.0` starts `wheels` (`wheels.yml`) and `gate`. A tag `c-v0.1.0` starts `C archives` and `gate`. A tag `go/v0.1.0` starts `gate` only.

## When a registry fails

- Never delete a tag that a registry has used, and never reuse a version number.
- When one registry fails after another has the version, fix the cause and publish the failed registry again from the same tag if the workflow can run again (`workflow_dispatch` or a re-run). The `release` workflow skips a version that is on crates.io already.
- When the fix needs a change of code, the next version is 0.1.1 for all registries. Do not change the content of a published 0.1.0.
- Write what happened in `CHANGELOG.md`.
