# NuGet package: pack with the native library of this platform, check it, replay the tests from the package.
step "nuget package: pack, check and replay (csharp/pack.sh)"
cargo build --offline --locked -j 2 --release -p ricemath-edl-capi
bash csharp/pack.sh
