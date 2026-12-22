package com.ricemath.unitsglue;

/** Executable binding checks without a test framework. */
public final class BindingTest {
    private BindingTest() { }

    /** Run the checks. @param args unused */
    public static void main(String[] args) {
        if (UnitsGlue.convertText(32.0, "degF", "degC") != 0.0) {
            throw new AssertionError("temperature zero point");
        }
        System.out.println("Java binding checks passed");
    }
}
