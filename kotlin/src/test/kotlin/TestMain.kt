import com.ricemath.edl.kotlin.*
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs

private val root: Path = Path.of("").toAbsolutePath()
private val wrappers: List<Method> by lazy {
    Class.forName("com.ricemath.edl.kotlin.FunctionsKt").declaredMethods
        .filter { !it.name.contains('$') }
}

private fun camel(name: String): String = name.split('_').mapIndexed { i, part ->
    if (i == 0) part else part.replaceFirstChar { it.uppercaseChar() }
}.joinToString("")

private fun coverage(header: String, excluded: Map<String, String>) {
    val symbols = Regex("\\b(rm_edl_\\w+)\\s*\\(").findAll(header)
        .map { it.groupValues[1] }.toSet()
    check(symbols.isNotEmpty()) { "No function found in C headers" }
    for (symbol in symbols) {
        if (symbol in excluded) {
            check(excluded.getValue(symbol).isNotBlank()) { "No reason for $symbol" }
            continue
        }
        if (symbol.startsWith("rm_edl_settings_")) {
            val suffix = symbol.removePrefix("rm_edl_settings_")
            val name = if (suffix == "default") "defaults" else camel(suffix)
            check(Settings::class.java.methods.any { it.name == name }) {
                "No Java Settings alias call for $symbol"
            }
            continue
        }
        val base = symbol.removePrefix("rm_edl_").substringAfter('_')
        val name = when {
            base.endsWith("_propagate") -> camel(base.removeSuffix("_propagate")) + "U"
            base.endsWith("_with") -> camel(base.removeSuffix("_with"))
            base.endsWith("_u") -> camel(base.removeSuffix("_u")) + "U"
            else -> camel(base)
        }
        check(wrappers.any { it.name == name }) { "No Kotlin call or exclusion for $symbol" }
    }
    println("coverage: ${symbols.size} C functions accounted for")
}

private fun coverageTest() {
    val excluded = Files.readAllLines(root.resolve("kotlin/not-in-this-package.tsv"))
        .filter { it.isNotBlank() && !it.startsWith('#') }
        .associate { val fields = it.split('\t'); check(fields.size == 2); fields[0] to fields[1] }
    val header = Files.readString(root.resolve("capi/include/ricemath_edl.h"))
    coverage(header, excluded)
    // A future C function must fail with its name, even with the current exclusions.
    val unknown = "rm_edl_entry_uncovered_test_function"
    val failure = runCatching { coverage("$header\nint32_t $unknown(void);", excluded) }.exceptionOrNull()
    check(failure is IllegalStateException && failure.message.orEmpty().contains(unknown))
    check(runCatching { coverage("", emptyMap()) }.isFailure)
}

private fun invoke(method: Method, inputs: DoubleArray, options: Options, uncertain: Boolean): Any {
    var index = 0
    val args = method.parameterTypes.map { kind ->
        when (kind) {
            Options::class.java -> options
            Measured::class.java -> Measured(inputs[index++])
            else -> inputs[index++]
        }
    }.toTypedArray()
    check(index == inputs.size) { "${method.name}: input count ($uncertain)" }
    try {
        return method.invoke(null, *args)
    } catch (e: InvocationTargetException) {
        throw e.targetException
    }
}

