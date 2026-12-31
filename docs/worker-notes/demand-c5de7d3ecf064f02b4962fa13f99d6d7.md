Implement Java bindings for the eight named batch functions through their generator.
Read repository constraints and existing Java replay coverage before editing.
Add focused replay checks, regenerate Java outputs and the Java gap list, then run focused tests.
CodeGraph reports no indexed code; inspected the Java generator, coverage test, replay test and FFM runtime directly. The eight batch functions are absent.
CoverageTest fails as expected for the missing ballistic entry batch method. Added generator support and shared native batch marshalling; replay tests cover all eight calls and invalid/empty inputs.
All eight batch methods pass Java coverage and replay (257 checks); the generated checker removes the empty Java gap file. Added settings/defaults, calibration, null and correlation checks and user documentation. The first mw-test invocation duplicated built-in offline flags; retrying with only the test path.
Extended replay passes 289 checks, including custom and process-default plasma settings and required heating calibration keys. Generator, coverage checker and strict Javadoc pass. Retrying mw-test with --full to bypass its Python-only affected-test collection.
All seven Java test programs pass; the latest replay has 298 checks and 21 batch oracle rows with maximum relative error 5.580507523077793e-16 and identical scalar bits. mw-test --full tests/language_parity.rs passes all nine tests. Added the required expansion note; checking jar replay and final diffs next.
Jar-only compilation and replay pass. No new lint rule exceptions were added; cleaning new generator lines while retaining existing baseline findings. Full gate remains reserved for merge tests as instructed.
