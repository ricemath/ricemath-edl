package com.ricemath.edl;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * The settings of the library: a block of the C library. The C library reads the config text; this
 * class has no second parser. A function that uses a constant of a paper takes the settings in its
 * {@link Options}; with none, it uses {@link #getDefault()}.
 */
public final class Settings {
    private static final String PREFIX = "RICEMATH_EDL_";
    private static final Pattern YAML_LINE = Pattern.compile("^(\\s*)([A-Za-z0-9_.]+):(.*)$");
    private static volatile Settings current;

    private final MemorySegment block;
    private final Map<String, String> origin = new HashMap<>();

    /** One row of {@link #describeRows()}.
     *
     * @param key the key
     * @param value the value, or NaN for a set field
     * @param stdDev the standard deviation
     * @param unit the unit
     * @param citation the citation with its locator
     * @param origin where the value came from
     */
    public record Row(String key, double value, double stdDev, String unit, String citation, String origin) {
    }

    private Settings() {
        long size = Native.size("rm_edl_settings_size");
        long align = Native.size("rm_edl_settings_align");
        block = Arena.ofAuto().allocate(size, align);
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            int status = Native.call("rm_edl_settings_default", "PP", block, detail);
            if (status != 0) {
                throw Native.error(status, detail, null, "", null);
            }
        }
    }

    /**
     * Makes new settings with the default values.
     *
     * @return the settings
     */
    public static Settings defaults() {
        return new Settings();
    }

    /**
     * Makes settings from the defaults and a config file.
     *
     * @param path the file
     * @return the settings
     */
    public static Settings fromFile(Path path) {
        return new Settings().applyFile(path);
    }

    /**
     * Makes settings from the defaults and the variables {@code RICEMATH_EDL_*}.
     *
     * @param environment the variables, for example {@code System.getenv()}
     * @return the settings
     */
    public static Settings fromEnv(Map<String, String> environment) {
        return new Settings().applyEnv(environment);
    }

    /**
     * Gives the default settings of the process: the defaults, then the file named by the variable
     * {@code RICEMATH_CONFIG}, then the variables {@code RICEMATH_EDL_*}. No folder is searched.
     *
     * @return the settings that a call uses when it gets none
     */
    public static Settings getDefault() {
        Settings value = current;
        if (value == null) {
            synchronized (Settings.class) {
                value = current;
                if (value == null) {
                    value = new Settings();
                    String file = System.getenv("RICEMATH_CONFIG");
                    if (file != null && !file.isEmpty()) {
                        value.applyFile(Path.of(file));
                    }
                    value.applyEnv(System.getenv());
                    current = value;
                }
            }
        }
        return value;
    }

    /**
     * Sets the default settings of the process.
     *
     * @param settings the settings that a call uses when it gets none
     */
    public static void setDefault(Settings settings) {
        current = settings;
    }

    MemorySegment segment() {
        return block;
    }

    /**
     * Makes an independent copy.
     *
     * @return the copy
     */
    public Settings copy() {
        Settings other = new Settings();
        other.block.copyFrom(block);
        other.origin.putAll(origin);
        return other;
    }

    private int apply(String symbol, byte[] data, String file) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment text = arena.allocate(Math.max(1, data.length), 1);
            MemorySegment.copy(data, 0, text, ValueLayout.JAVA_BYTE, 0, data.length);
            MemorySegment applied = arena.allocate(8, 8);
            int status = Native.call(symbol, "PPLPP", block, text, (long) data.length, applied, detail);
            if (status != 0) {
                throw Native.error(status, detail, data, "", file);
            }
            return (int) applied.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Applies the text of a {@code .yml} file.
     *
     * @param text the text
     * @return the number of lines applied
     */
    public int applyYaml(String text) {
        return applyYaml(text, null);
    }

    /**
     * Applies the text of a {@code .yml} file.
     *
     * @param text the text
     * @param file the file name for errors and {@link #describe()}, or null
     * @return the number of lines applied
     */
    public int applyYaml(String text, String file) {
        int count = apply("rm_edl_settings_apply_yaml", text.getBytes(StandardCharsets.UTF_8), file);
        noteYaml(text, file);
        return count;
    }

    /**
     * Applies the text of a {@code .env} file.
     *
     * @param text the text
     * @return the number of lines applied
     */
    public int applyEnvText(String text) {
        int count = apply("rm_edl_settings_apply_env_text", text.getBytes(StandardCharsets.UTF_8), null);
        int number = 0;
        for (String line : text.split("\n", -1)) {
            number++;
            String name = line.strip();
            if (name.startsWith("export ")) {
                name = name.substring(7);
            }
            int eq = name.indexOf('=');
            noteEnv(eq < 0 ? name : name.substring(0, eq).strip(), "env text:" + number);
        }
        return count;
    }

    /**
     * Applies a config file.
     *
     * @param path the file
     * @return this object
     */
    public Settings applyFile(Path path) {
        try {
            applyYaml(Files.readString(path, StandardCharsets.UTF_8), path.toString());
        } catch (IOException e) {
            throw new EdlException("BadArgument", path.toString(), "cannot read the file: " + e.getMessage());
        }
        return this;
    }

    /**
     * Applies the variables {@code RICEMATH_EDL_*}. Other variables are ignored.
     *
     * @param environment the variables
     * @return this object
     */
    public Settings applyEnv(Map<String, String> environment) {
        for (Map.Entry<String, String> e : new TreeMap<>(environment).entrySet()) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
                MemorySegment applied = arena.allocate(4, 4);
                int status = Native.call("rm_edl_settings_apply_env_var", "PKKPP", block,
                    Native.bytes(arena, e.getKey()), Native.length(e.getKey()), Native.bytes(arena, e.getValue()),
                    Native.length(e.getValue()), applied, detail);
                if (status != 0) {
                    throw Native.error(status, detail, null, e.getKey(), null);
                }
                if (applied.get(ValueLayout.JAVA_INT, 0) != 0) {
                    noteEnv(e.getKey(), "environment variable " + e.getKey());
                }
            }
        }
        return this;
    }

    private void note(String key, String where) {
        String base = key.endsWith("_sd") ? key.substring(0, key.length() - 3) : key;
        if (setFields().contains(base)) {
            origin.keySet().removeIf(k -> k.startsWith(base + "."));
        }
        origin.put(base, where);
    }

    private void noteEnv(String name, String where) {
        if (name.startsWith(PREFIX)) {
            note(name.substring(PREFIX.length()).toLowerCase(java.util.Locale.ROOT).replace("__", "."), where);
        }
    }

    private void noteYaml(String text, String file) {
        List<int[]> indents = new ArrayList<>();
        List<String> names = new ArrayList<>();
        boolean inside = false;
        int number = 0;
        for (String raw : text.split("\n", -1)) {
            number++;
            String clean = raw.split("#", 2)[0].stripTrailing();
            Matcher m = YAML_LINE.matcher(clean);
            if (!m.matches()) {
                continue;
            }
            int indent = m.group(1).length();
            String name = m.group(2);
            while (!indents.isEmpty() && indents.get(indents.size() - 1)[0] >= indent) {
                indents.remove(indents.size() - 1);
                names.remove(names.size() - 1);
            }
            if (indent == 0) {
                inside = name.equals("edl");
            } else if (inside && !m.group(3).isBlank()) {
                List<String> prefix = new ArrayList<>(names);
                prefix.remove("edl");
                String where = "file " + (file == null ? "yaml text" : file) + ":" + number;
                if (name.equals("set")) {
                    note(String.join(".", prefix), where);
                } else {
                    prefix.add(name);
                    note(String.join(".", prefix), where);
                }
            }
            indents.add(new int[] {indent});
            names.add(name);
        }
    }

    private static final List<String> KEYS = new ArrayList<>();

    private static synchronized List<String> keys() {
        if (KEYS.isEmpty()) {
            long count = Native.size("rm_edl_settings_info_count");
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
                MemorySegment info = arena.allocate(88, 8);
                for (long i = 0; i < count; i++) {
                    if (Native.call("rm_edl_settings_info", "LPP", i, info, detail) == 0) {
                        KEYS.add(Native.text(info, 0));
                    }
                }
            }
        }
        return KEYS;
    }

    private java.util.Set<String> setFields() {
        java.util.Set<String> found = new java.util.HashSet<>();
        for (String key : keys()) {
            try {
                get(key);
            } catch (EdlException e) {
                found.add(key);
            }
        }
        return found;
    }

    /**
     * Reads a number by key. The key {@code name_sd} gives the standard deviation of {@code name}.
     *
     * @param key the key, for example {@code constants.speed_of_light}
     * @return the value and standard deviation
     */
    public Measured get(String key) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment out = arena.allocate(16, 8);
            int status = Native.call("rm_edl_settings_get", "PKPP", block, Native.bytes(arena, key),
                Native.length(key), out, detail);
            if (status != 0) {
                throw Native.error(status, detail, null, key, null);
            }
            return new Measured(out.get(ValueLayout.JAVA_DOUBLE, 0), out.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /**
     * Sets a number by key.
     *
     * @param key the key
     * @param value the value
     */
    public void set(String key, double value) {
        set(key, value, 0.0);
    }

    /**
     * Sets a number by key, with its standard deviation.
     *
     * @param key the key
     * @param value the value (for a key {@code name_sd}: the standard deviation)
     * @param stdDev the standard deviation
     */
    public void set(String key, double value, double stdDev) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            int status = Native.call("rm_edl_settings_set", "PKDDP", block, Native.bytes(arena, key),
                Native.length(key), value, stdDev, detail);
            if (status != 0) {
                throw Native.error(status, detail, null, key, null);
            }
        }
        note(key, "program");
    }

    /**
     * Sets a number by key to an exact fraction.
     *
     * @param key the key
     * @param numerator the numerator
     * @param denominator the denominator
     */
    public void setFraction(String key, long numerator, long denominator) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            int status = Native.call("rm_edl_settings_set_fraction", "PKLLP", block,
                Native.bytes(arena, key), Native.length(key), numerator, denominator, detail);
            if (status != 0) {
                throw Native.error(status, detail, null, key, null);
            }
        }
        note(key, "program");
    }

    /**
     * Selects a named set for a set field.
     *
     * @param key the key of the set field, for example {@code constants}
     * @param set the name of the set
     */
    public void setNamed(String key, String set) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            int status = Native.call("rm_edl_settings_set_named", "PKKP", block, Native.bytes(arena, key),
                Native.length(key), Native.bytes(arena, set), Native.length(set), detail);
            if (status != 0) {
                throw Native.error(status, detail, null, key, null);
            }
        }
        note(key, "program");
    }

    /**
     * Writes the settings as config text.
     *
     * @return the text
     */
    public String yaml() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment needed = arena.allocate(8, 8);
            int status = Native.call("rm_edl_settings_yaml", "PPLPP", block, MemorySegment.NULL, 0L, needed, detail);
            if (status != 0) {
                throw Native.error(status, detail, null, "", null);
            }
            long size = needed.get(ValueLayout.JAVA_LONG, 0);
            MemorySegment buffer = arena.allocate(size + 1, 1);
            status = Native.call("rm_edl_settings_yaml", "PPLPP", block, buffer, size, needed, detail);
            if (status != 0) {
                throw Native.error(status, detail, null, "", null);
            }
            return new String(buffer.asSlice(0, size).toArray(ValueLayout.JAVA_BYTE), StandardCharsets.UTF_8);
        }
    }

    /**
     * Gives the fingerprint (FNV-1a, 64 bit) of the config text of the settings.
     *
     * @return the fingerprint
     */
    public long fingerprint() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment out = arena.allocate(8, 8);
            int status = Native.call("rm_edl_settings_fingerprint", "PPP", block, out, detail);
            if (status != 0) {
                throw Native.error(status, detail, null, "", null);
            }
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Checks that each value is finite and in its range; throws {@link EdlException} when not. */
    public void validate() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            int status = Native.call("rm_edl_settings_validate", "PP", block, detail);
            if (status != 0) {
                throw Native.error(status, detail, null, "", null);
            }
        }
    }

    /**
     * Describes each key: value, standard deviation, unit, citation and origin.
     *
     * @return one row for each number and one for each set field
     */
    public Map<String, Row> describeRows() {
        Map<String, Row> rows = new LinkedHashMap<>();
        String yaml = yaml();
        List<String> members = new ArrayList<>();
        Matcher m = Pattern.compile("(?m)^\\s+([a-z0-9_]+):").matcher(yaml);
        while (m.find()) {
            if (!m.group(1).endsWith("_sd") && !members.contains(m.group(1))) {
                members.add(m.group(1));
            }
        }
        Matcher setMatch = Pattern.compile("set: (\\S+)").matcher(yaml);
        String setName = setMatch.find() ? setMatch.group(1) : "";
        long count = Native.size("rm_edl_settings_info_count");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL_SIZE, 8);
            MemorySegment info = arena.allocate(88, 8);
            for (long i = 0; i < count; i++) {
                if (Native.call("rm_edl_settings_info", "LPP", i, info, detail) != 0) {
                    continue;
                }
                String key = Native.text(info, 0);
                String unit = Native.text(info, 16);
                String cite = Native.text(info, 32);
                String locator = Native.text(info, 48);
                String citation = locator.isEmpty() || locator.equals("-") ? cite : cite + "; locator: " + locator;
                try {
                    Measured got = get(key);
                    rows.put(key, new Row(key, got.value(), got.stdDev(), unit, citation,
                        origin.getOrDefault(key, "default")));
                } catch (EdlException e) {
                    rows.put(key, new Row(key, Double.NaN, 0.0, unit, citation + " (set " + setName + ")",
                        origin.getOrDefault(key, "default")));
                    for (String member : members) {
                        if (member.equals("set")) {
                            continue;
                        }
                        try {
                            Measured got = get(key + "." + member);
                            rows.put(key + "." + member, new Row(key + "." + member, got.value(), got.stdDev(),
                                unit, citation + " (set " + setName + ")",
                                origin.getOrDefault(key + "." + member, origin.getOrDefault(key, "default"))));
                        } catch (EdlException skip) {
                            continue;
                        }
                    }
                }
            }
        }
        return rows;
    }

    /**
     * Describes each key as text: one line with value, unit and origin and one line with the citation.
     *
     * @return the text
     */
    public String describe() {
        StringBuilder text = new StringBuilder();
        for (Row row : describeRows().values()) {
            String value = Double.isNaN(row.value()) ? "set" : Double.toString(row.value());
            String tail = row.stdDev() != 0.0 ? " +- " + row.stdDev() : "";
            text.append(row.key()).append(" = ").append(value).append(tail).append("  [").append(row.unit())
                .append("]  from ").append(row.origin()).append("\n    citation: ").append(row.citation())
                .append('\n');
        }
        return text.toString();
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Settings s && s.yaml().equals(yaml());
    }

    @Override
    public int hashCode() {
        return Long.hashCode(fingerprint());
    }

    @Override
    public String toString() {
        return "Settings(fingerprint=" + Long.toHexString(fingerprint()) + ")";
    }
}
