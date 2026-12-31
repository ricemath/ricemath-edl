package edl

import (
    "errors"
    "math"
    "testing"

    "github.com/ricemath/ricemath-edl/go/internal/fixture"
)

type batchCase struct {
    name, module, row string
    arity int
    call func([][]float64, []float64) error
    scalar func([]float64) (float64, error)
}

func batchCases() []batchCase {
    return []batchCase{
        {"BallisticEntrySpeed", "entry_dynamics", "ballistic_entry_speed", 5,
            func(x [][]float64, out []float64) error { return BallisticEntrySpeedBatch(x[0], x[1], x[2], x[3], x[4], out) },
            func(x []float64) (float64, error) { return BallisticEntrySpeed(x[0], x[1], x[2], x[3], x[4]) }},
        {"ConvectiveHeatFlux", "heating", "convective_mars", 3,
            func(x [][]float64, out []float64) error { return ConvectiveHeatFluxBatch(x[0], x[1], x[2], SuttonGravesMars, out) },
            func(x []float64) (float64, error) { return ConvectiveHeatFlux(x[0], x[1], x[2], SuttonGravesMars) }},
        {"DescentRate", "parachute", "descent_rate", 4,
            func(x [][]float64, out []float64) error { return DescentRateBatch(x[0], x[1], x[2], x[3], out) },
            func(x []float64) (float64, error) { return DescentRate(x[0], x[1], x[2], x[3]) }},
        {"DragAreaForRate", "parachute", "drag_area_for_rate", 4,
            func(x [][]float64, out []float64) error { return DragAreaForRateBatch(x[0], x[1], x[2], x[3], out) },
            func(x []float64) (float64, error) { return DragAreaForRate(x[0], x[1], x[2], x[3]) }},
        {"CanopyDiameter", "parachute", "canopy_diameter", 2,
            func(x [][]float64, out []float64) error { return CanopyDiameterBatch(x[0], x[1], out) },
            func(x []float64) (float64, error) { return CanopyDiameter(x[0], x[1]) }},
        {"FillingTime", "parachute", "filling_time", 3,
            func(x [][]float64, out []float64) error { return FillingTimeBatch(x[0], x[1], x[2], out) },
            func(x []float64) (float64, error) { return FillingTime(x[0], x[1], x[2]) }},
        {"PlasmaFrequency", "plasma", "plasma_frequency", 1,
            func(x [][]float64, out []float64) error { return PlasmaFrequencyBatch(nil, x[0], out) },
            func(x []float64) (float64, error) { return PlasmaFrequency(x[0]) }},
        {"PlasmaAttenuationDbPerM", "plasma", "plasma_attenuation_db_per_m", 3,
            func(x [][]float64, out []float64) error { return PlasmaAttenuationDbPerMBatch(nil, x[0], x[1], x[2], out) },
            func(x []float64) (float64, error) { return PlasmaAttenuationDbPerM(x[0], x[1], x[2]) }},
    }
}

func batchRows(t *testing.T, c batchCase) []fixture.Row {
    t.Helper()
    rows, err := fixture.Rows(root(t), c.module)
    if err != nil { t.Fatal(err) }
    var selected []fixture.Row
    for _, row := range rows { if row.Name == c.row { selected = append(selected, row) } }
    if len(selected) == 0 { t.Fatal("no replay rows for", c.name) }
    return selected
}

func columns(rows []fixture.Row, arity int) [][]float64 {
    x := make([][]float64, arity)
    for j := range x {
        x[j] = make([]float64, len(rows))
        for i, row := range rows { x[j][i] = row.Inputs[j] }
    }
    return x
}

func TestBatchReplay(t *testing.T) {
    // Given oracle rows, when each batch runs, then results match the oracle and scalar bits.
    for _, c := range batchCases() { t.Run(c.name, func(t *testing.T) {
        rows := batchRows(t, c)
        out := make([]float64, len(rows))
        if err := c.call(columns(rows, c.arity), out); err != nil { t.Fatal(err) }
        for i, row := range rows {
            scalar, err := c.scalar(row.Inputs)
            if err != nil || math.Float64bits(out[i]) != math.Float64bits(scalar) || rel(out[i], row.Value) > replayTolerance {
                t.Fatalf("row %d: got %v, scalar %v (%v), oracle %v", i, out[i], scalar, err, row.Value)
            }
        }
    }) }
}

func TestBatchEdges(t *testing.T) {
    // Given empty, mismatched or invalid inputs, when called, then batches preserve their error contract.
    for _, c := range batchCases() { t.Run(c.name, func(t *testing.T) {
        if err := c.call(make([][]float64, c.arity), nil); err != nil { t.Fatal(err) }
        row := batchRows(t, c)[0]
        rows := []fixture.Row{row, row, row, row}
        for j := 0; j < c.arity; j++ {
            x := columns(rows, c.arity)
            x[j] = x[j][:1]
            out := []float64{row.Value, row.Value, row.Value, row.Value}
            var length *BatchLengthError
            if err := c.call(x, out); !errors.As(err, &length) || length.Expected != len(out) || length.Found != 1 || length.Argument == "" {
                t.Fatalf("column %d: %v", j, err)
            }
            for _, v := range out { if v != row.Value { t.Fatal("length mismatch wrote output") } }
        }
        x := columns(rows, c.arity)
        x[0][1], x[0][3] = math.NaN(), math.Inf(1)
        out := make([]float64, len(rows))
        var element *BatchElementError
        err := c.call(x, out)
        if !errors.As(err, &element) || element.Index != 1 || !errors.Is(err, ErrOutOfRange) {
            t.Fatal("first element error:", err)
        }
        scalar, _ := c.scalar(row.Inputs)
        if out[0] != scalar || out[2] != scalar || !math.IsNaN(out[1]) || !math.IsNaN(out[3]) { t.Fatal(out) }
    }) }
}
