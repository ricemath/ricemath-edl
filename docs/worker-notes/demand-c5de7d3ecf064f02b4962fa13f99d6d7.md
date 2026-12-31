Implement Java bindings for the eight named batch functions through their generator.
Read repository constraints and existing Java replay coverage before editing.
Add focused replay checks, regenerate Java outputs and the Java gap list, then run focused tests.
CodeGraph reports no indexed code; inspected the Java generator, coverage test, replay test and FFM runtime directly. The eight batch functions are absent.
CoverageTest fails as expected for the missing ballistic entry batch method. Added generator support and shared native batch marshalling; replay tests cover all eight calls and invalid/empty inputs.
