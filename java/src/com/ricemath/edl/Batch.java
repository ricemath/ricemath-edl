package com.ricemath.edl;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;

/** Marshals the columns of generated batch methods into native arrays. */
final class Batch {
    private Batch() {
    }

    static double[] call(String symbol, String prefix, Options options, double[]... columns) {
        Objects.requireNonNull(options, "options");
        int length = Objects.requireNonNull(columns[0], "input column").length;
        for (double[] column : columns) {
            if (Objects.requireNonNull(column, "input column").length != length) {
                throw new EdlException("LengthMismatch", "inputs", "input arrays differ in length");
            }
        }
        if (options.correlation() != null) {
            throw new EdlException("BadCorrelation", "correlation", "batch calls do not accept correlation matrices");
        }
        if (prefix.equals("K") && options.calibration() == null) {
            throw new EdlException("UnknownSet", "calibration", "a calibration key is required");
        }
        try (Arena arena = Arena.ofConfined()) {
            List<Object> args = new ArrayList<>();
            if (prefix.equals("S")) {
                Settings settings = options.settings() == null ? Settings.getDefault() : options.settings();
                args.add(settings.segment());
            } else if (prefix.equals("K")) {
                args.add(Native.bytes(arena, options.calibration()));
                args.add(Native.length(options.calibration()));
            }
            // Allocate a non-null pointer for an empty column, as required by the C interface.
            for (double[] column : columns) {
                MemorySegment input = arena.allocate(Math.max(8L, 8L * length), 8);
                MemorySegment.copy(column, 0, input, ValueLayout.JAVA_DOUBLE, 0, length);
                args.add(input);
            }
            MemorySegment out = arena.allocate(Math.max(8L, 8L * length), 8);
            MemorySegment badIndex = arena.allocate(ValueLayout.JAVA_LONG);
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            args.add((long) length);
            args.add(out);
            args.add((long) length);
            args.add(badIndex);
            args.add(detail);
            int status = Native.call(symbol, prefix + "P".repeat(columns.length) + "LPLPP", args.toArray());
            if (status != 0) {
                EdlException error = Native.error(status, detail, null, "", null);
                long index = badIndex.get(ValueLayout.JAVA_LONG, 0);
                String reason = error.reason();
                if (index >= 0 && index < length) {
                    reason += "; index " + index;
                }
                throw new EdlException(error.kind(), error.argument(), reason, error.line(), error.file());
            }
            return out.asSlice(0, 8L * length).toArray(ValueLayout.JAVA_DOUBLE);
        }
    }
}
