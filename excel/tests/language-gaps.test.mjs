// Focused mw-test entry point; the gate invokes replay.test.ts directly.
process.argv[2] ??= 'target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm';
await import('./replay.test.ts');
