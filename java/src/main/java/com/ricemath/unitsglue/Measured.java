package com.ricemath.unitsglue;

/** A value with its standard deviation, in the unit of the value. A standard deviation of 0 means an exact value.
 * The C library rejects a negative, infinite or NaN standard deviation with an error that names std_dev.
 * @param value the value
 * @param stdDev the standard deviation
 */
public record Measured(double value, double stdDev) {
    /** Make an exact value.
     * @param value the value
     * @return the value with standard deviation 0
     */
    public static Measured exact(double value) {
        return new Measured(value, 0.0);
    }
}
