package com.ricemath.edl;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** Loader and call helper of the C library. No settings logic and no physics is here. */
@SuppressWarnings("restricted")
final class Native {
    /** Size in bytes of the error detail block. */
    static final long DETAIL_SIZE = 56;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LOOKUP = load();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static final Map<Integer, String> KINDS = Map.ofEntries(
        Map.entry(1, "NullPointer"), Map.entry(2, "Internal"), Map.entry(3, "BadArgument"),
        Map.entry(4, "LengthMismatch"), Map.entry(10, "OutOfRange"), Map.entry(11, "NotFinite"),
        Map.entry(12, "BadSetting"), Map.entry(20, "BadStdDev"), Map.entry(21, "BadCorrelation"),
        Map.entry(22, "Unavailable"), Map.entry(30, "UnknownKey"), Map.entry(31, "UnknownSet"),
        Map.entry(32, "BadNumber"), Map.entry(33, "OutOfRange"), Map.entry(34, "NegativeStdDev"),
        Map.entry(35, "BadSyntax"), Map.entry(36, "TooDeep"), Map.entry(37, "DuplicateKey"),
        Map.entry(38, "DuplicateSection"), Map.entry(39, "NotSupported"));

    private Native() {
    }

    private static List<Path> candidates() {
        String name = System.mapLibraryName("ricemath_edl_capi");
        List<Path> found = new ArrayList<>();
        String property = System.getProperty("ricemath.edl.lib");
        if (property != null && !property.isEmpty()) {
            found.add(Path.of(property));
        }
        String env = System.getenv("JRICEMATHEDL_LIB");
        if (env != null && !env.isEmpty()) {
            found.add(Path.of(env));
        }
        for (Path dir = Path.of("").toAbsolutePath(); dir != null; dir = dir.getParent()) {
            found.add(dir.resolve("java").resolve("lib").resolve(name));
            found.add(dir.resolve("target").resolve("release").resolve(name));
            found.add(dir.resolve("target").resolve("debug").resolve(name));
        }
        return found;
    }

    private static SymbolLookup load() {
        List<Path> tried = candidates();
        for (Path path : tried) {
            if (Files.isRegularFile(path)) {
                return SymbolLookup.libraryLookup(path, Arena.global());
            }
        }
        throw new UnsatisfiedLinkError("ricemath-edl: C library not found; looked in: " + tried);
    }

    private static MemoryLayout layout(char kind) {
        return switch (kind) {
            case 'D' -> ValueLayout.JAVA_DOUBLE;
            case 'L' -> ValueLayout.JAVA_LONG;
            default -> ValueLayout.ADDRESS;
        };
    }

    /** Kinds: D double, L long, K key (pointer and length), others pointer. */
    private static MethodHandle handle(String symbol, String kinds) {
        return HANDLES.computeIfAbsent(symbol, s -> {
            List<MemoryLayout> types = new ArrayList<>();
            for (char k : kinds.toCharArray()) {
                types.add(layout(k));
                if (k == 'K') {
                    types.add(ValueLayout.JAVA_LONG);
                }
            }
            MemorySegment address = LOOKUP.find(s).orElseThrow(
                () -> new UnsatisfiedLinkError("ricemath-edl: symbol not found: " + s));
            return LINKER.downcallHandle(address,
                FunctionDescriptor.of(ValueLayout.JAVA_INT, types.toArray(new MemoryLayout[0])));
        });
    }

    /** Calls a C function; the arguments are Double, Long or MemorySegment (a key has two). */
    static int call(String symbol, String kinds, Object... args) {
        try {
            return (int) handle(symbol, kinds).invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    /** Calls a C function that takes no argument and gives a size. */
    static long size(String symbol, Object... args) {
        try {
            MethodHandle h = HANDLES.computeIfAbsent(symbol, s -> {
                MemorySegment address = LOOKUP.find(s).orElseThrow();
                MemoryLayout[] types = new MemoryLayout[args.length];
                for (int i = 0; i < types.length; i++) {
                    types[i] = ValueLayout.JAVA_LONG;
                }
                return LINKER.downcallHandle(address, FunctionDescriptor.of(ValueLayout.JAVA_LONG, types));
            });
            return (long) h.invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    static MemorySegment bytes(Arena arena, String text) {
        byte[] data = text.getBytes(StandardCharsets.UTF_8);
        MemorySegment seg = arena.allocate(Math.max(1, data.length), 1);
        MemorySegment.copy(data, 0, seg, ValueLayout.JAVA_BYTE, 0, data.length);
        return seg;
    }

    static long length(String text) {
        return text.getBytes(StandardCharsets.UTF_8).length;
    }

    /** Reads a (pointer, length) text; the pointer is at {@code ptrOffset} and the length follows. */
    static String text(MemorySegment block, long ptrOffset) {
        MemorySegment ptr = block.get(ValueLayout.ADDRESS, ptrOffset);
        long len = block.get(ValueLayout.JAVA_LONG, ptrOffset + 8);
        if (ptr.equals(MemorySegment.NULL) || len == 0) {
            return "";
        }
        byte[] data = ptr.reinterpret(len).toArray(ValueLayout.JAVA_BYTE);
        return new String(data, StandardCharsets.UTF_8);
    }

    /** Makes the exception of a status and a detail block. */
    static EdlException error(int status, MemorySegment detail, byte[] source, String key, String file) {
        String argument = text(detail, 8);
        String reason = text(detail, 24);
        int line = detail.get(ValueLayout.JAVA_INT, 40);
        int start = detail.get(ValueLayout.JAVA_INT, 44);
        int end = detail.get(ValueLayout.JAVA_INT, 48);
        if (argument.isEmpty()) {
            argument = key;
        }
        if (source != null && line > 0 && end > start && end <= source.length) {
            argument = new String(source, start, end - start, StandardCharsets.UTF_8);
        }
        String kind = KINDS.getOrDefault(status, "Status" + status);
        return new EdlException(kind, argument, reason, line, file);
    }
}
