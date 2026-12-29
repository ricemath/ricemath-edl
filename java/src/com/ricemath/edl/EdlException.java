package com.ricemath.edl;

/**
 * An error of the library. It has the kind (for example {@code OutOfRange}), the argument or key
 * that caused it, and the reason. A config text error also has the line (first line is 1).
 */
public final class EdlException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** The kind name. */
    private final String kind;
    /** The argument or key. */
    private final String argument;
    /** The reason text. */
    private final String reason;
    /** The line of a config text, or 0. */
    private final int line;
    /** The file name, or null. */
    private final String file;

    /**
     * Makes an error.
     *
     * @param kind the kind name
     * @param argument the argument or key (can be empty)
     * @param reason the reason text
     * @param line the line of a config text, or 0
     * @param file the file name of a config text, or null
     */
    public EdlException(String kind, String argument, String reason, int line, String file) {
        super(text(kind, argument, reason, line, file));
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
        this.line = line;
        this.file = file;
    }

    /**
     * Makes an error without a line.
     *
     * @param kind the kind name
     * @param argument the argument or key (can be empty)
     * @param reason the reason text
     */
    public EdlException(String kind, String argument, String reason) {
        this(kind, argument, reason, 0, null);
    }

    private static String text(String kind, String argument, String reason, int line, String file) {
        String where = "";
        if (file != null) {
            where = line > 0 ? file + ":" + line + ": " : file + ": ";
        } else if (line > 0) {
            where = "line " + line + ": ";
        }
        String key = argument.isEmpty() ? "" : " (key " + argument + ")";
        return where + kind + ": " + reason + key;
    }

    /**
     * Gives the kind of the error.
     *
     * @return the kind name, for example {@code OutOfRange}
     */
    public String kind() {
        return kind;
    }

    /**
     * Gives the argument or key that caused the error.
     *
     * @return the name, or an empty text
     */
    public String argument() {
        return argument;
    }

    /**
     * Gives the reason of the error.
     *
     * @return the reason text
     */
    public String reason() {
        return reason;
    }

    /**
     * Gives the line of a config text error.
     *
     * @return the line (first line is 1), or 0 when there is none
     */
    public int line() {
        return line;
    }

    /**
     * Gives the file of a config text error.
     *
     * @return the file name, or null
     */
    public String file() {
        return file;
    }
}
