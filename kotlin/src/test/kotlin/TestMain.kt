import com.ricemath.unitsglue.kotlin.*
import java.io.File
import java.math.BigInteger
import java.nio.charset.StandardCharsets

/** Fail with an exception when the condition is false. */
private fun check(condition: Boolean, message: String) {
    if (!condition) throw AssertionError(message)
}

private val NAMES = listOf("product", "quotient", "power", "root", "factorValue", "conversion", "convert",
    "convertExact", "formatBase", "symbolOf", "findUnit", "findPrefix", "parseUnit", "convertText",
    "arguments", "findArgument", "checkArgument")
private val INPUTS = listOf("uu", "uu", "un", "un", "u", "uu", "vuu", "ruu", "nnnnnnnn", "u", "t", "t", "t",
    "vlt", "llt", "lllt", "uu")
private const val OUTPUTS = "uuuuvcvrttupuvAac"

/** Decode the hexadecimal words of one replay column, as the Java replay test does. */
private class Decoder(hex: String, private val f32: Boolean) {
    private val data: DoubleArray = if (hex == "-") DoubleArray(0) else
        hex.split(",").map { java.lang.Double.longBitsToDouble(java.lang.Long.parseUnsignedLong(it, 16)) }.toDoubleArray()
    private var position = 0

    fun next(): Double = data[position++]
    fun int(): Int = next().toInt()
    fun big(): BigInteger {
        var value = BigInteger.ZERO
        for (i in 0 until 4) value = value.add(BigInteger.valueOf(next().toLong()).shiftLeft(32 * i))
        return if (value.testBit(127)) value.subtract(BigInteger.ONE.shiftLeft(128)) else value
    }
    fun rational(): Rational = Rational(big(), big())
    fun dimension(): Dimension = Dimension(int(), int(), int(), int(), int(), int(), int())
    fun unit(): Any {
        val d = dimension()
        val pi = int()
        val factor = rational()
        val offset = rational()
        val value = next()
        return if (f32) GlueUnitF32(d, pi, factor, offset, value.toFloat()) else GlueUnit(d, pi, factor, offset, value)
    }
    fun text(prefixed: Boolean): String {
        val count = if (prefixed) int() else data.size - position
        val bytes = ByteArray(count) { next().toInt().toByte() }
        return String(bytes, StandardCharsets.UTF_8)
    }
    fun argument(): Any {
        val role = int()
        val unit = unit()
        val k = text(true); val f = text(true); val v = text(true)
        val n = text(true); val s = text(true); val e = text(true)
        return if (f32) GlueArgumentF32(k, f, v, n, s, e, role, unit as GlueUnitF32)
        else GlueArgument(k, f, v, n, s, e, role, unit as GlueUnit)
    }
    fun read(codec: Char): Any = when (codec) {
        'n' -> int()
        'v' -> if (f32) next().toFloat() else next()
        'u' -> unit()
        'r' -> rational()
        'c' -> Conversion(rational(), int(), rational())
        't' -> text(false)
        'l' -> text(true)
        'p' -> { val exponent = int(); Prefix(text(true), text(false), exponent) }
        'a' -> argument()
        'A' -> List(int()) { argument() }
        else -> throw AssertionError("Unknown codec $codec")
    }
    fun finished() = check(position == data.size, "Unconsumed replay data")
}

/** Call the Kotlin function of a replay row. */
private fun call(name: String, f32: Boolean, a: List<Any>): Any = if (!f32) when (name) {
    "product" -> product(a[0] as GlueUnit, a[1] as GlueUnit)
    "quotient" -> quotient(a[0] as GlueUnit, a[1] as GlueUnit)
    "power" -> power(a[0] as GlueUnit, a[1] as Int)
    "root" -> root(a[0] as GlueUnit, a[1] as Int)
    "factorValue" -> factorValue(a[0] as GlueUnit)
    "conversion" -> conversion(a[0] as GlueUnit, a[1] as GlueUnit)
    "convert" -> convert(a[0] as Double, a[1] as GlueUnit, a[2] as GlueUnit)
    "convertExact" -> convertExact(a[0] as Rational, a[1] as GlueUnit, a[2] as GlueUnit)
    "formatBase" -> formatBase(a[0] as Dimension, a[1] as Int)
    "symbolOf" -> symbolOf(a[0] as GlueUnit)
    "findUnit" -> findUnit(a[0] as String)
    "findPrefix" -> findPrefix(a[0] as String)
    "parseUnit" -> parseUnit(a[0] as String)
    "convertText" -> convertText(a[0] as Double, a[1] as String, a[2] as String)
    "arguments" -> arguments(a[0] as String, a[1] as String, a[2] as String)
    "findArgument" -> findArgument(a[0] as String, a[1] as String, a[2] as String, a[3] as String)
    "checkArgument" -> checkArgument(a[0] as GlueArgument, a[1] as GlueUnit)
    else -> throw AssertionError("No Kotlin function for $name")
} else when (name) {
    "product" -> productF32(a[0] as GlueUnitF32, a[1] as GlueUnitF32)
    "quotient" -> quotientF32(a[0] as GlueUnitF32, a[1] as GlueUnitF32)
    "power" -> powerF32(a[0] as GlueUnitF32, a[1] as Int)
    "root" -> rootF32(a[0] as GlueUnitF32, a[1] as Int)
    "factorValue" -> factorValueF32(a[0] as GlueUnitF32)
    "conversion" -> conversionF32(a[0] as GlueUnitF32, a[1] as GlueUnitF32)
    "convert" -> convertF32(a[0] as Float, a[1] as GlueUnitF32, a[2] as GlueUnitF32)
    "convertExact" -> convertExactF32(a[0] as Rational, a[1] as GlueUnitF32, a[2] as GlueUnitF32)
    "formatBase" -> formatBaseF32(a[0] as Dimension, a[1] as Int)
    "symbolOf" -> symbolOfF32(a[0] as GlueUnitF32)
    "findUnit" -> findUnitF32(a[0] as String)
    "findPrefix" -> findPrefixF32(a[0] as String)
    "parseUnit" -> parseUnitF32(a[0] as String)
    "convertText" -> convertTextF32(a[0] as Float, a[1] as String, a[2] as String)
    "arguments" -> argumentsF32(a[0] as String, a[1] as String, a[2] as String)
    "findArgument" -> findArgumentF32(a[0] as String, a[1] as String, a[2] as String, a[3] as String)
    "checkArgument" -> checkArgumentF32(a[0] as GlueArgumentF32, a[1] as GlueUnitF32)
    else -> throw AssertionError("No Kotlin function for $name")
}

