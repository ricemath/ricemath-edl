# npm package

The JavaScript wrapper adds `load(source?) -> Promise<void>`. With no argument it loads
`edl.wasm` beside `index.js`, using Node file access or browser fetch. `init(source)` remains available.

The package test installs the actual npm archive offline in a temporary folder outside the repository.
It compares descent rate against the existing oracle-generated reference row at relative tolerance
1e-12, and checks bytes, compiled modules, responses, browser fetch and an HTTP failure.
No formula or coefficient changes. Publishing itself is left to the tag workflow and is not run locally.
