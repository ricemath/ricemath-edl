package com.ricemath.edl;

/**
 * The table of one function, written by tools/gen_java.py from the C header.
 *
 * @param name the function name
 * @param nin the number of inputs
 * @param nout the number of results
 * @param plain the plain forms: pairs of symbol and argument kinds
 * @param uSymbol the symbol of the uncertain form, with its kinds in {@code uKinds}
 * @param uKinds the argument kinds of the uncertain form
 * @param pSymbol the symbol of the correlated form
 * @param pKinds the argument kinds of the correlated form
 * @param defaultKey the calibration key used when the caller gives none, or null
 */
public record Spec(String name, int nin, int nout, String[][] plain, String uSymbol, String uKinds,
        String pSymbol, String pKinds, String defaultKey) {
}