private fun row(columns: List<String>) {
    val f32 = columns[1] == "f32"
    val function = columns[2].toInt()
    val input = Decoder(columns[4], f32)
    var args: List<Any> = INPUTS[function].map { input.read(it) }
    input.finished()
    if (function == 8) {
        args = listOf(Dimension(args[0] as Int, args[1] as Int, args[2] as Int, args[3] as Int,
            args[4] as Int, args[5] as Int, args[6] as Int), args[7])
    }
    if (function == 16) {
        val u = args[0]
        args = listOf(if (f32) GlueArgumentF32("", "", "", "", "", "", 0, u as GlueUnitF32)
            else GlueArgument("", "", "", "", "", "", 0, u as GlueUnit), args[1])
    }
    val name = NAMES[function]
    val code = columns[6].toInt()
    try {
        val actual = call(name, f32, args)
        check(code == 0, "Expected C error $code")
        val output = Decoder(columns[5], f32)
        val expected = output.read(OUTPUTS[function])
        output.finished()
        check(expected == actual, "$name: $actual != $expected")
    } catch (error: GlueException) {
        check(code != 0 && error.detail().code() == code, "Unexpected C error $error")
        check(error.detail().field() == (if (columns[7] == "-") "" else columns[7]), "C error field $error")
        check(error.kind() == errorKind(code), "C error kind")
    }
}

/** Replay the reference rows through the Kotlin functions. */
private fun replay(path: String) {
    var count = 0
    var end = -1
    val seen = HashSet<String>()
    for (line in File(path).readLines()) {
        if (line.startsWith("END ")) end = line.substring(4).trim().toInt()
        if (!line.startsWith("R\t")) continue
        val columns = line.split("\t")
        try {
            row(columns)
        } catch (error: AssertionError) {
            throw AssertionError("${columns[1]} function ${columns[2]} case ${columns[3]}", error)
        }
        seen.add(columns[1] + ":" + columns[2])
        count++
    }
    check(count > 0 && count == end, "Replay count and END differ")
    for (i in NAMES.indices) {
        check("f32:$i" in seen || "exact:$i" in seen, "Missing single precision operation $i")
        check("f64:$i" in seen || "exact:$i" in seen, "Missing double precision operation $i")
    }
    println("Kotlin replay: $count rows compared, exact results and equal float bits")
}

/** Names of the C functions, read from the header. */
private fun headerFunctions(): List<String> {
    val text = File("capi/include/ricemath_unitsglue.h").readText()
    val names = Regex("""\brm_unitsglue_([a-z0-9_]+)\(""").findAll(text).map { it.groupValues[1] }.toSortedSet().toList()
    check(names.isNotEmpty(), "No function found in the C header")
    return names
}

private fun camel(snake: String): String {
    val parts = snake.split("_")
    val f32 = parts.last() == "f32"
    val words = if (f32) parts.dropLast(1) else parts
    val joined = words[0] + words.drop(1).joinToString("") { it.replaceFirstChar(Char::uppercaseChar) }
    return if (f32) joined + "F32" else joined
}

/** Each C function has a Kotlin call in this file or a reason in docs/language-coverage.md. */
private fun coverage() {
    val source = File("kotlin/src/test/kotlin/TestMain.kt").readText()
    val table = File("docs/language-coverage.md").takeIf { it.isFile }?.readLines().orEmpty()
    val names = headerFunctions()
    var calls = 0
    for (name in names) {
        val kotlinName = camel(name)
        // The pattern is built from the name so that this line is not a call of its own.
        val called = Regex("""(?<![A-Za-z0-9_.])""" + kotlinName + """\(""").containsMatchIn(source.substringAfter("
