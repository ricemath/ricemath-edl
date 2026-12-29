I will inspect the C# settings marshalling and its existing test project.
I will change only empty-array pointer handling in hand-written C# and add focused tests.
I will check the C# gate path and leave the project-wide gate for evidence if time permits.
Inspected hand-written fixed byte pointers; Runtime.Key already substitutes storage, and other sites have nonempty or controlled buffers.
Patched ApplyEnv to retain logical lengths while using one-byte backing arrays for empty names and values; added unrelated and library-value tests plus changelog line.
Next I will run the focused C# test program through the same commands used by the gate.
- 2026-12-29T20:47:15Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: CHANGELOG.md, csharp/Ricemath.Edl/Settings.cs, csharp/tests/Ricemath.Edl.Tests/Program.cs, docs/worker-notes/demand-48acfe553bc846c18bb3dcc36f712c9d.md.
Built the C library offline and ran all C# tests with COLORTERM empty: 607 checks, 0 failures; generator check and example output comparison pass.
The formatter default attempted a restore and failed offline; rerunning `dotnet format --no-restore --verify-no-changes` passed.
Final check: review scoped diff and report the exact test/gate evidence.
