import com.ricemath.unitsglue.kotlin.GlueException
import com.ricemath.unitsglue.kotlin.convertText
import java.util.Locale

fun main() {
    println(String.format(Locale.ROOT, "3 ft in m: %.4f", convertText(value = 3.0, from = "ft", to = "m")))
    println(String.format(Locale.ROOT, "32 degF in degC: %.0f", convertText(32.0, "degF", "degC")))
    try {
        convertText(1.0, "m", "kg")
    } catch (error: GlueException) {
        println("Error: " + error.kind())
    }
}
