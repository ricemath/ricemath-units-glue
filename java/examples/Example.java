import com.ricemath.unitsglue.UnitsGlue;
import com.ricemath.unitsglue.UnitsGlueException;
import java.util.Locale;

/** Convert a length and a temperature, then handle an incompatible unit. */
public final class Example {
    private Example() { }

    /** Run the example.
     * @param args unused
     */
    public static void main(String[] args) {
        System.out.printf(Locale.ROOT, "3 ft in m: %.4f%n", UnitsGlue.convertText(3.0, "ft", "m"));
        System.out.printf(Locale.ROOT, "32 degF in degC: %.0f%n", UnitsGlue.convertText(32.0, "degF", "degC"));
        try {
            UnitsGlue.convertText(1.0, "m", "kg");
        } catch (UnitsGlueException error) {
            System.out.println("Error: " + error.kind());
        }
    }
}