private fun replay() {
    val seen = mutableSetOf<String>()
    var count = 0
    val files = Files.list(root.resolve("tests/data")).use { paths ->
        paths.filter { it.toString().endsWith(".tsv") }.sorted().toList()
    }
    for (file in files) for (line in Files.readAllLines(file)) {
        val cols = line.split('\t')
        if (line.startsWith('#') || cols.size < 3 || cols[0].startsWith("setting_") ||
            cols[0].startsWith("check_") || cols[0] == "drift_cov") continue
        val (fn, key, part) = when (cols[0]) {
            "convective_mars" -> Triple("convective_heat_flux", "sutton_graves_mars", -1)
            "convective_air" -> Triple("convective_heat_flux", "tr_r376_air", -1)
            "convective_enthalpy_air" -> Triple("convective_heat_flux_enthalpy", "tr_r376_air", -1)
            "plasma_refractive_index_re" -> Triple("plasma_refractive_index", null, 0)
            "plasma_refractive_index_im" -> Triple("plasma_refractive_index", null, 1)
            else -> Triple(cols[0], null, -1)
        }
        if (!com.ricemath.edl.Edl.SPECS.containsKey(fn)) continue
        val x = cols[1].split(',').map(String::toDouble).toDoubleArray()
        val want = cols[2].toDouble()
        val method = wrappers.single { it.name == camel(fn) }
        val options = Options(calibration = key)
        val raw = invoke(method, x, options, false)
        val got = if (raw is PlasmaRefractiveIndex) {
            if (part == 1) raw.im else raw.re
        } else raw as Double
        check(abs(got - want) <= abs(want) * 1e-12 + 1e-300) {
            "${cols[0]} ${cols[1]}: $got vs $want"
        }
        val u = invoke(wrappers.single { it.name == camel(fn) + "U" }, x, options, true)
        val value = if (u is PlasmaRefractiveIndexU) {
            if (part == 1) u.im.value else u.re.value
        } else (u as Uncertain).value
        check(value.toBits() == got.toBits()) { "exact uncertain form ${cols[0]}" }
        seen.add(method.name)
        count++
    }
    check(count > 30) { "replayed only $count rows" }
    for (method in wrappers.filter { !it.name.endsWith("U") && it.name !in seen }) {
        println("NO REPLAY: ${method.name}: no matching row in the Java replay data")
    }
    println("replay: $count rows; Java data and API use Double only, no Float rows")
}

private fun errors() {
    val bad = runCatching { plasmaFrequency(electronDensity = Double.NaN) }.exceptionOrNull()
    check(bad is EdlException && bad.argument() == "electron_density")
    val data = Files.readAllLines(root.resolve("tests/data/parachute.tsv"))
        .first { it.startsWith("canopy_diameter\t") }.split('\t')[1]
        .split(',').map(String::toDouble)
    val badSd = runCatching { canopyDiameterU(Measured(data[0], -1.0), Measured(data[1])) }
        .exceptionOrNull()
    check(badSd is EdlException && badSd.kind() == "BadStdDev")
    val plain = canopyDiameter(dragArea = data[0], dragCoefficient = data[1])
    val uncertain = canopyDiameterU(Measured(data[0]), Measured(data[1]))
    check(plain.toBits() == uncertain.value.toBits())
    check(uncertain.warning == null)
    val measured = Measured(data[0], data[0] / 100)
    val coefficient = Measured(data[1], data[1] / 100)
    val independent = canopyDiameterU(measured, coefficient)
    val identity = Options(correlation = arrayOf(doubleArrayOf(1.0, 0.0), doubleArrayOf(0.0, 1.0)))
    val correlated = canopyDiameterU(measured, coefficient, options = identity)
    check(independent.stdDev.toBits() == correlated.stdDev.toBits())
    val javaResult = com.ricemath.edl.Edl.canopyDiameterU(
        com.ricemath.edl.Measured(measured.value, measured.stdDev),
        com.ricemath.edl.Measured(coefficient.value, coefficient.stdDev))
    check(independent.stdDev.toBits() == javaResult.stdDev().toBits())
    val malformed = Options(correlation = arrayOf(doubleArrayOf(1.0)))
    val badCorrelation = runCatching {
        canopyDiameterU(measured, coefficient, options = malformed)
    }.exceptionOrNull()
    check(badCorrelation is EdlException && badCorrelation.kind() == "BadCorrelation")
    val settings = Settings.defaults()
    val sameSettings = canopyDiameter(data[0], data[1], options = Options(settings = settings))
    check(plain.toBits() == sameSettings.toBits())
    println("errors: invalid inputs, correlation, settings and result conversions passed")
}

private fun page() {
    val text = Files.readString(root.resolve("kotlin/README.md"))
    check(!text.contains("<!-- package: in preparation -->"))
    check(text.trimEnd().endsWith("<!-- user-page -->"))
    val example = Regex("```kotlin\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(text)
        ?: error("No complete Kotlin example")
    val output = Regex("```text\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(text)
        ?: error("No example output")
    Files.writeString(root.resolve("target/kotlin/Example.kt"), example.groupValues[1])
    Files.writeString(root.resolve("target/kotlin/example.expected"), output.groupValues[1])
    for (method in wrappers.filter { !it.name.endsWith("U") }) {
        check(text.contains("`${method.name}(")) { "No page row for ${method.name}" }
    }
    println("page: example extracted and function rows checked")
}

fun main(args: Array<String>) {
    when (args.single()) {
        "coverage" -> coverageTest()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        "random" -> randomTest()
        else -> error("Unknown test: ${args.single()}")
    }
}
