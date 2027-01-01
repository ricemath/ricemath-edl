Task: complete WebAssembly coverage for the four settings functions.
Read the repository rules and inspect existing generated bindings and language tests.
Add focused replay coverage before changing the generator, then update documentation and generated gaps.
Run focused checks only; the full gate is reserved for merge tests by the task packet.
Inspected the C ABI and JavaScript runtime: all four operations need public Settings methods; metadata has five pointer/length pairs and an exact flag on wasm32. Existing oracle rows can supply fraction replay inputs without new fixture values.
