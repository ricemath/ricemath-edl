# Swift package for Linux

The Swift 6 package calls the C interface. Its generated table in
[the Swift page](../../swift/README.md#functions-and-units) lists the new scalar and batch
signatures with their units. The generator reads the C header and the existing formula specifications.

The main call forms are:

- `Edl.plasmaFrequency(_ electronDensity: Double) throws -> Double`, with a Float overload;
- `Edl.plasmaFrequencyU(_ inputs: [Measured], settings: Settings? = nil) throws -> Uncertain`;
- `Edl.plasmaFrequencyPropagate(_ values: [Double], _ stdDevs: [Double],
  correlation: [Double]? = nil, settings: Settings? = nil) throws -> Propagated<Uncertain>`;
- `Edl.plasmaFrequencyBatch(_ electronDensityPerM3: [Double],
  settings: Settings? = nil) throws -> [Double]`, with a Float array overload;
- `Settings()` and its throwing get, set, exact fraction, named set, config text, YAML,
  fingerprint, validation and metadata methods.

The result records are Sendable. They hold measured values, standard deviations, warning notes,
complex pairs, gradients, deployment limit checks, wind drift and landing ellipse fields.
Settings owns its C block and is not Sendable. Each changing thread must own a separate block.

## Checked accuracy

`PackageTests.testReplay` compared 72 reference rows from the same committed TSV files as
`java/test/ReplayTest.java`. Every compared Double passed the Java bound
`abs(expected) * 1e-12 + 1e-300`. Each exact uncertain result had the same value bits as the
plain call. Every replayed Float overload had the same bits as the Double calculation on
Float-rounded inputs followed by conversion to Float. The data has no separate Float reference
columns; this checks conversion consistency rather than an additional Float oracle.

The test names each C function with no matching Java replay row and gives that reason.
Header coverage requires a wrapper call or a reason in `swift/not-in-this-package.tsv`.
A synthetic future bulk function proves that an uncovered name is reported.
The tests also check invalid inputs, array lengths, failed batch indices, config errors,
settings round trips, records, and four threads. The XCTest suite runs in less than one second
on the validation run. The Swift gate builds with warnings as errors and runs the complete
page example against its displayed output.

## Left out

The iPhone and Mac parts are not in this release. There is no published Swift package index entry.
The package does not add Rust formulas or expose Rust functions absent from the C header.
