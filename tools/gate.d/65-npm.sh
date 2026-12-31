# npm archive: build the bundled module and install the archive outside the checkout.
set -eu
sh wasm/build.sh
node --test wasm/tests/package.mjs
