import com.ricemath.edl.kotlin.Measured
import com.ricemath.edl.kotlin.Options
import com.ricemath.edl.kotlin.Uncertain
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path

/** Allowed distance in binary64 bit patterns between Kotlin and the Rust table result. */
private const val RUST_BITS_LIMIT = 0L

/** Allowed distance in binary64 bit patterns between an uncertain value and the plain result. */
private const val PLAIN_BITS_LIMIT = 0L

private val wrapperMethods: List<Method> by lazy {
    Class.forName("com.ricemath.edl.kotlin.FunctionsKt").declaredMethods
        .filter { !it.name.contains('$') }
}

private fun camelName(name: String): String = name.split('_').mapIndexed { i, part ->
    if (i == 0) part else part.replaceFirstChar { it.uppercaseChar() }
}.joinToString("")

private class Cell(val text: String) {
    fun double(): Double = java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(text.removePrefix("d:"), 16))
    fun pair(): Pair<Double, Double> {
        val parts = text.removePrefix("u:").split(',')
        return Cell(parts[0]).double() to Cell(parts[1]).double()
    }
    val isPair get() = text.startsWith("u:")
    val isDouble get() = text.startsWith("d:")
    val isInt get() = text.startsWith("i:")
}

private fun bitsApart(a: Double, b: Double): Long =
    if (a.toBits() == b.toBits()) 0L else Long.MAX_VALUE

private fun fail(seed: String, name: String, cells: List<String>, got: String, want: String, why: String): Nothing =
    error("random input failure: $why\n  seed: $seed\n  function: $name\n  inputs: ${cells.dropLast(1).joinToString(" ")}\n" +
        "  kotlin: $got\n  rust table: $want\nrepeat with RICEMATH_RANDOM_SEED=$seed")

private fun callMethod(method: Method, args: Array<Any>): Any? {
    try {
        return method.invoke(null, *args)
    } catch (e: InvocationTargetException) {
        throw e.targetException
    }
}

/** Read the table named by RICEMATH_RANDOM_TABLE and call each function that Kotlin has. */
fun randomTest() {
    val required = System.getenv("RICEMATH_RANDOM_REQUIRED") == "1"
    val tablePath = System.getenv("RICEMATH_RANDOM_TABLE")
    if (tablePath.isNullOrEmpty()) {
        check(!required) { "RICEMATH_RANDOM_REQUIRED=1 but RICEMATH_RANDOM_TABLE is not set" }
        println("random: RICEMATH_RANDOM_TABLE not set; skipped")
        return
    }
    val path = Path.of(tablePath)
    if (!Files.exists(path)) {
        check(!required) { "RICEMATH_RANDOM_REQUIRED=1 but table is missing: $tablePath" }
        println("random: table missing; skipped")
        return
    }
    val lines = Files.readAllLines(path)
    val seed = lines.firstOrNull()?.removePrefix("# seed ")?.trim().orEmpty()
    check(lines.firstOrNull()?.startsWith("# seed ") == true && seed.isNotEmpty()) { "random: table has no seed line" }
    var cases = 0
    val functions = mutableSetOf<String>()
    val skipped = mutableSetOf<String>()
    for (line in lines.drop(1)) {
        if (line.isBlank() || line.startsWith('#')) continue
        val cells = line.split('\t')
        val name = cells[0]
        val module = name.substringBefore('_')
        val rest = name.substringAfter('_')
        val uncertain = rest.endsWith("_u")
        val kotlinName = camelName(if (uncertain) rest.removeSuffix("_u") else rest) + if (uncertain) "U" else ""
        val method = wrapperMethods.singleOrNull { it.name == kotlinName }
        if (method == null || module == "settings") { skipped.add(name); continue }
        val inputs = cells.drop(1).dropLast(1).map(::Cell)
        val resultCell = Cell(cells.last())
        var index = 0
        val args = ArrayList<Any>()
        var supported = true
        for (kind in method.parameterTypes) {
            when (kind) {
                Options::class.java -> args.add(Options())
                Measured::class.java -> {
                    val cell = inputs.getOrNull(index++)
                    if (cell == null || !cell.isPair) { supported = false; break }
                    val (v, s) = cell.pair()
                    args.add(Measured(v, s))
                }
                java.lang.Double.TYPE -> {
                    val cell = inputs.getOrNull(index++)
                    if (cell == null || !cell.isDouble) { supported = false; break }
                    args.add(cell.double())
                }
                else -> { supported = false; break }
            }
        }
        if (!supported || index != inputs.size) { skipped.add(name); continue }
        val got = try { callMethod(method, args.toTypedArray()) } catch (e: Exception) {
            fail(seed, name, cells, "exception $e", cells.last(), "Kotlin raised an error")
        }
        when (got) {
            is Double -> {
                if (!resultCell.isDouble) { skipped.add(name); continue }
                val want = resultCell.double()
                if (bitsApart(got, want) > RUST_BITS_LIMIT) {
                    fail(seed, name, cells, "$got", "$want", "result differs from the Rust result")
                }
            }
            is Boolean -> {
                if (!resultCell.isInt) { skipped.add(name); continue }
                if (got != (resultCell.text.removePrefix("i:") != "0")) {
                    fail(seed, name, cells, "$got", resultCell.text, "result differs from the Rust result")
                }
            }
            is Uncertain -> {
                if (!resultCell.isPair) { skipped.add(name); continue }
                val (wantValue, wantSd) = resultCell.pair()
                if (bitsApart(got.value, wantValue) > RUST_BITS_LIMIT || bitsApart(got.stdDev, wantSd) > RUST_BITS_LIMIT) {
                    fail(seed, name, cells, "${got.value} ${got.stdDev}", "$wantValue $wantSd", "uncertain result differs from the Rust result")
                }
                val plain = wrapperMethods.singleOrNull { it.name == kotlinName.removeSuffix("U") }
                if (plain != null) {
                    val plainArgs = args.map { if (it is Measured) it.value else it }.toTypedArray()
                    val plainResult = callMethod(plain, plainArgs) as? Double
                    if (plainResult != null && bitsApart(got.value, plainResult) > PLAIN_BITS_LIMIT) {
                        fail(seed, name, cells, "${got.value}", "plain $plainResult", "uncertain value differs from the plain function")
                    }
                }
            }
            else -> { skipped.add(name); continue }
        }
        functions.add(name)
        cases++
    }
    println("random: seed $seed, $cases cases, ${functions.size} functions, ${skipped.size} not in Kotlin")
    if (required) check(cases > 0) { "RICEMATH_RANDOM_REQUIRED=1 but the table has no case for kotlin/" }
}
