package com.ricemath.edl;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** Runtime of the generated functions: plain, uncertain and correlated calls of the C library. */
public final class Call {
    private static final String[] WARNINGS = {"", "NearLimit", "OutsideCalibration"};

    private Call() {
    }

    private static Settings settingsOf(Options options) {
        return options.settings() == null ? Settings.getDefault() : options.settings();
    }

    private static void check(int status, MemorySegment detail) {
        if (status != 0) {
            throw Native.error(status, detail, null, "", null);
        }
    }

    /**
     * Calls the plain form of a function.
     *
     * @param spec the table of the function
     * @param options the optional arguments
     * @param args the inputs
     * @return the results, {@code spec.nout()} numbers
     */
    public static double[] plain(Spec spec, Options options, double... args) {
        if (args.length != spec.nin()) {
            throw new IllegalArgumentException(spec.name() + " takes " + spec.nin() + " arguments, "
                + args.length + " given");
        }
        String calibration = options.calibration();
        if (options.correlation() == null) {
            for (String[] form : spec.plain()) {
                if (form[1].contains("K") == (calibration != null)) {
                    return plainCall(spec, form, options, args);
                }
            }
        }
        Measured[] measured = new Measured[args.length];
        for (int i = 0; i < args.length; i++) {
            measured[i] = Measured.exact(args[i]);
        }
        Uncertain[] results = uncertain(spec, options, measured);
        double[] out = new double[results.length];
        for (int i = 0; i < out.length; i++) {
            out[i] = results[i].value();
        }
        return out;
    }

    private static double[] plainCall(Spec spec, String[] form, Options options, double[] args) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment out = arena.allocate(8L * spec.nout(), 8);
            String kinds = form[1];
            Object[] call = new Object[kinds.length() + (kinds.contains("K") ? 1 : 0)];
            int n = 0;
            int in = 0;
            int outIndex = 0;
            for (char k : kinds.toCharArray()) {
                switch (k) {
                    case 'S' -> call[n++] = settingsOf(options).segment();
                    case 'K' -> {
                        String key = options.calibration() == null ? "" : options.calibration();
                        call[n++] = Native.bytes(arena, key);
                        call[n++] = Native.length(key);
                    }
                    case 'D' -> call[n++] = args[in++];
                    case 'O' -> call[n++] = out.asSlice(8L * outIndex++, 8);
                    default -> call[n++] = detail;
                }
            }
            check(Native.call(form[0], kinds, call), detail);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Calls the uncertain form of a function (the correlated form when the options have a matrix).
     *
     * @param spec the table of the function
     * @param options the optional arguments
     * @param args the inputs with their standard deviations
     * @return the results, {@code spec.nout()} uncertain numbers
     */
    public static Uncertain[] uncertain(Spec spec, Options options, Measured... args) {
        int nin = spec.nin();
        int nout = spec.nout();
        if (args.length != nin) {
            throw new IllegalArgumentException(spec.name() + " takes " + nin + " arguments, "
                + args.length + " given");
        }
        String key = options.calibration() != null ? options.calibration() : spec.defaultKey();
        if (key == null && (spec.uKinds().contains("K") || spec.pKinds().contains("K"))) {
            throw new EdlException("UnknownSet", "calibration", "a calibration key is required");
        }
        double[][] matrix = options.correlation();
        if (matrix != null) {
            if (matrix.length != nin) {
                throw new EdlException("BadCorrelation", "correlation", "the matrix must be " + nin + " by " + nin);
            }
            for (double[] row : matrix) {
                if (row.length != nin) {
                    throw new EdlException("BadCorrelation", "correlation",
                        "the matrix must be " + nin + " by " + nin);
                }
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment out = arena.allocate(40L * nout, 8);
            MemorySegment values = arena.allocate(8L * nin, 8);
            MemorySegment sds = arena.allocate(8L * nin, 8);
            MemorySegment inputs = arena.allocate(16L * nin, 8);
            for (int i = 0; i < nin; i++) {
                values.setAtIndex(ValueLayout.JAVA_DOUBLE, i, args[i].value());
                sds.setAtIndex(ValueLayout.JAVA_DOUBLE, i, args[i].stdDev());
                inputs.setAtIndex(ValueLayout.JAVA_DOUBLE, 2L * i, args[i].value());
                inputs.setAtIndex(ValueLayout.JAVA_DOUBLE, 2L * i + 1, args[i].stdDev());
            }
            String symbol;
            String kinds;
            MemorySegment corr = MemorySegment.NULL;
            MemorySegment gradient = MemorySegment.NULL;
            if (matrix != null) {
                corr = arena.allocate(8L * nin * nin, 8);
                for (int i = 0; i < nin; i++) {
                    for (int j = 0; j < nin; j++) {
                        corr.setAtIndex(ValueLayout.JAVA_DOUBLE, (long) i * nin + j, matrix[i][j]);
                    }
                }
                gradient = arena.allocate(8L * nin * nout, 8);
                symbol = spec.pSymbol();
                kinds = spec.pKinds();
            } else {
                symbol = spec.uSymbol();
                kinds = spec.uKinds();
            }
            Object[] call = new Object[kinds.length() + (kinds.contains("K") ? 1 : 0)];
            int n = 0;
            for (char k : kinds.toCharArray()) {
                switch (k) {
                    case 'S' -> call[n++] = settingsOf(options).segment();
                    case 'K' -> {
                        call[n++] = Native.bytes(arena, key == null ? "" : key);
                        call[n++] = Native.length(key == null ? "" : key);
                    }
                    case 'V' -> call[n++] = values;
                    case 'E' -> call[n++] = sds;
                    case 'R' -> call[n++] = corr;
                    case 'I' -> call[n++] = inputs;
                    case 'U' -> call[n++] = out;
                    case 'G' -> call[n++] = gradient;
                    default -> call[n++] = detail;
                }
            }
            check(Native.call(symbol, kinds, call), detail);
            Uncertain[] results = new Uncertain[nout];
            for (int i = 0; i < nout; i++) {
                MemorySegment item = out.asSlice(40L * i, 40);
                int kind = item.get(ValueLayout.JAVA_INT, 16);
                Warning warning = null;
                if (kind != 0) {
                    warning = new Warning(kind < WARNINGS.length ? WARNINGS[kind] : String.valueOf(kind),
                        Native.text(item, 24));
                }
                results[i] = new Uncertain(item.get(ValueLayout.JAVA_DOUBLE, 0),
                    item.get(ValueLayout.JAVA_DOUBLE, 8), warning);
            }
            return results;
        }
    }
}
