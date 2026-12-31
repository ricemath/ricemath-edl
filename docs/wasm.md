# WebAssembly build

The crate `ricemath-edl-wasm` (folder `wasm/`) builds for `wasm32-unknown-unknown` with named exports and no
`wasm-bindgen`. `sh wasm/build.sh` writes `target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm`
(not in git). A missing target is an error; the gate runs the build.

The exports are those of `docs/c-api.md`: plain, `_with`, `_u`, `_budget`, the batch calls and the settings
calls. A pointer is an offset in `memory`; `size_t` is 32 bits; a status of `0` is success.

## Memory of the caller

- `rm_edl_wasm_alloc(len)` gives a zeroed block of `len` bytes, aligned to 16 (0 for a length of 0 or more
  than 2^30, or when memory is short).
- `rm_edl_wasm_free(ptr, len)` takes it back. A pointer or length that is not that of a block gives status 3
  (`RM_EDL_BAD_ARGUMENT`) and changes nothing; it never traps.
- `rm_edl_wasm_blocks_in_use()` counts the blocks.

Settings: allocate `rm_edl_settings_size()` bytes, call `rm_edl_settings_default`, then
`rm_edl_settings_apply_yaml` or `_apply_env_text` with the config text written to a block. Call
`rm_edl_settings_yaml` with a null buffer for the size, then with a block to get the written text.

## Tests

`cargo test -p ricemath-edl-wasm` runs on the host. `node wasm/tests/replay.mjs <file.wasm>` replays
`spec/config_cases.tsv` (status, line, values) and the plain calls of `tests/data/*.tsv` through the built
file. The reference rows are compared to 1e-12 relative; the bits of the Rust call are proved by
`capi/tests/` for the same code.

The gate runs `node wasm/tests/readme_example.mjs <file.wasm>`: it packs the package with `npm pack` (offline), unpacks it into
`node_modules/@ricemath/edl` of an empty folder, and runs the first complete code block of `wasm/js/README.md`. A missing `npm` is an error.

## Open

The Node replay compares the reference files with a relative tolerance and not bit for bit, and it replays
only the plain calls with double inputs. The `_with`, `_u`, `_budget` and batch calls are exported but not
replayed in Node.

## npm package

Run `npm install @ricemath/edl`, import `load` from `@ricemath/edl`, and call `await load()`.
`sh wasm/build.sh` prepares the package with `wasm/js/edl.wasm` and the licence files.
The Wasm build is ignored by git. The gate runs `node --test wasm/tests/package.mjs`,
which packs the package and installs the archive offline outside the repository.
The npm workflow publishes tags `npm-v<version>` with trusted publishing; manual runs only dry run.
