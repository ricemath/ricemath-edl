Task: complete WebAssembly coverage for the four settings functions.
Read the repository rules and inspect existing generated bindings and language tests.
Add focused replay coverage before changing the generator, then update documentation and generated gaps.
Run focused checks only; the full gate is reserved for merge tests by the task packet.
Inspected the C ABI and JavaScript runtime: all four operations need public Settings methods; metadata has five pointer/length pairs and an exact flag on wasm32. Existing oracle rows can supply fraction replay inputs without new fixture values.
The focused JavaScript test failed on missing Settings.infoCount before implementation, then passed with all four methods. Added metadata replay, generated fraction replay, atomic failures, index/integer bounds, memory cleanup and disposal checks; updated declarations and user documentation.
Language coverage now reports all 122 functions across 13 languages and removes the four-entry wasm gap file without adding any gap. The generator check passes; running package installation and strict TypeScript checks, including the Excel importer.
JavaScript replay passes in under one second; npm archive installation passes all four tests; strict TypeScript checks pass for wasm and Excel. Added a nonzero uncertainty before the fraction replay to prove setFraction clears it. The full gate remains reserved for merge tests as instructed.
